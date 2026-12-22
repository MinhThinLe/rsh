use std::path::Path;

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

    const BUFFER_LEN: u32 = 1024;

    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if handle.is_null() {
        return String::new();
    }

    let mut buffer = [0u16; BUFFER_LEN as usize];
    let mut size = BUFFER_LEN;
    let success =
        unsafe { QueryFullProcessImageNameW(handle, 0, buffer.as_mut_ptr(), &raw mut size) };
    unsafe {
        CloseHandle(handle);
    }

    if success == 0 {
        return String::new();
    }

    let len = (size as usize).min(buffer.len());
    let os_path = OsString::from_wide(&buffer[..len]);
    Path::new(&os_path)
        .file_name()
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned())
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
pub const fn get_process_name(_pid: u32) -> String {
    String::new()
}

pub fn change_directory(dest_dir: impl AsRef<Path>) {
    if let Err(e) = std::env::set_current_dir(dest_dir) {
        println!("{e}");
    }
}
