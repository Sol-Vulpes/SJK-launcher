//! What every page draws with: the look's colours (`look.rs`: the SJK Launcher's sun
//! look after SJK's `docs/sjk-ui.md`, or the JoF Launcher's), Rajdhani for titles and
//! navigation and Exo 2 for the rest, and the launcher's own controls (the main
//! button, tabs, tick boxes, switches, cards, settings rows). Content floats on the
//! backdrop, with thin lines for structure; what is chosen wears the look's gold.

use eframe::egui::{
    self, Color32, FontData, FontDefinitions, FontFamily, FontId, FontTweak, Pos2, Rect, Response, RichText, Sense, Shape, Stroke, StrokeKind,
    TextStyle, TextureHandle, Vec2,
};
use std::sync::Arc;

use crate::paint::{glow, mix, with_alpha};
pub use crate::look::{
    CHAT_TEXT, CONTROL_RADIUS, CORNER_STEPS, EMBER, FIELD, GOLD, GOLD_BRIGHT, HOLO, LAMP, MUTED, RAISED, RAISED_LIT, SPACE, TAB_FILLED, TEXT, TITLE,
    backdrop,
};

/// The scan's warnings: amber in both looks (the JoF one's gold is green).
pub const WARN: Color32 = Color32::from_rgb(0xFF, 0xD9, 0x7A);
/// Sun JK's own gold, in either look: its Beta tag, and its logo's light.
pub const SUN: Color32 = Color32::from_rgb(0xFF, 0xC8, 0x3D);

/// A card's corners, and a control's drawn by hand (the main button, a tab's band).
pub const CARD: f32 = 8.0;
pub const PLATE: f32 = 6.0;

/// The chosen colour at a strength, for fills.
pub fn gold(alpha: u8) -> Color32 {
    with_alpha(GOLD, alpha)
}

pub fn ember(alpha: u8) -> Color32 {
    with_alpha(EMBER, alpha)
}

/// The raised ground at a strength, for cards over the backdrop.
pub fn raised(alpha: u8) -> Color32 {
    with_alpha(RAISED, alpha)
}

/// Holo at a strength, for lines.
pub fn holo(alpha: u8) -> Color32 {
    with_alpha(HOLO, alpha)
}

fn display_family() -> FontFamily {
    FontFamily::Name("display".into())
}

fn strong_family() -> FontFamily {
    FontFamily::Name("body-strong".into())
}

/// Rajdhani Bold: titles, navigation, numbers.
pub fn display(text: impl Into<String>, size: f32) -> RichText {
    RichText::new(text).family(display_family()).size(size)
}

/// Exo 2 SemiBold.
pub fn strong(text: impl Into<String>, size: f32) -> RichText {
    RichText::new(text).family(strong_family()).size(size)
}

pub fn install(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    // Exo 2's tall ascent leaves its capitals sitting low in a row; lift them so
    // text is centred in buttons and beside checkboxes (measured on screen).
    for (name, bytes, lift) in [
        ("rajdhani-bold", &include_bytes!("../assets/fonts/Rajdhani-Bold.ttf")[..], 0.0),
        ("exo2", &include_bytes!("../assets/fonts/Exo2-Regular.ttf")[..], -0.085),
        ("exo2-semibold", &include_bytes!("../assets/fonts/Exo2-SemiBold.ttf")[..], -0.085),
    ] {
        let tweak = FontTweak { y_offset_factor: lift, ..Default::default() };
        fonts.font_data.insert(name.into(), Arc::new(FontData::from_static(bytes).tweak(tweak)));
    }
    // egui's own fonts stay behind ours for the symbols they lack (arrows, ticks).
    let fallback = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    let with = |first: &str| [vec![first.to_owned()], fallback.clone()].concat();
    fonts.families.insert(FontFamily::Proportional, with("exo2"));
    fonts.families.insert(display_family(), with("rajdhani-bold"));
    fonts.families.insert(strong_family(), with("exo2-semibold"));
    ctx.set_fonts(fonts);

    let mut visuals = egui::Visuals::dark();
    visuals.override_text_color = Some(TEXT);
    visuals.panel_fill = SPACE;
    visuals.window_fill = RAISED;
    visuals.extreme_bg_color = FIELD;
    visuals.faint_bg_color = RAISED;
    visuals.hyperlink_color = GOLD_BRIGHT;
    visuals.selection.bg_fill = gold(70);
    visuals.selection.stroke = Stroke::new(1.0, GOLD_BRIGHT);
    visuals.window_stroke = Stroke::new(1.0, holo(90));
    visuals.window_corner_radius = (CONTROL_RADIUS + 2).into();
    visuals.menu_corner_radius = (CONTROL_RADIUS + 2).into();
    // A menu or a dialog lifts off the page under it.
    let lift = egui::Shadow { offset: [0, 10], blur: 28, spread: 0, color: Color32::from_black_alpha(150) };
    visuals.window_shadow = lift;
    visuals.popup_shadow = lift;
    let widgets = &mut visuals.widgets;
    widgets.noninteractive.bg_stroke = Stroke::new(1.0, holo(70));
    widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT);
    widgets.noninteractive.corner_radius = CONTROL_RADIUS.into();
    for (state, fill, stroke) in [
        (&mut widgets.inactive, holo(14), holo(84)),
        (&mut widgets.hovered, holo(34), GOLD),
        (&mut widgets.active, gold(60), GOLD_BRIGHT),
        (&mut widgets.open, holo(34), GOLD),
    ] {
        state.weak_bg_fill = fill;
        state.bg_fill = RAISED;
        state.bg_stroke = Stroke::new(1.0, stroke);
        state.fg_stroke = Stroke::new(1.5, TEXT);
        // Tick boxes are drawn by hand (`Check`), so this is the buttons' and fields'.
        state.corner_radius = CONTROL_RADIUS.into();
        state.expansion = 0.0;
    }
    ctx.set_visuals(visuals);
    ctx.style_mut(|style| {
        // A launcher, not a document: words are not picked up by a drag, so a drag
        // on the title bar moves the window and a drag on a row does nothing. The
        // few texts worth copying (a crash's lines, the logs Doctor sends) turn it
        // back on; chat copies with a right click.
        style.interaction.selectable_labels = false;
        style.spacing.item_spacing = Vec2::new(10.0, 8.0);
        style.spacing.button_padding = Vec2::new(14.0, 7.0);
        style.spacing.interact_size.y = 30.0;
        style.spacing.menu_margin = egui::Margin::same(8);
        style.text_styles.insert(TextStyle::Body, FontId::proportional(15.0));
        style.text_styles.insert(TextStyle::Button, FontId::proportional(15.0));
        style.text_styles.insert(TextStyle::Small, FontId::proportional(12.5));
        style.text_styles.insert(TextStyle::Heading, FontId::new(24.0, display_family()));
    });
}

/// The games' logos and the JoF clan's mark, decoded once: Sun JK's starburst,
/// EternalJK's JK (JoF EternalJK's own icon, enlarged), the clan's green J o F.
pub struct Emblems {
    sjk: Option<TextureHandle>,
    ejk: Option<TextureHandle>,
    jof: Option<TextureHandle>,
}

impl Emblems {
    pub fn load(ctx: &egui::Context) -> Self {
        let load = |name: &str, bytes: &[u8]| {
            let image = image::load_from_memory_with_format(bytes, image::ImageFormat::Png).ok()?;
            let rgba = image.to_rgba8();
            let size = [rgba.width() as usize, rgba.height() as usize];
            let pixels = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
            Some(ctx.load_texture(name, pixels, egui::TextureOptions::LINEAR))
        };
        Self {
            sjk: load("sjk-emblem", include_bytes!("../assets/sjk-logo-512.png")),
            ejk: load("ejk-emblem", include_bytes!("../assets/ejk-logo-512.png")),
            jof: load("jof-emblem", include_bytes!("../assets/jof/jof-emblem-512.png")),
        }
    }

    /// What stands on `game`'s page: its logo, the clan's mark beside it in the JoF
    /// Launcher and beside the clan's own client anywhere, Sun JK in its own gold.
    pub fn stage(&self, game: crate::games::Game) -> crate::paint::Stage<'_> {
        use crate::games::Game;
        crate::paint::Stage {
            emblem: match game {
                Game::Sjk => self.sjk.as_ref(),
                Game::Jof => self.ejk.as_ref(),
            },
            mark: if crate::brand::CLAN || game == Game::Jof { self.jof.as_ref() } else { None },
            light: (game == Game::Sjk).then_some(SUN),
            scale: match game {
                Game::Sjk => 1.0,
                Game::Jof => 0.8,
            },
        }
    }
}

/// A word in a small outlined plate of its colour (a game still in beta).
pub fn tag(ui: &mut egui::Ui, text: &str, colour: Color32, size: f32) -> Response {
    let galley = ui.painter().layout_no_wrap(text.to_owned(), FontId::new(size, strong_family()), colour);
    let pad = Vec2::new(size * 0.6, size * 0.22);
    let (rect, response) = ui.allocate_exact_size(galley.size() + pad * 2.0, Sense::hover());
    ui.painter().add(plate(rect, f32::from(CONTROL_RADIUS.min(4)), with_alpha(colour, 30), Stroke::new(1.0, with_alpha(colour, 170))));
    ui.painter().galley(rect.min + pad, galley, colour);
    response
}

/// A plate in the look's cut: a rounded rectangle in the sun look, two corners cut on
/// the diagonal in the JoF one. Everything drawn by hand stands on one (the main
/// button, a tab's band, cards), so a look changes them all at once.
pub fn plate(rect: Rect, radius: f32, fill: Color32, stroke: Stroke) -> Shape {
    if CORNER_STEPS > 1 {
        return Shape::Rect(egui::epaint::RectShape::new(rect, radius.min(rect.height() / 2.0), fill, stroke, StrokeKind::Inside));
    }
    let limit = (rect.width() / 2.0).min(rect.height() / 2.0).max(0.0);
    let [top_left, top_right, bottom_right, bottom_left] = crate::look::corners(radius).map(|cut| cut.clamp(0.0, limit));
    let mut points = Vec::with_capacity(8);
    let mut corner = |at: Pos2, cut: f32, first: Vec2, second: Vec2| {
        if cut > 0.0 {
            points.push(at + first * cut);
            points.push(at + second * cut);
        } else {
            points.push(at);
        }
    };
    corner(rect.left_top(), top_left, Vec2::new(0.0, 1.0), Vec2::new(1.0, 0.0));
    corner(rect.right_top(), top_right, Vec2::new(-1.0, 0.0), Vec2::new(0.0, 1.0));
    corner(rect.right_bottom(), bottom_right, Vec2::new(0.0, -1.0), Vec2::new(-1.0, 0.0));
    corner(rect.left_bottom(), bottom_left, Vec2::new(1.0, 0.0), Vec2::new(0.0, -1.0));
    // The edge inside the plate, as a rounded rectangle's is.
    let inside = if stroke.width > 0.0 { rect.shrink(stroke.width / 2.0) } else { rect };
    if inside != rect {
        let scale = |point: Pos2| inside.min + (point - rect.min) * (inside.size() / rect.size());
        points = points.into_iter().map(scale).collect();
    }
    Shape::convex_polygon(points, fill, stroke)
}

/// A card over the backdrop: the look's glass with a hairline edge and a faint light
/// along its top, as acrylic catches it.
pub fn card(rect: Rect, radius: f32, lit: bool) -> Vec<Shape> {
    let fill = if lit { with_alpha(RAISED_LIT, 240) } else { raised(232) };
    let edge = if lit { holo(96) } else { holo(40) };
    let inset = crate::look::corners(radius)[0].max(crate::look::corners(radius)[1]).min(rect.width() / 2.0);
    let top = rect.top() + 1.0;
    vec![
        plate(rect, radius, fill, Stroke::new(1.0, edge)),
        Shape::line_segment([Pos2::new(rect.left() + inset, top), Pos2::new(rect.right() - inset.min(radius), top)], Stroke::new(1.0, Color32::from_white_alpha(12))),
    ]
}

/// The screen's one main action: gold, or an outline while it cannot be pressed.
/// Drawn by hand: egui's button sets large text well below its middle. It sinks when
/// pressed and ripples from the click, a light sweeps across it when the pointer
/// arrives, and a light runs round it while the keys focus it (`fx.rs`).
pub fn main_button(ui: &mut egui::Ui, text: &str, size: Vec2, enabled: bool) -> Response {
    let colour = if enabled { SPACE } else { MUTED };
    let galley = ui.painter().layout_no_wrap(text.to_owned(), FontId::new(size.y * 0.44, display_family()), colour);
    let size = Vec2::new(size.x.max(galley.size().x + size.y), size.y);
    let (rect, response) = ui.allocate_exact_size(size, if enabled { Sense::click() } else { Sense::hover() });
    let (fill, stroke) = if !enabled {
        (raised(150), Stroke::new(1.0, holo(115)))
    } else if response.hovered() {
        (GOLD_BRIGHT, Stroke::NONE)
    } else {
        (GOLD, Stroke::NONE)
    };
    let press = crate::fx::Press::of(ui.ctx(), response.id.with("press"), &response);
    let drawn = press.apply(rect);
    let painter = ui.painter();
    if enabled {
        // Its own light on the ground round it, so it lifts off the page.
        painter.add(crate::fx::halo(drawn, PLATE, 14.0, glow(GOLD, if response.hovered() { 0.30 } else { 0.16 })));
    }
    painter.add(plate(drawn, PLATE, fill, stroke));
    if enabled {
        crate::fx::shimmer(painter, response.id.with("shimmer"), drawn, response.hovered());
        press.ripple(painter, drawn, PLATE, false);
    }
    let text_at = drawn.center() - galley.size() * press.scale / 2.0;
    if press.scale == 1.0 {
        painter.galley(text_at, galley, colour);
    } else {
        // Sunk with the button: the words laid again at its size.
        let font = FontId::new(size.y * 0.44 * press.scale, display_family());
        let galley = painter.layout_no_wrap(text.to_owned(), font, colour);
        painter.galley(drawn.center() - galley.size() / 2.0, galley, colour);
    }
    if response.has_focus() {
        crate::fx::moving_border(painter, drawn.expand(2.0), PLATE + 2.0);
    }
    if enabled { response.on_hover_cursor(egui::CursorIcon::PointingHand) } else { response }
}

/// A light running round a main button that cannot be pressed while it works
/// (installing, building): the work is going on.
pub fn working(ui: &egui::Ui, button: Rect) {
    crate::fx::moving_border(ui.painter(), button, PLATE);
}

#[derive(Clone, Copy, PartialEq)]
pub enum WindowButton {
    Minimise,
    Maximise,
    Restore,
    Close,
}

/// The title bar's window controls, drawn as thin holo line-work.
pub fn window_button(ui: &mut egui::Ui, kind: WindowButton, size: f32) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let hovered = response.hovered();
    if hovered {
        let fill = if kind == WindowButton::Close { ember(190) } else { holo(28) };
        ui.painter().rect_filled(rect, CONTROL_RADIUS.min(4), fill);
    }
    let colour = match (hovered, kind) {
        (true, WindowButton::Close) => SPACE,
        (true, _) => GOLD_BRIGHT,
        _ => MUTED,
    };
    let stroke = Stroke::new(1.4, colour);
    let painter = ui.painter();
    let c = rect.center();
    let r = (size * 0.17).round();
    match kind {
        WindowButton::Minimise => {
            painter.line_segment([Pos2::new(c.x - r, c.y), Pos2::new(c.x + r, c.y)], stroke);
        }
        WindowButton::Maximise => {
            painter.rect_stroke(Rect::from_center_size(c, Vec2::splat(2.0 * r)), 1.0, stroke, StrokeKind::Middle);
        }
        WindowButton::Restore => {
            let front = Rect::from_center_size(c + Vec2::new(-2.0, 2.0), Vec2::splat(2.0 * r - 2.0));
            painter.rect_stroke(front, 1.0, stroke, StrokeKind::Middle);
            let back = front.translate(Vec2::new(4.0, -4.0));
            painter.line_segment([Pos2::new(back.left(), front.top()), back.left_top()], stroke);
            painter.line_segment([back.left_top(), back.right_top()], stroke);
            painter.line_segment([back.right_top(), back.right_bottom()], stroke);
            painter.line_segment([back.right_bottom(), Pos2::new(front.right(), back.bottom())], stroke);
        }
        WindowButton::Close => {
            painter.line_segment([c - Vec2::splat(r), c + Vec2::splat(r)], stroke);
            painter.line_segment([c + Vec2::new(-r, r), c + Vec2::new(r, -r)], stroke);
        }
    }
    response
}

/// A navigation tab. Chosen, its words stand gold on a lit band in the sun look, dark
/// on a plate of the look's green in the JoF one (never a line under or beside it);
/// the tab under the pointer stands on `pill`, the group's hover backdrop, which
/// slides from tab to tab.
pub fn tab(ui: &mut egui::Ui, text: &str, size: f32, chosen: bool, pill: &mut crate::fx::Pill) -> Response {
    let colour = match (chosen, TAB_FILLED) {
        (true, true) => SPACE,
        (true, false) => GOLD_BRIGHT,
        _ => MUTED,
    };
    let band = ui.painter().add(Shape::Noop);
    let response = ui.add(egui::Label::new(display(text, size).color(colour)).sense(Sense::click()));
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    let rect = response.rect.expand2(Vec2::new(size * 0.6, size * 0.2));
    let lit = ui.ctx().animate_bool_with_time(response.id.with("lit"), chosen, if TAB_FILLED { 0.12 } else { 0.3 });
    let mut shapes = Vec::new();
    if TAB_FILLED {
        if lit > 0.0 {
            shapes.push(crate::fx::halo(rect, PLATE, 10.0, glow(GOLD, 0.16 * lit)));
            shapes.push(plate(rect, PLATE, glow(GOLD, lit), Stroke::NONE));
        }
    } else {
        crate::fx::lit_band(&mut shapes, rect, PLATE, crate::fx::pointer(ui.ctx()), lit);
    }
    crate::fx::set(ui.painter(), band, shapes);
    pill.offer(rect, chosen, &response);
    if response.hovered() && !chosen {
        // The words brighten with the pill under them.
        let galley = ui.painter().layout_no_wrap(text.to_owned(), FontId::new(size, display_family()), TEXT);
        ui.painter().galley(response.rect.min, galley, TEXT);
    }
    response
}

/// A small count in the chosen colour, centred on `at` (unread messages beside a tab).
pub fn badge(ui: &egui::Ui, at: Pos2, count: usize) {
    let text = if count > 99 { "99+".to_owned() } else { count.to_string() };
    let galley = ui.painter().layout_no_wrap(text, FontId::new(11.5, strong_family()), SPACE);
    let size = Vec2::new((galley.size().x + 10.0).max(18.0), 18.0);
    let rect = Rect::from_center_size(at, size);
    let painter = ui.painter();
    painter.rect_filled(rect, 9.0, GOLD_BRIGHT);
    painter.galley(rect.center() - galley.size() / 2.0, galley, SPACE);
}

/// A thin progress line on a faint track: the line-work's colour while it has some
/// way to go, the look's gold once whole.
pub fn progress_line(ui: &mut egui::Ui, width: f32, fraction: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 4.0), Sense::hover());
    meter(ui.painter(), rect, fraction, if fraction >= 1.0 { GOLD } else { HOLO });
}

/// How full something is, in `rect`: a track and its filled part.
pub fn meter(painter: &egui::Painter, rect: Rect, fraction: f32, colour: Color32) {
    let radius = if CORNER_STEPS > 1 { rect.height() / 2.0 } else { 0.0 };
    painter.rect_filled(rect, radius, holo(38));
    let mut done = rect;
    done.set_width(rect.width() * fraction.clamp(0.0, 1.0));
    if done.width() >= 1.0 {
        painter.rect_filled(done, radius, colour);
    }
}

/// A tick box drawn by hand, larger and plainer to read than egui's: an empty well,
/// or the look's gold with a dark tick. With words beside it, they toggle it too.
pub struct Check<'a> {
    on: &'a mut bool,
    text: String,
}

impl<'a> Check<'a> {
    pub fn new(on: &'a mut bool, text: impl Into<String>) -> Self {
        Self { on, text: text.into() }
    }

    pub fn bare(on: &'a mut bool) -> Self {
        Self { on, text: String::new() }
    }
}

impl egui::Widget for Check<'_> {
    fn ui(self, ui: &mut egui::Ui) -> Response {
        const BOX: f32 = 18.0;
        let galley = (!self.text.is_empty()).then(|| ui.painter().layout_no_wrap(self.text.clone(), FontId::proportional(15.0), TEXT));
        let width = BOX + galley.as_ref().map_or(0.0, |galley| 9.0 + galley.size().x);
        let height = ui.spacing().interact_size.y.max(BOX);
        let (rect, mut response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
        if response.clicked() {
            *self.on = !*self.on;
            response.mark_changed();
        }
        let (on, text) = (*self.on, self.text);
        response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, ui.is_enabled(), on, &text));
        let how = ui.ctx().animate_bool_with_time(response.id.with("on"), on, 0.12);
        let square = Rect::from_center_size(Pos2::new(rect.left() + BOX / 2.0, rect.center().y), Vec2::splat(BOX));
        let radius = f32::from(CONTROL_RADIUS.min(4));
        let edge = if response.hovered() { GOLD } else { holo(130) };
        let painter = ui.painter();
        painter.rect(square, radius, FIELD, Stroke::new(1.0, edge), StrokeKind::Inside);
        if how > 0.0 {
            painter.rect_filled(square, radius, glow(if response.hovered() { GOLD_BRIGHT } else { GOLD }, how));
            let at = |x: f32, y: f32| square.center() + Vec2::new(x, y) * BOX;
            let tick = Stroke::new(2.0, glow(SPACE, how));
            painter.line_segment([at(-0.25, 0.02), at(-0.07, 0.2)], tick);
            painter.line_segment([at(-0.07, 0.2), at(0.26, -0.19)], tick);
        }
        if let Some(galley) = galley {
            let at = Pos2::new(square.right() + 9.0, rect.center().y - galley.size().y / 2.0);
            painter.galley(at, galley, TEXT);
        }
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    }
}

/// A switch for a setting that is on or off: its track the look's gold when on, its
/// knob sliding across.
pub fn switch(ui: &mut egui::Ui, on: &mut bool) -> Response {
    let size = Vec2::new(42.0, 22.0);
    let (rect, mut response) = ui.allocate_exact_size(size, Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    let state = *on;
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, ui.is_enabled(), state, ""));
    let how = ui.ctx().animate_bool_with_time(response.id.with("on"), state, 0.14);
    let painter = ui.painter();
    let round = rect.height() / 2.0;
    let radius = if CORNER_STEPS > 1 { round } else { 3.0 };
    let off = if response.hovered() { holo(70) } else { holo(46) };
    let track = mix(SPACE, if response.hovered() { GOLD_BRIGHT } else { GOLD }, how);
    painter.add(plate(rect, radius, if how > 0.0 { with_alpha(track, (255.0 * (0.25 + 0.75 * how)) as u8) } else { off }, Stroke::new(1.0, mix(HOLO, GOLD_BRIGHT, how).gamma_multiply(0.5))));
    let knob = 16.0;
    let x = rect.left() + 3.0 + knob / 2.0 + (rect.width() - 6.0 - knob) * how;
    let knob_rect = Rect::from_center_size(Pos2::new(x, rect.center().y), Vec2::splat(knob));
    painter.add(plate(knob_rect, if CORNER_STEPS > 1 { knob / 2.0 } else { 2.0 }, mix(MUTED, SPACE, how), Stroke::NONE));
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// One setting in a section: its name and what it does at the left, its control at
/// the right end of the row. A hairline parts it from the setting above.
pub fn setting<R>(ui: &mut egui::Ui, title: &str, about: &str, control: impl FnOnce(&mut egui::Ui) -> R) -> R {
    // Not above a section's first row: the title stands there.
    let pass = ui.ctx().cumulative_pass_nr();
    let key = ui.id().with("settings-begun");
    let after_another = ui.data_mut(|data| data.get_temp::<u64>(key).replace(pass)) == Some(pass);
    ui.data_mut(|data| data.insert_temp(key, pass));
    if after_another {
        ui.add_space(2.0);
        let (line, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
        ui.painter().rect_filled(line, 0.0, holo(22));
        ui.add_space(2.0);
    }
    ui.horizontal(|ui| {
        ui.set_min_height(36.0);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let inner = control(ui);
            ui.add_space(18.0);
            ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.add_space(if about.is_empty() { 8.0 } else { 3.0 });
                ui.add(egui::Label::new(RichText::new(title).size(15.5)).wrap());
                if !about.is_empty() {
                    hint(ui, about);
                    ui.add_space(3.0);
                }
            });
            inner
        })
        .inner
    })
    .inner
}

/// A setting that is on or off: [`setting`] with a [`switch`]. Returns whether it changed.
pub fn toggle(ui: &mut egui::Ui, on: &mut bool, title: &str, about: &str) -> bool {
    setting(ui, title, about, |ui| switch(ui, on).changed())
}

/// The widest a page's column of section cards grows (Settings, Tools, Doctor).
const SECTION_WIDTH: f32 = 920.0;

/// A page of section cards: one column, at most [`SECTION_WIDTH`] wide, in the middle
/// of the room there is, so a wide window does not leave it against the left edge.
pub fn column<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let room = ui.available_width();
    let width = room.min(SECTION_WIDTH);
    ui.horizontal_top(|ui| {
        let spacing = std::mem::replace(&mut ui.spacing_mut().item_spacing.x, 0.0);
        ui.add_space(((room - width) / 2.0).floor().max(0.0));
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.x = spacing;
            ui.set_width(width);
            add(ui)
        })
        .inner
    })
    .inner
}

/// A page's section: a card of the look's glass with its title, at most
/// [`SECTION_WIDTH`] wide, the next one a little below.
pub fn section<R>(ui: &mut egui::Ui, title: &str, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    const MARGIN: Vec2 = Vec2::new(24.0, 18.0);
    let width = ui.available_width().min(SECTION_WIDTH) - 2.0 * MARGIN.x;
    let ground = ui.painter().add(Shape::Noop);
    let shown = egui::Frame::NONE.inner_margin(egui::Margin::symmetric(MARGIN.x as i8, MARGIN.y as i8)).show(ui, |ui| {
        ui.set_width(width);
        ui.data_mut(|data| data.remove_temp::<u64>(ui.id().with("settings-begun")));
        crate::fx::reveal(ui, title, FontId::new(21.0, display_family()), TEXT);
        ui.add_space(2.0);
        add(ui)
    });
    // Its edge lights nearest the pointer.
    let mut shapes = card(shown.response.rect, CARD, false);
    crate::fx::glow_edge(&mut shapes, shown.response.rect, CARD, crate::fx::pointer(ui.ctx()), 0.8);
    crate::fx::set(ui.painter(), ground, shapes);
    ui.add_space(14.0);
    shown.inner
}

/// A page's title, as the Servers and PK3s tabs open.
/// It appears word by word as the page shows.
pub fn page_title(ui: &mut egui::Ui, text: &str) -> Response {
    crate::fx::reveal(ui, text, FontId::new(26.0, display_family()), TEXT)
}

/// A quieter line under a setting: what it does.
pub fn hint(ui: &mut egui::Ui, text: impl Into<String>) -> Response {
    ui.add(egui::Label::new(RichText::new(text).size(13.5).color(MUTED)).wrap())
}

/// A list's column name, over its rows.
pub fn heading(text: &str) -> RichText {
    strong(text, 12.5).color(with_alpha(MUTED, 190))
}

/// A thin holo rule across the available width.
pub fn rule(ui: &mut egui::Ui) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 1.0), Sense::hover());
    ui.painter().rect_filled(rect, 0.0, holo(60));
}
