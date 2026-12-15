use std::path::Path;
use std::process::Command;

#[cfg(target_os = "windows")]
pub const LINE_ENDING: &[u8] = b"\r\n";

#[cfg(not(target_os = "windows"))]
pub const LINE_ENDING: &[u8] = b"\n";

#[cfg(target_os = "linux")]
pub fn get_process_name(pid: u32) -> String {
    use std::fs;

    let string = fs::read_to_string(format!("/proc/{pid}/comm")).unwrap_or_default();
    string.trim().to_string()
}

#[cfg(target_os = "windows")]
pub fn get_process_name(pid: u32) -> String {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;

    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{
        OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
    };

    const BUFFER_LEN: usize = 1024;

    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if handle.is_null() {
        return String::new();
    }

    let mut buffer = [0u16; BUFFER_LEN];
    let mut size = u32::try_from(BUFFER_LEN).unwrap_or(u32::MAX);
    let success =
        unsafe { QueryFullProcessImageNameW(handle, 0, buffer.as_mut_ptr(), &raw mut size) };
    unsafe {
        CloseHandle(handle);
    }

    if success == 0 {
        return String::new();
    }

    let len = usize::try_from(size).unwrap_or(0).min(BUFFER_LEN);
    let os_path = OsString::from_wide(&buffer[..len]);
    Path::new(&os_path)
        .file_name()
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned())
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
pub const fn get_process_name(_pid: u32) -> String {
    String::new()
}

#[cfg(target_os = "windows")]
pub fn configure_background_command(command: &mut Command) {
    use std::os::windows::process::CommandExt;

    use windows_sys::Win32::System::Threading::CREATE_NEW_PROCESS_GROUP;

    command.creation_flags(CREATE_NEW_PROCESS_GROUP);
}

#[cfg(not(target_os = "windows"))]
pub const fn configure_background_command(_command: &mut Command) {}

#[cfg(target_os = "windows")]
pub fn is_windows_cmd_builtin(command: &str) -> bool {
    const CMD_BUILTINS: &[&str] = &[
        "assoc", "cls", "color", "copy", "date", "del", "dir", "echo", "erase", "ftype", "md",
        "mkdir", "mklink", "move", "rd", "ren", "rename", "rmdir", "set", "time", "title", "type",
        "ver", "vol",
    ];

    CMD_BUILTINS
        .iter()
        .any(|builtin| builtin.eq_ignore_ascii_case(command))
}

pub fn change_directory(dest_dir: impl AsRef<Path>) {
    if let Err(e) = std::env::set_current_dir(dest_dir) {
        println!("{e}");
    }
}
