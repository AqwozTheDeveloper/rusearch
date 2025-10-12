// src/windows_hotkey.rs - Native Windows Hotkey Implementation
#[cfg(target_os = "windows")]
use std::sync::mpsc::{channel, Receiver};
#[cfg(target_os = "windows")]
use std::sync::Mutex;
#[cfg(target_os = "windows")]
use std::thread;
#[cfg(target_os = "windows")]
use winapi::shared::minwindef::UINT;
#[cfg(target_os = "windows")]
use winapi::um::winuser::{
    DispatchMessageW, GetMessageW, RegisterHotKey, TranslateMessage, MOD_ALT, MOD_CONTROL,
    MOD_SHIFT, MSG, WM_HOTKEY,
};

const HOTKEY_ID: i32 = 1;

#[cfg(target_os = "windows")]
pub struct WindowsHotkeyManager {
    receiver: Mutex<Receiver<()>>,
}

#[cfg(target_os = "windows")]
impl WindowsHotkeyManager {
    pub fn new() -> Self {
        let (sender, receiver) = channel();

        thread::spawn(move || unsafe {
            let hotkeys = vec![
                (MOD_CONTROL | MOD_ALT, 0x4B, "Ctrl+Alt+K"),
                (MOD_ALT, 0x51, "Alt+Q"),
                (MOD_CONTROL | MOD_SHIFT, 0x50, "Ctrl+Shift+P"),
                (MOD_ALT, 0x20, "Alt+Space"),
            ];

            let mut registered = false;
            for (i, (modifiers, vk, name)) in hotkeys.iter().enumerate() {
                if RegisterHotKey(
                    std::ptr::null_mut(),
                    HOTKEY_ID + i as i32,
                    *modifiers as UINT,
                    *vk as UINT,
                ) != 0
                {
                    // Only log if debug mode is enabled
                    if std::env::var("RUST_LOG").is_ok() {
                        eprintln!("[SUCCESS] Native Windows hotkey registered: {}", name);
                    }
                    registered = true;
                } else {
                    // Only log if debug mode is enabled
                    if std::env::var("RUST_LOG").is_ok() {
                        eprintln!("[FAILED] Could not register: {}", name);
                    }
                }
            }

            if !registered {
                // Only log if debug mode is enabled
                if std::env::var("RUST_LOG").is_ok() {
                    eprintln!("[ERROR] No hotkeys could be registered!");
                }
                return;
            }

            let mut msg: MSG = std::mem::zeroed();
            loop {
                let result = GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0);

                if result <= 0 {
                    break;
                }

                if msg.message == WM_HOTKEY {
                    // Only log if debug mode is enabled
                    if std::env::var("RUST_LOG").is_ok() {
                        eprintln!("[HOTKEY] Native Windows hotkey pressed!");
                    }
                    let _ = sender.send(());
                }

                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        });

        Self {
            receiver: Mutex::new(receiver),
        }
    }

    pub fn try_recv(&self) -> Result<(), std::sync::mpsc::TryRecvError> {
        self.receiver.lock().unwrap().try_recv()
    }
}

#[cfg(not(target_os = "windows"))]
pub struct WindowsHotkeyManager;

#[cfg(not(target_os = "windows"))]
impl WindowsHotkeyManager {
    pub fn new() -> Self {
        Self
    }

    pub fn try_recv(&self) -> Result<(), std::sync::mpsc::TryRecvError> {
        Err(std::sync::mpsc::TryRecvError::Empty)
    }
}
