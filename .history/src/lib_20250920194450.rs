use std::fs::OpenOptions;
use std::io::Write;
use std::sync::Mutex;
use std::thread;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::HWND;
use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetForegroundWindow, GetWindowTextW, HCBT_ACTIVATE, HCBT_DESTROYWND,
    HCBT_MINMAX, HSHELL_ACCESSIBILITYSTATE, HSHELL_ACTIVATESHELLWINDOW, HSHELL_APPCOMMAND,
    HSHELL_ENDTASK, HSHELL_GETMINRECT, HSHELL_LANGUAGE, HSHELL_REDRAW, HSHELL_SYSMENU,
    HSHELL_TASKMAN, HSHELL_WINDOWACTIVATED, HSHELL_WINDOWCREATED, HSHELL_WINDOWDESTROYED,
    IsWindowVisible,  GetAncestor, GetClassNameW, GA_ROOT, IsIconic
};

static LOG_MUTEX: Mutex<()> = Mutex::new(());

fn log_message(message: &str) {
    let _lock = LOG_MUTEX.lock().unwrap();
    if let Ok(mut file) = OpenOptions::new()
        .create(true)
        .append(true)
        .open("C:\\temp\\sssuuunday.txt")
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
        // 1. Skip null or invalid
        if hwnd.0.is_null() {
            return false;
        }

        // 2. Must be visible
        if !IsWindowVisible(hwnd).as_bool() {
            return false;
        }

        // 3. Skip minimized windows
        if IsIconic(hwnd).as_bool() {
            return false;
        }

        // 4. Ensure it's a top-level window (root, not a child control)
        let root = GetAncestor(hwnd, GA_ROOT);
        if root != hwnd {
            return false;
        }

        // 5. Skip windows with empty titles
        let title = get_window_title(hwnd);
        if title.trim().is_empty() || title == "<no title>" {
            return false;
        }

        // 6. (Optional) Filter by class name to avoid system UI
        let mut class_name = [0u16; 256];
        let len = GetClassNameW(hwnd, &mut class_name);
        if len > 0 {
            let cname = String::from_utf16_lossy(&class_name[..len as usize]);
            if cname.starts_with("Shell_") || cname.starts_with("Progman") {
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
    if code >= 0 {
        let hwnd = HWND(l_param.0 as *mut core::ffi::c_void);
        let val = unsafe { IsWindowVisible(hwnd) };
        let e = unsafe { GetForegroundWindow() };
        let title = get_window_title(e);

        log_message(&format!(
            "SHELL: println window - {} (HWND: {:?})",
            val.as_bool(),
            hwnd.0
        ));
        let ans = val.as_bool();
        if is_interesting_window(hwnd) {
        if code == HCBT_ACTIVATE.try_into().unwrap() {
            thread::sleep(Duration::from_secs(20));
            let title = get_window_title(e);

            log_message(&format!(
                "SHELL: Window Created - '{}' (HWND: {:?})",
                title, hwnd.0
            ));
        } else if code == HCBT_DESTROYWND.try_into().unwrap() {
            let title = get_window_title(e);

            log_message(&format!(
                "SHELL: Window destroyed - '{}' (HWND: {:?})",
                title, hwnd.0
            ));
        } else if code == HCBT_MINMAX.try_into().unwrap() {
            let title = get_window_title(e);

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
    fdw_reason: u32,
    _reserved: *mut core::ffi::c_void,
) -> i32 {
    let pid = GetCurrentProcessId();

    1
}
