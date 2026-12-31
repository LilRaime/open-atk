/*
 * OpenATK - Native Desktop GUI Configuration Suite
 * Cross-platform native configuration app for ATK / VXE gaming mice.
 */

/* Hide black console window in release builds */
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod device_selector;
mod file_dialog;
mod icons;
mod macro_player;
mod models;
mod preferences;
mod sidebar;
mod single_instance;
mod state;
mod state_io;
mod theme;
mod toast;
mod tray;
mod ui_kit;
mod views;
mod worker;

use state::{AtkControlApp, NavItem};
use std::time::Duration;

use eframe::egui;

/* Embedded high-res photos for all supported mouse families (White & Black variants) */
const EMBEDDED_VXE_R1_WHITE_PNG: &[u8] = include_bytes!("../assets/mice/vxe_r1_white.png");
const EMBEDDED_VXE_R1_BLACK_PNG: &[u8] = include_bytes!("../assets/mice/vxe_r1_black.png");
const EMBEDDED_VGN_F1_WHITE_PNG: &[u8] = include_bytes!("../assets/mice/vgn_f1_white.png");
const EMBEDDED_VGN_F1_BLACK_PNG: &[u8] = include_bytes!("../assets/mice/vgn_f1_black.png");
const EMBEDDED_ATK_MADR_WHITE_PNG: &[u8] = include_bytes!("../assets/mice/atk_madr_white.png");
const EMBEDDED_ATK_MADR_BLACK_PNG: &[u8] = include_bytes!("../assets/mice/atk_madr_black.png");
const EMBEDDED_ATK_F1_WHITE_PNG: &[u8] = include_bytes!("../assets/mice/atk_blazing_sky_f1_white.png");
const EMBEDDED_ATK_F1_BLACK_PNG: &[u8] = include_bytes!("../assets/mice/atk_blazing_sky_f1_black.png");
const EMBEDDED_ATK_X1_WHITE_PNG: &[u8] = include_bytes!("../assets/mice/atk_blazing_sky_x1_white.png");
const EMBEDDED_ATK_X1_BLACK_PNG: &[u8] = include_bytes!("../assets/mice/atk_blazing_sky_x1_black.png");
const EMBEDDED_ATK_A9_WHITE_PNG: &[u8] = include_bytes!("../assets/mice/atk_dragonfly_a9_ultimate_white.png");
const EMBEDDED_ATK_A9_BLACK_PNG: &[u8] = include_bytes!("../assets/mice/atk_dragonfly_a9_ultimate_black.png");
/* Embedded official ATK vector logo rendered in high resolution */
const EMBEDDED_ATK_LOGO_PNG: &[u8] = include_bytes!("../assets/atk_logo.png");
/* Embedded application window/taskbar icon (256x256) */
const EMBEDDED_APP_ICON_PNG: &[u8] = include_bytes!("../assets/app_icon.png");

fn load_window_icon() -> Option<egui::IconData> {
    if let Ok(img) = image::load_from_memory(EMBEDDED_APP_ICON_PNG) {
        let rgba = img.to_rgba8();
        let (width, height) = (img.width(), img.height());
        Some(egui::IconData {
            rgba: rgba.into_raw(),
            width,
            height,
        })
    } else {
        None
    }
}

fn parse_preview_args<I: Iterator<Item = String>>(
    mut args: I,
) -> (models::PreviewFeatures, Option<NavItem>) {
    let parse_polling = |val: &str| -> Option<u16> {
        match val.to_ascii_lowercase().as_str() {
            "4k" | "4000" => Some(4000),
            "8k" | "8000" => Some(8000),
            _ => None,
        }
    };

    let mut preview = models::PreviewFeatures::default();
    let mut initial_nav: Option<NavItem> = None;

    while let Some(arg) = args.next() {
        if arg == "--preview-all" {
            preview.polling_ceiling = Some(8000);
            preview.onboard_profiles = true;
            preview.sensor_angle = true;
            preview.lod_07mm = true;
            preview.paw3950_ultra = true;
        } else if arg == "--preview-4k" {
            preview.polling_ceiling = Some(4000);
            initial_nav.get_or_insert(NavItem::PerformanceSettings);
        } else if arg == "--preview-8k" {
            preview.polling_ceiling = Some(8000);
            initial_nav.get_or_insert(NavItem::PerformanceSettings);
        } else if arg == "--preview-polling" {
            if let Some(val) = args.next() {
                if let Some(hz) = parse_polling(&val) {
                    preview.polling_ceiling = Some(hz);
                    initial_nav.get_or_insert(NavItem::PerformanceSettings);
                }
            }
        } else if let Some(val) = arg.strip_prefix("--preview-polling=") {
            if let Some(hz) = parse_polling(val) {
                preview.polling_ceiling = Some(hz);
                initial_nav.get_or_insert(NavItem::PerformanceSettings);
            }
        } else if arg == "--preview-profiles" {
            preview.onboard_profiles = true;
            initial_nav.get_or_insert(NavItem::ConfigManagement);
        } else if arg == "--preview-angle" {
            preview.sensor_angle = true;
            initial_nav.get_or_insert(NavItem::ParameterSettings);
        } else if arg == "--preview-lod" {
            preview.lod_07mm = true;
            initial_nav.get_or_insert(NavItem::ParameterSettings);
        } else if arg == "--preview-ultra" {
            preview.paw3950_ultra = true;
            initial_nav.get_or_insert(NavItem::DpiSettings);
        }
    }
    (preview, initial_nav)
}

fn main() -> eframe::Result<()> {
    /* Ensure only one OpenATK instance owns the USB HID channel and tray icon */
    let _instance_guard = match single_instance::acquire_or_activate() {
        Some(guard) => guard,
        None => return Ok(()),
    };

    /* Initialize Windows native dark mode early for standard Win32 menus and controls */
    tray::enable_dark_mode_for_app();

    let start_minimized = std::env::args().any(|arg| arg == "--minimized" || arg == "-m");
    let (preview_features, initial_nav) = parse_preview_args(std::env::args());

    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1200.0, 800.0])
        .with_min_inner_size([980.0, 640.0])
        .with_title("OpenATK");

    if start_minimized {
        viewport = viewport.with_visible(false);
    }

    if let Some(icon) = load_window_icon() {
        viewport = viewport.with_icon(icon);
    }

    /* Initialize background system tray icon */
    tray::init_tray();

    let options = eframe::NativeOptions {
        viewport,
        centered: true,
        persist_window: false,
        ..Default::default()
    };

    eframe::run_native(
        "OpenATK",
        options,
        Box::new(|cc| {
            theme::setup_custom_theme(&cc.egui_ctx);
            tray::register_egui_ctx(cc.egui_ctx.clone());
            worker::register_egui_ctx(cc.egui_ctx.clone());

            /* Start background thread to flush DirectX 12 driver init heaps once the window is up */
            std::thread::spawn(|| {
                std::thread::sleep(std::time::Duration::from_millis(2000));
                tray::trim_working_set();
            });

            /* Start global low-level Windows hook for bound macro reproduction */
            macro_player::start_mouse_macro_hook();

            let mut app = AtkControlApp::new();
            if start_minimized {
                app.is_minimized_to_tray = true;
            }
            app.preview = preview_features;
            if let Some(nav) = initial_nav {
                app.active_nav = nav;
            }

            /* Load and register embedded mouse textures for all supported families */
            let load_tex = |name: &str, bytes: &[u8]| -> Option<egui::TextureHandle> {
                if let Ok(img) = image::load_from_memory(bytes) {
                    let rgba = img.to_rgba8();
                    let size = [img.width() as usize, img.height() as usize];
                    let color_image = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_flat_samples().as_slice());
                    Some(cc.egui_ctx.load_texture(name, color_image, Default::default()))
                } else {
                    None
                }
            };

            let r1_w = load_tex("vxe_r1_white", EMBEDDED_VXE_R1_WHITE_PNG);
            let r1_b = load_tex("vxe_r1_black", EMBEDDED_VXE_R1_BLACK_PNG);
            let f1_w = load_tex("vgn_f1_white", EMBEDDED_VGN_F1_WHITE_PNG);
            let f1_b = load_tex("vgn_f1_black", EMBEDDED_VGN_F1_BLACK_PNG);
            let madr_w = load_tex("atk_madr_white", EMBEDDED_ATK_MADR_WHITE_PNG);
            let madr_b = load_tex("atk_madr_black", EMBEDDED_ATK_MADR_BLACK_PNG);
            let atk_f1_w = load_tex("atk_f1_white", EMBEDDED_ATK_F1_WHITE_PNG);
            let atk_f1_b = load_tex("atk_f1_black", EMBEDDED_ATK_F1_BLACK_PNG);
            let atk_x1_w = load_tex("atk_x1_white", EMBEDDED_ATK_X1_WHITE_PNG);
            let atk_x1_b = load_tex("atk_x1_black", EMBEDDED_ATK_X1_BLACK_PNG);
            let atk_a9_w = load_tex("atk_a9_white", EMBEDDED_ATK_A9_WHITE_PNG);
            let atk_a9_b = load_tex("atk_a9_black", EMBEDDED_ATK_A9_BLACK_PNG);

            app.vxe_r1_white_texture = r1_w.clone();
            app.vxe_r1_black_texture = r1_b.clone();
            app.mouse_white_texture = r1_w.clone();
            app.mouse_texture = r1_w;
            app.mouse_black_texture = r1_b;

            app.vgn_f1_white_texture = f1_w;
            app.vgn_f1_black_texture = f1_b;

            app.atk_madr_white_texture = madr_w;
            app.atk_madr_black_texture = madr_b;

            app.atk_f1_white_texture = atk_f1_w;
            app.atk_f1_black_texture = atk_f1_b;

            app.atk_x1_white_texture = atk_x1_w;
            app.atk_x1_black_texture = atk_x1_b;

            app.atk_a9_white_texture = atk_a9_w;
            app.atk_a9_black_texture = atk_a9_b;

            /* Load and register the embedded ATK logo texture */
            if let Ok(img) = image::load_from_memory(EMBEDDED_ATK_LOGO_PNG) {
                let rgba = img.to_rgba8();
                let size = [img.width() as usize, img.height() as usize];
                let color_image = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_flat_samples().as_slice());
                let texture = cc.egui_ctx.load_texture("atk_logo", color_image, Default::default());
                app.atk_logo_texture = Some(texture);
            }

            Ok(Box::new(app))
        }),
    )
}

impl eframe::App for AtkControlApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        /* Track foreground focus state so background worker pauses USB polling while user is in Chrome Web Hub */
        let is_window_focused = ctx.input(|i| i.focused);
        state::APP_FOCUSED.store(is_window_focused, std::sync::atomic::Ordering::Relaxed);

        /* Check if user requested window restore via system tray icon */
        if tray::should_restore_window() {
            self.is_minimized_to_tray = false;
            state::APP_FOCUSED.store(true, std::sync::atomic::Ordering::Relaxed);
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            ctx.request_repaint();
        }

        /* Check if user selected Exit from system tray context menu */
        if tray::should_exit() {
            self.preferences.save();
            self.sync_and_save_macros();
            tray::remove_tray();
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            std::process::exit(0);
        }

        /* Minimize to tray on close if enabled in preferences, otherwise exit application completely */
        if ctx.input(|i| i.viewport().close_requested()) {
            if self.preferences.minimize_to_tray {
                self.is_minimized_to_tray = true;
                state::APP_FOCUSED.store(false, std::sync::atomic::Ordering::Relaxed);
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
                tray::trim_working_set();
            } else {
                self.preferences.save();
                self.sync_and_save_macros();
                tray::remove_tray();
                std::process::exit(0);
            }
        }

        /* Check low battery threshold and show desktop toast notification */
        self.check_low_battery_warning();

        /* Drain updates from background worker thread (zero latency, zero UI blocking) */
        self.drain_device_updates();
        self.drain_file_dialog_results();

        /* Execute quick-switch actions triggered from the system tray menu */
        for action in tray::take_tray_actions() {
            match action {
                tray::TrayAction::SwitchStage(s) => self.apply_active_stage(s),
                tray::TrayAction::SwitchProfile(p) => self.apply_profile(p),
            }
        }

        /* Update tray tooltip and quick-switch menu state */
        tray::update_tray_state(tray::TraySnapshot {
            connected: self.connected,
            model_name: self.mouse.model_name.clone(),
            battery_pct: self.mouse.battery_pct,
            is_charging: self.mouse.is_charging,
            active_stage: self.mouse.active_stage,
            stage_count: self.mouse.stage_count,
            stages_dpi: self.mouse.stages_dpi.clone(),
            active_profile: self.mouse.active_profile,
        });

        /* If minimized to tray, sleep to prevent winit from busy-waiting on hidden window */
        if self.is_minimized_to_tray {
            std::thread::sleep(Duration::from_millis(200));
            return;
        }

        /* One-time memory trim 1.5s after launch to flush DirectX 12 driver initialization buffers */
        if !self.initial_trim_done && self.startup_time.elapsed() >= Duration::from_millis(1500) {
            self.initial_trim_done = true;
            tray::trim_working_set();
        }

        /* Reactive frame scheduling: avoids continuous 33 FPS GPU rendering while idle */
        if self.toast.as_ref().is_some_and(|t| t.duration.is_some()) {
            /* Active timed toast notification: animate progress bar smoothly */
            ctx.request_repaint_after(Duration::from_millis(33));
        } else if is_window_focused {
            /* Gentle 1-second pulse for telemetry/battery while window is in foreground */
            ctx.request_repaint_after(Duration::from_secs(1));
        }

        /* Left sidebar (width 250px for spacious layout) with auto-scrolling when content overflows */
        let sidebar_right = egui::SidePanel::left("left_sidebar")
            .resizable(false)
            .exact_width(250.0)
            .show_separator_line(true)
            .frame(
                egui::Frame::none()
                    .fill(theme::COLOR_BG_SIDEBAR)
                    .inner_margin(egui::Margin::symmetric(14.0, 10.0)),
            )
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing = egui::Vec2::new(0.0, 2.0);

                /* Bottom toolbar is allocated at the bottom first so it never overlaps content */
                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.add_space(2.0);
                    sidebar::render_bottom_toolbar(ui, self);
                    ui.add_space(4.0);

                    /* Content area above the toolbar scrolls smoothly if needed */
                    ui.with_layout(egui::Layout::top_down(egui::Align::LEFT), |ui| {
                        egui::ScrollArea::vertical()
                            .auto_shrink([false, false])
                            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded)
                            .show(ui, |ui| {
                                sidebar::render_sidebar_content(ui, self);
                            });
                    });
                });
            })
            .response
            .rect
            .right();

        /* Static bottom disclaimer footer */
        let footer_top = egui::TopBottomPanel::bottom("bottom_disclaimer")
            .show_separator_line(true)
            .frame(
                egui::Frame::none()
                    .fill(theme::COLOR_BG_CANVAS)
                    .inner_margin(egui::Margin::symmetric(24.0, 8.0)),
            )
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.label(
                        egui::RichText::new("Unofficial Community Suite — Not an official ATK product")
                            .size(11.5)
                            .color(theme::COLOR_TEXT_DIM),
                    );
                });
            })
            .response
            .rect
            .top();

        /* Main content canvas with vertical ScrollArea so content never gets cut off */
        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(theme::COLOR_BG_CANVAS)
                    .inner_margin(egui::Margin {
                        left: 24.0,
                        right: 4.0,
                        top: 24.0,
                        bottom: 0.0,
                    }),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        egui::Frame::none()
                            .inner_margin(egui::Margin {
                                left: 0.0,
                                right: 20.0,
                                top: 0.0,
                                bottom: 12.0,
                            })
                            .show(ui, |ui| {
                                match self.active_nav {
                                    NavItem::KeyChange => views::key_change::render_key_change_view(ui, self),
                                    NavItem::MacroSettings => views::macro_view::render_macro_view(ui, self),
                                    NavItem::DpiSettings => views::dpi::render_dpi_view(ui, self),
                                    NavItem::PerformanceSettings => views::performance::render_performance_view(ui, self),
                                    NavItem::ParameterSettings => views::parameters::render_parameter_view(ui, self),
                                    NavItem::ConfigManagement => views::config::render_config_management_view(ui, self),
                                    NavItem::OtherSettings => views::other::render_other_settings_view(ui, self),
                                }
                            });
                    });
            });

        /* Floating bottom-center toast rendered over content without shifting layout */
        let screen = ctx.screen_rect();
        let toast_canvas = egui::Rect::from_min_max(
            egui::Pos2::new(sidebar_right, screen.top()),
            egui::Pos2::new(screen.right(), footer_top),
        );
        toast::render_toast_overlay(ctx, self, toast_canvas);
    }
}
