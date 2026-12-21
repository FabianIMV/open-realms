// ============================================================================
// R-34 BOOMERANG SAVANNA: golden grass, acacias and a wooden boomerang that
// always comes back.
//  - X throws the boomerang forward, Y throws it up. It flies out, turns and
//    comes back to your hand (one in the air at a time). It turns back early
//    when it hits something solid.
//  - On its way it lights the sun totems (each one opens its reed gates for
//    good), cuts ropes (a rope holding up a drawbridge lets it down), fetches
//    orbs and bonks critters.
//  - The Thunder Rhino charges back and forth across its plain. Stomps
//    bounce off its hide; cut a rope over it and the log on the rope knocks
//    it dizzy. The ropes over the plain grow back.
// ============================================================================

use crate::types::*;

use super::RealmEvent;

/// Frames between two throws, how fast the boomerang flies and for how many
/// frames before it turns back
pub const BOOM_COOL: i32 = 10;
pub const BOOM_SPEED: f32 = 8.0;
pub const BOOM_OUT: i32 = 28;
/// The plain of the Thunder Rhino
pub const G: i32 = 74;
pub const ARENA_L: i32 = 252;
pub const ARENA_R: i32 = 298;
pub const RHINO_W: f32 = 76.0;
pub const RHINO_H: f32 = 52.0;
pub const RHINO_DAZE: [i32; 2] = [220, 170];
/// Frames before a cut rope over the plain grows back with its log
pub const ROPE_REGROW: i32 = 300;

/// What a link does when its trigger is hit
pub const LINK_TOTEM: u8 = 0;
pub const LINK_BRIDGE: u8 = 1;
pub const LINK_LOG: u8 = 2;

impl RealmWorld {
    // ------------------------------------------------------------------
    // X and Y: throw the boomerang
    // ------------------------------------------------------------------

    pub(super) fn boomerang_tool(&mut self, events: &mut Vec<RealmEvent>, up: bool) {
        if self.boom_cool > 0 || self.boomerang.is_some() {
            return;
        }
        let dir = if self.player.facing < 0.0 { -1.0 } else { 1.0 };
        let (vx, vy) = if up { (0.0, -BOOM_SPEED) } else { (dir * BOOM_SPEED, 0.0) };
        self.boomerang = Some(Boomerang {
            x: self.pcx(),
            y: self.pcy() - 10.0,
            vx,
            vy,
            t: 0,
            back: false,
        });
        self.boom_cool = BOOM_COOL;
        self.boomerang_throws += 1;
        events.push(RealmEvent::Sfx("boomerang_throw"));
        if self.boomerang_throws <= 2 {
            self.show_hint("X throws the boomerang forward, Y throws it up • it lights totems, cuts ropes and fetches orbs", 260);
        }
    }

    fn update_boomerang(&mut self, events: &mut Vec<RealmEvent>) {
        let Some(mut b) = self.boomerang else {
            return;
        };
        b.t += 1;
        let (px, py) = (self.pcx(), self.pcy() - 10.0);
        if !b.back {
            b.x += b.vx;
            b.y += b.vy;
            let c = (b.x / TS).floor() as i32;
            let r = (b.y / TS).floor() as i32;
            let t = self.tile_at(c, r);
            if b.t >= BOOM_OUT {
                b.back = true;
            } else if t == tile::TOTEM || t == tile::ROPE || is_solid(t) {
                self.boomerang_hit_tile(events, c, r, t);
                b.back = true;
            }
        } else {
            // Home in on your hand, faster and faster
            let (dx, dy) = (px - b.x, py - b.y);
            let d = dx.hypot(dy).max(1.0);
            let sp = (BOOM_SPEED + b.t as f32 * 0.05).min(12.0);
            b.vx = dx / d * sp;
            b.vy = dy / d * sp;
            b.x += b.vx;
            b.y += b.vy;
            // On the way back it still cuts ropes and lights totems it crosses
            let c = (b.x / TS).floor() as i32;
            let r = (b.y / TS).floor() as i32;
            let t = self.tile_at(c, r);
            if t == tile::TOTEM || t == tile::ROPE {
                self.boomerang_hit_tile(events, c, r, t);
            }
            if d < 18.0 || b.t > 240 {
                self.boomerang = None;
                events.push(RealmEvent::Sfx("boomerang_catch"));
                return;
            }
        }
        if b.t % 8 == 0 {
            events.push(RealmEvent::Sfx("boomerang_whirr"));
        }
        self.boomerang = Some(b);
        self.boomerang_touch(events, b.x, b.y);
    }

    fn boomerang_hit_tile(&mut self, events: &mut Vec<RealmEvent>, c: i32, r: i32, t: u8) {
        let (x, y) = (c as f32 * TS + TS * 0.5, r as f32 * TS + TS * 0.5);
        match t {
            tile::TOTEM => {
                self.set_tile(c, r, tile::TOTEM_LIT);
                self.totems_lit += 1;
                self.fx(fxk::RING, x, y, fxc::YELLOW, 18);
                self.text(x, y - 16.0, "TOTEM LIT!", fxc::YELLOW);
                events.extend([RealmEvent::Sfx("totem_lit"), RealmEvent::Haptic("medium")]);
                for k in 0..self.links.len() {
                    let l = self.links[k];
                    if l.kind == LINK_TOTEM && l.c == c && l.r == r {
                        for rr in l.r0..=l.r1 {
                            for cc in l.c0..=l.c1 {
                                if self.tile_at(cc, rr) == tile::REED_GATE {
                                    self.set_tile(cc, rr, tile::AIR);
                                    self.fx(fxk::DUST, cc as f32 * TS + 16.0, rr as f32 * TS + 16.0, fxc::YELLOW, 3);
                                }
                            }
                        }
                        events.push(RealmEvent::Sfx("gate_open"));
                    }
                }
            }
            tile::ROPE => self.cut_rope(events, c, r),
            _ => {
                self.fx(fxk::SPARKLE, x, y, fxc::CREAM, 4);
                events.push(RealmEvent::Sfx("boomerang_tink"));
            }
        }
    }

    /// Cuts the whole rope through (c, r): what hung on it comes down
    fn cut_rope(&mut self, events: &mut Vec<RealmEvent>, c: i32, r: i32) {
        let mut r0 = r;
        while self.tile_at(c, r0 - 1) == tile::ROPE {
            r0 -= 1;
        }
        let mut r1 = r;
        while self.tile_at(c, r1 + 1) == tile::ROPE {
            r1 += 1;
        }
        for rr in r0..=r1 {
            self.set_tile(c, rr, tile::AIR);
        }
        self.ropes_cut += 1;
        self.fx(fxk::DEBRIS, c as f32 * TS + 16.0, r as f32 * TS + 16.0, fxc::CREAM, 6);
        events.push(RealmEvent::Sfx("rope_cut"));
        for k in 0..self.links.len() {
            let l = self.links[k];
            if l.c != c || l.r < r0 || l.r > r1 {
                continue;
            }
            match l.kind {
                LINK_BRIDGE => {
                    for rr in l.r0..=l.r1 {
                        for cc in l.c0..=l.c1 {
                            if self.tile_at(cc, rr) == tile::AIR {
                                self.set_tile(cc, rr, tile::DECK);
                            }
                        }
                    }
                    self.shake = self.shake.max(3.0);
                    events.push(RealmEvent::Sfx("bridge_drop"));
                }
                LINK_LOG => {
                    // The log under the rope falls; the rope grows back later
                    self.logs.push(FallingLog { x: c as f32 * TS + TS * 0.5, y: (r1 + 1) as f32 * TS, vy: 0.0 });
                    self.rope_regrow.push((c, r0, r1, ROPE_REGROW));
                }
                _ => {}
            }
        }
    }

    /// The boomerang at (x, y) bonks critters and fetches orbs
    fn boomerang_touch(&mut self, events: &mut Vec<RealmEvent>, x: f32, y: f32) {
        for i in 0..self.enemies.len() {
            let e = &self.enemies[i];
            if !e.alive || e.hurt_timer > 0 {
                continue;
            }
            if x > e.x - 6.0 && x < e.x + e.w + 6.0 && y > e.y - 6.0 && y < e.y + e.h + 6.0 {
                let dir = if x < e.x + e.w * 0.5 { 1.0 } else { -1.0 };
                self.damage_enemy(events, i, 1, dir);
            }
        }
        if let Some(g) = self.guardian.as_ref() {
            if g.active && !g.defeated && g.hurt_timer == 0 && x > g.x && x < g.x + g.w && y > g.y && y < g.y + g.h {
                if self.frame % 10 == 0 {
                    events.push(RealmEvent::Sfx("boomerang_tink"));
                }
            }
        }
        for idx in 0..self.pickups.len() {
            let p = &self.pickups[idx];
            if p.taken || !matches!(p.kind, PickupKind::Orb | PickupKind::BigOrb) {
                continue;
            }
            if (p.x - x).abs() < 20.0 && (p.y - y).abs() < 28.0 {
                let big = p.kind == PickupKind::BigOrb;
                let (ox, oy) = (p.x, p.y);
                self.pickups[idx].taken = true;
                self.pickups[idx].respawn_timer = self.pickups[idx].respawn;
                self.dirty_pickups.push(idx);
                let n = if big { 5 } else { 1 };
                self.orbs += n + self.lucky_bonus(n);
                self.score += if big { 100 } else { 10 };
                self.boomerang_orbs += n;
                self.fx(fxk::SPARKLE, ox, oy, fxc::SKY, 4);
                events.push(RealmEvent::Sfx(if big { "gem" } else { "coin" }));
            }
        }
    }

    // ------------------------------------------------------------------
    // Critters
    // ------------------------------------------------------------------

    /// Meerkat: pops up, looks around, then scampers and hops at you
    pub(super) fn meerkat_step(&mut self, idx: usize, dx: f32, dy: f32) {
        {
            let e = &mut self.enemies[idx];
            if e.hurt_timer == 0 && dx.abs() < 180.0 && dy.abs() < 60.0 && e.tick % 24 == 0 {
                e.dir = dx.signum();
            }
            // Stands up on its hind legs to look around now and then
            e.state = if e.tick % 160 < 40 { 1 } else { 0 };
            if e.state == 1 {
                e.vx = 0.0;
                return;
            }
            if e.on_ground && e.tick % 60 == 30 {
                e.vy = -5.5;
                e.on_ground = false;
            }
        }
        self.walker_step(idx, 2.0);
    }

    /// Hornbill: glides over the grass and swoops at you from above
    pub(super) fn hornbill_step(&mut self, idx: usize, dx: f32, dy: f32) {
        let e = &mut self.enemies[idx];
        e.on_ground = false;
        match e.state {
            1 => {
                e.x += e.vx;
                e.y += e.vy;
                e.vy -= 0.14;
                e.timer -= 1;
                if e.timer <= 0 {
                    e.state = 2;
                }
            }
            2 => {
                e.x += ((e.home_x - e.x) * 0.03).clamp(-2.0, 2.0);
                e.y += ((e.home_y - e.y) * 0.04).clamp(-2.0, 2.0);
                if (e.y - e.home_y).abs() < 3.0 {
                    e.state = 0;
                    e.timer = 80;
                }
            }
            _ => {
                let t = e.tick as f32;
                e.x = e.home_x + (t * 0.02).sin() * 60.0;
                e.y = e.home_y + (t * 0.05).sin() * 6.0;
                e.dir = if (t * 0.02).cos() > 0.0 { 1.0 } else { -1.0 };
                if e.timer > 0 {
                    e.timer -= 1;
                } else if dx.abs() < 140.0 && dy > 30.0 && dy < 240.0 && e.hurt_timer == 0 {
                    e.state = 1;
                    e.timer = 46;
                    e.dir = dx.signum();
                    e.vx = dx.signum() * 2.8;
                    e.vy = 5.0;
                }
            }
        }
    }

    /// Warthog: trots, then lowers its tusks and charges
    pub(super) fn warthog_step(&mut self, events: &mut Vec<RealmEvent>, idx: usize, dx: f32, dy: f32) {
        let mut charge = false;
        let speed = {
            let e = &mut self.enemies[idx];
            match e.state {
                1 => {
                    e.timer -= 1;
                    if e.timer <= 0 {
                        e.state = 2;
                        e.timer = 70;
                        charge = true;
                    }
                    0.0
                }
                2 => {
                    e.timer -= 1;
                    if e.timer <= 0 {
                        e.state = 0;
                    }
                    4.2
                }
                _ => {
                    if e.hurt_timer == 0 && dx.abs() < 200.0 && dy.abs() < 50.0 && e.tick % 90 == 0 {
                        e.dir = dx.signum();
                        e.state = 1;
                        e.timer = 30;
                    }
                    1.0
                }
            }
        };
        if charge {
            events.push(RealmEvent::Sfx("warthog_snort"));
        }
        if speed == 0.0 {
            self.enemies[idx].vx = 0.0;
        } else {
            self.walker_step(idx, speed);
        }
    }

    /// Termite soldier: a big-jawed termite that marches slowly (two hits)
    pub(super) fn termite_step(&mut self, idx: usize) {
        self.walker_step(idx, 0.8);
    }

    // ------------------------------------------------------------------
    // The Thunder Rhino
    // ------------------------------------------------------------------

    fn update_logs(&mut self, events: &mut Vec<RealmEvent>) {
        // Ropes over the plain grow back with a new log
        let mut k = 0;
        while k < self.rope_regrow.len() {
            self.rope_regrow[k].3 -= 1;
            if self.rope_regrow[k].3 <= 0 {
                let (c, r0, r1, _) = self.rope_regrow.swap_remove(k);
                for rr in r0..=r1 {
                    if self.tile_at(c, rr) == tile::AIR {
                        self.set_tile(c, rr, tile::ROPE);
                    }
                }
                events.push(RealmEvent::Sfx("rope_regrow"));
            } else {
                k += 1;
            }
        }
        if self.logs.is_empty() {
            return;
        }
        let floor = G as f32 * TS;
        let mut i = 0;
        while i < self.logs.len() {
            let mut l = self.logs[i];
            l.vy = (l.vy + 0.7).min(14.0);
            l.y += l.vy;
            let mut gone = false;
            if let Some(g) = self.guardian.as_ref() {
                if g.kind == GuardianKind::ThunderRhino
                    && g.active
                    && !g.defeated
                    && l.x > g.x - 20.0
                    && l.x < g.x + g.w + 20.0
                    && l.y + 12.0 > g.y
                    && l.y < g.y + g.h
                {
                    self.daze_rhino(events);
                    gone = true;
                }
            }
            if !gone && l.y + 16.0 >= floor {
                gone = true;
                self.shake = self.shake.max(3.0);
                self.fx(fxk::DUST, l.x, floor, fxc::CREAM, 10);
                events.push(RealmEvent::Sfx("log_thud"));
            }
            if gone {
                self.logs.swap_remove(i);
            } else {
                self.logs[i] = l;
                i += 1;
            }
        }
    }

    fn daze_rhino(&mut self, events: &mut Vec<RealmEvent>) {
        let Some(g) = self.guardian.as_mut() else {
            return;
        };
        if g.state == 3 {
            return;
        }
        let ph = if g.phase == 2 { 1 } else { 0 };
        g.state = 3;
        g.state_timer = 0;
        g.stun = RHINO_DAZE[ph];
        g.vx = 0.0;
        let (gx, gy) = (g.x + g.w * 0.5, g.y);
        self.rhino_drops += 1;
        self.shake = self.shake.max(6.0);
        self.text(gx, gy - 14.0, "THUNK!", fxc::YELLOW);
        self.fx(fxk::DEBRIS, gx, gy, fxc::ORANGE, 14);
        events.extend([RealmEvent::Sfx("rhino_dazed"), RealmEvent::Haptic("heavy")]);
        if self.rhino_drops == 1 {
            self.show_hint("Dizzy! Stomp it before it shakes the log off", 240);
        }
    }

    fn update_rhino(&mut self, events: &mut Vec<RealmEvent>) {
        let Some(g0) = self.guardian.as_ref() else {
            return;
        };
        if g0.kind != GuardianKind::ThunderRhino || !g0.active || g0.defeated {
            return;
        }
        let mut g = g0.clone();
        let ph = if g.phase == 2 { 1 } else { 0 };
        let floor = G as f32 * TS;
        let (lo, hi) = (ARENA_L as f32 * TS + 4.0, ARENA_R as f32 * TS - g.w - 4.0);
        let px = self.pcx();
        let mut sfx: Vec<&'static str> = Vec::new();
        g.y = floor - g.h;
        match g.state {
            0 => {
                // Trotting toward you
                g.stun = 0;
                let dir = if px < g.x + g.w * 0.5 { -1.0 } else { 1.0 };
                g.vx = dir * 1.1;
                g.x = (g.x + g.vx).clamp(lo, hi);
                self.rhino_dir = dir;
                if g.state_timer >= if ph == 1 { 70 } else { 100 } {
                    g.state = 1;
                    g.state_timer = 0;
                    sfx.push("rhino_paw");
                }
            }
            1 => {
                // Pawing the ground before the charge
                if g.state_timer >= 40 {
                    g.state = 2;
                    g.state_timer = 0;
                    g.vx = self.rhino_dir * if ph == 1 { 6.5 } else { 5.2 };
                    sfx.push("rhino_charge");
                }
            }
            2 => {
                // Charging: it only stops at the edge of the plain
                g.x += g.vx;
                if g.x <= lo || g.x >= hi {
                    g.x = g.x.clamp(lo, hi);
                    g.state = 0;
                    g.state_timer = 0;
                    self.shake = self.shake.max(4.0);
                    sfx.push("rhino_crash");
                }
            }
            3 => {
                // Dizzy under the log: it can be stomped
                g.stun -= 1;
                if g.stun <= 0 {
                    g.stun = 0;
                    g.state = 0;
                    g.state_timer = 0;
                    sfx.push("rhino_shake");
                }
            }
            _ => {
                g.state = 0;
                g.state_timer = 0;
            }
        }
        self.guardian = Some(g);
        for s in sfx {
            events.push(RealmEvent::Sfx(s));
        }
    }

    /// The Rhino isn't dizzy: stomps bounce off its hide
    pub fn rhino_needs_log(&self) -> bool {
        self.guardian
            .as_ref()
            .is_some_and(|g| g.kind == GuardianKind::ThunderRhino && g.stun <= 0)
    }

    // ------------------------------------------------------------------
    // Every frame
    // ------------------------------------------------------------------

    /// On travel and respawn the boomerang is back in your hand and the
    /// ropes over the plain have grown back
    pub(super) fn savanna_reset(&mut self) {
        if self.realm != RealmId::Savanna {
            return;
        }
        self.boomerang = None;
        self.boom_cool = 0;
        self.logs.clear();
        for (c, r0, r1, _) in std::mem::take(&mut self.rope_regrow) {
            for rr in r0..=r1 {
                if self.tile_at(c, rr) == tile::AIR {
                    self.set_tile(c, rr, tile::ROPE);
                }
            }
        }
    }

    pub(super) fn update_savanna(&mut self, events: &mut Vec<RealmEvent>) {
        if self.realm != RealmId::Savanna {
            return;
        }
        if self.boom_cool > 0 && self.boomerang.is_none() {
            self.boom_cool -= 1;
        }
        self.update_boomerang(events);
        self.update_logs(events);
        self.update_rhino(events);
    }

    /// pe_debug 30: throws the boomerang at once (`arg` 0 forward, 1 up),
    /// even if one is in the air
    pub fn debug_throw(&mut self, arg: u32) -> bool {
        if self.realm != RealmId::Savanna || arg > 1 {
            return false;
        }
        self.boomerang = None;
        self.boom_cool = 0;
        let mut ev = Vec::new();
        self.boomerang_tool(&mut ev, arg == 1);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gen::build_realm_world;

    pub const SAVANNA_LEVEL: usize = 33;

    fn idle(w: &mut RealmWorld, n: usize) {
        for _ in 0..n {
            w.player.invuln = 600;
            w.step(RealmInput::default(), 760.0, 360.0);
        }
    }

    fn put(w: &mut RealmWorld, c: f32, foot: i32, dir: f32) {
        w.player.x = c * TS - w.player.w * 0.5;
        w.player.y = foot as f32 * TS - w.player.h;
        w.player.vx = 0.0;
        w.player.vy = 0.0;
        w.player.on_ground = true;
        w.player.facing = dir;
        w.camera_x = w.player.x - 380.0;
        w.camera_y = w.player.y - 180.0;
        idle(w, 3);
        w.player.facing = dir;
    }

    fn savanna() -> RealmWorld {
        let mut w = build_realm_world(SAVANNA_LEVEL);
        assert_eq!(w.realm, RealmId::Savanna);
        for e in w.enemies.iter_mut() {
            e.alive = false;
            e.respawn_timer = 1_000_000;
        }
        idle(&mut w, 5);
        w
    }

    fn throw(w: &mut RealmWorld, up: bool) {
        w.boom_cool = 0;
        let b = if up {
            RealmInput { spin: true, ..Default::default() }
        } else {
            RealmInput { fire: true, ..Default::default() }
        };
        w.player.invuln = 600;
        w.step(b, 760.0, 360.0);
    }

    #[test]
    fn the_boomerang_flies_out_and_comes_back() {
        let mut w = savanna();
        put(&mut w, 20.5, G, 1.0);
        throw(&mut w, false);
        assert!(w.boomerang.is_some());
        assert_eq!(w.boomerang_throws, 1);
        // A second throw while it flies does nothing
        throw(&mut w, false);
        assert_eq!(w.boomerang_throws, 1);
        let mut far: f32 = 0.0;
        for _ in 0..120 {
            idle(&mut w, 1);
            if let Some(b) = w.boomerang {
                far = far.max(b.x - w.pcx());
            }
        }
        assert!(far > 5.0 * TS, "it flew {} tiles", far / TS);
        assert!(w.boomerang.is_none(), "back in your hand");
    }

    #[test]
    fn up_lights_the_high_totem_and_forward_the_low_one() {
        let mut w = savanna();
        assert_eq!(w.tile_at(68, 70), tile::REED_GATE);
        put(&mut w, 64.5, G, 1.0);
        throw(&mut w, true);
        idle(&mut w, 60);
        assert_eq!(w.tile_at(64, 67), tile::TOTEM_LIT);
        assert_eq!(w.tile_at(68, 70), tile::AIR, "the reed gate opened");
        assert_eq!(w.totems_lit, 1);
        put(&mut w, 81.5, G, 1.0);
        throw(&mut w, false);
        idle(&mut w, 60);
        assert_eq!(w.tile_at(87, G - 1), tile::TOTEM_LIT);
        assert_eq!(w.tile_at(90, 70), tile::AIR);
    }

    #[test]
    fn cutting_the_rope_lets_the_drawbridge_down() {
        let mut w = savanna();
        assert_eq!(w.tile_at(115, G), tile::AIR);
        put(&mut w, 106.5, G, 1.0);
        throw(&mut w, false);
        idle(&mut w, 60);
        assert_eq!(w.ropes_cut, 1);
        for c in 108..=123 {
            assert_eq!(w.tile_at(c, G), tile::DECK, "deck at {c}");
        }
        assert_eq!(w.tile_at(111, 70), tile::AIR, "the rope is gone");
        // Walk across
        for _ in 0..220 {
            w.player.invuln = 600;
            w.step(RealmInput { right: true, ..Default::default() }, 760.0, 360.0);
        }
        assert!(w.pcx() > 124.0 * TS);
        // The high drawbridge: throw up at its rope
        put(&mut w, 197.5, G, 1.0);
        throw(&mut w, true);
        idle(&mut w, 60);
        assert_eq!(w.tile_at(190, 71), tile::DECK);
    }

    #[test]
    fn the_boomerang_fetches_orbs() {
        let mut w = savanna();
        put(&mut w, 155.5, 68, 1.0);
        let orbs = w.orbs;
        throw(&mut w, false);
        idle(&mut w, 80);
        assert!(w.boomerang_orbs >= 1 && w.orbs > orbs, "fetched {}", w.boomerang_orbs);
    }

    #[test]
    fn a_log_on_the_rhino_leaves_it_dizzy_and_open_to_stomps() {
        let mut w = savanna();
        put(&mut w, 262.5, G, 1.0);
        w.guardian.as_mut().unwrap().active = true;
        idle(&mut w, 5);
        let hp = w.guardian.as_ref().unwrap().hp;
        // Stomp bounces off its hide
        let g = w.guardian.as_ref().unwrap().clone();
        w.player.x = g.x + g.w * 0.5 - w.player.w * 0.5;
        w.player.y = g.y - w.player.h - 6.0;
        w.player.vy = 6.0;
        w.player.on_ground = false;
        idle(&mut w, 10);
        assert_eq!(w.guardian.as_ref().unwrap().hp, hp);
        // Hold the Rhino under the rope and cut it
        {
            let g = w.guardian.as_mut().unwrap();
            g.x = 262.5 * TS - g.w * 0.5;
            g.state = 1;
            g.state_timer = 0;
        }
        put(&mut w, 262.5, G, 1.0);
        throw(&mut w, true);
        let mut dazed = false;
        for _ in 0..60 {
            {
                let g = w.guardian.as_mut().unwrap();
                if g.state != 3 {
                    g.x = 262.5 * TS - g.w * 0.5;
                    g.state = 1;
                    g.state_timer = 0;
                }
            }
            idle(&mut w, 1);
            if w.guardian.as_ref().unwrap().state == 3 {
                dazed = true;
                break;
            }
        }
        assert!(dazed, "the log knocked it dizzy");
        assert_eq!(w.rhino_drops, 1);
        let g = w.guardian.as_ref().unwrap().clone();
        w.player.x = g.x + g.w * 0.5 - w.player.w * 0.5;
        w.player.y = g.y - w.player.h - 6.0;
        w.player.vy = 6.0;
        w.player.on_ground = false;
        idle(&mut w, 10);
        assert!(w.guardian.as_ref().unwrap().hp < hp, "a stomp lands");
        // The rope grows back
        idle(&mut w, ROPE_REGROW as usize + 5);
        assert_eq!(w.tile_at(262, 65), tile::ROPE);
    }

    #[test]
    fn gates_and_bridges_are_saved_and_the_plain_ropes_grow_back() {
        let mut w = savanna();
        put(&mut w, 106.5, G, 1.0);
        throw(&mut w, false);
        idle(&mut w, 60);
        // Cut a plain rope too
        put(&mut w, 262.5, G, 1.0);
        throw(&mut w, true);
        idle(&mut w, 40);
        assert_eq!(w.tile_at(262, 65), tile::AIR);
        let save = w.to_save_string();
        assert!(save.contains("sabana"));
        let mut w2 = savanna();
        assert!(w2.apply_save(&save));
        assert_eq!(w2.tile_at(115, G), tile::DECK, "the drawbridge stays down");
        assert_eq!(w2.tile_at(262, 65), tile::ROPE, "the plain rope is back");
        assert_eq!(w2.ropes_cut, w.ropes_cut);
    }

    #[test]
    fn debug_throw_works() {
        let mut w = savanna();
        assert!(w.debug_throw(1));
        assert!(w.boomerang.is_some());
        assert!(!w.debug_throw(4));
    }
}
