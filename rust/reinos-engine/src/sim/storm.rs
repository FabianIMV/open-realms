// ============================================================================
// R-4 y eventos: gancho (péndulo), ráfaga, rayos y pararrayos, nubes frágiles
// y lluvias de estrellas fugaces (también en las noches de R-1).
// ============================================================================

use super::GRAVITY;
use crate::types::*;

const HOOK_RANGE: f32 = 7.5 * TS;
const HOOK_RANGE_LONG: f32 = 10.5 * TS;
const STRIKE_WARN: i32 = 70;

impl RealmWorld {
    pub fn rand(&mut self) -> u32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        x
    }

    fn hook_range(&self) -> f32 {
        if self.upgrades.long_hook {
            HOOK_RANGE_LONG
        } else {
            HOOK_RANGE
        }
    }

    pub fn max_gusts(&self) -> i32 {
        if self.upgrades.double_gust {
            2
        } else {
            1
        }
    }

    fn line_clear(&self, x0: f32, y0: f32, x1: f32, y1: f32) -> bool {
        for i in 1..12 {
            let t = i as f32 / 12.0;
            let c = ((x0 + (x1 - x0) * t) / TS).floor() as i32;
            let r = ((y0 + (y1 - y0) * t) / TS).floor() as i32;
            if self.solid_at(c, r) {
                return false;
            }
        }
        true
    }

    /// X en R-4: lanza el gancho al mejor anillo (arriba y hacia donde miras).
    pub(super) fn try_hook(&mut self, events: &mut Vec<RealmEvent>) {
        if self.player.hooked {
            self.release_hook(events, false);
            return;
        }
        let range = self.hook_range();
        let (px, py) = (self.pcx(), self.pcy());
        let rc = (range / TS).ceil() as i32;
        let pc = (px / TS).floor() as i32;
        let pr = (py / TS).floor() as i32;
        let mut best: Option<(f32, f32, f32, f32)> = None;
        for r in (pr - rc)..=(pr + 1) {
            for c in (pc - rc)..=(pc + rc) {
                if self.tile_at(c, r) != tile::ANCHOR {
                    continue;
                }
                let ax = c as f32 * TS + TS * 0.5;
                let ay = r as f32 * TS + TS * 0.5;
                let (dx, dy) = (ax - px, ay - py);
                let d = dx.hypot(dy);
                if d > range || d < 24.0 || dy > TS || !self.line_clear(px, py, ax, ay) {
                    continue;
                }
                let score = d - dx * self.player.facing * 0.4 + if dy > 0.0 { 160.0 } else { 0.0 };
                if best.is_none_or(|b| score < b.0) {
                    best = Some((score, ax, ay, d));
                }
            }
        }
        let Some((_, ax, ay, d)) = best else {
            let (x, y) = (self.pcx(), self.player.y - 12.0);
            self.text(x, y, "NO RING NEARBY", fxc::STONE);
            events.push(RealmEvent::Sfx("bump"));
            return;
        };
        let p = &mut self.player;
        p.hooked = true;
        p.hook_x = ax;
        p.hook_y = ay;
        // Desde el suelo la cuerda se recoge un poco para despegarte
        p.rope = if p.on_ground {
            (d * 0.72).max(44.0)
        } else {
            d.max(48.0)
        };
        p.on_ground = false;
        p.slamming = false;
        p.climbing = false;
        p.dash_timer = 0;
        p.stuck = StuckState::None;
        p.gusts = if self.upgrades.double_gust { 2 } else { 1 };
        self.hooks_used += 1;
        self.fx(fxk::RING, ax, ay, fxc::GOLD, 10);
        events.extend([RealmEvent::Sfx("hook"), RealmEvent::Haptic("light")]);
    }

    pub(super) fn release_hook(&mut self, events: &mut Vec<RealmEvent>, boost: bool) {
        let p = &mut self.player;
        if !p.hooked {
            return;
        }
        p.hooked = false;
        p.jump_buffer = 0;
        if boost {
            p.vy = p.vy.min(0.0) - 6.8;
            p.vx *= 1.2;
            events.push(RealmEvent::Sfx("spin_jump"));
        }
    }

    /// Péndulo: gravedad + empuje lateral, y la cuerda limita la distancia al anillo.
    pub(super) fn hook_physics(
        &mut self,
        events: &mut Vec<RealmEvent>,
        input: RealmInput,
        jump_pressed: bool,
    ) {
        if jump_pressed {
            self.release_hook(events, true);
            return;
        }
        let range = self.hook_range();
        let (pcx, pcy) = (self.pcx(), self.pcy());
        let p = &mut self.player;
        if input.up {
            p.rope = (p.rope - 3.0).max(44.0);
        }
        if input.down {
            p.rope = (p.rope + 3.0).min(range);
        }
        let dir_x = (input.right as i32 - input.left as i32) as f32;
        if dir_x != 0.0 {
            p.facing = dir_x;
        }
        p.vy = (p.vy + GRAVITY).min(14.0);
        p.vx = (p.vx + dir_x * 0.24) * 0.996;
        // Sin efecto honda: la velocidad hacia el anillo se limita, así recoger
        // la cuerda te eleva suave en vez de lanzarte en círculos.
        let (cx, cy) = (pcx - p.hook_x, pcy - p.hook_y);
        let cd = cx.hypot(cy).max(0.01);
        let (ux, uy) = (cx / cd, cy / cd);
        let radial = p.vx * ux + p.vy * uy;
        if radial < -3.0 {
            let fix = -3.0 - radial;
            p.vx += fix * ux;
            p.vy += fix * uy;
        }
        let (nx, ny) = (pcx + p.vx, pcy + p.vy);
        let (dx, dy) = (nx - p.hook_x, ny - p.hook_y);
        let d = dx.hypot(dy);
        if d > p.rope && d > 0.01 {
            // La cuerda tira de vuelta; si sobra mucha, la recoge poco a poco
            let excess = d - p.rope;
            let keep = d - excess.min((excess * 0.3).max(4.0));
            let tx = p.hook_x + dx / d * keep;
            let ty = p.hook_y + dy / d * keep;
            p.vx = tx - pcx;
            p.vy = ty - pcy;
        }
        let speed = p.vx.hypot(p.vy);
        if speed > 15.0 {
            p.vx *= 15.0 / speed;
            p.vy *= 15.0 / speed;
        }
    }

    /// Y en R-4: ráfaga de viento. En el aire te impulsa hacia arriba; empuja enemigos.
    pub(super) fn gust(&mut self, events: &mut Vec<RealmEvent>) {
        let airborne = !self.player.on_ground && !self.player.swimming;
        if airborne {
            if self.player.gusts <= 0 {
                events.push(RealmEvent::Sfx("bump"));
                return;
            }
            self.release_hook(events, false);
            let p = &mut self.player;
            p.gusts -= 1;
            p.vy = -9.8;
            p.vx *= 1.1;
            p.slamming = false;
        }
        let (cx, cy) = (self.pcx(), self.pcy());
        self.fx(fxk::RING, cx, cy + 10.0, fxc::ICE, 16);
        self.fx(fxk::DUST, cx, cy + 14.0, fxc::WHITE, 10);
        for idx in 0..self.enemies.len() {
            let e = &self.enemies[idx];
            if !e.alive || self.enemy_dormant(idx) {
                continue;
            }
            let dx = e.x + e.w * 0.5 - cx;
            let dy = e.y + e.h * 0.5 - cy;
            if dx.hypot(dy) < 96.0 {
                self.damage_enemy(events, idx, 1, if dx >= 0.0 { 1.0 } else { -1.0 });
                self.enemies[idx].vx = dx.signum() * 6.0;
            }
        }
        if let Some(g) = &self.guardian {
            if g.active && !g.defeated && (g.x + g.w * 0.5 - cx).hypot(g.y + g.h * 0.5 - cy) < 110.0
            {
                self.damage_guardian(events, 1, None);
            }
        }
        events.extend([RealmEvent::Sfx("gust"), RealmEvent::Haptic("light")]);
    }

    pub fn spawn_strike(&mut self, x: f32, top: f32, from_boss: bool) {
        self.strikes.push(Strike {
            x,
            top,
            bottom: top,
            warn: if from_boss { 60 } else { STRIKE_WARN },
            hit: 0,
            from_boss,
        });
    }

    fn storm_zone_at(&self, x: f32, y: f32) -> Option<(f32, f32)> {
        self.zones
            .iter()
            .find(|z| {
                z.kind == ZoneKind::Storm && x > z.x && x < z.x + z.w && y > z.y && y < z.y + z.h
            })
            .map(|z| (z.y, z.y + z.h))
    }

    /// Rayos, nubes frágiles y estrellas fugaces. Se llama una vez por paso.
    pub(super) fn update_storm(&mut self, events: &mut Vec<RealmEvent>, view_w: f32) {
        // --- Tormenta: un rayo cae sobre la columna del jugador (con aviso) ---
        let (px, py) = (self.pcx(), self.pcy());
        if let Some((ztop, _)) = self.storm_zone_at(px, py) {
            if !self.strikes.iter().any(|s| !s.from_boss) {
                self.storm_timer -= 1;
                if self.storm_timer <= 0 {
                    let jitter = (self.rand() % 41) as f32 - 20.0;
                    self.spawn_strike(px + jitter, ztop, false);
                    self.storm_timer = 170 + (self.rand() % 120) as i32;
                    events.push(RealmEvent::Sfx("thunder_warn"));
                }
            }
        } else {
            self.storm_timer = self.storm_timer.max(90);
        }

        let mut i = 0;
        while i < self.strikes.len() {
            if self.strikes[i].warn > 0 {
                // Los rayos del Titán siguen al jugador hasta fijarse
                if self.strikes[i].from_boss && self.strikes[i].warn > 20 {
                    let s = &mut self.strikes[i];
                    s.x += (px - s.x).clamp(-3.4, 3.4);
                }
                self.strikes[i].warn -= 1;
                if self.strikes[i].warn == 0 {
                    self.strike_hits(events, i);
                }
                i += 1;
                continue;
            }
            self.strikes[i].hit -= 1;
            if self.strikes[i].hit <= 0 {
                self.strikes.remove(i);
            } else {
                i += 1;
            }
        }
        for r in &mut self.rods {
            if r.glow > 0 {
                r.glow -= 1;
            }
        }

        // --- Nubes frágiles: tiemblan al pisarlas, caen y reaparecen ---
        if self.player.on_ground {
            let fr = ((self.player.y + self.player.h + 2.0) / TS).floor() as i32;
            let l = ((self.player.x + 2.0) / TS).floor() as i32;
            let r = ((self.player.x + self.player.w - 2.0) / TS).floor() as i32;
            for c in l..=r {
                if self.tile_at(c, fr) == tile::CRUMBLE {
                    let idx = fr as usize * self.cols + c as usize;
                    if !self.crumbles.iter().any(|&(i, _, _)| i == idx) {
                        self.crumbles.push((idx, 26, 0));
                    }
                }
            }
        }
        let mut k = 0;
        while k < self.crumbles.len() {
            let (idx, t, phase) = self.crumbles[k];
            let (c, r) = ((idx % self.cols) as i32, (idx / self.cols) as i32);
            if t > 1 {
                self.crumbles[k].1 -= 1;
                k += 1;
                continue;
            }
            if phase == 0 {
                self.set_tile(c, r, tile::AIR);
                self.fx(
                    fxk::DEBRIS,
                    c as f32 * TS + 16.0,
                    r as f32 * TS + 8.0,
                    fxc::STONE,
                    6,
                );
                events.push(RealmEvent::Sfx("crumble"));
                self.crumbles[k] = (idx, 300, 1);
                k += 1;
            } else {
                let p = &self.player;
                let (bx, by) = (c as f32 * TS, r as f32 * TS);
                let overlap = p.x + p.w > bx && p.x < bx + TS && p.y + p.h > by && p.y < by + TS;
                if overlap {
                    self.crumbles[k].1 = 30;
                    k += 1;
                } else {
                    self.set_tile(c, r, tile::CRUMBLE);
                    self.crumbles.remove(k);
                }
            }
        }

        // --- Lluvia de estrellas fugaces ---
        let shower = match self.realm {
            RealmId::Roots => {
                let phase = (self.clock % self.day_length) as f32 / self.day_length as f32;
                self.is_night && phase > 0.7 && phase < 0.82
            }
            RealmId::Storm => self.frame % 3000 < 600,
            _ => false,
        };
        if shower && self.star_timer == 0 {
            self.show_hint("STAR SHOWER! Catch the shooting stars", 220);
            events.push(RealmEvent::Sfx("star"));
        }
        self.star_timer = if shower { self.star_timer + 1 } else { 0 };
        if shower && self.star_timer % 16 == 0 {
            let x = self.camera_x + (self.rand() % (view_w.max(200.0) as u32 + 160)) as f32;
            let y = self.camera_y - 20.0;
            let id = self.next_id;
            self.next_id += 1;
            self.projectiles.push(Projectile {
                id,
                kind: ProjectileKind::Star,
                x,
                y,
                vx: -1.7,
                vy: 3.1,
                color: paint::ORANGE,
                life: 320,
                max_life: 320,
                player_owned: false,
                radius: 6.0,
            });
        }
    }

    fn strike_hits(&mut self, events: &mut Vec<RealmEvent>, i: usize) {
        let s = self.strikes[i].clone();
        // ¿Un pararrayos cerca? El rayo se desvía hacia él.
        let mut target = s.x;
        let mut rod_hit: Option<usize> = None;
        let mut best = 76.0;
        for (ri, r) in self.rods.iter().enumerate() {
            let d = (r.x - s.x).abs();
            // Sólo si el pararrayos está a cielo abierto bajo el rayo
            let rc = (r.x / TS).floor() as i32;
            let mut rr = (s.top / TS).floor() as i32;
            while rr < self.rows as i32 - 1 && !self.solid_at(rc, rr) {
                rr += 1;
            }
            let exposed = rr == (r.y / TS).round() as i32;
            if d < best && r.y > s.top && exposed {
                best = d;
                rod_hit = Some(ri);
                target = r.x;
            }
        }
        let c = (target / TS).floor() as i32;
        let mut row = (s.top / TS).floor() as i32;
        while row < self.rows as i32 - 1 && !self.solid_at(c, row) {
            row += 1;
        }
        let mut bottom = row as f32 * TS;
        if let Some(ri) = rod_hit {
            bottom = bottom.min(self.rods[ri].y - 40.0);
        }
        self.strikes[i].x = target;
        self.strikes[i].bottom = bottom;
        self.strikes[i].hit = 14;
        self.shake = self.shake.max(8.0);
        self.fx(fxk::BURST, target, bottom, fxc::YELLOW, 18);
        events.extend([RealmEvent::Sfx("thunder"), RealmEvent::Haptic("heavy")]);

        if let Some(ri) = rod_hit {
            let r = &mut self.rods[ri];
            r.glow = 120;
            let (rx, ry, arena, was) = (r.x, r.y, r.arena, r.charged);
            self.fx(fxk::SPARKLE, rx, ry - 50.0, fxc::YELLOW, 26);
            if arena {
                if s.from_boss {
                    if let Some(g) = self.guardian.as_mut() {
                        if g.active && !g.defeated {
                            g.stun = 300;
                            self.show_hint(
                                "THE TITAN IS STUNNED! Stomp it or hit it now",
                                240,
                            );
                            events.push(RealmEvent::Sfx("boss_roar"));
                        }
                    }
                }
            } else if !was {
                self.rods[ri].charged = true;
                self.score += 2500;
                events.extend([RealmEvent::Sfx("fragment"), RealmEvent::Haptic("success")]);
                self.on_fragment_collected(events);
            }
            return;
        }
        if self.realm == RealmId::Savanna {
            // 3.49 (R-34): the thunder the Rhino calls down is a hit like any
            // other of its attacks
            if (self.pcx() - target).abs() < 22.0 && self.player.y + self.player.h > s.top && self.player.y < bottom {
                self.hurt_player(events, target);
            }
            return;
        }
        // Sin pararrayos: daña lo que esté en la columna a cielo abierto
        let p = &self.player;
        if (self.pcx() - target).abs() < 22.0 && p.y + p.h > s.top && p.y < bottom {
            self.player.invuln = 0;
            self.hurt_player(events, target);
            self.show_hint(
                "Lightning! When you see the warning, move... or stand next to a lightning rod",
                200,
            );
        }
        for idx in 0..self.enemies.len() {
            let e = &self.enemies[idx];
            if e.alive
                && (e.x + e.w * 0.5 - target).abs() < 24.0
                && e.y + e.h > s.top
                && e.y < bottom
            {
                self.damage_enemy(events, idx, 3, 1.0);
            }
        }
        if self.tile_at(c, row) == tile::CRACKED {
            self.break_cracked(events, c, row);
        }
    }
}
