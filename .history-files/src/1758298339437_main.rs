use screenshots::Screen;
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::ptr::{self, null_mut};
use std::thread;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{HINSTANCE, HMODULE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Media::timeGetTime;
use windows::Win32::System::LibraryLoader::{GetModuleHandleA, GetModuleHandleW, LoadLibraryW};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    EnableWindow, GetActiveWindow, GetCapture, GetDoubleClickTime,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, CloseWindow, CWPSTRUCT, DestroyWindow, DispatchMessageA, GetDesktopWindow,
    GetForegroundWindow, GetMessageA, GetWindowRect, GetWindowTextA, GetWindowTextLengthA,
    HHOOK, IsZoomed, KBDLLHOOKSTRUCT, MSLLHOOKSTRUCT, MoveWindow, OpenIcon, SetForegroundWindow,
    SetWindowsHookExA, SetWindowsHookExW, SwitchToThisWindow, TranslateMessage,
    UnhookWindowsHookEx, WH_CALLWNDPROC, WH_CALLWNDPROCRET, WH_CBT, WH_FOREGROUNDIDLE,
    WH_KEYBOARD_LL, WH_MOUSE_LL, WH_MSGFILTER, WH_SYSMSGFILTER, WM_KEYDOWN,HOOKPROC,MSG
};
use windows::Win32::System::LibraryLoader::{LoadLibraryA, GetProcAddress};
use std::ffi::CString;
use windows::core::PCWSTR;
use windows::core::PCSTR;
static mut HOOK: HHOOK = HHOOK(ptr::null_mut());

unsafe extern "system" fn keyboard_call(code: i32, b: WPARAM, c: LPARAM) -> LRESULT {
    if code >= 0 {
        println!("code");
        let a = CallNextHookEx(Some(HOOK), code, b, c);
        let kb_struct = unsafe { *(c.0 as *const KBDLLHOOKSTRUCT) };
        println!("{:?},{:?},{:?}", a, b.0, c);

        if let Some(character) = std::char::from_u32(kb_struct.vkCode as u32) {
            println!(
                "The character is: {},{},{},{:?}",
                character, kb_struct.scanCode, kb_struct.time, kb_struct.flags
            );
            println!("The character is: {:?}", b.0 as u32);
        } else {
            println!("The u32 value is not a valid character.");
        }
        return a;
    }
    let a = CallNextHookEx(Some(HOOK), code, b, c);
    println!("{:?}", a);
    return a;
}
unsafe extern "system" fn mouse_call(code: i32, b: WPARAM, c: LPARAM) -> LRESULT {
    if code >= 0 {
        println!("mousecode");
        let a = CallNextHookEx(Some(HOOK), code, b, c);
        let kb_struct = unsafe { *(c.0 as *const MSLLHOOKSTRUCT) };
        println!("{:?},{:?},{:?}", a, b.0, c);

        println!(
            "The character is: {:?},jkl;{},{:?}",
            kb_struct.pt, kb_struct.time, kb_struct.flags
        );
        println!("The character is: {:?}", b.0 as u32);
    }
    let a = CallNextHookEx(Some(HOOK), code, b, c);
    println!("{:?}", a);
    return a;
}
unsafe extern "system" fn window_call(code: i32, b: WPARAM, c: LPARAM) -> LRESULT {
    if code >= 0 {
       
        let a = CallNextHookEx(Some(HOOK), code, b, c);
        let kb_struct = unsafe { *(c.0 as *const CWPSTRUCT) };
        println!("{:?},{:?},{:?}", a, b.0, c);

        println!("The character is: {:?}", kb_struct.message);
        println!("The character is: {:?}", b.0 as u32);
    }
    let a = CallNextHookEx(Some(HOOK), code, b, c);
    println!("{:?}", a);
    return a;
}


fn main() {
    let dll_name = to_wide_null(r"C:\Users\adars\rustweb\target\release\rustweb_lib.dll");
    let h_module: HMODULE = unsafe { LoadLibraryW(PCWSTR(dll_name.as_ptr())) }.unwrap();
    let h_instance: HINSTANCE = h_module.into();
    let r = unsafe {
        SetWindowsHookExW(WH_MSGFILTER, Some(window_call), Some(h_instance), 0)
            .expect("Failed to set hook")
    };
    let start = Instant::now();
    let screens = Screen::all().unwrap();
    thread::spawn(move || {
        for screen in screens {
        println!("capturer {screen:?}");
        let mut image = screen.capture().unwrap();
        image
            .save(format!("image/{}.png", screen.display_info.id))
            .unwrap();

        image = screen.capture_area(300, 300, 300, 300).unwrap();
        image
            .save(format!("image/{}-2.png", screen.display_info.id))
            .unwrap();
    }
     let screen = Screen::from_point(0, 0).unwrap();
    println!("capturer {screen:?}");

    let image = screen.capture_area(1534, 863, 1500, 863).unwrap();
    image.save("target/capture_display_with_point.png").unwrap();
    println!("运行耗时: {:?}", start.elapsed());
    thread::sleep(Duration::from_secs(10));
    }) ;

   
   
   let dll_path = to_wide_null(r"C:\Users\adars\rustweb\target\debug\rustweb_hook.dll");
    let c_dll_path = CString::new(dll_path).unwrap();
    let lib: HMODULE = unsafe { LoadLibraryA(PCSTR(c_dll_path.as_ptr() as *const u8)).expect("Failed to load DLL")};
    let hook_proc_name = CString::new("ShellHookProc").unwrap();
    let hook_proc_ptr = unsafe {
        GetProcAddress(lib, PCSTR(hook_proc_name.as_ptr() as *const u8))
            .expect("Failed to get ShellHookProc address")
    };

    let hook_proc: HOOKPROC = unsafe {
        Some(std::mem::transmute(hook_proc_ptr))
    };
    let hinstance: HINSTANCE = lib.into();

    let hook: HHOOK = unsafe {
        SetWindowsHookExW(WH_CBT, hook_proc, Some(hinstance), 0)
            .expect("Failed to set global Shell hook")
    };

    let hwnd: HWND = unsafe { GetActiveWindow() };
    let a = unsafe { EnableWindow(hwnd, false) };
    let b = unsafe { GetDoubleClickTime() };
    let c = unsafe { timeGetTime() };
    let d = unsafe { GetCapture() };
    let e = unsafe { GetForegroundWindow() };
    let f = unsafe { GetDesktopWindow() };
    let g = unsafe { OpenIcon(e) };
    let h = unsafe { CloseWindow(e) };
    let i = unsafe { DestroyWindow(d) };
    let j = unsafe { IsZoomed(e) };
    let k = unsafe { MoveWindow(e, 0, 0, 200, 200, true) };
    let l = unsafe { GetWindowTextLengthA(e) };
    let o = unsafe { SetForegroundWindow(e) };
    let mut buffer: [u8; 50] = [0; 50];

    let m = unsafe { GetWindowTextA(e, &mut buffer) };
    let hInst = HINSTANCE::default();
    let vec_buffer = buffer.to_vec();

    let name = String::from_utf8(vec_buffer).expect("Invalid UTF-8");
    fn to_wide_null(s: &str) -> Vec<u16> {
        OsStr::new(s)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    }
    let n = unsafe {
        SetWindowsHookExA(WH_KEYBOARD_LL, Some(keyboard_call), Some(hInst), 0)
            .expect("Failed to set hook")
    };
    let p = unsafe {
        SetWindowsHookExA(WH_MOUSE_LL, Some(mouse_call), Some(hInst), 0)
            .expect("Failed to set hook")
    };
    if n.0.is_null() {
        println!("Failed to set hook");
    }
    
    println!("Double click time: {:?},{:?},{:?}", b, m, name);
    println!(
        "Active window handle: {:?},{:?},{:?},{:?},{:?},{:?},{:?},{:?},{:?},{:?},{:?},{:?},{:?},{:?},{:?},{:?},{:?}",
        hwnd, a, b, c, d, e, f, g, h, i, j, k, l, m, name, n, o
    );

    unsafe {
       let mut msg = MSG::default();
        while GetMessageA(&mut msg, None, 0, 0).into() {
            let _ = TranslateMessage(&msg);
            DispatchMessageA(&msg);
        }
        
        // Cleanup
        let _ = UnhookWindowsHookEx(hook);
    }
}


