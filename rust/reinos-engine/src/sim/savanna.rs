// ============================================================================
// R-34 BOOMERANG SAVANNA: golden grass, acacias and a wooden boomerang that
// always comes back.
//  - X throws the boomerang forward, Y throws it up. It flies out, turns and
//    comes back to your hand (one in the air at a time). It turns back early
//    when it hits something solid.
//  - On its way it lights the sun totems (each one opens its reed gates for
//    good), cuts ropes (a rope holding up a drawbridge lets it down), fetches
//    orbs and bonks critters.
//  - The Thunder Rhino trots after you, paws the ground and charges. Stomps
//    bounce off its hide and it tosses a falling log aside with its horn,
//    unless it is charging, head down: then the log knocks it dizzy for one
//    stomp. In its second phase it turns round at the edge and charges again,
//    and then rears up to call thunder down round you (rings on the ground
//    say where). The ropes over the plain grow back.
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
pub const ARENA_L: i32 = 17;
pub const ARENA_R: i32 = 64;
/// The columns of the two ropes with a log over the plain
pub const LOG_COLS: [i32; 2] = [29, 52];
pub const RHINO_W: f32 = 76.0;
pub const RHINO_H: f32 = 52.0;
pub const RHINO_DAZE: [i32; 2] = [200, 150];
/// What the Rhino is doing (`Guardian::state`): 0 trots, 1 paws the ground,
/// 2 charges, 3 lies dizzy, 4 rears up to call the thunder, 5 gallops off after a stomp
pub const RHINO_REAR: u8 = 4;
pub const RHINO_SHAKE: u8 = 5;
/// Frames it trots before it paws, and paws before it charges, per phase
const RHINO_TROT: [i32; 2] = [130, 95];
const RHINO_PAW: [i32; 2] = [48, 40];
/// Frames it paws before the second charge of phase 2
const RHINO_TURN: i32 = 30;
const RHINO_SPEED: [f32; 2] = [5.6, 6.4];
/// Frames it rears up before the thunder, and how far apart the bolts fall
const RHINO_REAR_TIME: i32 = 50;
/// Frames it gallops off after a stomp, harmless
const RHINO_SHAKE_TIME: i32 = 130;
const THUNDER_GAP: f32 = 4.0 * TS;
/// Frames before a cut rope over the plain grows back with its log
pub const ROPE_REGROW: i32 = 720;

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
                    if g.state == 2 {
                        self.daze_rhino(events);
                    } else {
                        // Head up, it sees the log coming
                        self.text(l.x, l.y - 30.0, "TOSSED ASIDE! WAIT FOR ITS CHARGE", fxc::YELLOW);
                        self.fx(fxk::DEBRIS, l.x, l.y, fxc::BROWN, 10);
                        events.push(RealmEvent::Sfx("log_thud"));
                    }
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
        let toward = if px < g.x + g.w * 0.5 { -1.0 } else { 1.0 };
        let mut sfx: Vec<&'static str> = Vec::new();
        let mut thunder = false;
        g.y = floor - g.h;
        match g.state {
            0 => {
                // Trotting toward you
                g.stun = 0;
                self.rhino_charges = 0;
                g.vx = toward * 1.1;
                g.x = (g.x + g.vx).clamp(lo, hi);
                self.rhino_dir = toward;
                if g.state_timer >= RHINO_TROT[ph] {
                    g.state = 1;
                    g.state_timer = 0;
                    sfx.push("rhino_paw");
                }
            }
            1 => {
                // Pawing the ground before the charge
                let wait = if self.rhino_charges > 0 { RHINO_TURN } else { RHINO_PAW[ph] };
                if g.state_timer >= wait {
                    g.state = 2;
                    g.state_timer = 0;
                    g.vx = self.rhino_dir * RHINO_SPEED[ph];
                    self.rhino_charges += 1;
                    sfx.push("rhino_charge");
                }
            }
            2 => {
                // Charging: it only stops at the edge of the plain
                g.x += g.vx;
                if g.x <= lo || g.x >= hi {
                    g.x = g.x.clamp(lo, hi);
                    g.state_timer = 0;
                    self.shake = self.shake.max(4.0);
                    sfx.push("rhino_crash");
                    if ph == 0 {
                        g.state = 0;
                    } else if self.rhino_charges < 2 {
                        // Phase 2: it turns round and comes back
                        self.rhino_dir = toward;
                        g.state = 1;
                        sfx.push("rhino_paw");
                    } else {
                        g.state = RHINO_REAR;
                        sfx.push("thunder_warn");
                    }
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
            RHINO_REAR => {
                // Up on its hind legs: the thunder comes when it lands
                self.rhino_dir = toward;
                if g.state_timer >= RHINO_REAR_TIME {
                    g.state = 0;
                    g.state_timer = 0;
                    self.shake = self.shake.max(5.0);
                    thunder = true;
                }
            }
            RHINO_SHAKE => {
                // After a stomp: it gallops off to the far edge, harmless, to
                // get its breath back
                g.stun = 0;
                if g.state_timer <= 1 {
                    self.rhino_dir = if g.x > (lo + hi) * 0.5 { -1.0 } else { 1.0 };
                    sfx.push("rhino_shake");
                }
                g.x = (g.x + self.rhino_dir * 5.0).clamp(lo, hi);
                if g.state_timer >= RHINO_SHAKE_TIME {
                    g.state = 0;
                    g.state_timer = 0;
                }
            }
            _ => {
                g.state = 0;
                g.state_timer = 0;
            }
        }
        self.guardian = Some(g);
        if thunder {
            // One bolt where you stand and one to each side: there is always
            // room between two of them
            for k in [-1.0, 0.0, 1.0] {
                let x = px + k * THUNDER_GAP;
                if x > ARENA_L as f32 * TS && x < ARENA_R as f32 * TS {
                    self.spawn_strike(x, floor - 11.0 * TS, false);
                }
            }
            sfx.push("thunder_warn");
        }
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
        self.strikes.clear();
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
    /// Right under one of the ropes of the plain
    const ROPE_X: f32 = LOG_COLS[1] as f32 + 0.5;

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
        put(&mut w, 120.5, G, 1.0);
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
        // In the tunnel under the kopjes: the first totem is ahead...
        assert_eq!(w.tile_at(100, 72), tile::REED_GATE);
        put(&mut w, 109.5, G, -1.0);
        throw(&mut w, false);
        idle(&mut w, 60);
        assert_eq!(w.tile_at(104, G - 1), tile::TOTEM_LIT);
        assert_eq!(w.tile_at(100, 72), tile::AIR, "the reed gate opened");
        assert_eq!(w.totems_lit, 1);
        // ...and the second one hangs overhead, in the well
        put(&mut w, 83.5, G, -1.0);
        throw(&mut w, true);
        idle(&mut w, 60);
        assert_eq!(w.tile_at(83, 67), tile::TOTEM_LIT);
        assert_eq!(w.tile_at(72, 72), tile::AIR);
    }

    #[test]
    fn cutting_the_rope_lets_the_drawbridge_down() {
        let mut w = savanna();
        assert_eq!(w.tile_at(161, G), tile::AIR);
        put(&mut w, 158.0, G, 1.0);
        throw(&mut w, false);
        idle(&mut w, 60);
        assert_eq!(w.ropes_cut, 1);
        for c in 159..=167 {
            assert_eq!(w.tile_at(c, G), tile::DECK, "deck at {c}");
        }
        assert_eq!(w.tile_at(163, 70), tile::AIR, "the rope is gone");
        // Walk across
        for _ in 0..110 {
            w.player.invuln = 600;
            w.step(RealmInput { right: true, ..Default::default() }, 760.0, 360.0);
        }
        assert!(w.pcx() > 168.0 * TS && w.player.on_ground);
        // The rope ladder of the cliff: throw up at it and two decks come down
        put(&mut w, 306.5, 68, 1.0);
        throw(&mut w, true);
        idle(&mut w, 60);
        assert_eq!(w.tile_at(305, 62), tile::DECK);
        assert_eq!(w.tile_at(309, 59), tile::DECK);
    }

    #[test]
    fn the_boomerang_fetches_orbs() {
        let mut w = savanna();
        put(&mut w, 158.0, 74, 1.0);
        let orbs = w.orbs;
        throw(&mut w, false);
        idle(&mut w, 80);
        assert!(w.boomerang_orbs >= 1 && w.orbs > orbs, "fetched {}", w.boomerang_orbs);
    }

    /// The Rhino stands still under the rope, in `state`, while the log falls
    fn drop_log_on(w: &mut RealmWorld, state: u8) {
        put(w, ROPE_X, G, 1.0);
        throw(w, true);
        for _ in 0..60 {
            let g = w.guardian.as_mut().unwrap();
            if g.state == 3 {
                return;
            }
            g.x = ROPE_X * TS - g.w * 0.5;
            g.vx = 0.0;
            g.state = state;
            g.state_timer = 0;
            idle(w, 1);
        }
    }

    fn stomp(w: &mut RealmWorld) {
        let g = w.guardian.as_ref().unwrap().clone();
        w.player.x = g.x + g.w * 0.5 - w.player.w * 0.5;
        w.player.y = g.y - w.player.h - 6.0;
        w.player.vy = 6.0;
        w.player.on_ground = false;
        idle(w, 5);
    }

    #[test]
    fn a_log_only_dazes_a_charging_rhino_and_one_stomp_wakes_it() {
        let mut w = savanna();
        put(&mut w, ROPE_X, G, 1.0);
        w.guardian.as_mut().unwrap().active = true;
        idle(&mut w, 5);
        let hp = w.guardian.as_ref().unwrap().hp;
        // A stomp bounces off its hide
        stomp(&mut w);
        assert_eq!(w.guardian.as_ref().unwrap().hp, hp);
        // With its head up it tosses the log aside
        idle(&mut w, 60);
        drop_log_on(&mut w, 1);
        assert_eq!((w.guardian.as_ref().unwrap().state, w.rhino_drops), (1, 0));
        // The rope grows back; charging, the log knocks it dizzy
        idle(&mut w, ROPE_REGROW as usize + 5);
        assert_eq!(w.tile_at(LOG_COLS[1], 65), tile::ROPE);
        drop_log_on(&mut w, 2);
        assert_eq!((w.guardian.as_ref().unwrap().state, w.rhino_drops), (3, 1));
        stomp(&mut w);
        let g = w.guardian.as_ref().unwrap().clone();
        assert_eq!((g.hp, g.state), (hp - 2, RHINO_SHAKE), "a stomp lands and wakes it");
        // No second hit on the same daze
        idle(&mut w, 30);
        stomp(&mut w);
        assert_eq!(w.guardian.as_ref().unwrap().hp, hp - 2);
    }

    #[test]
    fn in_its_second_phase_the_rhino_charges_twice_and_calls_thunder() {
        let mut w = savanna();
        put(&mut w, 40.0, G, 1.0);
        w.guardian.as_mut().unwrap().active = true;
        let cycle = |w: &mut RealmWorld| {
            let (mut charges, mut bolts, mut last) = (0, 0, 0);
            for _ in 0..900 {
                idle(w, 1);
                let st = w.guardian.as_ref().unwrap().state;
                charges += (st == 2 && last != 2) as i32;
                bolts = bolts.max(w.strikes.len());
                if st == 0 && last >= 2 {
                    break;
                }
                last = st;
            }
            (charges, bolts)
        };
        assert_eq!(cycle(&mut w), (1, 0));
        w.guardian.as_mut().unwrap().phase = 2;
        idle(&mut w, 5);
        let (charges, bolts) = cycle(&mut w);
        assert_eq!((charges, bolts), (2, 3));
        // The bolts fall where they said, and there is room between them
        let xs: Vec<f32> = w.strikes.iter().map(|s| s.x).collect();
        assert!(xs.windows(2).all(|p| p[1] - p[0] > 3.0 * TS));
        put(&mut w, (xs[1] + THUNDER_GAP * 0.5) / TS, G, 1.0);
        w.player.invuln = 0;
        let hp = w.player.hp;
        for _ in 0..90 {
            w.guardian.as_mut().unwrap().x = 55.0 * TS;
            w.step(RealmInput::default(), 760.0, 360.0);
        }
        assert!(w.strikes.is_empty());
        assert_eq!(w.player.hp, hp, "safe between two bolts");
    }

    /// Plays the fight with real buttons (Y, jump and walk), like someone who
    /// knows it: stands under a rope, throws up when the Rhino charges, jumps
    /// it and lands on it. Returns (seconds, hits taken, stomps)
    /// `late`: frames it takes to see what the Rhino does, as a person would
    fn fight(w: &mut RealmWorld, late: usize) -> (f32, i32, i32) {
        let mut seen = std::collections::VecDeque::new();
        let (mut hits, mut hp, mut air) = (0, w.player.hp, 0);
        let mut last = w.guardian.as_ref().unwrap().hp;
        let mut stomps = 0;
        for f in 0..60 * 240 {
            let g = w.guardian.as_ref().unwrap().clone();
            if g.defeated {
                return (f as f32 / 60.0, hits, stomps);
            }
            seen.push_back((g, w.rhino_dir));
            if seen.len() > late + 1 {
                seen.pop_front();
            }
            let (g, rhino_dir) = seen[0].clone();
            let lead = if g.state == 2 { g.vx * late as f32 } else { 0.0 };
            let (px, gx) = (w.pcx(), g.x + g.w * 0.5 + lead);
            let mut i = RealmInput::default();
            let go = |i: &mut RealmInput, x: f32| {
                i.right = x > px + 5.0;
                i.left = x < px - 5.0;
            };
            // The rope with its log on, the nearest one to me that leaves the
            // Rhino room to run
            let rope = LOG_COLS
                .iter()
                .filter(|&&c| w.tile_at(c, G - 7) == tile::ROPE)
                .map(|&c| c as f32 * TS + 16.0)
                .min_by_key(|x| ((x - px).abs() - (x - gx).abs().min(300.0)) as i32);
            let coming = (px - gx) * rhino_dir > 0.0;
            match g.state {
                3 => {
                    // Dizzy: onto its head
                    go(&mut i, gx);
                    i.jump = w.player.on_ground && (px - gx).abs() < 110.0 || air > 0 && air < 14;
                }
                _ => {
                    if let Some(s) = w.strikes.iter().find(|s| (s.x - px).abs() < 40.0) {
                        go(&mut i, if s.x > px { px - 60.0 } else { px + 60.0 });
                    } else if let Some(x) = rope {
                        go(&mut i, x);
                        if g.state == 2 && coming && (px - x).abs() < 20.0 {
                            let d = (gx - x).abs();
                            i.spin = w.boomerang.is_none() && d < 44.0 * g.vx.abs() && d > 34.0 * g.vx.abs();
                        }
                    } else {
                        go(&mut i, if gx > 40.0 * TS { 24.0 * TS } else { 58.0 * TS });
                    }
                    let near = (px - gx).abs() - 38.0;
                    if g.state == 2 && coming && near < 95.0 || g.state != 2 && near < 30.0 {
                        i.jump = w.player.on_ground;
                    }
                    i.jump |= air > 0 && air < 14;
                }
            }
            air = if w.player.on_ground && !i.jump { 0 } else { air + 1 };
            w.step(i, 760.0, 360.0);
            if w.player.hp < hp {
                hits += 1;
            }
            // (the count goes on: this measures the fight, not the bot's luck)
            if w.player.hp <= 1 {
                w.player.hp = w.player.max_hp;
            }
            hp = w.player.hp;
            let ghp = w.guardian.as_ref().unwrap().hp;
            stomps += (ghp < last) as i32;
            last = ghp;
        }
        (999.0, hits, stomps)
    }

    #[test]
    fn the_rhino_falls_to_real_buttons() {
        for (fury, late) in [(false, 0), (false, 8), (false, 15), (true, 0), (true, 8), (true, 15)] {
            let mut w = savanna();
            put(&mut w, 22.0, G, 1.0);
            w.guardian.as_mut().unwrap().active = true;
            if fury {
                w.start_fury(&mut Vec::new());
            }
            w.player.invuln = 0;
            let (secs, hits, stomps) = fight(&mut w, late);
            println!("Thunder Rhino (fury {fury}, {late} late): {secs:.1} s, {hits} hits taken, {stomps} stomps");
            assert!((40.0..120.0).contains(&secs), "{secs} s");
        }
    }

    #[test]
    fn gates_and_bridges_are_saved_and_the_plain_ropes_grow_back() {
        let mut w = savanna();
        put(&mut w, 158.0, G, 1.0);
        throw(&mut w, false);
        idle(&mut w, 60);
        // Cut a plain rope too
        put(&mut w, ROPE_X, G, 1.0);
        throw(&mut w, true);
        idle(&mut w, 40);
        assert_eq!(w.tile_at(LOG_COLS[1], 65), tile::AIR);
        let save = w.to_save_string();
        assert!(save.contains("sabana"));
        let mut w2 = savanna();
        assert!(w2.apply_save(&save));
        assert_eq!(w2.tile_at(161, G), tile::DECK, "the drawbridge stays down");
        assert_eq!(w2.tile_at(LOG_COLS[1], 65), tile::ROPE, "the plain rope is back");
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
