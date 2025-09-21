use crate::WindowsAndMessaging::CloseWindow;
use crate::WindowsAndMessaging::DestroyWindow;
use crate::WindowsAndMessaging::GetDesktopWindow;
use crate::WindowsAndMessaging::GetForegroundWindow;
use crate::WindowsAndMessaging::GetWindowRect;
use crate::WindowsAndMessaging::GetWindowTextA;
use crate::WindowsAndMessaging::GetWindowTextLengthA;
use crate::WindowsAndMessaging::MoveWindow;
use crate::WindowsAndMessaging::OpenIcon;
use screenshots::Screen;
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::ptr;
use std::ptr::null_mut;
use std::thread;
use std::time::Duration;
use std::time::Instant;
 use crate::WindowsAndMessaging::HCBT_ACTIVATE;
use windows::Win32::Foundation::{HINSTANCE, HMODULE};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Media::timeGetTime;
use windows::Win32::System::LibraryLoader::GetModuleHandleA;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::LibraryLoader::LoadLibraryW;
use windows::Win32::UI::Input::KeyboardAndMouse::EnableWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::GetActiveWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::GetCapture;
use windows::Win32::UI::Input::KeyboardAndMouse::GetDoubleClickTime;
use windows::Win32::UI::WindowsAndMessaging;
use windows::Win32::UI::WindowsAndMessaging::IsZoomed;
use windows::Win32::UI::WindowsAndMessaging::SetForegroundWindow;
use windows::Win32::UI::WindowsAndMessaging::{
    CWPSTRUCT, CallNextHookEx, DispatchMessageA, GetMessageA, HHOOK, KBDLLHOOKSTRUCT,
    MSLLHOOKSTRUCT, SetWindowsHookExA, SetWindowsHookExW, SwitchToThisWindow, TranslateMessage,
    UnhookWindowsHookEx, WH_CALLWNDPROC, WH_CALLWNDPROCRET, WH_CBT, WH_FOREGROUNDIDLE,
    WH_KEYBOARD_LL, WH_MOUSE_LL, WH_MSGFILTER, WH_SYSMSGFILTER, WM_KEYDOWN,
};
use windows::core::PCWSTR;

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
        println!("windowcodeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee");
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

unsafe extern "system" fn cbt_hook(code: i32, w_param: WPARAM, l_param: LPARAM) -> LRESULT {
    if code == HCBT_ACTIVATE.try_into().unwrap() {
        println!("A window was activated! HWND: {:?}", w_param);
    }
    CallNextHookEx(None, code, w_param, l_param)
}
fn main() {
    // let dll_name = to_wide_null(r"C:\Users\adars\rustweb\target\release\rustweb_lib.dll");
    // let h_module: HMODULE = unsafe { LoadLibraryW(PCWSTR(dll_name.as_ptr())) }.unwrap();
    // let h_instance: HINSTANCE = h_module.into();
    // let r = unsafe {
    //     SetWindowsHookExW(WH_MSGFILTER, Some(window_call), Some(h_instance), 0)
    //         .expect("Failed to set hook")
    // };
    // let start = Instant::now();
    // let screens = Screen::all().unwrap();

    // for screen in screens {
    //     println!("capturer {screen:?}");
    //     let mut image = screen.capture().unwrap();
    //     image
    //         .save(format!("image/{}.png", screen.display_info.id))
    //         .unwrap();

    //     image = screen.capture_area(300, 300, 300, 300).unwrap();
    //     image
    //         .save(format!("image/{}-2.png", screen.display_info.id))
    //         .unwrap();
    // }

    // let screen = Screen::from_point(0, 0).unwrap();
    // println!("capturer {screen:?}");

    // let image = screen.capture_area(1534, 863, 1500, 863).unwrap();
    // image.save("target/capture_display_with_point.png").unwrap();
    // println!("运行耗时: {:?}", start.elapsed());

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
     let hinstance: HINSTANCE =unsafe { GetModuleHandleW(None).unwrap().into() };
    let hook =unsafe { SetWindowsHookExW(WH_CBT, Some(cbt_hook), Some(hinstance), 0) };
    if n.0.is_null() {
        println!("Failed to set hook");
    }
    println!("Double click time: {:?},{:?},{:?}", b, m, name);
    println!(
        "Active window handle: {:?},{:?},{:?},{:?},{:?},{:?},{:?},{:?},{:?},{:?},{:?},{:?},{:?},{:?},{:?},{:?},{:?}",
        hwnd, a, b, c, d, e, f, g, h, i, j, k, l, m, name, n, o
    );

    unsafe {
        let mut msg = std::mem::zeroed();
        while GetMessageA(&mut msg, None, 0, 0).into() {
            TranslateMessage(&msg);
            DispatchMessageA(&msg);
        }
    }
}

//set PROTOC=C:\Users\adars\OneDrive\Documents\Downloads\protoc-32.0-win64\bin\protoc.exe
