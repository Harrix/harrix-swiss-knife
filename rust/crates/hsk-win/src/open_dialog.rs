//! Open dialog that starts in a given folder and can filter file types.
//!
//! GPUI's own path prompt has neither a start folder nor filters.

use std::path::{Path, PathBuf};

use windows::core::{HSTRING, PCWSTR};
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_INPROC_SERVER,
    COINIT_APARTMENTTHREADED,
};
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::{
    FileOpenDialog, IFileOpenDialog, IShellItem, SHCreateItemFromParsingName, FOS_ALLOWMULTISELECT,
    FOS_FORCEFILESYSTEM, FOS_PICKFOLDERS, SIGDN_FILESYSPATH,
};

use crate::save_dialog::Filter;

/// What the dialog opens with.
pub struct OpenRequest<'a> {
    pub owner: Option<isize>,
    pub title: &'a str,
    /// Start folder. A missing folder leaves the choice to Windows.
    pub folder: Option<&'a Path>,
    /// Pick a folder instead of a file.
    pub pick_folder: bool,
    /// Allow several files.
    pub multiple: bool,
    pub filters: &'a [Filter<'a>],
}

/// Ask for existing files or a folder. Returns nothing on cancel.
///
/// Blocks until the dialog closes, so call it from a background thread.
pub fn ask_open_paths(request: &OpenRequest<'_>) -> Vec<PathBuf> {
    unsafe {
        let started = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
        let result = show(request).unwrap_or_default();
        if started {
            CoUninitialize();
        }
        result
    }
}

unsafe fn show(request: &OpenRequest<'_>) -> Option<Vec<PathBuf>> {
    let dialog: IFileOpenDialog =
        CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
    let mut options = dialog.GetOptions().ok()? | FOS_FORCEFILESYSTEM;
    if request.pick_folder {
        options |= FOS_PICKFOLDERS;
    }
    if request.multiple {
        options |= FOS_ALLOWMULTISELECT;
    }
    dialog.SetOptions(options).ok()?;
    let _ = dialog.SetTitle(&HSTRING::from(request.title));
    let texts: Vec<(HSTRING, HSTRING)> = request
        .filters
        .iter()
        .map(|(label, pattern)| (HSTRING::from(*label), HSTRING::from(*pattern)))
        .collect();
    let specs: Vec<COMDLG_FILTERSPEC> = texts
        .iter()
        .map(|(label, pattern)| COMDLG_FILTERSPEC {
            pszName: PCWSTR(label.as_ptr()),
            pszSpec: PCWSTR(pattern.as_ptr()),
        })
        .collect();
    if !specs.is_empty() {
        let _ = dialog.SetFileTypes(&specs);
    }
    if let Some(folder) = request.folder {
        // The shell parser accepts only backslashes.
        let folder = HSTRING::from(folder.to_string_lossy().replace('/', "\\"));
        if let Ok(item) = SHCreateItemFromParsingName::<_, _, IShellItem>(&folder, None) {
            let _ = dialog.SetFolder(&item);
        }
    }
    let owner = request.owner.map(|raw| HWND(raw as *mut _));
    dialog.Show(owner).ok()?;
    let items = dialog.GetResults().ok()?;
    let count = items.GetCount().ok()?;
    let mut paths = Vec::new();
    for index in 0..count {
        let name = items
            .GetItemAt(index)
            .ok()?
            .GetDisplayName(SIGDN_FILESYSPATH)
            .ok()?;
        paths.extend(name.to_string().ok().map(PathBuf::from));
        CoTaskMemFree(Some(name.0 as *const _));
    }
    Some(paths)
}
