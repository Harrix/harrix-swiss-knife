//! Embed `app.ico` as resource `1` so GPUI and Explorer see the HSK mark.
//!
//! The CBT hook still sets the taskbar icon if the resource compiler is missing.

use std::path::PathBuf;

fn main() {
    let icon = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../src/harrix_swiss_knife/assets/app.ico");
    println!("cargo:rerun-if-changed={}", icon.display());
    if !icon.is_file() {
        println!(
            "cargo:warning=app.ico not found at {}; window icons still come from the runtime hook",
            icon.display()
        );
        return;
    }
    let Some(icon) = icon.to_str() else {
        println!("cargo:warning=app.ico path is not UTF-8; skipping EXE icon resource");
        return;
    };
    let mut res = winres::WindowsResource::new();
    res.set_icon(icon);
    if let Err(err) = res.compile() {
        println!(
            "cargo:warning=could not embed app.ico ({err}); runtime hook still sets the window icon"
        );
    }
}
