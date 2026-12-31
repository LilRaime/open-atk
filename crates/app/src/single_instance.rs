/* Single-instance guard so relaunching OpenATK activates the running window instead of duplicating processes. */

#[cfg(windows)]
pub struct InstanceGuard {
    handle: *mut std::ffi::c_void,
}

#[cfg(windows)]
impl Drop for InstanceGuard {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            unsafe {
                windows_impl::CloseHandle(self.handle);
            }
        }
    }
}

#[cfg(windows)]
mod windows_impl {
    use std::os::windows::ffi::OsStrExt;

    const ERROR_ALREADY_EXISTS: u32 = 183;

    #[link(name = "kernel32")]
    extern "system" {
        fn CreateMutexW(
            lp_mutex_attributes: *mut std::ffi::c_void,
            b_initial_owner: i32,
            lp_name: *const u16,
        ) -> *mut std::ffi::c_void;
        fn GetLastError() -> u32;
        pub fn CloseHandle(h_object: *mut std::ffi::c_void) -> i32;
    }

    extern "system" {
        fn FindWindowW(
            lp_class_name: *const u16,
            lp_window_name: *const u16,
        ) -> *mut std::ffi::c_void;
        fn PostMessageW(
            h_wnd: *mut std::ffi::c_void,
            msg: u32,
            w_param: usize,
            l_param: isize,
        ) -> i32;
    }

    fn to_wide(s: &str) -> Vec<u16> {
        std::ffi::OsStr::new(s)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    }

    pub fn acquire_or_activate() -> Option<super::InstanceGuard> {
        let mutex_name = to_wide("Local\\OpenATK_SingleInstance_Mutex");
        unsafe {
            let handle = CreateMutexW(std::ptr::null_mut(), 0, mutex_name.as_ptr());
            if handle.is_null() {
                /* Fail open if the OS refuses to create the mutex */
                return Some(super::InstanceGuard {
                    handle: std::ptr::null_mut(),
                });
            }
            if GetLastError() == ERROR_ALREADY_EXISTS {
                let _ = CloseHandle(handle);
                let class_name = to_wide("AtkControlTrayClass");
                let window_name = to_wide("AtkControlTrayWindow");
                let tray_hwnd = FindWindowW(class_name.as_ptr(), window_name.as_ptr());
                if !tray_hwnd.is_null() {
                    let _ = PostMessageW(tray_hwnd, crate::tray::WM_TRAY_RESTORE_IPC, 0, 0);
                }
                return None;
            }
            Some(super::InstanceGuard { handle })
        }
    }
}

#[cfg(windows)]
pub fn acquire_or_activate() -> Option<InstanceGuard> {
    windows_impl::acquire_or_activate()
}

#[cfg(not(windows))]
pub struct InstanceGuard {
    socket_path: std::path::PathBuf,
}

#[cfg(not(windows))]
impl Drop for InstanceGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.socket_path);
    }
}

#[cfg(not(windows))]
pub fn acquire_or_activate() -> Option<InstanceGuard> {
    use std::io::Write;
    use std::os::unix::net::{UnixListener, UnixStream};

    let socket_path = std::env::var_os("XDG_RUNTIME_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from("/tmp"))
        .join("open-atk.sock");

    if let Ok(mut stream) = UnixStream::connect(&socket_path) {
        let _ = stream.write_all(b"SHOW");
        return None;
    }

    let _ = std::fs::remove_file(&socket_path);
    if let Ok(listener) = UnixListener::bind(&socket_path) {
        std::thread::spawn(move || {
            for incoming in listener.incoming().flatten() {
                drop(incoming);
                crate::tray::request_restore_window();
            }
        });
    }

    Some(InstanceGuard { socket_path })
}
