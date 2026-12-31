/* Non-blocking native file dialogs for JSON profile and macro export/import. */

use std::path::PathBuf;
use std::sync::mpsc::Sender;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileDialogKind {
    ExportProfile,
    ImportProfile,
    ExportMacros,
    ImportMacros,
}

#[derive(Debug, Clone)]
pub struct FileDialogResult {
    pub kind: FileDialogKind,
    pub path: Option<PathBuf>,
}

/* Spawns a background thread to show the OS file picker without blocking egui frames */
pub fn spawn_file_dialog(kind: FileDialogKind, default_name: &str, tx: Sender<FileDialogResult>) {
    let default_name = default_name.to_string();
    std::thread::spawn(move || {
        let path = pick_file_blocking(kind, &default_name);
        let _ = tx.send(FileDialogResult { kind, path });
        crate::worker::wake_ui();
    });
}

fn is_save_dialog(kind: FileDialogKind) -> bool {
    matches!(
        kind,
        FileDialogKind::ExportProfile | FileDialogKind::ExportMacros
    )
}

#[cfg(windows)]
fn pick_file_blocking(kind: FileDialogKind, default_name: &str) -> Option<PathBuf> {
    use std::os::windows::ffi::{OsStrExt, OsStringExt};

    #[repr(C)]
    #[allow(non_snake_case, clippy::upper_case_acronyms)]
    struct OPENFILENAMEW {
        lStructSize: u32,
        hwndOwner: *mut std::ffi::c_void,
        hInstance: *mut std::ffi::c_void,
        lpstrFilter: *const u16,
        lpstrCustomFilter: *mut u16,
        nMaxCustFilter: u32,
        nFilterIndex: u32,
        lpstrFile: *mut u16,
        nMaxFile: u32,
        lpstrFileTitle: *mut u16,
        nMaxFileTitle: u32,
        lpstrInitialDir: *const u16,
        lpstrTitle: *const u16,
        Flags: u32,
        nFileOffset: u16,
        nFileExtension: u16,
        lpstrDefExt: *const u16,
        lCustData: isize,
        lpfnHook: *mut std::ffi::c_void,
        lpTemplateName: *const u16,
        pvReserved: *mut std::ffi::c_void,
        dwReserved: u32,
        FlagsEx: u32,
    }

    const OFN_OVERWRITEPROMPT: u32 = 0x0000_0002;
    const OFN_NOCHANGEDIR: u32 = 0x0000_0008;
    const OFN_PATHMUSTEXIST: u32 = 0x0000_0800;
    const OFN_FILEMUSTEXIST: u32 = 0x0000_1000;

    #[link(name = "comdlg32")]
    extern "system" {
        fn GetOpenFileNameW(lpofn: *mut OPENFILENAMEW) -> i32;
        fn GetSaveFileNameW(lpofn: *mut OPENFILENAMEW) -> i32;
    }

    let to_wide = |s: &str| -> Vec<u16> {
        std::ffi::OsStr::new(s)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    };

    let filter: Vec<u16> = "JSON Files (*.json)\0*.json\0All Files (*.*)\0*.*\0\0"
        .encode_utf16()
        .collect();
    let def_ext = to_wide("json");
    let title = to_wide(match kind {
        FileDialogKind::ExportProfile => "Export Hardware Profile",
        FileDialogKind::ImportProfile => "Import Hardware Profile",
        FileDialogKind::ExportMacros => "Export Macros",
        FileDialogKind::ImportMacros => "Import Macros",
    });

    let mut file_buf = vec![0u16; 1024];
    let save = is_save_dialog(kind);
    if save && !default_name.is_empty() {
        let initial = to_wide(default_name);
        let copy_len = initial.len().min(file_buf.len() - 1);
        file_buf[..copy_len].copy_from_slice(&initial[..copy_len]);
    }

    let flags = if save {
        OFN_NOCHANGEDIR | OFN_PATHMUSTEXIST | OFN_OVERWRITEPROMPT
    } else {
        OFN_NOCHANGEDIR | OFN_PATHMUSTEXIST | OFN_FILEMUSTEXIST
    };

    let mut ofn: OPENFILENAMEW = unsafe { std::mem::zeroed() };
    ofn.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
    ofn.hwndOwner = std::ptr::null_mut();
    ofn.lpstrFilter = filter.as_ptr();
    ofn.nFilterIndex = 1;
    ofn.lpstrFile = file_buf.as_mut_ptr();
    ofn.nMaxFile = file_buf.len() as u32;
    ofn.lpstrTitle = title.as_ptr();
    ofn.Flags = flags;
    ofn.lpstrDefExt = def_ext.as_ptr();

    let ok = unsafe {
        if save {
            GetSaveFileNameW(&mut ofn)
        } else {
            GetOpenFileNameW(&mut ofn)
        }
    };

    if ok == 0 {
        return None;
    }
    let nul_pos = file_buf.iter().position(|&c| c == 0).unwrap_or(file_buf.len());
    if nul_pos == 0 {
        return None;
    }
    Some(PathBuf::from(std::ffi::OsString::from_wide(
        &file_buf[..nul_pos],
    )))
}

#[cfg(not(windows))]
fn pick_file_blocking(kind: FileDialogKind, default_name: &str) -> Option<PathBuf> {
    let save = is_save_dialog(kind);
    let title = match kind {
        FileDialogKind::ExportProfile => "Export Hardware Profile",
        FileDialogKind::ImportProfile => "Import Hardware Profile",
        FileDialogKind::ExportMacros => "Export Macros",
        FileDialogKind::ImportMacros => "Import Macros",
    };

    /* 1. Try zenity (GNOME / GTK) */
    let mut zenity = std::process::Command::new("zenity");
    zenity
        .arg("--file-selection")
        .arg(format!("--title={title}"))
        .arg("--file-filter=JSON files | *.json");
    if save {
        zenity
            .arg("--save")
            .arg("--confirm-overwrite")
            .arg(format!("--filename={default_name}"));
    }
    if let Ok(output) = zenity.output() {
        if output.status.success() {
            let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if !text.is_empty() {
                return Some(PathBuf::from(text));
            }
        }
        return None;
    }

    /* 2. Try kdialog (KDE) */
    let mut kdialog = std::process::Command::new("kdialog");
    if save {
        kdialog.args(["--getsavefilename", default_name, "*.json"]);
    } else {
        kdialog.args(["--getopenfilename", ".", "*.json"]);
    }
    if let Ok(output) = kdialog.output() {
        if output.status.success() {
            let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if !text.is_empty() {
                return Some(PathBuf::from(text));
            }
        }
        return None;
    }

    /* 3. Graceful fallback to app data directory when no desktop dialog helper is installed */
    Some(crate::preferences::app_data_dir().join(default_name))
}
