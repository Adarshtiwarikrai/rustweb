use std::fs::OpenOptions;
use std::io::Write;
use std::sync::Mutex;
use std::time::Duration;
use std::thread;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    EnableWindow, GetActiveWindow, GetCapture, GetDoubleClickTime,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GA_ROOT, GetAncestor, GetClassNameW, GetForegroundWindow, GetWindowTextW ,
    HCBT_ACTIVATE, HCBT_DESTROYWND, HCBT_MINMAX,HCBT_CREATEWND, IsIconic, IsWindowVisible,
};

static LOG_MUTEX: Mutex<()> = Mutex::new(());

fn log_message(message: &str) {
    let _lock = LOG_MUTEX.lock().unwrap();
    if let Ok(mut file) = OpenOptions::new()
        .create(true)
        .append(true)
        .open("C:\\temp\\dayyyyyyyyyyy.txt")
    {
        let pid = unsafe { GetCurrentProcessId() };
        let _ = writeln!(file, "[PID:{}] {}", pid, message);
        let _ = file.flush();
    }
}

fn get_window_title(hwnd: HWND) -> String {
    unsafe {
        let mut title = [0u16; 256];
        let title_len = GetWindowTextW(hwnd, &mut title);
        if title_len > 0 {
            String::from_utf16_lossy(&title[..title_len as usize])
        } else {
            "<no title>".to_string()
        }
    }
}

fn is_interesting_window(hwnd: HWND) -> bool {
    unsafe {
        if hwnd.0.is_null() {
            return false;
        }

        // Ensure it's a top-level window
        let root = GetAncestor(hwnd, GA_ROOT);
        if root != hwnd {
            return false;
        }

        // Skip invisible/minimized
        if !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() {
            return false;
        }

        // Skip windows with empty titles
        let title = get_window_title(hwnd);
        if title.trim().is_empty() || title == "<no title>" {
            return false;
        }

        // Filter out system windows by class
        let mut class_name = [0u16; 256];
        let len = GetClassNameW(hwnd, &mut class_name);
        if len > 0 {
            let cname = String::from_utf16_lossy(&class_name[..len as usize]);
            if cname.starts_with("Shell") || cname.starts_with("Progman") {
                return false;
            }
        }

        true
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn ShellHookProc(
    code: i32,
    w_param: WPARAM,
    l_param: LPARAM,
) -> LRESULT {
    // Cast hook constants to i32
    const HCBT_ACTIVATE_I32: i32 = HCBT_ACTIVATE as i32;
    const HCBT_DESTROYWND_I32: i32 = HCBT_DESTROYWND as i32;
    const HCBT_MINMAX_I32: i32 = HCBT_MINMAX as i32;
    const HCBT_CREATEWND_I32: i32 = HCBT_CREATEWND as i32;

    if code == HCBT_ACTIVATE_I32 || code == HCBT_DESTROYWND_I32 || code == HCBT_MINMAX_I32 || code == HCBT_CREATEWND_I32 {
        let hwnd = HWND(l_param.0 as *mut _);
        let e = unsafe { GetActiveWindow() };
        if is_interesting_window(e) {
            let title = get_window_title(e);

            if code == HCBT_CREATEWND.try_into().unwrap() {
                

                log_message(&format!(
                    "SHELL: Window Created - '{}' (HWND: {:?})",
                    title, hwnd.0
                ));
            } else if code == HCBT_DESTROYWND.try_into().unwrap() {
                log_message(&format!(
                    "SHELL: Window destroyed - '{}' (HWND: {:?})",
                    title, hwnd.0
                ));
            } else if code == HCBT_MINMAX.try_into().unwrap() {
                log_message(&format!(
                    "SHELL: Window MinMax - '{}' (HWND: {:?})",
                    title, hwnd.0
                ));
            }
        }
    }

    CallNextHookEx(None, code, w_param, l_param)
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn DllMain(
    _hinst_dll: windows::Win32::Foundation::HINSTANCE,
    _fdw_reason: u32,
    _reserved: *mut core::ffi::c_void,
) -> i32 {
    1
}
