// main.rs - Using WH_SHELL instead of WH_CBT
use windows::Win32::Foundation::{HINSTANCE, HMODULE};
use windows::Win32::System::LibraryLoader::{LoadLibraryA, GetProcAddress};
use windows::Win32::UI::WindowsAndMessaging::{
    SetWindowsHookExW, GetMessageA, TranslateMessage, DispatchMessageA,
    HHOOK, MSG, WH_SHELL, HOOKPROC, UnhookWindowsHookEx,WH_CBT
};
use std::ffi::CString;
use windows::core::PCSTR;
use std::io::{self, Write};

fn main() -> windows::core::Result<()> {
    println!("Starting Shell Hook Test...");
    
    let dll_path = r"C:\Users\adars\rustweb\target\debug\rustweb_a.dll";
    let c_dll_path = CString::new(dll_path).unwrap();

    println!("Loading DLL from: {}", dll_path);

    let lib: HMODULE = unsafe {
        LoadLibraryA(PCSTR(c_dll_path.as_ptr() as *const u8))
            .expect("Failed to load DLL")
    };

    println!("DLL loaded successfully");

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

    println!("Global Shell hook installed successfully.");
    println!("Open/close applications, switch windows, etc...");
    println!("Check C:\\temp\\hook_log.txt for events");
    println!("Press Ctrl+C to exit");
        
    // Flush stdout to ensure messages appear immediately
    io::stdout().flush().unwrap();

    unsafe {
        let mut msg = MSG::default();
        while GetMessageA(&mut msg, None, 0, 0).into() {
            let _ = TranslateMessage(&msg);
            DispatchMessageA(&msg);
        }
        
        // Cleanup
        let _ = UnhookWindowsHookEx(hook);
    }

    Ok(())
}