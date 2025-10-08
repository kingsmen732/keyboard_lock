#![windows_subsystem = "windows"]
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
    // Optimized window size to fit all content perfectly
    let window_size = egui::vec2(600.0, 480.0);
    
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
        resizable: false,
        decorated: false, 
        ..Default::default()
    };
    
    eframe::run_native(
        "KeyLock Cleaner - Triple Tap to unlock",
        options,
        Box::new(|cc| {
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

struct KeyLockApp {
    animation_time: f32,
}

impl Default for KeyLockApp {
    fn default() -> Self {
        install_hooks();
        Self {
            animation_time: 0.0,
        }
    }
}

impl eframe::App for KeyLockApp {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        let is_locked = *KEYBOARD_LOCKED.lock().unwrap();
        
        // Always request repaint for animation
        ctx.request_repaint_after(Duration::from_millis(16)); // ~60 FPS
        
        // Update animation time
        self.animation_time += 0.016;
        
        // Draw animated border around the entire window
        let painter = ctx.layer_painter(egui::LayerId::background());
        let rect = ctx.screen_rect();
        
        // Create pulsing/glowing border effect
        let time = self.animation_time;
        let pulse = (time * 2.5).sin() * 0.4 + 0.6; // Oscillates between 0.2 and 1.0
        let fast_pulse = (time * 4.0).sin() * 0.5 + 0.5; // Faster pulse for accents
        
        let border_color = if is_locked {
            egui::Color32::from_rgba_unmultiplied(
                255,
                (80.0 * pulse) as u8,
                (80.0 * pulse) as u8,
                255,
            )
        } else {
            egui::Color32::from_rgba_unmultiplied(
                (60.0 * pulse) as u8,
                (220.0 * pulse) as u8,
                (100.0 * pulse) as u8,
                255,
            )
        };
        
        // Draw outer glow effect with multiple strokes (more layers for stronger glow)
        for i in 0..5 {
            let thickness = 6.0 - i as f32;
            let alpha_mult = (5 - i) as f32 / 5.0;
            let [r, g, b, _] = border_color.to_array();
            let glow_color = egui::Color32::from_rgba_unmultiplied(
                r, g, b, (255.0 * alpha_mult * pulse * 0.4) as u8
            );
            
            painter.rect_stroke(
                rect.shrink(i as f32 * 3.0),
                8.0,
                egui::Stroke::new(thickness, glow_color),
            );
        }
        
        // Main border - thicker and more visible
        painter.rect_stroke(
            rect.shrink(2.0),
            8.0,
            egui::Stroke::new(4.0, border_color),
        );
        
        // Add animated corner accents
        let rotation = time * 1.2;
        let corner_inset = 15.0;
        
        for (i, (corner_pos, angle_offset)) in [
            (rect.left_top() + egui::vec2(corner_inset, corner_inset), 0.0),
            (rect.right_top() + egui::vec2(-corner_inset, corner_inset), std::f32::consts::FRAC_PI_2),
            (rect.right_bottom() + egui::vec2(-corner_inset, -corner_inset), std::f32::consts::PI),
            (rect.left_bottom() + egui::vec2(corner_inset, -corner_inset), std::f32::consts::PI * 1.5),
        ].iter().enumerate() {
            let angle = rotation + angle_offset + (i as f32 * 0.5);
            let radius = 8.0 + fast_pulse * 3.0;
            let offset_x = angle.cos() * 12.0;
            let offset_y = angle.sin() * 12.0;
            
            // Outer glow for corner accent
            painter.circle_filled(
                egui::pos2(corner_pos.x + offset_x, corner_pos.y + offset_y),
                radius + 2.0,
                egui::Color32::from_rgba_unmultiplied(
                    border_color.r(),
                    border_color.g(),
                    border_color.b(),
                    (100.0 * fast_pulse) as u8,
                ),
            );
            
            // Main corner accent
            painter.circle_filled(
                egui::pos2(corner_pos.x + offset_x, corner_pos.y + offset_y),
                radius,
                border_color,
            );
        }
        
        // Add traveling light effect along the edges
        let travel_speed = time * 3.0;
        let edge_positions = [
            // Top edge
            (rect.left_top(), rect.right_top(), travel_speed % 1.0),
            // Right edge
            (rect.right_top(), rect.right_bottom(), (travel_speed + 0.25) % 1.0),
            // Bottom edge
            (rect.right_bottom(), rect.left_bottom(), (travel_speed + 0.5) % 1.0),
            // Left edge
            (rect.left_bottom(), rect.left_top(), (travel_speed + 0.75) % 1.0),
        ];
        
        for (start, end, progress) in edge_positions {
            let pos = start + (end - start) * progress;
            let light_pulse = (progress * std::f32::consts::TAU).sin().abs();
            
            painter.circle_filled(
                pos,
                5.0,
                egui::Color32::from_rgba_unmultiplied(
                    255,
                    255,
                    255,
                    (180.0 * light_pulse) as u8,
                ),
            );
            
            // Light trail
            for j in 1..4 {
                let trail_pos = start + (end - start) * (progress - j as f32 * 0.05).max(0.0);
                painter.circle_filled(
                    trail_pos,
                    (5.0 - j as f32).max(1.0),
                    egui::Color32::from_rgba_unmultiplied(
                        border_color.r(),
                        border_color.g(),
                        border_color.b(),
                        (100.0 * light_pulse / j as f32) as u8,
                    ),
                );
            }
        }
        
        // Use a central panel instead of a window for better control
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(egui::Color32::from_rgb(18, 18, 18)))
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    // Compact spacing
                    ui.add_space(20.0); 
                    
                    // ========== HEADER ==========
                    ui.heading(
                        egui::RichText::new("🔐 KeyLock - Laptops cleaning :) ")
                            .size(38.0)
                            .strong()
                            .color(if is_locked {
                                egui::Color32::from_rgb(255, 100, 100)
                            } else {
                                egui::Color32::from_rgb(100, 200, 255)
                            })
                    );
                    
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new("Advanced Keyboard Protection from pets and cleaning purposes")
                            .size(14.0)
                            .color(egui::Color32::from_rgb(160, 160, 160))
                    );
                    
                    ui.add_space(18.0);
                    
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
                    
                    egui::Frame::none()
                        .fill(card_color)
                        .rounding(10.0)
                        .stroke(egui::Stroke::new(2.0, border_color))
                        .inner_margin(egui::style::Margin::same(22.0))
                        .outer_margin(egui::Margin::symmetric(30.0, 0.0))
                        .show(ui, |ui| {
                            ui.vertical_centered(|ui| {
                                let (icon, status_text, status_color) = if is_locked {
                                    ("🔒", "KEYBOARD LOCKED", egui::Color32::from_rgb(255, 120, 120))
                                } else {
                                    ("🔓", "KEYBOARD ACTIVE", egui::Color32::from_rgb(120, 255, 140))
                                };
                                
                                ui.label(egui::RichText::new(icon).size(50.0));
                                ui.add_space(8.0);
                                
                                ui.label(
                                    egui::RichText::new(status_text)
                                        .size(24.0)
                                        .strong()
                                        .color(status_color)
                                );
                                
                                ui.add_space(8.0);
                                
                                if is_locked {
                                    ui.label(
                                        egui::RichText::new("Triple-click to unlock")
                                            .size(13.0)
                                            .color(egui::Color32::from_rgb(200, 200, 200))
                                    );
                                    
                                    ui.add_space(6.0);
                                    
                                    if let Some(start_time) = *LOCK_START_TIME.lock().unwrap() {
                                        let duration = start_time.elapsed();
                                        let secs = duration.as_secs();
                                        let mins = secs / 60;
                                        let secs = secs % 60;
                                        
                                        ui.label(
                                            egui::RichText::new(format!("⏱ Locked: {:02}:{:02}", mins, secs))
                                                .size(17.0)
                                                .color(egui::Color32::from_rgb(255, 200, 100))
                                                .strong()
                                        );
                                    }
                                } else {
                                    ui.label(
                                        egui::RichText::new("All keys functional")
                                            .size(13.0)
                                            .color(egui::Color32::from_rgb(140, 255, 140))
                                    );
                                }
                            });
                        });
                    
                    ui.add_space(18.0);
                    
                    // ========== CONTROL BUTTONS ==========
                    ui.horizontal(|ui| {
                        ui.add_space(30.0);
                        
                        let lock_button = egui::Button::new(
                            egui::RichText::new("🔒 Lock")
                                .size(17.0)
                                .strong()
                        )
                        .fill(egui::Color32::from_rgb(180, 60, 60))
                        .min_size(egui::vec2(245.0, 48.0))
                        .rounding(10.0);
                        
                        let lock_response = ui.add_enabled(!is_locked, lock_button);
                        
                        if lock_response.clicked() {
                            *KEYBOARD_LOCKED.lock().unwrap() = true;
                            *LOCK_START_TIME.lock().unwrap() = Some(Instant::now());
                        }
                        
                        if lock_response.hovered() && !is_locked {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        
                        ui.add_space(10.0);
                        
                        let unlock_button = egui::Button::new(
                            egui::RichText::new("🔓 Unlock")
                                .size(17.0)
                                .strong()
                        )
                        .fill(egui::Color32::from_rgb(60, 180, 80))
                        .min_size(egui::vec2(245.0, 48.0))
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

                    ui.add_space(20.0);
                    
                    // ========== FOOTER ==========
                    ui.separator(); 
                    ui.add_space(6.0);
                    
                    // Tip section
                    ui.horizontal(|ui| {
                        ui.add_space(15.0);
                        
                        ui.label(
                            egui::RichText::new("💡 Tip:")
                                .size(12.0)
                                .color(egui::Color32::from_rgb(100, 180, 255))
                                .strong()
                        );
                        ui.label(
                            egui::RichText::new("3 rapid clicks within 600ms")
                                .size(11.0)
                                .color(egui::Color32::from_rgb(140, 140, 140))
                        );
                    });
                    
                    ui.add_space(6.0);
                    
                    // Bottom row with version and quit button
                    ui.horizontal(|ui| {
                        ui.add_space(15.0);
                        
                        ui.label(
                            egui::RichText::new("Protected by KeyLock Pro v1.0")
                                .size(10.0)
                                .color(egui::Color32::from_rgb(100, 100, 100))
                                .italics()
                        );
                        
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.add_space(15.0);
                            
                            let close_button = ui.add_enabled(!is_locked, 
                                egui::Button::new(
                                    egui::RichText::new("✖ Quit")
                                        .size(12.0)
                                        .color(egui::Color32::from_rgb(200, 200, 200))
                                )
                                .fill(egui::Color32::from_rgb(60, 30, 30))
                                .rounding(5.0)
                                .min_size(egui::vec2(60.0, 24.0))
                            )
                            .on_hover_text("Close application");

                            if close_button.clicked() {
                                frame.close();
                            }
                        });
                    });
                    
                    ui.add_space(8.0);
                });
            });
    }
}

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
        return LRESULT(1);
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
            *LOCK_START_TIME.lock().unwrap() = None;
            clicks.clear();
        }
    }
    CallNextHookEx(HHOOK::default(), code, wparam, lparam)
}