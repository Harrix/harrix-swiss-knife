//! Save dialog with a file-type list, and the desktop folder.
//!
//! GPUI's own save prompt has no filters, and two formats may share a suffix.

use std::path::{Path, PathBuf};

use windows::core::{HSTRING, PCWSTR};
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_INPROC_SERVER,
    COINIT_APARTMENTTHREADED,
};
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::{
    FOLDERID_Desktop, FileSaveDialog, IFileSaveDialog, IShellItem, SHCreateItemFromParsingName,
    SHGetKnownFolderPath, KF_FLAG_DEFAULT, SIGDN_FILESYSPATH,
};

/// One file type: label and pattern such as `*.png`.
pub type Filter<'a> = (&'a str, &'a str);

/// What the dialog opens with.
pub struct SaveRequest<'a> {
    pub owner: Option<isize>,
    pub title: &'a str,
    pub folder: Option<&'a Path>,
    pub name: &'a str,
    pub filters: &'a [Filter<'a>],
    pub selected: usize,
}

/// Ask for a file name. Returns the path and the chosen filter.
///
/// Blocks until the dialog closes, so call it from a background thread.
pub fn ask_save_path(request: &SaveRequest<'_>) -> Option<(PathBuf, usize)> {
    unsafe {
        let started = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
        let result = show(request);
        if started {
            CoUninitialize();
        }
        result
    }
}

unsafe fn show(request: &SaveRequest<'_>) -> Option<(PathBuf, usize)> {
    let dialog: IFileSaveDialog =
        CoCreateInstance(&FileSaveDialog, None, CLSCTX_INPROC_SERVER).ok()?;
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
    let _ = dialog.SetTitle(&HSTRING::from(request.title));
    if !specs.is_empty() {
        let _ = dialog.SetFileTypes(&specs);
        let _ = dialog.SetFileTypeIndex(request.selected as u32 + 1);
        // Any default suffix makes Windows follow the selected file type.
        let suffix = request.filters.get(request.selected)?.1;
        let suffix = suffix.trim_start_matches("*.");
        let _ = dialog.SetDefaultExtension(&HSTRING::from(suffix));
    }
    let _ = dialog.SetFileName(&HSTRING::from(request.name));
    if let Some(folder) = request.folder {
        let folder = HSTRING::from(folder.as_os_str());
        if let Ok(item) = SHCreateItemFromParsingName::<_, _, IShellItem>(&folder, None) {
            let _ = dialog.SetFolder(&item);
        }
    }
    let owner = request.owner.map(|raw| HWND(raw as *mut _));
    dialog.Show(owner).ok()?;
    let name = dialog
        .GetResult()
        .ok()?
        .GetDisplayName(SIGDN_FILESYSPATH)
        .ok()?;
    let path = name.to_string().ok().map(PathBuf::from);
    CoTaskMemFree(Some(name.0 as *const _));
    let selected = dialog.GetFileTypeIndex().map_or(1, |index| index.max(1));
    Some((path?, selected as usize - 1))
}

/// The user's desktop folder, also when it is redirected to a cloud drive.
pub fn desktop_dir() -> Option<PathBuf> {
    unsafe {
        let name = SHGetKnownFolderPath(&FOLDERID_Desktop, KF_FLAG_DEFAULT, None).ok()?;
        let path = name.to_string().ok().map(PathBuf::from);
        CoTaskMemFree(Some(name.0 as *const _));
        path
    }
}

/// Local time for a file or folder name: `2026-12-31_23-59-59`.
pub fn local_stamp() -> String {
    let now = unsafe { GetLocalTime() };
    format!(
        "{:04}-{:02}-{:02}_{:02}-{:02}-{:02}",
        now.wYear, now.wMonth, now.wDay, now.wHour, now.wMinute, now.wSecond
    )
}

/// Local calendar date: year, month, day.
pub fn local_date() -> (u16, u16, u16) {
    let now = unsafe { GetLocalTime() };
    (now.wYear, now.wMonth, now.wDay)
}
