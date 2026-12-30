//! Generate a static site and slice HTML templates with `harrix-rssg`.

use std::path::{Path, PathBuf};

use harrix_rssg::{GenerateOpts as RssgOpts, StaticSiteGenerator, ThemeSlicer};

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

/// Generate a static site with `harrix-rssg`.
pub fn generate_site(_project_root: &Path, opts: &GenerateOpts) -> (bool, String) {
    let mut log = String::new();
    log.push_str("🔵 Starting site generation\n");
    log.push_str(&format!(
        "📁 Markdown folder: {}\n",
        opts.md_folder.display()
    ));
    log.push_str(&format!(
        "📁 HTML output folder: {}\n",
        opts.html_folder.display()
    ));
    if let Some(theme) = &opts.theme_dir {
        log.push_str(&format!("🎨 Theme folder: {}\n", theme.display()));
    }
    if let Some(icons) = &opts.icons_dir {
        log.push_str(&format!("🧩 Icons folder: {}\n", icons.display()));
    }
    log.push('\n');

    let rssg_opts = RssgOpts {
        theme_dir: opts.theme_dir.clone(),
        site_name: opts.site_name.clone(),
        default_language: opts.default_language.clone(),
        site_title: opts.site_title.clone(),
        per_page: usize::try_from(opts.per_page.max(1)).unwrap_or(20),
        icons_dir: opts.icons_dir.clone(),
        icons_per_page: usize::try_from(opts.icons_per_page.max(1)).unwrap_or(96),
        icons_language: opts.icons_language.clone(),
    };
    let mut generator = StaticSiteGenerator::new(&opts.md_folder, rssg_opts);
    match generator.generate_site(&opts.html_folder, None) {
        Ok(()) => {
            log.push_str("✅ Site generation completed successfully\n");
            log.push_str(&format!(
                "📊 Generated {} articles\n",
                generator.articles().len()
            ));
            log.push_str(&format!(
                "📄 Generated {} listing pages\n",
                generator.listing_pages().len()
            ));
            if !generator.icon_families().is_empty() {
                log.push_str(&format!(
                    "🧩 Generated {} icon families\n",
                    generator.icon_families().len()
                ));
                log.push_str(&format!(
                    "🔲 Generated {} icon grid pages\n",
                    generator.icon_grid_pages().len()
                ));
            }
            (true, log)
        }
        Err(err) => {
            log.push_str(&format!("❌ Error during site generation: {err}\n"));
            (false, log)
        }
    }
}

/// Slice a built HTML template with `harrix-rssg::ThemeSlicer`.
pub fn slice_template(
    _project_root: &Path,
    dist_dir: &Path,
    theme_dir: &Path,
    source_html: &str,
) -> (bool, String) {
    let mut log = String::new();
    log.push_str(&format!("📁 Template dist: {}\n", dist_dir.display()));
    log.push_str(&format!("📁 Theme output: {}\n", theme_dir.display()));
    log.push_str(&format!("📄 Source HTML: {source_html}\n"));
    let slicer = ThemeSlicer::new(dist_dir, theme_dir, source_html);
    match slicer.slice() {
        Ok(theme_path) => {
            log.push_str(&format!("✅ Theme sliced to {}\n", theme_path.display()));
            (true, log)
        }
        Err(err) => {
            log.push_str(&format!("❌ Theme slice failed: {err}\n"));
            (false, log)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let fixtures = [
            PathBuf::from(r"D:\GitHub\harrix-rssg\tests\data"),
            PathBuf::from(r"D:\GitHub\harrix-pyssg\tests\data"),
        ]
        .into_iter()
        .find(|path| path.join("test_01").join("test_01.md").is_file());
        let Some(pyssg) = fixtures else {
            return;
        };
        let work = std::env::temp_dir().join(format!("hsk-site-pyssg-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&work);
        let md = work.join("md");
        let html = work.join("html");
        let dist = work.join("dist");
        let theme = work.join("theme");
        copy_dir(&pyssg, &md);
        copy_dir(&pyssg.join("theme_dist"), &dist);
        let (slice_ok, slice_log) = slice_template(Path::new("."), &dist, &theme, "article.html");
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
        let (ok, log) = generate_site(Path::new("."), &opts);
        assert!(ok, "{log}");
        assert!(html.join("test_01").join("index.html").is_file(), "{log}");
        let _ = std::fs::remove_dir_all(&work);
    }
}
