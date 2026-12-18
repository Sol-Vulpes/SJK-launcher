//! Painting helpers the looks and the theme share: colours at a strength, gradients
//! and round lights. All still: none asks for a frame.

use eframe::egui::{Color32, Mesh, Painter, Pos2, Rect, Stroke, TextureHandle, Vec2};

/// What stands on a game's page: the game's logo, the clan's mark at its side (every
/// game of the JoF Launcher, and the clan's own client anywhere), and the colour of
/// the game's own light, for a look that lights the logo.
#[derive(Clone, Copy)]
pub struct Stage<'a> {
    pub emblem: Option<&'a TextureHandle>,
    pub mark: Option<&'a TextureHandle>,
    pub light: Option<Color32>,
    /// How much of its box the logo takes: a round badge reads larger than a
    /// starburst of the same width, so it gets less.
    pub scale: f32,
}

/// A game's logo in `rect`, and the clan's mark at its lower right: a small disc of
/// the ground with a hairline ring, the mark inside.
pub fn stand(painter: &Painter, rect: Rect, stage: Stage, tint: Color32, ground: Color32, line: Color32) {
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    if let Some(emblem) = stage.emblem {
        painter.image(emblem.id(), Rect::from_center_size(rect.center(), rect.size() * stage.scale), uv, tint);
    }
    if let Some(mark) = stage.mark {
        let size = rect.width() * 0.3;
        let centre = rect.center() + Vec2::splat(rect.width() * (0.3 * stage.scale + 0.07));
        radial(painter, centre, size * 0.85, &[(0.0, glow(ground, 0.7)), (0.6, glow(ground, 0.45)), (1.0, with_alpha(ground, 0))]);
        painter.circle(centre, size / 2.0, glow(ground, 0.96), Stroke::new(1.5, line));
        painter.image(mark.id(), Rect::from_center_size(centre, Vec2::splat(size * 0.66)), uv, Color32::WHITE);
    }
}

pub fn with_alpha(colour: Color32, alpha: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(colour.r(), colour.g(), colour.b(), alpha)
}

/// `colour` at a strength from 0 to 1.
pub fn glow(colour: Color32, strength: f32) -> Color32 {
    with_alpha(colour, (strength.clamp(0.0, 1.0) * 255.0) as u8)
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let channel = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t.clamp(0.0, 1.0)).round() as u8;
    Color32::from_rgb(channel(a.r(), b.r()), channel(a.g(), b.g()), channel(a.b(), b.b()))
}

fn quad(painter: &Painter, corners: [(Pos2, Color32); 4]) {
    let mut mesh = Mesh::default();
    for (at, colour) in corners {
        mesh.colored_vertex(at, colour);
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(mesh);
}

pub fn vertical_gradient(painter: &Painter, rect: Rect, top: Color32, bottom: Color32) {
    quad(painter, [(rect.left_top(), top), (rect.right_top(), top), (rect.right_bottom(), bottom), (rect.left_bottom(), bottom)]);
}

pub fn horizontal_gradient(painter: &Painter, rect: Rect, left: Color32, right: Color32) {
    quad(painter, [(rect.left_top(), left), (rect.right_top(), right), (rect.right_bottom(), right), (rect.left_bottom(), left)]);
}

/// A round light: rings from `stops` (share of `radius`, colour), each blending into
/// the next, the last clear. `flat` squashes it (1 is a circle, 0.25 a pool on a floor).
pub fn radial_flat(painter: &Painter, centre: Pos2, radius: f32, flat: f32, stops: &[(f32, Color32)]) {
    const SIDES: u32 = 72;
    let mut mesh = Mesh::default();
    for &(share, colour) in stops {
        for side in 0..SIDES {
            let angle = side as f32 / SIDES as f32 * std::f32::consts::TAU;
            let at = if share == 0.0 { centre } else { centre + Vec2::new(angle.cos(), angle.sin() * flat) * radius * share };
            mesh.colored_vertex(at, colour);
        }
    }
    for ring in 0..stops.len() as u32 - 1 {
        for side in 0..SIDES {
            let (a, b) = (ring * SIDES + side, ring * SIDES + (side + 1) % SIDES);
            mesh.add_triangle(a, b, b + SIDES);
            mesh.add_triangle(a, b + SIDES, a + SIDES);
        }
    }
    painter.add(mesh);
}

pub fn radial(painter: &Painter, centre: Pos2, radius: f32, stops: &[(f32, Color32)]) {
    radial_flat(painter, centre, radius, 1.0, stops);
}

/// The fixed fade behind a page's text column: the ground, strongest at the window's
/// left edge and gone by `reach` of its width, so words read over whatever the
/// backdrop draws there. It belongs to the page, not to what the page shows.
pub fn left_fade(painter: &Painter, rect: Rect, ground: Color32, strength: f32, reach: f32) {
    let solid = Rect::from_min_max(rect.left_top(), Pos2::new(rect.left() + rect.width() * reach * 0.5, rect.bottom()));
    let fading = Rect::from_min_max(solid.right_top(), Pos2::new(rect.left() + rect.width() * reach, rect.bottom()));
    painter.rect_filled(solid, 0.0, glow(ground, strength));
    horizontal_gradient(painter, fading, glow(ground, strength), with_alpha(ground, 0));
}
