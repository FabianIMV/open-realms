// ============================================================================
// R-25 PASTEL REVERIE: a daydream that never quite ends. Pastel skies, lone
// doors standing in the fields, empty playgrounds and kiddie pools, old
// television sets floating in the air.
//  - X blinks. The world has two layers that swap every time you blink:
//      * the waking layer (WAKE tiles, the Floatie Tellies and Pool Duckies)
//        is there while your eyes are open;
//      * the dream layer (DREAM tiles, the Daydream Moths and Doorlings) is
//        there while they're closed.
//    The other layer is only a faint picture you walk through, and its
//    critters can't touch you (nor you them). A cell that would turn solid
//    around you waits until you step out of it.
//  - Y plants your memory door where you stand. Press Y again anywhere and
//    you step through it, back to the door; press it next to the door and
//    you fold it up.
//  - The Dreaming Set, a giant old television, drifts under a walkway of
//    dreams in the far meadow and spits static. It only exists in the waking
//    world: close your eyes, climb the dream steps onto the walkway, stand
//    over it and open your eyes. You drop right onto it. After every drop it
//    dashes away to the other side; in its fury it drifts faster and spits
//    three sparks at a time.
// ============================================================================

use crate::types::*;

use super::RealmEvent;

/// Frames between two blinks
pub const BLINK_COOL: i32 = 14;
/// Frames between two uses of the memory door
pub const DOOR_COOL: i32 = 24;
/// The Dreaming Set's meadow: arena columns and floor row
pub const ARENA_L: i32 = 303;
pub const ARENA_R: i32 = 345;
pub const ARENA_FLOOR: i32 = 74;
/// The walkway of dreams over the Dreaming Set (row and columns)
pub const WALK_ROW: i32 = 64;
pub const WALK_L: i32 = 314;
pub const WALK_R: i32 = 334;
/// Size of the Dreaming Set and the height it floats at (top edge)
pub const SET_W: f32 = 80.0;
pub const SET_H: f32 = 64.0;
pub const SET_Y: f32 = (WALK_ROW + 1) as f32 * TS + 6.0;
/// Drifting speed, frames between two sparks (phase 1, phase 2) and the
/// speed of its dash after a drop
pub const SET_SPEED: [f32; 2] = [1.3, 2.0];
pub const SET_SHOT: [i32; 2] = [110, 80];
pub const SET_DASH: f32 = 5.0;
/// Speed of a static spark
pub const SPARK_V: f32 = 2.6;

/// Critters of the waking world (faint while your eyes are closed)
pub fn is_waking_critter(k: EnemyKind) -> bool {
    matches!(k, EnemyKind::FloatieTelly | EnemyKind::PoolDucky)
}

/// Critters of the dream (faint while your eyes are open)
pub fn is_dream_critter(k: EnemyKind) -> bool {
    matches!(k, EnemyKind::DaydreamMoth | EnemyKind::Doorling)
}

impl RealmWorld {
    /// Is critter `idx` only a faint picture right now?
    pub(crate) fn reverie_faint(&self, idx: usize) -> bool {
        if self.realm != RealmId::Reverie {
            return false;
        }
        let k = self.enemies[idx].kind;
        if self.deep > 0 {
            // 3.54: nobody follows you into the dream under the dream
            is_waking_critter(k) || is_dream_critter(k)
        } else if self.eyes_closed {
            is_waking_critter(k)
        } else {
            is_dream_critter(k)
        }
    }

    /// Opens (`closed` = false) or closes your eyes: the two layers swap.
    /// `loud` plays the sound and the sparkles.
    pub fn set_eyes(&mut self, events: &mut Vec<RealmEvent>, closed: bool, loud: bool) {
        if self.realm != RealmId::Reverie || self.eyes_closed == closed {
            return;
        }
        self.eyes_closed = closed;
        self.deep = 0;
        self.blink_pending.clear();
        // (turns solid from, to) and (turns faint from, to)
        let (solid_from, solid_to, faint_from, faint_to) = if closed {
            (tile::DREAM_FAINT, tile::DREAM_SOLID, tile::WAKE_SOLID, tile::WAKE_FAINT)
        } else {
            (tile::WAKE_FAINT, tile::WAKE_SOLID, tile::DREAM_SOLID, tile::DREAM_FAINT)
        };
        let rows = self.play_rows();
        for idx in 0..self.cols * rows {
            let t = self.tiles[idx];
            let (c, r) = ((idx % self.cols) as i32, (idx / self.cols) as i32);
            if t == faint_from {
                self.set_tile(c, r, faint_to);
            } else if t == solid_from {
                if self.player_overlaps_cell(idx) {
                    // It never shuts you in: it turns solid once you step out
                    self.blink_pending.push(idx);
                } else {
                    self.set_tile(c, r, solid_to);
                }
            }
        }
        if loud {
            let (x, y) = (self.pcx(), self.player.y + 6.0);
            if closed {
                self.fx(fxk::SPARKLE, x, y, fxc::PURPLE, 10);
                events.push(RealmEvent::Sfx("blink_close"));
            } else {
                self.fx(fxk::SPARKLE, x, y, fxc::PINK, 10);
                events.push(RealmEvent::Sfx("blink_open"));
            }
        }
    }

    /// X: blink
    pub(super) fn blink_tool(&mut self, events: &mut Vec<RealmEvent>) {
        if self.blink_cool > 0 {
            return;
        }
        self.blink_cool = BLINK_COOL;
        self.blinks += 1;
        if self.deep > 0 {
            self.deep_wake(events);
            return;
        }
        let closed = !self.eyes_closed;
        self.set_eyes(events, closed, true);
        // 3.54: keep X pressed and you sink deeper (`update_deep`)
        self.deep_hold = if closed { 0 } else { -1 };
    }

    /// Wakes you up without a sound (respawn and fast travel)
    pub(crate) fn reverie_wake(&mut self) {
        if self.realm != RealmId::Reverie {
            return;
        }
        let mut ev = Vec::new();
        self.set_eyes(&mut ev, false, false);
    }

    /// Where the memory door stands (bottom centre), if it's planted
    pub fn door_pos(&self) -> Option<(f32, f32)> {
        (self.door_c >= 0).then(|| (self.door_c as f32 * TS + TS * 0.5, self.door_r as f32 * TS))
    }

    /// Are you standing at the memory door?
    pub fn at_door(&self) -> bool {
        self.door_pos().is_some_and(|(x, y)| {
            (self.pcx() - x).abs() < 40.0 && (self.player.y + self.player.h - y).abs() < 40.0
        })
    }

    /// Y: plants the memory door, folds it up, or steps through it
    pub(super) fn door_tool(&mut self, events: &mut Vec<RealmEvent>) {
        if self.door_cool > 0 {
            return;
        }
        self.door_cool = DOOR_COOL;
        let (px, foot) = (self.pcx(), self.player.y + self.player.h);
        let Some((dx, dy)) = self.door_pos() else {
            // Plant it: only standing on firm ground
            if !self.player.on_ground || self.player.swimming || self.player.climbing {
                self.text(px, self.player.y - 12.0, "PLANT IT ON THE GROUND", fxc::WHITE);
                events.push(RealmEvent::Sfx("goal_locked"));
                return;
            }
            self.door_c = (px / TS).floor() as i32;
            self.door_r = (foot / TS).round() as i32;
            let (x, y) = self.door_pos().unwrap();
            self.fx(fxk::SPARKLE, x, y - 24.0, fxc::PINK, 14);
            self.text(x, y - 56.0, "MEMORY DOOR", fxc::PINK);
            events.extend([RealmEvent::Sfx("door_plant"), RealmEvent::Haptic("light")]);
            return;
        };
        if self.at_door() {
            // Fold it up
            self.door_c = -1;
            self.door_r = -1;
            self.fx(fxk::SPARKLE, dx, dy - 24.0, fxc::SKY, 10);
            self.text(dx, dy - 56.0, "FOLDED", fxc::SKY);
            events.push(RealmEvent::Sfx("door_fold"));
            return;
        }
        // Step through it: there must be room for you on the other side
        let (w, h) = (self.player.w, self.player.h);
        let (nx, ny) = (dx - w * 0.5, dy - h);
        let (c0, c1) = ((nx / TS).floor() as i32, ((nx + w - 1.0) / TS).floor() as i32);
        let (r0, r1) = ((ny / TS).floor() as i32, ((ny + h - 1.0) / TS).floor() as i32);
        let blocked = (c0..=c1).any(|c| (r0..=r1).any(|r| self.solid_at(c, r)));
        if blocked {
            self.text(px, self.player.y - 12.0, "THE DOOR IS BLOCKED!", fxc::WHITE);
            events.push(RealmEvent::Sfx("goal_locked"));
            return;
        }
        self.fx(fxk::SPARKLE, px, foot - 20.0, fxc::PINK, 12);
        self.fail_trial();
        self.fishing = None;
        let p = &mut self.player;
        p.x = nx;
        p.y = ny;
        p.vx = 0.0;
        p.vy = 0.0;
        p.slamming = false;
        p.dash_timer = 0;
        p.drill_up = 0;
        p.hooked = false;
        p.climbing = false;
        p.stuck = StuckState::None;
        p.invuln = p.invuln.max(30);
        self.camera_x = self.pcx() - 320.0;
        self.camera_y = self.pcy() - 190.0;
        self.door_trips += 1;
        self.fx(fxk::RING, dx, dy - 20.0, fxc::PINK, 16);
        events.extend([RealmEvent::Sfx("door_through"), RealmEvent::Haptic("medium")]);
    }

    // ------------------------------------------------------------------
    // Critters
    // ------------------------------------------------------------------

    /// Floatie Telly: an old television that bobs around its spot and spits
    /// a slow spark of static at you when you come close
    pub(super) fn telly_step(&mut self, events: &mut Vec<RealmEvent>, idx: usize, dx: f32, dy: f32) {
        let mut shot: Option<(f32, f32, f32, f32)> = None;
        {
            let e = &mut self.enemies[idx];
            e.on_ground = false;
            e.vy = 0.0;
            let t = e.tick as f32;
            let tx = e.home_x + (t * 0.02).cos() * 40.0;
            let ty = e.home_y + (t * 0.045).sin() * 14.0;
            e.x += ((tx - e.x) * 0.06).clamp(-1.6, 1.6);
            e.y += ((ty - e.y) * 0.06).clamp(-1.4, 1.4);
            if dx.abs() > 4.0 {
                e.dir = dx.signum();
            }
            let near = dx.abs() < 230.0 && dy.abs() < 200.0;
            match e.state {
                1 => {
                    // The screen fills with static...
                    e.timer += 1;
                    if e.timer >= 26 {
                        let (cx, cy) = (e.x + e.w * 0.5, e.y + e.h * 0.5);
                        let d = dx.hypot(dy).max(1.0);
                        shot = Some((cx, cy, dx / d * SPARK_V, dy / d * SPARK_V));
                        e.state = 0;
                        e.timer = -120;
                    }
                }
                _ => {
                    if e.timer < 0 {
                        e.timer += 1;
                    }
                    if near && e.timer >= 0 && e.hurt_timer == 0 {
                        e.state = 1;
                        e.timer = 0;
                    }
                }
            }
        }
        if let Some((x, y, vx, vy)) = shot {
            self.spawn_enemy_shot(ProjectileKind::StaticSpark, x, y, vx, vy, paint::NONE);
            events.push(RealmEvent::Sfx("telly_static"));
        }
    }

    /// Pool Ducky: a rubber duck that waddles about and hops at you with a
    /// squeak
    pub(super) fn ducky_step(&mut self, events: &mut Vec<RealmEvent>, idx: usize, dx: f32, dy: f32) {
        let mut squeak = false;
        let speed = {
            let e = &mut self.enemies[idx];
            match e.state {
                1 => {
                    // In the air: it lands and rests a little
                    e.timer += 1;
                    if e.on_ground && e.timer > 4 {
                        e.state = 0;
                        e.timer = -70;
                    }
                    2.6
                }
                _ => {
                    if e.timer < 0 {
                        e.timer += 1;
                    }
                    if e.timer >= 0 && e.hurt_timer == 0 && e.on_ground && dx.abs() < 150.0 && dy.abs() < 50.0 {
                        if dx.abs() > 4.0 {
                            e.dir = dx.signum();
                        }
                        e.state = 1;
                        e.timer = 0;
                        e.vy = -6.5;
                        e.on_ground = false;
                        squeak = true;
                    }
                    0.6
                }
            }
        };
        if squeak {
            events.push(RealmEvent::Sfx("ducky_squeak"));
        }
        self.walker_step(idx, speed);
    }

    /// Daydream Moth: flutters around its spot and drifts after you, in
    /// lazy loops, when you come close
    pub(super) fn moth_step(&mut self, idx: usize, dx: f32, dy: f32) {
        let e = &mut self.enemies[idx];
        e.on_ground = false;
        e.vy = 0.0;
        let t = e.tick as f32;
        let (cx, cy) = (e.x + e.w * 0.5, e.y + e.h * 0.5);
        let (hx, hy) = (e.home_x + e.w * 0.5, e.home_y + e.h * 0.5);
        let near = dx.abs() < 220.0 && dy.abs() < 160.0 && (cx - hx).abs() < 200.0 && (cy - hy).abs() < 160.0;
        let (tx, ty) = if near && e.hurt_timer == 0 {
            (cx + dx + (t * 0.09).sin() * 26.0, cy + dy - 10.0 + (t * 0.13).cos() * 18.0)
        } else {
            (hx + (t * 0.03).cos() * 48.0, hy + (t * 0.06).sin() * 20.0)
        };
        let sp = if near { 1.3 } else { 1.0 };
        e.x += ((tx - cx) * 0.05).clamp(-sp, sp);
        e.y += ((ty - cy) * 0.05).clamp(-sp, sp);
        let vx = tx - cx;
        if vx.abs() > 2.0 {
            e.dir = vx.signum();
        }
    }

    /// Doorling: a little door on legs. It creaks, swings open and charges
    /// at you
    pub(super) fn doorling_step(&mut self, events: &mut Vec<RealmEvent>, idx: usize, dx: f32, dy: f32) {
        let mut creak = false;
        let speed = {
            let e = &mut self.enemies[idx];
            match e.state {
                1 => {
                    // Creaking...
                    e.timer -= 1;
                    if e.timer <= 0 {
                        e.state = 2;
                        e.timer = 36;
                    }
                    0.0
                }
                2 => {
                    // ...and charging
                    e.timer -= 1;
                    if e.timer <= 0 || e.hurt_timer > 0 {
                        e.state = 0;
                        e.timer = -80;
                    }
                    3.4
                }
                _ => {
                    if e.timer < 0 {
                        e.timer += 1;
                    }
                    if e.timer >= 0 && e.hurt_timer == 0 && e.on_ground && dx.abs() < 130.0 && dy.abs() < 40.0 {
                        e.dir = if dx.abs() > 2.0 { dx.signum() } else { e.dir };
                        e.state = 1;
                        e.timer = 20;
                        creak = true;
                    }
                    0.5
                }
            }
        };
        if creak {
            events.push(RealmEvent::Sfx("doorling_creak"));
        }
        self.walker_step(idx, speed);
    }

    // ------------------------------------------------------------------
    // The Dreaming Set
    // ------------------------------------------------------------------

    fn set_bounds(&self, w: f32) -> (f32, f32) {
        (WALK_L as f32 * TS, (WALK_R + 1) as f32 * TS - w)
    }

    fn update_dreaming_set(&mut self, events: &mut Vec<RealmEvent>) {
        let Some(g0) = self.guardian.as_ref() else {
            return;
        };
        if g0.kind != GuardianKind::DreamingSet || !g0.active || g0.defeated {
            return;
        }
        let mut g = g0.clone();
        let ph = if g.phase == 2 { 1 } else { 0 };
        let (px, py) = (self.pcx(), self.pcy());
        let (lo, hi) = self.set_bounds(g.w);
        g.vy = 0.0;
        g.on_ground = false;
        g.y = SET_Y + (self.frame as f32 * 0.06).sin() * 3.0;
        let mut sparks: Vec<(f32, f32, f32, f32)> = Vec::new();
        match g.state {
            1 => {
                // Dashes away after a drop, to the side farther from it
                if g.state_timer <= 1 {
                    let mid = (lo + hi) * 0.5;
                    self.set_dir = if g.x < mid { 1.0 } else { -1.0 };
                }
                g.x = (g.x + self.set_dir * SET_DASH).clamp(lo, hi);
                if g.x <= lo || g.x >= hi || g.state_timer > 90 {
                    g.state = 0;
                    g.state_timer = 0;
                    self.set_dir = -self.set_dir;
                }
            }
            _ => {
                // Drifts from one end of its walkway to the other
                g.x += self.set_dir * SET_SPEED[ph];
                if g.x <= lo {
                    g.x = lo;
                    self.set_dir = 1.0;
                } else if g.x >= hi {
                    g.x = hi;
                    self.set_dir = -1.0;
                }
                let (gx, gy) = (g.x + g.w * 0.5, g.y + g.h * 0.75);
                let close = (px - gx).abs() < 460.0 && (py - gy).abs() < 320.0;
                if close && g.state_timer > 0 && g.state_timer % SET_SHOT[ph] == 0 {
                    let (ddx, ddy) = (px - gx, py - gy);
                    let a = ddy.atan2(ddx);
                    let spread: &[f32] = if ph == 1 { &[-0.35, 0.0, 0.35] } else { &[0.0] };
                    for s in spread {
                        sparks.push((gx, gy, (a + s).cos() * SPARK_V, (a + s).sin() * SPARK_V));
                    }
                }
            }
        }
        g.vx = self.set_dir;
        self.guardian = Some(g);
        if !sparks.is_empty() {
            for (x, y, vx, vy) in sparks {
                self.spawn_enemy_shot(ProjectileKind::StaticSpark, x, y, vx, vy, paint::NONE);
            }
            events.push(RealmEvent::Sfx("set_static"));
        }
    }

    pub(super) fn update_reverie(&mut self, events: &mut Vec<RealmEvent>) {
        if self.realm != RealmId::Reverie {
            return;
        }
        if self.blink_cool > 0 {
            self.blink_cool -= 1;
        }
        if self.door_cool > 0 {
            self.door_cool -= 1;
        }
        // Cells waiting for you to step out of them
        if !self.blink_pending.is_empty() {
            let (closed, deep) = (self.eyes_closed, self.deep > 0);
            let pending = std::mem::take(&mut self.blink_pending);
            for idx in pending {
                let to = match self.tiles[idx] {
                    tile::DREAM_FAINT if closed => tile::DREAM_SOLID,
                    tile::WAKE_FAINT if !closed || deep => tile::WAKE_SOLID,
                    _ => continue,
                };
                if self.player_overlaps_cell(idx) {
                    self.blink_pending.push(idx);
                    continue;
                }
                let (c, r) = ((idx % self.cols) as i32, (idx / self.cols) as i32);
                self.set_tile(c, r, to);
            }
        }
        // Static sparks crackle as they float
        if self.frame % 5 == 0 {
            let sparks: Vec<(f32, f32)> = self
                .projectiles
                .iter()
                .filter(|p| p.kind == ProjectileKind::StaticSpark)
                .map(|p| (p.x, p.y))
                .take(6)
                .collect();
            for (x, y) in sparks {
                self.fx(fxk::SPARKLE, x, y, fxc::WHITE, 1);
            }
        }
        self.update_dreaming_set(events);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gen::build_realm_world;

    pub const REVERIE_LEVEL: usize = 24;

    fn idle(w: &mut RealmWorld, n: usize) {
        for _ in 0..n {
            w.step(RealmInput::default(), 760.0, 360.0);
        }
    }

    fn press(w: &mut RealmWorld, input: RealmInput) {
        w.step(input, 760.0, 360.0);
        w.step(RealmInput::default(), 760.0, 360.0);
    }

    /// Puts the player with its centre on column `c`, its feet on row `foot`
    fn put(w: &mut RealmWorld, c: f32, foot: i32) {
        w.player.x = c * TS - w.player.w * 0.5;
        w.player.y = foot as f32 * TS - w.player.h;
        w.player.vx = 0.0;
        w.player.vy = 0.0;
        w.player.on_ground = true;
        w.player.invuln = 600;
        w.camera_x = w.player.x - 380.0;
        w.camera_y = w.player.y - 180.0;
        idle(w, 3);
    }

    fn reverie() -> RealmWorld {
        let mut w = build_realm_world(REVERIE_LEVEL);
        idle(&mut w, 5);
        w
    }

    fn no_enemies(w: &mut RealmWorld) {
        for e in w.enemies.iter_mut() {
            e.alive = false;
            e.respawn_timer = 1_000_000;
        }
    }

    fn x_btn() -> RealmInput {
        RealmInput { fire: true, ..Default::default() }
    }

    fn y_btn() -> RealmInput {
        RealmInput { spin: true, ..Default::default() }
    }

    fn blink(w: &mut RealmWorld) {
        w.blink_cool = 0;
        w.player.invuln = 600;
        press(w, x_btn());
    }

    fn door(w: &mut RealmWorld) {
        w.door_cool = 0;
        w.player.invuln = 600;
        press(w, y_btn());
        idle(w, 2);
    }

    fn walk(w: &mut RealmWorld, right: bool, n: usize) {
        let mut i = RealmInput::default();
        if right {
            i.right = true;
        } else {
            i.left = true;
        }
        for _ in 0..n {
            w.player.invuln = 600;
            w.step(i, 760.0, 360.0);
        }
    }

    fn count(w: &RealmWorld, t: u8) -> usize {
        w.tiles.iter().filter(|&&v| v == t).count()
    }

    fn first(w: &RealmWorld, k: EnemyKind) -> usize {
        w.enemies.iter().position(|e| e.kind == k && !e.arena).expect("critter")
    }

    #[test]
    fn the_map_has_its_pieces() {
        let w = build_realm_world(REVERIE_LEVEL);
        assert_eq!(w.realm, RealmId::Reverie);
        assert!(!w.eyes_closed);
        assert!(count(&w, tile::DREAM_FAINT) > 40, "dream steps");
        assert!(count(&w, tile::WAKE_SOLID) > 20, "waking walls");
        assert_eq!(count(&w, tile::DREAM_SOLID), 0);
        assert_eq!(count(&w, tile::WAKE_FAINT), 0);
        assert!(count(&w, tile::CHECKER) > 100);
        for k in [EnemyKind::FloatieTelly, EnemyKind::PoolDucky, EnemyKind::DaydreamMoth, EnemyKind::Doorling] {
            assert!(w.enemies.iter().filter(|e| e.kind == k && !e.arena).count() >= 4, "{:?}", k);
        }
        let g = w.guardian.as_ref().unwrap();
        assert_eq!(g.kind, GuardianKind::DreamingSet);
        assert_eq!((g.w, g.h), (SET_W, SET_H));
        // It floats under the walkway of dreams
        for c in WALK_L..=WALK_R {
            assert_eq!(w.tile_at(c, WALK_ROW), tile::DREAM_FAINT);
        }
        assert!(g.x >= WALK_L as f32 * TS && g.x + g.w <= (WALK_R + 1) as f32 * TS);
        assert!(w.door_pos().is_none());
    }

    #[test]
    fn blinking_swaps_the_layers() {
        let mut w = reverie();
        no_enemies(&mut w);
        let (dream, wake) = (count(&w, tile::DREAM_FAINT), count(&w, tile::WAKE_SOLID));
        put(&mut w, 30.5, 74);
        blink(&mut w);
        assert!(w.eyes_closed);
        assert_eq!(count(&w, tile::DREAM_SOLID), dream);
        assert_eq!(count(&w, tile::WAKE_FAINT), wake);
        assert_eq!(w.blinks, 1);
        // Too soon to blink again
        press(&mut w, x_btn());
        assert!(w.eyes_closed);
        idle(&mut w, BLINK_COOL as usize);
        press(&mut w, x_btn());
        assert!(!w.eyes_closed);
        assert_eq!(count(&w, tile::DREAM_FAINT), dream);
        assert_eq!(count(&w, tile::WAKE_SOLID), wake);
        assert_eq!(w.blinks, 2);
    }

    #[test]
    fn the_hedge_fades_when_you_close_your_eyes() {
        let mut w = reverie();
        no_enemies(&mut w);
        put(&mut w, 97.5, 74);
        walk(&mut w, true, 50);
        assert!(w.pcx() < 100.0 * TS, "the waking hedge stops you");
        blink(&mut w);
        walk(&mut w, true, 50);
        assert!(w.pcx() > 102.0 * TS, "with your eyes closed you walk through it");
    }

    #[test]
    fn a_layer_never_shuts_you_in() {
        let mut w = reverie();
        no_enemies(&mut w);
        let mut ev = Vec::new();
        // Stand inside a dream step and close your eyes
        put(&mut w, 120.5, 74);
        w.player.y = 73.0 * TS - w.player.h + 8.0;
        let idx = 72 * w.cols + 120;
        assert!(w.player_overlaps_cell(idx));
        w.set_eyes(&mut ev, true, false);
        assert_eq!(w.tiles[idx], tile::DREAM_FAINT, "waits for you");
        assert!(w.blink_pending.contains(&idx));
        put(&mut w, 94.0, 74);
        idle(&mut w, 2);
        assert_eq!(w.tiles[idx], tile::DREAM_SOLID, "solid once you step out");
        assert!(w.blink_pending.is_empty());
        // The waking hedge around you waits too
        put(&mut w, 100.5, 74);
        w.set_eyes(&mut ev, false, false);
        assert!(!w.eyes_closed);
        assert_eq!(w.tile_at(100, 73), tile::WAKE_FAINT);
        put(&mut w, 95.5, 74);
        idle(&mut w, 2);
        assert_eq!(w.tile_at(100, 73), tile::WAKE_SOLID);
    }

    #[test]
    fn dream_stairs_lead_up_with_your_eyes_closed() {
        let mut w = reverie();
        no_enemies(&mut w);
        // Eyes open: the stairs are only a picture
        put(&mut w, 62.5, 72);
        idle(&mut w, 30);
        assert!(w.player.y + w.player.h > 73.0 * TS, "fell through");
        // Eyes closed: they hold you
        put(&mut w, 59.5, 74);
        blink(&mut w);
        put(&mut w, 62.5, 72);
        idle(&mut w, 30);
        assert!((w.player.y + w.player.h - 72.0 * TS).abs() < 1.0, "standing on a step");
        // Opening your eyes drops you
        blink(&mut w);
        idle(&mut w, 30);
        assert!(w.player.y + w.player.h > 73.0 * TS);
    }

    #[test]
    fn critters_live_in_one_layer() {
        let mut w = reverie();
        let (t, m) = (first(&w, EnemyKind::FloatieTelly), first(&w, EnemyKind::DaydreamMoth));
        assert!(!w.reverie_faint(t) && w.reverie_faint(m));
        put(&mut w, 30.5, 74);
        blink(&mut w);
        assert!(w.reverie_faint(t) && !w.reverie_faint(m));
        // A faint critter can't be hurt
        let mut ev = Vec::new();
        let hp = w.enemies[t].hp;
        w.enemies[t].hurt_timer = 0;
        w.player.x = w.enemies[t].x;
        w.player.y = w.enemies[t].y - w.player.h - 2.0;
        w.player.vy = 6.0;
        w.player.on_ground = false;
        idle(&mut w, 2);
        assert_eq!(w.enemies[t].hp, hp, "you can't stomp a picture");
        // Beating a dream critter counts
        w.damage_enemy(&mut ev, m, 99, 1.0);
        assert!(!w.enemies[m].alive);
        assert_eq!(w.dream_critters, 1);
    }

    #[test]
    fn critters_attack() {
        // Telly spits static, the ducky hops, the moth follows, the doorling charges
        let mut w = reverie();
        let t = first(&w, EnemyKind::FloatieTelly);
        let mut fired = false;
        for _ in 0..200 {
            let e = w.enemies[t].clone();
            w.player.x = e.x + 60.0;
            w.player.y = e.y + 80.0;
            w.player.invuln = 600;
            idle(&mut w, 1);
            fired |= w.projectiles.iter().any(|p| p.kind == ProjectileKind::StaticSpark);
        }
        assert!(fired, "the telly spits static");
        let mut w = reverie();
        let d = first(&w, EnemyKind::PoolDucky);
        let mut hopped = false;
        for _ in 0..200 {
            let e = w.enemies[d].clone();
            w.player.x = e.home_x + 80.0;
            w.player.y = e.home_y + e.h - w.player.h;
            w.player.invuln = 600;
            idle(&mut w, 1);
            hopped |= w.enemies[d].state == 1;
        }
        assert!(hopped, "the ducky hops");
        let mut w = reverie();
        put(&mut w, 30.5, 74);
        blink(&mut w);
        let m = first(&w, EnemyKind::DaydreamMoth);
        let start = w.enemies[m].clone();
        for _ in 0..90 {
            w.player.x = start.x + 150.0;
            w.player.y = start.y + 40.0;
            w.player.invuln = 600;
            w.blink_cool = 99;
            idle(&mut w, 1);
        }
        assert!(w.enemies[m].x > start.x + 20.0, "the moth drifts after you");
        let mut w = reverie();
        put(&mut w, 30.5, 74);
        blink(&mut w);
        let dl = first(&w, EnemyKind::Doorling);
        let mut charged = false;
        for _ in 0..200 {
            let e = w.enemies[dl].clone();
            w.player.x = e.x + e.w * 0.5 + 90.0;
            w.player.y = e.y + e.h - w.player.h;
            w.player.invuln = 600;
            idle(&mut w, 1);
            charged |= w.enemies[dl].state == 2;
        }
        assert!(charged, "the doorling charges");
    }

    #[test]
    fn the_memory_door_plants_takes_you_back_and_folds() {
        let mut w = reverie();
        no_enemies(&mut w);
        put(&mut w, 30.5, 74);
        door(&mut w);
        assert_eq!((w.door_c, w.door_r), (30, 74));
        put(&mut w, 90.5, 74);
        door(&mut w);
        assert!((w.pcx() - 30.5 * TS).abs() < 2.0, "back at the door");
        assert_eq!(w.door_trips, 1);
        assert!(w.door_pos().is_some(), "the door stays");
        door(&mut w);
        assert!(w.door_pos().is_none(), "folded");
        // Only on the ground
        put(&mut w, 30.5, 74);
        w.player.y -= 60.0;
        w.player.on_ground = false;
        w.door_cool = 0;
        press(&mut w, y_btn());
        assert!(w.door_pos().is_none());
        // A blocked door: a dream wall grew where it stands
        put(&mut w, 120.5, 74);
        door(&mut w);
        w.door_r = 73;
        put(&mut w, 30.5, 74);
        blink(&mut w);
        let before = w.pcx();
        door(&mut w);
        assert!((w.pcx() - before).abs() < 1.0, "blocked");
    }

    #[test]
    fn the_nap_room_has_a_way_back_up() {
        let mut w = reverie();
        no_enemies(&mut w);
        // Down the wishing well
        put(&mut w, 204.6, 86);
        assert!(w.solid_at(204, 86));
        blink(&mut w);
        // Up the dream steps
        for r in [84, 82, 80, 78, 76, 74] {
            climb(&mut w);
            assert!((w.player.y + w.player.h - r as f32 * TS).abs() < 1.0, "on the step at row {r}");
        }
        walk(&mut w, true, 20);
        assert!(w.pcx() > 217.0 * TS && (w.player.y + w.player.h - 74.0 * TS).abs() < 1.0, "out of the well");
        // Or the door you planted before you jumped
        put(&mut w, 204.5, 74);
        blink(&mut w);
        assert!(!w.eyes_closed);
        door(&mut w);
        put(&mut w, 209.5, 86);
        door(&mut w);
        assert!((w.player.y + w.player.h - 74.0 * TS).abs() < 1.0, "back up top");
    }

    /// A short jump up and to the right, onto the next dream step
    fn climb(w: &mut RealmWorld) {
        // From the left end of a step to the left end of the next one
        let mut c = (w.pcx() / TS).floor() as i32;
        let foot = ((w.player.y + w.player.h) / TS).round() as i32;
        if w.tile_at(c, foot) == tile::DREAM_SOLID && w.tile_at(c - 1, foot) == tile::DREAM_SOLID {
            c -= 1;
        }
        w.player.x = c as f32 * TS + 2.0;
        w.player.vx = 0.0;
        let up = RealmInput { jump: true, ..Default::default() };
        let go = RealmInput { right: true, jump: true, ..Default::default() };
        for i in 0..60 {
            w.player.invuln = 600;
            w.step(if i < 3 { up } else if i < 22 { go } else { RealmInput::default() }, 760.0, 360.0);
            if i > 8 && w.player.on_ground {
                break;
            }
        }
        idle(w, 2);
    }

    /// One running hop to the right, blinking at the top of the jump
    fn hop(w: &mut RealmWorld, blink_mid: bool) {
        let go = RealmInput { right: true, ..Default::default() };
        let jump = RealmInput { right: true, jump: true, ..Default::default() };
        w.player.invuln = 600;
        w.step(jump, 760.0, 360.0);
        for i in 0..80 {
            w.player.invuln = 600;
            if blink_mid && i == 10 {
                w.blink_cool = 0;
                w.step(RealmInput { right: true, fire: true, ..Default::default() }, 760.0, 360.0);
            } else {
                w.step(if i < 4 { jump } else { go }, 760.0, 360.0);
            }
            if i > 12 && w.player.on_ground {
                break;
            }
        }
        idle(w, 2);
    }

    #[test]
    fn the_blinking_bridge_is_crossed_by_blinking_in_mid_air() {
        let mut w = reverie();
        no_enemies(&mut w);
        put(&mut w, 248.5, 74);
        hop(&mut w, true);
        assert!(w.eyes_closed && w.player.on_ground, "on the first dream slab");
        assert!((w.player.y + w.player.h - 74.0 * TS).abs() < 1.0);
        put(&mut w, 255.6, 74);
        hop(&mut w, true);
        assert!(!w.eyes_closed && w.player.on_ground, "on the second waking slab");
        assert!((w.player.y + w.player.h - 74.0 * TS).abs() < 1.0);
        let c = (w.pcx() / TS) as i32;
        assert!((258..=263).contains(&c), "landed at {c}");
        // Without blinking you fall into the ditch
        let mut w = reverie();
        no_enemies(&mut w);
        put(&mut w, 248.5, 74);
        let hp = w.player.hp;
        w.player.invuln = 0;
        let go = RealmInput { right: true, jump: true, ..Default::default() };
        w.step(go, 760.0, 360.0);
        let mut low = false;
        for _ in 0..80 {
            w.step(RealmInput { right: true, ..Default::default() }, 760.0, 360.0);
            low |= w.player.y + w.player.h > 75.0 * TS;
        }
        assert!(low || w.player.hp < hp, "fell through the dream slab");
    }

    #[test]
    fn the_hallway_balcony_and_the_slide_tower_are_climbed() {
        let mut w = reverie();
        no_enemies(&mut w);
        // Up the dream steps of the hallway, then open your eyes in mid-air
        put(&mut w, 272.5, 74);
        blink(&mut w);
        for (c, r) in [(276.5, 72), (278.5, 70), (280.5, 68)] {
            put(&mut w, c - 1.4, r + 2);
            hop(&mut w, false);
            assert!((w.player.y + w.player.h - r as f32 * TS).abs() < 1.0, "on the step at row {r}");
            let _ = c;
        }
        put(&mut w, 282.4, 66);
        hop(&mut w, true);
        assert!(!w.eyes_closed);
        assert!((w.player.y + w.player.h - 64.0 * TS).abs() < 1.0, "on the waking balcony");
        // The slide tower: the top step reaches it
        let mut w = reverie();
        no_enemies(&mut w);
        put(&mut w, 110.5, 74);
        blink(&mut w);
        put(&mut w, 132.6, 60);
        hop(&mut w, false);
        assert!((w.player.y + w.player.h - 58.0 * TS).abs() < 1.0, "on top of the slide tower");
    }

    fn wake(w: &mut RealmWorld) {
        no_enemies(w);
        if let Some(g) = w.guardian.as_mut() {
            g.active = true;
            g.state = 0;
            g.state_timer = 0;
            g.x = g.home_x;
            g.y = g.home_y;
        }
        idle(w, 2);
        assert!(w.guardian.as_ref().unwrap().active);
    }

    /// Stands over the Set on the walkway with your eyes closed, then opens them
    fn drop_on_set(w: &mut RealmWorld) {
        if !w.eyes_closed {
            blink(w);
        }
        let g = w.guardian.as_ref().unwrap().clone();
        let c = (g.x + g.w * 0.5) / TS;
        put(w, c, WALK_ROW);
        w.player.invuln = 600;
        {
            // Hold it still under you
            let g = w.guardian.as_mut().unwrap();
            g.state = 0;
        }
        blink(w);
        assert!(!w.eyes_closed);
        idle(w, 12);
    }

    #[test]
    fn a_dream_cant_touch_the_set() {
        let mut w = reverie();
        wake(&mut w);
        let hp = w.guardian.as_ref().unwrap().hp;
        put(&mut w, 30.5, 74);
        blink(&mut w);
        assert!(w.eyes_closed);
        let g = w.guardian.as_ref().unwrap().clone();
        w.player.x = g.x + g.w * 0.5 - w.player.w * 0.5;
        w.player.y = g.y - w.player.h - 6.0;
        w.player.vy = 6.0;
        w.player.on_ground = false;
        w.player.invuln = 600;
        idle(&mut w, 3);
        assert_eq!(w.guardian.as_ref().unwrap().hp, hp, "you fall right through it");
        // A dash (or anything but a drop) doesn't hurt it either
        let mut ev = Vec::new();
        put(&mut w, 30.5, 74);
        blink(&mut w);
        assert!(!w.eyes_closed);
        w.damage_guardian(&mut ev, 1, None);
        assert_eq!(w.guardian.as_ref().unwrap().hp, hp);
    }

    #[test]
    fn the_set_can_be_beaten() {
        let mut w = reverie();
        wake(&mut w);
        for round in 0..12 {
            if w.guardian.as_ref().unwrap().defeated {
                break;
            }
            drop_on_set(&mut w);
            idle(&mut w, 100);
            assert!(round < 11, "the Set should have fallen");
        }
        assert!(w.guardian.as_ref().unwrap().defeated, "beaten");
        assert!(w.set_drops >= 4);
    }

    #[test]
    fn the_set_dashes_away_and_spits_static_in_its_fury() {
        let mut w = reverie();
        wake(&mut w);
        let x0 = w.guardian.as_ref().unwrap().x;
        drop_on_set(&mut w);
        assert_eq!(w.set_drops, 1);
        idle(&mut w, 60);
        let x1 = w.guardian.as_ref().unwrap().x;
        assert!((x1 - x0).abs() > 100.0, "it dashed away");
        let mut w = reverie();
        wake(&mut w);
        w.guardian.as_mut().unwrap().phase = 2;
        let mut most = 0;
        for _ in 0..300 {
            put(&mut w, 320.5, ARENA_FLOOR);
            most = most.max(w.projectiles.iter().filter(|p| p.kind == ProjectileKind::StaticSpark).count());
        }
        assert!(most >= 3, "three sparks at a time");
    }

    #[test]
    fn travel_save_and_old_saves() {
        let mut w = reverie();
        no_enemies(&mut w);
        put(&mut w, 30.5, 74);
        door(&mut w);
        blink(&mut w);
        assert!(w.eyes_closed);
        w.door_trips = 3;
        w.dream_critters = 2;
        w.set_drops = 1;
        let blinks = w.blinks;
        let save = w.to_save_string();
        let mut w2 = build_realm_world(REVERIE_LEVEL);
        assert!(w2.apply_save(&save));
        assert_eq!((w2.blinks, w2.door_trips, w2.dream_critters, w2.set_drops), (blinks, 3, 2, 1));
        assert!(!w2.eyes_closed, "you load awake");
        assert_eq!(count(&w2, tile::DREAM_SOLID), 0);
        assert_eq!(count(&w2, tile::WAKE_FAINT), 0);
        assert!(w2.door_pos().is_none(), "the door isn't saved");
        // Fast travel opens your eyes
        assert!(w.teleport_to_shrine(0));
        assert!(!w.eyes_closed);
        assert_eq!(count(&w, tile::DREAM_SOLID), 0);
        // An old save (without the new key) loads with the counters at zero
        let old: String = save.split('\n').filter(|l| !l.starts_with("ensueno=")).collect::<Vec<_>>().join("\n");
        let mut w3 = build_realm_world(REVERIE_LEVEL);
        assert!(w3.apply_save(&old));
        assert_eq!((w3.blinks, w3.door_trips), (0, 0));
    }
}
