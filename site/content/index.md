---
title: "Whisper Ultra: local dictation for macOS"
description: "A native macOS dictation app. Hold a hotkey, speak, and your words land where the cursor is — powered by Parakeet running on-device via MLX. No cloud, no API key, no telemetry."
slug: ""
layout: home
---

<section class="hero">
  <span class="hero-eyebrow"><span class="badge">v{{version}}</span> Native macOS · Rust + parakeet-mlx</span>
  <h1>Hold the key. Talk. <span class="accent">It pastes.</span></h1>
  <p class="lede">Whisper Ultra is a native macOS menu-bar app for dictation. Hold a global hotkey, speak, release — the transcript lands on your clipboard and a synthetic ⌘V is sent to the focused app. The model is <strong>Parakeet-TDT</strong> running on the GPU via <a href="https://github.com/ml-explore/mlx" rel="noopener noreferrer">MLX</a>. All on-device. No cloud. No telemetry. No API key.</p>

  <div class="hero-actions">
    <a class="btn primary" href="{{repo}}/releases/latest" rel="noopener noreferrer">Download for macOS</a>
    <a class="btn ghost" href="{{repo}}" rel="noopener noreferrer">
      <svg viewBox="0 0 16 16" width="16" height="16" aria-hidden="true"><path fill="currentColor" fill-rule="evenodd" d="M8 0C3.58 0 0 3.58 0 8a8 8 0 0 0 5.47 7.59c.4.07.55-.17.55-.38v-1.33c-2.23.48-2.7-1.07-2.7-1.07-.36-.92-.89-1.17-.89-1.17-.73-.5.06-.49.06-.49.81.06 1.23.83 1.23.83.72 1.23 1.88.88 2.34.67.07-.52.28-.88.51-1.08-1.78-.2-3.65-.89-3.65-3.95 0-.87.31-1.59.83-2.15-.08-.21-.36-1.02.08-2.13 0 0 .67-.21 2.2.82a7.6 7.6 0 0 1 4 0c1.53-1.04 2.2-.82 2.2-.82.44 1.11.16 1.92.08 2.13.51.56.82 1.28.82 2.15 0 3.07-1.87 3.75-3.66 3.95.29.25.54.73.54 1.48v2.2c0 .21.15.46.55.38A8 8 0 0 0 16 8c0-4.42-3.58-8-8-8Z"/></svg>
      View on GitHub
    </a>
  </div>

  <div class="hero-oneliner">
    <code>curl -fsSL https://mpjhorner.github.io/WhisperUltra/install.sh | sh</code>
  </div>

  <div class="hero-meta">
    <span><strong>macOS 12+</strong> · universal binary</span>
    <span><strong>Apple Silicon</strong> via MLX</span>
    <span><strong>MIT</strong> licensed</span>
    <span><strong>0 telemetry</strong> · runs offline</span>
  </div>

  <figure class="hero-figure">
    <img src="{{base}}/screenshot-hud.png" alt="Whisper Ultra HUD shown in two states: on top, the listening state with a red recording dot and the partial transcript 'hello world this is a test of whisper ult' with a typing cursor; below, the pasted state with a green dot and the final transcript 'Hello world. This is a test of Whisper Ultra.'" width="1600" height="1000" />
  </figure>
</section>

<section class="section">
  <div class="section-eyebrow">Why Whisper Ultra</div>
  <h2>The local Mac alternative to WhisperFlow and SuperWhisper.</h2>
  <p class="section-lede">WhisperFlow round-trips audio through a server and bills you monthly. SuperWhisper is closed-source. macOS Dictation is inline-only and won't paste cleanly into half the apps you actually use. Whisper Ultra is the local-first alternative: <strong>Parakeet on your GPU</strong>, a tiny floating HUD while you speak, and a synthetic ⌘V that drops the transcript into whichever app owns focus.</p>

  <div class="feature-grid">
    <div class="feature">
      <h3><span class="feature-icon">🎙</span> Push-to-talk</h3>
      <p>Hold the hotkey, speak, release. No "click record" dance. ⌥Space by default; any key combo works (F13 is nice — nothing else binds to it).</p>
    </div>
    <div class="feature">
      <h3><span class="feature-icon">⚡</span> Parakeet on MLX</h3>
      <p>Runs <code>parakeet-tdt-0.6b-v2</code> directly on the Apple Silicon GPU. ~140 ms per second of audio on an M1 Air; ~70 ms on a Studio. Faster than Whisper at similar WER.</p>
    </div>
    <div class="feature">
      <h3><span class="feature-icon">👁</span> Live HUD</h3>
      <p>A transparent, always-on-top widget pops up while you hold the key and streams the partial transcript in real time. Disappears when you let go.</p>
    </div>
    <div class="feature">
      <h3><span class="feature-icon">⌘V</span> Paste-at-cursor</h3>
      <p>Synthesises a real <code>CGEvent</code> ⌘V into the focused app. iMessage, Slack, VS Code, browser fields, your shell — anywhere a keystroke pastes text.</p>
    </div>
    <div class="feature">
      <h3><span class="feature-icon">🔒</span> 100% on-device</h3>
      <p>No SaaS in the middle. The only networked features are a once-a-day GitHub Releases poll and (when you click <strong>Update now</strong>) the universal <code>.dmg</code> download. Both readable in <a href="https://github.com/MPJHorner/WhisperUltra/blob/main/src/updater.rs"><code>src/updater.rs</code></a>.</p>
    </div>
    <div class="feature">
      <h3><span class="feature-icon">📦</span> Self-provisioning</h3>
      <p>First launch creates a managed Python venv via <code>uv</code> and installs <code>parakeet-mlx</code>. You don't <code>pip install</code> anything. Reset by deleting one folder.</p>
    </div>
  </div>
</section>

<section class="section">
  <div class="section-eyebrow">30-second tour</div>
  <h2>Install. Hold key. Paste.</h2>
  <p class="section-lede">Drop the .app into <code>/Applications</code>, launch, grant Microphone + Accessibility once. Then:</p>

  <div class="tour">
    <div class="tour-step">
      <span class="step-num">01</span>
      <h3>Install</h3>
      <p>Mount the universal <code>.dmg</code>, drag <strong>Whisper Ultra.app</strong> to <code>/Applications</code>.</p>
<pre>$ curl -fsSL https://mpjhorner.github.io/WhisperUltra/install.sh | sh
<span class="t-mute"># or download the .dmg manually</span></pre>
    </div>
    <div class="tour-step">
      <span class="step-num">02</span>
      <h3>Hold ⌥Space</h3>
      <p>Press and hold the default hotkey, speak, release. The HUD shows the partial transcript as you go.</p>
<pre><span class="t-mute">🔴  Listening…</span>
hello world this is a test of whisper ult<span class="t-mute">▌</span></pre>
    </div>
    <div class="tour-step">
      <span class="step-num">03</span>
      <h3>It pastes</h3>
      <p>Release. The final transcript lands on your clipboard <em>and</em> in whichever app owned focus.</p>
<pre><span class="t-mute">🟢  Pasted</span>
Hello world. This is a test of Whisper Ultra.</pre>
    </div>
  </div>
</section>

<section class="section">
  <div class="section-eyebrow">vs. the alternatives</div>
  <h2>How it stacks up.</h2>

  <div class="table-wrap"><table>
    <thead><tr><th></th><th>Whisper Ultra</th><th>WhisperFlow</th><th>SuperWhisper</th><th>macOS Dictation</th></tr></thead>
    <tbody>
      <tr><td>Runs locally</td><td>✅</td><td>❌ cloud</td><td>✅</td><td>✅</td></tr>
      <tr><td>Open source</td><td>✅ MIT</td><td>❌</td><td>❌</td><td>❌</td></tr>
      <tr><td>Free</td><td>✅</td><td>❌ $15/mo</td><td>❌ one-time</td><td>✅</td></tr>
      <tr><td>Parakeet model</td><td>✅ TDT 0.6B/1.1B</td><td>❌ Whisper</td><td>❌ Whisper</td><td>❌ Apple's</td></tr>
      <tr><td>Custom hotkey</td><td>✅</td><td>✅</td><td>✅</td><td>⚠ system</td></tr>
      <tr><td>Paste at cursor</td><td>✅</td><td>✅</td><td>✅</td><td>⚠ inline</td></tr>
      <tr><td>Live HUD</td><td>✅ streaming</td><td>✅</td><td>⚠ batch</td><td>❌</td></tr>
      <tr><td>Auto-update</td><td>✅ GH Releases</td><td>✅</td><td>✅</td><td>⚠ via OS</td></tr>
    </tbody>
  </table></div>

  <p>Long-form version on the <a href="{{base}}/comparison/">comparison page</a>.</p>
</section>

<section class="section">
  <div class="section-eyebrow">Built for the way you actually type</div>
  <h2>Use cases.</h2>

  <div class="use-grid">
    <div class="use">
      <h3>Drafting in chat</h3>
      <p>iMessage, Slack, Discord — dictate a paragraph, edit on the keyboard. Faster than thumb-typing, no context switch.</p>
    </div>
    <div class="use">
      <h3>Commit messages</h3>
      <p>The hard part of a good commit message is starting it. Hold the key, narrate the change, edit the result in your editor.</p>
    </div>
    <div class="use">
      <h3>Code review comments</h3>
      <p>Long inline comments without the hand strain. PR review without RSI.</p>
    </div>
    <div class="use">
      <h3>Email + DMs</h3>
      <p>Anything you'd type into a text field. The synthetic ⌘V means there's no special "dictation mode" — every app is supported.</p>
    </div>
    <div class="use">
      <h3>Notes capture</h3>
      <p>Open a scratch buffer in your editor of choice, hold the key, dump a thought. Paste lands as plain text, ready to triage.</p>
    </div>
    <div class="use">
      <h3>Voice notes in PR descriptions</h3>
      <p>Walk a reviewer through your reasoning in long-form prose. Edit on the keyboard to tighten it, then submit.</p>
    </div>
  </div>
</section>

<section class="section">
  <div class="section-eyebrow">Get started</div>
  <h2>Install in 30 seconds.</h2>

<div class="code-block"><span class="code-lang">sh</span><button class="copy-btn" type="button" aria-label="Copy code">copy</button><pre><code class="language-sh">curl -fsSL https://mpjhorner.github.io/WhisperUltra/install.sh | sh</code></pre></div>

  <p>Detects the latest universal <code>.dmg</code>, mounts it, drops <strong>Whisper Ultra.app</strong> into <code>/Applications</code>, and clears the Gatekeeper quarantine flag. <a href="{{base}}/install/">Full install guide → manual download, build-from-source, uninstall</a></p>

  <div class="cta-card">
    <div>
      <h3>Read the full reference.</h3>
      <p>Every Preferences field, every Parakeet variant, the privacy posture, the troubleshooting flow. Mobile-friendly and always in sync with the code that ships.</p>
    </div>
    <div>
      <a class="btn primary" href="{{base}}/quick-start/">Quick start</a>
      <a class="btn ghost" href="{{base}}/configuration/">Preferences</a>
    </div>
  </div>
</section>

<section class="section">
  <div class="section-eyebrow">Part of the Ultra family</div>
  <h2>Same posture across four tools.</h2>
  <p class="section-lede">Local-first developer tools. Snappy, native, MIT, no telemetry. Pair Whisper Ultra with the rest:</p>

  <div class="use-grid">
    <div class="use">
      <h3>MailBox Ultra</h3>
      <p>Local SMTP fake inbox with WebKit HTML preview. Catch every email your dev environment tries to send. <a href="https://github.com/MPJHorner/MailboxUltra" rel="noopener noreferrer">github.com/MPJHorner/MailboxUltra ↗</a></p>
    </div>
    <div class="use">
      <h3>Screenshot Ultra</h3>
      <p>Snappy hotkey-first screenshot + screen recorder with native annotation editor. <a href="https://github.com/MPJHorner/ScreenshotUltra" rel="noopener noreferrer">github.com/MPJHorner/ScreenshotUltra ↗</a></p>
    </div>
    <div class="use">
      <h3>Postbin Ultra</h3>
      <p>Local HTTP request inspector with JSON tree view, forward + replay. <a href="https://github.com/MPJHorner/PostbinUltra" rel="noopener noreferrer">github.com/MPJHorner/PostbinUltra ↗</a></p>
    </div>
  </div>
</section>
