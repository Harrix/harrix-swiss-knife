//! Windows shortcuts and pythonw launcher repair.

use std::path::{Path, PathBuf};

use crate::android::proc;

const SHORTCUT_NAME: &str = "Harrix Swiss Knife.lnk";
const PE_SUBSYSTEM_GUI: u16 = 2;

pub struct FixPythonw {
    pub status: &'static str,
    pub message: String,
    pub details: Vec<String>,
}

pub fn create_desktop_shortcut(root: &Path) -> Result<PathBuf, String> {
    create_app_shortcut(root, "Desktop", "Desktop")
}

pub fn create_startup_shortcut(root: &Path) -> Result<PathBuf, String> {
    create_app_shortcut(root, "Startup", "Startup")
}

pub fn fix_pythonw_launcher(root: &Path) -> FixPythonw {
    let pyvenv_cfg = root.join(".venv").join("pyvenv.cfg");
    let pyw_target = root.join(".venv").join("Scripts").join("pythonw.exe");
    let Some(home) = read_pyvenv_home(&pyvenv_cfg) else {
        return FixPythonw {
            status: "skipped",
            message: format!("Could not read home from {}", pyvenv_cfg.display()),
            details: Vec::new(),
        };
    };
    let pyw_source = home.join("pythonw.exe");
    if !pyw_source.is_file() {
        return FixPythonw {
            status: "skipped",
            message: format!("Managed pythonw.exe not found: {}", pyw_source.display()),
            details: Vec::new(),
        };
    }
    if read_pe_subsystem(&pyw_source) != Some(PE_SUBSYSTEM_GUI) {
        return FixPythonw {
            status: "skipped",
            message: format!(
                "Managed pythonw.exe is not a GUI launcher: {}",
                format_launcher_info(&pyw_source)
            ),
            details: Vec::new(),
        };
    }
    if !pyw_target.is_file() {
        return FixPythonw {
            status: "skipped",
            message: format!("venv pythonw.exe not found: {}", pyw_target.display()),
            details: Vec::new(),
        };
    }
    let mut details = vec![format!("Before: {}", format_launcher_info(&pyw_target))];
    if read_pe_subsystem(&pyw_target) == Some(PE_SUBSYSTEM_GUI) {
        return FixPythonw {
            status: "already_ok",
            message: "pythonw.exe already uses the GUI subsystem".into(),
            details,
        };
    }
    let broken = pyw_target.with_file_name("pythonw.exe.broken");
    let _ = std::fs::remove_file(&broken);
    let _ = std::fs::remove_file(pyw_target.with_file_name("pythonw.exe.broken.old"));
    if let Err(err) = std::fs::copy(&pyw_source, &pyw_target) {
        if std::fs::rename(&pyw_target, &broken).is_err() {
            return FixPythonw {
                status: "error",
                message: format!("Could not replace pythonw.exe: {err}"),
                details,
            };
        }
        if let Err(err) = std::fs::copy(&pyw_source, &pyw_target) {
            if broken.is_file() && !pyw_target.is_file() {
                let _ = std::fs::rename(&broken, &pyw_target);
            }
            return FixPythonw {
                status: "error",
                message: format!("Could not copy managed pythonw.exe into venv: {err}"),
                details,
            };
        }
    }
    details.push(format!("After: {}", format_launcher_info(&pyw_target)));
    if read_pe_subsystem(&pyw_target) != Some(PE_SUBSYSTEM_GUI) {
        return FixPythonw {
            status: "error",
            message: "pythonw.exe was copied but still does not use the GUI subsystem".into(),
            details,
        };
    }
    FixPythonw {
        status: "fixed",
        message: "Replaced console pythonw.exe with managed GUI launcher".into(),
        details,
    }
}

fn create_app_shortcut(root: &Path, folder_kind: &str, label: &str) -> Result<PathBuf, String> {
    if !cfg!(windows) {
        return Err(format!("{label} shortcut is only supported on Windows"));
    }
    let root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let pyw = root.join(".venv").join("Scripts").join("pythonw.exe");
    let launch_py = root.join("launch_tray.py");
    let main_py = root.join("src").join("harrix_swiss_knife").join("main.py");
    if !pyw.is_file() {
        return Err(format!("pythonw.exe not found: {}", pyw.display()));
    }
    let launcher = if launch_py.is_file() {
        launch_py
    } else if main_py.is_file() {
        main_py
    } else {
        return Err("Launcher not found (expected launch_tray.py or main.py)".into());
    };
    let destination = shell_folder(folder_kind)?;
    if !destination.is_dir() {
        return Err(format!(
            "{label} folder not found: {}",
            destination.display()
        ));
    }
    let final_lnk = destination.join(SHORTCUT_NAME);
    let staging = root.join("temp").join(".hsk_desktop_shortcut_build.lnk");
    let _ = std::fs::create_dir_all(staging.parent().unwrap_or(root.as_path()));
    let icon = resolve_icon(&root);
    write_shortcut(
        &staging,
        &pyw,
        &format!("\"{}\"", launcher.display()),
        &root,
        "Harrix Swiss Knife",
        icon.as_deref(),
    )?;
    if final_lnk.exists() {
        let _ = std::fs::remove_file(&final_lnk);
    }
    std::fs::rename(&staging, &final_lnk)
        .or_else(|_| {
            std::fs::copy(&staging, &final_lnk).map(|_| {
                let _ = std::fs::remove_file(&staging);
            })
        })
        .map_err(|err| {
            format!(
                "Could not create {} shortcut: {err}",
                label.to_ascii_lowercase()
            )
        })?;
    let _ = std::fs::remove_file(&staging);
    if !final_lnk.is_file() {
        return Err(format!(
            "Shortcut file was not created: {}",
            final_lnk.display()
        ));
    }
    Ok(final_lnk)
}

fn shell_folder(kind: &str) -> Result<PathBuf, String> {
    let script = format!(
        "[Environment]::GetFolderPath('{}')",
        if kind == "Startup" {
            "Startup"
        } else {
            "Desktop"
        }
    );
    let out = harrix_rslib::dev::run_powershell_script(&script).map_err(|err| err.to_string())?;
    let path = PathBuf::from(out.trim());
    if path.as_os_str().is_empty() {
        Err(format!("{kind} folder not found"))
    } else {
        Ok(path)
    }
}

fn write_shortcut(
    lnk: &Path,
    target: &Path,
    arguments: &str,
    working: &Path,
    description: &str,
    icon: Option<&str>,
) -> Result<(), String> {
    let icon_line = icon
        .map(|value| format!("$s.IconLocation = '{}'", ps_escape(value)))
        .unwrap_or_default();
    let script = format!(
        "$s = (New-Object -ComObject WScript.Shell).CreateShortcut('{}')\n\
         $s.TargetPath = '{}'\n\
         $s.Arguments = '{}'\n\
         $s.WorkingDirectory = '{}'\n\
         $s.WindowStyle = 1\n\
         $s.Description = '{}'\n\
         {icon_line}\n\
         $s.Save()\n",
        ps_escape(&lnk.display().to_string()),
        ps_escape(&target.display().to_string()),
        ps_escape(arguments),
        ps_escape(&working.display().to_string()),
        ps_escape(description),
    );
    harrix_rslib::dev::run_powershell_script(&script).map_err(|err| err.to_string())?;
    if lnk.is_file() {
        Ok(())
    } else {
        Err(format!("Shortcut file was not created: {}", lnk.display()))
    }
}

fn resolve_icon(root: &Path) -> Option<String> {
    for rel in ["src/harrix_swiss_knife/assets/app.ico", "img/icon.ico"] {
        let icon = root.join(rel);
        if icon.is_file() {
            return Some(format!("{},0", icon.display()));
        }
    }
    None
}

fn read_pe_subsystem(path: &Path) -> Option<u16> {
    let data = std::fs::read(path).ok()?;
    if data.len() < 64 {
        return None;
    }
    let pe_offset = u32::from_le_bytes(data[60..64].try_into().ok()?) as usize;
    let start = pe_offset.checked_add(92)?;
    if start + 2 > data.len() {
        return None;
    }
    Some(u16::from_le_bytes([data[start], data[start + 1]]))
}

fn read_pyvenv_home(path: &Path) -> Option<PathBuf> {
    let text = std::fs::read_to_string(path).ok()?;
    for line in text.lines() {
        let stripped = line.trim();
        if stripped.starts_with("home") {
            let value = stripped
                .split_once('=')
                .map(|(_, rest)| rest.trim())
                .unwrap_or("");
            if !value.is_empty() {
                return Some(PathBuf::from(value));
            }
        }
    }
    None
}

fn format_launcher_info(path: &Path) -> String {
    let size = path.metadata().map(|meta| meta.len()).unwrap_or(0);
    let subsystem = read_pe_subsystem(path)
        .map(|value| value.to_string())
        .unwrap_or_else(|| "unknown".into());
    format!("{} ({size} bytes, subsystem={subsystem})", path.display())
}

fn ps_escape(value: &str) -> String {
    value.replace('\'', "''")
}

pub fn which(name: &str) -> Option<PathBuf> {
    let output = proc::run(
        "where",
        &[name],
        None,
        None,
        Some(std::time::Duration::from_secs(10)),
    );
    output
        .stdout
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty() && Path::new(line).is_file())
        .map(PathBuf::from)
        .or_else(|| which_std(name))
}

fn which_std(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return Some(candidate);
        }
        if cfg!(windows) && !name.to_ascii_lowercase().ends_with(".exe") {
            let exe = dir.join(format!("{name}.exe"));
            if exe.is_file() {
                return Some(exe);
            }
        }
    }
    None
}
