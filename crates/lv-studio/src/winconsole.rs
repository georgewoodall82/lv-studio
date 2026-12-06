//! Windows only: the executable is built for the GUI subsystem (no console window), so a shell that
//! starts `lv-studio export ...` has no stdout/stderr to write to. Reconnect them to the parent console
//! when they are missing. Redirected output (pipes, files) is left alone. No-op on other platforms.

#[cfg(not(windows))]
pub fn attach() {}

#[cfg(windows)]
pub fn attach() {
    use std::ffi::c_void;
    use std::fs::OpenOptions;
    use std::os::windows::io::IntoRawHandle;

    extern "system" {
        fn AttachConsole(process_id: u32) -> i32;
        fn GetStdHandle(std_handle: u32) -> *mut c_void;
        fn SetStdHandle(std_handle: u32, handle: *mut c_void) -> i32;
    }
    const ATTACH_PARENT_PROCESS: u32 = u32::MAX;
    const STD_INPUT_HANDLE: u32 = -10i32 as u32;
    const STD_OUTPUT_HANDLE: u32 = -11i32 as u32;
    const STD_ERROR_HANDLE: u32 = -12i32 as u32;

    let missing = |h: *mut c_void| h.is_null() || h as isize == -1;
    unsafe {
        let (out, err) = (GetStdHandle(STD_OUTPUT_HANDLE), GetStdHandle(STD_ERROR_HANDLE));
        if !missing(out) && !missing(err) {
            return; // redirected, or already attached
        }
        if AttachConsole(ATTACH_PARENT_PROCESS) == 0 {
            return; // started from Explorer: no console to attach to
        }
        let mut conout = || OpenOptions::new().write(true).open("CONOUT$").ok().map(|f| f.into_raw_handle());
        if missing(out) {
            if let Some(h) = conout() {
                SetStdHandle(STD_OUTPUT_HANDLE, h);
            }
        }
        if missing(err) {
            if let Some(h) = conout() {
                SetStdHandle(STD_ERROR_HANDLE, h);
            }
        }
        if missing(GetStdHandle(STD_INPUT_HANDLE)) {
            if let Ok(f) = OpenOptions::new().read(true).open("CONIN$") {
                SetStdHandle(STD_INPUT_HANDLE, f.into_raw_handle());
            }
        }
    }
}
