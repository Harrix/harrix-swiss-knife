//! Call Python `harrix_pyssg` from the HSK venv. There is no Rust SSG.

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::json;

use crate::python::proc;

const GENERATE_TIMEOUT: Duration = Duration::from_secs(1800);
const SLICE_TIMEOUT: Duration = Duration::from_secs(300);

const GENERATE_SCRIPT: &str = r#"
import json, sys
from pathlib import Path

try:
    import harrix_pyssg as hsg
except ImportError:
    print("❌ harrix_pyssg is not installed in the HSK venv")
    raise SystemExit(1)

cfg = json.loads(sys.argv[1])
md = Path(cfg["md"])
html = Path(cfg["html"])
theme = Path(cfg["theme"]) if cfg.get("theme") else None
icons = Path(cfg["icons"]) if cfg.get("icons") else None
print("🔵 Starting site generation")
print(f"📁 Markdown folder: {md}")
print(f"📁 HTML output folder: {html}")
if theme is not None:
    print(f"🎨 Theme folder: {theme}")
if icons is not None:
    print(f"🧩 Icons folder: {icons}")
print()
try:
    sg = hsg.StaticSiteGenerator(
        md,
        theme_dir=theme,
        site_name=str(cfg.get("site_name", "harrix.dev")),
        default_language=str(cfg.get("default_language", "ru")),
        site_title=str(cfg.get("site_title", "Harrix")),
        per_page=int(cfg.get("per_page", 20)),
        icons_dir=icons,
        icons_per_page=int(cfg.get("icons_per_page", 96)),
        icons_language=str(cfg.get("icons_language", "en")),
    )
    sg.generate_site(html)
except Exception as exc:
    print(f"❌ Error during site generation: {exc}")
    raise
print("✅ Site generation completed successfully")
print(f"📊 Generated {len(sg.articles)} articles")
print(f"📄 Generated {len(sg.listing_pages)} listing pages")
if sg.icon_families:
    print(f"🧩 Generated {len(sg.icon_families)} icon families")
    print(f"🔲 Generated {len(sg.icon_grid_pages)} icon grid pages")
"#;

const SLICE_SCRIPT: &str = r#"
import sys
from pathlib import Path

try:
    import harrix_pyssg as hsg
except ImportError:
    print("❌ harrix_pyssg is not installed in the HSK venv")
    raise SystemExit(1)

dist_dir = Path(sys.argv[1])
theme_dir = Path(sys.argv[2])
source_html = sys.argv[3] if len(sys.argv) > 3 else "article.html"
print(f"📁 Template dist: {dist_dir}")
print(f"📁 Theme output: {theme_dir}")
print(f"📄 Source HTML: {source_html}")
slicer = hsg.ThemeSlicer(dist_dir=dist_dir, theme_dir=theme_dir, source_html=source_html)
theme_path = slicer.slice()
print(f"✅ Theme sliced to {theme_path}")
"#;

/// Settings passed to `StaticSiteGenerator`.
pub struct GenerateOpts {
    pub md_folder: PathBuf,
    pub html_folder: PathBuf,
    pub theme_dir: Option<PathBuf>,
    pub icons_dir: Option<PathBuf>,
    pub site_name: String,
    pub default_language: String,
    pub site_title: String,
    pub per_page: i64,
    pub icons_per_page: i64,
    pub icons_language: String,
}

/// Generate a static site with Python `harrix_pyssg`.
pub fn generate_site(project_root: &Path, opts: &GenerateOpts) -> (bool, String) {
    let payload = json!({
        "md": opts.md_folder.to_string_lossy(),
        "html": opts.html_folder.to_string_lossy(),
        "theme": opts.theme_dir.as_ref().map(|path| path.to_string_lossy().into_owned()),
        "icons": opts.icons_dir.as_ref().map(|path| path.to_string_lossy().into_owned()),
        "site_name": opts.site_name,
        "default_language": opts.default_language,
        "site_title": opts.site_title,
        "per_page": opts.per_page,
        "icons_per_page": opts.icons_per_page,
        "icons_language": opts.icons_language,
    });
    run_python(
        project_root,
        GENERATE_SCRIPT,
        &[payload.to_string()],
        GENERATE_TIMEOUT,
    )
}

/// Slice a built HTML template with Python `harrix_pyssg.ThemeSlicer`.
pub fn slice_template(
    project_root: &Path,
    dist_dir: &Path,
    theme_dir: &Path,
    source_html: &str,
) -> (bool, String) {
    run_python(
        project_root,
        SLICE_SCRIPT,
        &[
            dist_dir.to_string_lossy().into_owned(),
            theme_dir.to_string_lossy().into_owned(),
            source_html.to_string(),
        ],
        SLICE_TIMEOUT,
    )
}

fn run_python(
    project_root: &Path,
    script: &str,
    extra: &[String],
    timeout: Duration,
) -> (bool, String) {
    let python = proc::venv_python(project_root);
    if !python.is_file() {
        return (false, format!("❌ Missing {}", python.display()));
    }
    let mut args = vec!["-c".to_string(), script.to_string()];
    args.extend(extra.iter().cloned());
    let out = proc::run_argv(
        python.as_os_str(),
        &args,
        Some(project_root),
        &[("PYTHONIOENCODING", "utf-8"), ("PYTHONUTF8", "1")],
        &["VIRTUAL_ENV"],
        timeout,
    );
    (out.ok, out.text)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../..")
            .canonicalize()
            .expect("repo root")
    }

    fn copy_dir(from: &Path, to: &Path) {
        std::fs::create_dir_all(to).unwrap();
        for entry in std::fs::read_dir(from).unwrap() {
            let entry = entry.unwrap();
            let dest = to.join(entry.file_name());
            if entry.path().is_dir() {
                copy_dir(&entry.path(), &dest);
            } else {
                std::fs::copy(entry.path(), dest).unwrap();
            }
        }
    }

    #[test]
    fn generate_and_slice_temp_pyssg_fixtures() {
        let root = repo_root();
        if !proc::venv_python(&root).is_file() {
            return;
        }
        let pyssg = PathBuf::from(r"D:\GitHub\harrix-pyssg\tests\data");
        if !pyssg.join("test_01").join("test_01.md").is_file() {
            return;
        }
        let work = std::env::temp_dir().join(format!("hsk-site-pyssg-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&work);
        let md = work.join("md");
        let html = work.join("html");
        let dist = work.join("dist");
        let theme = work.join("theme");
        copy_dir(&pyssg, &md);
        copy_dir(&pyssg.join("theme_dist"), &dist);
        let (slice_ok, slice_log) = slice_template(&root, &dist, &theme, "article.html");
        assert!(slice_ok, "{slice_log}");
        assert!(
            theme.join("parts").join("main.html").is_file(),
            "{slice_log}"
        );
        let opts = GenerateOpts {
            md_folder: md,
            html_folder: html.clone(),
            theme_dir: Some(theme),
            icons_dir: None,
            site_name: "harrix.dev".into(),
            default_language: "ru".into(),
            site_title: "Harrix".into(),
            per_page: 20,
            icons_per_page: 96,
            icons_language: "en".into(),
        };
        let (ok, log) = generate_site(&root, &opts);
        assert!(ok, "{log}");
        assert!(html.join("test_01").join("index.html").is_file(), "{log}");
        let _ = std::fs::remove_dir_all(&work);
    }
}
