// ============================================================================
// WONDERS (3.41): every now and then, while you explore any realm, something
// wonderful happens for a little while. Nothing to press: it just happens.
//  - ORB SHOWER: golden orbs rain down around you for a few seconds.
//  - MOON HOP: the realm gets light as the moon; you jump far higher.
//  - GUIDING WISP: a little wisp leads you to the nearest thing you haven't
//    found yet (a relic, a goal, a chest or the lost quest item).
//  - LUCKY HOUR: every orb you pick up counts twice.
//  - WISHING STAR: a star falls nearby; catch it before it fades and you get
//    the Prism Star.
// A wonder only starts while you roam freely (never in a guardian fight, a
// Combat Challenge, a ring trial or a house), after a good while and a good
// walk since the last one. Wonders are never saved (only how many you saw,
// the shower orbs you caught and the wishing stars). Everything they spawn
// lives in small fixed pools, and they all end on travel and respawn.
// ============================================================================

use crate::types::*;

use super::RealmEvent;

pub const W_NONE: u8 = 0;
pub const W_SHOWER: u8 = 1;
pub const W_MOON: u8 = 2;
pub const W_WISP: u8 = 3;
pub const W_LUCKY: u8 = 4;
pub const W_STAR: u8 = 5;
pub const W_COUNT: u8 = 5;

/// How long each wonder lasts (frames), by kind
pub const W_TIME: [i32; 6] = [0, 600, 1200, 1800, 1800, 720];
/// Frames of free roaming before the first wonder of a visit, and the
/// least between two wonders (plus up to `WAIT_RANDOM` more)
pub const FIRST_WAIT: i32 = 5400;
pub const WAIT_MIN: i32 = 9000;
pub const WAIT_RANDOM: i32 = 5400;
/// Px you must walk (in total) before the next wonder can start
pub const WALK_NEED: f32 = 70.0 * TS;
/// Orb Shower: at most this many orbs at once; one falls every this many
/// frames while the shower lasts; a resting orb lasts this long
pub const SHOWER_MAX: usize = 24;
pub const SHOWER_EVERY: i32 = 12;
pub const SHOWER_LIFE: i32 = 720;
/// Moon Hop: how much of the usual gravity you feel
pub const MOON_GRAVITY: f32 = 0.5;
/// Guiding Wisp: how far ahead of you it waits
pub const WISP_LEAD: f32 = 4.0 * TS;
/// Wishing Star: frames it stays on the ground before it fades
pub const STAR_STAY: i32 = 600;

fn wonder_name(k: u8) -> &'static str {
    match k {
        W_SHOWER => "ORB SHOWER!",
        W_MOON => "MOON HOP!",
        W_WISP => "GUIDING WISP!",
        W_LUCKY => "LUCKY HOUR!",
        _ => "WISHING STAR!",
    }
}

fn wonder_hint(k: u8) -> &'static str {
    match k {
        W_SHOWER => "A wonder! Orb Shower: golden orbs are raining down around you",
        W_MOON => "A wonder! Moon Hop: the realm is light as the moon, jump high!",
        W_WISP => "A wonder! A Guiding Wisp leads you to something you haven't found yet",
        W_LUCKY => "A wonder! Lucky Hour: every orb you pick up counts twice",
        _ => "A wonder! A Wishing Star fell nearby: catch it before it fades",
    }
}

impl RealmWorld {
    /// Whether wonders can happen right now (you roam freely)
    fn wonder_free(&self) -> bool {
        let p = &self.player;
        !self.cleared
            && p.death_timer == 0
            && self.active_brawl.is_none()
            && self.active_trial.is_none()
            && !self.guardian.as_ref().is_some_and(|g| g.active && !g.defeated)
            && !(self.home.enabled && self.home_room_at(self.pcx(), self.pcy()) >= 0)
            && self.fishing.is_none()
    }

    /// The nearest thing you haven't found yet, for the Guiding Wisp
    pub fn wisp_target(&self) -> Option<(f32, f32)> {
        let (px, py) = (self.pcx(), self.pcy());
        let mut best: Option<(f32, f32, f32)> = None;
        let mut consider = |x: f32, y: f32| {
            let d = (x - px).hypot(y - py);
            if best.is_none_or(|b| d < b.2) {
                best = Some((x, y, d));
            }
        };
        for f in &self.fragments {
            if !f.taken {
                consider(f.x, f.y);
            }
        }
        for p in &self.pickups {
            if !p.taken && matches!(p.kind, PickupKind::Relic | PickupKind::QuestItem) {
                consider(p.x, p.y);
            }
        }
        for c in &self.chests {
            if !c.opened {
                consider(c.x, c.y - TS * 0.5);
            }
        }
        best.map(|b| (b.0, b.1))
    }

    /// Starts a wonder at once (also from `pe_debug` 27)
    pub fn start_wonder(&mut self, events: &mut Vec<RealmEvent>, kind: u8) -> bool {
        if kind == W_NONE || kind > W_COUNT {
            return false;
        }
        if kind == W_WISP && self.wisp_target().is_none() {
            return false;
        }
        self.end_wonder();
        self.wonder = kind;
        self.wonder_timer = W_TIME[kind as usize];
        self.wonders_seen += 1;
        let (x, y) = (self.pcx(), self.player.y - 16.0);
        self.text(x, y, wonder_name(kind), fxc::GOLD);
        self.fx(fxk::RING, x, self.pcy(), fxc::YELLOW, 20);
        self.fx(fxk::SPARKLE, x, self.pcy(), fxc::GOLD, 14);
        self.show_hint(wonder_hint(kind), 260);
        events.extend([RealmEvent::Sfx("wonder"), RealmEvent::Haptic("success")]);
        match kind {
            W_WISP => {
                self.wisp = Some((x, y - 20.0));
            }
            W_STAR => {
                // It falls from the top of the screen ahead of you
                let ahead = self.player.facing * (5.0 + (self.next_rand() % 4) as f32) * TS;
                let sx = (x + ahead).clamp(2.0 * TS, (self.cols as f32 - 3.0) * TS);
                self.wish_star = Some(WishStar { x: sx, y: self.camera_y - TS, vy: 1.5, landed: false, life: STAR_STAY });
                events.push(RealmEvent::Sfx("wish_star_fall"));
            }
            _ => {}
        }
        true
    }

    /// Ends the wonder now (and clears what it spawned)
    fn end_wonder(&mut self) {
        self.wonder = W_NONE;
        self.wonder_timer = 0;
        self.wonder_orbs.clear();
        self.wisp = None;
        self.wish_star = None;
    }

    /// On travel and respawn every wonder ends, and the next one waits a while
    pub(super) fn wonders_reset(&mut self) {
        self.end_wonder();
        self.wonder_wait = self.wonder_wait.max(FIRST_WAIT / 2);
    }

    fn next_rand(&mut self) -> u32 {
        // xorshift on the world's own seed
        let mut x = self.rng.max(1);
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        x
    }

    /// Lucky Hour: the extra orbs of a pickup
    pub fn lucky_bonus(&self, orbs: i32) -> i32 {
        if self.wonder == W_LUCKY {
            orbs
        } else {
            0
        }
    }

    /// Moon Hop: how much of the usual gravity you feel now
    pub fn wonder_gravity(&self) -> f32 {
        if self.deep > 0 {
            super::odd::DEEP_GRAVITY
        } else if self.wonder == W_MOON {
            MOON_GRAVITY
        } else {
            1.0
        }
    }

    fn ground_below(&self, x: f32, y: f32) -> bool {
        let c = (x / TS).floor() as i32;
        let r = ((y + 6.0) / TS).floor() as i32;
        let t = self.tile_at(c, r);
        is_solid(t) || is_one_way(t, self.is_night)
    }

    fn update_shower(&mut self, events: &mut Vec<RealmEvent>) {
        if self.wonder == W_SHOWER && self.wonder_timer % SHOWER_EVERY == 0 && self.wonder_orbs.len() < SHOWER_MAX {
            let span = 9.0 * TS;
            let off = (self.next_rand() % 1000) as f32 / 1000.0 * 2.0 * span - span;
            let x = (self.pcx() + off).clamp(1.5 * TS, (self.cols as f32 - 1.5) * TS);
            let y = self.camera_y - 8.0 - (self.next_rand() % 40) as f32;
            self.wonder_orbs.push(WonderOrb { x, y, vy: 0.5, life: SHOWER_LIFE, resting: false });
        }
        if self.wonder_orbs.is_empty() {
            return;
        }
        let (px0, px1) = (self.player.x - 8.0, self.player.x + self.player.w + 8.0);
        let (py0, py1) = (self.player.y - 8.0, self.player.y + self.player.h + 8.0);
        let magnet = self.upgrades.orb_magnet;
        let (pcx, pcy) = (self.pcx(), self.pcy());
        let bottom = self.rows as f32 * TS;
        let mut caught = 0;
        let mut k = 0;
        while k < self.wonder_orbs.len() {
            let mut o = self.wonder_orbs[k];
            if !o.resting {
                o.vy = (o.vy + 0.18).min(5.0);
                o.y += o.vy;
                if o.y > self.camera_y + TS && self.ground_below(o.x, o.y) {
                    let r = ((o.y + 6.0) / TS).floor() as i32;
                    o.y = r as f32 * TS - 8.0;
                    o.resting = true;
                }
            }
            o.life -= 1;
            let touch = o.x >= px0 && o.x <= px1 && o.y >= py0 && o.y <= py1;
            let pulled = magnet && (o.x - pcx).hypot(o.y - pcy) < 76.0;
            if touch || pulled {
                caught += 1;
                self.wonder_orbs.swap_remove(k);
                self.fx(fxk::SPARKLE, o.x, o.y, fxc::GOLD, 4);
                continue;
            }
            if o.life <= 0 || o.y > bottom {
                self.wonder_orbs.swap_remove(k);
                continue;
            }
            self.wonder_orbs[k] = o;
            k += 1;
        }
        if caught > 0 {
            let gain = caught + self.lucky_bonus(caught);
            self.orbs += gain;
            self.score += 10 * gain;
            self.shower_orbs += caught;
            events.push(RealmEvent::Sfx("coin"));
        }
    }

    fn update_wisp(&mut self, events: &mut Vec<RealmEvent>) {
        let Some((wx, wy)) = self.wisp else {
            return;
        };
        let Some((tx, ty)) = self.wisp_target() else {
            // Nothing left to find: it bows out
            self.wisp = None;
            if self.wonder == W_WISP {
                self.wonder_timer = 1;
            }
            return;
        };
        let (px, py) = (self.pcx(), self.pcy() - 18.0);
        let (dx, dy) = (tx - px, ty - py);
        let d = dx.hypot(dy).max(1.0);
        // It waits a little ahead of you, toward the thing it found
        let lead = WISP_LEAD.min(d);
        let (gx, gy) = (px + dx / d * lead, py + dy / d * lead);
        let nx = wx + (gx - wx) * 0.08;
        let ny = wy + (gy - wy) * 0.08 + (self.frame as f32 * 0.12).sin() * 0.6;
        self.wisp = Some((nx, ny));
        if self.frame % 8 == 0 {
            self.fx(fxk::SPARKLE, nx, ny, fxc::MINT, 1);
        }
        if d < 2.0 * TS && self.frame % 40 == 0 {
            events.push(RealmEvent::Sfx("wisp_chime"));
        }
    }

    fn update_wish_star(&mut self, events: &mut Vec<RealmEvent>) {
        let Some(mut s) = self.wish_star else {
            return;
        };
        if !s.landed {
            s.vy = (s.vy + 0.12).min(6.0);
            s.y += s.vy;
            if s.y > self.camera_y + TS && self.ground_below(s.x, s.y) {
                let r = ((s.y + 6.0) / TS).floor() as i32;
                s.y = r as f32 * TS - 12.0;
                s.landed = true;
                self.fx(fxk::BURST, s.x, s.y + 8.0, fxc::YELLOW, 14);
                events.push(RealmEvent::Sfx("wish_star_land"));
            } else if self.frame % 3 == 0 {
                self.fx(fxk::SPARKLE, s.x, s.y - 10.0, fxc::YELLOW, 1);
            }
            if s.y > self.rows as f32 * TS {
                self.wish_star = None;
                return;
            }
        } else {
            s.life -= 1;
            if s.life <= 0 {
                self.wish_star = None;
                self.fx(fxk::SPARKLE, s.x, s.y, fxc::YELLOW, 8);
                return;
            }
        }
        let p = &self.player;
        let touch = (s.x - self.pcx()).abs() < p.w * 0.5 + 12.0 && (s.y - self.pcy()).abs() < p.h * 0.5 + 12.0;
        if touch && p.death_timer == 0 {
            self.wish_star = None;
            self.wish_stars += 1;
            let (x, y) = (s.x, s.y);
            self.collect_star(events, x, y);
            self.text(x, y - 26.0, "WISH GRANTED!", fxc::GOLD);
            return;
        }
        self.wish_star = Some(s);
    }

    pub(super) fn update_wonders(&mut self, events: &mut Vec<RealmEvent>) {
        let free = self.wonder_free();
        if self.wonder != W_NONE {
            // A guardian fight, a challenge or a trial ends the wonder
            if !free {
                self.end_wonder();
            } else {
                self.wonder_timer -= 1;
                if self.wonder_timer <= 0 {
                    let kind = self.wonder;
                    self.wonder = W_NONE;
                    self.wonder_timer = 0;
                    self.wisp = None;
                    if kind == W_MOON {
                        self.show_hint("The moon lets go: your feet are heavy again", 160);
                    }
                    events.push(RealmEvent::Sfx("wonder_end"));
                }
            }
        } else if free {
            // Count the walk since the last wonder (a teleport doesn't count)
            let dx = (self.player.x - self.wonder_last_x).abs();
            if dx < 12.0 {
                self.wonder_walk += dx;
            }
            if self.wonder_wait > 0 {
                self.wonder_wait -= 1;
            } else if self.wonder_walk >= WALK_NEED {
                let mut kind = 1 + (self.next_rand() % W_COUNT as u32) as u8;
                if kind == W_WISP && self.wisp_target().is_none() {
                    kind = W_SHOWER;
                }
                if self.start_wonder(events, kind) {
                    self.wonder_walk = 0.0;
                    self.wonder_wait = WAIT_MIN + (self.next_rand() % WAIT_RANDOM as u32) as i32;
                }
            }
        }
        self.wonder_last_x = self.player.x;
        // What the wonders spawned keeps moving even after it ends
        if !self.wonder_orbs.is_empty() || self.wonder == W_SHOWER {
            self.update_shower(events);
        }
        if self.wisp.is_some() {
            if self.wonder != W_WISP {
                self.wisp = None;
            } else {
                self.update_wisp(events);
            }
        }
        if self.wish_star.is_some() {
            self.update_wish_star(events);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gen::build_realm_world;

    fn idle(w: &mut RealmWorld, n: usize) -> Vec<RealmEvent> {
        let mut evs = Vec::new();
        for _ in 0..n {
            evs.extend(w.step(RealmInput::default(), 760.0, 360.0));
        }
        evs
    }

    /// Root Village (R-1), with no critters about
    fn village() -> RealmWorld {
        let mut w = build_realm_world(0);
        for e in w.enemies.iter_mut() {
            e.alive = false;
            e.respawn_timer = 1_000_000;
        }
        w.player.invuln = 100_000;
        idle(&mut w, 5);
        w
    }

    fn start(w: &mut RealmWorld, k: u8) -> bool {
        let mut ev = Vec::new();
        w.start_wonder(&mut ev, k)
    }

    fn has(evs: &[RealmEvent], id: &str) -> bool {
        evs.iter().any(|e| matches!(e, RealmEvent::Sfx(s) if *s == id))
    }

    #[test]
    fn no_wonder_without_a_long_walk() {
        let mut w = village();
        idle(&mut w, (FIRST_WAIT + 600) as usize);
        assert_eq!(w.wonder, W_NONE, "standing still never starts a wonder");
        assert_eq!(w.wonders_seen, 0);
    }

    #[test]
    fn a_wonder_comes_after_a_good_walk() {
        let mut w = village();
        w.wonder_wait = 0;
        w.wonder_walk = WALK_NEED;
        let evs = idle(&mut w, 1);
        assert!(w.wonder != W_NONE, "a wonder starts");
        assert!(has(&evs, "wonder"));
        assert_eq!(w.wonders_seen, 1);
        assert!(w.wonder_wait >= WAIT_MIN, "and the next one waits a long while");
        assert_eq!(w.wonder_walk, 0.0);
    }

    #[test]
    fn orb_shower_rains_orbs_you_can_catch() {
        let mut w = village();
        assert!(start(&mut w, W_SHOWER));
        idle(&mut w, 240);
        assert!(!w.wonder_orbs.is_empty(), "orbs are falling");
        assert!(w.wonder_orbs.len() <= SHOWER_MAX);
        // Walk into one that already rests on the ground
        let o = *w.wonder_orbs.iter().find(|o| o.resting).expect("one rests on the ground");
        let orbs0 = w.orbs;
        w.player.x = o.x - w.player.w * 0.5;
        w.player.y = o.y + 8.0 - w.player.h;
        idle(&mut w, 2);
        assert!(w.shower_orbs >= 1 && w.orbs > orbs0, "caught ({} → {})", orbs0, w.orbs);
        idle(&mut w, (W_TIME[W_SHOWER as usize] + SHOWER_LIFE) as usize);
        assert_eq!(w.wonder, W_NONE);
        assert!(w.wonder_orbs.is_empty(), "the leftover orbs fade");
    }

    fn jump_height(w: &mut RealmWorld) -> f32 {
        let y0 = w.player.y;
        let jump = RealmInput { jump: true, ..Default::default() };
        let mut top = y0;
        for _ in 0..120 {
            w.step(jump, 760.0, 360.0);
            top = top.min(w.player.y);
        }
        idle(w, 120);
        y0 - top
    }

    #[test]
    fn moon_hop_makes_you_jump_far_higher() {
        let mut w = village();
        let normal = jump_height(&mut w);
        assert!(start(&mut w, W_MOON));
        let moon = jump_height(&mut w);
        assert!(moon > normal * 1.6, "moon jump {} vs {}", moon, normal);
        idle(&mut w, W_TIME[W_MOON as usize] as usize);
        assert_eq!(w.wonder, W_NONE);
        let after = jump_height(&mut w);
        assert!((after - normal).abs() < 2.0, "back to normal ({} vs {})", after, normal);
    }

    #[test]
    fn lucky_hour_doubles_the_orbs_you_pick() {
        let mut w = village();
        assert!(start(&mut w, W_LUCKY));
        let k = w.pickups.iter().position(|p| p.kind == PickupKind::Orb && !p.taken).unwrap();
        let (x, y) = (w.pickups[k].x, w.pickups[k].y);
        let orbs0 = w.orbs;
        w.player.x = x - w.player.w * 0.5;
        w.player.y = y - w.player.h * 0.5;
        w.player.vy = 0.0;
        idle(&mut w, 1);
        assert!(w.pickups[k].taken);
        assert!(w.orbs - orbs0 >= 2, "one orb counts twice ({})", w.orbs - orbs0);
    }

    #[test]
    fn the_guiding_wisp_leads_you_to_something_missing() {
        let mut w = village();
        assert!(start(&mut w, W_WISP));
        idle(&mut w, 90);
        let (wx, wy) = w.wisp.expect("the wisp is here");
        let (tx, ty) = w.wisp_target().unwrap();
        let (px, py) = (w.pcx(), w.pcy());
        assert!((wx - tx).hypot(wy - ty) < (px - tx).hypot(py - ty), "it waits on the way to it");
        assert!((wx - px).hypot(wy - py) < WISP_LEAD + 2.0 * TS, "close to you");
    }

    #[test]
    fn a_wishing_star_grants_the_prism_star() {
        let mut w = village();
        assert!(start(&mut w, W_STAR));
        let mut landed = false;
        for _ in 0..400 {
            idle(&mut w, 1);
            if w.wish_star.is_some_and(|s| s.landed) {
                landed = true;
                break;
            }
        }
        assert!(landed, "the star lands");
        let s = w.wish_star.unwrap();
        w.player.x = s.x - w.player.w * 0.5;
        w.player.y = s.y - w.player.h * 0.5;
        let evs = idle(&mut w, 2);
        assert!(w.wish_star.is_none() && w.wish_stars == 1);
        assert!(w.player.star_timer > 0, "the Prism Star");
        assert!(has(&evs, "power_star"));
    }

    #[test]
    fn a_guardian_fight_ends_the_wonder_and_none_starts_in_one() {
        let mut w = village();
        assert!(start(&mut w, W_MOON));
        w.guardian.as_mut().unwrap().active = true;
        idle(&mut w, 2);
        assert_eq!(w.wonder, W_NONE);
        w.wonder_wait = 0;
        w.wonder_walk = WALK_NEED;
        idle(&mut w, 10);
        assert_eq!(w.wonder, W_NONE, "never during a fight");
    }

    #[test]
    fn wonders_end_on_travel_and_are_not_saved() {
        let mut w = village();
        assert!(start(&mut w, W_SHOWER));
        idle(&mut w, 60);
        let save = w.to_save_string();
        assert!(w.teleport_to_shrine(0));
        assert_eq!(w.wonder, W_NONE);
        assert!(w.wonder_orbs.is_empty());
        let mut w2 = build_realm_world(0);
        assert!(w2.apply_save(&save));
        assert_eq!(w2.wonder, W_NONE);
        assert_eq!(w2.wonders_seen, 1, "the count is kept");
    }
}
