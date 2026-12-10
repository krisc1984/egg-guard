//! The rules of Egg Guard: the nest, the little monsters, the dino and the
//! roar. Nothing here draws or touches a window, so the rules run in tests
//! without a display.
//!
//! Distances are pixels, derived from the arena radius `r` the view gives the
//! rules each frame, so the same rules play the same on a 640×480 handheld and
//! on a large desktop window: speeds are fractions of `r` per second.

use std::f32::consts::TAU;

/// How many hits the nest takes before the run ends.
pub const HEARTS: i32 = 3;

const NEST_R: f32 = 0.15;
const PLAYER_R: f32 = 0.085;
const MONSTER_R: f32 = 0.075;
const HEAVY_R: f32 = 0.098;
const SPAWN_DIST: f32 = 1.05;

const PLAYER_SPEED: f32 = 1.02;
const DASH_SPEED: f32 = 3.15;
const DASH_TIME: f32 = 0.16;
const DASH_COOLDOWN: f32 = 0.4;
const STUN_TIME: f32 = 0.28;

const ROAR_RADIUS: f32 = 0.58;
const ROAR_GAIN: f32 = 0.24;
pub const COMBO_WINDOW: f32 = 1.6;

const SHIELD_TIME: f32 = 1.0;
const WAVE_SECONDS: f32 = 18.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V2 {
    pub x: f32,
    pub y: f32,
}

impl V2 {
    pub const fn new(x: f32, y: f32) -> V2 {
        V2 { x, y }
    }

    pub fn len(self) -> f32 {
        self.x.hypot(self.y)
    }

    /// The same direction at length one, or zero for a zero vector.
    pub fn unit(self) -> V2 {
        let len = self.len();
        if len < 1e-5 {
            V2::new(0.0, 0.0)
        } else {
            V2::new(self.x / len, self.y / len)
        }
    }

    /// Turned a quarter to the left.
    pub fn left(self) -> V2 {
        V2::new(-self.y, self.x)
    }
}

impl std::ops::Add for V2 {
    type Output = V2;
    fn add(self, other: V2) -> V2 {
        V2::new(self.x + other.x, self.y + other.y)
    }
}

impl std::ops::Sub for V2 {
    type Output = V2;
    fn sub(self, other: V2) -> V2 {
        V2::new(self.x - other.x, self.y - other.y)
    }
}

impl std::ops::Mul<f32> for V2 {
    type Output = V2;
    fn mul(self, k: f32) -> V2 {
        V2::new(self.x * k, self.y * k)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Walks straight at the nest.
    Runner,
    /// Walks at the nest while weaving from side to side.
    Wobbler,
    /// Slow, and needs two hits.
    Heavy,
}

impl Kind {
    pub fn radius(self, r: f32) -> f32 {
        match self {
            Kind::Heavy => HEAVY_R * r,
            _ => MONSTER_R * r,
        }
    }

    fn speed(self, wave: i32) -> f32 {
        let climb = (wave - 1) as f32 * 0.006;
        match self {
            Kind::Runner => 0.175 + climb.min(0.09),
            Kind::Wobbler => 0.155 + climb.min(0.08),
            Kind::Heavy => 0.105 + climb.min(0.05),
        }
    }

    pub fn hp(self) -> i32 {
        match self {
            Kind::Heavy => 2,
            _ => 1,
        }
    }

    fn points(self) -> i32 {
        match self {
            Kind::Heavy => 20,
            _ => 10,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Monster {
    pub kind: Kind,
    pub pos: V2,
    pub dir: V2,
    pub phase: f32,
    pub hp: i32,
    pub radius: f32,
    /// Counts down after a hit that did not kill it, so the view can flash.
    pub hurt: f32,
    /// Counts down after the roar throws it off the arena.
    pub fleeing: f32,
}

#[derive(Clone, Debug)]
pub struct Player {
    pub pos: V2,
    pub facing: V2,
    pub dash: f32,
    pub cooldown: f32,
    pub stun: f32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Input {
    /// Where the D-pad points, in -1..1 on each axis.
    pub mov: V2,
    /// A was pressed since the last frame.
    pub dash: bool,
    /// B was pressed since the last frame.
    pub roar: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Title,
    Playing,
    Paused,
    Over,
}

/// A short-lived speck thrown out by a hit.
#[derive(Clone, Debug)]
pub struct Pop {
    pub pos: V2,
    pub vel: V2,
    pub life: f32,
    pub total: f32,
    pub color: u8,
}

#[derive(Clone, Debug)]
pub struct Game {
    pub r: f32,
    pub state: State,
    pub player: Player,
    pub monsters: Vec<Monster>,
    pub eggs: i32,
    pub score: i32,
    pub best: i32,
    pub kills: i32,
    pub combo: i32,
    pub combo_t: f32,
    pub roar: f32,
    pub time: f32,
    pub wave: i32,
    pub wave_banner: f32,
    pub shield: f32,
    pub shake: f32,
    pub hurt_flash: f32,
    /// The roar's ring, counting up from zero to one.
    pub ring: f32,
    pub ring_pos: V2,
    pub pops: Vec<Pop>,
    spawn_t: f32,
    rng: Rng,
}

impl Game {
    pub fn new(seed: u64, best: i32) -> Game {
        Game {
            r: 480.0,
            state: State::Title,
            player: Player {
                pos: V2::new(0.0, 0.0),
                facing: V2::new(0.0, 1.0),
                dash: 0.0,
                cooldown: 0.0,
                stun: 0.0,
            },
            monsters: Vec::new(),
            eggs: HEARTS,
            score: 0,
            best,
            kills: 0,
            combo: 0,
            combo_t: 0.0,
            roar: 0.0,
            time: 0.0,
            wave: 1,
            wave_banner: 0.0,
            shield: 0.0,
            shake: 0.0,
            hurt_flash: 0.0,
            ring: 1.0,
            ring_pos: V2::new(0.0, 0.0),
            pops: Vec::new(),
            spawn_t: 0.9,
            rng: Rng::new(seed),
        }
    }

    /// The arena radius the view gives this frame's screen. Everything the
    /// rules place is a multiple of it, so a resized window or a bigger screen
    /// rescales the run instead of leaving it in the old pixels.
    pub fn set_radius(&mut self, r: f32) {
        if r <= 1.0 || (r - self.r).abs() <= 0.01 {
            return;
        }
        let scale = r / self.r;
        self.player.pos = self.player.pos * scale;
        self.ring_pos = self.ring_pos * scale;
        for monster in &mut self.monsters {
            monster.pos = monster.pos * scale;
            monster.radius = monster.kind.radius(r);
        }
        for pop in &mut self.pops {
            pop.pos = pop.pos * scale;
            pop.vel = pop.vel * scale;
        }
        self.r = r;
    }

    pub fn start(&mut self, seed: u64) {
        let best = self.best;
        *self = Game::new(seed, best);
        self.state = State::Playing;
        self.eggs = HEARTS;
        self.player.pos = V2::new(0.0, self.r * 0.42);
        self.wave_banner = 1.6;
        // The first monster comes a moment after the player is ready.
        self.spawn_t = 1.1;
    }

    /// A full roar costs everything the meter holds.
    pub fn roar_ready(&self) -> bool {
        self.roar >= 1.0
    }

    pub fn nests_center(&self) -> V2 {
        V2::new(0.0, 0.0)
    }

    pub fn update(&mut self, dt: f32, input: Input) {
        let dt = dt.clamp(0.0, 1.0 / 30.0);
        for pop in &mut self.pops {
            pop.life -= dt;
            pop.pos = pop.pos + pop.vel * dt;
            pop.vel = pop.vel * 0.94;
        }
        self.pops.retain(|p| p.life > 0.0);
        self.shake = (self.shake - dt * 2.2).max(0.0);
        self.hurt_flash = (self.hurt_flash - dt * 2.6).max(0.0);
        self.ring = (self.ring + dt * 1.9).min(1.0);
        self.wave_banner = (self.wave_banner - dt).max(0.0);

        if self.state != State::Playing {
            return;
        }

        self.time += dt;
        let wave = 1 + (self.time / WAVE_SECONDS) as i32;
        if wave > self.wave {
            self.wave = wave;
            self.wave_banner = 1.5;
        }

        self.combo_t = (self.combo_t - dt).max(0.0);
        if self.combo_t == 0.0 {
            self.combo = 0;
        }
        self.shield = (self.shield - dt).max(0.0);

        self.spawn(dt);
        self.move_player(dt, input);
        self.move_monsters(dt);
        self.hit_monsters();
        self.reach_nest();
        self.do_roar(input);
    }

    fn cap(&self) -> usize {
        (4 + self.wave * 2).min(15) as usize
    }

    fn spawn(&mut self, dt: f32) {
        self.spawn_t -= dt;
        if self.spawn_t > 0.0 || self.monsters.len() >= self.cap() {
            return;
        }
        let gap = (1.5 - self.wave as f32 * 0.07).max(0.5);
        self.spawn_t = gap * (0.75 + self.rng.next_f32() * 0.5);

        let angle = self.rng.next_f32() * TAU;
        let dir = V2::new(angle.cos(), angle.sin());
        let roll = self.rng.next_f32();
        let kind = match self.wave {
            0..=1 => {
                if roll < 0.75 {
                    Kind::Runner
                } else {
                    Kind::Wobbler
                }
            }
            2..=3 => {
                if roll < 0.6 {
                    Kind::Runner
                } else if roll < 0.9 {
                    Kind::Wobbler
                } else {
                    Kind::Heavy
                }
            }
            _ => {
                if roll < 0.48 {
                    Kind::Runner
                } else if roll < 0.78 {
                    Kind::Wobbler
                } else {
                    Kind::Heavy
                }
            }
        };
        self.monsters.push(Monster {
            kind,
            pos: dir * (self.r * SPAWN_DIST),
            dir: dir * -1.0,
            phase: angle,
            hp: kind.hp(),
            radius: kind.radius(self.r),
            hurt: 0.0,
            fleeing: 0.0,
        });
    }

    fn move_player(&mut self, dt: f32, input: Input) {
        let r = self.r;
        self.player.cooldown = (self.player.cooldown - dt).max(0.0);
        self.player.dash = (self.player.dash - dt).max(0.0);
        self.player.stun = (self.player.stun - dt).max(0.0);

        let dir = input.mov.unit();
        if dir.len() > 0.0 {
            self.player.facing = dir;
        }
        if input.dash && self.player.cooldown == 0.0 && self.player.stun == 0.0 {
            self.player.dash = DASH_TIME;
            self.player.cooldown = DASH_COOLDOWN;
        }

        let speed = if self.player.dash > 0.0 { DASH_SPEED } else { PLAYER_SPEED };
        // A bump leaves her stumbling, so she cannot chain it into a free hit.
        let control = if self.player.stun > 0.0 { 0.15 } else { 1.0 };
        let heading = if self.player.dash > 0.0 && dir.len() == 0.0 { self.player.facing } else { dir };
        self.player.pos = self.player.pos + heading * (speed * control * r * dt);

        // The dino stays on the arena.
        let limit = r * 0.95;
        let len = self.player.pos.len();
        if len > limit {
            self.player.pos = self.player.pos.unit() * limit;
        }
    }

    fn move_monsters(&mut self, dt: f32) {
        let r = self.r;
        let center = self.nests_center();
        for monster in &mut self.monsters {
            monster.hurt = (monster.hurt - dt).max(0.0);
            if monster.fleeing > 0.0 {
                monster.fleeing -= dt;
                monster.pos = monster.pos + monster.dir * (r * 1.6 * dt);
                continue;
            }
            let to_center = (center - monster.pos).unit();
            monster.dir = to_center;
            let mut step = to_center * (monster.kind.speed(self.wave) * r * dt);
            if monster.kind == Kind::Wobbler {
                monster.phase += dt * 2.6;
                step = step + to_center.left() * (f32::sin(monster.phase) * r * 0.16 * dt);
            }
            monster.pos = monster.pos + step;
        }
    }

    fn hit_monsters(&mut self) {
        let pr = PLAYER_R * self.r;
        let dashing = self.player.dash > 0.0;
        let mut gained = 0.0;
        let mut kills = Vec::new();
        for (index, monster) in self.monsters.iter_mut().enumerate() {
            let gap = (monster.pos - self.player.pos).len();
            if gap > pr + monster.radius {
                continue;
            }
            if dashing {
                monster.hp -= 1;
                if monster.hp <= 0 {
                    kills.push(index);
                } else {
                    monster.hurt = 0.22;
                    monster.fleeing = 0.12;
                }
            } else if self.player.stun == 0.0 {
                // Bumping into a monster costs the dino her footing, not the eggs.
                self.player.stun = STUN_TIME;
                let away = (self.player.pos - monster.pos).unit();
                self.player.pos = self.player.pos + away * (self.r * 0.1);
                self.combo = 0;
                self.combo_t = 0.0;
            }
        }
        for index in kills.into_iter().rev() {
            let monster = self.monsters.remove(index);
            gained += self.score_kill(monster.pos, monster.kind);
        }
        if gained > 0.0 {
            self.roar = (self.roar + gained * ROAR_GAIN).min(1.0);
        }
    }

    fn score_kill(&mut self, pos: V2, kind: Kind) -> f32 {
        self.combo += 1;
        self.combo_t = COMBO_WINDOW;
        let bonus = (self.combo - 1).min(8) * 5;
        self.score += kind.points() + bonus;
        self.kills += 1;
        self.burst(pos, kind);
        self.shake = (self.shake + 0.16).min(1.0);
        1.0
    }

    fn reach_nest(&mut self) {
        let nest = NEST_R * self.r;
        let center = self.nests_center();
        let shielded = self.shield > 0.0;
        let mut hits = 0;
        let mut eaten = Vec::new();
        for (index, monster) in self.monsters.iter_mut().enumerate() {
            if monster.fleeing > 0.0 {
                continue;
            }
            if (monster.pos - center).len() < nest + monster.radius * 0.5 {
                if !shielded {
                    hits += 1;
                }
                eaten.push(index);
            }
        }
        for index in eaten.into_iter().rev() {
            let monster = self.monsters.remove(index);
            self.burst(monster.pos, monster.kind);
        }
        if hits > 0 && self.shield == 0.0 {
            self.eggs = (self.eggs - hits.min(1)).max(0);
            self.shield = SHIELD_TIME;
            self.shake = 1.0;
            self.hurt_flash = 1.0;
            self.combo = 0;
            self.combo_t = 0.0;
            if self.eggs == 0 {
                self.state = State::Over;
                self.best = self.best.max(self.score);
            }
        }
    }

    fn do_roar(&mut self, input: Input) {
        if !input.roar || !self.roar_ready() {
            return;
        }
        self.roar = 0.0;
        self.ring = 0.0;
        self.ring_pos = self.player.pos;
        self.shake = 1.0;
        let reach = ROAR_RADIUS * self.r;
        let mut killed = Vec::new();
        for (index, monster) in self.monsters.iter_mut().enumerate() {
            if (monster.pos - self.player.pos).len() < reach {
                monster.hp = 0;
                killed.push(index);
            }
        }
        for index in killed.into_iter().rev() {
            let monster = self.monsters.remove(index);
            self.combo += 1;
            self.score += monster.kind.points();
            self.kills += 1;
            self.burst(monster.pos, monster.kind);
        }
        self.combo_t = COMBO_WINDOW;
    }

    fn burst(&mut self, pos: V2, kind: Kind) {
        let color = match kind {
            Kind::Runner => 0,
            Kind::Wobbler => 1,
            Kind::Heavy => 2,
        };
        for i in 0..9 {
            let angle = i as f32 / 9.0 * TAU + self.rng.next_f32() * 0.4;
            let speed = self.r * (0.35 + self.rng.next_f32() * 0.5);
            self.pops.push(Pop {
                pos,
                vel: V2::new(angle.cos(), angle.sin()) * speed,
                life: 0.5,
                total: 0.5,
                color,
            });
        }
    }

}

/// A small deterministic generator, so a seed replays the same run and the
/// rules stay testable without a platform's random source.
#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed | 1)
    }

    pub fn next_u32(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        (x >> 32) as u32
    }

    pub fn next_f32(&mut self) -> f32 {
        (self.next_u32() % 10_000) as f32 / 10_000.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn playing() -> Game {
        let mut game = Game::new(7, 0);
        game.set_radius(480.0);
        game.start(7);
        game
    }

    fn step(game: &mut Game, seconds: f32, input: Input) {
        let mut left = seconds;
        while left > 0.0 {
            let dt = left.min(1.0 / 60.0);
            game.update(dt, input);
            left -= dt;
        }
    }

    /// Steps with an empty arena each frame, so time passes without the nest
    /// being eaten: for the rules that only depend on the clock.
    fn step_clear(game: &mut Game, seconds: f32) {
        let mut left = seconds;
        while left > 0.0 {
            let dt = left.min(1.0 / 60.0);
            game.update(dt, Input::default());
            game.monsters.clear();
            left -= dt;
        }
    }

    #[test]
    fn a_new_game_starts_with_three_eggs_and_no_score() {
        let game = playing();
        assert_eq!(game.eggs, HEARTS);
        assert_eq!(game.score, 0);
        assert_eq!(game.state, State::Playing);
        assert!(game.monsters.is_empty());
    }

    #[test]
    fn monsters_spawn_on_the_rim_and_walk_in() {
        let mut game = playing();
        let mut waited = 0.0;
        while game.monsters.is_empty() && waited < 3.0 {
            game.update(1.0 / 60.0, Input::default());
            waited += 1.0 / 60.0;
        }
        assert_eq!(game.monsters.len(), 1, "the first monster arrives about a second in");
        let edge = game.monsters[0].pos.len();
        assert!(
            (edge - game.r * SPAWN_DIST).abs() < game.r * 0.02,
            "it starts on the rim, outside the arena"
        );
        step(&mut game, 1.0, Input::default());
        assert!(game.monsters[0].pos.len() < edge, "it walks towards the nest");
    }

    #[test]
    fn every_spawn_stays_outside_the_nest() {
        let mut game = playing();
        step(&mut game, 40.0, Input::default());
        for monster in &game.monsters {
            assert!(monster.pos.len() > game.r * NEST_R);
        }
    }

    #[test]
    fn a_dash_kills_a_light_monster_and_scores() {
        let mut game = playing();
        game.monsters.push(Monster {
            kind: Kind::Runner,
            pos: game.player.pos + V2::new(0.0, -game.r * 0.05),
            dir: V2::new(0.0, 1.0),
            phase: 0.0,
            hp: 1,
            radius: Kind::Runner.radius(game.r),
            hurt: 0.0,
            fleeing: 0.0,
        });
        game.update(1.0 / 60.0, Input { mov: V2::new(0.0, -1.0), dash: true, roar: false });
        game.update(1.0 / 60.0, Input { mov: V2::new(0.0, -1.0), dash: false, roar: false });
        assert!(game.monsters.is_empty(), "the dash clears a light monster");
        assert_eq!(game.score, Kind::Runner.points());
        assert_eq!(game.combo, 1);
    }

    #[test]
    fn a_heavy_monster_needs_two_hits() {
        let mut game = playing();
        let heavy = Monster {
            kind: Kind::Heavy,
            pos: game.player.pos,
            dir: V2::new(0.0, 1.0),
            phase: 0.0,
            hp: 2,
            radius: Kind::Heavy.radius(game.r),
            hurt: 0.0,
            fleeing: 0.0,
        };
        game.monsters.push(heavy);
        game.update(1.0 / 60.0, Input { mov: V2::new(0.0, 1.0), dash: true, roar: false });
        assert_eq!(game.monsters.len(), 1);
        assert_eq!(game.monsters[0].hp, 1);
        assert!(game.score == 0, "a hit that does not kill scores nothing");
    }

    #[test]
    fn walking_into_a_monster_costs_her_footing_not_an_egg() {
        let mut game = playing();
        game.monsters.push(Monster {
            kind: Kind::Runner,
            pos: game.player.pos,
            dir: V2::new(0.0, 1.0),
            phase: 0.0,
            hp: 1,
            radius: Kind::Runner.radius(game.r),
            hurt: 0.0,
            fleeing: 0.0,
        });
        game.update(1.0 / 60.0, Input::default());
        assert_eq!(game.eggs, HEARTS);
        assert!(game.player.stun > 0.0);
        assert_eq!(game.monsters.len(), 1);
    }

    #[test]
    fn a_monster_reaching_the_nest_costs_one_egg_and_the_shield_holds_the_next() {
        let mut game = playing();
        for _ in 0..2 {
            game.monsters.push(Monster {
                kind: Kind::Runner,
                pos: V2::new(0.0, game.r * 0.12),
                dir: V2::new(0.0, -1.0),
                phase: 0.0,
                hp: 1,
                radius: Kind::Runner.radius(game.r),
                hurt: 0.0,
                fleeing: 0.0,
            });
        }
        game.update(1.0 / 60.0, Input::default());
        assert_eq!(game.eggs, HEARTS - 1, "one egg, however many arrive together");
        assert!(game.monsters.is_empty());
        assert!(game.shield > 0.0);
    }

    #[test]
    fn the_run_ends_after_three_hits() {
        let mut game = playing();
        for _ in 0..3 {
            game.monsters.push(Monster {
                kind: Kind::Runner,
                pos: V2::new(0.0, game.r * 0.1),
                dir: V2::new(0.0, -1.0),
                phase: 0.0,
                hp: 1,
                radius: Kind::Runner.radius(game.r),
                hurt: 0.0,
                fleeing: 0.0,
            });
            game.update(1.0 / 60.0, Input::default());
            game.shield = 0.0;
        }
        assert_eq!(game.eggs, 0);
        assert_eq!(game.state, State::Over);
    }

    #[test]
    fn the_roar_needs_a_full_meter_and_clears_what_it_reaches() {
        let mut game = playing();
        assert!(!game.roar_ready());
        game.roar = 0.0;
        game.monsters.push(Monster {
            kind: Kind::Runner,
            pos: game.player.pos + V2::new(game.r * 0.2, 0.0),
            dir: V2::new(-1.0, 0.0),
            phase: 0.0,
            hp: 1,
            radius: Kind::Runner.radius(game.r),
            hurt: 0.0,
            fleeing: 0.0,
        });
        game.update(1.0 / 60.0, Input { mov: V2::new(0.0, 0.0), dash: false, roar: true });
        assert_eq!(game.monsters.len(), 1, "an empty meter roars nothing");

        game.roar = 1.0;
        game.monsters[0].pos = game.player.pos + V2::new(game.r * 0.25, 0.0);
        game.update(1.0 / 60.0, Input { mov: V2::new(0.0, 0.0), dash: false, roar: true });
        assert!(game.monsters.is_empty(), "a full meter clears the monsters around her");
        assert_eq!(game.roar, 0.0);
    }

    #[test]
    fn kills_fill_the_meter_and_the_combo_lets_go_after_a_pause() {
        let mut game = playing();
        game.roar = 0.0;
        game.monsters.push(Monster {
            kind: Kind::Runner,
            pos: game.player.pos,
            dir: V2::new(0.0, 1.0),
            phase: 0.0,
            hp: 1,
            radius: Kind::Runner.radius(game.r),
            hurt: 0.0,
            fleeing: 0.0,
        });
        game.update(1.0 / 60.0, Input { mov: V2::new(0.0, 1.0), dash: true, roar: false });
        assert!(game.roar > 0.0);
        assert_eq!(game.combo, 1);
        step(&mut game, COMBO_WINDOW + 0.3, Input::default());
        assert_eq!(game.combo, 0);
    }

    #[test]
    fn the_wave_climbs_with_time() {
        let mut game = playing();
        assert_eq!(game.wave, 1);
        step_clear(&mut game, WAVE_SECONDS + 1.0);
        assert_eq!(game.wave, 2);
        step_clear(&mut game, WAVE_SECONDS);
        assert_eq!(game.wave, 3);
    }

    #[test]
    fn the_dino_stays_on_the_arena() {
        let mut game = playing();
        step(&mut game, 6.0, Input { mov: V2::new(1.0, 1.0), dash: false, roar: false });
        assert!(game.player.pos.len() <= game.r * 0.951);
    }

    #[test]
    fn a_new_run_keeps_the_best_score() {
        let mut game = Game::new(3, 250);
        game.start(3);
        assert_eq!(game.best, 250);
        assert_eq!(game.score, 0);
        assert_eq!(game.eggs, HEARTS);
    }

    #[test]
    fn the_same_seed_spawns_the_same_monsters() {
        let mut a = playing();
        let mut b = playing();
        step(&mut a, 12.0, Input::default());
        step(&mut b, 12.0, Input::default());
        assert_eq!(a.monsters.len(), b.monsters.len());
        for (left, right) in a.monsters.iter().zip(b.monsters.iter()) {
            assert_eq!(left.kind, right.kind);
            assert!((left.pos.x - right.pos.x).abs() < 0.001);
        }
    }
}
