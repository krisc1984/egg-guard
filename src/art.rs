//! The art: a sand arena, a nest of eggs, a small green dino and the monsters
//! that want the eggs. Everything is drawn from shapes at the size the screen
//! gives, so it stays sharp from 640×480 up.

use crate::gfx::{self, Color};
use crate::logic::{Game, Kind, Monster, State, V2};
use raylib_sys as rl;

const GROUND: u32 = 0xF3E0B4;
const ARENA: u32 = 0xFBF2DA;
const RIM: u32 = 0xE0C795;
const GRASS: u32 = 0x8FBE63;
const NEST_DARK: u32 = 0x7E4E24;
const NEST: u32 = 0xA9743C;
const NEST_LIGHT: u32 = 0xC28E52;
const EGG: u32 = 0xFFFCF0;
const EGG_SHADE: u32 = 0xE9DCC0;
const EGG_SPOT: u32 = 0xD9C7A2;
const DINO: u32 = 0x53A653;
const DINO_DARK: u32 = 0x3C7F3F;
const BELLY: u32 = 0xCDE8A4;
const SPIKE: u32 = 0xF2AE4B;
const EYE: u32 = 0x2B2B2B;
const HEART: u32 = 0xE4572E;
const HEART_EMPTY: u32 = 0xC9B79A;
const ROAR_COLOR: u32 = 0xFFC94D;

fn monster_color(kind: Kind) -> Color {
    match kind {
        Kind::Runner => gfx::rgb(0xE4572E),
        Kind::Wobbler => gfx::rgb(0x8B5CF6),
        Kind::Heavy => gfx::rgb(0x5C7080),
    }
}

/// The sand, the arena's edge and a few tufts of grass.
pub fn arena(cx: f32, cy: f32, r: f32) {
    unsafe { rl::ClearBackground(gfx::rgb(GROUND)) };
    gfx::circle(cx, cy, r * 1.02, gfx::rgb(RIM));
    gfx::circle(cx, cy, r, gfx::rgb(ARENA));
    for (index, angle) in [0.35f32, 1.2, 2.05, 2.9, 3.7, 4.6, 5.4, 6.0].iter().enumerate() {
        let tuft_r = r * if index % 2 == 0 { 0.93 } else { 0.98 };
        let x = cx + angle.cos() * tuft_r;
        let y = cy + angle.sin() * tuft_r;
        let size = r * 0.035;
        let color = gfx::rgb(GRASS);
        gfx::triangle(gfx::v2(x, y), gfx::v2(x - size * 0.6, y + size), gfx::v2(x + size * 0.6, y + size), color);
        gfx::triangle(
            gfx::v2(x - size * 0.9, y + size * 0.2),
            gfx::v2(x - size * 1.4, y + size * 1.1),
            gfx::v2(x - size * 0.3, y + size),
            color,
        );
    }
    // Faint rings set the distance the monsters walk in from.
    gfx::circle_ring(cx, cy, r * 0.62, r * 0.004, gfx::rgba(0xD8BE8C, 90));
    gfx::circle_ring(cx, cy, r * 0.86, r * 0.004, gfx::rgba(0xD8BE8C, 70));
}

/// A line with round ends, so limbs and bodies read as one soft shape.
fn capsule(a: rl::Vector2, b: rl::Vector2, thickness: f32, color: Color) {
    gfx::line(a, b, thickness, color);
    gfx::circle(a.x, a.y, thickness / 2.0, color);
    gfx::circle(b.x, b.y, thickness / 2.0, color);
}

/// The nest in the middle, with one egg for each egg the player still has.
pub fn nest(cx: f32, cy: f32, r: f32, eggs: i32, shield: f32) {
    let size = r * 0.19;
    if shield > 0.0 {
        let pulse = 0.35 + 0.25 * (shield * 12.0).sin().abs();
        gfx::circle_ring(cx, cy, size * 1.14, r * 0.014, gfx::rgba(0x8ED6FF, (150.0 * pulse) as u8));
    }
    // Twigs: a few strokes under the bowl so it reads as a nest, not a cake.
    for (index, angle) in [0.4f32, 1.5, 2.6, 3.9, 5.1].iter().enumerate() {
        let w = size * (0.95 + index as f32 * 0.02);
        let a = gfx::v2(cx + angle.cos() * w, cy + angle.sin() * w * 0.72);
        let b = gfx::v2(cx - angle.cos() * w, cy - angle.sin() * w * 0.72 + size * 0.1);
        gfx::line(a, b, r * 0.012, gfx::rgb(NEST_DARK));
    }
    gfx::ellipse(cx, cy + size * 0.1, size, size * 0.74, gfx::rgb(NEST_DARK));
    gfx::ellipse(cx, cy, size * 0.95, size * 0.68, gfx::rgb(NEST));
    gfx::ellipse(cx, cy - size * 0.05, size * 0.8, size * 0.52, gfx::rgb(NEST_LIGHT));

    let spots: [(f32, f32); 3] = [(-0.38, -0.04), (0.36, -0.1), (0.0, 0.2)];
    for (index, (dx, dy)) in spots.iter().enumerate() {
        if index as i32 >= eggs {
            continue;
        }
        let x = cx + size * dx;
        let y = cy + size * dy;
        let egg = size * 0.46;
        gfx::ellipse(x, y + egg * 0.14, egg * 0.8, egg * 0.62, gfx::rgb(EGG_SHADE));
        gfx::ellipse(x, y, egg * 0.74, egg * 0.6, gfx::rgb(EGG));
        gfx::circle(x - egg * 0.26, y - egg * 0.12, egg * 0.13, gfx::rgb(EGG_SPOT));
        gfx::circle(x + egg * 0.2, y + egg * 0.18, egg * 0.11, gfx::rgb(EGG_SPOT));
        gfx::circle(x + egg * 0.06, y - egg * 0.3, egg * 0.08, gfx::rgb(EGG_SPOT));
    }
}

/// The dino, facing where the D-pad last pointed.
pub fn dino(cx: f32, cy: f32, game: &Game) {
    let r = game.r;
    let radius = r * 0.085;
    let pos = game.player.pos;
    let facing = if game.player.facing.len() > 0.01 { game.player.facing.unit() } else { V2::new(0.0, 1.0) };
    let side = facing.left();
    let at = |along: f32, across: f32| {
        gfx::v2(cx + pos.x + facing.x * along + side.x * across, cy + pos.y + facing.y * along + side.y * across)
    };

    if game.player.dash > 0.0 {
        for step in 1..4 {
            let trail = at(-radius * (0.9 + step as f32 * 0.55), 0.0);
            gfx::circle(trail.x, trail.y, radius * (0.72 - step as f32 * 0.14), gfx::rgba(0xCDE8A4, 110 - step * 26));
        }
    }

    // Shadow, laid down first so everything else sits on the sand.
    let shadow = at(0.0, 0.0);
    gfx::ellipse(shadow.x, shadow.y + radius * 0.55, radius * 1.05, radius * 0.42, gfx::rgba(0x000000, 34));

    // Tail: two segments, thick at the body and thin at the tip.
    capsule(at(-radius * 1.55, 0.0), at(-radius * 0.85, 0.0), radius * 0.34, gfx::rgb(DINO_DARK));
    capsule(at(-radius * 2.0, radius * 0.06), at(-radius * 1.35, 0.0), radius * 0.18, gfx::rgb(DINO_DARK));

    // Body: an egg along the facing direction, with a lighter belly.
    capsule(at(-radius * 0.6, 0.0), at(radius * 0.5, 0.0), radius * 1.62, gfx::rgb(DINO));
    capsule(at(-radius * 0.42, -radius * 0.34), at(radius * 0.42, -radius * 0.34), radius * 0.86, gfx::rgb(BELLY));

    // Feet, peeking out from under the body.
    for across in [-radius * 0.98, radius * 0.98] {
        let foot = at(radius * 0.24, across);
        gfx::ellipse(foot.x, foot.y, radius * 0.28, radius * 0.22, gfx::rgb(DINO_DARK));
    }

    // Spikes along her back, on the side away from the belly.
    for (index, along) in [-0.42f32, -0.06, 0.3].iter().enumerate() {
        let base = radius * (0.4 - index as f32 * 0.04);
        let height = radius * (0.55 - index as f32 * 0.09);
        let root = at(radius * along, radius * 0.66);
        gfx::triangle(
            gfx::v2(root.x + side.x * base, root.y + side.y * base),
            gfx::v2(root.x - side.x * base, root.y - side.y * base),
            gfx::v2(root.x + side.x * (base + height), root.y + side.y * (base + height)),
            gfx::rgb(SPIKE),
        );
    }

    // Head, snout and eyes.
    let head = at(radius * 1.0, 0.0);
    gfx::circle(head.x, head.y, radius * 0.72, gfx::rgb(DINO));
    let snout = at(radius * 1.5, -radius * 0.2);
    gfx::circle(snout.x, snout.y, radius * 0.34, gfx::rgb(DINO));
    gfx::circle(snout.x, snout.y, radius * 0.2, gfx::rgb(DINO_DARK));
    for across in [-radius * 0.42, radius * 0.4] {
        let eye = at(radius * 1.12, across);
        gfx::circle(eye.x, eye.y, radius * 0.24, gfx::rgb(0xFFFFFF));
        let pupil = at(radius * 1.2, across * 1.06);
        gfx::circle(pupil.x, pupil.y, radius * 0.12, gfx::rgb(EYE));
    }
}

pub fn monster(cx: f32, cy: f32, r: f32, monster: &Monster) {
    let pos = monster.pos;
    let radius = monster.radius;
    let body = monster_color(monster.kind);
    let dark = Color { r: (body.r as f32 * 0.72) as u8, g: (body.g as f32 * 0.72) as u8, b: (body.b as f32 * 0.72) as u8, a: 255 };
    let x = cx + pos.x;
    let y = cy + pos.y;
    let flash = monster.hurt > 0.0;

    gfx::ellipse(x, y + radius * 0.8, radius * 0.9, radius * 0.3, gfx::rgba(0x000000, 26));
    gfx::circle(x, y, radius, if flash { gfx::rgb(0xFFFFFF) } else { body });
    gfx::circle_ring(x, y, radius, r * 0.006, if flash { gfx::rgb(0xFFFFFF) } else { dark });

    if monster.kind == Kind::Heavy {
        gfx::circle_ring(x, y, radius * 0.72, radius * 0.14, gfx::rgba(0x1F2933, 120));
    }

    // Horns.
    gfx::triangle(
        gfx::v2(x - radius * 0.45, y - radius * 0.7),
        gfx::v2(x - radius * 0.78, y - radius * 1.18),
        gfx::v2(x - radius * 0.12, y - radius * 0.82),
        gfx::rgb(0xFFF3D6),
    );
    gfx::triangle(
        gfx::v2(x + radius * 0.45, y - radius * 0.7),
        gfx::v2(x + radius * 0.78, y - radius * 1.18),
        gfx::v2(x + radius * 0.12, y - radius * 0.82),
        gfx::rgb(0xFFF3D6),
    );

    // Eyes looking at the nest.
    let look = V2::new(-pos.x, -pos.y).unit();
    for across in [-0.3f32, 0.3] {
        let ex = x + radius * across;
        let ey = y - radius * 0.18;
        gfx::circle(ex, ey, radius * 0.24, gfx::rgb(0xFFFFFF));
        gfx::circle(ex + look.x * radius * 0.09, ey + look.y * radius * 0.09, radius * 0.12, gfx::rgb(EYE));
    }
    // A grin.
    gfx::line(
        gfx::v2(x - radius * 0.3, y + radius * 0.42),
        gfx::v2(x + radius * 0.3, y + radius * 0.42),
        radius * 0.12,
        gfx::rgb(0x2B2B2B),
    );
}

/// The roar spreading out from the dino.
pub fn roar(cx: f32, cy: f32, game: &Game) {
    if game.ring >= 1.0 {
        return;
    }
    let progress = game.ring;
    let radius = game.r * (0.1 + progress * 0.55);
    let alpha = (1.0 - progress).powf(1.4);
    gfx::circle_ring(
        cx + game.ring_pos.x,
        cy + game.ring_pos.y,
        radius,
        game.r * 0.035 * (1.0 - progress * 0.5),
        gfx::rgba(ROAR_COLOR, (210.0 * alpha) as u8),
    );
    gfx::circle_ring(
        cx + game.ring_pos.x,
        cy + game.ring_pos.y,
        radius * 0.82,
        game.r * 0.012,
        gfx::rgba(0xFFFFFF, (140.0 * alpha) as u8),
    );
}

pub fn pops(cx: f32, cy: f32, game: &Game, r: f32) {
    for pop in &game.pops {
        let alpha = (pop.life / pop.total).clamp(0.0, 1.0);
        let color = match pop.color {
            0 => gfx::rgb(0xE4572E),
            1 => gfx::rgb(0x8B5CF6),
            _ => gfx::rgb(0x5C7080),
        };
        gfx::circle(cx + pop.pos.x, cy + pop.pos.y, r * 0.014 * (0.4 + alpha), gfx::faded(color, alpha));
    }
}

/// One egg-shaped heart for each egg left, then a cracked one for each lost.
pub fn hearts(right: f32, y: f32, size: f32, eggs: i32, total: i32) {
    for index in 0..total {
        let filled = index < eggs;
        let x = right - (total - 1 - index) as f32 * size * 1.35;
        let color = if filled { gfx::rgb(HEART) } else { gfx::rgb(HEART_EMPTY) };
        let edge = Color { r: (color.r as f32 * 0.75) as u8, g: (color.g as f32 * 0.75) as u8, b: (color.b as f32 * 0.75) as u8, a: 255 };
        gfx::circle(x - size * 0.24, y - size * 0.1, size * 0.4, color);
        gfx::circle(x + size * 0.24, y - size * 0.1, size * 0.4, color);
        gfx::triangle(
            gfx::v2(x - size * 0.62, y - size * 0.02),
            gfx::v2(x + size * 0.62, y - size * 0.02),
            gfx::v2(x, y + size * 0.86),
            color,
        );
        if !filled {
            gfx::circle_ring(x, y + size * 0.12, size * 0.62, size * 0.08, gfx::rgba(0x000000, 40));
            gfx::line(gfx::v2(x, y - size * 0.1), gfx::v2(x + size * 0.12, y + size * 0.3), size * 0.07, edge);
        }
    }
}

/// A dim layer behind the pause and result panels.
pub fn veil(alpha: f32) {
    let (w, h) = unsafe { (rl::GetScreenWidth() as f32, rl::GetScreenHeight() as f32) };
    gfx::rect(0.0, 0.0, w, h, gfx::rgba(0x1B1B1B, (alpha * 255.0) as u8));
}

/// The arena's monsters, drawn before the dino so she stays on top.
pub fn draw_game(cx: f32, cy: f32, game: &Game) {
    arena(cx, cy, game.r);
    nest(cx, cy, game.r, game.eggs, if game.state == State::Playing { game.shield } else { 0.0 });
    for each in &game.monsters {
        monster(cx, cy, game.r, each);
    }
    roar(cx, cy, game);
    dino(cx, cy, game);
    pops(cx, cy, game, game.r);
    if game.hurt_flash > 0.0 {
        let (w, h) = unsafe { (rl::GetScreenWidth() as f32, rl::GetScreenHeight() as f32) };
        gfx::rect(0.0, 0.0, w, h, gfx::rgba(0xE4572E, (90.0 * game.hurt_flash) as u8));
    }
}
