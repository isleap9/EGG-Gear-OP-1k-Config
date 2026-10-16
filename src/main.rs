#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod device;
mod keys;
mod protocol;

use device::{DeviceHandle, Event, Request};
use eframe::egui::{self, Color32, RichText, Stroke, Vec2};
use protocol::*;

const TITLE: &str = "Endgame Gear OP1 8k Configuration Tool";
const SOFTWARE_VERSION: &str = "V1.12";
const ACCENT: Color32 = Color32::from_rgb(0xF2, 0xC1, 0x00);
const LABEL_WIDTH: f32 = 70.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Basic,
    Advanced,
    Mapping,
}

struct KeyboardDialog {
    button: Button,
    modifiers: u8,
    key: u16,
}

struct FixedCpiDialog {
    button: Button,
    xy: bool,
    x: u16,
    y: u16,
}

enum Dialog {
    Keyboard(KeyboardDialog),
    FixedCpi(FixedCpiDialog),
    ConfirmReset,
}

struct App {
    device: DeviceHandle,
    connected: bool,
    busy: bool,
    firmware: String,
    /// Settings as last read from / written to the mouse.
    applied: Config,
    config: Config,
    xy_settings: bool,
    tab: Tab,
    dialog: Option<Dialog>,
    status: String,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        apply_theme(&cc.egui_ctx);
        let config = Config::default();
        App {
            device: DeviceHandle::spawn(cc.egui_ctx.clone()),
            connected: false,
            busy: false,
            firmware: String::new(),
            xy_settings: config.any_stage_split(),
            applied: config.clone(),
            config,
            tab: Tab::Basic,
            dialog: None,
            status: "Searching for the OP1 8k...".into(),
        }
    }

    fn load(&mut self, cfg: Config) {
        self.xy_settings = cfg.any_stage_split();
        self.applied = cfg.clone();
        self.config = cfg;
    }

    fn handle_events(&mut self) {
        while let Some(ev) = self.device.poll() {
            match ev {
                Event::Connected { firmware, config } => {
                    self.connected = true;
                    self.firmware = firmware.unwrap_or_default();
                    match config {
                        Some(cfg) => {
                            self.load(cfg);
                            self.status = "Mouse connected.".into();
                        }
                        None => self.status = "Mouse connected, but its settings could not be read.".into(),
                    }
                }
                Event::Disconnected => {
                    self.connected = false;
                    self.busy = false;
                    self.firmware.clear();
                    self.status = "Mouse disconnected.".into();
                }
                Event::Applied(res) => {
                    self.busy = false;
                    match res {
                        Ok(()) => {
                            self.applied = self.config.clone();
                            self.status = "Settings applied.".into();
                        }
                        Err(e) => self.status = format!("Apply failed: {e}"),
                    }
                }
                Event::FactoryReset(res) => {
                    self.busy = false;
                    match res {
                        Ok(cfg) => {
                            self.load(cfg.unwrap_or_default());
                            self.status = "Factory settings restored.".into();
                        }
                        Err(e) => self.status = format!("Factory reset failed: {e}"),
                    }
                }
            }
        }
    }

    fn dirty(&self) -> bool {
        !self.config.settings_eq(&self.applied)
    }

    fn info_panel(&mut self, ui: &mut egui::Ui) {
        group(ui, "Info", |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.add_sized([120.0, 18.0], egui::Label::new("Firmware Version :"));
                        let fw = if self.connected && !self.firmware.is_empty() { &self.firmware } else { "-" };
                        ui.label(RichText::new(fw).strong());
                    });
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.add_sized([120.0, 18.0], egui::Label::new("Software Version :"));
                        ui.label(RichText::new(SOFTWARE_VERSION).strong());
                    });
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Max), |ui| {
                    let enabled = self.connected && !self.busy;
                    if ui.add_enabled(enabled, egui::Button::new("Factory Reset")).clicked() {
                        self.dialog = Some(Dialog::ConfirmReset);
                    }
                });
            });
        });
    }

    fn tab_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            for (tab, name) in [
                (Tab::Basic, "Basic Settings"),
                (Tab::Advanced, "Advanced Settings"),
                (Tab::Mapping, "Button Mapping"),
            ] {
                let selected = self.tab == tab;
                let text = if selected { RichText::new(name).color(Color32::WHITE).strong() } else { RichText::new(name) };
                if ui.add(egui::SelectableLabel::new(selected, text)).clicked() {
                    self.tab = tab;
                }
            }
        });
    }

    fn basic_tab(&mut self, ui: &mut egui::Ui) {
        let c = &mut self.config;
        egui::Grid::new("basic_top").num_columns(4).spacing([24.0, 12.0]).show(ui, |ui| {
            ui.label("LOD:");
            let mut lod = c.lod();
            combo(ui, "lod", lod.label(), |ui| {
                for l in Lod::ALL {
                    ui.selectable_value(&mut lod, l, l.label());
                }
            });
            c.set_lod(lod);
            let mut angle = c.angle_snapping();
            ui.checkbox(&mut angle, "Angle Snapping");
            c.set_angle_snapping(angle);
            ui.label("");
            ui.end_row();

            ui.label("CPI Levels:");
            let mut count = c.stage_count();
            combo(ui, "levels", &count.to_string(), |ui| {
                for n in 1..=STAGES {
                    ui.selectable_value(&mut count, n, n.to_string());
                }
            });
            c.set_stage_count(count);
            if ui.checkbox(&mut self.xy_settings, "X/Y Settings").changed() && !self.xy_settings {
                for s in 0..STAGES {
                    let (x, _) = c.stage_cpi(s);
                    c.set_stage_cpi(s, x, x);
                }
            }
            let mut ripple = c.ripple_control();
            ui.checkbox(&mut ripple, "Ripple Control");
            c.set_ripple_control(ripple);
            ui.end_row();
        });

        ui.add_space(18.0);
        for stage in 0..c.stage_count() {
            let (mut x, mut y) = c.stage_cpi(stage);
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(LABEL_WIDTH);
                    let label = if stage == c.active_stage() {
                        RichText::new(format!("CPI {}", stage + 1)).strong()
                    } else {
                        RichText::new(format!("CPI {}", stage + 1))
                    };
                    ui.label(label);
                    let [r, g, b] = STAGE_COLORS[stage];
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(26.0, 12.0), egui::Sense::hover());
                    ui.painter().rect_filled(rect, 2.0, Color32::from_rgb(r, g, b));
                });
                ui.vertical(|ui| {
                    if cpi_row(ui, "X:", &mut x) && !self.xy_settings {
                        y = x;
                    }
                    if self.xy_settings {
                        cpi_row(ui, "Y:", &mut y);
                    }
                });
            });
            c.set_stage_cpi(stage, x, y);
            ui.add_space(14.0);
        }
    }

    fn advanced_tab(&mut self, ui: &mut egui::Ui) {
        let c = &mut self.config;
        ui.horizontal(|ui| {
            let mut sync = c.motion_sync();
            if ui.checkbox(&mut sync, "Motion Sync").changed() {
                c.set_motion_sync(sync);
                // 8000 Hz is unavailable with Motion Sync; the original drops to 4000 Hz.
                if sync && c.polling_rate() == PollingRate::Hz8000 {
                    c.set_polling_rate(PollingRate::Hz4000);
                }
            }
            ui.add_space(8.0);
            ui.label("Polling Rate");
            let glass = c.glass_mode();
            let mut rate = c.polling_rate();
            ui.add_enabled_ui(!glass, |ui| {
                // Glass Mode pins the sensor to 1000 Hz; the stored rate is kept for later.
                let shown = if glass { PollingRate::Hz1000.label() } else { rate.label() };
                combo(ui, "polling", shown, |ui| {
                    for r in PollingRate::ALL {
                        if r == PollingRate::Hz8000 && c.motion_sync() {
                            continue;
                        }
                        ui.selectable_value(&mut rate, r, r.label());
                    }
                });
            });
            c.set_polling_rate(rate);
            ui.add_space(8.0);
            let mut slam = c.slamclick_filter();
            ui.checkbox(&mut slam, "Slamclick Filter");
            c.set_slamclick_filter(slam);
            let mut jitter = c.motion_jitter_filter();
            ui.checkbox(&mut jitter, "Motion Jitter Filter");
            c.set_motion_jitter_filter(jitter);
            let mut glass = c.glass_mode();
            ui.checkbox(&mut glass, "Glass Mode");
            c.set_glass_mode(glass);
        });

        ui.add_space(24.0);
        egui::Grid::new("debounce").num_columns(4).spacing([12.0, 22.0]).show(ui, |ui| {
            for (button, name, spdt) in [
                (Button::Left, "Left Button Multiclick Filter", true),
                (Button::Right, "Right Button Multiclick Filter", true),
                (Button::Middle, "Middle Button Multiclick Filter", false),
                (Button::Forward, "Forward Button Multiclick Filter", false),
                (Button::Back, "Back Button Multiclick Filter", false),
            ] {
                ui.label(name);
                let mut mode = c.spdt_mode(button);
                let mut ms = c.debounce_ms(button);
                ui.add_enabled_ui(mode == SpdtMode::Off, |ui| {
                    ui.spacing_mut().slider_width = 220.0;
                    ui.add(egui::Slider::new(&mut ms, 0..=DEBOUNCE_MAX).show_value(false));
                    ui.add(egui::DragValue::new(&mut ms).range(0..=DEBOUNCE_MAX).suffix(" ms"));
                });
                if spdt {
                    ui.horizontal(|ui| {
                        ui.label("SPDT:");
                        combo(ui, name, mode.label(), |ui| {
                            for m in SpdtMode::ALL {
                                ui.selectable_value(&mut mode, m, m.label());
                            }
                        });
                    });
                }
                c.set_debounce(button, mode, ms);
                ui.end_row();
            }
        });
    }

    fn mapping_tab(&mut self, ui: &mut egui::Ui) {
        let mut left_handed = self.config.left_handed();
        if ui.checkbox(&mut left_handed, "Left-handed Mode").changed() {
            let (l, r) = if left_handed { (MOUSE_RIGHT, MOUSE_LEFT) } else { (MOUSE_LEFT, MOUSE_RIGHT) };
            self.config.set_button(Button::Left, ButtonAction::Mouse(l));
            self.config.set_button(Button::Right, ButtonAction::Mouse(r));
        }
        ui.add_space(18.0);
        let first = if left_handed { (Button::Left, "Left Button") } else { (Button::Right, "Right Button") };
        egui::Grid::new("mapping").num_columns(2).spacing([40.0, 14.0]).show(ui, |ui| {
            for (button, name) in [
                first,
                (Button::Middle, "Middle Button"),
                (Button::Forward, "Forward Button"),
                (Button::Back, "Back Button"),
                (Button::WheelUp, "Wheel Up"),
                (Button::WheelDown, "Wheel Down"),
            ] {
                ui.label(name);
                self.action_menu(ui, button);
                ui.end_row();
            }
        });
    }

    fn action_menu(&mut self, ui: &mut egui::Ui, button: Button) {
        let current = self.config.button(button);
        let wheel = matches!(button, Button::WheelUp | Button::WheelDown);
        let mut chosen = None;
        let label = RichText::new(current.label()).strong();
        ui.add_sized([240.0, 24.0], |ui: &mut egui::Ui| {
            ui.menu_button(label, |ui| {
                ui.set_min_width(160.0);
                ui.menu_button("MOUSE", |ui| {
                    for (action, name) in [
                        (ButtonAction::Mouse(MOUSE_LEFT), "LEFT CLICK"),
                        (ButtonAction::Mouse(MOUSE_RIGHT), "RIGHT CLICK"),
                        (ButtonAction::Mouse(MOUSE_MIDDLE), "MIDDLE CLICK"),
                        (ButtonAction::Mouse(MOUSE_FORWARD), "FORWARD"),
                        (ButtonAction::Mouse(MOUSE_BACK), "BACK"),
                        (ButtonAction::ScrollUp, "SCROLL UP"),
                        (ButtonAction::ScrollDown, "SCROLL DOWN"),
                    ] {
                        if ui.button(name).clicked() {
                            chosen = Some(action);
                            ui.close_menu();
                        }
                    }
                });
                if ui.button("KEYBOARD KEY").clicked() {
                    let (modifiers, key) = match current {
                        ButtonAction::Keyboard { modifiers, key } => (modifiers, key),
                        _ => (0, 0),
                    };
                    self.dialog = Some(Dialog::Keyboard(KeyboardDialog { button, modifiers, key }));
                    ui.close_menu();
                }
                ui.menu_button("CPI", |ui| {
                    if ui.button("CPI LOOP").clicked() {
                        chosen = Some(ButtonAction::CpiLoop);
                        ui.close_menu();
                    }
                    if !wheel && ui.button("FIXED CPI").clicked() {
                        let (x, y) = match current {
                            ButtonAction::FixedCpi { x, y } => (snap_cpi(x as u32), snap_cpi(y as u32)),
                            _ => self.config.stage_cpi(0),
                        };
                        self.dialog = Some(Dialog::FixedCpi(FixedCpiDialog { button, xy: x != y, x, y }));
                        ui.close_menu();
                    }
                });
                ui.menu_button("MEDIA", |ui| {
                    for m in Media::ALL {
                        if ui.button(m.label()).clicked() {
                            chosen = Some(ButtonAction::Media(m));
                            ui.close_menu();
                        }
                    }
                });
                if ui.button("DISABLE").clicked() {
                    chosen = Some(ButtonAction::Disable);
                    ui.close_menu();
                }
            })
            .response
        });
        if let Some(action) = chosen {
            self.config.set_button(button, action);
        }
    }

    fn dialogs(&mut self, ctx: &egui::Context) {
        let Some(dialog) = self.dialog.as_mut() else { return };
        let mut close = false;
        let mut result: Option<(Button, ButtonAction)> = None;
        let mut reset = false;
        let title = match dialog {
            Dialog::Keyboard(_) => "KEYBOARD KEY",
            Dialog::FixedCpi(_) => "FIXED CPI",
            Dialog::ConfirmReset => "Factory Reset",
        };
        let mut open = true;
        egui::Window::new(title)
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| match dialog {
                Dialog::Keyboard(d) => {
                    capture_key(ctx, d);
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label("Enter a key:");
                        let text = if d.key == 0 { "press a key...".to_string() } else { keys::key_name(d.key) };
                        egui::Frame::none()
                            .stroke(Stroke::new(1.0_f32, ACCENT))
                            .inner_margin(egui::Margin::symmetric(10.0, 4.0))
                            .show(ui, |ui| {
                                ui.set_min_width(130.0);
                                ui.label(RichText::new(text).strong());
                            });
                        combo(ui, "key_pick", "or pick", |ui| {
                            egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                                for &(usage, name) in keys::KEYS {
                                    ui.selectable_value(&mut d.key, usage, name);
                                }
                            });
                        });
                    });
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        for (bit, name) in [(MOD_SHIFT, "SHIFT"), (MOD_CTRL, "CTRL"), (MOD_WIN, "WIN"), (MOD_ALT, "ALT")] {
                            let mut on = d.modifiers & bit != 0;
                            if ui.checkbox(&mut on, name).changed() {
                                d.modifiers ^= bit;
                            }
                        }
                    });
                    ui.add_space(6.0);
                    ui.label(RichText::new(keys::combo_label(d.modifiers, d.key)).color(ACCENT));
                    ui.add_space(6.0);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                        let ok = d.key != 0 || d.modifiers != 0;
                        if ui.add_enabled(ok, egui::Button::new("OK")).clicked() {
                            result = Some((d.button, ButtonAction::Keyboard { modifiers: d.modifiers, key: d.key }));
                        }
                    });
                }
                Dialog::FixedCpi(d) => {
                    if ui.checkbox(&mut d.xy, "X/Y Settings").changed() && !d.xy {
                        d.y = d.x;
                    }
                    ui.add_space(8.0);
                    if cpi_row(ui, "X:", &mut d.x) && !d.xy {
                        d.y = d.x;
                    }
                    if d.xy {
                        cpi_row(ui, "Y:", &mut d.y);
                    }
                    ui.add_space(6.0);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                        if ui.button("OK").clicked() {
                            result = Some((d.button, ButtonAction::FixedCpi { x: d.x, y: d.y }));
                        }
                    });
                }
                Dialog::ConfirmReset => {
                    ui.label("Restore the mouse to its factory settings?");
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.button("Factory Reset").clicked() {
                            reset = true;
                        }
                        if ui.button("Cancel").clicked() {
                            close = true;
                        }
                    });
                }
            });
        if let Some((button, action)) = result {
            self.config.set_button(button, action);
            close = true;
        }
        if reset {
            self.busy = true;
            self.status = "Restoring factory settings...".into();
            self.device.send(Request::FactoryReset);
            close = true;
        }
        if close || !open {
            self.dialog = None;
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_events();
        let modal = self.dialog.is_some();

        egui::TopBottomPanel::bottom("footer").show(ctx, |ui| {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let dot = if self.connected { Color32::from_rgb(0x4C, 0xC3, 0x5A) } else { Color32::from_rgb(0xD9, 0x4A, 0x4A) };
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(10.0), egui::Sense::hover());
                ui.painter().circle_filled(rect.center(), 4.0, dot);
                ui.label(RichText::new(&self.status).weak());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let enabled = !modal && self.connected && !self.busy && self.dirty();
                    let apply = egui::Button::new(RichText::new("APPLY").strong()).min_size(Vec2::new(90.0, 26.0));
                    if ui.add_enabled(enabled, apply).clicked() {
                        self.busy = true;
                        self.status = "Applying settings...".into();
                        self.device.send(Request::Apply(self.config.clone()));
                    }
                    if self.busy {
                        ui.spinner();
                    }
                });
            });
            ui.add_space(6.0);
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_enabled_ui(!modal, |ui| {
                self.info_panel(ui);
                ui.add_space(12.0);
                self.tab_bar(ui);
                egui::Frame::group(ui.style()).inner_margin(egui::Margin::same(20.0)).show(ui, |ui| {
                    ui.set_min_size(ui.available_size());
                    ui.add_enabled_ui(self.connected && !self.busy, |ui| match self.tab {
                        Tab::Basic => self.basic_tab(ui),
                        Tab::Advanced => self.advanced_tab(ui),
                        Tab::Mapping => self.mapping_tab(ui),
                    });
                });
            });
        });

        self.dialogs(ctx);
    }
}

/// Records the next key press (and held modifiers) into the keyboard dialog.
fn capture_key(ctx: &egui::Context, d: &mut KeyboardDialog) {
    ctx.input(|i| {
        for ev in &i.events {
            if let egui::Event::Key { key, pressed: true, modifiers, .. } = ev {
                if let Some(usage) = keys::usage_from_egui(*key) {
                    d.key = usage;
                    d.modifiers = 0;
                    if modifiers.ctrl {
                        d.modifiers |= MOD_CTRL;
                    }
                    if modifiers.shift {
                        d.modifiers |= MOD_SHIFT;
                    }
                    if modifiers.alt {
                        d.modifiers |= MOD_ALT;
                    }
                }
            }
        }
    });
}

/// A labelled CPI slider with a numeric field; returns true when the value changed.
fn cpi_row(ui: &mut egui::Ui, label: &str, value: &mut u16) -> bool {
    let before = *value;
    ui.horizontal(|ui| {
        ui.add_sized([20.0, 18.0], egui::Label::new(label));
        ui.spacing_mut().slider_width = 360.0;
        ui.add(egui::Slider::new(value, CPI_MIN..=CPI_MAX).step_by(CPI_STEP as f64).show_value(false));
        let mut v = *value as u32;
        ui.add(egui::DragValue::new(&mut v).speed(CPI_STEP as f64).range(CPI_MIN..=CPI_MAX));
        *value = snap_cpi(v);
    });
    *value != before
}

fn combo(ui: &mut egui::Ui, id: &str, selected: &str, add: impl FnOnce(&mut egui::Ui)) {
    egui::ComboBox::from_id_source(id).width(110.0).selected_text(selected).show_ui(ui, add);
}

fn group(ui: &mut egui::Ui, title: &str, add: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::group(ui.style()).inner_margin(egui::Margin::same(12.0)).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.label(RichText::new(title).color(ACCENT).strong());
        add(ui);
    });
}

fn apply_theme(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    let v = &mut style.visuals;
    *v = egui::Visuals::dark();
    v.panel_fill = Color32::from_rgb(0x1B, 0x1C, 0x1F);
    v.window_fill = Color32::from_rgb(0x24, 0x25, 0x29);
    v.extreme_bg_color = Color32::from_rgb(0x12, 0x13, 0x15);
    v.selection.bg_fill = Color32::from_rgb(0x8A, 0x6E, 0x00);
    v.selection.stroke = Stroke::new(1.0_f32, Color32::WHITE);
    v.hyperlink_color = ACCENT;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, ACCENT);
    v.widgets.active.bg_fill = ACCENT.linear_multiply(0.7);
    v.slider_trailing_fill = true;
    style.spacing.item_spacing = Vec2::new(10.0, 8.0);
    style.spacing.button_padding = Vec2::new(10.0, 4.0);
    ctx.set_style(style);
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(TITLE)
            .with_inner_size([760.0, 720.0])
            .with_min_inner_size([700.0, 640.0]),
        ..Default::default()
    };
    eframe::run_native(TITLE, options, Box::new(|cc| Ok(Box::new(App::new(cc)))))
}
