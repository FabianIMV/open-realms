// ============================================================================
// Block Magnet (3.51), only in R-1: an "admin" power with its own button (bit
// 1024). While it is on Rumbo flies on his own, through anything, to the next
// block that can be broken, and smashes everything around him. Hard blocks
// (gems, crystal, ore, stone) pull more than dirt, and the longer the streak,
// the wider the hole. The arrows only steer it.
//
// 3.52: hold the button and it smashes while you hold it, and every block
// shakes the phone (more the harder it is). A tap leaves it on by itself:
// another tap, or A, turns it off.
//
// The pause menu puts back every block of the realm (bit 2048), so nobody can
// ruin a saved game with it. It never breaks the ground under shrines,
// villagers, chests, doors, totems, the portal or the guardian. Nothing here is
// saved: the holes are ordinary changed tiles.
// ============================================================================

use crate::types::*;

/// A press up to this long is a tap: it stays on by itself
const TAP: i32 = 18;
/// Turned on again this soon, the streak goes on
const STREAK_KEEP: u64 = 240;
/// Frames between two sounds, bursts of sparks and "+orbs" texts. A phone can't
/// keep up with one of each per block
const SOUND_GAP: u64 = 10;
const SPARK_GAP: u64 = 4;
const TEXT_GAP: u64 = 20;
/// Rows that come back on each frame of the rebuild
const REBUILD_ROWS: i32 = 4;
/// Pixels per frame
const SPEED: f32 = 10.0;

/// How many tiles closer a block feels because of what it is made of
/// (`None`: it can't be broken)
fn pull(t: u8) -> Option<f32> {
    match t {
        tile::GEM_VEIN | tile::CRYSTAL => Some(5.0),
        tile::ORE => Some(4.0),
        tile::STONE | tile::BRICK | tile::CRACKED | tile::VEIN => Some(2.5),
        tile::BUILT => Some(0.0),
        _ if tile_hardness(t, true) != i32::MAX => Some(0.0),
        _ => None,
    }
}

impl RealmWorld {
    /// Reads the button. Called once per step, before the rest of the input.
    pub(super) fn smash_button(&mut self, events: &mut Vec<RealmEvent>, input: RealmInput) {
        if self.realm != RealmId::Roots {
            return;
        }
        let pressed = input.smash && !self.smash.prev;
        let released = !input.smash && self.smash.prev;
        self.smash.prev = input.smash;
        let at_home = self.home_room_at(self.pcx(), self.pcy()) >= 0;
        if input.rebuild && !self.cleared && self.player.death_timer == 0 && self.smash.rebuild < 0 {
            self.smash_rebuild(events, at_home);
            return;
        }
        if self.cleared || self.player.death_timer > 0 || at_home {
            self.smash.hold = -1;
            self.smash.on = false;
            return;
        }
        if self.smash.on && input.jump && !self.prev_jump {
            // The A that stops it doesn't jump too
            self.prev_jump = true;
            self.smash_stop(events);
        }
        if pressed && self.smash.rebuild < 0 {
            // It starts at once. When it was already on, letting go turns it off
            self.smash.hold = if self.smash.on { TAP } else { 0 };
            if !self.smash.on {
                self.smash_start(events);
            }
            self.smash.held = true;
        }
        if input.smash && self.smash.hold >= 0 {
            self.smash.hold += 1;
        }
        if released && self.smash.hold >= 0 {
            self.smash.held = false;
            if self.smash.on && self.smash.hold > TAP {
                self.smash_stop(events);
            }
            self.smash.hold = -1;
        }
    }

    fn smash_start(&mut self, events: &mut Vec<RealmEvent>) {
        self.smash_mark_floors();
        self.smash.target = None;
        if self.smash.ended == 0 || self.frame > self.smash.ended + STREAK_KEEP {
            self.smash.count = 0;
        }
        self.smash.orbs = 0;
        self.smash.on = true;
        self.fishing = None;
        let p = &mut self.player;
        p.climbing = false;
        p.slamming = false;
        p.gliding = false;
        p.stuck = StuckState::None;
        p.dash_timer = 0;
        p.drill_up = 0;
        let (x, y) = (self.pcx(), self.pcy());
        self.fx(fxk::RING, x, y, fxc::GOLD, 18);
        self.show_hint("BLOCK MAGNET! Hold SMASH to feel every block • tap it and it goes on its own • arrows steer", 260);
        events.extend([RealmEvent::Sfx("magnet_launch"), RealmEvent::Haptic("heavy")]);
    }

    /// Turns it off and leaves the player where there is room to stand
    fn smash_stop(&mut self, events: &mut Vec<RealmEvent>) {
        self.smash_tell_orbs();
        self.smash.on = false;
        self.smash.held = false;
        self.smash.hold = -1;
        self.smash.ended = self.frame;
        self.smash.target = None;
        self.smash_make_room();
        self.player.vx = 0.0;
        self.player.vy = 0.0;
        self.player.invuln = self.player.invuln.max(60);
        let n = self.smash.count;
        self.show_hint(&format!("{} blocks smashed!", n), 200);
        events.extend([RealmEvent::Sfx("slam"), RealmEvent::Haptic("medium")]);
    }

    /// Marks the ground that has to stay for the realm to keep working
    fn smash_mark_floors(&mut self) {
        let mut keep = vec![false; self.cols * self.rows];
        let mut spots: Vec<(f32, f32, i32)> = Vec::new();
        spots.extend(self.shrines.iter().map(|s| (s.x, s.y, 2)));
        spots.extend(self.npcs.iter().map(|s| (s.x, s.y, 1)));
        spots.extend(self.chests.iter().map(|s| (s.x, s.y, 1)));
        spots.extend(self.trials.iter().map(|s| (s.x, s.y, 1)));
        spots.extend(self.brawls.iter().map(|s| (s.x, s.y, 1)));
        spots.extend(self.fishing_spots.iter().map(|s| (s.x, s.y, 1)));
        spots.extend(self.sunflowers.iter().map(|s| (s.x, s.y, 0)));
        spots.extend(self.home.doors.iter().map(|&(x, y)| (x, y, 1)));
        spots.push((self.portal_x, self.portal_y, 2));
        spots.push((self.gong_x, self.gong_y, 1));
        if let Some(g) = &self.guardian {
            // The whole floor of its fight
            spots.push((g.home_x + g.w * 0.5, g.home_y + g.h, 9));
        }
        for (x, y, half) in spots {
            let (c, r) = ((x / TS).floor() as i32, (y / TS).round() as i32);
            for cc in (c - half).max(0)..=(c + half).min(self.cols as i32 - 1) {
                if r >= 0 && r < self.rows as i32 {
                    keep[r as usize * self.cols + cc as usize] = true;
                }
            }
        }
        self.smash.keep = keep;
    }

    /// How much the block of a cell pulls (`None`: there is nothing to break)
    fn smash_pull(&self, c: i32, r: i32) -> Option<f32> {
        if c <= 0 || r <= 0 || c >= self.cols as i32 - 1 || r >= self.rows as i32 - 1 {
            return None;
        }
        let i = r as usize * self.cols + c as usize;
        if self.tiles[i] == tile::AIR {
            return None;
        }
        let pull = pull(self.tiles[i])?;
        if self.smash.keep.get(i) == Some(&true) || self.home_protects(c, r) {
            return None;
        }
        Some(pull)
    }

    /// The next block: the closest one, with the hard ones feeling closer.
    /// `steer`: the arrows, which only take blocks on that side if there are any.
    fn smash_next(&self, steer: (f32, f32)) -> Option<(i32, i32)> {
        let (pc, pr) = (self.pcx() / TS - 0.5, self.pcy() / TS - 0.5);
        let steering = steer != (0.0, 0.0);
        let len = steer.0.hypot(steer.1).max(1.0);
        for steered in [true, false] {
            if steered && !steering {
                continue;
            }
            // Look near first: the whole map only when there is nothing around
            for reach in [9, 24, 64, i32::MAX / 4] {
                let (c, r) = (pc.round() as i32, pr.round() as i32);
                let (c0, c1) = ((c - reach).max(1), (c + reach).min(self.cols as i32 - 2));
                let (r0, r1) = ((r - reach).max(1), (r + reach).min(self.rows as i32 - 2));
                let mut best = None;
                let mut best_cost = f32::MAX;
                for rr in r0..=r1 {
                    for cc in c0..=c1 {
                        let Some(pull) = self.smash_pull(cc, rr) else { continue };
                        let (dx, dy) = (cc as f32 - pc, rr as f32 - pr);
                        let d = dx.hypot(dy);
                        if steered && dx * steer.0 + dy * steer.1 < 0.5 * d * len {
                            continue;
                        }
                        if d - pull < best_cost {
                            best_cost = d - pull;
                            best = Some((cc, rr));
                        }
                    }
                }
                if best.is_some() {
                    return best;
                }
            }
        }
        None
    }

    /// Tiles around Rumbo that break: it grows with the streak
    pub fn smash_radius(&self) -> i32 {
        match self.smash.count {
            0..=149 => 1,
            150..=599 => 2,
            600..=1999 => 3,
            _ => 4,
        }
    }

    /// One step of flying and smashing (instead of the usual physics)
    pub(super) fn update_smash(&mut self, events: &mut Vec<RealmEvent>, input: RealmInput) {
        let steer = (
            input.right as i32 as f32 - input.left as i32 as f32,
            input.down as i32 as f32 - input.up as i32 as f32,
        );
        let gone = match self.smash.target {
            Some((c, r)) => self.smash_pull(c, r).is_none(),
            None => true,
        };
        if gone || steer != self.smash.steer {
            self.smash.steer = steer;
            self.smash.target = self.smash_next(steer);
        }
        let Some((tc, tr)) = self.smash.target else {
            self.smash_stop(events);
            self.show_hint("Nothing left to break! PAUSE has a button to rebuild the realm", 300);
            return;
        };
        let (dx, dy) = (tc as f32 * TS + 16.0 - self.pcx(), tr as f32 * TS + 16.0 - self.pcy());
        let d = dx.hypot(dy);
        let k = if d > SPEED { SPEED / d } else { 1.0 };
        let p = &mut self.player;
        p.vx = dx * k;
        p.vy = dy * k;
        p.x += p.vx;
        p.y += p.vy;
        if p.vx.abs() > 0.5 {
            p.facing = p.vx.signum();
        }
        p.on_ground = false;
        p.swimming = false;
        p.climbing = false;
        p.slamming = false;
        p.hooked = false;
        p.stuck = StuckState::None;
        p.oxygen = p.max_oxygen;
        p.drilling = 6;
        self.smash_around(events);

        // Critters in the way go flying
        let (px, py) = (self.pcx(), self.pcy());
        if self.frame % 6 == 0 {
            for i in 0..self.enemies.len() {
                let e = &self.enemies[i];
                let (ex, ey) = (e.x + e.w * 0.5, e.y + e.h * 0.5);
                if e.alive && (ex - px).hypot(ey - py) < 44.0 && !self.enemy_dormant(i) {
                    self.damage_enemy(events, i, 3, if ex >= px { 1.0 } else { -1.0 });
                }
            }
        }
    }

    fn smash_around(&mut self, events: &mut Vec<RealmEvent>) {
        let (c, r) = ((self.pcx() / TS).floor() as i32, (self.pcy() / TS).floor() as i32);
        let reach = self.smash_radius();
        let mut broke = 0;
        let orbs_before = self.orbs;
        // The hardest one gives the sparks and the vibration
        let mut top = (-1.0, tile::AIR, 0.0, 0.0);
        for rr in r - reach..=r + reach {
            for cc in c - reach..=c + reach {
                // Round corners from 5x5 up
                if reach > 1 && (cc - c).abs() + (rr - r).abs() > reach + 1 {
                    continue;
                }
                let Some(pull) = self.smash_pull(cc, rr) else { continue };
                let i = rr as usize * self.cols + cc as usize;
                let t = self.tiles[i];
                self.set_tile(cc, rr, tile::AIR);
                self.set_paint(cc, rr, paint::NONE);
                self.tile_damage[i] = 0;
                broke += 1;
                if pull > top.0 {
                    top = (pull, t, cc as f32 * TS + 16.0, rr as f32 * TS + 16.0);
                }
                match t {
                    tile::VEIN | tile::GEM_VEIN => self.vein_reward(events, t, cc, rr),
                    tile::CRYSTAL => {
                        self.orbs += 3;
                        self.score += 150;
                    }
                    tile::ORE => {
                        self.orbs += 1;
                        self.score += 50;
                    }
                    _ => {}
                }
            }
        }
        self.smash.orbs += self.orbs - orbs_before;
        if self.frame >= self.smash.told + TEXT_GAP {
            self.smash_tell_orbs();
        }
        if broke == 0 {
            return;
        }
        self.smash.count += broke;
        self.drill_breaks += broke;
        self.player.blocks = (self.player.blocks + broke).min(self.player.max_blocks);
        let held = self.smash.held;
        self.shake = self.shake.max(if held { 3.0 } else { 2.0 });
        let (pull, t, x, y) = top;
        let gems = pull >= 4.0;
        if self.frame >= self.smash.spark + SPARK_GAP {
            self.smash.spark = self.frame;
            self.fx(fxk::DEBRIS, x, y, super::tools::tile_fx(t), 6 + broke.min(6) as u8);
            if gems {
                self.fx(fxk::SPARKLE, x, y, fxc::GOLD, 4);
            }
        }
        if self.frame >= self.smash.sound + SOUND_GAP {
            self.smash.sound = self.frame;
            events.push(RealmEvent::Sfx(if gems { "gem" } else { "break_block" }));
        }
        // With the button held you feel what breaks; on its own, just a hum
        let (gap, buzz) = match (held, pull) {
            (true, p) if p >= 4.0 => (5, "heavy"),
            (true, p) if p > 0.0 => (5, "rigid"),
            (true, _) => (5, "medium"),
            (false, p) if p >= 4.0 => (8, "medium"),
            _ => (8, "light"),
        };
        if self.frame >= self.smash.buzz + gap {
            self.smash.buzz = self.frame;
            events.push(RealmEvent::Haptic(buzz));
        }
    }

    /// One text for all the orbs since the last one
    fn smash_tell_orbs(&mut self) {
        if self.smash.orbs <= 0 {
            return;
        }
        let (x, y) = (self.pcx(), self.player.y - 26.0);
        self.text(x, y, &format!("+{} ●", self.smash.orbs), fxc::GOLD);
        self.smash.orbs = 0;
        self.smash.told = self.frame;
    }

    /// Starts to put back every block the map had
    fn smash_rebuild(&mut self, events: &mut Vec<RealmEvent>, at_home: bool) {
        self.smash.on = false;
        self.smash.held = false;
        self.smash.hold = -1;
        self.smash.target = None;
        self.smash.rebuild = self.rows as i32 - 1;
        if !at_home {
            self.smash_go_to_shrine();
        }
        self.show_hint("The realm is whole again!", 220);
        events.extend([RealmEvent::Sfx("portal"), RealmEvent::Haptic("success")]);
    }

    /// A few rows per frame, from the bottom up
    pub(super) fn update_smash_rebuild(&mut self) {
        if self.smash.rebuild < 0 {
            return;
        }
        for r in (self.smash.rebuild - REBUILD_ROWS + 1).max(0)..=self.smash.rebuild {
            for c in 0..self.cols as i32 {
                let i = r as usize * self.cols + c as usize;
                let was = self.pristine_tiles[i];
                // The shoot that grew out of the Vein Cave when its plug broke
                let shoot = self.tiles[i] == tile::VINE
                    && was == tile::AIR
                    && self.pristine_tiles.get(i + self.cols) == Some(&tile::VEIN);
                if self.tiles[i] != was && (pull(was).is_some() || shoot) {
                    self.set_tile(c, r, was);
                    self.tile_damage[i] = 0;
                }
            }
        }
        self.smash.rebuild -= REBUILD_ROWS;
        if self.smash.rebuild < 0 {
            self.smash.rebuild = -1;
            // Nobody stays inside a block
            if !self.smash_fits(self.player.x, self.player.y) {
                self.smash_go_to_shrine();
            }
            for i in 0..self.enemies.len() {
                let e = &self.enemies[i];
                let (c, r) = (((e.x + e.w * 0.5) / TS) as i32, ((e.y + e.h * 0.5) / TS) as i32);
                if self.solid_at(c, r) {
                    let e = &mut self.enemies[i];
                    e.x = e.home_x;
                    e.y = e.home_y;
                    e.vx = 0.0;
                    e.vy = 0.0;
                }
            }
        }
    }

    fn smash_go_to_shrine(&mut self) {
        let s = &self.shrines[self.respawn_shrine];
        let (x, y) = (s.x - self.player.w * 0.5 + 26.0, s.y - self.player.h);
        let p = &mut self.player;
        p.x = x;
        p.y = y;
        p.vx = 0.0;
        p.vy = 0.0;
        p.climbing = false;
        p.slamming = false;
        p.last_safe_x = x;
        p.last_safe_y = y;
        p.invuln = p.invuln.max(60);
        self.camera_x = self.pcx() - 320.0;
        self.camera_y = self.pcy() - 190.0;
    }

    fn smash_fits(&self, x: f32, y: f32) -> bool {
        let (w, h) = (self.player.w, self.player.h);
        let (c0, c1) = ((x / TS).floor() as i32, ((x + w - 0.1) / TS).floor() as i32);
        let (r0, r1) = ((y / TS).floor() as i32, ((y + h - 0.1) / TS).floor() as i32);
        (r0..=r1).all(|r| (c0..=c1).all(|c| !self.solid_at(c, r)))
    }

    /// It flies through anything: when it stops inside something solid, the
    /// player moves to the closest free cell
    fn smash_make_room(&mut self) {
        if self.smash_fits(self.player.x, self.player.y) {
            return;
        }
        let (c, r) = ((self.pcx() / TS).floor() as i32, (self.pcy() / TS).floor() as i32);
        let base = self.home.base_rows as i32;
        for reach in 0i32..14 {
            for dr in -reach..=reach {
                for dc in -reach..=reach {
                    if dr.abs().max(dc.abs()) != reach || c + dc < 2 || c + dc > self.cols as i32 - 3 {
                        continue;
                    }
                    if r + dr < 1 || r + dr >= base {
                        continue;
                    }
                    let x = (c + dc) as f32 * TS + (TS - self.player.w) * 0.5;
                    let y = (r + dr + 1) as f32 * TS - self.player.h;
                    if self.smash_fits(x, y) {
                        self.player.x = x;
                        self.player.y = y;
                        return;
                    }
                }
            }
        }
        self.smash_go_to_shrine();
    }
}
