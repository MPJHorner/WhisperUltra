//! Rasterise `docs/screenshot-hud.svg` to PNG at the SVG's natural aspect
//! ratio (`qlmanage` forces a square output, which leaves big bands of
//! empty canvas). Run with:
//!
//! ```sh
//! cargo run --bin screenshot-gen --features icon-tool
//! ```
//!
//! Produces `docs/screenshot-hud.png` (used by the README hero figure and
//! the docs site homepage).

use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result};
use resvg::usvg;
use tiny_skia::{Pixmap, Transform};

const TARGET_WIDTH: u32 = 1600;

fn main() -> Result<()> {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let svg_path = manifest.join("docs/screenshot-hud.svg");
    let png_path = manifest.join("docs/screenshot-hud.png");

    let svg_data =
        fs::read(&svg_path).with_context(|| format!("reading {}", svg_path.display()))?;
    let mut opts = usvg::Options::default();
    // Pick up the system font collection so `font-family="-apple-system"` etc.
    // actually render. Without this, every <text> in the SVG silently becomes
    // empty whitespace.
    opts.fontdb_mut().load_system_fonts();
    let tree = usvg::Tree::from_data(&svg_data, &opts)
        .with_context(|| format!("parsing {}", svg_path.display()))?;

    let src = tree.size();
    let scale = TARGET_WIDTH as f32 / src.width();
    let height = (src.height() * scale).round() as u32;

    let mut pixmap = Pixmap::new(TARGET_WIDTH, height).context("allocating pixmap")?;
    resvg::render(
        &tree,
        Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    fs::write(&png_path, pixmap.encode_png().context("encoding PNG")?)
        .with_context(|| format!("writing {}", png_path.display()))?;

    println!("wrote {} ({}x{})", png_path.display(), TARGET_WIDTH, height);
    Ok(())
}
