//! SJK UI's flourishes, the launcher's own (SJK's `docs/sjk-ui.md`, "Effects"): the
//! same touches the game's menus wear, drawn with egui's meshes instead of SJK's shader.
//! Each is cheap and only asks for frames while it moves; with the setting off
//! ([`set_enabled`], Settings > Layout) each keeps its still fallback.
//!
//! - [`glow_edge`]: a tile's rounded edge lit where it is nearest the pointer (9).
//! - [`spotlight`]: a soft gold light under the pointer, inside a tile (3).
//! - [`lit_band`]: the chosen row or tab: a soft gold wash in a faint gold edge,
//!   glowing near the pointer. Never a bar at its side.
//! - [`Pill`]: the hover backdrop: one glass pill sliding to the item under the pointer,
//!   sinking, flashing and rippling when it is clicked.
//! - [`Press`]: a button sinking when pressed and springing back, a ring spreading
//!   from the click (16).
//! - [`shimmer`]: a slanted light sweeping across the main button (10).
//! - [`moving_border`]: a light running round a button's edge (4).
//! - [`reveal`]: a title appearing word by word, each rising into place (5).
//! - [`decrypt`]: a title resolving letter by letter out of flickering signs (11).
//! - [`lamp`]: a white-hot line over a title and a cone of gold falling from it (1).

use crate::theme::{GOLD, GOLD_BRIGHT, HOLO};
use eframe::egui::{self, Color32, Context, FontId, Id, Mesh, Painter, Pos2, Rect, Shape, Stroke, Vec2};
use std::sync::atomic::{AtomicBool, Ordering};

static ON: AtomicBool = AtomicBool::new(true);

/// The launcher's "Menu effects" setting, read every frame.
pub fn set_enabled(on: bool) {
    // Debug builds: `SJK_LAUNCHER_FX=0` holds them still, to compare.
    let on = on && !(cfg!(debug_assertions) && std::env::var("SJK_LAUNCHER_FX").as_deref() == Ok("0"));
    ON.store(on, Ordering::Relaxed);
}

pub fn enabled() -> bool {
    ON.load(Ordering::Relaxed)
}

fn now(ctx: &Context) -> f64 {
    ctx.input(|input| input.time)
}

/// How far outside a tile the pointer is felt by its edge.
const REACH: f32 = 40.0;
/// A light running round an edge makes one lap in this many seconds.
const BORDER_LAP: f64 = 3.2;
/// A shimmer's sweep, and the wait before the next while the pointer stays.
const SHIMMER_SWEEP: f64 = 0.9;
const SHIMMER_EVERY: f64 = 2.4;
/// The ripple's spread.
const RIPPLE: f64 = 0.65;
/// The reveal: between two words starting, one word's fade, and how far it rises.
const REVEAL_STAGGER: f64 = 0.16;
const REVEAL_FADE: f64 = 0.42;
const REVEAL_RISE: f32 = 0.2;
/// The decrypt: before the first letter settles, then between two letters.
const DECRYPT_START: f64 = 0.25;
const DECRYPT_STEP: f64 = 0.055;

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let channel = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(channel(a.r(), b.r()), channel(a.g(), b.g()), channel(a.b(), b.b()))
}

fn alpha(colour: Color32, strength: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(colour.r(), colour.g(), colour.b(), (strength.clamp(0.0, 1.0) * 255.0) as u8)
}

fn ease_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

/// Points round a plate in the look's cut (`look::corners`: rounded, or two corners
/// cut on the diagonal), clockwise from the top left corner's start, each with its
/// outward normal and its share of the way round; straight edges are cut into short
/// pieces so colours can change along them.
pub fn outline(rect: Rect, radius: f32) -> Vec<(Pos2, Vec2, f32)> {
    use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};
    let limit = (rect.width() / 2.0).min(rect.height() / 2.0).max(0.0);
    let [top_left, top_right, bottom_right, bottom_left] = crate::look::corners(radius).map(|corner| corner.clamp(0.0, limit));
    let corners = [
        (Pos2::new(rect.left() + top_left, rect.top() + top_left), PI, top_left),
        (Pos2::new(rect.right() - top_right, rect.top() + top_right), 1.5 * PI, top_right),
        (Pos2::new(rect.right() - bottom_right, rect.bottom() - bottom_right), 0.0, bottom_right),
        (Pos2::new(rect.left() + bottom_left, rect.bottom() - bottom_left), 0.5 * PI, bottom_left),
    ];
    let steps = crate::look::CORNER_STEPS.max(1);
    let towards = |angle: f32| Vec2::new(angle.cos(), angle.sin());
    let mut points: Vec<(Pos2, Vec2)> = Vec::new();
    for (index, &(centre, start, radius)) in corners.iter().enumerate() {
        if radius <= 0.0 {
            // A square corner: one point, looking out along its diagonal.
            points.push((centre, towards(start + FRAC_PI_4)));
        } else {
            for step in 0..=steps {
                let angle = start + step as f32 / steps as f32 * FRAC_PI_2;
                // A cut corner's two ends both look out across the cut.
                let normal = if steps == 1 { towards(start + FRAC_PI_4) } else { towards(angle) };
                points.push((centre + towards(angle) * radius, normal));
            }
        }
        // The straight edge to the next corner.
        let (next, next_start, next_radius) = corners[(index + 1) % 4];
        let normal = towards(start + FRAC_PI_2);
        let from = centre + normal * radius;
        let to = next + towards(next_start) * next_radius;
        let pieces = ((to - from).length() / 14.0).ceil() as usize;
        for piece in 1..pieces {
            points.push((from + (to - from) * (piece as f32 / pieces as f32), normal));
        }
    }
    let mut along = Vec::with_capacity(points.len());
    let mut total = 0.0;
    for index in 0..points.len() {
        along.push(total);
        total += (points[(index + 1) % points.len()].0 - points[index].0).length();
    }
    points.into_iter().zip(along).map(|((point, normal), along)| (point, normal, along / total.max(1.0))).collect()
}

/// A soft light just outside a plate, `spread` wide, as if the plate shone on the
/// ground round it. Drawn before the plate, which covers its inner half.
pub fn halo(rect: Rect, radius: f32, spread: f32, colour: Color32) -> Shape {
    ribbon(&outline(rect, radius), spread, |_, _| colour)
}

/// A lit line along an outline: a thin core in each point's colour, glowing `glow`
/// pixels either side. Points whose colour is clear are skipped with their pieces.
fn ribbon(points: &[(Pos2, Vec2, f32)], glow: f32, colour: impl Fn(Pos2, f32) -> Color32) -> Shape {
    let mut mesh = Mesh::default();
    let colours: Vec<Color32> = points.iter().map(|&(point, _, along)| colour(point, along)).collect();
    for (&(point, normal, _), &lit) in points.iter().zip(&colours) {
        mesh.colored_vertex(point + normal * glow, Color32::TRANSPARENT);
        mesh.colored_vertex(point + normal * 0.7, lit);
        mesh.colored_vertex(point - normal * 0.7, lit);
        mesh.colored_vertex(point - normal * glow, Color32::TRANSPARENT);
    }
    let count = points.len() as u32;
    for index in 0..count {
        let next = (index + 1) % count;
        if colours[index as usize] == Color32::TRANSPARENT && colours[next as usize] == Color32::TRANSPARENT {
            continue;
        }
        let (a, b) = (index * 4, next * 4);
        for lane in 0..3 {
            mesh.add_triangle(a + lane, b + lane, b + lane + 1);
            mesh.add_triangle(a + lane, b + lane + 1, a + lane + 1);
        }
    }
    Shape::mesh(mesh)
}

/// Effect 9: the edge lit nearest the pointer, white there fading to bright gold,
/// felt from [`REACH`] outside. Nothing with the effects off or the pointer away.
pub fn glow_edge(shapes: &mut Vec<Shape>, rect: Rect, radius: f32, pointer: Option<Pos2>, strength: f32) {
    let Some(pointer) = pointer else { return };
    if !enabled() || strength <= 0.0 || !rect.expand(REACH).contains(pointer) {
        return;
    }
    let near = 1.0 - (rect.distance_to_pos(pointer) / REACH).clamp(0.0, 1.0);
    let span = 90.0 + rect.width().min(rect.height()) * 0.8;
    let points = outline(rect, radius);
    shapes.push(ribbon(&points, 5.0, |point, _| {
        let lit = (1.0 - (point - pointer).length() / span).clamp(0.0, 1.0);
        if lit <= 0.0 {
            return Color32::TRANSPARENT;
        }
        alpha(mix(GOLD_BRIGHT, Color32::WHITE, lit * lit), lit * near * strength * 0.9)
    }));
}

/// Effect 3: a soft round gold light under the pointer, kept inside `rect`.
pub fn spotlight(shapes: &mut Vec<Shape>, rect: Rect, pointer: Option<Pos2>, strength: f32) {
    let Some(pointer) = pointer else { return };
    if !enabled() || strength <= 0.0 || !rect.contains(pointer) {
        return;
    }
    let radius = 130.0_f32.min(rect.width() * 0.6).max(40.0);
    let area = Rect::from_center_size(pointer, Vec2::splat(radius * 2.0)).intersect(rect);
    let cell = 10.0;
    let columns = (area.width() / cell).ceil().max(1.0) as u32;
    let rows = (area.height() / cell).ceil().max(1.0) as u32;
    let mut mesh = Mesh::default();
    for row in 0..=rows {
        for column in 0..=columns {
            let at = Pos2::new(
                (area.left() + column as f32 * cell).min(area.right()),
                (area.top() + row as f32 * cell).min(area.bottom()),
            );
            let lit = (1.0 - (at - pointer).length() / radius).clamp(0.0, 1.0);
            mesh.colored_vertex(at, alpha(GOLD, lit * lit * 0.16 * strength));
        }
    }
    let width = columns + 1;
    for row in 0..rows {
        for column in 0..columns {
            let a = row * width + column;
            mesh.add_triangle(a, a + 1, a + width + 1);
            mesh.add_triangle(a, a + width + 1, a + width);
        }
    }
    shapes.push(Shape::mesh(mesh));
}

/// The chosen row, tab or card: a soft wash of the line-work and gold under a faint
/// gold edge, at `strength` (eased by the caller); with the effects on, its edge glows
/// nearest the pointer and a soft light sits under it.
pub fn lit_band(shapes: &mut Vec<Shape>, rect: Rect, radius: f32, pointer: Option<Pos2>, strength: f32) {
    if strength <= 0.0 {
        return;
    }
    shapes.push(crate::theme::plate(rect, radius, alpha(mix(HOLO, GOLD, 0.7), 0.13 * strength), Stroke::new(1.0, alpha(GOLD, 0.42 * strength))));
    spotlight(shapes, rect, pointer, strength);
    glow_edge(shapes, rect, radius, pointer, strength);
}

/// Shapes drawn into a place kept earlier, so they stand behind what came since.
pub fn set(painter: &Painter, slot: egui::layers::ShapeIdx, shapes: Vec<Shape>) {
    painter.set(slot, Shape::Vec(shapes));
}

/// The pointer, if it is over this window. Debug builds: `SJK_LAUNCHER_POINTER=x,y`
/// stands in for it, so a screenshot run shows the lights it makes.
pub fn pointer(ctx: &Context) -> Option<Pos2> {
    #[cfg(debug_assertions)]
    if let Ok(at) = std::env::var("SJK_LAUNCHER_POINTER") {
        // `move`: round and round the window, to time the lights following it.
        if at == "move" {
            let time = now(ctx) as f32;
            let screen = ctx.screen_rect();
            return Some(screen.center() + Vec2::new((time * 1.3).cos() * screen.width() * 0.4, (time * 1.3).sin() * screen.height() * 0.4));
        }
        if let Some((x, y)) = at.split_once(',').and_then(|(x, y)| Some((x.trim().parse().ok()?, y.trim().parse().ok()?))) {
            return Some(Pos2::new(x, y));
        }
    }
    ctx.pointer_hover_pos()
}

// --- Press and ripple -------------------------------------------------------------

#[derive(Clone, Copy, Default)]
struct PressState {
    /// When the press began, and where.
    down: Option<(f64, Pos2)>,
    /// When it was let go.
    up: Option<f64>,
}

/// Effect 16 for something drawn by hand: it sinks to 95 % while pressed, springs back
/// past its size a little when let go, and a ring spreads from where it was pressed.
pub struct Press {
    /// The size to draw at, around the middle (1 at rest).
    pub scale: f32,
    ripple: Option<(f32, Pos2)>,
    flash: f32,
}

impl Press {
    pub fn of(ctx: &Context, id: Id, response: &egui::Response) -> Self {
        let rest = Self { scale: 1.0, ripple: None, flash: 0.0 };
        let time = now(ctx);
        let held = response.is_pointer_button_down_on();
        let mut state = ctx.data(|data| data.get_temp::<PressState>(id)).unwrap_or_default();
        if held && (state.down.is_none() || state.up.is_some()) {
            let at = response.interact_pointer_pos().unwrap_or(response.rect.center());
            state = PressState { down: Some((time, at)), up: None };
        } else if !held && state.down.is_some() && state.up.is_none() {
            state.up = Some(time);
        }
        if !enabled() {
            ctx.data_mut(|data| data.insert_temp(id, state));
            return rest;
        }
        let Some((down, at)) = state.down else { return rest };
        let since = (time - down) as f32;
        let scale = match state.up {
            None => 1.0 - 0.05 * (since / 0.09).min(1.0),
            Some(up) => {
                let t = (time - up) as f32;
                let sunk = 0.05 * (((up - down) as f32) / 0.09).min(1.0);
                1.0 - sunk * (-7.5 * t).exp() * (13.0 * t).cos()
            }
        };
        let spread = since / RIPPLE as f32;
        let settled = state.up.is_some_and(|up| time - up > 0.6) && spread >= 1.0;
        if settled {
            ctx.data_mut(|data| data.remove::<PressState>(id));
            return rest;
        }
        ctx.data_mut(|data| data.insert_temp(id, state));
        ctx.request_repaint();
        Self { scale, ripple: (spread < 1.0).then_some((spread, at)), flash: (1.0 - since / 0.36).max(0.0) }
    }

    /// `rect` at the press's size.
    pub fn apply(&self, rect: Rect) -> Rect {
        Rect::from_center_size(rect.center(), rect.size() * self.scale)
    }

    /// The ring, cut to `rect` (and a gold flash over it with `flash`).
    pub fn ripple(&self, painter: &Painter, rect: Rect, radius: f32, flash: bool) {
        let painter = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
        if flash && self.flash > 0.0 {
            painter.add(crate::theme::plate(rect, radius, alpha(GOLD, self.flash * 0.22), Stroke::NONE));
        }
        let Some((spread, at)) = self.ripple else { return };
        let far = [rect.left_top(), rect.right_top(), rect.left_bottom(), rect.right_bottom()]
            .iter()
            .map(|corner| (*corner - at).length())
            .fold(0.0, f32::max);
        let t = ease_out(spread);
        let fade = 1.0 - spread;
        painter.circle_filled(at, far * t, alpha(Color32::WHITE, 0.07 * fade));
        painter.circle_stroke(at, far * t, Stroke::new(2.5 * fade + 0.5, alpha(GOLD_BRIGHT, 0.7 * fade)));
    }
}

// --- Hover backdrop ---------------------------------------------------------------

#[derive(Clone, Copy)]
struct PillState {
    /// The item it stands on: it follows that one at once (a list scrolling), and
    /// slides only to another.
    item: Id,
    rect: [f32; 4],
    speed: [f32; 4],
    shown: f32,
}

/// The hover backdrop: a group's items offered one by one; the one under the pointer
/// stands on a soft glass pill, which slides to the next (a spring, about a quarter of
/// a second) instead of each item lighting on its own. Over the chosen item (its lit
/// band) the pill fades to three tenths.
pub struct Pill {
    id: Id,
    slot: egui::layers::ShapeIdx,
    painter: Painter,
    target: Option<(Rect, bool, Id)>,
    pressed: Option<(Id, egui::Response, Rect)>,
    radius: f32,
}

impl Pill {
    /// Begun before the group's items, so the pill is drawn under them.
    pub fn begin(ui: &egui::Ui, id: impl std::hash::Hash, radius: f32) -> Self {
        let painter = ui.painter().clone();
        let slot = painter.add(Shape::Noop);
        Self { id: Id::new(("hover-pill", id)), slot, painter, target: None, pressed: None, radius }
    }

    /// One item: where its pill would stand, whether it is the chosen one, and its
    /// response (the pill stands there while it is hovered and presses with it).
    pub fn offer(&mut self, rect: Rect, chosen: bool, response: &egui::Response) {
        self.offer_rect(response.id, rect, chosen, response.hovered() || response.is_pointer_button_down_on());
        let press = self.id.with(response.id);
        if response.is_pointer_button_down_on() || self.painter.ctx().data(|data| data.get_temp::<PressState>(press)).is_some() {
            self.pressed = Some((press, response.clone(), rect));
        }
    }

    /// One item without a response of its own (a row of several controls): the pill
    /// stands there while `hovered`, and does not press.
    pub fn offer_rect(&mut self, item: Id, rect: Rect, chosen: bool, hovered: bool) {
        if hovered {
            self.target = Some((rect, chosen, item));
        }
    }

    /// Draws the pill behind the items.
    pub fn finish(self) {
        let ctx = self.painter.ctx().clone();
        // After a still spell the last frame's time is long ago: one frame's step at most.
        let dt = ctx.input(|input| input.stable_dt).min(1.0 / 30.0);
        let mut state = ctx.data(|data| data.get_temp::<PillState>(self.id));
        let mut shapes = Vec::new();
        let mut moving = false;
        match (self.target, state.as_mut()) {
            (Some((rect, _, item)), None) => {
                let at = [rect.left(), rect.top(), rect.right(), rect.bottom()];
                state = Some(PillState { item, rect: at, speed: [0.0; 4], shown: if enabled() { 0.0 } else { 1.0 } });
                moving = true;
            }
            (Some((rect, _, item)), Some(state)) => {
                let at = [rect.left(), rect.top(), rect.right(), rect.bottom()];
                if state.item == item && state.speed.iter().all(|speed| speed.abs() < 1.0) {
                    // Settled on this item: stay on it as it moves (scrolling).
                    state.rect = at;
                }
                state.item = item;
                if state.shown < 0.05 || !enabled() {
                    // Gone, or no motion wanted: it appears afresh where it is wanted.
                    state.rect = at;
                    state.speed = [0.0; 4];
                }
                // A spring, stiffness 340 and damping 0.8, in small steps.
                let stiffness = 340.0_f32;
                let damping = 2.0 * 0.8 * stiffness.sqrt();
                let steps = (dt / (1.0 / 240.0)).ceil().max(1.0) as usize;
                let step = dt / steps as f32;
                for _ in 0..steps {
                    for ((place, speed), goal) in state.rect.iter_mut().zip(&mut state.speed).zip(at) {
                        *speed += (stiffness * (goal - *place) - damping * *speed) * step;
                        *place += *speed * step;
                    }
                }
                state.shown = if enabled() { (state.shown + 16.0 * dt).min(1.0) } else { 1.0 };
                moving = state.shown < 1.0 || (0..4).any(|side| (at[side] - state.rect[side]).abs() > 0.3 || state.speed[side].abs() > 1.0);
            }
            (None, Some(state)) => {
                state.shown = if enabled() { (state.shown - 9.0 * dt).max(0.0) } else { 0.0 };
                moving = state.shown > 0.0;
            }
            (None, None) => {}
        }
        if let Some(state) = state {
            let [left, top, right, bottom] = state.rect;
            let mut rect = Rect::from_min_max(Pos2::new(left, top), Pos2::new(right, bottom));
            let chosen = self.target.is_some_and(|(_, chosen, _)| chosen);
            let strength = state.shown * if chosen { 0.3 } else { 1.0 };
            let press = self.pressed.as_ref().map(|(id, response, _)| Press::of(&ctx, *id, response));
            if let Some(press) = &press {
                rect = press.apply(rect);
            }
            if strength > 0.0 {
                pill_look(&mut shapes, rect, self.radius, pointer(&ctx), strength);
            }
            if let (Some(press), Some((_, _, item))) = (&press, &self.pressed) {
                // Over the items (faint, so their words still read).
                press.ripple(&self.painter, *item, self.radius, true);
            }
            if state.shown > 0.0 || self.target.is_some() {
                ctx.data_mut(|data| data.insert_temp(self.id, state));
            } else {
                ctx.data_mut(|data| data.remove::<PillState>(self.id));
            }
        }
        set(&self.painter, self.slot, shapes);
        if moving {
            ctx.request_repaint();
        }
    }
}

/// The pill: a white-to-holo glass gradient, a faint white edge, a glint along its top,
/// a faint gold halo just outside, and its edge glowing nearest the pointer.
fn pill_look(shapes: &mut Vec<Shape>, rect: Rect, radius: f32, pointer: Option<Pos2>, strength: f32) {
    let radius = radius.min(rect.height() / 2.0);
    // The glass, as two halves: rounded rects can't take a gradient, so the gradient
    // is laid over a rounded fill.
    shapes.push(crate::theme::plate(rect, radius, alpha(HOLO, 0.07 * strength), Stroke::new(1.0, alpha(Color32::WHITE, 0.16 * strength))));
    let mut glass = Mesh::default();
    let inner = rect.shrink2(Vec2::new(radius * 0.5, 0.0));
    glass.colored_vertex(inner.left_top(), alpha(Color32::WHITE, 0.07 * strength));
    glass.colored_vertex(inner.right_top(), alpha(Color32::WHITE, 0.07 * strength));
    glass.colored_vertex(inner.right_bottom(), Color32::TRANSPARENT);
    glass.colored_vertex(inner.left_bottom(), Color32::TRANSPARENT);
    glass.add_triangle(0, 1, 2);
    glass.add_triangle(0, 2, 3);
    shapes.push(Shape::mesh(glass));
    let glint = rect.top() + 1.5;
    shapes.push(Shape::line_segment(
        [Pos2::new(rect.left() + radius, glint), Pos2::new(rect.right() - radius, glint)],
        Stroke::new(1.0, alpha(Color32::WHITE, 0.28 * strength)),
    ));
    shapes.push(ribbon(&outline(rect.expand(1.5), radius + 1.5), 4.0, |_, _| alpha(GOLD, 0.12 * strength)));
    glow_edge(shapes, rect, radius, pointer, strength);
}

// --- Moving light -----------------------------------------------------------------

/// Effect 10: a slanted band of light sweeping across `rect` when the pointer arrives
/// on it, again every [`SHIMMER_EVERY`] seconds while it stays; a sweep begun finishes.
pub fn shimmer(painter: &Painter, id: Id, rect: Rect, hovered: bool) {
    let ctx = painter.ctx();
    let time = now(ctx);
    let started = ctx.data(|data| data.get_temp::<f64>(id));
    let started = match started {
        _ if !enabled() => None,
        Some(start) if time - start < SHIMMER_SWEEP => Some(start),
        Some(start) if hovered && time - start >= SHIMMER_EVERY => Some(time),
        Some(start) if hovered => Some(start),
        None if hovered => Some(time),
        _ => None,
    };
    match started {
        Some(start) => ctx.data_mut(|data| data.insert_temp(id, start)),
        None => ctx.data_mut(|data| data.remove::<f64>(id)),
    }
    let Some(start) = started else { return };
    let progress = ((time - start) / SHIMMER_SWEEP) as f32;
    if progress < 1.0 {
        let slant = rect.height() * 0.6;
        let half = rect.height() * 0.45;
        let x = rect.left() - half - slant + (rect.width() + 2.0 * half + 2.0 * slant) * ease_out(progress);
        let mut mesh = Mesh::default();
        for (offset, strength) in [(-half, 0.0), (-half * 0.25, 0.55), (half * 0.25, 0.55), (half, 0.0)] {
            let colour = alpha(Color32::WHITE, strength);
            mesh.colored_vertex(Pos2::new(x + offset + slant, rect.top()), colour);
            mesh.colored_vertex(Pos2::new(x + offset, rect.bottom()), colour);
        }
        for lane in 0..3u32 {
            let a = lane * 2;
            mesh.add_triangle(a, a + 2, a + 3);
            mesh.add_triangle(a, a + 3, a + 1);
        }
        painter.with_clip_rect(rect.shrink(1.0).intersect(painter.clip_rect())).add(Shape::mesh(mesh));
    }
    // Asked again while it sweeps, and for the next while the pointer stays.
    if progress < 1.0 {
        ctx.request_repaint();
    } else if hovered {
        ctx.request_repaint_after(std::time::Duration::from_secs_f64((start + SHIMMER_EVERY - time).max(0.0)));
    }
}

/// Effect 4: a light running round `rect`'s edge, white at its head fading gold behind
/// along a quarter of the edge. Off: the edge in gold, still.
pub fn moving_border(painter: &Painter, rect: Rect, radius: f32) {
    if !enabled() {
        painter.add(crate::theme::plate(rect, radius, Color32::TRANSPARENT, Stroke::new(1.5, GOLD)));
        return;
    }
    let ctx = painter.ctx();
    let head = ((now(ctx) / BORDER_LAP).fract()) as f32;
    let points = outline(rect.shrink(0.5), radius);
    painter.add(ribbon(&points, 3.5, |_, along| {
        let behind = (head - along).rem_euclid(1.0);
        if behind > 0.25 {
            return Color32::TRANSPARENT;
        }
        let lit = 1.0 - behind / 0.25;
        alpha(mix(GOLD, Color32::WHITE, lit * lit), 0.25 + 0.75 * lit)
    }));
    ctx.request_repaint_after(std::time::Duration::from_millis(16));
}

// --- Titles -----------------------------------------------------------------------

/// When the page drawing `id` began to show: reset when a frame went by without it.
fn shown_since(ctx: &Context, id: Id) -> f64 {
    let pass = ctx.cumulative_pass_nr();
    let time = now(ctx);
    let (since, last) = ctx.data(|data| data.get_temp::<(f64, u64)>(id)).unwrap_or((time, 0));
    let since = if last + 1 >= pass && last != 0 { since } else { time };
    ctx.data_mut(|data| data.insert_temp(id, (since, pass)));
    since
}

/// Effect 5: `text` appearing word by word as its page shows, each fading in as it
/// rises into place. Takes the room the whole title takes.
pub fn reveal(ui: &mut egui::Ui, text: &str, font: FontId, colour: Color32) -> egui::Response {
    let ctx = ui.ctx().clone();
    let full = ui.painter().layout_no_wrap(text.to_owned(), font.clone(), colour);
    let (rect, response) = ui.allocate_exact_size(full.size(), egui::Sense::hover());
    let since = now(&ctx) - shown_since(&ctx, Id::new(("reveal", text)));
    let words: Vec<&str> = text.split(' ').collect();
    let done = !enabled() || since > REVEAL_STAGGER * words.len() as f64 + REVEAL_FADE;
    if done {
        ui.painter().galley(rect.min, full, colour);
        return response;
    }
    let space = ui.painter().layout_no_wrap(" ".into(), font.clone(), colour).size().x;
    let mut x = rect.left();
    for (index, word) in words.iter().enumerate() {
        let galley = ui.painter().layout_no_wrap((*word).to_owned(), font.clone(), colour);
        let width = galley.size().x;
        let t = ease_out(((since - REVEAL_STAGGER * index as f64) / REVEAL_FADE) as f32);
        if t > 0.0 {
            let rise = (1.0 - t) * font.size * REVEAL_RISE;
            ui.painter().galley(Pos2::new(x, rect.top() + rise), galley, colour.gamma_multiply(t));
        }
        x += width + space;
    }
    ctx.request_repaint();
    response
}

/// Effect 11: `text` resolving letter by letter, left to right, as its page shows;
/// the letters not yet settled flicker through capitals, digits and signs in gold.
/// Laid where the whole title stands, so only its unsettled end moves.
pub fn decrypt(ui: &mut egui::Ui, text: &str, font: FontId, colour: Color32) -> egui::Response {
    let ctx = ui.ctx().clone();
    let full = ui.painter().layout_no_wrap(text.to_owned(), font.clone(), colour);
    let (rect, response) = ui.allocate_exact_size(full.size(), egui::Sense::hover());
    let since = now(&ctx) - shown_since(&ctx, Id::new(("decrypt", text)));
    let letters = text.chars().count();
    let settled = if enabled() { ((since - DECRYPT_START) / DECRYPT_STEP).floor().max(0.0) as usize } else { letters };
    if settled >= letters {
        ui.painter().galley(rect.min, full, colour);
        return response;
    }
    let glyphs: Vec<(f32, char)> = full.rows.iter().flat_map(|row| row.row.glyphs.iter().map(|glyph| (glyph.pos.x, glyph.chr))).collect();
    let prefix: String = text.chars().take(settled).collect();
    ui.painter().galley(rect.min, ui.painter().layout_no_wrap(prefix, font.clone(), colour), colour);
    const SIGNS: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ0123456789#%&*+=?/<>";
    let tick = (since / DECRYPT_STEP) as u64;
    for (index, &(x, chr)) in glyphs.iter().enumerate().skip(settled) {
        if chr == ' ' {
            continue;
        }
        let hash = (index as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ tick.wrapping_mul(0xBF58_476D_1CE4_E5B9);
        let sign = SIGNS[(hash >> 29) as usize % SIGNS.len()] as char;
        let galley = ui.painter().layout_no_wrap(sign.to_string(), font.clone(), GOLD);
        ui.painter().galley(Pos2::new(rect.left() + x, rect.top()), galley, alpha(GOLD, 0.85));
    }
    ctx.request_repaint();
    response
}

/// Effect 1: a white-hot line `width` wide centred on `centre`, a soft halo round it,
/// and a cone of gold falling `depth` from it, brightest under the middle; it opens
/// out from a third of its width over the first second its page shows, then rests
/// (it does not breathe, so a still page asks for no frames). Off: the line alone.
pub fn lamp(ctx: &Context, id: Id, centre: Pos2, width: f32, depth: f32) -> Vec<Shape> {
    let mut shapes = Vec::new();
    let since = (now(ctx) - shown_since(ctx, id)) as f32;
    let open = if enabled() { ease_out(since) } else { 1.0 };
    let half = width * (0.33 + 0.67 * open) / 2.0;
    if enabled() {
        let mut cone = Mesh::default();
        let spread = half * 1.6;
        let bottom = centre.y + depth;
        // Five columns across, clear at the sides, then fading down.
        let columns = [(-1.0, 0.0), (-0.45, 0.6), (0.0, 1.0), (0.45, 0.6), (1.0, 0.0)];
        for (across, lit) in columns {
            cone.colored_vertex(Pos2::new(centre.x + across * half, centre.y), alpha(GOLD, 0.22 * lit * open));
            cone.colored_vertex(Pos2::new(centre.x + across * spread, bottom), Color32::TRANSPARENT);
        }
        for column in 0..4u32 {
            let a = column * 2;
            cone.add_triangle(a, a + 2, a + 3);
            cone.add_triangle(a, a + 3, a + 1);
        }
        shapes.push(Shape::mesh(cone));
        let halo = Rect::from_center_size(centre, Vec2::new(half * 2.0, 1.0));
        shapes.push(ribbon(&outline(halo, 0.5), 7.0, |point, _| {
            let side = 1.0 - ((point.x - centre.x).abs() / half).clamp(0.0, 1.0);
            alpha(GOLD_BRIGHT, 0.55 * side)
        }));
        if open < 1.0 {
            ctx.request_repaint();
        }
    }
    let mut line = Mesh::default();
    for (across, lit) in [(-1.0, 0.0), (-0.5, 0.85), (0.0, 1.0), (0.5, 0.85), (1.0, 0.0)] {
        let colour = alpha(mix(GOLD_BRIGHT, Color32::WHITE, lit), lit);
        line.colored_vertex(Pos2::new(centre.x + across * half, centre.y - 1.0), colour);
        line.colored_vertex(Pos2::new(centre.x + across * half, centre.y + 1.0), colour);
    }
    for column in 0..4u32 {
        let a = column * 2;
        line.add_triangle(a, a + 2, a + 3);
        line.add_triangle(a, a + 3, a + 1);
    }
    shapes.push(Shape::mesh(line));
    shapes
}
