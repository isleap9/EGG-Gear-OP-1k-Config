//! Akari Tune's look: AkariOS colours and fonts, and the custom widgets the screens are built from
//! (icon rail, crimson band, row groups, switches, chips, stage cards, the mouse picture).

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use eframe::egui::{
    self, epaint, pos2, text::LayoutJob, vec2, Align, Align2, Color32, FontFamily, FontId, Layout, Margin, Pos2,
    Rect, Response, RichText, Sense, Shape, Stroke, TextFormat, Ui, Vec2, WidgetInfo, WidgetType,
};

const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

/// White at the given alpha, premultiplied.
const fn white(a: u8) -> Color32 {
    Color32::from_rgba_premultiplied(a, a, a, a)
}

pub const BG: Color32 = rgb(0x09, 0x09, 0x0b);
pub const SURF: Color32 = rgb(0x11, 0x11, 0x15);
pub const S1: Color32 = rgb(0x16, 0x16, 0x1b);
pub const S1H: Color32 = rgb(0x1d, 0x1d, 0x23);
pub const S2: Color32 = rgb(0x1f, 0x1f, 0x25);
pub const BD: Color32 = white(0x14);
pub const DIV: Color32 = white(0x0f);
pub const TX: Color32 = Color32::WHITE;
pub const MU: Color32 = rgb(0xb4, 0xb4, 0xbe);
pub const TER: Color32 = rgb(0x8b, 0x8b, 0x96);
pub const ACC: Color32 = rgb(0xe3, 0x26, 0x3f);
pub const ACC_H: Color32 = rgb(0xc8, 0x1d, 0x34);
pub const ACC_P: Color32 = rgb(0xb3, 0x18, 0x2e);
pub const ACC_TEXT: Color32 = rgb(0xff, 0x6b, 0x7a);
/// #e3263f at 15%, premultiplied.
pub const ACC_SOFT: Color32 = Color32::from_rgba_premultiplied(34, 6, 9, 38);
pub const GLOW: Color32 = rgb(0xff, 0x2b, 0x4a);
pub const SPOT2: Color32 = rgb(0x8a, 0x0f, 0x25);
pub const SPOT3: Color32 = rgb(0x2a, 0x08, 0x10);
pub const ON_SPOT_MU: Color32 = rgb(0xf0, 0xd6, 0xda);
pub const CTL: Color32 = white(0x14);
pub const CTL_H: Color32 = white(0x1f);
pub const CTL_P: Color32 = white(0x0a);
pub const CTL_BD: Color32 = white(0x1a);
pub const LINE: Color32 = white(0x8b);
pub const WARN: Color32 = rgb(0xff, 0xb5, 0x47);
pub const BAD: Color32 = rgb(0xff, 0x7a, 0x85);
pub const OK: Color32 = rgb(0x4f, 0xd6, 0x8a);

const BOLD: &str = "akari-bold";
const SEMIBOLD: &str = "akari-semibold";

pub fn body(size: f32) -> FontId {
    FontId::proportional(size)
}
pub fn semi(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(SEMIBOLD.into()))
}
pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(BOLD.into()))
}
pub fn mono(size: f32) -> FontId {
    FontId::monospace(size)
}

/// Segoe UI on Windows; Noto Sans or DejaVu Sans on Linux; egui's own fonts if none is found.
fn install_fonts(ctx: &egui::Context) {
    let windir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
    let win = |f: &str| format!("{windir}\\Fonts\\{f}");
    let linux = |names: &[&str]| -> Vec<String> {
        let dirs = [
            "/usr/share/fonts/truetype/noto",
            "/usr/share/fonts/noto",
            "/usr/share/fonts/google-noto",
            "/usr/share/fonts/google-noto-vf",
            "/usr/share/fonts/truetype/dejavu",
            "/usr/share/fonts/TTF",
            "/usr/share/fonts/dejavu",
        ];
        dirs.iter().flat_map(|d| names.iter().map(move |n| format!("{d}/{n}"))).collect()
    };
    let first = |paths: Vec<String>| paths.into_iter().find_map(|p| std::fs::read(p).ok());

    let regular = first([vec![win("segoeui.ttf")], linux(&["NotoSans-Regular.ttf", "DejaVuSans.ttf"])].concat());
    let semibold = first([vec![win("seguisb.ttf")], linux(&["NotoSans-SemiBold.ttf", "NotoSans-Bold.ttf", "DejaVuSans-Bold.ttf"])].concat());
    let bold = first([vec![win("segoeuib.ttf")], linux(&["NotoSans-Bold.ttf", "DejaVuSans-Bold.ttf"])].concat());
    let monospace = first(
        [vec![win("CascadiaMono.ttf"), win("consola.ttf")], linux(&["NotoSansMono-Regular.ttf", "DejaVuSansMono.ttf"])].concat(),
    );

    let mut fonts = egui::FontDefinitions::default();
    let mut add = |name: &str, data: Option<Vec<u8>>| -> Option<String> {
        let data = data?;
        fonts.font_data.insert(name.into(), egui::FontData::from_owned(data));
        Some(name.into())
    };
    let regular = add("akari-regular-data", regular);
    let semibold = add("akari-semibold-data", semibold);
    let bold = add("akari-bold-data", bold);
    let monospace = add("akari-mono-data", monospace);

    if let Some(r) = &regular {
        fonts.families.entry(FontFamily::Proportional).or_default().insert(0, r.clone());
    }
    if let Some(m) = monospace {
        fonts.families.entry(FontFamily::Monospace).or_default().insert(0, m);
    }
    let proportional = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    for (family, face) in [(SEMIBOLD, semibold.clone().or(bold.clone())), (BOLD, bold.or(semibold))] {
        let mut list: Vec<String> = face.into_iter().collect();
        list.extend(proportional.iter().cloned());
        fonts.families.insert(FontFamily::Name(family.into()), list);
    }
    ctx.set_fonts(fonts);
}

pub fn apply_theme(ctx: &egui::Context) {
    install_fonts(ctx);
    let mut style = (*ctx.style()).clone();
    style.text_styles = [
        (egui::TextStyle::Small, body(12.0)),
        (egui::TextStyle::Body, body(14.0)),
        (egui::TextStyle::Button, semi(14.0)),
        (egui::TextStyle::Heading, bold(20.0)),
        (egui::TextStyle::Monospace, mono(12.0)),
    ]
    .into();

    let v = &mut style.visuals;
    *v = egui::Visuals::dark();
    v.panel_fill = BG;
    v.window_fill = S2;
    v.window_stroke = Stroke::new(1.0_f32, BD);
    v.window_rounding = 10.0.into();
    v.menu_rounding = 10.0.into();
    v.window_shadow = epaint::Shadow { offset: vec2(0.0, 32.0), blur: 80.0, spread: 0.0, color: Color32::from_black_alpha(150) };
    v.popup_shadow = epaint::Shadow { offset: vec2(0.0, 12.0), blur: 32.0, spread: 0.0, color: Color32::from_black_alpha(128) };
    v.extreme_bg_color = S1;
    v.faint_bg_color = SURF;
    v.selection.bg_fill = ACC;
    v.selection.stroke = Stroke::new(1.0_f32, TX);
    v.hyperlink_color = ACC_TEXT;
    v.slider_trailing_fill = true;
    v.handle_shape = egui::style::HandleShape::Circle;

    let w = &mut v.widgets;
    w.noninteractive.bg_fill = SURF;
    w.noninteractive.weak_bg_fill = SURF;
    w.noninteractive.bg_stroke = Stroke::new(1.0_f32, BD);
    w.noninteractive.fg_stroke = Stroke::new(1.0_f32, MU);
    w.inactive.bg_fill = rgb(0x3a, 0x3a, 0x42);
    w.inactive.weak_bg_fill = CTL;
    w.inactive.bg_stroke = Stroke::new(1.0_f32, CTL_BD);
    w.inactive.fg_stroke = Stroke::new(1.0_f32, TX);
    w.hovered.bg_fill = rgb(0x4a, 0x4a, 0x54);
    w.hovered.weak_bg_fill = CTL_H;
    w.hovered.bg_stroke = Stroke::new(1.0_f32, white(0x2a));
    w.hovered.fg_stroke = Stroke::new(1.5_f32, TX);
    w.active.bg_fill = ACC_P;
    w.active.weak_bg_fill = CTL_P;
    w.active.bg_stroke = Stroke::new(1.0_f32, ACC);
    w.active.fg_stroke = Stroke::new(2.0_f32, TX);
    w.open.bg_fill = S1H;
    w.open.weak_bg_fill = S1H;
    w.open.bg_stroke = Stroke::new(1.0_f32, BD);
    w.open.fg_stroke = Stroke::new(1.0_f32, TX);
    for wv in [&mut w.noninteractive, &mut w.inactive, &mut w.hovered, &mut w.active, &mut w.open] {
        wv.rounding = 6.0.into();
        wv.expansion = 0.0;
    }

    let s = &mut style.spacing;
    s.item_spacing = vec2(8.0, 8.0);
    s.button_padding = vec2(14.0, 6.0);
    s.interact_size = vec2(40.0, 32.0);
    s.slider_rail_height = 4.0;
    s.combo_width = 150.0;
    s.menu_margin = Margin::same(6.0);
    s.window_margin = Margin::same(20.0);
    s.tooltip_width = 300.0;
    ctx.set_style(style);
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_premultiplied(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()), l(a.a(), b.a()))
}

fn focus_ring(ui: &Ui, resp: &Response, rect: Rect, rounding: f32) {
    if resp.has_focus() {
        ui.painter().rect_stroke(rect.expand(3.0), rounding + 3.0, Stroke::new(2.0_f32, TX));
    }
}

/// The body of every hover pop-up: an optional bold title over muted text.
pub fn tip_body(ui: &mut Ui, title: Option<&str>, text: &str) {
    ui.set_max_width(280.0);
    ui.spacing_mut().item_spacing.y = 2.0;
    if let Some(title) = title {
        ui.label(RichText::new(title).font(semi(14.0)).color(TX));
    }
    ui.label(RichText::new(text).font(body(12.0)).color(MU));
}

/// The ⓘ next to a setting's name: hovering it explains the setting.
pub fn info(ui: &mut Ui, title: &str, text: &str) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::hover());
    if ui.is_rect_visible(rect) {
        let hovered = resp.contains_pointer();
        let c = rect.center();
        let color = if hovered { TX } else { TER };
        let p = ui.painter();
        if hovered {
            p.circle_filled(c, 10.0, CTL);
        }
        p.circle_stroke(c, 6.5, Stroke::new(1.3_f32, color));
        p.line_segment([pos2(c.x, c.y - 0.6), pos2(c.x, c.y + 3.4)], Stroke::new(1.4_f32, color));
        p.circle_filled(pos2(c.x, c.y - 3.0), 0.95, color);
    }
    let show = |ui: &mut Ui| tip_body(ui, Some(title), text);
    resp.on_hover_ui(show).on_disabled_hover_ui(show)
}

/// A Windows 11-style on/off switch.
pub fn toggle(ui: &mut Ui, on: &mut bool, label: &str) -> Response {
    let (rect, mut resp) = ui.allocate_exact_size(vec2(40.0, 20.0), Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let enabled = ui.is_enabled();
    let value = *on;
    resp.widget_info(|| WidgetInfo::selected(WidgetType::Checkbox, enabled, value, label));
    if ui.is_rect_visible(rect) {
        let t = ui.ctx().animate_bool_with_time(resp.id, value, 0.18);
        let hovered = resp.hovered();
        let off_fill = if hovered { CTL_H } else { Color32::TRANSPARENT };
        let on_fill = if hovered { ACC_H } else { ACC };
        let p = ui.painter();
        p.rect(rect, 10.0, lerp_color(off_fill, on_fill, t), Stroke::new(1.0_f32, lerp_color(LINE, on_fill, t)));
        let cx = egui::lerp(rect.left() + 10.0..=rect.right() - 10.0, t);
        let radius = if hovered { 7.0 } else { 6.0 };
        p.circle_filled(pos2(cx, rect.center().y), radius, lerp_color(LINE, TX, t));
        focus_ring(ui, &resp, rect, 10.0);
    }
    resp
}

/// A pill-shaped choice; crimson when selected.
pub fn chip(ui: &mut Ui, selected: bool, text: &str) -> Response {
    let galley = ui.painter().layout_no_wrap(text.to_owned(), semi(14.0), TX);
    let rect_size = vec2(galley.size().x + 28.0, 32.0);
    let (rect, resp) = ui.allocate_exact_size(rect_size, Sense::click());
    let enabled = ui.is_enabled();
    resp.widget_info(|| WidgetInfo::selected(WidgetType::SelectableLabel, enabled, selected, text));
    if ui.is_rect_visible(rect) {
        let hovered = resp.hovered();
        let (fill, stroke) = match (selected, hovered) {
            (true, true) => (ACC_H, ACC_H),
            (true, false) => (ACC, ACC),
            (false, true) => (CTL_H, CTL_BD),
            (false, false) => (CTL, CTL_BD),
        };
        let p = ui.painter();
        p.rect(rect, 16.0, fill, Stroke::new(1.0_f32, stroke));
        p.galley(rect.center() - galley.size() / 2.0, galley, TX);
        focus_ring(ui, &resp, rect, 16.0);
    }
    resp
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Primary,
    Secondary,
    /// A secondary button with amber text, for actions that can't be undone.
    Caution,
}

/// A 32px button. Add it with `ui.add_enabled(enabled, |ui: &mut Ui| button(ui, ..))` to disable it.
pub fn button(ui: &mut Ui, text: &str, kind: Kind) -> Response {
    let text_color = if kind == Kind::Caution { WARN } else { TX };
    let galley = ui.painter().layout_no_wrap(text.to_owned(), semi(14.0), text_color);
    let size = vec2((galley.size().x + 32.0).max(80.0), 32.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let enabled = ui.is_enabled();
    resp.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, text));
    if ui.is_rect_visible(rect) {
        let pressed = resp.is_pointer_button_down_on();
        let hovered = resp.hovered();
        let (fill, stroke) = match kind {
            Kind::Primary => (if pressed { ACC_P } else if hovered { ACC_H } else { ACC }, Stroke::NONE),
            _ => (if pressed { CTL_P } else if hovered { CTL_H } else { CTL }, Stroke::new(1.0_f32, CTL_BD)),
        };
        let p = ui.painter();
        p.rect(rect, 6.0, fill, stroke);
        p.galley(rect.center() - galley.size() / 2.0, galley, text_color);
        focus_ring(ui, &resp, rect, 6.0);
    }
    resp
}

/// A shelf title, with an optional ⓘ.
pub fn section(ui: &mut Ui, title: &str, tip: Option<&str>) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        ui.label(RichText::new(title).font(bold(16.0)).color(TX));
        if let Some(tip) = tip {
            info(ui, title, tip);
        }
    });
}

/// A flat panel holding rows.
pub fn group<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::none()
        .fill(SURF)
        .stroke(Stroke::new(1.0_f32, BD))
        .rounding(10.0)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            add(ui)
        })
        .inner
}

/// Paints the divider above a row that isn't the first in its group.
pub fn divider(ui: &Ui) {
    let r = ui.available_rect_before_wrap();
    ui.painter().hline(r.x_range(), r.top(), Stroke::new(1.0_f32, DIV));
}

pub struct RowSpec<'a> {
    pub icon: Option<Icon>,
    pub title: &'a str,
    pub caption: &'a str,
    /// Text for the ⓘ pop-up next to the title.
    pub tip: Option<&'a str>,
    pub first: bool,
    pub highlight: bool,
}

impl<'a> RowSpec<'a> {
    pub fn new(icon: Option<Icon>, title: &'a str, caption: &'a str, tip: Option<&'a str>) -> Self {
        RowSpec { icon, title, caption, tip, first: false, highlight: false }
    }
    pub fn first(mut self) -> Self {
        self.first = true;
        self
    }
}

/// A 64px row: icon tile, title with ⓘ, caption, and the control on the right.
/// Returns the control's result and the row's rectangle.
pub fn row<R>(ui: &mut Ui, spec: RowSpec<'_>, control: impl FnOnce(&mut Ui) -> R) -> (R, Rect) {
    if !spec.first {
        divider(ui);
    }
    let fill = if spec.highlight { ACC_SOFT } else { Color32::TRANSPARENT };
    let resp = egui::Frame::none().fill(fill).inner_margin(Margin::symmetric(16.0, 12.0)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            ui.set_min_height(40.0);
            if let Some(icon) = spec.icon {
                icon_tile(ui, icon);
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let r = control(ui);
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            ui.label(RichText::new(spec.title).font(body(14.0)).color(TX));
                            if let Some(tip) = spec.tip {
                                info(ui, spec.title, tip);
                            }
                        });
                        if !spec.caption.is_empty() {
                            ui.add(egui::Label::new(RichText::new(spec.caption).font(body(12.0)).color(MU)).wrap());
                        }
                    });
                });
                r
            })
            .inner
        })
        .inner
    });
    (resp.inner, resp.response.rect)
}

pub fn icon_tile(ui: &mut Ui, icon: Icon) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, 6.0, ACC_SOFT);
    paint_icon(p, Rect::from_center_size(rect.center(), Vec2::splat(18.0)), icon, ACC_TEXT);
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Gauge,
    Sliders,
    Mouse,
    Lift,
    Angle,
    Ripple,
    Axes,
    Pulse,
    Sync,
    Jitter,
    Glass,
    Slam,
    Swap,
}

/// Line icons drawn on a 20 × 20 grid scaled to `rect`.
pub fn paint_icon(p: &egui::Painter, rect: Rect, icon: Icon, color: Color32) {
    let s = rect.width() / 20.0;
    let at = |x: f32, y: f32| rect.min + vec2(x * s, y * s);
    let st = Stroke::new(1.5 * s.max(0.9), color);
    let line = |pts: &[(f32, f32)]| {
        p.add(Shape::line(pts.iter().map(|&(x, y)| at(x, y)).collect(), st));
    };
    let wave = |x0: f32, x1: f32, y: f32, amp: f32, cycles: f32, stroke: Stroke| {
        let pts = (0..=24)
            .map(|i| {
                let t = i as f32 / 24.0;
                at(x0 + (x1 - x0) * t, y - amp * (t * cycles * TAU).sin())
            })
            .collect();
        p.add(Shape::line(pts, stroke));
    };
    match icon {
        Icon::Gauge => {
            let pts = (0..=20).map(|i| {
                let a = PI + PI * i as f32 / 20.0;
                at(10.0 + 6.5 * a.cos(), 14.0 + 6.5 * a.sin())
            });
            p.add(Shape::line(pts.collect(), st));
            line(&[(10.0, 14.0), (13.2, 10.0)]);
        }
        Icon::Sliders => {
            line(&[(3.0, 6.0), (5.0, 6.0)]);
            line(&[(9.0, 6.0), (17.0, 6.0)]);
            line(&[(3.0, 14.0), (11.0, 14.0)]);
            line(&[(15.0, 14.0), (17.0, 14.0)]);
            p.circle_stroke(at(7.0, 6.0), 2.0 * s, st);
            p.circle_stroke(at(13.0, 14.0), 2.0 * s, st);
        }
        Icon::Mouse => {
            p.rect_stroke(Rect::from_min_max(at(5.5, 2.5), at(14.5, 17.5)), 4.5 * s, st);
            line(&[(10.0, 2.5), (10.0, 7.5)]);
        }
        Icon::Lift => {
            line(&[(3.0, 17.0), (17.0, 17.0)]);
            line(&[(10.0, 14.0), (10.0, 3.0)]);
            line(&[(6.5, 6.5), (10.0, 3.0), (13.5, 6.5)]);
        }
        Icon::Angle => {
            line(&[(3.0, 15.0), (17.0, 15.0)]);
            wave(3.0, 17.0, 9.0, 1.4, 2.0, Stroke::new(st.width, color.gamma_multiply(0.55)));
        }
        Icon::Ripple => wave(2.0, 18.0, 10.0, 3.5, 1.25, st),
        Icon::Axes => {
            line(&[(3.0, 10.0), (17.0, 10.0)]);
            line(&[(10.0, 3.0), (10.0, 17.0)]);
        }
        Icon::Pulse => line(&[(2.0, 10.0), (5.0, 10.0), (7.0, 5.0), (10.0, 15.0), (13.0, 7.0), (15.0, 10.0), (18.0, 10.0)]),
        Icon::Sync => {
            line(&[(3.0, 7.0), (17.0, 7.0)]);
            line(&[(3.0, 13.0), (17.0, 13.0)]);
            line(&[(7.0, 4.0), (7.0, 16.0)]);
            line(&[(13.0, 4.0), (13.0, 16.0)]);
        }
        Icon::Jitter => line(&[
            (2.0, 10.0),
            (5.0, 10.0),
            (6.5, 7.0),
            (8.5, 13.0),
            (10.5, 7.0),
            (12.5, 13.0),
            (14.0, 10.0),
            (17.0, 10.0),
        ]),
        Icon::Glass => {
            p.add(Shape::closed_line(vec![at(4.0, 16.0), at(9.0, 4.0), at(16.0, 4.0), at(11.0, 16.0)], st));
            line(&[(8.0, 10.0), (12.5, 10.0)]);
        }
        Icon::Slam => {
            line(&[(10.0, 3.0), (10.0, 7.0)]);
            line(&[(4.5, 5.5), (7.0, 8.0)]);
            line(&[(15.5, 5.5), (13.0, 8.0)]);
            line(&[(4.0, 15.0), (16.0, 15.0)]);
        }
        Icon::Swap => {
            line(&[(4.0, 7.0), (16.0, 7.0)]);
            line(&[(13.0, 4.0), (16.0, 7.0), (13.0, 10.0)]);
            line(&[(16.0, 13.0), (4.0, 13.0)]);
            line(&[(7.0, 10.0), (4.0, 13.0), (7.0, 16.0)]);
        }
    }
}

/// An item in the icon rail; the selected one gets a glowing crimson pill.
pub fn rail_item(ui: &mut Ui, selected: bool, icon: Icon, name: &str) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(48.0), Sense::click());
    resp.widget_info(|| WidgetInfo::selected(WidgetType::SelectableLabel, true, selected, name));
    if ui.is_rect_visible(rect) {
        let hovered = resp.hovered();
        let p = ui.painter();
        if selected || hovered {
            p.rect_filled(rect, 12.0, CTL);
        }
        if selected {
            let pill = Rect::from_min_size(pos2(rect.left() - 12.0, rect.top() + 16.0), vec2(3.0, 16.0));
            p.add(epaint::Shadow { offset: Vec2::ZERO, blur: 10.0, spread: 0.0, color: GLOW.gamma_multiply(0.8) }.as_shape(pill, 2.0));
            p.rect_filled(pill, 1.5, GLOW);
        }
        let color = if selected || hovered { TX } else { MU };
        paint_icon(p, Rect::from_center_size(rect.center(), Vec2::splat(22.0)), icon, color);
        focus_ring(ui, &resp, rect, 12.0);
    }
    resp.on_hover_text(name)
}

/// Samples the spotlight gradient (crimson core → Spot2 → Spot3 → Bg) at distance `d` (0..1).
fn spotlight(d: f32) -> Color32 {
    const STOPS: [(f32, Color32); 4] = [(0.0, GLOW), (0.30, SPOT2), (0.62, SPOT3), (1.0, BG)];
    let d = d.clamp(0.0, 1.0);
    for w in STOPS.windows(2) {
        let ((a, ca), (b, cb)) = (w[0], w[1]);
        if d <= b {
            return lerp_color(ca, cb, (d - a) / (b - a));
        }
    }
    BG
}

/// The crimson radial glow behind a page's band, lit from above the top-right corner.
fn band_gradient(rect: Rect) -> Shape {
    const NX: u32 = 40;
    const NY: u32 = 14;
    let c = pos2(rect.left() + rect.width() * 0.88, rect.top() - rect.height() * 0.2);
    let (rx, ry) = (rect.width() * 0.9, rect.height() * 1.5);
    let mut mesh = epaint::Mesh::default();
    for j in 0..=NY {
        for i in 0..=NX {
            let pos = pos2(
                egui::lerp(rect.left()..=rect.right(), i as f32 / NX as f32),
                egui::lerp(rect.top()..=rect.bottom(), j as f32 / NY as f32),
            );
            let d = (((pos.x - c.x) / rx).powi(2) + ((pos.y - c.y) / ry).powi(2)).sqrt();
            mesh.colored_vertex(pos, spotlight(d));
        }
    }
    let w = NX + 1;
    for j in 0..NY {
        for i in 0..NX {
            let a = j * w + i;
            mesh.add_triangle(a, a + 1, a + w);
            mesh.add_triangle(a + 1, a + w + 1, a + w);
        }
    }
    Shape::mesh(mesh)
}

/// The 200px band at the top of every page: glow, logo, overline, title and one line.
pub fn band(ui: &mut Ui, logo: &egui::TextureHandle, overline: &str, title: &str, lead: &str) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 200.0), Sense::hover());
    let p = ui.painter_at(rect);
    p.add(band_gradient(rect));
    if rect.width() >= 760.0 {
        let logo_rect = Rect::from_min_size(pos2(rect.right() - 72.0 - 130.0, rect.top() + 36.0), Vec2::splat(130.0));
        p.add(
            epaint::Shadow { offset: vec2(0.0, 30.0), blur: 60.0, spread: -20.0, color: Color32::from_black_alpha(150) }
                .as_shape(logo_rect, 40.0),
        );
        p.image(logo.id(), logo_rect, Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)), Color32::WHITE);
    }
    let x = rect.left() + 32.0;
    let mut y = rect.bottom() - 28.0;
    let lead = p.layout(lead.to_owned(), body(15.0), ON_SPOT_MU, 520.0);
    y -= lead.size().y;
    p.galley(pos2(x, y), lead, ON_SPOT_MU);
    let title = p.layout_no_wrap(title.to_owned(), bold(32.0), TX);
    y -= title.size().y + 2.0;
    p.galley(pos2(x, y), title, TX);
    let mut job = LayoutJob::default();
    job.append(
        overline,
        0.0,
        TextFormat { font_id: bold(12.0), color: ON_SPOT_MU, extra_letter_spacing: 1.2, ..Default::default() },
    );
    let over = p.layout_job(job);
    y -= over.size().y + 4.0;
    p.galley(pos2(x, y), over, ON_SPOT_MU);
}

/// A CPI stage card. `value` is "1600" or "1600 / 800" with split axes.
pub fn stage_card(ui: &mut Ui, width: f32, n: usize, color: Color32, value: &str, selected: bool, active: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(width, 108.0), Sense::click());
    let enabled = ui.is_enabled();
    resp.widget_info(|| WidgetInfo::selected(WidgetType::SelectableLabel, enabled, selected, format!("Stage {n}, {value} CPI")));
    if ui.is_rect_visible(rect) {
        let hovered = resp.hovered();
        let lift = ui.ctx().animate_bool_with_time(resp.id, hovered, 0.18);
        let r = rect.translate(vec2(0.0, -2.0 * lift));
        let p = ui.painter();
        if lift > 0.0 {
            p.add(
                epaint::Shadow { offset: vec2(0.0, 14.0), blur: 30.0, spread: 0.0, color: Color32::from_black_alpha((115.0 * lift) as u8) }
                    .as_shape(r, 10.0),
            );
        }
        let (fill, stroke) = match (selected, hovered) {
            (true, _) => (ACC_SOFT, ACC),
            (false, true) => (S1H, BD),
            (false, false) => (S1, BD),
        };
        // Selected cards sit on an opaque base so the crimson tint reads the same everywhere.
        p.rect_filled(r, 10.0, S1);
        p.rect(r, 10.0, fill, Stroke::new(1.0_f32, stroke));
        let x = r.left() + 16.0;
        let top = r.top() + 22.0;
        p.circle_filled(pos2(x + 5.0, top), 5.0, color);
        p.text(pos2(x + 18.0, top), Align2::LEFT_CENTER, format!("Stage {n}"), body(12.0), MU);
        if active {
            p.text(pos2(r.right() - 16.0, top), Align2::RIGHT_CENTER, "IN USE", bold(10.0), OK);
        }
        let font = if value.len() > 6 { bold(22.0) } else { bold(28.0) };
        p.text(pos2(x, top + 14.0), Align2::LEFT_TOP, value, font, TX);
        p.text(pos2(x, r.bottom() - 14.0), Align2::LEFT_BOTTOM, "CPI", body(12.0), TER);
        focus_ring(ui, &resp, r, 10.0);
    }
    resp
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Zone {
    Left,
    Right,
    Wheel,
    Forward,
    Back,
}

fn arc(c: Pos2, r: f32, a0: f32, a1: f32) -> Vec<Pos2> {
    (0..=24).map(|i| {
        let a = a0 + (a1 - a0) * i as f32 / 24.0;
        pos2(c.x + r * a.cos(), c.y + r * a.sin())
    })
    .collect()
}

/// Top view of the OP1 8K with one button zone lit.
pub fn mouse_picture(ui: &mut Ui, lit: Option<Zone>) {
    let (rect, _) = ui.allocate_exact_size(vec2(200.0, 300.0), Sense::hover());
    let p = ui.painter();
    let body_rect = Rect::from_center_size(rect.center(), vec2(132.0, 272.0));
    let r = body_rect.width() / 2.0;
    let cx = body_rect.center().x;
    let top_c = pos2(cx, body_rect.top() + r);
    let bottom_c = pos2(cx, body_rect.bottom() - r);
    let edge = Stroke::new(1.5_f32, white(0x38));
    let fill = |z: Zone| if lit == Some(z) { ACC } else { S1H };

    let mut outline = arc(top_c, r, PI, TAU);
    outline.extend(arc(bottom_c, r, 0.0, PI));
    p.add(Shape::convex_polygon(outline, S1, edge));

    let split = body_rect.top() + 118.0;
    let mut left = vec![pos2(body_rect.left(), split)];
    left.extend(arc(top_c, r, PI, PI + FRAC_PI_2));
    left.push(pos2(cx, split));
    p.add(Shape::convex_polygon(left, fill(Zone::Left), Stroke::new(1.0_f32, CTL_BD)));
    let mut right = arc(top_c, r, PI + FRAC_PI_2, TAU);
    right.push(pos2(body_rect.right(), split));
    right.push(pos2(cx, split));
    p.add(Shape::convex_polygon(right, fill(Zone::Right), Stroke::new(1.0_f32, CTL_BD)));

    let wheel = Rect::from_center_size(pos2(cx, body_rect.top() + 58.0), vec2(18.0, 40.0));
    p.rect(wheel, 9.0, if lit == Some(Zone::Wheel) { ACC } else { S2 }, edge);
    for (zone, y) in [(Zone::Forward, 128.0), (Zone::Back, 168.0)] {
        let side = Rect::from_min_size(pos2(body_rect.left() - 6.0, body_rect.top() + y), vec2(10.0, 34.0));
        p.rect(side, 4.0, if lit == Some(zone) { ACC } else { S2 }, edge);
    }
}
