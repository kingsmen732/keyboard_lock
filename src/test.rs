// use eframe::egui;
// use std::sync::Mutex;
// use std::time::{Duration, Instant};
// use windows::Win32::Foundation::{LRESULT, WPARAM, LPARAM};
// use windows::Win32::UI::WindowsAndMessaging::{
//     CallNextHookEx, SetWindowsHookExW, WH_KEYBOARD_LL,
//     WH_MOUSE_LL, HC_ACTION, WM_LBUTTONDOWN, HHOOK,
// };

// static KEYBOARD_LOCKED: Mutex<bool> = Mutex::new(false);
// static LAST_CLICKS: Mutex<Vec<Instant>> = Mutex::new(Vec::new());
// static LOCK_START_TIME: Mutex<Option<Instant>> = Mutex::new(None);

// fn main() -> eframe::Result<()> {
//     let screen_size = get_screen_size();
//     let window_size = egui::vec2(500.0, 420.0);
    
//     let initial_pos = if let Some(screen) = screen_size {
//         Some(egui::pos2(
//             (screen.x - window_size.x) / 2.0,
//             (screen.y - window_size.y) / 2.0,
//         ))
//     } else {
//         None
//     };
    
//     let options = eframe::NativeOptions {
//         initial_window_size: Some(window_size),
//         initial_window_pos: initial_pos,
//         resizable: false,
//         ..Default::default()
//     };
    
//     eframe::run_native(
//         "KeyLock Pro - Triple Tap Protection",
//         options,
//         Box::new(|cc| {
//             cc.egui_ctx.set_visuals(egui::Visuals::dark());
//             Box::<KeyLockApp>::default()
//         }),
//     )
// }

// fn get_screen_size() -> Option<egui::Vec2> {
//     use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};
//     unsafe {
//         let width = GetSystemMetrics(SM_CXSCREEN) as f32;
//         let height = GetSystemMetrics(SM_CYSCREEN) as f32;
//         Some(egui::vec2(width, height))
//     }
// }

// struct KeyLockApp;

// impl Default for KeyLockApp {
//     fn default() -> Self {
//         install_hooks();
//         Self
//     }
// }

// impl eframe::App for KeyLockApp {
//     fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
//         let is_locked = *KEYBOARD_LOCKED.lock().unwrap();
        
//         // Request repaint only when locked to update timer
//         if is_locked {
//             ctx.request_repaint_after(Duration::from_millis(500));
//         }
        
//         egui::CentralPanel::default().show(ctx, |ui| {
//             ui.add_space(20.0);
            
//             // ========== HEADER ==========
//             ui.vertical_centered(|ui| {
//                 ui.heading(
//                     egui::RichText::new("🔐 KeyLock Pro")
//                         .size(38.0)
//                         .strong()
//                         .color(if is_locked {
//                             egui::Color32::from_rgb(255, 100, 100)
//                         } else {
//                             egui::Color32::from_rgb(100, 200, 255)
//                         })
//                 );
                
//                 ui.add_space(5.0);
//                 ui.label(
//                     egui::RichText::new("Advanced Keyboard Protection System")
//                         .size(13.0)
//                         .color(egui::Color32::from_rgb(160, 160, 160))
//                 );
//             });
            
//             ui.add_space(25.0);
            
//             // ========== STATUS CARD ==========
//             let card_color = if is_locked {
//                 egui::Color32::from_rgb(45, 20, 20)
//             } else {
//                 egui::Color32::from_rgb(20, 45, 30)
//             };
            
//             let border_color = if is_locked {
//                 egui::Color32::from_rgb(200, 70, 70)
//             } else {
//                 egui::Color32::from_rgb(70, 200, 90)
//             };
            
//             egui::Frame::none()
//                 .fill(card_color)
//                 .rounding(10.0)
//                 .stroke(egui::Stroke::new(2.0, border_color))
//                 .inner_margin(egui::style::Margin::same(30.0))
//                 .show(ui, |ui| {
//                     ui.vertical_centered(|ui| {
//                         // Static lock icon
//                         let (icon, status_text, status_color) = if is_locked {
//                             ("🔒", "KEYBOARD LOCKED", egui::Color32::from_rgb(255, 120, 120))
//                         } else {
//                             ("🔓", "KEYBOARD ACTIVE", egui::Color32::from_rgb(120, 255, 140))
//                         };
                        
//                         ui.label(egui::RichText::new(icon).size(56.0));
                        
//                         ui.add_space(15.0);
                        
//                         ui.label(
//                             egui::RichText::new(status_text)
//                                 .size(24.0)
//                                 .strong()
//                                 .color(status_color)
//                         );
                        
//                         ui.add_space(12.0);
                        
//                         if is_locked {
//                             // Instructions
//                             ui.label(
//                                 egui::RichText::new("🖱️ Triple-click mouse to unlock")
//                                     .size(14.0)
//                                     .color(egui::Color32::from_rgb(200, 200, 200))
//                             );
                            
//                             ui.add_space(10.0);
                            
//                             // Lock duration
//                             if let Some(start_time) = *LOCK_START_TIME.lock().unwrap() {
//                                 let duration = start_time.elapsed();
//                                 let secs = duration.as_secs();
//                                 let mins = secs / 60;
//                                 let secs = secs % 60;
                                
//                                 ui.label(
//                                     egui::RichText::new(format!("⏱️ Locked: {:02}:{:02}", mins, secs))
//                                         .size(16.0)
//                                         .color(egui::Color32::from_rgb(255, 200, 100))
//                                         .strong()
//                                 );
//                             }
//                         } else {
//                             ui.label(
//                                 egui::RichText::new("✓ All keys are functional")
//                                     .size(14.0)
//                                     .color(egui::Color32::from_rgb(140, 255, 140))
//                             );
//                         }
//                     });
//                 });
            
//             ui.add_space(30.0);
            
//             // ========== CONTROL BUTTONS ==========
//             ui.vertical_centered(|ui| {
//                 ui.horizontal(|ui| {
//                     ui.add_space(30.0);
                    
//                     // Lock Button
//                     let lock_button = egui::Button::new(
//                         egui::RichText::new("🔒  Lock Keyboard")
//                             .size(16.0)
//                             .strong()
//                     )
//                     .fill(egui::Color32::from_rgb(180, 60, 60))
//                     .min_size(egui::vec2(190.0, 52.0))
//                     .rounding(8.0);
                    
//                     let lock_response = ui.add_enabled(!is_locked, lock_button);
                    
//                     if lock_response.clicked() {
//                         *KEYBOARD_LOCKED.lock().unwrap() = true;
//                         *LOCK_START_TIME.lock().unwrap() = Some(Instant::now());
//                     }
                    
//                     if lock_response.hovered() && !is_locked {
//                         ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
//                     }
                    
//                     ui.add_space(20.0);
                    
//                     // Unlock Button
//                     let unlock_button = egui::Button::new(
//                         egui::RichText::new("🔓  Unlock Now")
//                             .size(16.0)
//                             .strong()
//                     )
//                     .fill(egui::Color32::from_rgb(60, 180, 80))
//                     .min_size(egui::vec2(190.0, 52.0))
//                     .rounding(8.0);
                    
//                     let unlock_response = ui.add_enabled(is_locked, unlock_button);
                    
//                     if unlock_response.clicked() {
//                         *KEYBOARD_LOCKED.lock().unwrap() = false;
//                         *LOCK_START_TIME.lock().unwrap() = None;
//                     }
                    
//                     if unlock_response.hovered() && is_locked {
//                         ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
//                     }
//                 });
//             });
            
//             ui.add_space(25.0);
            
//             // ========== FOOTER ==========
//             ui.vertical_centered(|ui| {
//                 ui.separator();
//                 ui.add_space(10.0);
                
//                 ui.horizontal(|ui| {
//                     ui.add_space(45.0);
//                     ui.label(
//                         egui::RichText::new("💡 Tip:")
//                             .size(12.0)
//                             .color(egui::Color32::from_rgb(100, 180, 255))
//                             .strong()
//                     );
//                     ui.label(
//                         egui::RichText::new("Triple-click = 3 rapid clicks within 600ms")
//                             .size(11.5)
//                             .color(egui::Color32::from_rgb(140, 140, 140))
//                     );
//                 });
                
//                 ui.add_space(5.0);
                
//                 ui.label(
//                     egui::RichText::new("Protected by KeyLock Pro v1.0")
//                         .size(10.5)
//                         .color(egui::Color32::from_rgb(100, 100, 100))
//                         .italics()
//                 );
//             });
//         });
//     }
// }

// fn install_hooks() {
//     std::thread::spawn(|| unsafe {
//         SetWindowsHookExW(
//             WH_KEYBOARD_LL,
//             Some(keyboard_proc),
//             None,
//             0,
//         ).expect("Failed to install keyboard hook");
        
//         SetWindowsHookExW(
//             WH_MOUSE_LL,
//             Some(mouse_proc),
//             None,
//             0,
//         ).expect("Failed to install mouse hook");
        
//         let mut msg = windows::Win32::UI::WindowsAndMessaging::MSG::default();
//         while windows::Win32::UI::WindowsAndMessaging::GetMessageW(&mut msg, None, 0, 0).into() {
//             windows::Win32::UI::WindowsAndMessaging::TranslateMessage(&msg);
//             windows::Win32::UI::WindowsAndMessaging::DispatchMessageW(&msg);
//         }
//     });
// }

// unsafe extern "system" fn keyboard_proc(
//     code: i32,
//     wparam: WPARAM,
//     lparam: LPARAM,
// ) -> LRESULT {
//     if code == HC_ACTION as i32 && *KEYBOARD_LOCKED.lock().unwrap() {
//         return LRESULT(1);
//     }
//     CallNextHookEx(HHOOK::default(), code, wparam, lparam)
// }

// unsafe extern "system" fn mouse_proc(
//     code: i32,
//     wparam: WPARAM,
//     lparam: LPARAM,
// ) -> LRESULT {
//     if code == HC_ACTION as i32 && wparam.0 as u32 == WM_LBUTTONDOWN {
//         let mut clicks = LAST_CLICKS.lock().unwrap();
//         let now = Instant::now();
        
//         clicks.push(now);
//         clicks.retain(|&t| now.duration_since(t).as_millis() < 600);
        
//         if clicks.len() >= 3 {
//             *KEYBOARD_LOCKED.lock().unwrap() = false;
//             *LOCK_START_TIME.lock().unwrap() = None;
//             clicks.clear();
//         }
//     }
//     CallNextHookEx(HHOOK::default(), code, wparam, lparam)
// }









// use eframe::egui;
// use std::sync::Mutex;
// use std::time::{Duration, Instant};
// use windows::Win32::Foundation::{LRESULT, WPARAM, LPARAM};
// use windows::Win32::UI::WindowsAndMessaging::{
//     CallNextHookEx, SetWindowsHookExW, WH_KEYBOARD_LL,
//     WH_MOUSE_LL, HC_ACTION, WM_LBUTTONDOWN, HHOOK,
// };

// // Global application state protected by Mutex for thread-safe access
// static KEYBOARD_LOCKED: Mutex<bool> = Mutex::new(false);
// static LAST_CLICKS: Mutex<Vec<Instant>> = Mutex::new(Vec::new());
// static LOCK_START_TIME: Mutex<Option<Instant>> = Mutex::new(None);

// fn main() -> eframe::Result<()> {
//     let screen_size = get_screen_size();
//     let window_size = egui::vec2(500.0, 420.0);
    
//     // Calculate initial window position to center it on the screen
//     let initial_pos = if let Some(screen) = screen_size {
//         Some(egui::pos2(
//             (screen.x - window_size.x) / 2.0,
//             (screen.y - window_size.y) / 2.0,
//         ))
//     } else {
//         None
//     };
    
//     let options = eframe::NativeOptions {
//         initial_window_size: Some(window_size),
//         initial_window_pos: initial_pos,
//         // Make the native OS window non-resizable
//         resizable: false,
//         // Remove the native title bar, border, and control buttons
//         decorated: false, 
//         ..Default::default()
//     };
    
//     eframe::run_native(
//         "KeyLock Pro - Triple Tap Protection",
//         options,
//         Box::new(|cc| {
//             // Set the overall visual style to dark mode
//             cc.egui_ctx.set_visuals(egui::Visuals::dark());
//             Box::<KeyLockApp>::default()
//         }),
//     )
// }

// /// Gets the size of the primary monitor screen in pixels.
// fn get_screen_size() -> Option<egui::Vec2> {
//     use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};
//     unsafe {
//         let width = GetSystemMetrics(SM_CXSCREEN) as f32;
//         let height = GetSystemMetrics(SM_CYSCREEN) as f32;
//         Some(egui::vec2(width, height))
//     }
// }

// struct KeyLockApp;

// impl Default for KeyLockApp {
//     fn default() -> Self {
//         // Install the keyboard and mouse hooks when the application starts
//         install_hooks();
//         Self
//     }
// }

// impl eframe::App for KeyLockApp {
//     fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
//         let is_locked = *KEYBOARD_LOCKED.lock().unwrap();
        
//         // Request repaint only when locked to update the timer every half-second
//         if is_locked {
//             ctx.request_repaint_after(Duration::from_millis(500));
//         }
        
//         // Use an egui::Window to serve as the main, rigid panel since the native frame is undecorated
//         egui::Window::new("KeyLock Pro")
//             .title_bar(false) // No egui title bar
//             .collapsible(false)
//             .resizable(false)
//             .fixed_size(frame.info().window_info.size) // Keep it the initial size
//             .show(ctx, |ui| {
                
//                 ui.add_space(20.0);
                
//                 // ========== HEADER ==========
//                 ui.vertical_centered(|ui| {
//                     ui.heading(
//                         egui::RichText::new("🔐 KeyLock Pro")
//                             .size(38.0)
//                             .strong()
//                             .color(if is_locked {
//                                 egui::Color32::from_rgb(255, 100, 100)
//                             } else {
//                                 egui::Color32::from_rgb(100, 200, 255)
//                             })
//                     );
                    
//                     ui.add_space(5.0);
//                     ui.label(
//                         egui::RichText::new("Advanced Keyboard Protection System")
//                             .size(13.0)
//                             .color(egui::Color32::from_rgb(160, 160, 160))
//                     );
//                 });
                
//                 ui.add_space(25.0);
                
//                 // ========== STATUS CARD ==========
//                 let card_color = if is_locked {
//                     egui::Color32::from_rgb(45, 20, 20)
//                 } else {
//                     egui::Color32::from_rgb(20, 45, 30)
//                 };
                
//                 let border_color = if is_locked {
//                     egui::Color32::from_rgb(200, 70, 70)
//                 } else {
//                     egui::Color32::from_rgb(70, 200, 90)
//                 };
                
//                 egui::Frame::none()
//                     .fill(card_color)
//                     .rounding(10.0)
//                     .stroke(egui::Stroke::new(2.0, border_color))
//                     .inner_margin(egui::style::Margin::same(30.0))
//                     .show(ui, |ui| {
//                         ui.vertical_centered(|ui| {
//                             // Status Icon and Text
//                             let (icon, status_text, status_color) = if is_locked {
//                                 ("🔒", "KEYBOARD LOCKED", egui::Color32::from_rgb(255, 120, 120))
//                             } else {
//                                 ("🔓", "KEYBOARD ACTIVE", egui::Color32::from_rgb(120, 255, 140))
//                             };
                            
//                             ui.label(egui::RichText::new(icon).size(56.0));
                            
//                             ui.add_space(15.0);
                            
//                             ui.label(
//                                 egui::RichText::new(status_text)
//                                     .size(24.0)
//                                     .strong()
//                                     .color(status_color)
//                             );
                            
//                             ui.add_space(12.0);
                            
//                             if is_locked {
//                                 // Instructions
//                                 ui.label(
//                                     egui::RichText::new("🖱️ Triple-click mouse to unlock")
//                                         .size(14.0)
//                                         .color(egui::Color32::from_rgb(200, 200, 200))
//                                 );
                                
//                                 ui.add_space(10.0);
                                
//                                 // Lock duration timer
//                                 if let Some(start_time) = *LOCK_START_TIME.lock().unwrap() {
//                                     let duration = start_time.elapsed();
//                                     let secs = duration.as_secs();
//                                     let mins = secs / 60;
//                                     let secs = secs % 60;
                                    
//                                     ui.label(
//                                         egui::RichText::new(format!("⏱️ Locked: {:02}:{:02}", mins, secs))
//                                             .size(16.0)
//                                             .color(egui::Color32::from_rgb(255, 200, 100))
//                                             .strong()
//                                     );
//                                 }
//                             } else {
//                                 ui.label(
//                                     egui::RichText::new("✓ All keys are functional")
//                                         .size(14.0)
//                                         .color(egui::Color32::from_rgb(140, 255, 140))
//                                 );
//                             }
//                         });
//                     });
                
//                 ui.add_space(30.0);
                
//                 // ========== CONTROL BUTTONS ==========
//                 ui.vertical_centered(|ui| {
//                     ui.horizontal(|ui| {
//                         ui.add_space(30.0);
                        
//                         // Lock Button
//                         let lock_button = egui::Button::new(
//                             egui::RichText::new("🔒  Lock Keyboard")
//                                 .size(16.0)
//                                 .strong()
//                         )
//                         .fill(egui::Color32::from_rgb(180, 60, 60))
//                         .min_size(egui::vec2(190.0, 52.0))
//                         .rounding(8.0);
                        
//                         let lock_response = ui.add_enabled(!is_locked, lock_button);
                        
//                         if lock_response.clicked() {
//                             *KEYBOARD_LOCKED.lock().unwrap() = true;
//                             *LOCK_START_TIME.lock().unwrap() = Some(Instant::now());
                            
//                             // Request repaint/focus update after lock
//                             ctx.request_repaint(); 
//                         }
                        
//                         if lock_response.hovered() && !is_locked {
//                             ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
//                         }
                        
//                         ui.add_space(20.0);
                        
//                         // Unlock Button
//                         let unlock_button = egui::Button::new(
//                             egui::RichText::new("🔓  Unlock Now")
//                                 .size(16.0)
//                                 .strong()
//                         )
//                         .fill(egui::Color32::from_rgb(60, 180, 80))
//                         .min_size(egui::vec2(190.0, 52.0))
//                         .rounding(8.0);
                        
//                         let unlock_response = ui.add_enabled(is_locked, unlock_button);
                        
//                         if unlock_response.clicked() {
//                             *KEYBOARD_LOCKED.lock().unwrap() = false;
//                             *LOCK_START_TIME.lock().unwrap() = None;
//                         }
                        
//                         if unlock_response.hovered() && is_locked {
//                             ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
//                         }
//                     });
//                 });
                
//                 ui.add_space(25.0);
                
//                 // ========== FOOTER ==========
//                 ui.vertical_centered(|ui| {
//                     ui.separator();
//                     ui.add_space(10.0);
                    
//                     ui.horizontal(|ui| {
//                         // Adjusted spacing for the Quit button
//                         ui.add_space(10.0);
                        
//                         // Tip/Instruction Text
//                         ui.label(
//                             egui::RichText::new("💡 Tip:")
//                                 .size(12.0)
//                                 .color(egui::Color32::from_rgb(100, 180, 255))
//                                 .strong()
//                         );
//                         ui.label(
//                             egui::RichText::new("Triple-click = 3 rapid clicks within 600ms")
//                                 .size(11.5)
//                                 .color(egui::Color32::from_rgb(140, 140, 140))
//                         );
                        
//                         // *** IN-APP CLOSE BUTTON ***
//                         ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
//                             let close_button = ui.add_enabled(!is_locked, 
//                                 egui::Button::new(
//                                     egui::RichText::new("✖ Quit")
//                                         .size(14.0)
//                                         .color(egui::Color32::from_rgb(150, 150, 150)) // Subtle color
//                                 )
//                                 .frame(false) // Make it look more like a clickable text link
//                             )
//                             .on_hover_text("Close the application (disabled when locked)");

//                             if close_button.clicked() {
//                                 // Request the native frame to close
//                                 frame.close();
//                             }
                            
//                             // Small space for aesthetics
//                             ui.add_space(10.0); 
//                         });
//                     });
                    
//                     ui.add_space(5.0);
                    
//                     ui.label(
//                         egui::RichText::new("Protected by KeyLock Pro v1.0")
//                             .size(10.5)
//                             .color(egui::Color32::from_rgb(100, 100, 100))
//                             .italics()
//                     );
//                 });
//             }); // End of egui::Window::show
//     }
// }

// /// Installs the Windows low-level keyboard and mouse hooks on a separate thread.
// fn install_hooks() {
//     std::thread::spawn(|| unsafe {
//         SetWindowsHookExW(
//             WH_KEYBOARD_LL,
//             Some(keyboard_proc),
//             None,
//             0,
//         ).expect("Failed to install keyboard hook");
        
//         SetWindowsHookExW(
//             WH_MOUSE_LL,
//             Some(mouse_proc),
//             None,
//             0,
//         ).expect("Failed to install mouse hook");
        
//         // Message loop to keep the hooks alive
//         let mut msg = windows::Win32::UI::WindowsAndMessaging::MSG::default();
//         while windows::Win32::UI::WindowsAndMessaging::GetMessageW(&mut msg, None, 0, 0).into() {
//             windows::Win32::UI::WindowsAndMessaging::TranslateMessage(&msg);
//             windows::Win32::UI::WindowsAndMessaging::DispatchMessageW(&msg);
//         }
//     });
// }

// /// Low-level keyboard hook procedure.
// unsafe extern "system" fn keyboard_proc(
//     code: i32,
//     wparam: WPARAM,
//     lparam: LPARAM,
// ) -> LRESULT {
//     // If the keyboard is locked, block the key event (return 1)
//     if code == HC_ACTION as i32 && *KEYBOARD_LOCKED.lock().unwrap() {
//         return LRESULT(1);
//     }
//     // Otherwise, pass the event to the next hook in the chain
//     CallNextHookEx(HHOOK::default(), code, wparam, lparam)
// }

// /// Low-level mouse hook procedure.
// unsafe extern "system" fn mouse_proc(
//     code: i32,
//     wparam: WPARAM,
//     lparam: LPARAM,
// ) -> LRESULT {
//     // Only process when a left mouse button down event occurs
//     if code == HC_ACTION as i32 && wparam.0 as u32 == WM_LBUTTONDOWN {
//         let mut clicks = LAST_CLICKS.lock().unwrap();
//         let now = Instant::now();
        
//         clicks.push(now);
//         // Retain only the clicks that occurred within the last 600ms
//         clicks.retain(|&t| now.duration_since(t).as_millis() < 600);
        
//         // Check for a triple-click
//         if clicks.len() >= 3 {
//             // Unlock the keyboard
//             *KEYBOARD_LOCKED.lock().unwrap() = false;
//             *LOCK_START_TIME.lock().unwrap() = None;
//             clicks.clear();
//         }
//     }
//     // Pass the event to the next hook in the chain
//     CallNextHookEx(HHOOK::default(), code, wparam, lparam)
// }



use eframe::egui;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{LRESULT, WPARAM, LPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, SetWindowsHookExW, WH_KEYBOARD_LL,
    WH_MOUSE_LL, HC_ACTION, WM_LBUTTONDOWN, HHOOK,
};

// Global application state protected by Mutex for thread-safe access
static KEYBOARD_LOCKED: Mutex<bool> = Mutex::new(false);
static LAST_CLICKS: Mutex<Vec<Instant>> = Mutex::new(Vec::new());
static LOCK_START_TIME: Mutex<Option<Instant>> = Mutex::new(None);

fn main() -> eframe::Result<()> {
    let screen_size = get_screen_size();
    // Confirmed window size: 600x620
    let window_size = egui::vec2(600.0, 620.0);
    
    // Calculate initial window position to center it on the screen
    let initial_pos = if let Some(screen) = screen_size {
        Some(egui::pos2(
            (screen.x - window_size.x) / 2.0,
            (screen.y - window_size.y) / 2.0,
        ))
    } else {
        None
    };
    
    let options = eframe::NativeOptions {
        initial_window_size: Some(window_size),
        initial_window_pos: initial_pos,
        // Make the native OS window non-resizable
        resizable: false,
        // Remove the native title bar, border, and control buttons
        decorated: false, 
        ..Default::default()
    };
    
    eframe::run_native(
        "KeyLock Pro - Triple Tap Protection",
        options,
        Box::new(|cc| {
            // Set the overall visual style to dark mode
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            Box::<KeyLockApp>::default()
        }),
    )
}

/// Gets the size of the primary monitor screen in pixels.
fn get_screen_size() -> Option<egui::Vec2> {
    use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};
    unsafe {
        let width = GetSystemMetrics(SM_CXSCREEN) as f32;
        let height = GetSystemMetrics(SM_CYSCREEN) as f32;
        Some(egui::vec2(width, height))
    }
}

struct KeyLockApp;

impl Default for KeyLockApp {
    fn default() -> Self {
        // Install the keyboard and mouse hooks when the application starts
        install_hooks();
        Self
    }
}

impl eframe::App for KeyLockApp {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        let is_locked = *KEYBOARD_LOCKED.lock().unwrap();
        
        // Request repaint only when locked to update the timer every half-second
        if is_locked {
            ctx.request_repaint_after(Duration::from_millis(500));
        }
        
        // Use an egui::Window to serve as the main, rigid panel since the native frame is undecorated
        egui::Window::new("KeyLock Pro")
            .title_bar(false) // No egui title bar
            .collapsible(false)
            .resizable(false)
            .fixed_size(frame.info().window_info.size) // Keep it the initial size (600x620)
            .show(ctx, |ui| {
                
                // Set the current layout to center the content vertically and horizontally
                ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {

                    // --- Start of Non-Scrollable Content ---

                    // Increased top padding to start
                    ui.add_space(50.0); 
                    
                    // ========== HEADER ==========
                    ui.heading(
                        egui::RichText::new("🔐 KeyLock Pro")
                            .size(50.0)
                            .strong()
                            .color(if is_locked {
                                egui::Color32::from_rgb(255, 100, 100)
                            } else {
                                egui::Color32::from_rgb(100, 200, 255)
                            })
                    );
                    
                    ui.add_space(8.0);
                    ui.label(
                        egui::RichText::new("Advanced Keyboard Protection System")
                            .size(18.0)
                            .color(egui::Color32::from_rgb(160, 160, 160))
                    );
                    
                    ui.add_space(30.0); // Spacing before card
                    
                    // ========== STATUS CARD ==========
                    let card_color = if is_locked {
                        egui::Color32::from_rgb(45, 20, 20)
                    } else {
                        egui::Color32::from_rgb(20, 45, 30)
                    };
                    
                    let border_color = if is_locked {
                        egui::Color32::from_rgb(200, 70, 70)
                    } else {
                        egui::Color32::from_rgb(70, 200, 90)
                    };
                    
                    // The frame expands to fill available width but is centered by the outer layout
                    egui::Frame::none()
                        .fill(card_color)
                        .rounding(10.0)
                        .stroke(egui::Stroke::new(2.0, border_color))
                        .inner_margin(egui::style::Margin::same(40.0))
                        .outer_margin(egui::Margin::symmetric(20.0, 0.0)) // Add horizontal margin
                        .show(ui, |ui| {
                            ui.vertical_centered(|ui| {
                                // Status Icon and Text
                                let (icon, status_text, status_color) = if is_locked {
                                    ("🔒", "KEYBOARD LOCKED", egui::Color32::from_rgb(255, 120, 120))
                                } else {
                                    ("🔓", "KEYBOARD ACTIVE", egui::Color32::from_rgb(120, 255, 140))
                                };
                                
                                ui.label(egui::RichText::new(icon).size(70.0));
                                
                                ui.add_space(15.0);
                                
                                ui.label(
                                    egui::RichText::new(status_text)
                                        .size(32.0)
                                        .strong()
                                        .color(status_color)
                                );
                                
                                ui.add_space(15.0);
                                
                                if is_locked {
                                    // Instructions
                                    ui.label(
                                        egui::RichText::new("🖱️ Triple-click mouse to unlock")
                                            .size(16.0)
                                            .color(egui::Color32::from_rgb(200, 200, 200))
                                    );
                                    
                                    ui.add_space(12.0);
                                    
                                    // Lock duration timer
                                    if let Some(start_time) = *LOCK_START_TIME.lock().unwrap() {
                                        let duration = start_time.elapsed();
                                        let secs = duration.as_secs();
                                        let mins = secs / 60;
                                        let secs = secs % 60;
                                        
                                        ui.label(
                                            egui::RichText::new(format!("⏱️ Locked: {:02}:{:02}", mins, secs))
                                                .size(20.0)
                                                .color(egui::Color32::from_rgb(255, 200, 100))
                                                .strong()
                                        );
                                    }
                                } else {
                                    ui.label(
                                        egui::RichText::new("✓ All keys are functional")
                                            .size(16.0)
                                            .color(egui::Color32::from_rgb(140, 255, 140))
                                    );
                                }
                            });
                        });
                    
                    ui.add_space(30.0); // Spacing before buttons
                    
                    // ========== CONTROL BUTTONS ==========
                    ui.horizontal(|ui| {
                        ui.add_space(15.0); // Inner alignment adjustment
                        
                        // Lock Button
                        let lock_button = egui::Button::new(
                            egui::RichText::new("🔒  Lock Keyboard")
                                .size(20.0)
                                .strong()
                        )
                        .fill(egui::Color32::from_rgb(180, 60, 60))
                        .min_size(egui::vec2(265.0, 60.0)) // Adjusted size to fit horizontally
                        .rounding(10.0);
                        
                        let lock_response = ui.add_enabled(!is_locked, lock_button);
                        
                        if lock_response.clicked() {
                            *KEYBOARD_LOCKED.lock().unwrap() = true;
                            *LOCK_START_TIME.lock().unwrap() = Some(Instant::now());
                            
                            ctx.request_repaint(); 
                        }
                        
                        if lock_response.hovered() && !is_locked {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        
                        ui.add_space(10.0);
                        
                        // Unlock Button
                        let unlock_button = egui::Button::new(
                            egui::RichText::new("🔓  Unlock Now")
                                .size(20.0)
                                .strong()
                        )
                        .fill(egui::Color32::from_rgb(60, 180, 80))
                        .min_size(egui::vec2(265.0, 60.0)) // Adjusted size to fit horizontally
                        .rounding(10.0);
                        
                        let unlock_response = ui.add_enabled(is_locked, unlock_button);
                        
                        if unlock_response.clicked() {
                            *KEYBOARD_LOCKED.lock().unwrap() = false;
                            *LOCK_START_TIME.lock().unwrap() = None;
                        }
                        
                        if unlock_response.hovered() && is_locked {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                    });

                    ui.add_space(35.0); // Spacing before footer
                    
                    // ========== FOOTER ==========
                    // Use a separator that spans the full width
                    ui.separator(); 
                    ui.add_space(10.0);
                    
                    ui.horizontal(|ui| {
                        // Ensure the footer content is horizontally centered within the window
                        ui.add_space(10.0);
                        
                        // Tip/Instruction Text
                        ui.label(
                            egui::RichText::new("💡 Tip:")
                                .size(14.0)
                                .color(egui::Color32::from_rgb(100, 180, 255))
                                .strong()
                        );
                        ui.label(
                            egui::RichText::new("Triple-click = 3 rapid clicks within 600ms")
                                .size(13.0)
                                .color(egui::Color32::from_rgb(140, 140, 140))
                        );
                        
                        // IN-APP CLOSE BUTTON
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                            let close_button = ui.add_enabled(!is_locked, 
                                egui::Button::new(
                                    egui::RichText::new("✖ Quit")
                                        .size(14.0)
                                        .color(egui::Color32::from_rgb(150, 150, 150))
                                )
                                .frame(false)
                            )
                            .on_hover_text("Close the application (disabled when locked)");

                            if close_button.clicked() {
                                frame.close();
                            }
                            
                            ui.add_space(10.0); 
                        });
                    });
                    
                    ui.add_space(5.0);
                    
                    ui.label(
                        egui::RichText::new("Protected by KeyLock Pro v1.0")
                            .size(12.0)
                            .color(egui::Color32::from_rgb(100, 100, 100))
                            .italics()
                    );
                });
                // --- End of Non-Scrollable Content ---
            }); // End of egui::Window::show
    }
}

/// Installs the Windows low-level keyboard and mouse hooks on a separate thread.
fn install_hooks() {
    std::thread::spawn(|| unsafe {
        SetWindowsHookExW(
            WH_KEYBOARD_LL,
            Some(keyboard_proc),
            None,
            0,
        ).expect("Failed to install keyboard hook");
        
        SetWindowsHookExW(
            WH_MOUSE_LL,
            Some(mouse_proc),
            None,
            0,
        ).expect("Failed to install mouse hook");
        
        // Message loop to keep the hooks alive
        let mut msg = windows::Win32::UI::WindowsAndMessaging::MSG::default();
        while windows::Win32::UI::WindowsAndMessaging::GetMessageW(&mut msg, None, 0, 0).into() {
            windows::Win32::UI::WindowsAndMessaging::TranslateMessage(&msg);
            windows::Win32::UI::WindowsAndMessaging::DispatchMessageW(&msg);
        }
    });
}

/// Low-level keyboard hook procedure.
unsafe extern "system" fn keyboard_proc(
    code: i32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // If the keyboard is locked, block the key event (return 1)
    if code == HC_ACTION as i32 && *KEYBOARD_LOCKED.lock().unwrap() {
        return LRESULT(1);
    }
    // Otherwise, pass the event to the next hook in the chain
    CallNextHookEx(HHOOK::default(), code, wparam, lparam)
}

/// Low-level mouse hook procedure.
unsafe extern "system" fn mouse_proc(
    code: i32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // Only process when a left mouse button down event occurs
    if code == HC_ACTION as i32 && wparam.0 as u32 == WM_LBUTTONDOWN {
        let mut clicks = LAST_CLICKS.lock().unwrap();
        let now = Instant::now();
        
        clicks.push(now);
        // Retain only the clicks that occurred within the last 600ms
        clicks.retain(|&t| now.duration_since(t).as_millis() < 600);
        
        // Check for a triple-click
        if clicks.len() >= 3 {
            // Unlock the keyboard
            *KEYBOARD_LOCKED.lock().unwrap() = false;
            *LOCK_START_TIME.lock().unwrap() = None;
            clicks.clear();
        }
    }
    // Pass the event to the next hook in the chain
    CallNextHookEx(HHOOK::default(), code, wparam, lparam)
}



//test