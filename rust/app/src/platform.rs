//! Small OS helpers: global cursor position, monitor work area, autostart.

#[cfg(windows)]
pub fn global_cursor() -> Option<(f64, f64)> {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos;
    let mut point = POINT { x: 0, y: 0 };
    // SAFETY: GetCursorPos only writes to the POINT we own and needs no other setup.
    if unsafe { GetCursorPos(&mut point) } != 0 {
        Some((point.x as f64, point.y as f64))
    } else {
        None
    }
}

#[cfg(not(windows))]
pub fn global_cursor() -> Option<(f64, f64)> {
    None
}

#[cfg(windows)]
pub fn monitor_work_area_at(x: i32, y: i32) -> Option<(f64, f64, f64, f64)> {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint,
    };
    let point = POINT { x, y };
    // SAFETY: both calls only read the point and write into info, which we size correctly.
    unsafe {
        let monitor = MonitorFromPoint(point, MONITOR_DEFAULTTONEAREST);
        let mut info: MONITORINFO = std::mem::zeroed();
        info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(monitor, &mut info) != 0 {
            let work = info.rcWork;
            return Some((
                work.left as f64,
                work.top as f64,
                (work.right - work.left) as f64,
                (work.bottom - work.top) as f64,
            ));
        }
    }
    None
}

#[cfg(not(windows))]
pub fn monitor_work_area_at(_x: i32, _y: i32) -> Option<(f64, f64, f64, f64)> {
    None
}

/// Strip the Windows 11 border/rounding from the overlay window so no rim
/// or corner artifact shows around the transparent pet.
#[cfg(windows)]
pub fn setup_overlay_window(hwnd: isize) {
    use windows_sys::Win32::Graphics::Dwm::{
        DWMWA_BORDER_COLOR, DWMWA_WINDOW_CORNER_PREFERENCE, DwmSetWindowAttribute,
    };
    const DWMWCP_DONOTROUND: u32 = 1;
    const DWMWA_COLOR_NONE: u32 = 0xFFFF_FFFE;
    // SAFETY: hwnd is a live window handle owned by this process; the attribute
    // pointers reference stack values with their documented sizes.
    unsafe {
        DwmSetWindowAttribute(hwnd as _, DWMWA_WINDOW_CORNER_PREFERENCE as u32, &DWMWCP_DONOTROUND as *const _ as _, 4);
        DwmSetWindowAttribute(hwnd as _, DWMWA_BORDER_COLOR as u32, &DWMWA_COLOR_NONE as *const _ as _, 4);
    }
}

#[cfg(not(windows))]
pub fn setup_overlay_window(_hwnd: isize) {}

#[cfg(windows)]
pub fn set_autostart(enabled: bool) -> bool {
    use winreg::RegKey;
    use winreg::enums::HKEY_CURRENT_USER;
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let run_path = r"Software\Microsoft\Windows\CurrentVersion\Run";
    match hkcu.open_subkey_with_flags(run_path, winreg::enums::KEY_SET_VALUE | winreg::enums::KEY_QUERY_VALUE) {
        Ok(key) => {
            if enabled {
                let exe = std::env::current_exe().unwrap_or_default();
                key.set_value("Clawd", &format!("\"{}\"", exe.display())).is_ok()
            } else {
                let _ = key.delete_value("Clawd");
                true
            }
        }
        Err(_) => false,
    }
}

#[cfg(not(windows))]
pub fn set_autostart(enabled: bool) -> bool {
    let home = std::env::var_os("HOME").map(std::path::PathBuf::from).unwrap_or_default();
    let autostart_dir = home.join(".config").join("autostart");
    let desktop = autostart_dir.join("clawd.desktop");
    if enabled {
        let _ = std::fs::create_dir_all(&autostart_dir);
        let exe = std::env::current_exe().unwrap_or_default();
        std::fs::write(
            desktop,
            format!("[Desktop Entry]\nType=Application\nName=Clawd\nExec={}\nX-GNOME-Autostart-enabled=true\n", exe.display()),
        )
        .is_ok()
    } else {
        let _ = std::fs::remove_file(desktop);
        true
    }
}
