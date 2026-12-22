// ============================================================================
// Actores: enemigos con IA propia, los 4 Guardianes y los proyectiles.
// ============================================================================

use super::mirror::LIGHT_SPEED;
use super::paint_fx;
use crate::types::*;

/// Distancia (px) desde el centro de la Sala del Trono a la que se posa el Arlequín
const HARLEQUIN_PERCH: f32 = 11.0 * TS;
/// Ballena de Espuma (R-10): cuánto se aleja del centro de la laguna al nadar
/// en lo alto, cuánto baja en la picada (su lomo queda a 3,4 casillas del
/// suelo: se alcanza con un salto corriendo) y a qué velocidad la cruza
const WHALE_SWAY: f32 = 260.0;
pub const WHALE_DIVE: f32 = 5.6 * TS;
const WHALE_DIVE_SPEED: f32 = 4.2;
/// Búho Eclipse (R-11): cuánto se aleja del centro del claro al planear
const OWL_SWAY: f32 = 240.0;

pub(super) const ENEMY_RESPAWN: i32 = 1800;
/// Largo de la cadena del péndulo (el renderer usa el mismo valor)
pub const PENDULUM_LEN: f32 = 112.0;

impl RealmWorld {
    pub(super) fn enemy_dormant(&self, idx: usize) -> bool {
        (self.enemies[idx].night_only && !self.is_night) || self.reverie_faint(idx)
    }

    pub fn damage_enemy(
        &mut self,
        events: &mut Vec<RealmEvent>,
        idx: usize,
        amount: i32,
        dir: f32,
    ) {
        if idx >= self.enemies.len() || !self.enemies[idx].alive || self.enemies[idx].hurt_timer > 0
        {
            return;
        }
        if self.enemies[idx].kind == EnemyKind::Pendulum {
            // Cuchilla de acero: no se rompe (congela el tiempo para pasar)
            let e = &self.enemies[idx];
            let (x, y) = (e.x + e.w * 0.5, e.y + e.h * 0.5);
            self.fx(fxk::SPARKLE, x, y, fxc::WHITE, 4);
            return;
        }
        if self.enemies[idx].kind == EnemyKind::Shadeling
            && self.enemies[idx].state == 0
            && amount < 99
        {
            // R-11: el sombrío a oscuras es pura sombra (la Estrella sí lo derrota)
            let e = &self.enemies[idx];
            let (x, y) = (e.x + e.w * 0.5, e.y + e.h * 0.5);
            self.fx(fxk::DUST, x, y, fxc::PURPLE, 4);
            return;
        }
        if self.enemies[idx].kind == EnemyKind::Snail && amount < 99 {
            // R-12: la concha del caracol sólo cede ante un gigante (o la Estrella)
            let e = &self.enemies[idx];
            let (x, y) = (e.x + e.w * 0.5, e.y + e.h * 0.5);
            self.fx(fxk::SPARKLE, x, y, fxc::WHITE, 4);
            return;
        }
        // R-27: the first stomp on a checker slime splits it in two
        if self.enemies[idx].kind == EnemyKind::CheckerSlime && self.split_slime(events, idx, amount, dir) {
            return;
        }
        // R-29: the first hit on a balloon hound pops it into a small one
        if self.enemies[idx].kind == EnemyKind::BalloonHound && self.shrink_hound(events, idx, amount, dir) {
            return;
        }
        let e = &mut self.enemies[idx];
        e.hp -= amount;
        e.hurt_timer = 14;
        e.vx = dir * 3.5;
        let ex = e.x + e.w * 0.5;
        let ey = e.y + e.h * 0.5;
        if e.hp <= 0 {
            e.alive = false;
            e.respawn_timer = ENEMY_RESPAWN;
            let kind = e.kind;
            self.combo += 1;
            self.combo_timer = 90;
            let mult = self.combo.clamp(1, 8);
            let pts = 200 * mult;
            self.score += pts;
            self.orbs += 1;
            let label = if mult > 1 {
                format!("+{} x{}", pts, mult)
            } else {
                format!("+{}", pts)
            };
            self.text(
                ex,
                ey - 12.0,
                &label,
                if mult > 1 { fxc::ORANGE } else { fxc::YELLOW },
            );
            self.fx(fxk::BURST, ex, ey, fxc::CREAM, 12);
            let golden = self.enemies[idx].golden;
            events.push(RealmEvent::Kill { kind: kind.as_str(), golden });
            if golden {
                self.golden_reward(events, ex, ey);
            }
            if kind == EnemyKind::Shadeling {
                self.shades_lit += 1;
            }
            // R-29: a balloon hound popped for good
            if kind == EnemyKind::BalloonHound {
                self.hound_pops += 1;
                self.fx(fxk::SPARKLE, ex, ey, fxc::PINK, 10);
                events.push(RealmEvent::Sfx("balloon_pop"));
            }
            // R-25: critters of the dream layer
            if matches!(kind, EnemyKind::DaydreamMoth | EnemyKind::Doorling) {
                self.dream_critters += 1;
            }
            if self.realm == RealmId::Roots && kind != EnemyKind::Shade && self.frame % 3 == 0 {
                self.player.seeds = (self.player.seeds + 1).min(self.player.max_seeds);
            }
            events.extend([RealmEvent::Sfx("stomp"), RealmEvent::Haptic("medium")]);
            if mult >= 3 {
                events.push(RealmEvent::Sfx("combo"));
            }
        } else {
            self.fx(fxk::BURST, ex, ey, fxc::WHITE, 6);
            events.push(RealmEvent::Sfx("kick"));
        }
    }

    /// 3.11.1: los santuarios son zona segura. Un enemigo que nació fuera no
    /// puede entrar: da media vuelta en el borde (así no espera al jugador
    /// donde aparece al viajar o al despertar).
    pub(super) fn ward_shrines(&mut self) {
        const HALF: f32 = crate::gen::SHRINE_WARD;
        for e in self.enemies.iter_mut() {
            if !e.alive || e.arena {
                continue;
            }
            for s in &self.shrines {
                let zx = s.x + 13.0;
                let inside = |x: f32, y: f32, w: f32, h: f32| {
                    (x + w * 0.5 - zx).abs() < HALF + w * 0.5
                        && y + h > s.y - 4.0 * TS
                        && y < s.y + TS
                };
                if inside(e.home_x, e.home_y, e.w, e.h) || !inside(e.x, e.y, e.w, e.h) {
                    continue;
                }
                let left = e.x + e.w * 0.5 < zx;
                e.x = if left { zx - HALF - e.w } else { zx + HALF };
                e.dir = if left { -1.0 } else { 1.0 };
                e.vx = e.dir * e.vx.abs();
            }
        }
    }

    pub(super) fn walker_step(&mut self, idx: usize, speed: f32) {
        let e = &mut self.enemies[idx];
        if e.hurt_timer == 0 {
            e.vx = e.dir * speed;
        } else {
            e.vx *= 0.9;
        }
        e.vy = (e.vy + 0.45).min(8.0);
        let (x, y, w, h, vx, dir) = (e.x, e.y, e.w, e.h, e.vx, e.dir);
        let nx = x + vx;
        let c_edge = ((nx + if dir > 0.0 { w } else { 0.0 }) / TS).floor() as i32;
        let r_mid = ((y + h * 0.5) / TS).floor() as i32;
        let r_foot = ((y + h + 2.0) / TS).floor() as i32;
        let wall = self.solid_at(c_edge, r_mid);
        let ledge = !self.solid_at(c_edge, r_foot)
            && !is_one_way(self.tile_at(c_edge, r_foot), self.is_night);
        let grounded = self.enemies[idx].on_ground;
        let e = &mut self.enemies[idx];
        if wall || (ledge && grounded) {
            e.dir = -e.dir;
        } else {
            e.x = nx;
        }
        e.y += e.vy;
        let c_bot = ((e.x + e.w * 0.5) / TS).floor() as i32;
        let r_bot = ((e.y + e.h) / TS).floor() as i32;
        let tb = self.tile_at(c_bot, r_bot);
        let e = &mut self.enemies[idx];
        e.on_ground = false;
        if is_solid(tb) || is_one_way(tb, self.is_night) {
            e.y = r_bot as f32 * TS - e.h;
            e.vy = 0.0;
            e.on_ground = true;
        }
        if e.y > self.rows as f32 * TS {
            e.alive = false;
            e.respawn_timer = ENEMY_RESPAWN;
        }
    }

    pub(super) fn step_enemies(&mut self, events: &mut Vec<RealmEvent>) {
        let px = self.pcx();
        let py = self.pcy();
        let frozen = self.time_freeze > 0;
        // R-10: los enemigos encerrados en una pompa no actúan ni dañan
        let mut trapped = if self.pompas.is_empty() {
            Vec::new()
        } else {
            self.trapped_enemies()
        };
        // R-16: los bichos dormidos tampoco actúan ni dañan
        trapped.extend(self.sleepers.iter().map(|s| s.enemy));
        for idx in 0..self.enemies.len() {
            if !self.enemies[idx].alive {
                // Reaparición lejos de la cámara para que el mundo siga vivo
                // (los de los Desafíos de Combate sólo aparecen en sus oleadas)
                let e = &mut self.enemies[idx];
                if e.arena {
                    continue;
                }
                if e.respawn_timer > 0 {
                    e.respawn_timer -= 1;
                } else if (e.home_x - px).abs() > 760.0 || (e.home_y - py).abs() > 520.0 {
                    e.alive = true;
                    e.hp = e.max_hp;
                    e.x = e.home_x;
                    e.y = e.home_y;
                    e.vx = 0.0;
                    e.vy = 0.0;
                    e.state = 0;
                    e.timer = 0;
                    // R-29: popped hounds and jacks come back full size
                    if matches!(e.kind, EnemyKind::BalloonHound | EnemyKind::JackCrate) {
                        let (sw, sh, _) = e.kind.stats();
                        e.w = sw;
                        e.h = sh;
                    }
                }
                continue;
            }
            if self.enemy_dormant(idx) {
                continue;
            }
            {
                let e = &mut self.enemies[idx];
                if e.hurt_timer > 0 {
                    e.hurt_timer -= 1;
                }
                if !frozen {
                    e.tick = e.tick.wrapping_add(1);
                }
            }
            if trapped.contains(&(idx as i32)) {
                continue;
            }
            let kind = self.enemies[idx].kind;
            // R-11: farol que una polilla apaga en este fotograma
            let mut snuff: Option<u32> = None;
            let dx = px - (self.enemies[idx].x + self.enemies[idx].w * 0.5);
            let dy = py - (self.enemies[idx].y + self.enemies[idx].h * 0.5);
            if dx.abs() > 900.0 || dy.abs() > 600.0 {
                continue;
            }
            // Con el tiempo congelado nadie se mueve
            if !frozen {
                match kind {
                    EnemyKind::Mole => self.walker_step(idx, 1.3),
                    EnemyKind::Beetle => self.walker_step(idx, 0.8),
                    EnemyKind::Eraser => {
                        self.walker_step(idx, 1.6);
                        let e = &self.enemies[idx];
                        let c = ((e.x + e.w * 0.5) / TS).floor() as i32;
                        let r = ((e.y + e.h + 2.0) / TS).floor() as i32;
                        if self.paint_at(c, r) != paint::NONE {
                            self.set_paint(c, r, paint::NONE);
                        }
                    }
                    EnemyKind::Crab => {
                        let charging = dx.abs() < 180.0 && dy.abs() < 60.0;
                        if charging && self.enemies[idx].hurt_timer == 0 {
                            self.enemies[idx].dir = if dx > 0.0 { 1.0 } else { -1.0 };
                        }
                        self.walker_step(idx, if charging { 2.4 } else { 1.2 });
                        self.enemies[idx].state = charging as u8;
                    }
                    EnemyKind::Inkling => {
                        let e = &mut self.enemies[idx];
                        e.timer += 1;
                        if e.on_ground && e.timer > 75 && dx.abs() < 320.0 {
                            e.timer = 0;
                            e.vy = -8.5;
                            e.dir = if dx > 0.0 { 1.0 } else { -1.0 };
                            e.on_ground = false;
                        }
                        let airborne = !e.on_ground;
                        let speed = if airborne { 2.4 } else { 0.0 };
                        e.state = airborne as u8;
                        // Saltarín: sólo avanza mientras está en el aire
                        let (x, y, w, h) = (e.x, e.y, e.w, e.h);
                        let nx = x + e.dir * speed;
                        let c_edge = ((nx + if e.dir > 0.0 { w } else { 0.0 }) / TS).floor() as i32;
                        let r_mid = ((y + h * 0.5) / TS).floor() as i32;
                        let blocked = self.solid_at(c_edge, r_mid);
                        let e = &mut self.enemies[idx];
                        if blocked {
                            e.dir = -e.dir;
                        } else {
                            e.x = nx;
                        }
                        e.vy = (e.vy + 0.45).min(8.0);
                        e.y += e.vy;
                        let c_bot = ((e.x + e.w * 0.5) / TS).floor() as i32;
                        let r_bot = ((e.y + e.h) / TS).floor() as i32;
                        let tb = self.tile_at(c_bot, r_bot);
                        let e = &mut self.enemies[idx];
                        e.on_ground = false;
                        if (is_solid(tb) || is_one_way(tb, false)) && e.vy >= 0.0 {
                            e.y = r_bot as f32 * TS - e.h;
                            e.vy = 0.0;
                            e.on_ground = true;
                        }
                        if is_hazard_sea(tb) || e.y > self.rows as f32 * TS {
                            e.x = e.home_x;
                            e.y = e.home_y;
                            e.vy = 0.0;
                        }
                    }
                    EnemyKind::Shade => {
                        let e = &mut self.enemies[idx];
                        let d = dx.hypot(dy);
                        if d < 280.0 {
                            let dd = d.max(1.0);
                            e.x += (dx / dd) * 1.5;
                            e.y += (dy / dd) * 1.5;
                            e.dir = if dx > 0.0 { 1.0 } else { -1.0 };
                        } else {
                            let t = e.tick as f32;
                            e.x += e.dir * 1.0;
                            e.y = e.home_y + (t * 0.05).sin() * 20.0;
                            if (e.x - e.home_x).abs() > 120.0 {
                                e.dir = -e.dir;
                            }
                        }
                    }
                    EnemyKind::Gull | EnemyKind::Drone => {
                        let e = &mut self.enemies[idx];
                        let t = e.tick as f32;
                        let speed = if kind == EnemyKind::Drone { 1.0 } else { 1.4 };
                        e.x += e.dir * speed;
                        let target_y = e.home_y + (t * 0.06).sin() * 24.0;
                        if kind == EnemyKind::Drone && dx.abs() < 140.0 && dy > 0.0 && dy < 200.0 {
                            e.y += 1.2; // baja a curiosear
                            e.state = 1;
                        } else {
                            e.y += (target_y - e.y) * 0.08;
                            e.state = 0;
                        }
                        if (e.x - e.home_x).abs() > 150.0 {
                            e.dir = -e.dir;
                            e.x = e.home_x + 150.0 * (e.x - e.home_x).signum();
                        }
                    }
                    EnemyKind::Jelly => {
                        let e = &mut self.enemies[idx];
                        let t = e.tick as f32;
                        e.x += e.dir * 0.6;
                        // Vuelve despacio a su vaivén si algo la sacó de él
                        // (una pompa de R-10, un brote...)
                        let ty = e.home_y + (t * 0.045).sin() * 34.0;
                        if (ty - e.y).abs() > 6.0 {
                            e.y += (ty - e.y) * 0.06;
                        } else {
                            e.y = ty;
                        }
                        if (e.x - e.home_x).abs() > 110.0 {
                            e.dir = if e.x > e.home_x { -1.0 } else { 1.0 };
                        }
                    }
                    EnemyKind::Puffer => {
                        let e = &mut self.enemies[idx];
                        let d = dx.hypot(dy);
                        if d < 220.0 {
                            let dd = d.max(1.0);
                            e.x += (dx / dd) * 0.9;
                            e.y += (dy / dd) * 0.9;
                            e.dir = if dx > 0.0 { 1.0 } else { -1.0 };
                        } else {
                            e.x += e.dir * 0.5;
                            if (e.x - e.home_x).abs() > 90.0 {
                                e.dir = -e.dir;
                            }
                            e.y += (e.home_y - e.y) * 0.02;
                        }
                        e.state = (d < 90.0) as u8;
                        // No sale del agua
                        let c = ((e.x + e.w * 0.5) / TS).floor() as i32;
                        let r = ((e.y + 2.0) / TS).floor() as i32;
                        if !is_water(self.tile_at(c, r)) {
                            self.enemies[idx].y += 2.0;
                        }
                    }
                    EnemyKind::Chomper => {
                        // Planta Mordisco: fija en el suelo, escupe semillas en arco
                        let e = &mut self.enemies[idx];
                        e.vy = (e.vy + 0.45).min(8.0);
                        e.y = (e.y + e.vy).min(e.home_y);
                        if e.y >= e.home_y {
                            e.vy = 0.0;
                        }
                        e.dir = if dx > 0.0 { 1.0 } else { -1.0 };
                        e.timer += 1;
                        let near = dx.abs() < 300.0 && dy.abs() < 200.0;
                        e.state = (near && e.timer > 86) as u8;
                        if near && e.timer >= 110 {
                            e.timer = 0;
                            let (sx, sy) = (e.x + e.w * 0.5, e.y + 6.0);
                            let vx = (dx / 46.0).clamp(-4.6, 4.6);
                            self.spawn_enemy_shot(
                                ProjectileKind::Seed,
                                sx,
                                sy,
                                vx,
                                -6.6,
                                paint::GREEN,
                            );
                            events.push(RealmEvent::Sfx("seed_spit"));
                        } else if !near {
                            e.timer = e.timer.min(60);
                        }
                    }
                    EnemyKind::InkShark => {
                        // Tiburón de Tinta: patrulla el mar y salta si pasas por encima
                        let e = &mut self.enemies[idx];
                        match e.state {
                            0 => {
                                e.x += e.dir * 1.6;
                                e.y = e.home_y + ((e.tick as f32) * 0.08).sin() * 3.0;
                                if (e.x - e.home_x).abs() > 180.0 {
                                    e.dir = -e.dir;
                                    e.x = e.home_x + 180.0 * (e.x - e.home_x).signum();
                                }
                                e.timer += 1;
                                if e.timer > 70 && dx.abs() < 110.0 && dy < 0.0 && dy > -260.0 {
                                    e.state = 1;
                                    e.timer = 0;
                                    e.vy = -11.2;
                                    e.vx = (dx / 30.0).clamp(-3.0, 3.0);
                                    e.dir = if dx > 0.0 { 1.0 } else { -1.0 };
                                    events.push(RealmEvent::Sfx("splash"));
                                }
                            }
                            _ => {
                                e.x += e.vx;
                                e.vy += 0.42;
                                e.y += e.vy;
                                if e.vy > 0.0 && e.y >= e.home_y {
                                    e.y = e.home_y;
                                    e.vy = 0.0;
                                    e.state = 0;
                                    let (x, y) = (e.x + e.w * 0.5, e.home_y);
                                    self.fx(fxk::SPLASH, x, y, fxc::MAGENTA, 10);
                                }
                            }
                        }
                    }
                    EnemyKind::Eel => {
                        // Anguila Eléctrica: nada bajo el agua; se electrifica a ratos
                        let e = &mut self.enemies[idx];
                        let t = e.tick as f32;
                        e.state = if (e.tick % 240) < 50 { 2 } else { 0 };
                        let d = dx.hypot(dy);
                        if d < 190.0 && e.state != 2 {
                            let dd = d.max(1.0);
                            e.x += (dx / dd) * 1.9;
                            e.y += (dy / dd) * 1.4;
                            e.dir = if dx > 0.0 { 1.0 } else { -1.0 };
                            e.state = 1;
                        } else {
                            e.x += e.dir * 1.1;
                            e.y += (e.home_y + (t * 0.07).sin() * 18.0 - e.y) * 0.06;
                            if (e.x - e.home_x).abs() > 150.0 {
                                e.dir = -e.dir;
                            }
                        }
                        if e.state == 2 && e.tick % 240 == 1 {
                            let (x, y) = (e.x + e.w * 0.5, e.y + e.h * 0.5);
                            self.fx(fxk::SPARKLE, x, y, fxc::YELLOW, 8);
                        }
                        let c =
                            ((self.enemies[idx].x + self.enemies[idx].w * 0.5) / TS).floor() as i32;
                        let r = ((self.enemies[idx].y + 2.0) / TS).floor() as i32;
                        if !is_water(self.tile_at(c, r)) {
                            self.enemies[idx].y += 2.0;
                        }
                    }
                    EnemyKind::Turret => {
                        // Torreta: gira hacia ti, avisa y dispara una bola de energía
                        let e = &mut self.enemies[idx];
                        e.dir = if dx > 0.0 { 1.0 } else { -1.0 };
                        let near = dx.abs() < 340.0 && dy.abs() < 70.0;
                        if near {
                            e.timer += 1;
                        } else {
                            e.timer = 0;
                        }
                        e.state = (e.timer > 110) as u8;
                        if e.timer >= 140 {
                            e.timer = 0;
                            let (sx, sy) = (e.x + e.w * 0.5 + e.dir * 12.0, e.y + 9.0);
                            let vx = e.dir * 4.4;
                            self.spawn_enemy_shot(
                                ProjectileKind::BossOrb,
                                sx,
                                sy,
                                vx,
                                0.0,
                                paint::ORANGE,
                            );
                            events.push(RealmEvent::Sfx("boss_shot"));
                        }
                    }
                    EnemyKind::Gargoyle => {
                        // Gárgola: estatua en su torre que se lanza en picada
                        let e = &mut self.enemies[idx];
                        match e.state {
                            0 => {
                                e.y = e.home_y + ((e.tick as f32) * 0.05).sin() * 2.0;
                                if e.timer > 0 {
                                    e.timer -= 1;
                                } else if dx.abs() < 210.0 && dy > -40.0 && dy < 280.0 {
                                    e.state = 1;
                                    e.timer = 56;
                                    let d = dx.hypot(dy).max(1.0);
                                    e.vx = (dx / d) * 4.0;
                                    e.vy = (dy / d) * 4.0;
                                    e.dir = if dx > 0.0 { 1.0 } else { -1.0 };
                                    events.push(RealmEvent::Sfx("gargoyle"));
                                }
                            }
                            1 => {
                                e.x += e.vx;
                                e.y += e.vy;
                                e.vy -= 0.05;
                                e.timer -= 1;
                                if e.timer <= 0 {
                                    e.state = 2;
                                }
                            }
                            _ => {
                                let hx = e.home_x - e.x;
                                let hy = e.home_y - e.y;
                                let d = hx.hypot(hy);
                                if d < 3.0 {
                                    e.x = e.home_x;
                                    e.y = e.home_y;
                                    e.state = 0;
                                    e.timer = 100;
                                } else {
                                    e.x += hx / d * 2.0;
                                    e.y += hy / d * 2.0;
                                    e.dir = if hx > 0.0 { 1.0 } else { -1.0 };
                                }
                            }
                        }
                    }
                    EnemyKind::StormCloud => {
                        // Nubarrón: te persigue por arriba y suelta rayitos
                        let e = &mut self.enemies[idx];
                        let t = e.tick as f32;
                        if dx.abs() < 320.0 && dy > 0.0 && dy < 380.0 {
                            e.x += dx.clamp(-1.3, 1.3);
                            e.dir = if dx > 0.0 { 1.0 } else { -1.0 };
                            e.timer += 1;
                        } else {
                            e.x += (e.home_x - e.x).clamp(-0.8, 0.8);
                            e.timer = e.timer.min(40);
                        }
                        e.y = e.home_y + (t * 0.05).sin() * 8.0;
                        e.state = (e.timer > 70) as u8;
                        if e.timer >= 100 && dx.abs() < 60.0 {
                            e.timer = 0;
                            let (sx, sy) = (e.x + e.w * 0.5, e.y + e.h);
                            self.spawn_enemy_shot(
                                ProjectileKind::Bolt,
                                sx,
                                sy,
                                0.0,
                                3.5,
                                paint::ORANGE,
                            );
                            events.push(RealmEvent::Sfx("zap"));
                        }
                    }
                    EnemyKind::Hawk => {
                        // Halcón: patrulla rápido y cae en picada en diagonal
                        let e = &mut self.enemies[idx];
                        match e.state {
                            0 => {
                                e.x += e.dir * 2.2;
                                e.y = e.home_y + ((e.tick as f32) * 0.09).sin() * 10.0;
                                if (e.x - e.home_x).abs() > 220.0 {
                                    e.dir = -e.dir;
                                    e.x = e.home_x + 220.0 * (e.x - e.home_x).signum();
                                }
                                if e.timer > 0 {
                                    e.timer -= 1;
                                } else if dx.abs() < 240.0
                                    && dx * e.dir > 0.0
                                    && dy > 20.0
                                    && dy < 300.0
                                {
                                    e.state = 1;
                                    e.timer = 60;
                                    let d = dx.hypot(dy).max(1.0);
                                    e.vx = (dx / d) * 5.0;
                                    e.vy = (dy / d) * 5.0;
                                    events.push(RealmEvent::Sfx("hawk"));
                                }
                            }
                            1 => {
                                e.x += e.vx;
                                e.y += e.vy;
                                e.vy -= 0.12;
                                e.timer -= 1;
                                if e.timer <= 0 || e.y < e.home_y - 10.0 {
                                    e.state = 2;
                                }
                            }
                            _ => {
                                e.y += (e.home_y - e.y).clamp(-2.4, 2.4);
                                e.x += e.dir * 2.0;
                                if (e.y - e.home_y).abs() < 3.0 {
                                    e.state = 0;
                                    e.timer = 90;
                                    if (e.x - e.home_x).abs() > 220.0 {
                                        e.dir = (e.home_x - e.x).signum();
                                    }
                                }
                            }
                        }
                    }
                    EnemyKind::Pendulum => {
                        // Péndulo: cuelga de su pivote (home) y barre con la cuchilla
                        let e = &mut self.enemies[idx];
                        let a = ((e.tick as f32) * 0.032).sin() * 1.1;
                        let (pvx, pvy) = (e.home_x + e.w * 0.5, e.home_y);
                        e.x = pvx + a.sin() * PENDULUM_LEN - e.w * 0.5;
                        e.y = pvy + a.cos() * PENDULUM_LEN - e.h * 0.5;
                        e.state = ((a + 1.2) * 100.0).round().clamp(0.0, 255.0) as u8;
                    }
                    EnemyKind::Cuckoo => {
                        // Cucú: se asoma de su reloj y lanza un engranaje hacia ti
                        let shot = {
                            let e = &mut self.enemies[idx];
                            e.dir = if dx > 0.0 { 1.0 } else { -1.0 };
                            if dx.abs() < 360.0 && dy.abs() < 220.0 {
                                e.timer += 1;
                            } else {
                                e.timer = 0;
                            }
                            e.state = (e.timer > 60) as u8;
                            let fire = e.timer == 96;
                            if e.timer >= 140 {
                                e.timer = 0;
                            }
                            fire.then(|| (e.x + e.w * 0.5 + e.dir * 10.0, e.y + e.h * 0.5))
                        };
                        if let Some((sx, sy)) = shot {
                            let d = dx.hypot(dy).max(1.0);
                            self.spawn_enemy_shot(
                                ProjectileKind::Gear,
                                sx,
                                sy,
                                dx / d * 3.6,
                                dy / d * 3.6,
                                paint::ORANGE,
                            );
                            events.push(RealmEvent::Sfx("cuckoo"));
                        }
                    }
                    EnemyKind::Windup => {
                        // Soldadito de cuerda: marcha rápido y se para a darse cuerda
                        let t = {
                            let e = &mut self.enemies[idx];
                            e.timer = (e.timer + 1) % 220;
                            e.timer
                        };
                        let winding = t >= 160;
                        self.walker_step(idx, if winding { 0.0 } else { 2.0 });
                        self.enemies[idx].state = winding as u8;
                    }
                    EnemyKind::NoteHopper => {
                        // Corchea: brinca a cada medio compás, al ritmo de la música
                        let hop = self.beat_timer % 60 == 0;
                        {
                            let e = &mut self.enemies[idx];
                            if hop && e.on_ground && e.hurt_timer == 0 {
                                e.vy = -7.5;
                                e.on_ground = false;
                            }
                        }
                        self.walker_step(idx, 1.3);
                        let e = &mut self.enemies[idx];
                        e.state = (!e.on_ground) as u8;
                    }
                    EnemyKind::Cymbal => {
                        // Platillos: flotan, se abren (aviso) y chocan con una onda
                        let clash = {
                            let e = &mut self.enemies[idx];
                            let t = e.tick as f32;
                            e.x = e.home_x + (t * 0.02).sin() * 40.0;
                            e.y = e.home_y + (t * 0.05).sin() * 10.0;
                            e.dir = if dx > 0.0 { 1.0 } else { -1.0 };
                            e.timer = (e.timer + 1) % 160;
                            e.state = match e.timer {
                                120..=149 => 1,
                                150..=159 => 2,
                                _ => 0,
                            };
                            e.timer == 150
                        };
                        if clash {
                            let (ex, ey) = {
                                let e = &self.enemies[idx];
                                (e.x + e.w * 0.5, e.y + e.h * 0.5)
                            };
                            if dx.abs() < 420.0 && dy.abs() < 260.0 {
                                self.fx(fxk::RING, ex, ey, fxc::GOLD, 20);
                                events.push(RealmEvent::Sfx("cymbal"));
                            }
                            if dx.hypot(dy) < 64.0 {
                                self.hurt_player(events, ex);
                            }
                        }
                    }
                    EnemyKind::Penguin => {
                        // Pingüino: camina torpe y de pronto se lanza de panza hacia ti
                        let t = {
                            let e = &mut self.enemies[idx];
                            e.timer = (e.timer + 1) % 240;
                            if e.timer == 150 && dx.abs() < 420.0 {
                                e.dir = if dx > 0.0 { 1.0 } else { -1.0 };
                            }
                            e.timer
                        };
                        let sliding = (150..230).contains(&t);
                        self.walker_step(idx, if sliding { 4.2 } else { 0.9 });
                        self.enemies[idx].state = sliding as u8;
                    }
                    EnemyKind::Snowman => {
                        // Muñeco de nieve: no se mueve y lanza bolas de nieve en arco
                        self.walker_step(idx, 0.0);
                        let throw = {
                            let e = &mut self.enemies[idx];
                            e.dir = if dx > 0.0 { 1.0 } else { -1.0 };
                            e.timer = (e.timer + 1) % 150;
                            e.state = (e.timer >= 120) as u8;
                            e.timer == 0 && dx.abs() < 380.0 && dy.abs() < 220.0
                        };
                        if throw {
                            let (ex, ey) = {
                                let e = &self.enemies[idx];
                                (e.x + e.w * 0.5, e.y + 6.0)
                            };
                            self.spawn_enemy_shot(
                                ProjectileKind::Snowball,
                                ex,
                                ey,
                                (dx / 46.0).clamp(-5.0, 5.0),
                                -6.0,
                                paint::NONE,
                            );
                            events.push(RealmEvent::Sfx("snow_throw"));
                        }
                    }
                    EnemyKind::Salamander => {
                        // Salamandra: camina despacio, se detiene, se inflama y
                        // escupe una bola de magma en arco hacia ti
                        let (spit, t) = {
                            let e = &mut self.enemies[idx];
                            e.timer = (e.timer + 1) % 200;
                            if e.timer == 150 && dx.abs() < 400.0 {
                                e.dir = if dx > 0.0 { 1.0 } else { -1.0 };
                            }
                            (e.timer == 180 && dx.abs() < 400.0 && dy.abs() < 200.0, e.timer)
                        };
                        let charging = (150..190).contains(&t);
                        self.walker_step(idx, if charging { 0.0 } else { 1.0 });
                        self.enemies[idx].state = charging as u8;
                        if spit {
                            let (ex, ey, dir) = {
                                let e = &self.enemies[idx];
                                (e.x + e.w * 0.5 + e.dir * 12.0, e.y + 4.0, e.dir)
                            };
                            self.spawn_enemy_shot(
                                ProjectileKind::Magma,
                                ex,
                                ey,
                                dir * (dx.abs() / 50.0).clamp(2.2, 5.0),
                                -5.2,
                                paint::ORANGE,
                            );
                            self.fx(fxk::BURST, ex, ey, fxc::ORANGE, 5);
                            events.push(RealmEvent::Sfx("flame"));
                        }
                    }
                    EnemyKind::Icicle => {
                        // Carámbano: tiembla cuando pasas debajo y cae
                        let mut shatter = None;
                        {
                            let e = &mut self.enemies[idx];
                            match e.state {
                                0 => {
                                    e.x = e.home_x;
                                    e.y = e.home_y;
                                    if dx.abs() < 46.0 && dy > 0.0 && dy < 420.0 {
                                        e.state = 1;
                                        e.timer = 22;
                                    }
                                }
                                1 => {
                                    e.timer -= 1;
                                    e.x = e.home_x + if e.timer % 4 < 2 { 1.5 } else { -1.5 };
                                    if e.timer <= 0 {
                                        e.state = 2;
                                        e.x = e.home_x;
                                        e.vy = 0.0;
                                    }
                                }
                                _ => {
                                    e.vy = (e.vy + 0.6).min(12.0);
                                    e.y += e.vy;
                                    shatter = Some((e.x + e.w * 0.5, e.y + e.h));
                                }
                            }
                        }
                        if let Some((x, foot)) = shatter {
                            let c = (x / TS).floor() as i32;
                            let r = (foot / TS).floor() as i32;
                            if self.solid_at(c, r) || is_water(self.tile_at(c, r)) {
                                let e = &mut self.enemies[idx];
                                e.alive = false;
                                e.respawn_timer = 600;
                                self.fx(fxk::DEBRIS, x, foot - 6.0, fxc::ICE, 10);
                                if dx.abs() < 500.0 && dy.abs() < 300.0 {
                                    events.push(RealmEvent::Sfx("icicle"));
                                }
                            }
                        }
                    }
                    EnemyKind::Mimic => {
                        // Reflejo: cerca de ti copia tus pasos al revés (como en
                        // un espejo) y salta cuando saltas; lejos, patrulla
                        let pvx = self.player.vx;
                        let pjump = self.player.vy < -6.0 && !self.player.on_ground;
                        let near = dx.abs() < 340.0 && dy.abs() < 110.0;
                        {
                            let e = &mut self.enemies[idx];
                            if e.timer > 0 {
                                e.timer -= 1;
                            }
                            if near && e.hurt_timer == 0 {
                                if pvx.abs() > 0.3 {
                                    e.dir = if pvx > 0.0 { -1.0 } else { 1.0 };
                                }
                                e.state = 1;
                                if pjump && e.on_ground && e.timer == 0 {
                                    e.vy = -8.6;
                                    e.timer = 30;
                                    e.on_ground = false;
                                }
                            } else {
                                e.state = 0;
                            }
                        }
                        let speed = if near { (pvx.abs() * 0.85).min(4.0) } else { 0.8 };
                        self.walker_step(idx, speed);
                    }
                    EnemyKind::Prism => {
                        // Prisma Vigía: flota girando y te dispara un rayo de luz
                        let fire = {
                            let e = &mut self.enemies[idx];
                            let t = e.tick as f32;
                            e.y = e.home_y + (t * 0.05).sin() * 10.0;
                            e.x = e.home_x + (t * 0.021).sin() * 40.0;
                            e.dir = if dx > 0.0 { 1.0 } else { -1.0 };
                            e.timer = (e.timer + 1) % 170;
                            e.state = (e.timer >= 140) as u8;
                            e.timer == 0 && dx.abs() < 400.0 && dy.abs() < 260.0
                        };
                        if fire {
                            let (ex, ey) = {
                                let e = &self.enemies[idx];
                                (e.x + e.w * 0.5, e.y + e.h * 0.5)
                            };
                            let d = dx.hypot(dy).max(1.0);
                            let sp = LIGHT_SPEED * 0.8;
                            self.spawn_enemy_shot(
                                ProjectileKind::Light,
                                ex,
                                ey,
                                dx / d * sp,
                                dy / d * sp,
                                paint::NONE,
                            );
                            self.fx(fxk::SPARKLE, ex, ey, fxc::CYAN, 6);
                            events.push(RealmEvent::Sfx("light"));
                        }
                    }
                    EnemyKind::Urchin => {
                        // Erizo de Espuma: pasea y, cerca de ti, eriza las púas y apura
                        let near = dx.abs() < 200.0 && dy.abs() < 70.0;
                        self.enemies[idx].state = near as u8;
                        self.walker_step(idx, if near { 1.1 } else { 0.6 });
                    }
                    EnemyKind::BubbleFish => {
                        // Pez Pompero: flota y te sopla pompas que te encierran
                        let fire = {
                            let e = &mut self.enemies[idx];
                            let t = e.tick as f32;
                            let tx = e.home_x + (t * 0.018).sin() * 36.0;
                            let ty = e.home_y + (t * 0.045).sin() * 8.0;
                            e.x += (tx - e.x) * 0.05;
                            e.y += (ty - e.y) * 0.05;
                            e.dir = if dx > 0.0 { 1.0 } else { -1.0 };
                            e.timer = (e.timer + 1) % 170;
                            e.state = (e.timer >= 140) as u8;
                            e.timer == 0 && dx.abs() < 380.0 && dy.abs() < 220.0
                        };
                        if fire {
                            let (mx, my, dir) = {
                                let e = &self.enemies[idx];
                                (e.x + e.w * 0.5 + e.dir * e.w * 0.5, e.y + e.h * 0.5, e.dir)
                            };
                            self.spawn_hostile_pompa(mx, my, dir);
                            if dx.abs() < 500.0 && dy.abs() < 300.0 {
                                events.push(RealmEvent::Sfx("bubble_blow"));
                            }
                        }
                    }
                    EnemyKind::Moth => {
                        // Polilla Lunar: busca el farol más cercano y lo apaga;
                        // si no hay ninguno, revolotea hacia ti
                        let (ex, ey) = {
                            let e = &self.enemies[idx];
                            (e.x + e.w * 0.5, e.y + e.h * 0.5)
                        };
                        let target = self
                            .faroles
                            .iter()
                            .map(|f| (f.id, f.x, f.y, (f.x - ex).hypot(f.y - ey)))
                            .filter(|f| f.3 < super::lantern::MOTH_SEEK)
                            .min_by(|a, b| a.3.total_cmp(&b.3));
                        let e = &mut self.enemies[idx];
                        let t = e.tick as f32;
                        let flutter = (t * 0.25).sin() * 0.9;
                        let (tx, ty, speed): (f32, f32, f32) = if e.timer > 0 {
                            e.timer -= 1;
                            e.state = 3;
                            (e.home_x + e.w * 0.5, e.home_y + e.h * 0.5, 1.4)
                        } else if let Some((id, fx, fy, d)) = target {
                            e.state = 1;
                            if d < 16.0 {
                                snuff = Some(id);
                                e.timer = 150;
                            }
                            (fx, fy - 4.0, 1.9)
                        } else if dx.abs() < 220.0 && dy.abs() < 170.0 {
                            e.state = 2;
                            (px, py, 1.25)
                        } else {
                            e.state = 0;
                            (
                                e.home_x + e.w * 0.5 + (t * 0.02).sin() * 30.0,
                                e.home_y + e.h * 0.5 + (t * 0.05).sin() * 10.0,
                                1.0,
                            )
                        };
                        let (hx, hy) = (tx - ex, ty - ey);
                        let d = hx.hypot(hy).max(1.0);
                        let step = speed.min(d);
                        if e.hurt_timer == 0 {
                            e.x += hx / d * step;
                            e.y += hy / d * step + flutter;
                        }
                        if hx.abs() > 2.0 {
                            e.dir = if hx > 0.0 { 1.0 } else { -1.0 };
                        }
                    }
                    EnemyKind::Ant => {
                        // Hormiga Obrera: camina y acelera si te ve delante
                        let ahead = (dx > 0.0) == (self.enemies[idx].dir > 0.0);
                        let sees = ahead && dx.abs() < 170.0 && dy.abs() < 40.0;
                        self.enemies[idx].state = sees as u8;
                        self.walker_step(idx, if sees { 2.1 } else { 1.0 });
                    }
                    EnemyKind::Snail => {
                        // Caracol: lento; si lo pisas se mete en su concha
                        let e = &mut self.enemies[idx];
                        let speed = if e.state == 1 {
                            e.timer -= 1;
                            if e.timer <= 0 {
                                e.state = 0;
                            }
                            0.0
                        } else {
                            0.45
                        };
                        self.walker_step(idx, speed);
                    }
                    EnemyKind::Ladybug => {
                        // Mariquita: revolotea sobre su casa y, si pasas por
                        // debajo, se lanza en picada; luego vuelve
                        let e = &mut self.enemies[idx];
                        let t = e.tick as f32;
                        match e.state {
                            1 => {
                                e.timer -= 1;
                                if e.hurt_timer == 0 {
                                    e.x += e.vx;
                                    e.y += e.vy;
                                }
                                if e.timer <= 0 {
                                    e.state = 2;
                                }
                            }
                            2 => {
                                let (hx, hy) = (e.home_x - e.x, e.home_y - e.y);
                                let d = hx.hypot(hy).max(1.0);
                                let step = 1.7_f32.min(d);
                                e.x += hx / d * step;
                                e.y += hy / d * step;
                                if hx.abs() > 2.0 {
                                    e.dir = if hx > 0.0 { 1.0 } else { -1.0 };
                                }
                                if d < 4.0 {
                                    e.state = 0;
                                    e.timer = 100;
                                }
                            }
                            _ => {
                                if e.timer > 0 {
                                    e.timer -= 1;
                                }
                                let tx = e.home_x + (t * 0.03).sin() * 40.0;
                                let ty = e.home_y + (t * 0.07).sin() * 8.0;
                                if (tx - e.x).abs() > 1.0 {
                                    e.dir = if tx > e.x { 1.0 } else { -1.0 };
                                }
                                e.x += (tx - e.x) * 0.05;
                                e.y += (ty - e.y) * 0.05;
                                if e.timer == 0 && dx.abs() < 150.0 && dy > 24.0 && dy < 220.0 {
                                    let d = dx.hypot(dy).max(1.0);
                                    e.vx = dx / d * 3.3;
                                    e.vy = dy / d * 3.3;
                                    e.dir = if dx > 0.0 { 1.0 } else { -1.0 };
                                    e.state = 1;
                                    e.timer = ((d / 3.3) as i32 + 12).min(70);
                                }
                            }
                        }
                    }
                    // R-13: caminantes con su propia gravedad y orbitones
                    EnemyKind::Selenite | EnemyKind::Meteorin => self.astro_walker(events, idx),
                    EnemyKind::Orbiter => self.orbiter_step(idx, dx, dy),
                    // R-14: origamis
                    EnemyKind::PaperCrane => self.crane_step(idx, dx, dy),
                    EnemyKind::PaperPlane => self.plane_step(idx, dx, dy),
                    // R-15: criaturas de las dunas
                    EnemyKind::SandFish => self.sandfish_step(events, idx, dx, dy),
                    EnemyKind::RollerBeetle => self.roller_step(events, idx, dx, dy),
                    EnemyKind::Vulture => self.vulture_step(events, idx, dx, dy),
                    // R-16: criaturas del Valle de los Sueños
                    EnemyKind::DreamSheep => self.sheep_step(idx, dx, dy),
                    EnemyKind::Nightmare => self.nightmare_step(idx, dx, dy),
                    EnemyKind::AlarmClock => self.alarm_clock_step(events, idx),
                    // R-17: la feria de fuegos
                    EnemyKind::SparkSprite => self.sprite_step(events, idx, dx, dy),
                    EnemyKind::Firecracker => {
                        // Petardito: pasea; si te ve, enciende su mecha y corre
                        // hacia ti hasta explotar; después queda tiznado y mareado un rato
                        let (lit, sooty) = {
                            let e = &mut self.enemies[idx];
                            if e.state == 0 && e.timer < 0 {
                                e.timer += 1;
                            }
                            if e.state == 0 && e.timer >= 0 && e.hurt_timer == 0 && dx.abs() < 200.0 && dy.abs() < 90.0 {
                                e.state = 1;
                                e.timer = super::fireworks::CRACKER_FUSE;
                            }
                            if e.state == 1 {
                                e.timer -= 1;
                                if dx.abs() > 8.0 {
                                    e.dir = if dx > 0.0 { 1.0 } else { -1.0 };
                                }
                            } else if e.state == 2 {
                                e.timer -= 1;
                                if e.timer <= 0 {
                                    e.state = 0;
                                    e.timer = -150;
                                }
                            }
                            (e.state == 1, e.state == 2)
                        };
                        if lit && self.enemies[idx].tick % 6 == 0 {
                            let e = &self.enemies[idx];
                            let (x, y) = (e.x + e.w * 0.5 - e.dir * 6.0, e.y - 4.0);
                            self.fx(fxk::SPARKLE, x, y, fxc::YELLOW, 1);
                        }
                        let speed = if lit {
                            2.3
                        } else if sooty {
                            0.0
                        } else {
                            0.8
                        };
                        self.walker_step(idx, speed);
                        if lit && self.enemies[idx].timer <= 0 && self.enemies[idx].alive {
                            self.firecracker_blast(events, idx);
                        }
                    }
                    EnemyKind::Pinwheel => {
                        // Molinete: rueda echando chispas y, al parar, se marea
                        let rolling = {
                            let e = &mut self.enemies[idx];
                            e.timer += 1;
                            if e.state == 0 && e.timer >= 200 {
                                e.state = 1;
                                e.timer = 0;
                            } else if e.state == 1 && e.timer >= 110 {
                                e.state = 0;
                                e.timer = 0;
                                if dx.abs() < 300.0 {
                                    e.dir = if dx > 0.0 { 1.0 } else { -1.0 };
                                }
                            }
                            e.state == 0
                        };
                        self.walker_step(idx, if rolling { 2.1 } else { 0.0 });
                        if rolling && self.enemies[idx].tick % 8 == 0 {
                            let e = &self.enemies[idx];
                            let (x, y) = (e.x + e.w * 0.5, e.y + e.h * 0.5);
                            self.fx(fxk::SPARKLE, x, y, fxc::PINK, 1);
                            let (c, r) = ((x / TS).floor() as i32, (y / TS).floor() as i32);
                            if self.tile_at(c, r) == tile::FUSE {
                                self.ignite(events, c, r);
                            }
                        }
                    }
                    // R-18: los Rieles del Expreso
                    EnemyKind::RailRunner => self.rail_runner_step(idx),
                    EnemyKind::CoalImp => self.coal_imp_step(events, idx, dx, dy),
                    EnemyKind::SmokePuff => self.smoke_puff_step(idx, dx, dy),
                    // R-19: el Puerto de Mareas
                    EnemyKind::Mudskipper => self.mudskipper_step(events, idx, dx, dy),
                    EnemyKind::Tidestar => self.tidestar_step(idx, dx, dy),
                    EnemyKind::Sawfish => self.sawfish_step(events, idx, dx, dy),
                    // R-20: el Bosque de las Estaciones
                    EnemyKind::Bumblebee => self.bumblebee_step(idx, dx, dy),
                    EnemyKind::Hedgehog => self.hedgehog_step(idx, dx, dy),
                    EnemyKind::Frostling => self.frostling_step(events, idx, dx, dy),
                    EnemyKind::SledHare => self.sled_hare_step(idx, dx, dy),
                    EnemyKind::Gumdrop => self.gumdrop_step(idx, dx, dy),
                    EnemyKind::SnowSprite => self.snow_sprite_step(idx, dx, dy),
                    // R-22: the Bamboo Peaks
                    EnemyKind::MistFrog => self.mist_frog_step(idx, dx, dy),
                    EnemyKind::KiteSparrow => self.kite_sparrow_step(idx, dx, dy),
                    EnemyKind::NutMonkey => self.nut_monkey_step(events, idx, dx, dy),
                    // R-23: the Haunted Manor
                    EnemyKind::RattleArmor => self.rattle_armor_step(idx, dx, dy),
                    EnemyKind::BelfryBat => self.belfry_bat_step(idx, dx, dy),
                    EnemyKind::SheetSpecter => self.sheet_specter_step(idx, dx, dy),
                    // R-24: the Temple of Ages
                    EnemyKind::SunScarab => self.sun_scarab_step(idx, dx, dy),
                    EnemyKind::DustMummy => self.dust_mummy_step(idx, dx, dy),
                    EnemyKind::GlyphHawk => self.glyph_hawk_step(idx, dx, dy),
                    // R-25: Pastel Reverie
                    EnemyKind::FloatieTelly => self.telly_step(events, idx, dx, dy),
                    EnemyKind::PoolDucky => self.ducky_step(events, idx, dx, dy),
                    EnemyKind::DaydreamMoth => self.moth_step(idx, dx, dy),
                    EnemyKind::Doorling => self.doorling_step(events, idx, dx, dy),
                    // R-26: the Humming Halls
                    EnemyKind::FlickerTube => self.tube_step(events, idx, dx, dy),
                    EnemyKind::SwivelChair => self.chair_step(idx, dx, dy),
                    EnemyKind::CautionHopper => self.hopper_step(events, idx, dx, dy),
                    EnemyKind::Buzzfly => self.buzzfly_step(idx, dx, dy),
                    // R-27: the Corrupted Cartridge
                    EnemyKind::PixelMite => self.mite_step(idx, dx, dy),
                    EnemyKind::LagGhost => self.lag_ghost_step(idx, dx, dy),
                    EnemyKind::CheckerSlime => self.slime_step(idx, dx, dy),
                    EnemyKind::ScanlineBat => self.scanline_bat_step(idx),
                    // R-28: Dusk Plaza
                    EnemyKind::RunawayCart => self.runaway_cart_step(events, idx, dx, dy),
                    EnemyKind::FloorSweeper => self.sweeper_step(idx),
                    EnemyKind::Mannequin => self.mannequin_step(idx, dx, dy),
                    EnemyKind::CourtGull => self.court_gull_step(idx, dx, dy),
                    // R-29: Bounce Fair
                    EnemyKind::BalloonHound => self.hound_step(events, idx, dx, dy),
                    EnemyKind::JackCrate => self.jack_step(events, idx, dx, dy),
                    EnemyKind::StreamerSnake => self.snake_step(events, idx, dx, dy),
                    EnemyKind::BouncyBall => self.ball_step(events, idx),
                    // R-30: Flipper Heights
                    EnemyKind::TiltGremlin => self.gremlin_step(events, idx),
                    EnemyKind::PopBug => self.pop_bug_step(idx),
                    EnemyKind::RailRoller => self.rail_roller_step(idx),
                    EnemyKind::ScoreSprite => self.score_sprite_step(idx, dx, dy),
                    // R-31: the Windmill Highlands
                    EnemyKind::Tumbleweed => self.tumbleweed_step(idx, dx, dy),
                    EnemyKind::Kestrel => self.kestrel_step(events, idx, dx, dy),
                    EnemyKind::WoollyRam => self.woolly_ram_step(events, idx, dx, dy),
                    // R-32: the Shadow Playhouse
                    EnemyKind::ShadowHound => self.shadow_hound_step(idx, dx, dy),
                    EnemyKind::StageRat => self.stage_rat_step(idx, dx, dy),
                    EnemyKind::Marionette => self.marionette_step(events, idx, dx, dy),
                    EnemyKind::SpotlightMoth => self.spot_moth_step(idx, dx, dy),
                    // R-33: the Gearwork Foundry
                    EnemyKind::SparkMite => self.spark_mite_step(idx, dx, dy),
                    EnemyKind::CogCrab => self.cog_crab_step(idx),
                    EnemyKind::SteamImp => self.steam_imp_step(idx, dx, dy),
                    EnemyKind::RivetBat => self.rivet_bat_step(idx, dx, dy),
                    // R-34: the Boomerang Savanna
                    EnemyKind::Meerkat => self.meerkat_step(idx, dx, dy),
                    EnemyKind::Hornbill => self.hornbill_step(idx, dx, dy),
                    EnemyKind::Warthog => self.warthog_step(events, idx, dx, dy),
                    EnemyKind::TermiteSoldier => self.termite_step(idx),
                    // R-35: Honeycomb Apiary
                    EnemyKind::DroneBee => self.drone_bee_step(idx),
                    EnemyKind::WaxGrub => self.wax_grub_step(idx),
                    EnemyKind::PollenMite => self.pollen_mite_step(idx, dx),
                    EnemyKind::WaspGuard => self.wasp_guard_step(idx, dx, dy),
                    // R-36: Coral Caldera
                    EnemyKind::PufferOrb => self.puffer_orb_step(idx),
                    EnemyKind::ReefShrimp => self.reef_shrimp_step(idx, dx),
                    EnemyKind::VentCrab => self.vent_crab_step(idx),
                    EnemyKind::AnemoneJelly => self.anemone_jelly_step(idx),
                    // R-37: Prism Citadel
                    EnemyKind::GlassMoth => self.glass_moth_step(idx),
                    EnemyKind::GargoyleImp => self.gargoyle_imp_step(idx, dx),
                    EnemyKind::BellWisp => self.bell_wisp_step(idx),
                    EnemyKind::ShardKnight => self.shard_knight_step(idx),
                    // R-38: Alchemist's Cellar
                    EnemyKind::FlaskSlime => self.flask_slime_step(idx),
                    EnemyKind::Homunculus => self.homunculus_step(idx, dx),
                    EnemyKind::FumeBat => self.fume_bat_step(idx),
                    EnemyKind::MortarGolem => self.mortar_golem_step(idx),
                    EnemyKind::PaperFrog => {
                        // Rana de Papel: se agacha y salta hacia ti cada tanto
                        {
                            let e = &mut self.enemies[idx];
                            if e.on_ground && e.hurt_timer == 0 {
                                e.timer += 1;
                                let near = dx.abs() < 260.0 && dy.abs() < 140.0;
                                if (near && e.timer >= 80) || e.timer >= 150 {
                                    if near {
                                        e.dir = if dx > 0.0 { 1.0 } else { -1.0 };
                                    }
                                    e.timer = 0;
                                    e.vy = -8.0;
                                    e.on_ground = false;
                                }
                            }
                        }
                        let airborne = !self.enemies[idx].on_ground;
                        self.walker_step(idx, if airborne { 2.4 } else { 0.0 });
                        let e = &mut self.enemies[idx];
                        e.state = if !e.on_ground {
                            2
                        } else if e.timer >= 60 {
                            1
                        } else {
                            0
                        };
                    }
                    EnemyKind::Shadeling => {
                        // Sombrío: a oscuras es intocable y te persigue; con
                        // luz se derrite, anda lento y se le puede pisar
                        let lit = {
                            let e = &self.enemies[idx];
                            self.lit_at(e.x + e.w * 0.5, e.y + e.h * 0.5, 10.0)
                        };
                        if lit && self.enemies[idx].state == 0 {
                            let e = &self.enemies[idx];
                            let (x, y) = (e.x + e.w * 0.5, e.y + e.h * 0.5);
                            self.fx(fxk::SPARKLE, x, y, fxc::YELLOW, 4);
                        }
                        self.enemies[idx].state = lit as u8;
                        let chase = !lit && dx.abs() < 230.0 && dy.abs() < 70.0;
                        if chase && self.enemies[idx].hurt_timer == 0 {
                            self.enemies[idx].dir = if dx > 0.0 { 1.0 } else { -1.0 };
                        }
                        let speed = if lit {
                            0.3
                        } else if chase {
                            1.3
                        } else {
                            0.7
                        };
                        self.walker_step(idx, speed);
                    }
                    EnemyKind::Bat => {
                        let e = &mut self.enemies[idx];
                        match e.state {
                            0 => {
                                if dx.abs() < 170.0 && dy > -20.0 && dy < 260.0 {
                                    e.state = 1;
                                    e.timer = 70;
                                    let d = dx.hypot(dy).max(1.0);
                                    e.vx = (dx / d) * 3.4;
                                    e.vy = (dy / d) * 3.4;
                                    e.dir = if dx > 0.0 { 1.0 } else { -1.0 };
                                }
                            }
                            1 => {
                                e.x += e.vx;
                                e.y += e.vy;
                                e.vy -= 0.04;
                                e.timer -= 1;
                                if e.timer <= 0 {
                                    e.state = 2;
                                }
                            }
                            _ => {
                                let hx = e.home_x - e.x;
                                let hy = e.home_y - e.y;
                                let d = hx.hypot(hy);
                                if d < 3.0 {
                                    e.x = e.home_x;
                                    e.y = e.home_y;
                                    e.state = 0;
                                } else {
                                    e.x += hx / d * 2.2;
                                    e.y += hy / d * 2.2;
                                    e.dir = if hx > 0.0 { 1.0 } else { -1.0 };
                                }
                            }
                        }
                    }
                }
            }

            if let Some(id) = snuff {
                self.snuff_farol(events, id, true);
            }

            // Colisión con el jugador
            let e = &self.enemies[idx];
            if !e.alive {
                continue;
            }
            // El cucú escondido en su reloj no se toca
            if e.kind == EnemyKind::Cuckoo && e.state == 0 {
                continue;
            }
            let p = &self.player;
            if p.x + p.w > e.x + 2.0
                && p.x < e.x + e.w - 2.0
                && p.y + p.h > e.y + 2.0
                && p.y < e.y + e.h
            {
                if p.star_timer > 0 {
                    self.star_hit(events, idx);
                    continue;
                }
                // R-12: el gigante arrolla a cualquiera
                if self.size_state > 0 {
                    self.giant_crush(events, idx);
                    continue;
                }
                // R-23: ghosts, specters and dazed hosts
                if self.realm == RealmId::Manor && self.manor_contact(events, idx) {
                    continue;
                }
                // R-24: young critters are harmless and fossils are stone
                if self.temple_contact(idx) {
                    continue;
                }
                // R-26: critters that sleep in the light or in the dark
                if self.halls_contact(idx) {
                    continue;
                }
                // R-27: a scanline bat whose line is off is just a picture
                if self.cartridge_contact(idx) {
                    continue;
                }
                // R-28: carts, sweepers, mannequins and gulls of the plaza
                if self.plaza_contact(events, idx) {
                    continue;
                }
                // R-29: hounds, jacks in their crates, snakes and balls of the fair
                if self.fair_contact(events, idx) {
                    continue;
                }
                // R-30: pop bugs knock you back, score sprites steal orbs
                if self.flipper_contact(events, idx) {
                    continue;
                }
                // R-31: a ram dizzy from a headwind is harmless
                if self.highlands_contact(idx) {
                    continue;
                }
                // R-32: a faded shadow hound can't be touched
                if self.theater_contact(idx) {
                    continue;
                }
                let e = &self.enemies[idx];
                let p = &self.player;
                let spiky = (e.kind == EnemyKind::Puffer && e.state == 1)
                    || (e.kind == EnemyKind::PufferOrb && e.state == 1)
                    || (e.kind == EnemyKind::Eel && e.state == 2)
                    || e.kind == EnemyKind::Pendulum
                    || e.kind == EnemyKind::Urchin
                    || (e.kind == EnemyKind::Pinwheel && e.state == 0)
                    || (e.kind == EnemyKind::Tidestar && e.state == 1)
                    || (e.kind == EnemyKind::Hedgehog && e.state == 1);
                let stomp = p.vy > 0.0 && p.y + p.h - p.vy <= e.y + e.h * 0.55 && !spiky;
                let ex = e.x + e.w * 0.5;
                let shade_dark = e.kind == EnemyKind::Shadeling && e.state == 0;
                let shell = e.kind == EnemyKind::Snail;
                let hidden = shell && e.state == 1;
                if stomp && shell {
                    // R-12: rebotas en la concha y el caracol se esconde
                    self.player.vy = if self.prev_jump { -10.0 } else { -8.0 };
                    self.player.jump_rising = self.prev_jump;
                    let (x, y) = (ex, e.y);
                    self.fx(fxk::SPARKLE, x, y, fxc::WHITE, 6);
                    events.push(RealmEvent::Sfx("bump"));
                    let e = &mut self.enemies[idx];
                    e.state = 1;
                    e.timer = 150;
                    let golden = e.golden;
                    if !golden && self.hint_timer == 0 {
                        self.show_hint("Snail shell! Only a GIANT (Y) can crush it", 220);
                    }
                } else if hidden {
                    // Metido en su concha no muerde
                } else if stomp && shade_dark {
                    // R-11: rebotas en la sombra sin hacerle nada
                    self.player.vy = if self.prev_jump { -9.5 } else { -7.5 };
                    self.player.jump_rising = self.prev_jump;
                    let (x, y) = (ex, e.y);
                    self.fx(fxk::DUST, x, y, fxc::PURPLE, 6);
                    events.push(RealmEvent::Sfx("bump"));
                    if !self.enemies[idx].golden && self.hint_timer == 0 {
                        self.show_hint("It's pure shadow! Light it up with a lantern (X) or a flash (Y)", 220);
                    }
                } else if stomp || p.dash_timer > 0 || p.slamming || p.drill_up > 0 {
                    let dir = self.player.facing;
                    let dmg = if stomp && e.kind == EnemyKind::Beetle {
                        1
                    } else {
                        2
                    };
                    let puff = e.kind == EnemyKind::SmokePuff;
                    self.damage_enemy(events, idx, dmg, dir);
                    if stomp && puff {
                        // R-18: el humito te impulsa muy alto
                        self.player.vy = -14.5;
                        self.player.jump_rising = false;
                        self.player.air_jumps = if self.upgrades.double_jump { 1 } else { 0 };
                        self.combo_timer = 90;
                        let (x, y) = (self.pcx(), self.player.y + self.player.h);
                        self.fx(fxk::DUST, x, y, fxc::WHITE, 10);
                    } else if stomp {
                        self.player.vy = if self.prev_jump { -11.0 } else { -8.6 };
                        self.player.jump_rising = self.prev_jump;
                        self.player.air_jumps = if self.upgrades.double_jump { 1 } else { 0 };
                        self.combo_timer = 90;
                    }
                } else if self.float_timer > 0 && self.player.invuln == 0 && !frozen {
                    // R-10: la burbuja te protege de un toque y revienta
                    self.pop_float(events, false);
                    self.player.invuln = self.player.invuln.max(45);
                    self.player.vy = -3.0;
                } else if !frozen {
                    self.hurt_player(events, ex);
                }
            }
        }
    }

    pub fn damage_guardian(
        &mut self,
        events: &mut Vec<RealmEvent>,
        amount: i32,
        color_hit: Option<u8>,
    ) {
        let pol = self.player.polarity;
        let frozen = self.time_freeze > 0;
        let mut end_freeze = false;
        let Some(ref mut g) = self.guardian else {
            return;
        };
        if !g.active || g.defeated || g.hurt_timer > 0 {
            return;
        }
        let (gx, gy) = (g.x + g.w * 0.5, g.y);
        if g.kind == GuardianKind::ChromaKraken {
            if let Some(ch) = color_hit {
                if ch != g.needed_color {
                    let need = g.needed_color;
                    self.text(gx, gy - 14.0, "USE THE AURA'S COLOR!", paint_fx(need));
                    events.push(RealmEvent::Sfx("goal_locked"));
                    return;
                }
                g.needed_color = (g.needed_color % 3) + 1;
            }
        } else if g.kind == GuardianKind::MagnetLeviathan && g.polarity == pol {
            self.text(gx, gy - 14.0, "FLIP YOUR POLE (Y)!", fxc::SKY);
            events.push(RealmEvent::Sfx("goal_locked"));
            return;
        } else if g.kind == GuardianKind::StormTitan {
            if g.stun <= 0 {
                self.text(gx, gy - 14.0, "THUNDER SHIELD!", fxc::YELLOW);
                events.push(RealmEvent::Sfx("goal_locked"));
                return;
            }
            g.stun = (g.stun - 70).max(1);
        } else if g.kind == GuardianKind::ClockMaster {
            if !frozen {
                self.text(gx, gy - 14.0, "TIME PROTECTS IT! (X)", fxc::GOLD);
                events.push(RealmEvent::Sfx("goal_locked"));
                return;
            }
            // Un golpe por cada congelación: el golpe lo libera
            end_freeze = true;
        } else if g.kind == GuardianKind::Maestro {
            if g.stun <= 0 {
                self.text(gx, gy - 14.0, "RING THE 3 BELLS! (X)", fxc::GOLD);
                events.push(RealmEvent::Sfx("goal_locked"));
                return;
            }
            g.stun = (g.stun - 70).max(1);
        } else if g.kind == GuardianKind::Yeti {
            if g.stun <= 0 {
                self.text(gx, gy - 14.0, "LIGHT THE 3 BRAZIERS! (Y)", fxc::ICE);
                events.push(RealmEvent::Sfx("goal_locked"));
                return;
            }
            g.stun = (g.stun - 80).max(1);
        } else if g.kind == GuardianKind::MagmaColossus {
            if g.stun <= 0 {
                self.text(gx, gy - 14.0, "TOPPLE IT IN THE AIR! (Y)", fxc::ORANGE);
                events.push(RealmEvent::Sfx("goal_locked"));
                return;
            }
            g.stun = (g.stun - 70).max(1);
        } else if g.kind == GuardianKind::GlassHarlequin {
            if g.stun <= 0 {
                self.text(gx, gy - 14.0, "SEND ITS LIGHT BACK! (X/Y)", fxc::CYAN);
                events.push(RealmEvent::Sfx("goal_locked"));
                return;
            }
            g.stun = (g.stun - 70).max(1);
        } else if g.kind == GuardianKind::FoamWhale {
            // `stun` = 1 solo durante el pisotón sobre su lomo (ver el contacto)
            if g.stun <= 0 {
                self.text(gx, gy - 14.0, "STOMP ITS BACK! Ride up on a bubble", fxc::SKY);
                events.push(RealmEvent::Sfx("goal_locked"));
                return;
            }
            g.stun = 0;
        } else if g.kind == GuardianKind::EclipseOwl {
            if g.stun <= 0 {
                self.text(gx, gy - 14.0, "DAZZLE IT WITH A LANTERN! (X/Y)", fxc::YELLOW);
                events.push(RealmEvent::Sfx("goal_locked"));
                return;
            }
            g.stun = (g.stun - 70).max(1);
        } else if g.kind == GuardianKind::ArmoredBeetle {
            if g.stun <= 0 {
                self.text(gx, gy - 14.0, "SHELL! GROW GIANT (Y)", fxc::ORANGE);
                events.push(RealmEvent::Sfx("goal_locked"));
                return;
            }
            g.stun = (g.stun - 90).max(1);
        } else if g.kind == GuardianKind::WanderingComet {
            if g.stun <= 0 {
                self.text(gx, gy - 14.0, "IT BURNS! THROW A STAR AT IT (Y)", fxc::ORANGE);
                events.push(RealmEvent::Sfx("goal_locked"));
                return;
            }
            g.stun = (g.stun - 60).max(1);
        } else if g.kind == GuardianKind::PaperMonarch {
            if g.stun <= 0 {
                self.text(gx, gy - 14.0, "GLUE PAPER IN ITS PATH (Y)!", fxc::ORANGE);
                events.push(RealmEvent::Sfx("goal_locked"));
                return;
            }
            g.stun = (g.stun - 70).max(1);
        } else if g.kind == GuardianKind::HourglassScorpion {
            if g.stun <= 0 {
                self.text(gx, gy - 14.0, "POUR SAND ON THE MOUND (Y)!", fxc::ORANGE);
                events.push(RealmEvent::Sfx("goal_locked"));
                return;
            }
            g.stun = (g.stun - 70).max(1);
        } else if g.kind == GuardianKind::Insomniac {
            if g.stun <= 0 {
                self.text(gx, gy - 14.0, "SING TO IT WHEN IT YAWNS (X)!", fxc::PURPLE);
                events.push(RealmEvent::Sfx("goal_locked"));
                return;
            }
            g.stun = (g.stun - 70).max(1);
        } else if g.kind == GuardianKind::PowderPhoenix {
            if g.stun <= 0 {
                self.text(gx, gy - 14.0, "LIGHT ITS TOWER'S FUSE!", fxc::ORANGE);
                events.push(RealmEvent::Sfx("goal_locked"));
                return;
            }
            g.stun = (g.stun - 60).max(1);
        } else if g.kind == GuardianKind::IronExpress {
            if g.stun <= 0 {
                self.text(gx, gy - 14.0, "SET THE SWITCH UPHILL (X)!", fxc::ORANGE);
                events.push(RealmEvent::Sfx("goal_locked"));
                return;
            }
            g.stun = (g.stun - 60).max(1);
        } else if g.kind == GuardianKind::BellshellKing {
            if g.stun <= 0 {
                self.text(gx, gy - 14.0, "LOWER THE TIDE (Y) WHILE IT SWIMS!", fxc::SKY);
                events.push(RealmEvent::Sfx("goal_locked"));
                return;
            }
            g.stun = (g.stun - 60).max(1);
        } else if g.kind == GuardianKind::ElderStag {
            if g.stun <= 0 {
                self.text(gx, gy - 14.0, "FREEZE ITS POND (WINTER) BEFORE IT CHARGES!", fxc::ICE);
                events.push(RealmEvent::Sfx("goal_locked"));
                return;
            }
            g.stun = (g.stun - 60).max(1);
        } else if g.kind == GuardianKind::GingerbreadGolem {
            if g.stun <= 0 {
                self.text(gx, gy - 14.0, "SLIDE A GIFT INTO IT: TILT THE GLOBE!", fxc::ICE);
                events.push(RealmEvent::Sfx("goal_locked"));
                return;
            }
            g.stun = (g.stun - 60).max(1);
        } else if g.kind == GuardianKind::JadeMantis {
            if g.stun <= 0 {
                self.text(gx, gy - 14.0, "GROW A BAMBOO UNDER IT! (X)", fxc::GREEN);
                events.push(RealmEvent::Sfx("goal_locked"));
                return;
            }
            g.stun = (g.stun - 60).max(1);
        } else if g.kind == GuardianKind::PhantomDuke {
            if g.stun <= 0 {
                self.text(gx, gy - 14.0, "SPOOK HIM AS A GHOST! (X)", fxc::PURPLE);
                events.push(RealmEvent::Sfx("goal_locked"));
                return;
            }
            // Every stomp wakes him up: he flies back up, furious
            g.stun = 0;
        } else if g.kind == GuardianKind::EonSphinx {
            if g.stun <= 0 {
                self.text(gx, gy - 14.0, "AGE THE BRIDGE UNDER IT! (Y)", fxc::GOLD);
                events.push(RealmEvent::Sfx("goal_locked"));
                return;
            }
            g.stun = (g.stun - 60).max(1);
        } else if g.kind == GuardianKind::DreamingSet {
            // R-25: a dream can't hurt it, and only a drop from the walkway
            // of dreams above it does (`stun` = 1 only during that stomp)
            if self.eyes_closed {
                self.text(gx, gy - 14.0, "OPEN YOUR EYES OVER IT! (X)", fxc::PINK);
                events.push(RealmEvent::Sfx("goal_locked"));
                return;
            }
            if g.stun <= 0 {
                self.text(gx, gy - 14.0, "DROP ON IT FROM THE DREAM ABOVE!", fxc::PINK);
                events.push(RealmEvent::Sfx("goal_locked"));
                return;
            }
            g.stun = 0;
        } else if g.kind == GuardianKind::OldFlicker {
            // R-26: up on its rail nothing reaches it; only a stomp while it
            // lies dazed on the floor (after it fell in the dark) hurts it
            if g.stun <= 0 {
                self.text(gx, gy + 56.0, "SWITCH OFF ITS LIGHT! (X)", fxc::YELLOW);
                events.push(RealmEvent::Sfx("goal_locked"));
                return;
            }
            g.stun = 0;
            g.state = super::halls::FL_RISE;
            g.state_timer = 0;
        } else if g.kind == GuardianKind::FragmentedSprite {
            // R-27: nothing touches it; only a shard pasted into the
            // Checksum Altar (which sets `stun` for that one hit) hurts it
            if g.stun <= 0 {
                self.text(gx, gy - 14.0, "COPY A SHARD (Y), PASTE IT IN THE ALTAR (X)!", fxc::MAGENTA);
                events.push(RealmEvent::Sfx("goal_locked"));
                return;
            }
            g.stun = 0;
        } else if g.kind == GuardianKind::MarbleBust {
            // R-28: solid marble; only a splash into the fountain (which
            // sets `stun` for that one hit) hurts it
            if g.stun <= 0 {
                self.text(gx, gy - 14.0, "SOLID MARBLE! FLIP IT INTO THE FOUNTAIN (X)", fxc::PINK);
                events.push(RealmEvent::Sfx("goal_locked"));
                return;
            }
            g.stun = 0;
        } else if g.kind == GuardianKind::GrandPuff {
            // R-29: an inflatable; only a seam burst by pumping its tail
            // valve (which sets `stun` for that one hit) hurts it
            if g.stun <= 0 {
                self.text(gx, gy - 14.0, "IT'S AN INFLATABLE! PUMP ITS TAIL VALVE (X)", fxc::PINK);
                events.push(RealmEvent::Sfx("goal_locked"));
                return;
            }
            g.stun = 0;
        } else if g.kind == GuardianKind::TempestKite {
            if g.stun <= 0 {
                self.text(gx, gy - 14.0, "CALM THE WIND (Y) TO GROUND IT!", fxc::SKY);
                events.push(RealmEvent::Sfx("goal_locked"));
                return;
            }
            g.stun = (g.stun - 60).max(1);
        } else if g.kind == GuardianKind::ThunderRhino {
            if g.stun <= 0 {
                self.text(gx, gy - 14.0, "DROP A LOG ON IT!", fxc::YELLOW);
                events.push(RealmEvent::Sfx("goal_locked"));
                return;
            }
            // 3.49: one hit and it throws you off, back on its feet
            g.stun = 0;
            g.state = super::savanna::RHINO_SHAKE;
            g.state_timer = 0;
        } else if g.kind == GuardianKind::BrassColossus {
            if g.stun <= 0 {
                self.text(gx, gy - 14.0, "SWING A GEAR ARM ONTO IT!", fxc::ORANGE);
                events.push(RealmEvent::Sfx("goal_locked"));
                return;
            }
            g.stun = (g.stun - 60).max(1);
        } else if g.kind == GuardianKind::GrandMarionette {
            if g.stun <= 0 {
                self.text(gx, gy - 14.0, "PUT IT IN A SHADOW!", fxc::PURPLE);
                events.push(RealmEvent::Sfx("goal_locked"));
                return;
            }
            g.stun = (g.stun - 60).max(1);
        } else if g.kind == GuardianKind::RoyalHornet {
            if g.stun <= 0 {
                self.text(gx, gy - 14.0, "GUM ITS WINGS WITH HONEY (X)!", fxc::GOLD);
                events.push(RealmEvent::Sfx("goal_locked"));
                return;
            }
            // 3.49: one hit and it takes off, out of reach for a while
            g.stun = 0;
            g.state = super::apiary::HORNET_AWAY;
            g.state_timer = 0;
        } else if g.kind == GuardianKind::SteamNautilus {
            if g.stun <= 0 {
                self.text(gx, gy - 14.0, "FLIP IT WITH A GEYSER (Y)!", fxc::CYAN);
                events.push(RealmEvent::Sfx("goal_locked"));
                return;
            }
            // 3.49: one hit and it drifts off, out of reach for a while
            g.stun = 0;
            g.state = super::caldera::NAUT_AWAY;
            g.state_timer = 0;
        } else if g.kind == GuardianKind::PrismGargoyle {
            if g.stun <= 0 {
                self.text(gx, gy - 14.0, "MATCH ITS COLOR (X) + RAY (Y)!", fxc::MAGENTA);
                events.push(RealmEvent::Sfx("goal_locked"));
                return;
            }
            // One stomp per daze: the blow wakes it up
            g.stun = if amount >= 2 { g.stun.min(26) } else { (g.stun - 60).max(1) };
        } else if g.kind == GuardianKind::GrandAlembic {
            if g.stun <= 0 {
                self.text(gx, gy - 14.0, "TOSS A FLASK (X) INTO IT!", fxc::MINT);
                events.push(RealmEvent::Sfx("goal_locked"));
                return;
            }
            // One stomp per daze: the blow gets it back on its feet
            g.stun = if amount >= 2 { g.stun.min(26) } else { (g.stun - 60).max(1) };
        } else if g.kind == GuardianKind::JackpotWarden {
            // R-30: only a jackpot (all three chest targets dimmed by steel
            // balls, which sets `stun` for that one hit) hurts it
            if g.stun <= 0 {
                self.text(gx, gy - 14.0, "ONLY STEEL BALLS GET THROUGH! DIM ITS 3 TARGETS", fxc::CYAN);
                events.push(RealmEvent::Sfx("goal_locked"));
                return;
            }
            g.stun = 0;
        }
        if end_freeze {
            self.time_freeze = self.time_freeze.min(24);
        }

        let Some(ref mut g) = self.guardian else {
            return;
        };
        g.hp -= amount;
        g.hurt_timer = 26;
        let entered_phase2 = g.phase == 1 && g.hp <= g.max_hp / 2;
        if entered_phase2 {
            g.phase = 2;
        }
        let gx = g.x + g.w * 0.5;
        let gy = g.y + g.h * 0.5;
        let hp_left = g.hp;
        self.shake = self.shake.max(7.0);
        self.fx(fxk::BURST, gx, gy, fxc::YELLOW, 18);
        events.extend([RealmEvent::Sfx("boss_hit"), RealmEvent::Haptic("heavy")]);
        if entered_phase2 && hp_left > 0 {
            self.show_hint("The guardian is enraged! (PHASE 2)", 200);
            events.push(RealmEvent::Sfx("boss_roar"));
        }

        if hp_left <= 0 {
            if let Some(ref mut g2) = self.guardian {
                g2.defeated = true;
                g2.active = false;
            }
            self.portal_open = true;
            self.score += 5000;
            self.projectiles.retain(|p| p.player_owned);
            self.fx(fxk::BURST, gx, gy, fxc::GOLD, 40);
            self.fx(fxk::RING, gx, gy, fxc::YELLOW, 24);
            self.shake = 12.0;
            if self.fury {
                self.win_fury(events, gx, gy);
            } else {
                self.show_hint("GUARDIAN DEFEATED! Press ▲ at the shrine's portal when you're ready to leave", 400);
            }
            events.extend([
                RealmEvent::Sfx("boss_defeat"),
                RealmEvent::Haptic("success"),
            ]);
        }
    }

    pub(super) fn spawn_enemy_shot(
        &mut self,
        kind: ProjectileKind,
        x: f32,
        y: f32,
        vx: f32,
        vy: f32,
        color: u8,
    ) {
        let id = self.next_id;
        self.next_id += 1;
        self.projectiles.push(Projectile {
            id,
            kind,
            x,
            y,
            vx,
            vy,
            color,
            life: 160,
            max_life: 160,
            player_owned: false,
            radius: if kind == ProjectileKind::Rock {
                9.0
            } else {
                8.0
            },
        });
    }

    pub(super) fn step_guardian(&mut self, events: &mut Vec<RealmEvent>) {
        let active = self
            .guardian
            .as_ref()
            .is_some_and(|g| g.active && !g.defeated);
        if !active {
            return;
        }
        let px = self.pcx();
        let py = self.pcy();
        let player_grounded = self.player.on_ground;
        let frozen = self.time_freeze > 0;
        let mut shots: Vec<(ProjectileKind, f32, f32, f32, f32, u8)> = Vec::new();
        let mut bolts: Vec<(f32, f32)> = Vec::new();
        let mut quake = false;
        // R-11: el Búho despierta y apaga los faroles cercanos
        let mut owl_gust: Option<(f32, f32)> = None;
        // R-12: el Escarabajo choca con el borde de su claro
        let mut beetle_crash: Option<(f32, f32)> = None;

        // Física de suelo para el Topo Rey
        let (gx_floor, gfoot) = {
            let g = self.guardian.as_ref().unwrap();
            (g.x + g.w * 0.5, g.y + g.h)
        };
        let floor_hit = {
            let c = (gx_floor / TS).floor() as i32;
            let r = ((gfoot + 1.0) / TS).floor() as i32;
            self.solid_at(c, r) || self.solid_at(c - 1, r) || self.solid_at(c + 1, r)
        };

        if let Some(ref mut g) = self.guardian {
            if g.hurt_timer > 0 {
                g.hurt_timer -= 1;
            }
            g.state_timer += 1;
            let rage = if g.phase == 2 { 1.45 } else { 1.0 };
            let gx = g.x + g.w * 0.5;
            let gy = g.y + g.h * 0.5;
            let d = (px - gx).hypot(py - gy).max(1.0);
            match g.kind {
                GuardianKind::KingMole => {
                    match g.state {
                        0 => {
                            // Camina hacia el jugador dentro de su arena
                            let dir = if px > gx { 1.0 } else { -1.0 };
                            g.vx = dir * 1.5 * rage;
                            g.x += g.vx;
                            g.x = g.x.clamp(g.home_x - 220.0, g.home_x + 220.0);
                            if g.state_timer % (if g.phase == 2 { 80 } else { 110 }) == 0 {
                                g.state = 1;
                                g.vy = -11.5;
                                g.vx = ((px - gx) / 40.0).clamp(-4.0, 4.0);
                                g.on_ground = false;
                            } else if g.phase == 2 && g.state_timer % 70 == 35 {
                                shots.push((
                                    ProjectileKind::Rock,
                                    gx,
                                    g.y + 10.0,
                                    ((px - gx) / d) * 4.5,
                                    -5.0,
                                    paint::ORANGE,
                                ));
                            }
                        }
                        _ => {
                            g.vy = (g.vy + 0.5).min(12.0);
                            g.x = (g.x + g.vx).clamp(g.home_x - 240.0, g.home_x + 240.0);
                            g.y += g.vy;
                            if g.vy > 0.0 && (floor_hit || g.y >= g.home_y) {
                                g.y = g.home_y.min(g.y);
                                g.vy = 0.0;
                                g.state = 0;
                                g.on_ground = true;
                                quake = true;
                            }
                        }
                    }
                }
                GuardianKind::ChromaKraken => {
                    let t = g.state_timer as f32 * 0.035 * rage;
                    g.x = g.home_x + t.sin() * 190.0;
                    g.y = g.home_y + (t * 2.0).cos() * 40.0;
                    let period = if g.phase == 2 { 70 } else { 90 };
                    if g.state_timer % period == 0 {
                        let (ux, uy) = ((px - gx) / d, (py - gy) / d);
                        shots.push((
                            ProjectileKind::BossOrb,
                            gx,
                            gy,
                            ux * 4.4,
                            uy * 4.4,
                            g.needed_color,
                        ));
                        if g.phase == 2 {
                            for a in [-0.35f32, 0.35] {
                                let (s, c) = a.sin_cos();
                                shots.push((
                                    ProjectileKind::BossOrb,
                                    gx,
                                    gy,
                                    (ux * c - uy * s) * 4.0,
                                    (ux * s + uy * c) * 4.0,
                                    g.needed_color,
                                ));
                            }
                        }
                    }
                }
                GuardianKind::MagnetLeviathan => {
                    let t = g.state_timer as f32 * 0.04 * rage;
                    g.x = g.home_x + t.cos() * 200.0;
                    g.y = g.home_y - 50.0 + (t * 1.5).sin() * 60.0;
                    if g.state_timer % 180 == 0 {
                        g.polarity = -g.polarity;
                    }
                    let col = if g.polarity == 1 {
                        paint::ORANGE
                    } else {
                        paint::BLUE
                    };
                    if g.state_timer % 80 == 0 {
                        shots.push((
                            ProjectileKind::BossOrb,
                            gx,
                            gy,
                            ((px - gx) / d) * 4.6,
                            ((py - gy) / d) * 4.6,
                            col,
                        ));
                    }
                    if g.phase == 2 && g.state_timer % 150 == 75 {
                        for k in 0..8 {
                            let a = k as f32 * std::f32::consts::TAU / 8.0;
                            shots.push((
                                ProjectileKind::BossOrb,
                                gx,
                                gy,
                                a.cos() * 3.2,
                                a.sin() * 3.2,
                                col,
                            ));
                        }
                    }
                }
                GuardianKind::ClockMaster => {
                    // Flota sobre el campanario lanzando abanicos de engranajes.
                    // Con el tiempo congelado se le paran los engranajes y cae.
                    let floor_y = g.home_y + 6.0 * TS;
                    if frozen {
                        g.state = 1;
                        g.y = (g.y + 4.5).min(floor_y);
                    } else {
                        g.state = 0;
                        let t = g.state_timer as f32 * 0.02 * rage;
                        let tx = g.home_x + t.sin() * 260.0;
                        let ty = g.home_y + (t * 3.0).sin() * 18.0;
                        g.x += (tx - g.x) * 0.07;
                        g.y += (ty - g.y) * 0.05;
                        let period = if g.phase == 2 { 70 } else { 100 };
                        if g.state_timer % period == 0 {
                            let n = if g.phase == 2 { 5 } else { 3 };
                            let base = (py - gy).atan2(px - gx);
                            for k in 0..n {
                                let a = base + (k as f32 - (n - 1) as f32 * 0.5) * 0.28;
                                shots.push((
                                    ProjectileKind::Gear,
                                    gx,
                                    gy,
                                    a.cos() * 3.4,
                                    a.sin() * 3.4,
                                    paint::ORANGE,
                                ));
                            }
                        }
                    }
                }
                GuardianKind::Maestro => {
                    // Dirige la orquesta desde el aire y lanza notas al compás.
                    // Con las tres campanas sonando a la vez queda aturdido y baja.
                    let floor_y = g.home_y + 6.0 * TS;
                    if g.stun > 0 {
                        g.stun -= 1;
                        g.state = 1;
                        g.y = (g.y + 4.5).min(floor_y);
                        if g.stun == 0 {
                            g.state_timer = 1;
                        }
                    } else {
                        g.state = 0;
                        let t = g.state_timer as f32 * 0.021 * rage;
                        let tx = g.home_x + t.sin() * 240.0;
                        let ty = g.home_y + (t * 2.6).sin() * 20.0;
                        g.x += (tx - g.x) * 0.07;
                        g.y += (ty - g.y) * 0.05;
                        let period = if g.phase == 2 { 60 } else { 90 };
                        if g.state_timer % period == 0 {
                            let n = if g.phase == 2 { 5 } else { 3 };
                            let base = (py - gy).atan2(px - gx);
                            for k in 0..n {
                                let a = base + (k as f32 - (n - 1) as f32 * 0.5) * 0.3;
                                shots.push((
                                    ProjectileKind::Note,
                                    gx,
                                    gy,
                                    a.cos() * 3.2,
                                    a.sin() * 3.2,
                                    4 + (k % 4) as u8,
                                ));
                            }
                        }
                    }
                }
                GuardianKind::Yeti => {
                    // Camina, salta (sismo al caer) y lanza bolas de nieve. Con la
                    // armadura derretida se queda sentado, mareado.
                    if g.stun > 0 {
                        g.stun -= 1;
                        g.state = 2;
                        g.vx = 0.0;
                        g.vy = (g.vy + 0.5).min(12.0);
                        g.y = (g.y + g.vy).min(g.home_y);
                        if g.stun == 0 {
                            g.state = 0;
                            g.state_timer = 1;
                        }
                    } else if g.state == 1 {
                        g.vy = (g.vy + 0.5).min(12.0);
                        g.x = (g.x + g.vx).clamp(g.home_x - 250.0, g.home_x + 250.0);
                        g.y += g.vy;
                        if g.vy > 0.0 && (floor_hit || g.y >= g.home_y) {
                            g.y = g.home_y.min(g.y);
                            g.vy = 0.0;
                            g.state = 0;
                            g.on_ground = true;
                            quake = true;
                        }
                    } else {
                        g.state = 0;
                        g.y = g.home_y;
                        let dir = if px > gx { 1.0 } else { -1.0 };
                        g.vx = dir * 1.6 * rage;
                        g.x = (g.x + g.vx).clamp(g.home_x - 250.0, g.home_x + 250.0);
                        let jump_every = if g.phase == 2 { 90 } else { 130 };
                        if g.state_timer % jump_every == 0 {
                            g.state = 1;
                            g.vy = -12.0;
                            g.vx = ((px - gx) / 45.0).clamp(-4.5, 4.5);
                            g.on_ground = false;
                        } else if g.state_timer % 75 == 40 {
                            let n = if g.phase == 2 { 3 } else { 1 };
                            for k in 0..n {
                                let spread = (k as f32 - (n - 1) as f32 * 0.5) * 1.2;
                                shots.push((
                                    ProjectileKind::Snowball,
                                    gx,
                                    g.y + 12.0,
                                    ((px - gx) / 48.0).clamp(-6.0, 6.0) + spread,
                                    -6.8,
                                    paint::NONE,
                                ));
                            }
                        }
                    }
                }
                GuardianKind::MagmaColossus => {
                    // Camina hacia ti, escupe magma y da grandes saltos. Si lo
                    // golpeas con una Erupción (Y) mientras está en el aire, cae
                    // de espaldas y queda aturdido: sólo entonces se le hiere.
                    if g.stun > 0 {
                        g.stun -= 1;
                        g.state = 2;
                        g.vx = 0.0;
                        g.vy = (g.vy + 0.6).min(13.0);
                        g.y = (g.y + g.vy).min(g.home_y);
                        if g.stun == 0 {
                            g.state = 0;
                            g.state_timer = 1;
                        }
                    } else if g.state == 1 {
                        g.vy = (g.vy + 0.45).min(12.0);
                        g.x = (g.x + g.vx).clamp(g.home_x - 240.0, g.home_x + 240.0);
                        g.y += g.vy;
                        if g.vy > 0.0 && (floor_hit || g.y >= g.home_y) {
                            g.y = g.home_y.min(g.y);
                            g.vy = 0.0;
                            g.state = 0;
                            g.on_ground = true;
                            quake = true;
                        }
                    } else {
                        g.state = 0;
                        g.y = g.home_y;
                        let dir = if px > gx { 1.0 } else { -1.0 };
                        g.vx = dir * 1.3 * rage;
                        g.x = (g.x + g.vx).clamp(g.home_x - 240.0, g.home_x + 240.0);
                        let jump_every = if g.phase == 2 { 100 } else { 140 };
                        if g.state_timer % jump_every == 0 {
                            g.state = 1;
                            g.vy = -11.0;
                            g.vx = ((px - gx) / 50.0).clamp(-3.5, 3.5);
                            g.on_ground = false;
                        } else if g.state_timer % 80 == 45 {
                            let n = if g.phase == 2 { 3 } else { 2 };
                            for k in 0..n {
                                let spread = (k as f32 - (n - 1) as f32 * 0.5) * 1.4;
                                shots.push((
                                    ProjectileKind::Magma,
                                    gx,
                                    g.y + 10.0,
                                    ((px - gx) / 50.0).clamp(-5.5, 5.5) + spread,
                                    -7.0,
                                    paint::ORANGE,
                                ));
                            }
                        }
                    }
                }
                GuardianKind::GlassHarlequin => {
                    // Baila en el aire sobre la Sala del Trono; luego baja al
                    // costado contrario al tuyo y dispara un rayo de luz a tu
                    // altura. Sólo cae si le devuelves su luz con tus espejos.
                    let floor_y = g.home_y + 6.0 * TS;
                    if g.stun > 0 {
                        g.stun -= 1;
                        g.state = 3;
                        g.vy = (g.vy + 0.5).min(10.0);
                        g.y = (g.y + g.vy).min(floor_y);
                        if g.stun == 0 {
                            g.state = 0;
                            g.state_timer = 0;
                            g.vy = 0.0;
                        }
                    } else if g.state == 1 {
                        let side = if g.vx < 0.0 { -1.0 } else { 1.0 };
                        let tx = g.home_x + side * HARLEQUIN_PERCH;
                        let ty = floor_y - 6.0;
                        g.x += (tx - g.x) * 0.09;
                        g.y += (ty - g.y) * 0.09;
                        if ((tx - g.x).abs() < 4.0 && (ty - g.y).abs() < 4.0) || g.state_timer > 80 {
                            g.state = 2;
                            g.state_timer = 0;
                        }
                    } else if g.state == 2 {
                        let second = if g.phase == 2 { 64 } else { -1 };
                        if g.state_timer == 34 || g.state_timer == second {
                            let dir = if px > gx { 1.0 } else { -1.0 };
                            let sy = py.clamp(g.y + 6.0, g.y + g.h - 6.0);
                            shots.push((
                                ProjectileKind::Light,
                                gx + dir * g.w * 0.5,
                                sy,
                                dir * LIGHT_SPEED,
                                0.0,
                                paint::NONE,
                            ));
                        }
                        if g.state_timer > if g.phase == 2 { 96 } else { 70 } {
                            g.state = 0;
                            g.state_timer = 0;
                        }
                    } else {
                        g.state = 0;
                        let t = g.state_timer as f32 * 0.03 * rage;
                        let tx = g.home_x + t.sin() * 200.0;
                        let ty = g.home_y + (t * 2.2).sin() * 16.0;
                        g.x += (tx - g.x) * 0.06;
                        g.y += (ty - g.y) * 0.06;
                        if g.phase == 2 && g.state_timer % 75 == 40 {
                            let base = (py - gy).atan2(px - gx);
                            for k in 0..3 {
                                let a = base + (k as f32 - 1.0) * 0.28;
                                shots.push((
                                    ProjectileKind::Light,
                                    gx,
                                    gy,
                                    a.cos() * LIGHT_SPEED * 0.8,
                                    a.sin() * LIGHT_SPEED * 0.8,
                                    paint::NONE,
                                ));
                            }
                        }
                        let hover = if g.phase == 2 { 120 } else { 160 };
                        if g.state_timer >= hover {
                            g.state = 1;
                            g.state_timer = 0;
                            g.vx = if px > g.home_x + g.w * 0.5 { -1.0 } else { 1.0 };
                        }
                    }
                }
                GuardianKind::FoamWhale => {
                    // Nada en lo alto soltando gotas de espuma; cada tanto se
                    // sacude y cruza la laguna en picada, a ras de suelo
                    g.stun = 0;
                    let low_y = g.home_y + WHALE_DIVE;
                    match g.state {
                        0 => {
                            let t = g.state_timer as f32 * 0.016 * rage;
                            let tx = g.home_x + t.sin() * WHALE_SWAY;
                            let ty = g.home_y + (t * 2.0).sin() * 10.0;
                            g.vx = tx - g.x;
                            g.x += (tx - g.x) * 0.05;
                            g.y += (ty - g.y) * 0.05;
                            let period = if g.phase == 2 { 70 } else { 100 };
                            if g.state_timer % period == period / 2 {
                                let n = if g.phase == 2 { 5 } else { 3 };
                                for k in 0..n {
                                    let off = k as f32 - (n - 1) as f32 * 0.5;
                                    shots.push((
                                        ProjectileKind::Foam,
                                        gx + off * 22.0,
                                        g.y + g.h - 6.0,
                                        off * 0.7,
                                        1.0,
                                        paint::NONE,
                                    ));
                                }
                            }
                            let cruise = if g.phase == 2 { 330 } else { 450 };
                            if g.state_timer >= cruise {
                                g.state = 1;
                                g.state_timer = 0;
                            }
                        }
                        1 => {
                            // Aviso: se sacude antes de la picada
                            g.x += (g.state_timer as f32 * 0.9).sin() * 1.5;
                            g.vx = if px > gx { 1.0 } else { -1.0 };
                            if g.state_timer >= 45 {
                                g.state = 2;
                                g.state_timer = 0;
                                // Entra por el lado contrario al tuyo
                                g.vx = if px > g.home_x + g.w * 0.5 { 1.0 } else { -1.0 };
                            }
                        }
                        2 => {
                            let dir = if g.vx < 0.0 { -1.0 } else { 1.0 };
                            g.y += (low_y - g.y) * 0.08;
                            g.x += dir * WHALE_DIVE_SPEED * rage.min(1.2);
                            let far = (g.x - g.home_x) * dir > WHALE_SWAY + 40.0;
                            if far || g.state_timer > 170 {
                                g.state = 3;
                                g.state_timer = 0;
                            }
                        }
                        _ => {
                            g.y += (g.home_y - g.y) * 0.05;
                            g.x += (g.home_x - g.x) * 0.02;
                            if (g.y - g.home_y).abs() < 6.0 || g.state_timer > 100 {
                                g.state = 0;
                                g.state_timer = 0;
                            }
                        }
                    }
                }
                GuardianKind::EclipseOwl => {
                    // Planea en lo alto (y en la fase 2 suelta plumas); se
                    // coloca sobre ti, baja en picada y barre el suelo. Solo la
                    // luz de un farol o un destello lo encandila: cae al suelo y
                    // ahí se le pisa. Al despertar apaga los faroles de un aletazo.
                    let floor_y = g.home_y + super::lantern::OWL_DROP - g.h;
                    let low_y = floor_y - 4.0;
                    if g.stun > 0 {
                        g.stun -= 1;
                        g.state = 4;
                        g.vy = (g.vy + 0.5).min(10.0);
                        g.y = (g.y + g.vy).min(floor_y);
                        if g.stun == 0 {
                            g.state = 5;
                            g.state_timer = 0;
                            g.vy = 0.0;
                            owl_gust = Some((gx, g.y + g.h * 0.5));
                        }
                    } else {
                        match g.state {
                            1 => {
                                // Apunta: se coloca sobre ti
                                let tx = (px - g.w * 0.5)
                                    .clamp(g.home_x - OWL_SWAY, g.home_x + OWL_SWAY);
                                g.x += (tx - g.x) * 0.08;
                                g.y += (g.home_y - g.y) * 0.1;
                                g.vx = if px > gx { 1.0 } else { -1.0 };
                                let aim = if g.phase == 2 { 32 } else { 45 };
                                if g.state_timer >= aim {
                                    g.state = 2;
                                    g.state_timer = 0;
                                }
                            }
                            2 => {
                                // Picada hacia ti
                                let reach = OWL_SWAY + 60.0;
                                let tx = (px - g.w * 0.5)
                                    .clamp(g.home_x - reach, g.home_x + reach);
                                g.x += (tx - g.x).clamp(-2.2, 2.2);
                                g.y = (g.y + 6.5 * rage.min(1.2)).min(low_y);
                                if g.y >= low_y {
                                    g.state = 6;
                                    g.state_timer = 0;
                                    g.vx = if px > gx { 1.0 } else { -1.0 };
                                }
                            }
                            6 => {
                                // Barrida a ras de suelo
                                let dir = if g.vx < 0.0 { -1.0 } else { 1.0 };
                                g.x += dir * 4.4 * rage.min(1.2);
                                g.y = low_y;
                                let far = (g.x - g.home_x) * dir > OWL_SWAY + 60.0;
                                if far || g.state_timer > 70 {
                                    g.state = 3;
                                    g.state_timer = 0;
                                }
                            }
                            3 | 5 => {
                                g.y += (g.home_y - g.y) * 0.05;
                                g.x += (g.home_x - g.x) * 0.02;
                                if (g.y - g.home_y).abs() < 6.0 || g.state_timer > 110 {
                                    g.state = 0;
                                    g.state_timer = 0;
                                }
                            }
                            _ => {
                                g.state = 0;
                                let t = g.state_timer as f32 * 0.02 * rage;
                                let tx = g.home_x + t.sin() * OWL_SWAY;
                                let ty = g.home_y + (t * 2.1).sin() * 14.0;
                                g.vx = tx - g.x;
                                g.x += (tx - g.x) * 0.06;
                                g.y += (ty - g.y) * 0.06;
                                if g.phase == 2 && g.state_timer % 80 == 40 {
                                    for k in 0..3 {
                                        let off = k as f32 - 1.0;
                                        shots.push((
                                            ProjectileKind::Feather,
                                            gx + off * 18.0,
                                            g.y + g.h - 8.0,
                                            off * 0.6,
                                            0.6,
                                            paint::NONE,
                                        ));
                                    }
                                }
                                let glide = if g.phase == 2 { 150 } else { 210 };
                                if g.state_timer >= glide {
                                    g.state = 1;
                                    g.state_timer = 0;
                                }
                            }
                        }
                    }
                }
                GuardianKind::WanderingComet => {
                    // R-13: se mueve en update_observatory (cae hacia tu suelo)
                }
                GuardianKind::PaperMonarch => {
                    // R-14: se mueve en update_workshop (vuelo rasante)
                }
                GuardianKind::HourglassScorpion => {
                    // R-15: se mueve en update_dunes (bajo la arena)
                }
                GuardianKind::Insomniac => {
                    // R-16: se mueve en update_dreams (flota, bosteza y duerme)
                }
                GuardianKind::PowderPhoenix => {
                    // R-17: se mueve en update_fireworks (torres y morteros)
                }
                GuardianKind::IronExpress => {
                    // R-18: se mueve en update_railway (embiste por la cochera)
                }
                GuardianKind::BellshellKing => {
                    // R-19: se mueve en update_tides (nada o queda varado)
                }
                GuardianKind::ElderStag => {
                    // R-20: se mueve en update_seasons (embiste y resbala)
                }
                GuardianKind::GingerbreadGolem => {
                    // R-21: moves in update_globe (walks, stomps and falls flat)
                }
                GuardianKind::JadeMantis => {
                    // R-22: moves in update_bamboo (walks, slashes and gets flipped)
                }
                GuardianKind::PhantomDuke => {
                    // R-23: moves in update_manor (drifts, swoops, hides and gets spooked)
                }
                GuardianKind::EonSphinx => {
                    // R-24: moves in update_temple (prowls, pounces and crashes into its pit)
                }
                GuardianKind::DreamingSet => {
                    // R-25: moves in update_reverie (drifts high and fires static)
                }
                GuardianKind::OldFlicker => {
                    // R-26: moves in update_halls (rides its rail, falls in the dark)
                }
                GuardianKind::FragmentedSprite => {
                    // R-27: moves in update_cartridge (blinks around the vault)
                }
                GuardianKind::MarbleBust => {
                    // R-28: moves in update_plaza (rolls on the decks, splashes)
                }
                GuardianKind::GrandPuff => {
                    // R-29: moves in update_fair (hops, bounces, sits dazed)
                }
                GuardianKind::JackpotWarden => {
                    // R-30: moves in update_flipper (hovers, throws sparks)
                }
                GuardianKind::ThunderRhino => {
                    // R-34: moves in update_savanna (trots, paws, charges, sits dizzy)
                }
                GuardianKind::RoyalHornet => {
                    // R-35: moves in update_apiary (buzzes, swoops, sits gummed)
                }
                GuardianKind::SteamNautilus => {
                    // R-36: moves in update_caldera (glides, vents foam, flips over)
                }
                GuardianKind::PrismGargoyle => {
                    // R-37: moves in update_citadel (cycles stained glass, sits dazed)
                }
                GuardianKind::GrandAlembic => {
                    // R-38: moves in update_alchemy (strides, splashes, foams over)
                }
                GuardianKind::BrassColossus => {
                    // R-33: moves in update_foundry (stomps, vents rivets, sits dazed)
                }
                GuardianKind::GrandMarionette => {
                    // R-32: moves in update_theater (dances, stamps and slumps in the shadows)
                }
                GuardianKind::TempestKite => {
                    // R-31: moves in update_highlands (flies on the wind, swoops and falls when it's calm)
                }
                GuardianKind::ArmoredBeetle => {
                    // Camina hacia ti, escarba y embiste de lado a lado; en la
                    // fase 2 también salta (temblor al caer). Sólo un gigante lo
                    // frena y lo voltea: panza arriba no se mueve y se le pisa.
                    let lo = g.home_x - super::garden::BEETLE_SWAY;
                    let hi = g.home_x + super::garden::BEETLE_SWAY;
                    if g.stun > 0 {
                        g.stun -= 1;
                        g.state = 4;
                        g.vx = 0.0;
                        g.vy = (g.vy + 0.5).min(12.0);
                        g.y = (g.y + g.vy).min(g.home_y);
                        if g.stun == 0 {
                            g.state = 0;
                            g.state_timer = 1;
                            g.vy = 0.0;
                            g.y = g.home_y;
                        }
                    } else {
                        match g.state {
                            1 => {
                                // Escarba: avisa antes de embestir
                                g.y = g.home_y;
                                let wind = if g.phase == 2 { 34 } else { 48 };
                                if g.state_timer >= wind {
                                    g.state = 2;
                                    g.state_timer = 0;
                                }
                            }
                            2 => {
                                // Embestida
                                let dir = if g.vx < 0.0 { -1.0 } else { 1.0 };
                                g.x += dir * 6.2 * rage.min(1.2);
                                g.y = g.home_y;
                                if g.x <= lo || g.x >= hi || g.state_timer > 110 {
                                    g.x = g.x.clamp(lo, hi);
                                    g.state = 3;
                                    g.state_timer = 0;
                                    let side = if dir > 0.0 { g.x + g.w } else { g.x };
                                    beetle_crash = Some((side, g.y + g.h));
                                }
                            }
                            3 => {
                                // Se sacude tras chocar
                                g.y = g.home_y;
                                if g.state_timer > 45 {
                                    g.state = 0;
                                    g.state_timer = 0;
                                }
                            }
                            5 => {
                                g.vy = (g.vy + 0.5).min(12.0);
                                g.x = (g.x + g.vx).clamp(lo, hi);
                                g.y += g.vy;
                                if g.vy > 0.0 && g.y >= g.home_y {
                                    g.y = g.home_y;
                                    g.vy = 0.0;
                                    g.state = 0;
                                    g.state_timer = 1;
                                    quake = true;
                                }
                            }
                            _ => {
                                g.state = 0;
                                g.y = g.home_y;
                                let dir = if px > gx { 1.0 } else { -1.0 };
                                g.x = (g.x + dir * 1.1 * rage).clamp(lo, hi);
                                g.vx = dir;
                                let every = if g.phase == 2 { 100 } else { 140 };
                                if g.state_timer >= every {
                                    g.state_timer = 0;
                                    // 3.16: de cerca alterna salto y embestida (`polarity`
                                    // recuerda si el último fue un salto), así un gigante
                                    // plantado siempre tiene su oportunidad
                                    if g.phase == 2 && (px - gx).abs() < 150.0 && g.polarity > 0 {
                                        g.state = 5;
                                        g.vy = -11.0;
                                        g.vx = ((px - gx) / 45.0).clamp(-4.0, 4.0);
                                        g.polarity = -1;
                                    } else {
                                        g.state = 1;
                                        g.polarity = 1;
                                    }
                                }
                            }
                        }
                    }
                }
                GuardianKind::StormTitan => {
                    // Flota con escudo de trueno; sus rayos te siguen. Si caen en
                    // un pararrayos de la arena, queda aturdido y baja al suelo.
                    let floor_y = g.home_y + 7.0 * TS;
                    if g.stun > 0 {
                        g.stun -= 1;
                        g.state = 1;
                        g.y = (g.y + 4.0).min(floor_y);
                        if g.stun == 0 {
                            g.state_timer = 1;
                        }
                    } else {
                        g.state = 0;
                        let t = g.state_timer as f32 * 0.022 * rage;
                        let tx = g.home_x + t.sin() * 300.0;
                        let ty = g.home_y + (t * 2.3).sin() * 22.0;
                        g.x += (tx - g.x) * 0.08;
                        g.y += (ty - g.y) * 0.06;
                        let period = if g.phase == 2 { 95 } else { 140 };
                        if g.state_timer % period == 0 {
                            bolts.push((px, g.y + g.h));
                            if g.phase == 2 {
                                let off = if px > gx { -150.0 } else { 150.0 };
                                bolts.push((px + off, g.y + g.h));
                            }
                        }
                        if g.phase == 2 && g.state_timer % 70 == 35 {
                            shots.push((
                                ProjectileKind::Bolt,
                                gx,
                                g.y + g.h,
                                0.0,
                                3.0,
                                paint::ORANGE,
                            ));
                        }
                    }
                }
            }
        }

        if quake {
            let (gx, gy) = {
                let g = self.guardian.as_ref().unwrap();
                (g.x + g.w * 0.5, g.y + g.h)
            };
            self.shake = self.shake.max(9.0);
            self.fx(fxk::DUST, gx, gy, fxc::BROWN, 20);
            self.fx(fxk::RING, gx, gy, fxc::ORANGE, 16);
            events.extend([RealmEvent::Sfx("slam"), RealmEvent::Haptic("heavy")]);
            if player_grounded && (px - gx).abs() < 170.0 && (py - gy).abs() < 80.0 {
                self.pierce_mercy();
                self.hurt_player(events, gx);
            }
        }
        if !shots.is_empty() {
            events.push(RealmEvent::Sfx("boss_shot"));
        }
        for (k, x, y, vx, vy, c) in shots {
            self.spawn_enemy_shot(k, x, y, vx, vy, c);
            if k == ProjectileKind::Feather {
                // Las plumas caen despacio: viven más
                if let Some(p) = self.projectiles.last_mut() {
                    p.life = 300;
                    p.max_life = 300;
                }
            }
        }
        if let Some((x, y)) = beetle_crash {
            // 3.16: si un gigante lo espera justo en el borde del claro, la
            // embestida choca contra él (aunque el Escarabajo ya no avance)
            let p = &self.player;
            let giant_there = self.size_state > 0
                && p.x - 12.0 < x
                && p.x + p.w + 12.0 > x
                && p.y + p.h > y - 40.0
                && p.y < y;
            if giant_there {
                self.flip_beetle(events);
            } else {
                self.shake = self.shake.max(6.0);
                self.fx(fxk::DUST, x, y - 8.0, fxc::BROWN, 14);
                self.fx(fxk::DEBRIS, x, y - 20.0, fxc::GREEN, 8);
                events.extend([RealmEvent::Sfx("slam"), RealmEvent::Haptic("medium")]);
            }
        }
        if let Some((x, y)) = owl_gust {
            self.owl_gust(events, x, y);
        }
        if !bolts.is_empty() {
            events.push(RealmEvent::Sfx("thunder_warn"));
        }
        for (x, top) in bolts {
            self.spawn_strike(x, top, true);
        }

        // Contacto con el jugador
        let Some(g) = self.guardian.as_ref() else {
            return;
        };
        let p = &self.player;
        if p.x + p.w > g.x + 4.0
            && p.x < g.x + g.w - 4.0
            && p.y + p.h > g.y + 4.0
            && p.y < g.y + g.h
        {
            // R-25: with your eyes closed the Dreaming Set is only a picture
            if g.kind == GuardianKind::DreamingSet && self.eyes_closed {
                return;
            }
            // R-23: only a ghost can touch the Phantom Duke (then he is stomped)
            if g.kind == GuardianKind::PhantomDuke {
                self.duke_contact(events);
                return;
            }
            // R-29: stomping Grand Puff only bounces you off
            if g.kind == GuardianKind::GrandPuff {
                self.puff_contact(events);
                return;
            }
            // R-30: stomping the Jackpot Warden only clangs off its shell
            if g.kind == GuardianKind::JackpotWarden {
                self.warden_contact(events);
                return;
            }
            let stomp = p.vy > 0.0 && p.y + p.h - p.vy <= g.y + g.h * 0.5;
            let gx = g.x + g.w * 0.5;
            let dazed = (g.kind == GuardianKind::StormTitan && g.stun > 0)
                || (g.kind == GuardianKind::ClockMaster && frozen)
                || (g.kind == GuardianKind::Maestro && g.stun > 0)
                || (g.kind == GuardianKind::Yeti && g.stun > 0)
                || (g.kind == GuardianKind::MagmaColossus && g.stun > 0)
                || (g.kind == GuardianKind::GlassHarlequin && g.stun > 0)
                || (g.kind == GuardianKind::EclipseOwl && g.stun > 0)
                || (g.kind == GuardianKind::ArmoredBeetle && g.stun > 0)
                || (g.kind == GuardianKind::WanderingComet && g.stun > 0)
                || (g.kind == GuardianKind::PaperMonarch && g.stun > 0)
                || (g.kind == GuardianKind::HourglassScorpion && g.stun > 0)
                || (g.kind == GuardianKind::Insomniac && g.stun > 0)
                || (g.kind == GuardianKind::PowderPhoenix && g.stun > 0)
                || (g.kind == GuardianKind::IronExpress && g.stun > 0)
                || (g.kind == GuardianKind::BellshellKing && g.stun > 0)
                || (g.kind == GuardianKind::ElderStag && g.stun > 0)
                || (g.kind == GuardianKind::GingerbreadGolem && g.stun > 0)
                || (g.kind == GuardianKind::JadeMantis && g.stun > 0)
                || (g.kind == GuardianKind::PhantomDuke && g.stun > 0)
                || (g.kind == GuardianKind::EonSphinx && g.stun > 0)
                || (g.kind == GuardianKind::TempestKite && g.stun > 0)
                || (g.kind == GuardianKind::GrandMarionette && g.stun > 0)
                || (g.kind == GuardianKind::BrassColossus && g.stun > 0)
                || (g.kind == GuardianKind::ThunderRhino && (g.stun > 0 || g.state == super::savanna::RHINO_SHAKE))
                || (g.kind == GuardianKind::RoyalHornet && (g.stun > 0 || g.state == super::apiary::HORNET_AWAY))
                || (g.kind == GuardianKind::SteamNautilus && (g.stun > 0 || g.state == super::caldera::NAUT_AWAY))
                || (g.kind == GuardianKind::PrismGargoyle && (g.stun > 0 || g.state == super::citadel::REFORM))
                || (g.kind == GuardianKind::GrandAlembic && (g.stun > 0 || g.state == super::alchemy::RECOVER))
                || (g.kind == GuardianKind::OldFlicker && (g.stun > 0 || g.state == super::halls::FL_RISE))
                || (g.kind == GuardianKind::MarbleBust
                    && (g.state == super::plaza::BUST_FALL || g.state == super::plaza::BUST_SURFACE));
            let whale = g.kind == GuardianKind::FoamWhale;
            let dream_set = g.kind == GuardianKind::DreamingSet;
            let set_fresh = g.hurt_timer == 0;
            let beetle = g.kind == GuardianKind::ArmoredBeetle;
            let charging = g.state == 2;
            let slamming = p.slamming;
            if beetle && self.size_state > 0 && !dazed {
                // R-12: sólo un gigante frena al Escarabajo y lo da vuelta
                let away = if self.pcx() < gx { -1.0 } else { 1.0 };
                if stomp || slamming || charging {
                    self.flip_beetle(events);
                    if !(stomp || slamming) {
                        self.player.vx = away * 4.0;
                        self.player.vy = self.player.vy.min(-3.0);
                        return;
                    }
                    // Y sigue: el pisotón del gigante le hace daño
                } else {
                    // Empujón de gigante: nadie se hace daño
                    self.player.vx = away * 3.0;
                    if let Some(g) = self.guardian.as_mut() {
                        g.x -= away * 6.0;
                    }
                    return;
                }
            }
            if stomp || self.player.slamming {
                self.player.vy = -10.5;
                self.player.slamming = false;
                if dream_set {
                    // R-25: a drop onto the Set; then it dashes away
                    let fresh = set_fresh;
                    if let Some(g) = self.guardian.as_mut() {
                        if fresh {
                            g.stun = 1;
                            g.state = 1;
                            g.state_timer = 0;
                        }
                    }
                    if fresh {
                        self.set_drops += 1;
                    }
                }
                if whale {
                    // R-10: el pisotón en el lomo es lo único que le duele; te
                    // lanza de costado y vuelve a subir
                    let away = if self.pcx() < gx { -1.0 } else { 1.0 };
                    self.player.vx = away * 5.0;
                    if let Some(g) = self.guardian.as_mut() {
                        g.stun = 1;
                        if g.hurt_timer == 0 {
                            g.state = 3;
                            g.state_timer = 0;
                        }
                    }
                }
                self.damage_guardian(events, 2, None);
            } else if self.player.drill_up > 0 {
                // Super Taladro desde abajo: golpe fuerte y rebote
                self.player.drill_up = 0;
                self.player.vy = 4.0;
                self.damage_guardian(events, 2, None);
            } else if self.player.dash_timer > 0 {
                self.player.vx = -self.player.facing * 6.0;
                self.player.dash_timer = 0;
                self.damage_guardian(events, 1, None);
            } else if !dazed && self.float_timer > 0 && self.player.invuln == 0 {
                self.pop_float(events, false);
                self.player.invuln = self.player.invuln.max(45);
                self.player.vx = if self.pcx() < gx { -4.0 } else { 4.0 };
            } else if !dazed {
                self.hurt_player(events, gx);
            }
        }
    }

    pub(super) fn step_projectiles(&mut self, events: &mut Vec<RealmEvent>) {
        let prev = std::mem::take(&mut self.projectiles);
        let mut keep = Vec::with_capacity(prev.len());

        let frozen = self.time_freeze > 0;
        for mut pr in prev {
            // Disparos enemigos suspendidos en el aire mientras el tiempo está detenido
            if frozen && !pr.player_owned && pr.kind != ProjectileKind::Star {
                keep.push(pr);
                continue;
            }
            pr.life -= 1;
            if pr.kind == ProjectileKind::Pulse || pr.kind == ProjectileKind::Shockwave {
                if pr.life > 0 {
                    keep.push(pr);
                }
                continue;
            }
            match pr.kind {
                ProjectileKind::Paint => pr.vy += 0.30,
                ProjectileKind::Rock => pr.vy += 0.25,
                ProjectileKind::Seed => pr.vy += 0.28,
                ProjectileKind::Ice => pr.vy += 0.30,
                ProjectileKind::Snowball => pr.vy += 0.25,
                ProjectileKind::Magma => {
                    pr.vy += 0.24;
                    if pr.life % 3 == 0 {
                        self.fx(fxk::DUST, pr.x, pr.y, fxc::ORANGE, 1);
                    }
                }
                ProjectileKind::Bolt => pr.vy = (pr.vy + 0.18).min(9.0),
                ProjectileKind::Foam => pr.vy = (pr.vy + 0.16).min(7.0),
                ProjectileKind::PaperDart => pr.vy = (pr.vy + 0.05).min(5.0),
                ProjectileKind::SandClump => pr.vy = (pr.vy + 0.22).min(8.0),
                ProjectileKind::Stinger => pr.vy = (pr.vy + 0.2).min(8.0),
                ProjectileKind::BuzzSpark => pr.vy = (pr.vy + 0.22).min(7.0),
                ProjectileKind::Ember => {
                    pr.vy = (pr.vy + 0.12).min(6.0);
                    if pr.life % 4 == 0 {
                        self.fx(fxk::DUST, pr.x, pr.y, fxc::ORANGE, 1);
                    }
                }
                ProjectileKind::Acorn | ProjectileKind::Candy => {
                    pr.vy = (pr.vy + 0.35).min(9.0);
                }
                ProjectileKind::Pearl => {
                    pr.vy = (pr.vy + 0.08).min(6.0);
                    if pr.life % 5 == 0 {
                        self.fx(fxk::SPARKLE, pr.x, pr.y, fxc::WHITE, 1);
                    }
                }
                ProjectileKind::Coal => {
                    pr.vy = (pr.vy + 0.3).min(9.0);
                    if pr.life % 4 == 0 {
                        self.fx(fxk::DUST, pr.x, pr.y, fxc::STONE, 1);
                    }
                }
                ProjectileKind::Feather => {
                    pr.vy = (pr.vy + 0.06).min(2.2);
                    pr.vx = (pr.life as f32 * 0.09).sin() * 1.3;
                }
                ProjectileKind::Confetti => {
                    // R-29: it bursts out fast and flutters down slowly
                    pr.vx *= 0.97;
                    pr.vy = (pr.vy + 0.09).min(2.4);
                }
                ProjectileKind::TiltSpark => {
                    // R-30: it crackles along with a little jitter
                    pr.vy += (pr.life as f32 * 0.7).sin() * 0.15;
                }
                _ => {}
            }
            pr.x += pr.vx;
            pr.y += pr.vy;

            if pr.kind == ProjectileKind::Star {
                // Estrella fugaz: se atrapa tocándola (también con la luciérnaga cerca)
                if (pr.x - self.pcx()).abs() < 28.0 && (pr.y - self.pcy()).abs() < 30.0 {
                    self.stars_caught += 1;
                    self.orbs += 3;
                    self.score += 150;
                    self.fx(fxk::SPARKLE, pr.x, pr.y, fxc::GOLD, 12);
                    self.text(pr.x, pr.y - 10.0, "+3", fxc::GOLD);
                    events.push(RealmEvent::Sfx("star"));
                } else if pr.life > 0 && pr.y < self.rows as f32 * TS {
                    if pr.life % 4 == 0 {
                        self.fx(fxk::SPARKLE, pr.x, pr.y, fxc::YELLOW, 1);
                    }
                    keep.push(pr);
                }
                continue;
            }

            if !pr.player_owned {
                // R-23: shots go through a ghost; only ghost flames burn it
                let through = self.ghost_timer > 0 && pr.kind != ProjectileKind::GhostFlame;
                if !through && (pr.x - self.pcx()).abs() < 16.0 && (pr.y - self.pcy()).abs() < 18.0 {
                    let px = pr.x;
                    self.hurt_player(events, px);
                    pr.life = 0;
                }
                if matches!(
                    pr.kind,
                    ProjectileKind::Rock
                        | ProjectileKind::Seed
                        | ProjectileKind::Bolt
                        | ProjectileKind::Gear
                        | ProjectileKind::Note
                        | ProjectileKind::Snowball
                        | ProjectileKind::Magma
                        | ProjectileKind::Light
                        | ProjectileKind::Foam
                        | ProjectileKind::Feather
                        | ProjectileKind::Shard
                        | ProjectileKind::PaperDart
                        | ProjectileKind::SandClump
                        | ProjectileKind::Stinger
                        | ProjectileKind::NightmareOrb
                        | ProjectileKind::Ember
                        | ProjectileKind::Coal
                        | ProjectileKind::Pearl
                        | ProjectileKind::Acorn
                        | ProjectileKind::Candy
                        | ProjectileKind::LeafBlade
                        | ProjectileKind::BuzzSpark
                        | ProjectileKind::GlitchPixel
                        | ProjectileKind::Confetti
                        | ProjectileKind::TiltSpark
                ) {
                    let c = (pr.x / TS).floor() as i32;
                    let r = (pr.y / TS).floor() as i32;
                    let t = self.tile_at(c, r);
                    // La luz atraviesa el vidrio (R-9)
                    if is_solid(t) && !(pr.kind == ProjectileKind::Light && t == tile::GLASS) {
                        let col = match pr.kind {
                            ProjectileKind::Seed => fxc::GREEN,
                            ProjectileKind::Bolt => fxc::YELLOW,
                            ProjectileKind::Gear => fxc::GOLD,
                            ProjectileKind::Note => fxc::PINK,
                            ProjectileKind::Snowball => fxc::WHITE,
                            ProjectileKind::Magma => fxc::ORANGE,
                            ProjectileKind::Light => fxc::CYAN,
                            ProjectileKind::Foam => fxc::WHITE,
                            ProjectileKind::LeafBlade => fxc::GREEN,
                            ProjectileKind::BuzzSpark => fxc::YELLOW,
                            ProjectileKind::GlitchPixel => fxc::MAGENTA,
                            ProjectileKind::Confetti => fxc::YELLOW,
                            ProjectileKind::TiltSpark => fxc::CYAN,
                            _ => fxc::BROWN,
                        };
                        self.fx(fxk::DEBRIS, pr.x, pr.y, col, 8);
                        pr.life = 0;
                        // R-15: el terrón del buitre se vuelve arena suelta
                        if pr.kind == ProjectileKind::SandClump {
                            self.clump_lands(c, r - 1);
                        }
                    }
                }
                if pr.life > 0 {
                    keep.push(pr);
                }
                continue;
            }

            // Tinta contra faros, enemigos, guardián y tiles
            let mut hit_beacon = false;
            for b_idx in 0..self.beacons.len() {
                let b = &self.beacons[b_idx];
                if !b.lit && (pr.x - b.x).abs() < 24.0 && pr.y > b.y - 64.0 && pr.y < b.y + 4.0 {
                    pr.life = 0;
                    let (bx, by, bcol) = (b.x, b.y, b.color);
                    if bcol == pr.color {
                        self.beacons[b_idx].lit = true;
                        self.score += 2500;
                        self.fx(fxk::SPARKLE, bx, by - 44.0, paint_fx(pr.color), 28);
                        self.fx(fxk::RING, bx, by - 44.0, paint_fx(pr.color), 16);
                        events.extend([RealmEvent::Sfx("fragment"), RealmEvent::Haptic("success")]);
                        hit_beacon = true;
                    } else {
                        self.text(bx, by - 70.0, "WRONG COLOR", paint_fx(bcol));
                        events.push(RealmEvent::Sfx("goal_locked"));
                    }
                    break;
                }
            }
            if hit_beacon {
                self.on_fragment_collected(events);
            }
            if pr.life <= 0 {
                continue;
            }

            for e_idx in 0..self.enemies.len() {
                if !self.enemies[e_idx].alive || self.enemy_dormant(e_idx) {
                    continue;
                }
                let en = &self.enemies[e_idx];
                if pr.x > en.x - 4.0
                    && pr.x < en.x + en.w + 4.0
                    && pr.y > en.y - 4.0
                    && pr.y < en.y + en.h + 4.0
                {
                    self.damage_enemy(events, e_idx, 1, if pr.vx >= 0.0 { 1.0 } else { -1.0 });
                    pr.life = 0;
                    self.fx(fxk::BURST, pr.x, pr.y, paint_fx(pr.color), 8);
                    break;
                }
            }
            if pr.life <= 0 {
                continue;
            }

            if let Some(ref g) = self.guardian {
                if g.active
                    && !g.defeated
                    && pr.x > g.x
                    && pr.x < g.x + g.w
                    && pr.y > g.y
                    && pr.y < g.y + g.h
                {
                    // R-9: su propia luz reflejada lo deja aturdido
                    if pr.kind == ProjectileKind::Light && g.kind == GuardianKind::GlassHarlequin {
                        self.harlequin_struck(events);
                        self.fx(fxk::SPARKLE, pr.x, pr.y, fxc::WHITE, 12);
                        continue;
                    }
                    self.damage_guardian(events, 1, Some(pr.color));
                    self.fx(fxk::BURST, pr.x, pr.y, paint_fx(pr.color), 10);
                    continue;
                }
            }

            let c = (pr.x / TS).floor() as i32;
            let r = (pr.y / TS).floor() as i32;
            let t = self.tile_at(c, r);
            if pr.kind == ProjectileKind::Ice {
                if is_water(t) {
                    self.freeze_water(events, c, r);
                    pr.life = 0;
                } else if is_solid(t) || is_hazard_sea(t) {
                    self.fx(fxk::DEBRIS, pr.x, pr.y, fxc::ICE, 6);
                    pr.life = 0;
                }
                if pr.life > 0 {
                    keep.push(pr);
                }
                continue;
            }
            if pr.kind == ProjectileKind::Light {
                if is_solid(t) && t != tile::GLASS {
                    self.fx(fxk::SPARKLE, pr.x, pr.y, fxc::CYAN, 6);
                    pr.life = 0;
                }
                if pr.life > 0 {
                    keep.push(pr);
                }
                continue;
            }
            if pr.kind == ProjectileKind::Note {
                if t == tile::BELL {
                    self.ring_bell(events, c, r);
                    pr.life = 0;
                } else if is_solid(t) || is_water(t) {
                    self.fx(fxk::SPARKLE, pr.x, pr.y, fxc::PINK, 6);
                    pr.life = 0;
                }
                if pr.life > 0 {
                    keep.push(pr);
                }
                continue;
            }
            if is_solid(t) {
                self.splash_paint(c, r, pr.color);
                self.fx(fxk::BURST, pr.x, pr.y, paint_fx(pr.color), 10);
                pr.life = 0;
                events.push(RealmEvent::Sfx("splat"));
            } else if is_hazard_sea(t) || is_water(t) {
                pr.life = 0;
            }

            if pr.life > 0 {
                keep.push(pr);
            }
        }
        self.projectiles = keep;
    }
}
