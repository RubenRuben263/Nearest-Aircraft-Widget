use macroquad::prelude::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const WIDTH: i32 = 600;
const HEIGHT: i32 = 120;

pub fn window_conf() -> Conf {
    Conf {
        window_title: "Flight Visualizer".to_string(),
        window_width: WIDTH,
        window_height: HEIGHT,
        window_resizable: false,
        ..Default::default()
    }
}

#[cfg(windows)]
pub fn make_overlay() {
    let title: Vec<u16> = "Flight Visualizer".to_string().encode_utf16().chain(Some(0)).collect();

    unsafe {
        let hwnd = FindWindowW(std::ptr::null(), title.as_ptr());
        if hwnd.is_null() {
            return;
        }

        SetWindowLongPtrW(hwnd, GWL_STYLE, (WS_POPUP | WS_VISIBLE) as isize);

        let screen_height = GetSystemMetrics(SM_CYSCREEN);

        SetWindowPos(
            hwnd,
            HWND_TOPMOST,
            0,
            screen_height - HEIGHT,
            WIDTH,
            HEIGHT,
            SWP_FRAMECHANGED | SWP_SHOWWINDOW,
        );
    }
}

#[cfg(windows)]
pub fn keep_on_top() {
    use windows_sys::Win32::Graphics::Gdi::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    let title: Vec<u16> = "Flight Visualizer".encode_utf16().chain(Some(0)).collect();

    unsafe {
        let hwnd = FindWindowW(std::ptr::null(), title.as_ptr());
        if hwnd.is_null() {
            return;
        }

        let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        let mut info: MONITORINFO = std::mem::zeroed();
        info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(monitor, &mut info) == 0 {
            return;
        }

        // rcMonitor includes the taskbar; rcWork would exclude it
        SetWindowPos(
            hwnd,
            HWND_TOPMOST,
            info.rcMonitor.left,
            info.rcMonitor.bottom - HEIGHT,
            WIDTH,
            HEIGHT,
            SWP_NOACTIVATE,
        );
    }
}