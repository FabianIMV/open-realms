// ============================================================================
// Revancha de guardianes (3.16), en todos los reinos:
//  - Tras vencer al guardián aparece un gong de bronce en su arena.
//  - Junto al gong pulsa ▲: el guardián vuelve FURIOSO, con 50% más de vida
//    y sus ataques de la fase 2 desde el primer momento.
//  - Si caes o te alejas de la arena, la furia se calma y puedes volver a
//    tocar el gong. El portal del santuario se cierra mientras dura.
//  - La primera victoria da +50 orbes, vida llena, 10000 puntos y el trofeo
//    de furia del reino; repetirla da +15 orbes (y se guarda tu mejor tiempo).
// ============================================================================

use crate::types::*;

/// Distancia horizontal máxima entre el gong y el guardián (casillas)
const GONG_MIN: i32 = 5;
const GONG_MAX: i32 = 13;
/// Te alejas más que esto del gong y la furia se calma
const LEAVE_X: f32 = 40.0 * TS;
const LEAVE_Y: f32 = 26.0 * TS;
const FURY_COOLDOWN: i32 = 120;

impl RealmWorld {
    /// Ubica el gong de la revancha en suelo firme, a unas casillas del
    /// guardián (del lado del portal) y sin pisar santuarios ni tótems.
    pub(crate) fn place_gong(&mut self) {
        let Some(g) = &self.guardian else {
            return;
        };
        let gc = ((g.home_x + g.w * 0.5) / TS).floor() as i32;
        let foot = ((g.home_y + g.h) / TS).round() as i32;
        let side = if self.portal_x > 0.0 && self.portal_x < g.home_x + g.w * 0.5 { -1 } else { 1 };
        // Fila del suelo bajo el guardián (los voladores flotan sobre su arena)
        let mut floor = foot;
        while floor < self.rows as i32 - 1 && !is_solid(self.tile_at(gc, floor)) {
            floor += 1;
        }
        let taken = |w: &RealmWorld, x: f32| {
            (x - w.portal_x).abs() < 3.5 * TS
                || w.shrines.iter().any(|s| (x - s.x).abs() < 2.5 * TS)
                || w.brawls.iter().any(|b| (x - b.x).abs() < 1.6 * TS)
                || w.fishing_spots.iter().any(|f| (x - f.x).abs() < 1.2 * TS)
                // R-30: not under a flipper
                || w.flippers.iter().any(|f| {
                    let tip = f.x - f.side as f32 * f.len;
                    x > f.x.min(tip) - 1.5 * TS && x < f.x.max(tip) + 1.5 * TS
                })
        };
        for s in [side, -side] {
            for k in GONG_MIN..=GONG_MAX {
                let c = gc + s * k;
                if c < 2 || c >= self.cols as i32 - 2 {
                    continue;
                }
                for r in (floor - 5)..=(floor + 4) {
                    let free = |w: &RealmWorld, rr: i32| {
                        let t = w.tile_at(c, rr);
                        !is_solid(t)
                            && !is_water(t)
                            && !is_hazard_sea(t)
                            && t != tile::SPIKES
                            && t != tile::ZARZA
                    };
                    if !is_stable_ground(self.tile_at(c, r)) || !(1..=3).all(|d| free(self, r - d)) {
                        continue;
                    }
                    let x = c as f32 * TS + TS * 0.5;
                    if taken(self, x) {
                        continue;
                    }
                    self.gong_x = x;
                    self.gong_y = r as f32 * TS;
                    return;
                }
            }
        }
    }

    /// ¿El gong está a la vista (guardián vencido y sin revancha en curso)?
    pub fn gong_ready(&self) -> bool {
        self.gong_x > 0.0 && !self.fury && self.guardian.as_ref().is_some_and(|g| g.defeated)
    }

    pub fn near_gong(&self) -> bool {
        let (px, foot) = (self.pcx(), self.player.y + self.player.h);
        self.gong_x > 0.0 && (px - self.gong_x).abs() < 34.0 && (foot - self.gong_y).abs() < 30.0
    }

    pub(super) fn update_rematch(&mut self, events: &mut Vec<RealmEvent>, up_pressed: bool) {
        if self.fury_cool > 0 {
            self.fury_cool -= 1;
        }
        if self.fury {
            self.fury_time += 1;
            let far = (self.pcx() - self.gong_x).abs() > LEAVE_X || (self.pcy() - self.gong_y).abs() > LEAVE_Y;
            if self.player.death_timer > 0 {
                self.end_fury(events, "You fell! The fury calmed down: ring the gong for a rematch");
            } else if far {
                self.end_fury(events, "You left the arena: the fury calmed down");
            }
            return;
        }
        if up_pressed
            && self.gong_ready()
            && self.near_gong()
            && self.fury_cool == 0
            && self.active_brawl.is_none()
            && self.active_trial.is_none()
            && self.player.death_timer <= 0
            && !self.player.climbing
        {
            self.start_fury(events);
        }
    }

    pub(crate) fn start_fury(&mut self, events: &mut Vec<RealmEvent>) {
        let Some(g) = self.guardian.as_mut() else {
            return;
        };
        if self.fury_base_hp == 0 {
            self.fury_base_hp = g.max_hp;
        }
        let base = self.fury_base_hp;
        g.max_hp = base + base / 2;
        g.hp = g.max_hp;
        g.phase = 2;
        g.state = 0;
        g.state_timer = 0;
        g.hurt_timer = 0;
        g.stun = 0;
        g.x = g.home_x;
        g.y = g.home_y;
        g.vx = 1.6;
        g.vy = 0.0;
        g.on_ground = false;
        g.polarity = 1;
        g.needed_color = paint::BLUE;
        g.defeated = false;
        g.active = true;
        let name = g.name;
        self.fury = true;
        self.fury_time = 0;
        self.portal_open = false;
        self.projectiles.retain(|p| p.player_owned);
        let (x, y) = (self.gong_x, self.gong_y - 40.0);
        self.shake = self.shake.max(9.0);
        self.fx(fxk::RING, x, y, fxc::RED, 26);
        self.fx(fxk::BURST, x, y, fxc::ORANGE, 20);
        self.text(x, y - 30.0, "REMATCH!", fxc::RED);
        self.show_hint(
            &format!("{} returns FURIOUS! More health and its worst attacks from the start", name),
            260,
        );
        events.extend([
            RealmEvent::Sfx("gong"),
            RealmEvent::Sfx("boss_roar"),
            RealmEvent::Haptic("heavy"),
        ]);
    }

    pub(super) fn end_fury(&mut self, events: &mut Vec<RealmEvent>, msg: &str) {
        if let Some(g) = self.guardian.as_mut() {
            g.defeated = true;
            g.active = false;
            g.stun = 0;
            g.hp = 0;
        }
        self.fury = false;
        self.fury_cool = FURY_COOLDOWN;
        self.portal_open = true;
        self.projectiles.retain(|p| p.player_owned);
        self.show_hint(msg, 220);
        events.extend([RealmEvent::Sfx("goal_locked"), RealmEvent::Haptic("error")]);
    }

    /// El guardián furioso cae (lo llama `damage_guardian`)
    pub(super) fn win_fury(&mut self, events: &mut Vec<RealmEvent>, x: f32, y: f32) {
        self.fury = false;
        self.fury_cool = FURY_COOLDOWN;
        self.fury_wins += 1;
        let t = self.fury_time;
        let best = self.fury_best == 0 || t < self.fury_best;
        if best {
            self.fury_best = t;
        }
        let name = self.guardian.as_ref().map(|g| g.name).unwrap_or("");
        let time = format!("{}:{:02}", t / 3600, (t / 60) % 60);
        if self.fury_wins == 1 {
            self.orbs += 50;
            self.score += 10000;
            self.player.hp = self.player.max_hp;
            self.text(x, y - 30.0, "FURY TAMED! +50", fxc::GOLD);
            self.show_hint(
                &format!("You tamed {}'s fury in {}! Fury trophy, +50 orbs and full health", name, time),
                360,
            );
        } else {
            self.orbs += 15;
            self.score += 3000;
            let msg = if best {
                format!("Fury tamed again in {}: new record! +15 orbs", time)
            } else {
                format!("Fury tamed again in {}! +15 orbs", time)
            };
            self.text(x, y - 30.0, "AGAIN! +15", fxc::YELLOW);
            self.show_hint(&msg, 260);
        }
        self.fx(fxk::RING, x, y, fxc::RED, 30);
        events.push(RealmEvent::Sfx("gong"));
    }
}

#[cfg(test)]
mod tests {
    use crate::gen::build_realm_world;
    use crate::types::*;

    fn idle(w: &mut RealmWorld, n: usize) {
        for _ in 0..n {
            w.step(RealmInput::default(), 760.0, 360.0);
        }
    }

    fn defeat(w: &mut RealmWorld) {
        let g = w.guardian.as_mut().unwrap();
        g.defeated = true;
        g.active = false;
        g.hp = 0;
        w.portal_open = true;
    }

    fn to_gong(w: &mut RealmWorld) {
        w.player.x = w.gong_x - w.player.w * 0.5;
        w.player.y = w.gong_y - w.player.h;
        w.player.vx = 0.0;
        w.player.vy = 0.0;
        idle(w, 10);
    }

    fn ring(w: &mut RealmWorld) {
        let up = RealmInput { up: true, ..Default::default() };
        w.step(up, 760.0, 360.0);
        idle(w, 2);
    }

    #[test]
    fn every_realm_has_a_gong_on_firm_ground_near_its_guardian() {
        for i in 0..REALM_COUNT {
            let w = build_realm_world(i);
            let g = w.guardian.as_ref().unwrap();
            assert!(w.gong_x > 0.0, "{:?}: no gong", w.realm);
            let (c, r) = ((w.gong_x / TS).floor() as i32, (w.gong_y / TS).round() as i32);
            assert!(is_stable_ground(w.tile_at(c, r)), "{:?}: the gong isn't on solid ground", w.realm);
            for d in 1..=3 {
                assert!(!is_solid(w.tile_at(c, r - d)), "{:?}: the gong is buried", w.realm);
            }
            let dc = ((g.home_x + g.w * 0.5) / TS - w.gong_x / TS).abs();
            assert!((4.0..=14.0).contains(&dc), "{:?}: gong {} tiles from the guardian", w.realm, dc);
        }
    }

    #[test]
    fn the_gong_only_rings_after_beating_the_guardian() {
        let mut w = build_realm_world(0);
        idle(&mut w, 5);
        to_gong(&mut w);
        ring(&mut w);
        assert!(!w.fury, "without beating the guardian, the gong doesn't ring");
        defeat(&mut w);
        to_gong(&mut w);
        ring(&mut w);
        assert!(w.fury, "once beaten, the gong brings the rematch");
        let g = w.guardian.as_ref().unwrap();
        assert!(g.active && !g.defeated && g.phase == 2);
        assert_eq!(g.max_hp, w.fury_base_hp * 3 / 2);
        assert_eq!(g.hp, g.max_hp);
        assert!(!w.portal_open, "the portal closes during the rematch");
        assert_eq!(crate::sim::music_for(&w), "boss");
    }

    #[test]
    fn winning_the_rematch_pays_once_big_and_then_small() {
        let mut w = build_realm_world(3);
        idle(&mut w, 5);
        defeat(&mut w);
        to_gong(&mut w);
        ring(&mut w);
        let orbs = w.orbs;
        w.fury_time = 3000;
        w.win_fury(&mut Vec::new(), 0.0, 0.0);
        assert!(!w.fury);
        assert_eq!((w.fury_wins, w.fury_best, w.orbs), (1, 3000, orbs + 50));
        // Por la vía real: los golpes al guardián furioso
        defeat(&mut w);
        w.fury_cool = 0;
        to_gong(&mut w);
        ring(&mut w);
        assert!(w.fury);
        idle(&mut w, 30);
        let mut events = Vec::new();
        for _ in 0..40 {
            if let Some(g) = w.guardian.as_mut() {
                g.hurt_timer = 0;
                g.stun = 200;
            }
            w.time_freeze = 0;
            w.damage_guardian(&mut events, 2, None);
            if !w.fury {
                break;
            }
        }
        assert!(!w.fury && w.guardian.as_ref().unwrap().defeated, "the furious guardian falls");
        assert_eq!(w.fury_wins, 2);
        assert_eq!(w.orbs, orbs + 65);
        assert!(w.fury_best <= 3000);
        assert!(w.portal_open);
        assert!(w.gong_ready(), "the gong is ready for another rematch");
    }

    #[test]
    fn falling_or_leaving_calms_the_fury() {
        let mut w = build_realm_world(11);
        idle(&mut w, 5);
        defeat(&mut w);
        to_gong(&mut w);
        ring(&mut w);
        assert!(w.fury);
        w.player.invuln = 0;
        w.player.hp = 1;
        w.hurt_player(&mut Vec::new(), w.pcx() + 10.0);
        idle(&mut w, 2);
        assert!(!w.fury, "falling calms it down");
        let g = w.guardian.as_ref().unwrap();
        assert!(g.defeated && !g.active, "the guardian stays beaten");
        assert!(w.portal_open);
        // Alejarse también la calma
        idle(&mut w, 200);
        w.fury_cool = 0;
        to_gong(&mut w);
        ring(&mut w);
        assert!(w.fury);
        w.player.x = w.gong_x + 45.0 * TS;
        idle(&mut w, 2);
        assert!(!w.fury, "far from the arena it calms down");
    }

    #[test]
    fn a_giant_still_flips_the_furious_beetle() {
        let mut w = build_realm_world(11);
        idle(&mut w, 5);
        defeat(&mut w);
        to_gong(&mut w);
        ring(&mut w);
        assert!(w.fury);
        let g = w.guardian.clone().unwrap();
        let gc = (g.home_x + g.w * 0.5) / TS;
        w.player.x = (gc - 5.5) * TS;
        w.player.y = 80.0 * TS - w.player.h;
        w.player.invuln = 99_999;
        idle(&mut w, 2);
        // En la fase 2 alterna saltos y embestidas: el gigante plantado lo frena
        let mut flipped = false;
        for _ in 0..900 {
            w.player.invuln = 99_999;
            let input = if w.size_state == 0 && w.giant_cool == 0 {
                RealmInput { spin: true, ..Default::default() }
            } else {
                RealmInput::default()
            };
            w.step(input, 760.0, 360.0);
            if w.guardian.as_ref().unwrap().stun > 0 {
                flipped = true;
                break;
            }
        }
        assert!(flipped, "the giant also flips the furious Beetle");
    }

    #[test]
    fn fury_records_survive_a_save_and_a_save_mid_fight_loads_calm() {
        let mut w = build_realm_world(0);
        idle(&mut w, 5);
        defeat(&mut w);
        w.fury_wins = 3;
        w.fury_best = 2345;
        to_gong(&mut w);
        ring(&mut w);
        assert!(w.fury);
        let data = w.to_save_string();
        let mut w2 = build_realm_world(0);
        assert!(w2.apply_save(&data));
        assert_eq!((w2.fury_wins, w2.fury_best), (3, 2345));
        assert!(!w2.fury);
        let g = w2.guardian.as_ref().unwrap();
        assert!(g.defeated && !g.active, "it charges with the guardian beaten");
        assert!(w2.portal_open && w2.gong_ready());
    }
}
