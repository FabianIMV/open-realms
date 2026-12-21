// ============================================================================
// R-32 SHADOW PLAYHOUSE: an old theatre after closing time, where the
// shadows of the scenery are solid.
//  - X lights the lamp in the left wing, Y the lamp in the right wing (only
//    one burns at a time). Press the same button again and the house lights
//    come up instead: no lamp, no shadows.
//  - Every cardboard prop casts its shadow away from the lamp: a band as tall
//    as the prop, a few cells long. You stand on shadows (they're one-way:
//    you jump up through them), and they grow and shrink one cell at a time.
//  - A paper screen is a wall while it's lit; where a shadow falls on it, it
//    goes dark and you walk right through. A screen never closes on you.
//  - Critters: shadow hounds (they only exist while a lamp burns), stage
//    rats, marionettes on their strings and spotlight moths (they flutter
//    toward the lamp).
//  - The Grand Marionette dances over its stage on its strings. Stomps do
//    nothing while it's lit; drop a shadow over it and its strings go slack:
//    it slumps to the boards and can be stomped.
// ============================================================================

use crate::types::*;

use super::RealmEvent;

/// Frames between two lamp changes
pub const LAMP_COOL: i32 = 16;
/// Frames per cell while shadows grow or shrink
pub const SHADOW_STEP: u64 = 2;
/// The stage floor of the playhouse, and the arena of the Grand Marionette
pub const G: i32 = 74;
pub const ARENA_L: i32 = 236;
pub const ARENA_R: i32 = 281;
/// The Grand Marionette: its size, how high it dances over the boards, how
/// long it stays slumped and how long its strings hold after it rises
pub const PUPPET_W: f32 = 64.0;
pub const PUPPET_H: f32 = 84.0;
pub const PUPPET_HOVER: f32 = 2.0 * TS;
pub const PUPPET_SLUMP: [i32; 2] = [210, 160];
pub const PUPPET_GRACE: i32 = 100;
/// Enemy state of a hound while the house lights are up (it fades away)
pub const FADED: u8 = 9;

/// Cells a shadow passes through (anything else stops it)
pub fn is_shadowable(t: u8) -> bool {
    matches!(t, tile::AIR | tile::SHADOW | tile::SHADOW_FILL | tile::SCREEN | tile::SCREEN_DARK)
}

fn lamp_name(l: i32) -> &'static str {
    match l {
        -1 => "LEFT LAMP",
        1 => "RIGHT LAMP",
        _ => "HOUSE LIGHTS",
    }
}

impl RealmWorld {
    // ------------------------------------------------------------------
    // X and Y: the lamps
    // ------------------------------------------------------------------

    pub(super) fn lamp_tool(&mut self, events: &mut Vec<RealmEvent>, side: i32) {
        if self.lamp_cool > 0 {
            return;
        }
        let to = if self.lamp == side { 0 } else { side };
        self.set_lamp(events, to);
        let (x, y) = (self.pcx(), self.player.y - 12.0);
        self.text(x, y, lamp_name(to), if to == 0 { fxc::CREAM } else { fxc::YELLOW });
        if self.lamp_turns <= 2 {
            let hint = match to {
                -1 => "Left lamp: every shadow falls to the RIGHT of its prop • stand on shadows • X again: house lights",
                1 => "Right lamp: every shadow falls to the LEFT of its prop • stand on shadows • Y again: house lights",
                _ => "House lights: no lamp, no shadows • X lights the left lamp, Y the right one",
            };
            self.show_hint(hint, 240);
        }
    }

    /// Changes the lamp (from X/Y or a debug command)
    pub fn set_lamp(&mut self, events: &mut Vec<RealmEvent>, to: i32) {
        let to = to.clamp(-1, 1);
        if to == self.lamp {
            return;
        }
        self.lamp = to;
        self.lamp_cool = LAMP_COOL;
        self.lamp_turns += 1;
        events.push(RealmEvent::Sfx(if to == 0 { "house_lights" } else { "lamp_click" }));
    }

    // ------------------------------------------------------------------
    // Shadows
    // ------------------------------------------------------------------

    /// The signed length each prop's shadow is heading for
    fn shadow_target(&self, k: usize) -> i32 {
        let c = &self.casters[k];
        match self.lamp {
            -1 => c.len,
            1 => -c.len,
            _ => 0,
        }
    }

    /// Whether a body covers cell (c, r)
    fn covers(x: f32, y: f32, w: f32, h: f32, c: i32, r: i32) -> bool {
        let (cx0, cy0) = (c as f32 * TS, r as f32 * TS);
        x + w > cx0 + 1.0 && x < cx0 + TS - 1.0 && y + h > cy0 + 1.0 && y < cy0 + TS - 1.0
    }

    fn cell_busy(&self, c: i32, r: i32) -> bool {
        let p = &self.player;
        if Self::covers(p.x, p.y, p.w, p.h, c, r) {
            return true;
        }
        self.enemies.iter().any(|e| e.alive && Self::covers(e.x, e.y, e.w, e.h, c, r))
    }

    /// Lays the shadows where the props' current lengths put them: cells that
    /// leave the shadow go back to air or to a lit screen (a screen waits
    /// while someone stands in it), cells that enter it darken
    fn recast_shadows(&mut self) {
        let cols = self.cols;
        // 0 lit, 1 shadow body, 2 shadow edge (the top row of a shadow)
        let mut want = std::mem::take(&mut self.shadow_mark);
        want.clear();
        want.resize(self.tiles.len(), 0);
        for k in 0..self.casters.len() {
            let Caster { c, r, w, h, cur, .. } = self.casters[k];
            if cur == 0 {
                continue;
            }
            for rr in r..r + h {
                for step in 1..=cur.abs() {
                    let cc = if cur > 0 { c + w - 1 + step } else { c - step };
                    let t = self.tile_at(cc, rr);
                    if !is_shadowable(t) {
                        break;
                    }
                    if cc > 0 && rr > 0 && (cc as usize) < cols - 1 && (rr as usize) < self.rows - 1 {
                        let i = rr as usize * cols + cc as usize;
                        let v = if rr == r { 2 } else { 1 };
                        want[i] = want[i].max(v);
                    }
                }
            }
        }
        // Cells leaving the shadow go back (a busy screen lingers); the ones
        // kept are exactly those not wanted any more, so no cell is listed twice
        let mut cells = std::mem::take(&mut self.shadow_cells);
        cells.retain(|&i| {
            if want[i] > 0 {
                return false;
            }
            let (c, r) = ((i % cols) as i32, (i / cols) as i32);
            match self.tiles[i] {
                tile::SHADOW | tile::SHADOW_FILL => {
                    self.set_tile(c, r, tile::AIR);
                    false
                }
                tile::SCREEN_DARK => {
                    if self.cell_busy(c, r) {
                        // Never shut a screen on anyone: it stays dark for now
                        true
                    } else {
                        self.set_tile(c, r, tile::SCREEN);
                        false
                    }
                }
                _ => false,
            }
        });
        self.shadow_lingering = !cells.is_empty();
        // Cells entering it (or staying in it)
        for (i, &v) in want.iter().enumerate() {
            if v == 0 {
                continue;
            }
            let (c, r) = ((i % cols) as i32, (i / cols) as i32);
            let shade = if v == 2 { tile::SHADOW } else { tile::SHADOW_FILL };
            match self.tiles[i] {
                tile::AIR | tile::SHADOW | tile::SHADOW_FILL => self.set_tile(c, r, shade),
                tile::SCREEN => self.set_tile(c, r, tile::SCREEN_DARK),
                _ => {}
            }
            if matches!(self.tiles[i], tile::SHADOW | tile::SHADOW_FILL | tile::SCREEN_DARK) {
                cells.push(i);
            }
        }
        self.shadow_cells = cells;
        self.shadow_mark = want;
    }

    /// Wipes every shadow off the map and casts them all again at once (on
    /// load, when the tiles may hold shadows of another moment)
    pub fn reset_shadows(&mut self) {
        for t in self.tiles.iter_mut() {
            match *t {
                tile::SHADOW | tile::SHADOW_FILL => *t = tile::AIR,
                tile::SCREEN_DARK => *t = tile::SCREEN,
                _ => {}
            }
        }
        self.shadow_cells.clear();
        for c in self.casters.iter_mut() {
            c.cur = 0;
        }
        self.set_shadows_now();
    }

    /// Puts every shadow where the lamp wants it, at once (on load and from a
    /// debug command)
    pub fn set_shadows_now(&mut self) {
        for k in 0..self.casters.len() {
            self.casters[k].cur = self.shadow_target(k);
        }
        self.recast_shadows();
    }

    /// Shadows grow or shrink one cell per step toward the lamp's wish; when
    /// a lamp swaps sides they shrink back to the prop first
    fn animate_shadows(&mut self, events: &mut Vec<RealmEvent>) {
        if self.frame % SHADOW_STEP != 0 {
            if self.shadow_lingering && self.frame % 6 == 0 {
                self.recast_shadows();
            }
            return;
        }
        let mut moved = false;
        for k in 0..self.casters.len() {
            let target = self.shadow_target(k);
            let cur = self.casters[k].cur;
            if cur == target {
                continue;
            }
            let next = if cur != 0 && target.signum() != cur.signum() {
                cur - cur.signum()
            } else {
                cur + (target - cur).signum()
            };
            self.casters[k].cur = next;
            moved = true;
        }
        if moved || self.shadow_lingering {
            self.recast_shadows();
        }
        if moved && self.frame % 8 == 0 {
            events.push(RealmEvent::Sfx("shadow_stretch"));
        }
    }

    // ------------------------------------------------------------------
    // Critters
    // ------------------------------------------------------------------

    /// Shadow hound: a hand-shadow dog that only exists while a lamp burns.
    /// Under the house lights it fades away (harmless, out of the way)
    pub(super) fn shadow_hound_step(&mut self, idx: usize, dx: f32, dy: f32) {
        let faded = self.lamp == 0 && !self.enemies[idx].arena;
        {
            let e = &mut self.enemies[idx];
            if faded {
                e.state = FADED;
                e.vx = 0.0;
                return;
            }
            if e.state == FADED {
                e.state = 0;
            }
            if e.hurt_timer == 0 && dx.abs() < 240.0 && dy.abs() < 70.0 && dx.abs() > 6.0 {
                e.dir = dx.signum();
            }
            if e.on_ground && e.hurt_timer == 0 && dx.abs() < 120.0 && dy < -20.0 && e.tick % 50 == 0 {
                e.vy = -8.0;
                e.on_ground = false;
            }
        }
        self.walker_step(idx, 1.7);
    }

    /// Stage rat: scurries back and forth and hops over little steps
    pub(super) fn stage_rat_step(&mut self, idx: usize, dx: f32, dy: f32) {
        {
            let e = &mut self.enemies[idx];
            if e.hurt_timer == 0 && dx.abs() < 160.0 && dy.abs() < 40.0 && e.tick % 30 == 0 {
                e.dir = dx.signum();
            }
            if e.on_ground && e.tick % 90 == 45 {
                e.vy = -4.5;
                e.on_ground = false;
            }
        }
        self.walker_step(idx, 2.1);
    }

    /// Marionette: dangles on its string over its home, bobbing, and drops
    /// at you when you pass below; then it's reeled back up
    pub(super) fn marionette_step(&mut self, events: &mut Vec<RealmEvent>, idx: usize, dx: f32, dy: f32) {
        let floor = {
            let e = &self.enemies[idx];
            let c = ((e.x + e.w * 0.5) / TS).floor() as i32;
            let mut r = ((e.home_y + e.h) / TS).floor() as i32;
            while r < self.rows as i32 - 1 && !self.solid_at(c, r) && !is_one_way(self.tile_at(c, r), false) {
                r += 1;
            }
            r as f32 * TS
        };
        let mut drop = false;
        let e = &mut self.enemies[idx];
        e.on_ground = false;
        match e.state {
            1 => {
                // Falling on its string
                e.vy = (e.vy + 0.6).min(9.0);
                e.y += e.vy;
                if e.y + e.h >= floor {
                    e.y = floor - e.h;
                    e.vy = 0.0;
                    e.state = 2;
                    e.timer = 40;
                }
            }
            2 => {
                // Clattering on the boards
                e.timer -= 1;
                if e.timer <= 0 {
                    e.state = 3;
                }
            }
            3 => {
                // Reeled back up
                e.y -= 2.0;
                if e.y <= e.home_y {
                    e.y = e.home_y;
                    e.state = 0;
                    e.timer = 60;
                }
            }
            _ => {
                e.y = e.home_y + (e.tick as f32 * 0.05).sin() * 6.0;
                if e.timer > 0 {
                    e.timer -= 1;
                } else if dx.abs() < 26.0 && dy > 0.0 && dy < 9.0 * TS && e.hurt_timer == 0 {
                    e.state = 1;
                    e.vy = 1.0;
                    drop = true;
                }
            }
        }
        if drop {
            events.push(RealmEvent::Sfx("puppet_drop"));
        }
    }

    /// Spotlight moth: flutters toward the burning lamp's side and swoops at
    /// you now and then
    pub(super) fn spot_moth_step(&mut self, idx: usize, dx: f32, dy: f32) {
        let pull = if self.enemies[idx].arena { 0.0 } else { -self.lamp as f32 };
        let e = &mut self.enemies[idx];
        e.on_ground = false;
        let t = e.tick as f32;
        if e.state == 1 {
            e.timer -= 1;
            e.x += e.vx;
            e.y += e.vy;
            if e.timer <= 0 {
                e.state = 0;
            }
            return;
        }
        let tx = e.home_x + pull * 3.0 * TS + (t * 0.04).sin() * 40.0;
        let ty = e.home_y + (t * 0.07).cos() * 18.0;
        e.x += ((tx - e.x) * 0.03).clamp(-1.8, 1.8);
        e.y += ((ty - e.y) * 0.05).clamp(-1.5, 1.5);
        e.dir = if tx > e.x { 1.0 } else { -1.0 };
        if e.tick % 150 == 75 && dx.abs() < 160.0 && dy.abs() < 140.0 && e.hurt_timer == 0 {
            let d = dx.hypot(dy).max(1.0);
            e.vx = dx / d * 3.2;
            e.vy = dy / d * 3.2;
            e.state = 1;
            e.timer = 40;
        }
    }

    /// A faded hound can't be touched
    pub(super) fn theater_contact(&self, idx: usize) -> bool {
        let e = &self.enemies[idx];
        e.kind == EnemyKind::ShadowHound && e.state == FADED
    }

    // ------------------------------------------------------------------
    // The Grand Marionette
    // ------------------------------------------------------------------

    /// Whether a shadow covers most of the Marionette's body
    fn puppet_in_shadow(&self, g: &Guardian) -> bool {
        let c0 = ((g.x + 8.0) / TS).floor() as i32;
        let c1 = ((g.x + g.w - 8.0) / TS).floor() as i32;
        let r0 = ((g.y + 8.0) / TS).floor() as i32;
        let r1 = ((g.y + g.h - 8.0) / TS).floor() as i32;
        let mut n = 0;
        let mut dark = 0;
        for r in r0..=r1 {
            for c in c0..=c1 {
                n += 1;
                if matches!(self.tile_at(c, r), tile::SHADOW | tile::SHADOW_FILL | tile::SCREEN_DARK) {
                    dark += 1;
                }
            }
        }
        n > 0 && dark * 2 >= n
    }

    fn update_puppet(&mut self, events: &mut Vec<RealmEvent>) {
        let Some(g0) = self.guardian.as_ref() else {
            return;
        };
        if g0.kind != GuardianKind::GrandMarionette || !g0.active || g0.defeated {
            return;
        }
        let mut g = g0.clone();
        let ph = if g.phase == 2 { 1 } else { 0 };
        let floor = G as f32 * TS;
        let hover = floor - PUPPET_HOVER - g.h;
        let (lo, hi) = (ARENA_L as f32 * TS + 4.0, ARENA_R as f32 * TS - g.w - 4.0);
        let px = self.pcx();
        let shadowed = self.puppet_in_shadow(&g);
        let mut sfx: Vec<&'static str> = Vec::new();
        let mut slumped = false;
        let mut sparks = false;
        match g.state {
            0 => {
                // Dancing on its strings, stepping toward you; in its fury it
                // shies away from the shadows
                g.stun = 0;
                let t = self.frame as f32;
                let mut tx = px - g.w * 0.5 + (t * 0.05).sin() * 40.0;
                if ph == 1 && self.lamp != 0 {
                    tx += self.lamp as f32 * 3.0 * TS;
                }
                let tx = tx.clamp(lo, hi);
                let speed = if ph == 1 { 2.4 } else { 1.6 };
                g.x += ((tx - g.x) * 0.05).clamp(-speed, speed);
                g.y += ((hover + (t * 0.09).sin() * 8.0 - g.y) * 0.1).clamp(-2.0, 2.0);
                self.puppet_dir = if px < g.x + g.w * 0.5 { -1.0 } else { 1.0 };
                if g.hurt_timer == 0 && g.state_timer > PUPPET_GRACE && shadowed {
                    g.state = 3;
                    g.state_timer = 0;
                    g.stun = PUPPET_SLUMP[ph];
                    g.vy = 0.0;
                    slumped = true;
                } else if g.state_timer >= if ph == 1 { 130 } else { 170 } {
                    g.state = 1;
                    g.state_timer = 0;
                    sfx.push("puppet_windup");
                }
            }
            1 => {
                // Hoisted up high before it stamps
                g.y -= 2.4;
                if g.state_timer >= 24 {
                    g.state = 2;
                    g.state_timer = 0;
                    g.vy = 4.0;
                }
            }
            2 => {
                // Stamping down on the boards
                g.vy = (g.vy + 0.9).min(14.0);
                g.y += g.vy;
                if g.y + g.h >= floor {
                    g.y = floor - g.h;
                    g.state = 4;
                    g.state_timer = 0;
                    sparks = true;
                    sfx.push("puppet_stamp");
                }
            }
            3 => {
                // Strings slack: slumped on the boards, it can be stomped
                g.vy = (g.vy + 0.6).min(10.0);
                g.y = (g.y + g.vy).min(floor - g.h);
                g.stun -= 1;
                if g.stun <= 0 {
                    g.stun = 0;
                    g.state = 4;
                    g.state_timer = 0;
                    sfx.push("puppet_rise");
                }
            }
            4 => {
                // Pulled back up on its strings
                g.stun = 0;
                g.y -= 2.0;
                if g.y <= hover {
                    g.y = hover;
                    g.state = 0;
                    g.state_timer = 0;
                }
            }
            _ => {
                g.state = 0;
                g.state_timer = 0;
            }
        }
        let (gx, gy) = (g.x + g.w * 0.5, g.y + g.h);
        self.guardian = Some(g);
        if slumped {
            self.puppet_slumps += 1;
            self.shake = self.shake.max(4.0);
            self.text(gx, gy - PUPPET_H - 12.0, "STRINGS SLACK!", fxc::PURPLE);
            self.fx(fxk::DUST, gx, gy, fxc::CREAM, 12);
            events.extend([RealmEvent::Sfx("puppet_slump"), RealmEvent::Haptic("heavy")]);
            if self.puppet_slumps == 1 {
                self.show_hint("In the shadow its strings go slack! Stomp it before it's pulled back up", 260);
            }
        }
        if sparks {
            self.shake = self.shake.max(5.0);
            let n = if ph == 1 { 3 } else { 2 };
            for k in 0..n {
                let dir = if k % 2 == 0 { 1.0 } else { -1.0 };
                let sp = 2.6 + (k / 2) as f32 * 1.2;
                self.spawn_enemy_shot(ProjectileKind::Light, gx, gy - 10.0, dir * sp, -3.0, paint::NONE);
            }
        }
        for s in sfx {
            events.push(RealmEvent::Sfx(s));
        }
    }

    /// The Marionette is lit: stomps bounce off it
    pub fn puppet_needs_shadow(&self) -> bool {
        self.guardian
            .as_ref()
            .is_some_and(|g| g.kind == GuardianKind::GrandMarionette && g.stun <= 0)
    }

    // ------------------------------------------------------------------
    // Every frame
    // ------------------------------------------------------------------

    /// On travel and respawn the shadows don't change (the lamp is saved)
    pub(super) fn theater_reset(&mut self) {
        if self.realm != RealmId::Theater {
            return;
        }
        self.lamp_cool = 0;
    }

    pub(super) fn update_theater(&mut self, events: &mut Vec<RealmEvent>) {
        if self.realm != RealmId::Theater {
            return;
        }
        if self.lamp_cool > 0 {
            self.lamp_cool -= 1;
        }
        self.animate_shadows(events);
        self.update_puppet(events);
    }

    /// pe_debug 28: sets the lamp at once (0 left, 1 house lights, 2 right)
    /// and the shadows with it
    pub fn debug_lamp(&mut self, arg: u32) -> bool {
        if self.realm != RealmId::Theater || arg > 2 {
            return false;
        }
        self.lamp = arg as i32 - 1;
        self.lamp_cool = 0;
        self.set_shadows_now();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gen::build_realm_world;

    pub const THEATER_LEVEL: usize = 31;

    fn idle(w: &mut RealmWorld, n: usize) {
        for _ in 0..n {
            w.step(RealmInput::default(), 760.0, 360.0);
        }
    }

    fn hold(w: &mut RealmWorld, input: RealmInput, n: usize) {
        for _ in 0..n {
            w.player.invuln = 600;
            w.step(input, 760.0, 360.0);
        }
    }

    fn press(w: &mut RealmWorld, input: RealmInput) {
        w.step(input, 760.0, 360.0);
        w.step(RealmInput::default(), 760.0, 360.0);
    }

    fn put(w: &mut RealmWorld, c: f32, foot: i32, dir: f32) {
        w.player.x = c * TS - w.player.w * 0.5;
        w.player.y = foot as f32 * TS - w.player.h;
        w.player.vx = 0.0;
        w.player.vy = 0.0;
        w.player.on_ground = true;
        w.player.facing = dir;
        w.player.invuln = 600;
        w.camera_x = w.player.x - 380.0;
        w.camera_y = w.player.y - 180.0;
        idle(w, 3);
    }

    fn theater() -> RealmWorld {
        let mut w = build_realm_world(THEATER_LEVEL);
        assert_eq!(w.realm, RealmId::Theater);
        for e in w.enemies.iter_mut() {
            e.alive = false;
            e.respawn_timer = 1_000_000;
        }
        idle(&mut w, 5);
        w
    }

    fn x_btn() -> RealmInput {
        RealmInput { fire: true, ..Default::default() }
    }

    fn y_btn() -> RealmInput {
        RealmInput { spin: true, ..Default::default() }
    }

    fn right() -> RealmInput {
        RealmInput { right: true, ..Default::default() }
    }

    fn lamp_to(w: &mut RealmWorld, to: i32) {
        for _ in 0..3 {
            if w.lamp == to {
                return;
            }
            w.lamp_cool = 0;
            press(w, if to < 0 || (to == 0 && w.lamp < 0) { x_btn() } else { y_btn() });
        }
        assert_eq!(w.lamp, to);
    }

    #[test]
    fn the_left_lamp_bridges_the_orchestra_pit_and_you_walk_across() {
        let mut w = theater();
        put(&mut w, 60.5, G, 1.0);
        // No lamp: no bridge, the pit is open
        assert_eq!(w.tile_at(68, 72), tile::AIR);
        lamp_to(&mut w, -1);
        assert_eq!(w.lamp_turns, 1);
        idle(&mut w, 40);
        for c in 64..=75 {
            assert_eq!(w.tile_at(c, 72), tile::SHADOW, "the shadow's edge at {c}");
            assert_eq!(w.tile_at(c, 73), tile::SHADOW_FILL, "its body at {c}");
        }
        // Up on the wave flat and across on the shadow
        put(&mut w, 62.5, 72, 1.0);
        hold(&mut w, right(), 150);
        assert!(w.pcx() > 75.0 * TS, "walked across the pit, at {}", w.pcx() / TS);
        assert!(w.player.y + w.player.h <= G as f32 * TS + 1.0, "never fell into the pit");
        assert_eq!(w.player.hp, w.player.max_hp);
    }

    #[test]
    fn switching_lamps_shrinks_old_shadows_first_and_house_lights_clear_them() {
        let mut w = theater();
        put(&mut w, 30.5, G, 1.0);
        lamp_to(&mut w, -1);
        idle(&mut w, 40);
        let lit = w.shadow_cells.len();
        assert!(lit > 0);
        // The right lamp: the wave's shadow shrinks back toward its flat
        lamp_to(&mut w, 1);
        idle(&mut w, 6);
        assert_eq!(w.tile_at(75, 72), tile::AIR, "the far end goes first");
        assert_eq!(w.tile_at(64, 72), tile::SHADOW, "the near end is still there");
        idle(&mut w, 40);
        assert_eq!(w.tile_at(64, 72), tile::AIR);
        assert_eq!(w.tile_at(61, 72), tile::SHADOW, "now it falls to the left");
        // House lights: no shadow anywhere
        lamp_to(&mut w, 0);
        idle(&mut w, 60);
        assert!(w.shadow_cells.is_empty());
        assert!(!w.tiles.iter().any(|&t| matches!(t, tile::SHADOW | tile::SHADOW_FILL | tile::SCREEN_DARK)));
    }

    #[test]
    fn a_screen_opens_in_shadow_and_never_shuts_on_you() {
        let mut w = theater();
        put(&mut w, 82.5, G, 1.0);
        hold(&mut w, right(), 30);
        assert!(w.pcx() < 84.0 * TS, "the lit screen is a wall");
        lamp_to(&mut w, 1);
        idle(&mut w, 30);
        for r in 71..=73 {
            assert_eq!(w.tile_at(84, r), tile::SCREEN_DARK);
        }
        assert_eq!(w.tile_at(84, 70), tile::SCREEN, "the rest stays lit");
        // Stand inside the screen and put the house lights up
        put(&mut w, 84.5, G, 1.0);
        lamp_to(&mut w, 0);
        idle(&mut w, 40);
        assert_eq!(w.tile_at(84, 73), tile::SCREEN_DARK, "it waits for you");
        hold(&mut w, right(), 20);
        idle(&mut w, 20);
        assert!(w.pcx() > 85.0 * TS);
        assert_eq!(w.tile_at(84, 73), tile::SCREEN, "and closes once you're out");
        assert!(w.shadow_cells.is_empty());
    }

    #[test]
    fn you_climb_the_rigging_loft_on_shadows() {
        let mut w = theater();
        lamp_to(&mut w, -1);
        idle(&mut w, 30);
        // On the first left shadow
        put(&mut w, 121.5, 71, 1.0);
        let mut lamp = -1;
        for top in [68, 65, 62, 59, 56, 53, 50, 47, 44] {
            lamp = -lamp;
            w.lamp_cool = 0;
            // Jump and switch the lamp on the way up
            let jump = RealmInput { jump: true, ..Default::default() };
            w.step(jump, 760.0, 360.0);
            w.step(RealmInput { jump: true, fire: lamp < 0, spin: lamp > 0, ..Default::default() }, 760.0, 360.0);
            hold(&mut w, jump, 16);
            hold(&mut w, RealmInput::default(), 30);
            assert_eq!(w.lamp, lamp);
            assert!(w.player.on_ground, "landed on row {top}");
            let foot = ((w.player.y + w.player.h) / TS).round() as i32;
            assert_eq!(foot, top, "stood on the shadow at row {top}");
        }
        // And up onto the catwalk
        hold(&mut w, RealmInput { jump: true, ..Default::default() }, 18);
        hold(&mut w, RealmInput::default(), 30);
        let foot = ((w.player.y + w.player.h) / TS).round() as i32;
        assert_eq!(foot, 41, "on the catwalk");
    }

    #[test]
    fn shadow_hounds_fade_under_the_house_lights() {
        let mut w = build_realm_world(THEATER_LEVEL);
        idle(&mut w, 5);
        let h = w.enemies.iter().position(|e| e.kind == EnemyKind::ShadowHound).unwrap();
        let hc = (w.enemies[h].x / TS) as f32;
        put(&mut w, hc - 6.0, G, 1.0);
        idle(&mut w, 2);
        assert_eq!(w.enemies[h].state, FADED, "house lights at the start");
        assert!(w.theater_contact(h));
        let mut ev = Vec::new();
        w.set_lamp(&mut ev, 1);
        idle(&mut w, 2);
        assert_ne!(w.enemies[h].state, FADED);
        assert!(!w.theater_contact(h));
    }

    fn wake(w: &mut RealmWorld) {
        put(w, 250.5, G, 1.0);
        let g = w.guardian.as_mut().unwrap();
        g.active = true;
        g.state = 0;
        g.state_timer = 0;
        idle(w, 2);
    }

    fn stomp(w: &mut RealmWorld) {
        let g = w.guardian.as_ref().unwrap().clone();
        w.player.x = g.x + g.w * 0.5 - w.player.w * 0.5;
        w.player.y = g.y - w.player.h - 6.0;
        w.player.vy = 6.0;
        w.player.on_ground = false;
        w.player.invuln = 600;
        idle(w, 2);
        w.player.invuln = 600;
        idle(w, 20);
    }

    #[test]
    fn the_grand_marionette_slumps_in_a_shadow_and_only_then_takes_stomps() {
        let mut w = theater();
        wake(&mut w);
        idle(&mut w, 30);
        let hp = w.guardian.as_ref().unwrap().hp;
        stomp(&mut w);
        assert_eq!(w.guardian.as_ref().unwrap().hp, hp, "lit: the stomp bounces off");
        // Lure it to the left half and light the left lamp
        let mut slumped = false;
        for _ in 0..400 {
            put_quiet(&mut w, 243.5);
            if w.lamp != -1 {
                w.lamp_cool = 0;
                let mut ev = Vec::new();
                w.set_lamp(&mut ev, -1);
            }
            idle(&mut w, 1);
            if w.guardian.as_ref().unwrap().state == 3 {
                slumped = true;
                break;
            }
        }
        assert!(slumped, "its strings went slack");
        assert_eq!(w.puppet_slumps, 1);
        idle(&mut w, 30);
        let g = w.guardian.as_ref().unwrap();
        assert!((g.y + g.h - G as f32 * TS).abs() < 1.0, "slumped on the boards");
        assert!(g.stun > 0);
        stomp(&mut w);
        assert!(w.guardian.as_ref().unwrap().hp < hp, "a stomp lands");
        // It's pulled back up after a while
        idle(&mut w, 400);
        assert_ne!(w.guardian.as_ref().unwrap().state, 3);
    }

    fn put_quiet(w: &mut RealmWorld, c: f32) {
        w.player.x = c * TS - w.player.w * 0.5;
        w.player.y = G as f32 * TS - w.player.h;
        w.player.vx = 0.0;
        w.player.vy = 0.0;
        w.player.invuln = 600;
    }

    #[test]
    fn the_lamp_is_saved_and_shadows_are_cast_again_on_load() {
        let mut w = theater();
        lamp_to(&mut w, 1);
        idle(&mut w, 80);
        let cells = w.shadow_cells.len();
        let save = w.to_save_string();
        assert!(save.contains("teatro"));
        let mut w2 = theater();
        assert!(w2.apply_save(&save));
        assert_eq!(w2.lamp, 1);
        assert_eq!(w2.shadow_cells.len(), cells);
        assert_eq!(w2.tile_at(84, 72), tile::SCREEN_DARK);
        // Loading over a world with other shadows leaves none behind
        let mut w3 = theater();
        lamp_to(&mut w3, -1);
        idle(&mut w3, 40);
        assert!(w3.apply_save(&save));
        assert_eq!(w3.tile_at(70, 72), tile::AIR, "no stale bridge");
        assert_eq!(w3.shadow_cells.len(), cells);
    }

    #[test]
    fn debug_lamp_sets_every_shadow_at_once() {
        let mut w = theater();
        assert!(w.debug_lamp(0));
        assert_eq!(w.lamp, -1);
        assert_eq!(w.tile_at(75, 72), tile::SHADOW);
        assert!(w.debug_lamp(1));
        assert!(w.shadow_cells.is_empty());
        assert!(!w.debug_lamp(3));
    }
}
