//! The sun look, the SJK Launcher's: the SJK UI's Solar theme (SJK's `docs/sjk-ui.md`,
//! "Colours"), the game's default since 17/11/2026. An ember-brown ground, amber
//! line-work, sun gold for what is chosen and the one main action, a warm white for
//! text. Its game pages: a sun rising behind the emblem over a floor running to a gold
//! horizon. Round corners.

use crate::paint::{Stage, glow, left_fade, mix, radial, stand, vertical_gradient, with_alpha};
use eframe::egui::{Color32, Mesh, Painter, Pos2, Rect, Stroke, Vec2};

pub const SPACE: Color32 = Color32::from_rgb(0x14, 0x0B, 0x06);
/// The Solar theme's glass: cards and panels.
pub const RAISED: Color32 = Color32::from_rgb(0x1F, 0x12, 0x0A);
/// The glass of what is chosen or under the pointer.
pub const RAISED_LIT: Color32 = Color32::from_rgb(0x2E, 0x1B, 0x0F);
/// The sky just over the horizon, warmed by the sun.
const SKY: Color32 = Color32::from_rgb(0x3D, 0x1A, 0x0B);
/// Line-work, in amber (the theme's `holo` token keeps its name).
pub const HOLO: Color32 = Color32::from_rgb(0xFF, 0xA9, 0x78);
pub const GOLD: Color32 = Color32::from_rgb(0xFF, 0xC8, 0x3D);
pub const GOLD_BRIGHT: Color32 = Color32::from_rgb(0xFF, 0xE3, 0x8F);
pub const TEXT: Color32 = Color32::from_rgb(0xFC, 0xEF, 0xE2);
pub const MUTED: Color32 = Color32::from_rgb(0xD6, 0xBF, 0xAA);
pub const EMBER: Color32 = Color32::from_rgb(0xFF, 0x5C, 0x3D);
/// Text fields' wells, under the ground.
pub const FIELD: Color32 = Color32::from_rgb(0x0C, 0x06, 0x03);
/// SJK chat's messages: the game's chat gold (`sjk_chat_look::GOLD` in SJK).
pub const CHAT_TEXT: Color32 = Color32::from_rgb(0xF5, 0xC7, 0x56);
/// The game's name on its page.
pub const TITLE: Color32 = GOLD_BRIGHT;

/// A lamp hangs over the game's name.
pub const LAMP: bool = true;
/// The chosen tab stands on a lit band (a wash), its words gold.
pub const TAB_FILLED: bool = false;
/// Round corners: an arc in this many pieces.
pub const CORNER_STEPS: usize = 6;
/// egui's own controls (buttons, fields, menus).
pub const CONTROL_RADIUS: u8 = 6;

/// A shape's four corners (top left, top right, bottom right, bottom left) for a
/// radius: all round.
pub fn corners(radius: f32) -> [f32; 4] {
    [radius; 4]
}

/// Where the horizon sits in a window of this rect.
fn horizon(rect: Rect) -> f32 {
    rect.top() + rect.height() * 0.59
}

/// The sun: a soft glow of gold turning ember as it spreads, long faint rays, and
/// (with `horizon`) its light pooling on the horizon under it. Still: it asks for no
/// frames.
fn sun(painter: &Painter, centre: Pos2, size: f32, horizon: Option<f32>) {
    // Rays first, the glow over their roots.
    let rays = 28;
    let mut mesh = Mesh::default();
    for ray in 0..rays {
        let angle = ray as f32 / rays as f32 * std::f32::consts::TAU + 0.06;
        let length = size * if ray % 2 == 0 { 2.3 } else { 1.55 };
        let width = 0.045;
        let base = mesh.vertices.len() as u32;
        mesh.colored_vertex(centre, glow(GOLD, 0.10));
        let (left, right) = (angle - width, angle + width);
        mesh.colored_vertex(centre + Vec2::new(left.cos(), left.sin()) * length, Color32::TRANSPARENT);
        mesh.colored_vertex(centre + Vec2::new(right.cos(), right.sin()) * length, Color32::TRANSPARENT);
        mesh.add_triangle(base, base + 1, base + 2);
    }
    painter.add(mesh);
    radial(
        painter,
        centre,
        size * 1.5,
        &[(0.0, glow(GOLD_BRIGHT, 0.34)), (0.22, glow(GOLD, 0.26)), (0.5, glow(EMBER, 0.12)), (1.0, Color32::TRANSPARENT)],
    );
    if let Some(horizon) = horizon {
        // Its light on the horizon: a wide flat pool, brightest under it.
        let mut pool = Mesh::default();
        let half = size * 2.2;
        for (across, lit) in [(-1.0, 0.0), (-0.4, 0.55), (0.0, 1.0), (0.4, 0.55), (1.0, 0.0)] {
            let x = centre.x + across * half;
            pool.colored_vertex(Pos2::new(x, horizon - size * 0.35), Color32::TRANSPARENT);
            pool.colored_vertex(Pos2::new(x, horizon), glow(GOLD, 0.30 * lit));
            pool.colored_vertex(Pos2::new(x, horizon + size * 0.28), Color32::TRANSPARENT);
        }
        for column in 0..4u32 {
            for lane in 0..2u32 {
                let a = column * 3 + lane;
                pool.add_triangle(a, a + 3, a + 4);
                pool.add_triangle(a, a + 4, a + 1);
            }
        }
        painter.add(pool);
    }
}

/// The ground: sky warming towards the horizon, then (on a game's page, with its
/// `stage`) a grid of line-work running away from the viewer and the game's logo floating over it, a sun
/// rising behind it, left of `beside` (the width a side panel takes at the right;
/// smaller when that leaves little room). Other pages keep a quieter sky, the sun's
/// glow low in its top right corner and the floor's last lines far below.
pub fn backdrop(painter: &Painter, rect: Rect, stage: Option<Stage>, beside: f32) {
    painter.rect_filled(rect, 0.0, SPACE);
    let scale = rect.height() / 800.0;
    let Some(stage) = stage else {
        vertical_gradient(painter, Rect::from_min_max(rect.left_top(), Pos2::new(rect.right(), rect.top() + 260.0 * scale)), RAISED, SPACE);
        radial(
            painter,
            Pos2::new(rect.right() - 60.0 * scale, rect.top() - 40.0 * scale),
            520.0 * scale,
            &[(0.0, with_alpha(GOLD, 34)), (0.4, with_alpha(EMBER, 16)), (1.0, Color32::TRANSPARENT)],
        );
        return;
    };
    let horizon = horizon(rect);
    vertical_gradient(painter, Rect::from_min_max(rect.left_top(), Pos2::new(rect.right(), horizon)), SPACE, SKY);
    // Where the emblem stands, and the sun behind it.
    let full = 420.0 * scale;
    let size = if beside > 0.0 { full.min((rect.width() - beside) * 0.36) } else { full };
    let gap = if beside > 0.0 { 24.0 * scale } else { 70.0 * scale };
    let at = Pos2::new(rect.right() - beside - gap - size, rect.top() + 96.0 * scale + (full - size) / 2.0);
    let emblem_rect = Rect::from_min_size(at, Vec2::splat(size));
    sun(painter, emblem_rect.center(), size * 0.62, Some(horizon));
    let depth = rect.bottom() - horizon;
    let centre = rect.center().x;
    // Rows: close together far away, wider as they come near.
    let rows = 14;
    for row in 1..=rows {
        let t = row as f32 / rows as f32;
        let y = horizon + depth * t.powf(1.9);
        painter.line_segment([Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)], Stroke::new(1.0, with_alpha(HOLO, (26.0 + 50.0 * t) as u8)));
    }
    // Columns converge towards a vanishing point well above the horizon.
    let spacing = 92.0 * scale;
    for column in -30..=30 {
        let far = Pos2::new(centre + column as f32 * spacing * 0.32, horizon);
        let near = Pos2::new(centre + column as f32 * spacing * 1.7, rect.bottom());
        painter.line_segment([far, near], Stroke::new(1.0, with_alpha(HOLO, 45)));
    }
    let line = 1.5 * scale.max(1.0);
    // The horizon in gold, white-hot under the sun, glowing a little either side.
    let sun_x = emblem_rect.center().x;
    let mut mesh = Mesh::default();
    let steps = 48;
    for step in 0..=steps {
        let x = rect.left() + rect.width() * step as f32 / steps as f32;
        let near = (1.0 - ((x - sun_x).abs() / (size * 2.4)).clamp(0.0, 1.0)).powi(2);
        let core = mix(HOLO, GOLD_BRIGHT, near);
        mesh.colored_vertex(Pos2::new(x, horizon - line - 4.0 * near), Color32::TRANSPARENT);
        mesh.colored_vertex(Pos2::new(x, horizon - line / 2.0), with_alpha(core, (150.0 + 105.0 * near) as u8));
        mesh.colored_vertex(Pos2::new(x, horizon + line / 2.0), with_alpha(core, (150.0 + 105.0 * near) as u8));
        mesh.colored_vertex(Pos2::new(x, horizon + line + 4.0 * near), Color32::TRANSPARENT);
    }
    for step in 0..steps as u32 {
        for lane in 0..3u32 {
            let a = step * 4 + lane;
            mesh.add_triangle(a, a + 4, a + 5);
            mesh.add_triangle(a, a + 5, a + 1);
        }
    }
    painter.add(mesh);
    // The floor fades into the ground towards the viewer, under the dock.
    let fade = Rect::from_min_max(Pos2::new(rect.left(), horizon + 1.0), rect.right_bottom());
    let mid = fade.top() + fade.height() * 0.8;
    vertical_gradient(painter, Rect::from_min_max(fade.left_top(), Pos2::new(fade.right(), mid)), with_alpha(SPACE, 0), SPACE);
    painter.rect_filled(Rect::from_min_max(Pos2::new(fade.left(), mid), fade.right_bottom()), 0.0, SPACE);
    // The page's fade behind its words, from under the game's name down: the floor's
    // lines and the horizon stay out of what's new.
    let words = Rect::from_min_max(Pos2::new(rect.left(), horizon - 150.0 * scale), rect.right_bottom());
    let soft = Rect::from_min_max(Pos2::new(rect.left(), words.top() - 110.0 * scale), Pos2::new(rect.left() + rect.width() * 0.6, words.top()));
    let mut rise = Mesh::default();
    // Its top edge: clear, the fade's own strength under it, so it has no line.
    for (x, strength) in [(soft.left(), 0.8), (soft.left() + soft.width() * 0.5, 0.8), (soft.right(), 0.0)] {
        rise.colored_vertex(Pos2::new(x, soft.top()), with_alpha(SPACE, 0));
        rise.colored_vertex(Pos2::new(x, soft.bottom()), glow(SPACE, strength));
    }
    for column in 0..2u32 {
        let a = column * 2;
        rise.add_triangle(a, a + 2, a + 3);
        rise.add_triangle(a, a + 3, a + 1);
    }
    painter.add(rise);
    left_fade(painter, words, SPACE, 0.8, 0.6);
    // The sun is this look's light, whatever the game's own.
    let _ = stage.light;
    stand(painter, emblem_rect, stage, Color32::from_white_alpha(235), SPACE, with_alpha(HOLO, 150));
}
