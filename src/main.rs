#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod device;
mod keys;
mod protocol;
mod ui;

use device::{DeviceHandle, Event, Request};
use eframe::egui::{self, Align, Color32, Layout, Margin, RichText, Stroke, Ui, Vec2};
use protocol::*;
use ui::{Icon, Kind, RowSpec, Zone};

const TITLE: &str = "Akari Tune — OP1 8K";
const OVERLINE: &str = "AKARI TUNE · ENDGAME GEAR OP1 8K";
const SOFTWARE_VERSION: &str = concat!("v", env!("CARGO_PKG_VERSION"));
const LOGO_PNG: &[u8] = include_bytes!("../assets/AkariLogo-dark.png");

mod tips {
    pub const LOD: &str = "Lift-off distance: how high you can lift the mouse before the sensor stops tracking. \
                           1mm suits low-sensitivity players who lift and reposition often.";
    pub const ANGLE_SNAPPING: &str = "Straightens slightly wobbly movements into straight horizontal or vertical lines. \
                                      Handy for drawing, usually left off for gaming.";
    pub const RIPPLE: &str = "Smooths out sensor noise at high CPI, at the cost of a tiny bit of latency.";
    pub const CPI_LEVELS: &str = "How many CPI levels the CPI button on the bottom of the mouse cycles through.";
    pub const XY: &str = "Set a separate sensitivity for horizontal (X) and vertical (Y) movement.";
    pub const CPI: &str = "Counts per inch: how far the cursor moves for each inch you move the mouse. \
                           Higher is faster. Adjustable from 50 to 26000 in steps of 50.";
    pub const CPI_STAGES: &str = "Counts per inch: how far the cursor moves for each inch you move the mouse. \
                                  Each stage is a level the CPI button on the bottom of the mouse cycles through; \
                                  IN USE marks the one the mouse is using now. Pick a card to edit it.";
    pub const MOTION_SYNC: &str = "Lines up sensor readings with the USB polling so every report is evenly timed. \
                                   Smoother tracking, slightly more latency. Not available at 8000Hz.";
    pub const POLLING: &str = "How many times per second the mouse reports to the PC. \
                               Higher means lower latency but more CPU usage. 250/500Hz are extras not in the vendor tool.";
    pub const POLLING_GLASS: &str = "Glass Mode keeps the polling rate at 1000Hz.";
    pub const POLLING_SYNC: &str = "8000Hz isn't available while Motion Sync is on.";
    pub const SLAMCLICK: &str = "Blocks accidental clicks when the mouse is slammed or put down hard.";
    pub const JITTER: &str = "Filters tiny unwanted cursor movements caused by sensor jitter.";
    pub const GLASS: &str = "Tunes the sensor for glass mousepads. Polling rate stays at 1000Hz while it's on.";
    pub const DEBOUNCE: &str = "Multiclick filter (debounce): ignores repeat signals from the switch for this many \
                                milliseconds after a click. Raise it if a button double-clicks by itself; \
                                lower it for faster repeated clicks.";
    pub const SPDT: &str = "Uses both contacts of the switch to detect clicks instead of a debounce timer, \
                            which gives a faster response. GX Speed Mode is the fastest; GX Safe Mode adds extra \
                            protection against unintended double clicks. OFF uses the multiclick filter.";
    pub const LEFT_HANDED: &str = "Swaps the left and right mouse buttons.";
    pub const MAPPING: &str = "Choose what each button does: a mouse button or scroll step, a keyboard key, \
                               a CPI change, a media control, or nothing. Hover a row to see the button on the picture.";
    pub const MOUSE: &str = "Make this button act as a standard mouse button or scroll step.";
    pub const KEYBOARD: &str = "Make this button press a keyboard key, optionally with Shift, Ctrl, Win or Alt.";
    pub const CPI_LOOP: &str = "Cycle through the CPI levels each time the button is pressed.";
    pub const FIXED_CPI: &str = "Switch the sensor to a CPI value you choose.";
    pub const MEDIA: &str = "Control media playback and volume, or open the browser or file explorer.";
    pub const DISABLE: &str = "The button does nothing.";
    pub const FIRMWARE: &str = "The firmware version running on the connected mouse.";
    pub const RESET: &str = "Restore every setting on the mouse to its factory defaults, including CPI levels and \
                             button mapping. This can't be undone.";
    pub const APPLY: &str = "Send your changes to the mouse. The mouse stores them, so they keep working \
                             without this app. Enabled when something has changed.";
    pub const REVERT: &str = "Throw away your changes and go back to the settings stored on the mouse.";
}

/// Adds the same hover explanation whether the widget is enabled or not.
trait Tip {
    fn tip(self, text: &str) -> Self;
}

impl Tip for egui::Response {
    fn tip(self, text: &str) -> Self {
        let show = |ui: &mut Ui| ui::tip_body(ui, None, text);
        self.on_hover_ui(show).on_disabled_hover_ui(show)
    }
}

fn logo_icon() -> egui::IconData {
    eframe::icon_data::from_png_bytes(LOGO_PNG).expect("embedded logo is a valid PNG")
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Performance,
    Advanced,
    Buttons,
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
    page: Page,
    /// The CPI stage being edited on the Performance page.
    stage_sel: usize,
    /// The button lit on the Buttons page's picture.
    map_focus: Button,
    dialog: Option<Dialog>,
    status: String,
    logo: egui::TextureHandle,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        ui::apply_theme(&cc.egui_ctx);
        let icon = logo_icon();
        let image = egui::ColorImage::from_rgba_unmultiplied([icon.width as usize, icon.height as usize], &icon.rgba);
        let logo = cc.egui_ctx.load_texture("akari-logo", image, egui::TextureOptions::LINEAR);
        let config = Config::default();
        App {
            logo,
            device: DeviceHandle::spawn(cc.egui_ctx.clone()),
            connected: false,
            busy: false,
            firmware: String::new(),
            xy_settings: config.any_stage_split(),
            stage_sel: config.active_stage(),
            applied: config.clone(),
            config,
            page: Page::Performance,
            map_focus: Button::Right,
            dialog: None,
            status: "Searching for the OP1 8K...".into(),
        }
    }

    fn load(&mut self, cfg: Config) {
        self.xy_settings = cfg.any_stage_split();
        self.stage_sel = cfg.active_stage();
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
                            self.status = "Mouse connected".into();
                        }
                        None => self.status = "Mouse connected, but its settings could not be read".into(),
                    }
                }
                Event::Disconnected => {
                    self.connected = false;
                    self.busy = false;
                    self.firmware.clear();
                    self.status = "Mouse disconnected".into();
                }
                Event::Applied(res) => {
                    self.busy = false;
                    match res {
                        Ok(()) => {
                            self.applied = self.config.clone();
                            self.status = "Settings applied".into();
                        }
                        Err(e) => self.status = format!("Apply failed: {e}"),
                    }
                }
                Event::FactoryReset(res) => {
                    self.busy = false;
                    match res {
                        Ok(cfg) => {
                            self.load(cfg.unwrap_or_default());
                            self.status = "Factory settings restored".into();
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

    fn rail(&mut self, ui: &mut Ui) {
        ui.vertical_centered(|ui| {
            ui.add_space(16.0);
            ui.add(egui::Image::new(&self.logo).fit_to_exact_size(Vec2::splat(28.0)));
            ui.add_space(18.0);
            ui.spacing_mut().item_spacing.y = 6.0;
            for (page, icon, name) in [
                (Page::Performance, Icon::Gauge, "Performance"),
                (Page::Advanced, Icon::Sliders, "Advanced"),
                (Page::Buttons, Icon::Mouse, "Buttons"),
            ] {
                if ui::rail_item(ui, self.page == page, icon, name).clicked() {
                    self.page = page;
                }
            }
        });
    }

    fn status_bar(&mut self, ui: &mut Ui, modal: bool) {
        egui::Frame::none()
            .fill(ui::S2)
            .stroke(Stroke::new(1.0_f32, ui::BD))
            .rounding(10.0)
            .shadow(egui::epaint::Shadow {
                offset: egui::vec2(0.0, 12.0),
                blur: 32.0,
                spread: 0.0,
                color: Color32::from_black_alpha(128),
            })
            .inner_margin(Margin::symmetric(16.0, 10.0))
            .show(ui, |ui| {
                // Fill the window, like the page content above it.
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let dot = if self.connected { ui::OK } else { ui::BAD };
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(8.0), egui::Sense::hover());
                    ui.painter().circle_filled(rect.center(), 4.0, dot);
                    ui.label(RichText::new(&self.status).font(ui::semi(14.0)).color(ui::TX));
                    if self.connected {
                        let rate = if self.applied.glass_mode() { PollingRate::Hz1000 } else { self.applied.polling_rate() };
                        let fw = if self.firmware.is_empty() { "-" } else { &self.firmware };
                        ui.label(RichText::new(format!("OP1 8K · FW {fw} · {}", rate.label())).font(ui::mono(12.0)).color(ui::TER))
                            .tip(tips::FIRMWARE);
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let dirty = self.dirty();
                        let label = if dirty {
                            let n = change_count(&self.config, &self.applied).max(1);
                            format!("Apply {n} change{}", if n == 1 { "" } else { "s" })
                        } else {
                            "Apply".into()
                        };
                        let enabled = !modal && self.connected && !self.busy && dirty;
                        if ui.add_enabled(enabled, |ui: &mut Ui| ui::button(ui, &label, Kind::Primary)).tip(tips::APPLY).clicked() {
                            self.busy = true;
                            self.status = "Applying settings...".into();
                            self.device.send(Request::Apply(self.config.clone()));
                        }
                        let can_revert = !modal && !self.busy && dirty;
                        if ui.add_enabled(can_revert, |ui: &mut Ui| ui::button(ui, "Revert", Kind::Secondary)).tip(tips::REVERT).clicked() {
                            let applied = self.applied.clone();
                            self.load(applied);
                        }
                        if self.busy {
                            ui.spinner();
                        }
                    });
                });
            });
    }

    fn performance_page(&mut self, ui: &mut Ui) {
        let c = &mut self.config;
        ui::section(ui, "Sensor", None);
        ui::group(ui, |ui| {
            let spec = RowSpec::new(Some(Icon::Lift), "Lift-off distance", "How high you can lift the mouse before it stops tracking.", Some(tips::LOD));
            ui::row(ui, spec.first(), |ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                let mut lod = c.lod();
                for l in Lod::ALL.into_iter().rev() {
                    if ui::chip(ui, lod == l, l.label()).clicked() {
                        lod = l;
                    }
                }
                c.set_lod(lod);
            });
            let spec = RowSpec::new(Some(Icon::Angle), "Angle snapping", "Straightens near-horizontal lines. Leave it off for games.", Some(tips::ANGLE_SNAPPING));
            ui::row(ui, spec, |ui| {
                let mut on = c.angle_snapping();
                ui::toggle(ui, &mut on, "Angle snapping");
                c.set_angle_snapping(on);
            });
            let spec = RowSpec::new(Some(Icon::Ripple), "Ripple control", "Smooths sensor noise at high CPI. Adds a little latency.", Some(tips::RIPPLE));
            ui::row(ui, spec, |ui| {
                let mut on = c.ripple_control();
                ui::toggle(ui, &mut on, "Ripple control");
                c.set_ripple_control(on);
            });
        });

        ui.add_space(20.0);
        ui.horizontal(|ui| {
            ui::section(ui, "CPI stages", Some(tips::CPI_STAGES));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                let mut count = c.stage_count();
                for n in (1..=STAGES).rev() {
                    if ui::chip(ui, count == n, &n.to_string()).tip(tips::CPI_LEVELS).clicked() {
                        count = n;
                    }
                }
                ui.add_space(4.0);
                ui.label(RichText::new("Levels").font(ui::body(12.0)).color(ui::TER)).tip(tips::CPI_LEVELS);
                c.set_stage_count(count);
            });
        });

        let count = c.stage_count();
        let sel = self.stage_sel.min(count - 1);
        let card_w = (ui.available_width() - 12.0 * (STAGES - 1) as f32) / STAGES as f32;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            for s in 0..count {
                let (x, y) = c.stage_cpi(s);
                let value = if self.xy_settings { format!("{x} / {y}") } else { x.to_string() };
                let [r, g, b] = STAGE_COLORS[s];
                let card = ui::stage_card(ui, card_w, s + 1, Color32::from_rgb(r, g, b), &value, s == sel, s == c.active_stage());
                if card.clicked() {
                    self.stage_sel = s;
                }
            }
        });

        ui::group(ui, |ui| {
            let spec = RowSpec::new(Some(Icon::Axes), "Separate X and Y", "Set a different CPI for each axis on every stage.", Some(tips::XY));
            ui::row(ui, spec.first(), |ui| {
                if ui::toggle(ui, &mut self.xy_settings, "Separate X and Y").changed() && !self.xy_settings {
                    for s in 0..STAGES {
                        let (x, _) = c.stage_cpi(s);
                        c.set_stage_cpi(s, x, x);
                    }
                }
            });
            let (mut x, mut y) = c.stage_cpi(sel);
            let axis = if self.xy_settings { "X" } else { "X and Y" };
            if cpi_slider_row(ui, &format!("Stage {} · {axis}", sel + 1), &mut x) && !self.xy_settings {
                y = x;
            }
            if self.xy_settings {
                cpi_slider_row(ui, &format!("Stage {} · Y", sel + 1), &mut y);
            }
            c.set_stage_cpi(sel, x, y);
        });

        ui.add_space(20.0);
        ui::section(ui, "Device", None);
        let mut reset = false;
        ui::group(ui, |ui| {
            egui::Frame::none().inner_margin(Margin::symmetric(16.0, 12.0)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 32.0;
                    let fw = if self.connected && !self.firmware.is_empty() { self.firmware.as_str() } else { "-" };
                    for (label, value, tip) in [("Firmware", fw, Some(tips::FIRMWARE)), ("Akari Tune", SOFTWARE_VERSION, None)] {
                        let r = ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.label(RichText::new(label).font(ui::body(12.0)).color(ui::MU));
                            ui.label(RichText::new(value).font(ui::mono(12.0)).color(ui::TX));
                        });
                        if let Some(tip) = tip {
                            r.response.tip(tip);
                        }
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        ui::info(ui, "Factory reset", tips::RESET);
                        if ui::button(ui, "Factory reset", Kind::Caution).clicked() {
                            reset = true;
                        }
                    });
                });
            });
        });
        if reset {
            self.dialog = Some(Dialog::ConfirmReset);
        }
    }

    fn advanced_page(&mut self, ui: &mut Ui) {
        let applied_rate = self.applied.polling_rate();
        let c = &mut self.config;
        ui::section(ui, "Tracking", None);
        ui::group(ui, |ui| {
            let glass = c.glass_mode();
            let sync = c.motion_sync();
            let tip = if glass { format!("{}\n\n{}", tips::POLLING, tips::POLLING_GLASS) } else { tips::POLLING.to_string() };
            let spec = RowSpec::new(Some(Icon::Pulse), "Polling rate", "How often the mouse reports to your PC.", Some(&tip));
            ui::row(ui, spec.first(), |ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                let mut rate = c.polling_rate();
                // Glass Mode pins the sensor to 1000 Hz; the stored rate is kept for later.
                let shown = if glass { PollingRate::Hz1000 } else { rate };
                ui.add_enabled_ui(!glass, |ui| {
                    for r in PollingRate::ALL.into_iter().rev() {
                        let blocked = r == PollingRate::Hz8000 && sync;
                        let label = r.label().replace("Hz", " Hz");
                        let resp = ui.add_enabled(!blocked, |ui: &mut Ui| ui::chip(ui, shown == r, &label));
                        let resp = if blocked { resp.tip(tips::POLLING_SYNC) } else { resp };
                        if resp.clicked() {
                            rate = r;
                        }
                    }
                });
                c.set_polling_rate(rate);
            });
            let spec = RowSpec::new(Some(Icon::Sync), "Motion sync", "Evenly timed reports. Smoother, slightly more latency.", Some(tips::MOTION_SYNC));
            ui::row(ui, spec, |ui| {
                let mut sync = c.motion_sync();
                if ui::toggle(ui, &mut sync, "Motion sync").changed() {
                    c.set_motion_sync(sync);
                    // 8000 Hz is unavailable with Motion Sync; the original drops to 4000 Hz.
                    if sync && c.polling_rate() == PollingRate::Hz8000 {
                        c.set_polling_rate(PollingRate::Hz4000);
                    }
                }
            });
            let spec = RowSpec::new(Some(Icon::Jitter), "Motion jitter filter", "Removes tiny shakes when the mouse is almost still.", Some(tips::JITTER));
            ui::row(ui, spec, |ui| {
                let mut on = c.motion_jitter_filter();
                ui::toggle(ui, &mut on, "Motion jitter filter");
                c.set_motion_jitter_filter(on);
            });
            let spec = RowSpec::new(Some(Icon::Glass), "Glass mode", "Tunes the sensor for glass mousepads.", Some(tips::GLASS));
            ui::row(ui, spec, |ui| {
                let mut glass = c.glass_mode();
                if ui::toggle(ui, &mut glass, "Glass mode").changed() && glass {
                    // The original (FUN_0040f720) discards an unapplied rate change and keeps
                    // the rate last written to the mouse while Glass Mode is on.
                    c.set_polling_rate(applied_rate);
                }
                c.set_glass_mode(glass);
            });
        });

        ui.add_space(20.0);
        ui::section(ui, "Clicks", None);
        ui::group(ui, |ui| {
            let spec = RowSpec::new(Some(Icon::Slam), "Slamclick filter", "Ignores clicks caused by slamming the mouse down.", Some(tips::SLAMCLICK));
            ui::row(ui, spec.first(), |ui| {
                let mut on = c.slamclick_filter();
                ui::toggle(ui, &mut on, "Slamclick filter");
                c.set_slamclick_filter(on);
            });
            for (button, name, spdt) in [
                (Button::Left, "Left button", true),
                (Button::Right, "Right button", true),
                (Button::Middle, "Middle button", false),
                (Button::Forward, "Forward button", false),
                (Button::Back, "Back button", false),
            ] {
                ui::divider(ui);
                let mut mode = c.spdt_mode(button);
                let mut ms = c.debounce_ms(button);
                egui::Frame::none().inner_margin(Margin::symmetric(16.0, 12.0)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 12.0;
                        ui.set_min_height(40.0);
                        ui.allocate_ui_with_layout(egui::vec2(190.0, 40.0), Layout::left_to_right(Align::Center), |ui| {
                            ui.set_min_width(190.0);
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 2.0;
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 4.0;
                                    ui.label(RichText::new(name).font(ui::body(14.0)).color(ui::TX));
                                    ui::info(ui, &format!("{name} multiclick filter"), tips::DEBOUNCE);
                                });
                                let note = if mode == SpdtMode::Off {
                                    "Multiclick filter".to_string()
                                } else {
                                    format!("Not used in {}", mode.label())
                                };
                                ui.label(RichText::new(note).font(ui::body(12.0)).color(ui::TER));
                            });
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.allocate_ui_with_layout(egui::vec2(210.0, 32.0), Layout::right_to_left(Align::Center), |ui| {
                                ui.set_min_width(210.0);
                                if spdt {
                                    combo(ui, name, mode.label(), |ui| {
                                        for m in SpdtMode::ALL {
                                            ui.selectable_value(&mut mode, m, m.label());
                                        }
                                    })
                                    .tip(tips::SPDT);
                                    ui.label(RichText::new("SPDT").font(ui::body(12.0)).color(ui::TER)).tip(tips::SPDT);
                                }
                            });
                            ui.add_enabled_ui(mode == SpdtMode::Off, |ui| {
                                ui.add_sized([72.0, 32.0], egui::DragValue::new(&mut ms).range(0..=DEBOUNCE_MAX).suffix(" ms"))
                                    .tip(tips::DEBOUNCE);
                                ui.spacing_mut().slider_width = (ui.available_width() - 8.0).max(80.0);
                                ui.add(egui::Slider::new(&mut ms, 0..=DEBOUNCE_MAX).show_value(false)).tip(tips::DEBOUNCE);
                            });
                        });
                    });
                });
                c.set_debounce(button, mode, ms);
            }
        });
    }

    fn buttons_page(&mut self, ui: &mut Ui) {
        let left_handed = self.config.left_handed();
        let first = if left_handed { (Button::Left, "Left button") } else { (Button::Right, "Right button") };
        let rows = [
            first,
            (Button::Middle, "Middle button"),
            (Button::Forward, "Forward button"),
            (Button::Back, "Back button"),
            (Button::WheelUp, "Wheel up"),
            (Button::WheelDown, "Wheel down"),
        ];
        if !rows.iter().any(|(b, _)| *b == self.map_focus) {
            self.map_focus = first.0;
        }
        let focus_name = rows.iter().find(|(b, _)| *b == self.map_focus).map_or("", |(_, n)| *n);
        let defaults = Config::default();

        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 24.0;
            egui::Frame::none()
                .fill(ui::SURF)
                .stroke(Stroke::new(1.0_f32, ui::BD))
                .rounding(10.0)
                .inner_margin(Margin::same(24.0))
                .show(ui, |ui| {
                    ui.set_width(232.0);
                    ui.vertical_centered(|ui| {
                        ui::mouse_picture(ui, Some(zone(self.map_focus)));
                        ui.add_space(8.0);
                        ui.label(RichText::new(focus_name).font(ui::semi(14.0)).color(ui::TX));
                        ui.label(RichText::new(self.config.button(self.map_focus).label()).font(ui::body(12.0)).color(ui::MU));
                    });
                });
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 12.0;
                ui::section(ui, "Mapping", Some(tips::MAPPING));
                ui::group(ui, |ui| {
                    let spec = RowSpec::new(Some(Icon::Swap), "Left-handed mode", "Swaps left and right click.", Some(tips::LEFT_HANDED));
                    ui::row(ui, spec.first(), |ui| {
                        let mut on = left_handed;
                        if ui::toggle(ui, &mut on, "Left-handed mode").changed() {
                            let (l, r) = if on { (MOUSE_RIGHT, MOUSE_LEFT) } else { (MOUSE_LEFT, MOUSE_RIGHT) };
                            self.config.set_button(Button::Left, ButtonAction::Mouse(l));
                            self.config.set_button(Button::Right, ButtonAction::Mouse(r));
                        }
                    });
                    for (button, name) in rows {
                        let changed = self.config.button(button) != defaults.button(button);
                        let mut spec = RowSpec::new(None, name, "", None);
                        spec.highlight = button == self.map_focus;
                        let (_, rect) = ui::row(ui, spec, |ui| {
                            let menu = self.action_menu(ui, button);
                            if changed {
                                ui.label(RichText::new("Changed").font(ui::body(12.0)).color(ui::ACC_TEXT));
                            }
                            menu
                        });
                        if ui.rect_contains_pointer(rect) {
                            self.map_focus = button;
                        }
                    }
                });
            });
        });
    }

    fn action_menu(&mut self, ui: &mut Ui, button: Button) -> egui::Response {
        let current = self.config.button(button);
        let wheel = matches!(button, Button::WheelUp | Button::WheelDown);
        let mut chosen = None;
        let label = RichText::new(format!("{}  ⏷", current.label())).font(ui::semi(14.0));
        let resp = ui.add_sized([220.0, 32.0], |ui: &mut Ui| {
            ui.menu_button(label, |ui| {
                ui.set_min_width(180.0);
                let tip_mouse = ui.menu_button("MOUSE", |ui| {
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
                tip_mouse.response.tip(tips::MOUSE);
                if ui.button("KEYBOARD KEY").tip(tips::KEYBOARD).clicked() {
                    let (modifiers, key) = match current {
                        ButtonAction::Keyboard { modifiers, key } => (modifiers, key),
                        _ => (0, 0),
                    };
                    self.dialog = Some(Dialog::Keyboard(KeyboardDialog { button, modifiers, key }));
                    ui.close_menu();
                }
                ui.menu_button("CPI", |ui| {
                    if ui.button("CPI LOOP").tip(tips::CPI_LOOP).clicked() {
                        chosen = Some(ButtonAction::CpiLoop);
                        ui.close_menu();
                    }
                    if !wheel && ui.button("FIXED CPI").tip(tips::FIXED_CPI).clicked() {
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
                })
                .response
                .tip(tips::MEDIA);
                if ui.button("DISABLE").tip(tips::DISABLE).clicked() {
                    chosen = Some(ButtonAction::Disable);
                    ui.close_menu();
                }
            })
            .response
        });
        if let Some(action) = chosen {
            self.config.set_button(button, action);
        }
        resp
    }

    fn dialogs(&mut self, ctx: &egui::Context) {
        let Some(dialog) = self.dialog.as_mut() else { return };
        let mut close = false;
        let mut result: Option<(Button, ButtonAction)> = None;
        let mut reset = false;
        let title = match dialog {
            Dialog::Keyboard(_) => "Keyboard key",
            Dialog::FixedCpi(_) => "Fixed CPI",
            Dialog::ConfirmReset => "Factory reset",
        };
        let mut open = true;
        egui::Window::new(RichText::new(title).font(ui::bold(20.0)).color(ui::TX))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| match dialog {
                Dialog::Keyboard(d) => {
                    capture_key(ctx, d);
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label("Press a key:");
                        let text = if d.key == 0 { "waiting...".to_string() } else { keys::key_name(d.key) };
                        egui::Frame::none()
                            .fill(ui::S1)
                            .stroke(Stroke::new(1.0_f32, ui::ACC))
                            .rounding(6.0)
                            .inner_margin(Margin::symmetric(10.0, 6.0))
                            .show(ui, |ui| {
                                ui.set_min_width(130.0);
                                ui.label(RichText::new(text).font(ui::semi(14.0)).color(ui::TX));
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
                        ui.spacing_mut().item_spacing.x = 4.0;
                        for (bit, name) in [(MOD_SHIFT, "Shift"), (MOD_CTRL, "Ctrl"), (MOD_WIN, "Win"), (MOD_ALT, "Alt")] {
                            if ui::chip(ui, d.modifiers & bit != 0, name).clicked() {
                                d.modifiers ^= bit;
                            }
                        }
                    });
                    ui.add_space(6.0);
                    ui.label(RichText::new(keys::combo_label(d.modifiers, d.key)).font(ui::semi(14.0)).color(ui::ACC_TEXT));
                    ui.add_space(6.0);
                    ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                        let ok = d.key != 0 || d.modifiers != 0;
                        if ui.add_enabled(ok, |ui: &mut Ui| ui::button(ui, "Assign key", Kind::Primary)).clicked() {
                            result = Some((d.button, ButtonAction::Keyboard { modifiers: d.modifiers, key: d.key }));
                        }
                    });
                }
                Dialog::FixedCpi(d) => {
                    ui.horizontal(|ui| {
                        ui.label("Separate X and Y");
                        if ui::toggle(ui, &mut d.xy, "Separate X and Y").tip(tips::XY).changed() && !d.xy {
                            d.y = d.x;
                        }
                    });
                    ui.add_space(8.0);
                    if cpi_row(ui, "X", &mut d.x) && !d.xy {
                        d.y = d.x;
                    }
                    if d.xy {
                        cpi_row(ui, "Y", &mut d.y);
                    }
                    ui.add_space(6.0);
                    ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                        if ui::button(ui, "Set CPI", Kind::Primary).clicked() {
                            result = Some((d.button, ButtonAction::FixedCpi { x: d.x, y: d.y }));
                        }
                    });
                }
                Dialog::ConfirmReset => {
                    ui.set_max_width(380.0);
                    ui.label("Every setting on the mouse goes back to its factory default, including CPI levels and button mapping. This can't be undone.");
                    ui.add_space(12.0);
                    ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                        if ui::button(ui, "Factory reset", Kind::Primary).clicked() {
                            reset = true;
                        }
                        if ui::button(ui, "Cancel", Kind::Secondary).clicked() {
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

        egui::SidePanel::left("rail")
            .exact_width(72.0)
            .resizable(false)
            .show_separator_line(false)
            .frame(egui::Frame::none().fill(ui::BG))
            .show(ctx, |ui| {
                let r = ui.max_rect();
                ui.painter().vline(r.right() - 0.5, r.y_range(), Stroke::new(1.0_f32, ui::BD));
                ui.add_enabled_ui(!modal, |ui| self.rail(ui));
            });

        egui::TopBottomPanel::bottom("status")
            .show_separator_line(false)
            .frame(egui::Frame::none().fill(ui::BG).inner_margin(Margin { left: 32.0, right: 32.0, top: 8.0, bottom: 16.0 }))
            .show(ctx, |ui| self.status_bar(ui, modal));

        egui::CentralPanel::default().frame(egui::Frame::none().fill(ui::BG)).show(ctx, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                ui.add_enabled_ui(!modal, |ui| {
                    let (title, lead) = match self.page {
                        Page::Performance => ("Performance", "Sensor, lift-off and CPI stages. Nothing reaches the mouse until you apply."),
                        Page::Advanced => ("Advanced", "Polling, filters and click timing for each switch."),
                        Page::Buttons => ("Buttons", "Choose what each button does. Left click always stays a click."),
                    };
                    ui::band(ui, &self.logo, OVERLINE, title, lead);
                    egui::Frame::none().inner_margin(Margin { left: 32.0, right: 32.0, top: 28.0, bottom: 16.0 }).show(ui, |ui| {
                        // Follow the window: never wider than what's on screen.
                        ui.set_width(ui.available_width());
                        ui.spacing_mut().item_spacing.y = 12.0;
                        ui.add_enabled_ui(self.connected && !self.busy, |ui| match self.page {
                            Page::Performance => self.performance_page(ui),
                            Page::Advanced => self.advanced_page(ui),
                            Page::Buttons => self.buttons_page(ui),
                        });
                    });
                });
            });
        });

        self.dialogs(ctx);
    }
}

/// Where a button sits on the Buttons page's picture.
fn zone(button: Button) -> Zone {
    match button {
        Button::Left => Zone::Left,
        Button::Right => Zone::Right,
        Button::Forward => Zone::Forward,
        Button::Back => Zone::Back,
        Button::Middle | Button::WheelUp | Button::WheelDown | Button::Cpi => Zone::Wheel,
    }
}

/// How many settings differ between two configs, for the Apply button's count.
fn change_count(a: &Config, b: &Config) -> usize {
    let mut n = 0;
    let mut diff = |changed: bool| n += changed as usize;
    diff(a.lod() != b.lod());
    diff(a.angle_snapping() != b.angle_snapping());
    diff(a.ripple_control() != b.ripple_control());
    diff(a.stage_count() != b.stage_count());
    for s in 0..STAGES {
        diff(a.stage_cpi(s) != b.stage_cpi(s));
    }
    diff(a.polling_rate() != b.polling_rate());
    diff(a.motion_sync() != b.motion_sync());
    diff(a.slamclick_filter() != b.slamclick_filter());
    diff(a.motion_jitter_filter() != b.motion_jitter_filter());
    diff(a.glass_mode() != b.glass_mode());
    for btn in [Button::Left, Button::Right, Button::Middle, Button::Forward, Button::Back] {
        diff(a.debounce_ms(btn) != b.debounce_ms(btn) || a.spdt_mode(btn) != b.spdt_mode(btn));
    }
    for btn in [Button::Left, Button::Right, Button::Middle, Button::Forward, Button::Back, Button::WheelUp, Button::WheelDown] {
        diff(a.button(btn) != b.button(btn));
    }
    n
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

/// A CPI slider with a numeric field, for dialogs; returns true when the value changed.
fn cpi_row(ui: &mut Ui, label: &str, value: &mut u16) -> bool {
    let before = *value;
    ui.horizontal(|ui| {
        ui.add_sized([20.0, 32.0], egui::Label::new(label));
        ui.spacing_mut().slider_width = 300.0;
        ui.add(egui::Slider::new(value, CPI_MIN..=CPI_MAX).step_by(CPI_STEP as f64).show_value(false))
            .tip(tips::CPI);
        let mut v = *value as u32;
        ui.add_sized([88.0, 32.0], egui::DragValue::new(&mut v).speed(CPI_STEP as f64).range(CPI_MIN..=CPI_MAX))
            .tip(tips::CPI);
        *value = snap_cpi(v);
    });
    *value != before
}

/// A row in the CPI group: label, full-width slider and numeric field. Returns true when the value changed.
fn cpi_slider_row(ui: &mut Ui, label: &str, value: &mut u16) -> bool {
    let before = *value;
    ui::divider(ui);
    egui::Frame::none().inner_margin(Margin::symmetric(16.0, 12.0)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            ui.set_min_height(40.0);
            ui.add_sized([130.0, 32.0], egui::Label::new(RichText::new(label).font(ui::body(14.0)).color(ui::TX)));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let mut v = *value as u32;
                ui.add_sized([88.0, 32.0], egui::DragValue::new(&mut v).speed(CPI_STEP as f64).range(CPI_MIN..=CPI_MAX))
                    .tip(tips::CPI);
                *value = snap_cpi(v);
                ui.spacing_mut().slider_width = (ui.available_width() - 8.0).max(120.0);
                ui.add(egui::Slider::new(value, CPI_MIN..=CPI_MAX).step_by(CPI_STEP as f64).show_value(false))
                    .tip(tips::CPI);
            });
        });
    });
    *value != before
}

fn combo(ui: &mut Ui, id: &str, selected: &str, add: impl FnOnce(&mut Ui)) -> egui::Response {
    egui::ComboBox::from_id_source(id).width(150.0).selected_text(selected).show_ui(ui, add).response
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(TITLE)
            .with_icon(logo_icon())
            .with_inner_size([1080.0, 860.0])
            .with_min_inner_size([820.0, 600.0]),
        ..Default::default()
    };
    eframe::run_native(TITLE, options, Box::new(|cc| Ok(Box::new(App::new(cc)))))
}
