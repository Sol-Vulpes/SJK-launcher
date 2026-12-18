//! The JoF look, the JoF Launcher's: the Jedi of Freedom board's graphite ground and
//! cool grey text, the clan logo's green for what is chosen and the one main action.
//! Its game pages: the game's logo standing in a light of its own, the clan's J o F
//! at its side, shafts of the clan's green crossing the window on the J o F's
//! diagonal. Corners are cut on that same diagonal instead of rounded.

use crate::paint::{Stage, glow, left_fade, mix, radial, radial_flat, stand, vertical_gradient, with_alpha};
use eframe::egui::{Color32, Mesh, Painter, Pos2, Rect, Vec2};

/// The ground: graphite, a breath cooler than the board's `#141414`.
pub const SPACE: Color32 = Color32::from_rgb(0x0D, 0x0F, 0x11);
/// Cards and panels (the board's boxes, `#1e2022`, a step down for the darker ground).
pub const RAISED: Color32 = Color32::from_rgb(0x16, 0x19, 0x1C);
/// The glass of what is chosen or under the pointer.
pub const RAISED_LIT: Color32 = Color32::from_rgb(0x20, 0x25, 0x29);
/// Line-work: the board's cool text grey, so lines stay neutral and green stays the choice.
pub const HOLO: Color32 = Color32::from_rgb(0xAF, 0xC2, 0xD5);
/// The choice and the main action: the logo's green (the names stay SJK's).
pub const GOLD: Color32 = Color32::from_rgb(0x2F, 0xD0, 0x45);
pub const GOLD_BRIGHT: Color32 = Color32::from_rgb(0x7C, 0xF0, 0x8A);
pub const TEXT: Color32 = Color32::from_rgb(0xE6, 0xED, 0xF3);
pub const MUTED: Color32 = Color32::from_rgb(0xA3, 0xB1, 0xBF);
pub const EMBER: Color32 = Color32::from_rgb(0xFF, 0x6B, 0x4A);
/// Text fields' wells, under the ground.
pub const FIELD: Color32 = Color32::from_rgb(0x07, 0x08, 0x0A);
/// SJK chat's messages: the look's light text (SJK's chat gold reads as noise here).
pub const CHAT_TEXT: Color32 = TEXT;
/// The game's name on its page: white, the green kept for the emblem and the action.
pub const TITLE: Color32 = TEXT;

/// No lamp over the game's name: the emblem's light is the page's one bright thing.
pub const LAMP: bool = false;
/// The chosen tab is a green plate, its words dark.
pub const TAB_FILLED: bool = true;
/// Cut corners: one straight piece each.
pub const CORNER_STEPS: usize = 1;
/// egui's own controls (buttons, fields, menus): nearly square.
pub const CONTROL_RADIUS: u8 = 2;

/// A shape's four corners (top left, top right, bottom right, bottom left) for a
/// radius: the top left and the bottom right cut on the logo's diagonal, the other
/// two square.
pub fn corners(radius: f32) -> [f32; 4] {
    let cut = radius * 1.5;
    [cut, 0.0, cut, 0.0]
}

/// A shaft of light on the logo's diagonal (rising to the right) through `centre`,
/// `width` across, lit in its middle and gone by `reach` either way along it.
fn shaft(mesh: &mut Mesh, centre: Pos2, width: f32, reach: f32, colour: Color32) {
    let along = Vec2::new(1.0, -1.0).normalized();
    let across = Vec2::new(1.0, 1.0).normalized() * width / 2.0;
    let base = mesh.vertices.len() as u32;
    for (step, lit) in [(-1.0, false), (0.0, true), (1.0, false)] {
        let at = centre + along * reach * step;
        let colour = if lit { colour } else { Color32::TRANSPARENT };
        mesh.colored_vertex(at - across, colour);
        mesh.colored_vertex(at + across, colour);
    }
    for piece in 0..2u32 {
        let a = base + piece * 2;
        mesh.add_triangle(a, a + 1, a + 3);
        mesh.add_triangle(a, a + 3, a + 2);
    }
}

/// The ground: graphite, lifted a little at the top. On a game's page (with its
/// `stage`) the game's logo stands at the right, left of `beside` (the width a side
/// panel takes there), in its own light (the clan's green unless the game brings
/// one), green shafts crossing the window. Other pages keep the shafts alone, far in
/// their top right corner.
pub fn backdrop(painter: &Painter, rect: Rect, stage: Option<Stage>, beside: f32) {
    painter.rect_filled(rect, 0.0, SPACE);
    let scale = rect.height() / 800.0;
    vertical_gradient(painter, Rect::from_min_max(rect.left_top(), Pos2::new(rect.right(), rect.top() + 300.0 * scale)), RAISED, SPACE);
    let reach = rect.width().max(rect.height());
    let Some(stage) = stage else {
        let corner = Pos2::new(rect.right() - 40.0 * scale, rect.top() + 20.0 * scale);
        let mut shafts = Mesh::default();
        for (offset, width, strength) in [(-170.0, 46.0, 0.045), (-60.0, 120.0, 0.05), (90.0, 30.0, 0.04)] {
            shaft(&mut shafts, corner + Vec2::new(offset * scale, 0.0), width * scale, reach * 0.55, glow(GOLD, strength));
        }
        painter.add(shafts);
        radial(painter, corner, 460.0 * scale, &[(0.0, with_alpha(GOLD, 22)), (1.0, Color32::TRANSPARENT)]);
        return;
    };
    let light = stage.light.unwrap_or(GOLD);
    let light_bright = stage.light.map_or(GOLD_BRIGHT, |light| mix(light, Color32::WHITE, 0.35));
    // Where the emblem stands.
    let full = 400.0 * scale;
    let size = if beside > 0.0 { full.min((rect.width() - beside) * 0.36) } else { full };
    let gap = if beside > 0.0 { 30.0 * scale } else { 84.0 * scale };
    let at = Pos2::new(rect.right() - beside - gap - size, rect.top() + 118.0 * scale + (full - size) / 2.0);
    let emblem_rect = Rect::from_min_size(at, Vec2::splat(size));
    let centre = emblem_rect.center();
    // Shafts of the clan's green, on its logo's diagonal.
    let mut shafts = Mesh::default();
    for (offset, width, strength) in [(-1.25, 0.16, 0.06), (-0.62, 0.42, 0.07), (0.1, 0.1, 0.09), (0.66, 0.3, 0.055), (1.3, 0.08, 0.05)] {
        shaft(&mut shafts, centre + Vec2::new(offset * size, 0.0), width * size, reach * 0.8, glow(GOLD, strength));
    }
    painter.add(shafts);
    // Its own light behind it, and that light pooled on the ground under it.
    radial(painter, centre, size * 0.95, &[(0.0, glow(light, 0.30)), (0.45, glow(light, 0.11)), (1.0, Color32::TRANSPARENT)]);
    let ground = Pos2::new(centre.x, emblem_rect.bottom() + size * 0.07);
    radial_flat(painter, ground, size * 0.8, 0.1, &[(0.0, glow(light_bright, 0.26)), (0.4, glow(light, 0.11)), (1.0, Color32::TRANSPARENT)]);
    // The window's foot settles into the ground, under the dock.
    let foot = Rect::from_min_max(Pos2::new(rect.left(), rect.bottom() - 250.0 * scale), rect.right_bottom());
    vertical_gradient(painter, foot, with_alpha(SPACE, 0), glow(SPACE, 0.92));
    // The page's fade behind its words.
    left_fade(painter, rect, SPACE, 0.7, 0.52);
    stand(painter, emblem_rect, stage, Color32::WHITE, SPACE, with_alpha(HOLO, 130));
}
