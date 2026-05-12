//! Manages the Python sidecar that runs `parakeet-mlx`.
//!
//! On first use we bootstrap a managed Python venv under
//! `~/Library/Application Support/WhisperUltra/runtime/` using `uv`. The
//! sidecar reads JSON commands from stdin and writes JSON events to stdout:
//!
//! ```jsonc
//! // Rust -> Python
//! {"cmd": "transcribe", "samples": [12, -34, ...], "rate": 16000}
//!
//! // Python -> Rust
//! {"event": "partial", "text": "hello wor"}
//! {"event": "final",   "text": "hello world"}
//! {"event": "error",   "message": "..."}
//! ```
//!
//! Rust treats the sidecar as a long-lived process so we don't pay the
//! parakeet-mlx model load cost on every utterance.

use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::thread;

use anyhow::{anyhow, Context, Result};
use crossbeam_channel::Sender;
use serde::{Deserialize, Serialize};

use crate::paths;
use crate::settings::PersistentSettings;
use crate::WorkerEvent;

#[derive(Serialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
enum SidecarRequest<'a> {
    Configure { model: &'a str },
    Transcribe { samples: &'a [i16], rate: u32 },
}

#[derive(Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
enum SidecarEvent {
    Ready,
    Partial { text: String },
    Final { text: String },
    Error { message: String },
}

pub struct Transcriber {
    child: Child,
    stdin: ChildStdin,
}

impl Transcriber {
    /// Spawn the sidecar. Bootstraps the venv if it's missing.
    pub fn start(settings: &PersistentSettings, events: Sender<WorkerEvent>) -> Result<Self> {
        bootstrap_runtime().context("provisioning python runtime")?;

        let python = runtime_python()?;
        let entry = include_str!("../python/whisperultra_transcriber/__main__.py");
        let entry_path = runtime_dir()?.join("__main__.py");
        std::fs::write(&entry_path, entry).context("install sidecar entry script")?;

        let log_path = paths::logs_dir()?.join("sidecar.log");
        let stderr_log = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&log_path)
            .with_context(|| format!("opening {}", log_path.display()))?;

        let mut child = Command::new(python)
            .arg(&entry_path)
            .env("WHISPERULTRA_MODELS", paths::models_dir()?.as_os_str())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::from(stderr_log))
            .spawn()
            .with_context(|| "spawning python sidecar")?;

        let stdin = child.stdin.take().ok_or_else(|| anyhow!("no stdin"))?;
        let stdout = child.stdout.take().ok_or_else(|| anyhow!("no stdout"))?;

        spawn_stdout_reader(stdout, events.clone());

        let mut t = Self { child, stdin };
        t.send(&SidecarRequest::Configure {
            model: settings.model.hf_id(),
        })?;
        Ok(t)
    }

    pub fn transcribe(&mut self, pcm: &[i16]) -> Result<()> {
        self.send(&SidecarRequest::Transcribe {
            samples: pcm,
            rate: 16_000,
        })
    }

    pub fn update_settings(&mut self, settings: &PersistentSettings) {
        if let Err(e) = self.send(&SidecarRequest::Configure {
            model: settings.model.hf_id(),
        }) {
            tracing::warn!("could not push new settings to sidecar: {e}");
        }
    }

    fn send(&mut self, req: &SidecarRequest<'_>) -> Result<()> {
        let mut line = serde_json::to_string(req)?;
        line.push('\n');
        self.stdin
            .write_all(line.as_bytes())
            .context("writing to sidecar stdin")?;
        self.stdin.flush().ok();
        Ok(())
    }
}

impl Drop for Transcriber {
    fn drop(&mut self) {
        // Closing stdin is the polite shutdown signal; if the sidecar
        // doesn't react within a second we kill it.
        let _ = self.stdin.write_all(b"{\"cmd\":\"shutdown\"}\n");
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn spawn_stdout_reader(stdout: ChildStdout, events: Sender<WorkerEvent>) {
    thread::Builder::new()
        .name("whisper-ultra-sidecar-reader".into())
        .spawn(move || {
            let reader = BufReader::new(stdout);
            for line in reader.lines() {
                let Ok(line) = line else { break };
                if line.trim().is_empty() {
                    continue;
                }
                match serde_json::from_str::<SidecarEvent>(&line) {
                    Ok(SidecarEvent::Partial { text }) => {
                        let _ = events.send(WorkerEvent::Partial(text));
                    }
                    Ok(SidecarEvent::Final { text }) => {
                        let _ = events.send(WorkerEvent::Final(text));
                    }
                    Ok(SidecarEvent::Error { message }) => {
                        let _ = events.send(WorkerEvent::Error(message));
                    }
                    Ok(SidecarEvent::Ready) => {
                        tracing::info!("sidecar ready");
                    }
                    Err(e) => {
                        tracing::warn!("sidecar emitted unparseable line {line:?}: {e}");
                    }
                }
            }
        })
        .expect("spawn sidecar reader");
}

fn runtime_dir() -> Result<PathBuf> {
    paths::runtime_dir()
}

fn runtime_python() -> Result<PathBuf> {
    Ok(runtime_dir()?.join(".venv/bin/python"))
}

/// PATH that includes the common spots a user's `uv` / Homebrew Python live.
///
/// A `.app` launched from `/Applications` inherits launchd's stripped-down
/// PATH (`/usr/bin:/bin:/usr/sbin:/sbin`), so `~/.local/bin/uv` and
/// `/opt/homebrew/bin/python3` are invisible. Without this fix the
/// transcriber silently fails to bootstrap on a fresh GUI launch.
fn augmented_path() -> String {
    let home = std::env::var("HOME").unwrap_or_default();
    let extras = [
        format!("{home}/.local/bin"),
        "/opt/homebrew/bin".into(),
        "/opt/homebrew/opt/python@3.12/libexec/bin".into(),
        "/opt/homebrew/opt/python@3.11/libexec/bin".into(),
        "/usr/local/bin".into(),
    ];
    let mut path = std::env::var("PATH").unwrap_or_default();
    for p in extras {
        if !path.split(':').any(|seg| seg == p) {
            path = format!("{path}:{p}");
        }
    }
    path
}

/// Spawn a `Command` with an augmented PATH so user-installed `uv`/`python3`
/// resolve under the .app launch context.
fn cmd(program: &str) -> Command {
    let mut c = Command::new(program);
    c.env("PATH", augmented_path());
    c
}

/// Make sure the managed venv exists and has `parakeet-mlx` installed.
/// Uses `uv` if available, otherwise falls back to the system `python3 -m venv`.
fn bootstrap_runtime() -> Result<()> {
    let dir = runtime_dir()?;
    let python = runtime_python()?;
    if python.exists() {
        return Ok(()); // already provisioned
    }
    std::fs::create_dir_all(&dir)?;

    let uv_ok = cmd("uv").arg("--version").output().is_ok();
    if uv_ok {
        let status = cmd("uv")
            .args(["venv", ".venv", "--python", "3.11"])
            .current_dir(&dir)
            .status()
            .context("uv venv")?;
        if !status.success() {
            return Err(anyhow!("uv venv exited with {status}"));
        }
        let status = cmd("uv")
            .args(["pip", "install", "parakeet-mlx", "numpy"])
            .current_dir(&dir)
            .env("VIRTUAL_ENV", dir.join(".venv"))
            .status()
            .context("uv pip install parakeet-mlx")?;
        if !status.success() {
            return Err(anyhow!("uv pip install exited with {status}"));
        }
    } else {
        let status = cmd("python3")
            .args(["-m", "venv", ".venv"])
            .current_dir(&dir)
            .status()
            .context("python3 -m venv")?;
        if !status.success() {
            return Err(anyhow!("python3 -m venv exited with {status}"));
        }
        let status = Command::new(&python)
            .args(["-m", "pip", "install", "-U", "pip", "parakeet-mlx", "numpy"])
            .status()
            .context("pip install parakeet-mlx")?;
        if !status.success() {
            return Err(anyhow!("pip install exited with {status}"));
        }
    }
    Ok(())
}
