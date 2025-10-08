use eframe::egui;
use std::sync::Mutex;
use std::time::Instant;
use windows::Win32::Foundation::{LRESULT, WPARAM, LPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, SetWindowsHookExW, WH_KEYBOARD_LL,
    WH_MOUSE_LL, HC_ACTION, WM_LBUTTONDOWN, HHOOK,
};

static KEYBOARD_LOCKED: Mutex<bool> = Mutex::new(false);
static LAST_CLICKS: Mutex<Vec<Instant>> = Mutex::new(Vec::new());

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "KeyLock - Triple Tap Unlock",
        options,
        Box::new(|_cc| Box::<KeyLockApp>::default()),
    )
}

struct KeyLockApp;

impl Default for KeyLockApp {
    fn default() -> Self {
        install_hooks();
        Self
    }
}

impl eframe::App for KeyLockApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Keyboard Locker");
            ui.separator();
            
            if *KEYBOARD_LOCKED.lock().unwrap() {
                ui.label("🔒 Keyboard is locked. Triple-click mouse to unlock.");
            } else {
                ui.label("🔓 Keyboard is unlocked.");
            }
            
            ui.horizontal(|ui| {
                if ui.button("Lock keyboard").clicked() {
                    *KEYBOARD_LOCKED.lock().unwrap() = true;
                }
                if ui.button("Unlock now").clicked() {
                    *KEYBOARD_LOCKED.lock().unwrap() = false;
                }
            });
        });
    }
}

fn install_hooks() {
    std::thread::spawn(|| unsafe {
        // Keyboard hook
        SetWindowsHookExW(
            WH_KEYBOARD_LL,
            Some(keyboard_proc),
            None,
            0,
        ).expect("Failed to install keyboard hook");
        
        // Mouse hook
        SetWindowsHookExW(
            WH_MOUSE_LL,
            Some(mouse_proc),
            None,
            0,
        ).expect("Failed to install mouse hook");
        
        // Message loop
        let mut msg = windows::Win32::UI::WindowsAndMessaging::MSG::default();
        while windows::Win32::UI::WindowsAndMessaging::GetMessageW(&mut msg, None, 0, 0).into() {
            windows::Win32::UI::WindowsAndMessaging::TranslateMessage(&msg);
            windows::Win32::UI::WindowsAndMessaging::DispatchMessageW(&msg);
        }
    });
}

unsafe extern "system" fn keyboard_proc(
    code: i32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if code == HC_ACTION as i32 && *KEYBOARD_LOCKED.lock().unwrap() {
        return LRESULT(1); // block key
    }
    CallNextHookEx(HHOOK::default(), code, wparam, lparam)
}

unsafe extern "system" fn mouse_proc(
    code: i32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if code == HC_ACTION as i32 && wparam.0 as u32 == WM_LBUTTONDOWN {
        let mut clicks = LAST_CLICKS.lock().unwrap();
        let now = Instant::now();
        
        clicks.push(now);
        clicks.retain(|&t| now.duration_since(t).as_millis() < 600);
        
        if clicks.len() >= 3 {
            *KEYBOARD_LOCKED.lock().unwrap() = false;
            clicks.clear();
        }
    }
    CallNextHookEx(HHOOK::default(), code, wparam, lparam)
}