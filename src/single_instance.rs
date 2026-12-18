//! Ensures only one instance of the application runs at a time.

#[cfg(windows)]
mod platform {
    use std::ffi::c_void;
    use std::ptr;
    use std::sync::OnceLock;

    type Handle = *mut c_void;

    const ERROR_ALREADY_EXISTS: u32 = 183;
    const MB_OK: u32 = 0x0000_0000;
    const MB_ICONWARNING: u32 = 0x0000_0030;
    const MB_SETFOREGROUND: u32 = 0x0001_0000;
    const MB_TOPMOST: u32 = 0x0004_0000;

    #[link(name = "kernel32")]
    extern "system" {
        fn CreateMutexW(
            lp_mutex_attributes: *mut c_void,
            b_initial_owner: i32,
            lp_name: *const u16,
        ) -> Handle;
        fn GetLastError() -> u32;
        fn SetLastError(error: u32);
        fn CloseHandle(h_object: Handle) -> i32;
    }

    #[link(name = "user32")]
    extern "system" {
        fn MessageBoxW(
            hwnd: *mut c_void,
            lp_text: *const u16,
            lp_caption: *const u16,
            u_type: u32,
        ) -> i32;
    }

    static MUTEX_HANDLE: OnceLock<usize> = OnceLock::new();

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    pub fn ensure_single_instance() -> bool {
        let mutex_name = wide(r"Local\CustomDiscordRpcSingleInstance");
        let handle = unsafe {
            SetLastError(0);
            CreateMutexW(ptr::null_mut(), 0, mutex_name.as_ptr())
        };

        if handle.is_null() {
            // If the OS mutex could not be created, do not prevent startup.
            return true;
        }

        let already_running = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
        if already_running {
            unsafe {
                CloseHandle(handle);
                let text = wide(
                    "Custom Discord RPC is already running.\n\
                     Only one instance can be opened at a time.",
                );
                let caption = wide("Custom Discord RPC");
                MessageBoxW(
                    ptr::null_mut(),
                    text.as_ptr(),
                    caption.as_ptr(),
                    MB_OK | MB_ICONWARNING | MB_SETFOREGROUND | MB_TOPMOST,
                );
            }
            false
        } else {
            // Keep the mutex handle alive for the entire process lifetime.
            let _ = MUTEX_HANDLE.set(handle as usize);
            true
        }
    }
}

#[cfg(not(windows))]
mod platform {
    pub fn ensure_single_instance() -> bool {
        true
    }
}

pub fn ensure_single_instance() -> bool {
    platform::ensure_single_instance()
}
