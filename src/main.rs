//! 护蛋小恐龙 · Egg Guard: a small dino walks around her nest and charges the
//! little monsters that come for the eggs. D-pad walks, A charges, B roars.

mod art;
mod audio;
mod gfx;
mod logic;
mod text;

use gizlet_device_input::{Button, Input};
use gfx::Face;
use logic::{Game, Input as Pad, Kind, Monster, State, V2, HEARTS};
use raylib_sys as rl;
use std::ffi::CString;
use std::path::PathBuf;
use std::time::Instant;

const FLAG_VSYNC_HINT: u32 = 0x0000_0040;
const FLAG_WINDOW_RESIZABLE: u32 = 0x0000_0004;
const FLAG_MSAA_4X_HINT: u32 = 0x0000_0020;

/// Where the game keeps its own files: beside the executable, as the Launchers
/// and Gizlet OS expect, so a package runs from any folder. In a browser the
/// page keeps them, in the wasm filesystem `web/saves.js` mirrors.
pub fn exe_dir() -> Option<PathBuf> {
    std::env::current_exe().ok().and_then(|path| path.parent().map(|dir| dir.to_path_buf()))
}

#[cfg(target_os = "emscripten")]
fn save_dir() -> PathBuf {
    PathBuf::from("/save")
}

#[cfg(not(target_os = "emscripten"))]
fn save_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("GIZLET_SAVE_DIR").filter(|value| !value.is_empty()) {
        return PathBuf::from(dir);
    }
    if let Some(dir) = exe_dir() {
        return dir;
    }
    PathBuf::from(".")
}

fn best_path() -> PathBuf {
    save_dir().join("egg-guard-best.txt")
}

#[cfg(target_os = "emscripten")]
unsafe extern "C" {
    /// Reads the save the page kept into `/save`.
    fn egg_restore_save();
    /// Writes `/save` back to the page's storage; 1 when it was kept.
    fn egg_flush_save() -> i32;
}

fn load_best() -> i32 {
    #[cfg(target_os = "emscripten")]
    unsafe {
        egg_restore_save()
    };
    std::fs::read_to_string(best_path()).ok().and_then(|text| text.trim().parse().ok()).unwrap_or(0)
}

fn store_best(best: i32) {
    let path = best_path();
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(path, format!("{best}\n"));
    #[cfg(target_os = "emscripten")]
    {
        unsafe {
            egg_flush_save();
        }
        report_best(best);
    }
}

/// Hands the page the best score, so its own page and its playtest can show
/// and check it.
#[cfg(target_os = "emscripten")]
fn report_best(best: i32) {
    unsafe extern "C" {
        fn emscripten_run_script(script: *const std::ffi::c_char);
    }
    if let Ok(script) = CString::new(format!("globalThis.eggBest?.({best})")) {
        unsafe { emscripten_run_script(script.as_ptr()) };
    }
}

/// The canvas size in device pixels, which the player changes with its window.
#[cfg(target_os = "emscripten")]
fn browser_framebuffer() -> (i32, i32) {
    unsafe extern "C" {
        fn egg_screen_pixels(axis: i32) -> i32;
    }
    unsafe { (egg_screen_pixels(0), egg_screen_pixels(1)) }
}

/// Whether the game is in front. In a browser that is gizlet-input's answer:
/// inside the gizlet.io player the game's frame never has the focus, and the
/// player says whether its page is in front.
#[cfg(target_os = "emscripten")]
fn window_in_front() -> bool {
    unsafe extern "C" {
        fn emscripten_run_script_int(script: *const std::ffi::c_char) -> i32;
    }
    let script = c"globalThis.gizletInput?.active ? (globalThis.gizletInput.active() ? 1 : 0) : (document.hasFocus() ? 1 : 0)";
    unsafe { emscripten_run_script_int(script.as_ptr()) == 1 }
}

#[cfg(not(target_os = "emscripten"))]
fn window_in_front() -> bool {
    unsafe { rl::IsWindowFocused() }
}

/// Tells the page which screen the game is on, so the player's page and its
/// playtest can follow it.
#[cfg(target_os = "emscripten")]
fn report_screen(state: State) {
    unsafe extern "C" {
        fn emscripten_run_script(script: *const std::ffi::c_char);
    }
    let name = match state {
        State::Title => "Title",
        State::Playing => "Play",
        State::Paused => "Paused",
        State::Over => "Over",
    };
    if let Ok(script) = CString::new(format!("globalThis.eggScreen('{name}')")) {
        unsafe { emscripten_run_script(script.as_ptr()) };
    }
}

struct Shot {
    mode: String,
    width: i32,
    height: i32,
    path: String,
}

impl Shot {
    /// `--shot MODE WIDTH HEIGHT PATH`, for the Store's screenshots and art.
    fn from_args() -> Option<Shot> {
        let args: Vec<String> = std::env::args().collect();
        let at = args.iter().position(|arg| arg == "--shot")?;
        if args.len() < at + 5 {
            return None;
        }
        Some(Shot {
            mode: args[at + 1].clone(),
            width: args[at + 2].parse().ok()?,
            height: args[at + 3].parse().ok()?,
            path: args[at + 4].clone(),
        })
    }
}

fn main() {
    let shot = Shot::from_args();
    let (width, height) = match &shot {
        Some(shot) => (shot.width, shot.height),
        None => (960, 720),
    };

    unsafe {
        rl::SetConfigFlags(FLAG_WINDOW_RESIZABLE | FLAG_MSAA_4X_HINT | FLAG_VSYNC_HINT);
        let title = CString::new("护蛋小恐龙 · Egg Guard").unwrap();
        #[cfg(all(target_os = "linux", feature = "gizlet-os"))]
        {
            // Gizlet OS hands the window its whole screen, so ask for no size.
            let _ = (width, height);
            rl::InitWindow(0, 0, title.as_ptr());
        }
        #[cfg(not(all(target_os = "linux", feature = "gizlet-os")))]
        {
            // In a browser the canvas owns the size, and the game follows it.
            #[cfg(target_os = "emscripten")]
            let (width, height) = browser_framebuffer();
            rl::InitWindow(width, height, title.as_ptr());
        }
        rl::SetWindowMinSize(320, 240);
        rl::SetTargetFPS(60);
    }

    let sounds = audio::Audio::load();
    let face = Face::load(&text::codepoints());
    let chinese = text::wants_chinese() && face.has_chinese();
    let mut input = Input::default();
    let mut game = Game::new(seed(), load_best());

    if let Some(shot) = shot {
        capture(&mut game, &face, chinese, &shot);
        unsafe { rl::CloseWindow() };
        return;
    }

    game.start(seed());
    game.state = State::Title;
    #[cfg(target_os = "emscripten")]
    report_screen(State::Title);

    let clock = Instant::now();
    let mut saved = load_best();
    #[cfg(target_os = "emscripten")]
    report_best(saved);
    let mut previous = game.state;
    #[cfg(target_os = "emscripten")]
    let mut framebuffer = unsafe { (rl::GetScreenWidth(), rl::GetScreenHeight()) };
    #[cfg(target_os = "emscripten")]
    let mut reported = game.state;
    while !unsafe { rl::WindowShouldClose() } {
        // The player resizes its case; the canvas comes with it.
        #[cfg(target_os = "emscripten")]
        {
            let next = browser_framebuffer();
            if next != framebuffer {
                unsafe { rl::SetWindowSize(next.0, next.1) };
                framebuffer = next;
            }
        }
        let time = clock.elapsed().as_secs_f64();
        let frame = input.read(time, false);
        let before = (game.kills, game.eggs, game.wave, game.ring);
        let pad = Pad {
            mov: V2::new(frame.mapped.sticks[0].0, frame.mapped.sticks[0].1)
                + V2::new(axis(frame.mapped.down(Button::Right), frame.mapped.down(Button::Left)), axis(frame.mapped.down(Button::Down), frame.mapped.down(Button::Up))),
            dash: frame.active(Button::A),
            roar: frame.active(Button::B),
        };
        let confirm = frame.active(Button::A);
        let back = frame.presses[Button::B as usize];
        // Behind another window, or behind the player's page, the game waits
        // instead of losing eggs.
        let pause = frame.presses[Button::Start as usize] || (game.state == State::Playing && !window_in_front());
        let was_playing = game.state == State::Playing;

        match game.state {
            State::Title => {
                if confirm {
                    game.start(seed());
                }
            }
            State::Playing => {
                if pause {
                    game.state = State::Paused;
                } else {
                    game.update(dt(), pad);
                }
            }
            State::Paused => {
                if confirm {
                    game.state = State::Playing;
                } else if back || pause {
                    game.state = State::Title;
                    saved = saved.max(game.best);
                }
            }
            State::Over => {
                if confirm {
                    game.start(seed());
                } else if back {
                    game.state = State::Title;
                }
            }
        }
        let playing = game.state == State::Playing;
        if playing && previous != State::Playing {
            sounds.start();
        }
        if was_playing && playing {
            if game.ring < before.3 {
                sounds.roar();
            } else if game.kills > before.0 {
                sounds.charge();
            }
            if game.eggs < before.1 {
                sounds.hurt();
            }
            if game.wave > before.2 {
                sounds.wave();
            }
        }
        previous = game.state;
        #[cfg(target_os = "emscripten")]
        if reported != game.state {
            reported = game.state;
            report_screen(game.state);
        }
        if game.best > saved {
            saved = game.best;
            store_best(saved);
        }

        let (w, h) = unsafe { (rl::GetScreenWidth() as f32, rl::GetScreenHeight() as f32) };
        draw(&game, &face, chinese, w, h);
    }
    unsafe { rl::CloseWindow() };
}

/// "Wave 3" in English, and the same with the measure word after the number in
/// Chinese: 第3波.
fn wave_label(chinese: bool, wave: i32) -> String {
    if chinese {
        format!("{}{}{}", text::WAVE_IN.1, wave, text::WAVE_OUT.1)
    } else {
        format!("{} {}", text::WAVE.0, wave)
    }
}

fn axis(positive: bool, negative: bool) -> f32 {
    (positive as i32 - negative as i32) as f32
}

fn dt() -> f32 {
    unsafe { rl::GetFrameTime() }
}

fn seed() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|gap| gap.as_millis() as u64 ^ 0x9E37_79B9)
        .unwrap_or(0x2545_F491)
}

fn draw(game: &Game, face: &Face, chinese: bool, w: f32, h: f32) {
    unsafe { rl::BeginDrawing() };
    let font_small = |base: f32| (h * base).max(11.0);

    // The shake moves the world, never the words.
    let shake = game.shake;
    let offset = if shake > 0.0 {
        let t = game.time * 62.0;
        V2::new(t.sin() * shake * h * 0.012, (t * 1.37).cos() * shake * h * 0.012)
    } else {
        V2::new(0.0, 0.0)
    };
    let cx = w / 2.0 + offset.x;
    let cy = h / 2.0 + offset.y;
    // The rim, and the strip of sand the monsters walk in from, stay inside the
    // window whatever shape it has.
    let radius = (w.min(h) * 0.42).max(40.0);
    let mut laid_out = game.clone();
    laid_out.set_radius(radius);

    match game.state {
        State::Title => {
            art::arena(cx, cy, radius);
            let mut demo = laid_out.clone();
            demo.player.pos = V2::new(0.0, radius * 0.42);
            demo.player.facing = V2::new(0.0, -1.0);
            art::nest(cx, cy, radius, HEARTS, 0.0);
            art::dino(cx, cy, &demo);
            // Haloed words stay readable over the sand at any size, with no
            // panel hiding the arena.
            let halo = gfx::rgba(0xFFF7E4, 235);
            let title_size = (h * 0.115).min(w * 0.16);
            let title_y = h * 0.085;
            let fitted = title_size * (w * 0.86 / face.measure(text::pick(chinese, text::TITLE), title_size)).min(1.0);
            face.draw_haloed(text::pick(chinese, text::TITLE), w / 2.0, title_y, fitted, gfx::rgb(0x2F2A20), halo);
            face.draw_haloed(
                text::pick(chinese, text::TAGLINE),
                w / 2.0,
                title_y + fitted * 1.12,
                font_small(0.042),
                gfx::rgb(0x6B6047),
                halo,
            );
            face.draw_haloed(
                text::pick(chinese, text::PRESS_A),
                w / 2.0,
                h * 0.79,
                font_small(0.052),
                gfx::rgb(0x2F2A20),
                halo,
            );
            face.draw_haloed(
                text::pick(chinese, text::CONTROLS),
                w / 2.0,
                h * 0.79 + font_small(0.052) * 1.35,
                font_small(0.032),
                gfx::rgb(0x7A6E52),
                halo,
            );
            let best = format!("{} {}", text::pick(chinese, text::BEST), game.best.max(game.score));
            face.draw_haloed(&best, w / 2.0, h * 0.93, font_small(0.032), gfx::rgb(0x8A7C5C), halo);
        }
        State::Playing | State::Paused | State::Over => {
            art::draw_game(cx, cy, &laid_out);
            hud(&laid_out, face, chinese, w, h);

            match game.state {
                State::Paused => {
                    art::veil(0.45);
                    panel(w, h);
                    face.draw_centered(text::pick(chinese, text::PAUSED), w / 2.0, h * 0.4, font_small(0.07), gfx::rgb(0x2F2A20));
                    face.draw_centered(
                        text::pick(chinese, text::PAUSE_HINT),
                        w / 2.0,
                        h * 0.4 + font_small(0.07) * 1.4,
                        font_small(0.038),
                        gfx::rgb(0x6B6047),
                    );
                }
                State::Over => {
                    art::veil(0.5);
                    panel(w, h);
                    face.draw_centered(text::pick(chinese, text::OVER), w / 2.0, h * 0.33, font_small(0.062), gfx::rgb(0x8C3A20));
                    let score = format!("{} {}", text::pick(chinese, text::SCORE), game.score);
                    face.draw_centered(&score, w / 2.0, h * 0.45, font_small(0.07), gfx::rgb(0x2F2A20));
                    let best = format!("{} {}", text::pick(chinese, text::BEST), game.best);
                    face.draw_centered(&best, w / 2.0, h * 0.55, font_small(0.04), gfx::rgb(0x6B6047));
                    face.draw_centered(
                        text::pick(chinese, text::AGAIN),
                        w / 2.0,
                        h * 0.66,
                        font_small(0.038),
                        gfx::rgb(0x6B6047),
                    );
                }
                _ => {}
            }
        }
    }
    unsafe { rl::EndDrawing() };
}

fn panel(w: f32, h: f32) {
    let pw = w * 0.72;
    let ph = h * 0.46;
    gfx::rounded(w / 2.0 - pw / 2.0, h * 0.28, pw, ph, 0.08, gfx::rgb(0xFFF7E4));
    gfx::rounded(w / 2.0 - pw / 2.0, h * 0.28 + 2.0, pw, ph - 4.0, 0.08, gfx::rgb(0xFFFBF0));
}

fn hud(game: &Game, face: &Face, chinese: bool, w: f32, h: f32) {
    let pad = (w.min(h) * 0.045).max(12.0);
    let small = (h * 0.03).max(11.0);
    let big = (h * 0.062).max(16.0);

    face.draw(text::pick(chinese, text::SCORE), pad, pad, small, gfx::rgb(0x5A4E36));
    face.draw(&game.score.to_string(), pad, pad + small * 1.2, big, gfx::rgb(0x2F2A20));

    let heart = (h * 0.042).max(11.0);
    art::hearts(w - pad, pad + heart * 0.9, heart, game.eggs, HEARTS);

    let wave = wave_label(chinese, game.wave);
    let wave_w = face.measure(&wave, small) + small * 1.2;
    let wave_h = small * 1.7;
    gfx::rounded(w / 2.0 - wave_w / 2.0, pad - small * 0.35, wave_w, wave_h, 0.5, gfx::rgba(0xFFFBF0, 235));
    face.draw_centered(&wave, w / 2.0, pad, small, gfx::rgb(0x6B6047));

    // Roar meter.
    let bar_w = (w * 0.3).max(80.0);
    let bar_h = (h * 0.022).max(7.0);
    let x = pad;
    let y = h - pad - bar_h;
    face.draw(text::pick(chinese, text::ROAR), x, y - small * 1.15, small, gfx::rgb(0x5A4E36));
    gfx::rounded(x, y, bar_w, bar_h, 1.0, gfx::rgba(0x2F2A20, 40));
    let fill = bar_w * game.roar.clamp(0.0, 1.0);
    if fill > 1.0 {
        let color = if game.roar_ready() { gfx::rgb(0xF2A03C) } else { gfx::rgb(0xC9A96B) };
        gfx::rounded(x, y, fill, bar_h, 1.0, color);
    }
    if game.roar_ready() {
        let pulse = 0.6 + 0.4 * (game.time * 9.0).sin().abs();
        face.draw(
            text::pick(chinese, text::ROAR_READY),
            x + bar_w + small * 0.5,
            y - small * 0.35,
            small,
            gfx::rgba(0xD06A16, (255.0 * pulse) as u8),
        );
    }

    if game.combo >= 3 {
        let label = format!("{} ×{}", text::pick(chinese, text::HIT), game.combo);
        let alpha = (game.combo_t / logic::COMBO_WINDOW).clamp(0.0, 1.0);
        let size = (h * 0.06).max(14.0);
        let label_w = face.measure(&label, size) + size * 0.9;
        gfx::rounded(w / 2.0 - label_w / 2.0, h * 0.13 - size * 0.3, label_w, size * 1.6, 0.5, gfx::rgba(0xFFFBF0, (200.0 * alpha) as u8));
        face.draw_centered(&label, w / 2.0, h * 0.13, size, gfx::rgba(0xD06A16, (90.0 + 165.0 * alpha) as u8));
    }

    if game.wave_banner > 0.0 {
        let alpha = (game.wave_banner / 1.5).clamp(0.0, 1.0);
        let label = wave_label(chinese, game.wave);
        face.draw_centered(&label, w / 2.0, h * 0.3, (h * 0.09).max(18.0), gfx::rgba(0x8C5A20, (220.0 * alpha) as u8));
    }
}

/// Sets up a scene for the Store's screenshots and key art, draws it and writes
/// the PNG. Real frames of the running game, not mock-ups.
fn capture(game: &mut Game, face: &Face, chinese: bool, shot: &Shot) {
    match shot.mode.as_str() {
        "title" => {
            game.start(1);
            game.state = State::Title;
            game.best = game.best.max(1240);
            for _ in 0..4 {
                let (w, h) = unsafe { (rl::GetScreenWidth() as f32, rl::GetScreenHeight() as f32) };
                draw(game, face, chinese, w, h);
            }
        }
        "over" => {
            scene(game, 1);
            game.score = 1480;
            game.eggs = 0;
            game.state = State::Over;
            game.best = 1480;
            for _ in 0..30 {
                game.update(1.0 / 60.0, Pad::default());
                draw_once(game, face, chinese);
            }
        }
        "roar" => {
            scene(game, 4);
            game.roar = 1.0;
            game.score = 960;
            for _ in 0..8 {
                game.update(1.0 / 60.0, Pad::default());
            }
            game.update(1.0 / 60.0, Pad { mov: V2::new(0.0, -1.0), dash: false, roar: true });
            for _ in 0..10 {
                draw_once(game, face, chinese);
            }
        }
        "play" => {
            scene(game, 3);
            for _ in 0..8 {
                draw_once(game, face, chinese);
            }
        }
        "cover" => {
            game.set_radius(shot.height as f32 * 0.62);
            scene_scaled(game, 5);
            // Keep every actor inside the frame: the cover is cropped, so a
            // monster half out of the top edge reads as a mistake.
            let cy = shot.height as f32 * 0.44;
            let margin = shot.height as f32 * 0.11;
            let side = shot.width as f32 * 0.06;
            for each in &mut game.monsters {
                each.pos = each.pos * 0.8;
                each.pos.y = (each.pos.y + cy).max(margin) - cy;
                each.pos.x = (each.pos.x + shot.width as f32 * 0.5).clamp(side, shot.width as f32 - side)
                    - shot.width as f32 * 0.5;
            }
            game.roar = 1.0;
            game.update(1.0 / 60.0, Pad { mov: V2::new(0.3, -1.0), dash: false, roar: true });
            for _ in 0..10 {
                game.update(1.0 / 60.0, Pad::default());
            }
            // She stands beside the nest, facing it, whole above the band.
            let r = game.r;
            game.player.pos = V2::new(-r * 0.44, r * 0.2);
            game.player.facing = V2::new(0.22, -1.0);
            cover_frame(game, face, chinese, shot.width as f32, shot.height as f32);
        }
        "icon" => {
            for _ in 0..3 {
                icon_frame(game, shot.width as f32, shot.height as f32);
            }
        }
        _ => {
            scene(game, 2);
            for _ in 0..4 {
                draw_once(game, face, chinese);
            }
        }
    }
    let path = CString::new(shot.path.clone()).unwrap();
    unsafe { rl::TakeScreenshot(path.as_ptr()) };
}

fn draw_once(game: &Game, face: &Face, chinese: bool) {
    let (w, h) = unsafe { (rl::GetScreenWidth() as f32, rl::GetScreenHeight() as f32) };
    draw(game, face, chinese, w, h);
}

/// A believable mid-run scene: fixed monsters at readable spots.
fn scene(game: &mut Game, monsters: usize) {
    game.set_radius(720.0);
    scene_scaled(game, monsters);
}

fn scene_scaled(game: &mut Game, monsters: usize) {
    let r = game.r;
    game.start(11);
    game.score = 320;
    game.combo = 4;
    game.combo_t = 1.2;
    game.roar = 0.62;
    game.wave = 3;
    game.wave_banner = 0.0;
    game.player.pos = V2::new(-r * 0.18, r * 0.3);
    game.player.facing = V2::new(0.4, -1.0);
    game.monsters.clear();
    let spots: [(f32, f32, Kind); 6] = [
        (0.12, -0.62, Kind::Runner),
        (-0.66, -0.3, Kind::Wobbler),
        (0.72, 0.16, Kind::Heavy),
        (0.3, 0.54, Kind::Runner),
        (-0.42, 0.66, Kind::Runner),
        (0.62, -0.52, Kind::Wobbler),
    ];
    for (index, (x, y, kind)) in spots.iter().enumerate().take(monsters) {
        let pos = V2::new(x * r, y * r);
        game.monsters.push(Monster {
            kind: *kind,
            pos,
            dir: V2::new(-pos.x, -pos.y).unit(),
            phase: index as f32,
            hp: kind.hp(),
            radius: kind.radius(r),
            hurt: 0.0,
            fleeing: 0.0,
        });
    }
    game.monsters.push(Monster {
        kind: Kind::Runner,
        pos: V2::new(0.02, -0.9) * r,
        dir: V2::new(0.0, 1.0),
        phase: 0.0,
        hp: 1,
        radius: Kind::Runner.radius(r),
        hurt: 0.0,
        fleeing: 0.0,
    });
}

fn cover_frame(game: &Game, face: &Face, chinese: bool, w: f32, h: f32) {
    unsafe { rl::BeginDrawing() };
    let r = game.r;
    // Fill the frame with sand and a slice of the arena, cut top and bottom so
    // the art reads at 16:9.
    let cx = w * 0.5;
    let cy = h * 0.44;
    art::arena(cx, cy, r);
    for each in &game.monsters {
        art::monster(cx, cy, r, each);
    }
    art::nest(cx, cy, r, game.eggs, 0.0);
    art::roar(cx, cy, game);
    art::dino(cx, cy, game);
    art::pops(cx, cy, game, r);
    // A cream band carries the name, in the game's own palette.
    let band = h * 0.3;
    gfx::rect(0.0, h - band, w, band, gfx::rgba(0xFFF7E4, 242));
    gfx::rect(0.0, h - band, w, h * 0.006, gfx::rgba(0xE0C795, 255));
    let size = h * 0.17;
    face.draw(text::pick(chinese, text::TITLE), w * 0.055, h - band + band * 0.16, size, gfx::rgb(0x2F2A20));
    face.draw(
        text::pick(chinese, text::TAGLINE),
        w * 0.06,
        h - band + band * 0.16 + size * 1.05,
        size * 0.25,
        gfx::rgb(0x6B6047),
    );
    unsafe { rl::EndDrawing() };
}

fn icon_frame(_game: &Game, w: f32, h: f32) {
    unsafe { rl::BeginDrawing() };
    let unit = w.min(h);
    gfx::rect(0.0, 0.0, w, h, gfx::rgb(0xF2A03C));
    gfx::circle(w * 0.5, h * 0.52, unit * 0.46, gfx::rgb(0xF7B84E));

    // The egg she is guarding, behind and to the right.
    let ex = w * 0.66;
    let ey = h * 0.64;
    gfx::ellipse(ex, ey + unit * 0.02, unit * 0.2, unit * 0.25, gfx::rgb(0xDFCEAD));
    gfx::ellipse(ex, ey, unit * 0.19, unit * 0.24, gfx::rgb(0xFFFCF0));
    gfx::circle(ex - unit * 0.05, ey - unit * 0.06, unit * 0.035, gfx::rgb(0xE9DCC0));
    gfx::circle(ex + unit * 0.05, ey + unit * 0.07, unit * 0.03, gfx::rgb(0xE9DCC0));
    gfx::circle(ex + unit * 0.02, ey - unit * 0.14, unit * 0.022, gfx::rgb(0xE9DCC0));

    // Her head, filling the middle of the icon.
    let hx = w * 0.44;
    let hy = h * 0.44;
    let head = unit * 0.27;
    gfx::circle(hx, hy, head, gfx::rgb(0x3C7F3F));
    gfx::circle(hx + unit * 0.005, hy - unit * 0.01, head * 0.94, gfx::rgb(0x53A653));
    gfx::circle(hx + head * 0.72, hy + head * 0.34, head * 0.5, gfx::rgb(0x53A653));
    gfx::circle(hx + head * 0.78, hy + head * 0.42, head * 0.36, gfx::rgb(0x4A9449));

    // Spikes down her neck, on the left.
    for (index, (dx, dy)) in [(-0.72f32, -0.42f32), (-0.86, -0.02), (-0.72, 0.4)].iter().enumerate() {
        let tip = unit * (0.12 - index as f32 * 0.012);
        let bx = hx + head * dx;
        let by = hy + head * dy;
        gfx::triangle(
            gfx::v2(bx - unit * 0.03, by - unit * 0.075),
            gfx::v2(bx + unit * 0.03, by + unit * 0.075),
            gfx::v2(bx - tip, by),
            gfx::rgb(0xF2AE4B),
        );
    }

    // Eye and a friendly mouth.
    gfx::circle(hx + head * 0.34, hy - head * 0.36, head * 0.28, gfx::rgb(0xFFFFFF));
    gfx::circle(hx + head * 0.42, hy - head * 0.34, head * 0.14, gfx::rgb(0x2B2B2B));
    gfx::circle(hx + head * 0.48, hy - head * 0.4, head * 0.05, gfx::rgb(0xFFFFFF));
    gfx::line(
        gfx::v2(hx + head * 0.62, hy + head * 0.44),
        gfx::v2(hx + head * 0.96, hy + head * 0.34),
        head * 0.09,
        gfx::rgb(0x2B2B2B),
    );
    unsafe { rl::EndDrawing() };
}
