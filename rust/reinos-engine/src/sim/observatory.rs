// ============================================================================
// R-13 OBSERVATORIO INVERTIDO: la gravedad se da vuelta.
//  - X: inviertes tu gravedad y caes hacia el techo (o vuelves al suelo). Un
//    uso por apoyo: se recarga al tocar el suelo o el techo.
//  - Y: lanzas una ESTRELLA FUGAZ (▲ / ▼ en diagonal). A las selenitas y a
//    los meteorines les invierte la gravedad: caen contra el otro lado y se
//    rompen. Al Cometa Errante lo hace caer hacia tu suelo, aturdido.
//  - Las placas de gravedad te invierten al pisarlas, las rocas de meteorito
//    se rompen si caes sobre ellas con mucha fuerza (hacia abajo o hacia
//    arriba) y el cuarzo estelar corta.
//  - Si caes hacia arriba sin nada encima, la gravedad vuelve sola.
// ============================================================================

use crate::types::*;

use super::RealmEvent;

/// Velocidad de caída que rompe la roca de meteorito (unas 4 casillas de caída)
pub const METEOR_BREAK: f32 = 11.9;
/// Fotogramas cayendo hacia arriba sin apoyo antes de que la gravedad vuelva
/// (bajo cielo abierto cuentan el triple)
pub const GRAV_AIR_MAX: i32 = 120;
/// Estrella fugaz: velocidad, duración y enfriamiento
pub const ASTRO_SPEED: f32 = 7.5;
pub const ASTRO_LIFE: i32 = 56;
pub const ASTRO_COOL: i32 = 30;
/// Meteorín: cada cuánto invierte su gravedad, aviso previo y alcance (filas)
pub const FLIP_EVERY: i32 = 240;
pub const FLIP_WARN: i32 = 40;
pub const FLIP_REACH: i32 = 18;
/// Cúpula del Cometa: fila del techo de vidrio (su cara de abajo) y del suelo
pub const ARENA_CEIL: i32 = 68;
/// Fila (centro) por donde vuela el Cometa en la fase 1: baja, para que la
/// cámara lo muestre entero bajo el HUD aunque estés en el suelo
pub const COMET_ROW: f32 = 74.8;
pub const ARENA_FLOOR: i32 = 80;
/// Cometa Errante: cuánto se aleja del centro y cuánto queda aturdido
pub const COMET_SWAY: f32 = 210.0;
pub const COMET_STUN: i32 = 200;
const ENEMY_RESPAWN: i32 = 1800;

/// ¿Esta clase de enemigo vive con la gravedad invertida (en el techo)?
pub fn native_inv(kind: EnemyKind) -> bool {
    kind == EnemyKind::Selenite
}

/// Gravedad de un enemigo del observatorio: el bit 0 de `state` la invierte
/// respecto de la suya; el bit 1 marca que cae derribado por una estrella; el
/// bit 2, que el meteorín está por voltearse.
pub fn enemy_inv(e: &Enemy) -> bool {
    ((e.state & 1) != 0) != native_inv(e.kind)
}

impl RealmWorld {
    /// 1 con la gravedad normal, -1 invertida
    pub fn grav_sign(&self) -> f32 {
        if self.grav_inv {
            -1.0
        } else {
            1.0
        }
    }

    /// Gravedad normal y X lista (al viajar o despertar)
    pub fn reset_gravity(&mut self) {
        self.grav_inv = false;
        self.grav_ready = true;
        self.grav_air = 0;
    }

    fn set_gravity(&mut self, events: &mut Vec<RealmEvent>, inv: bool) {
        if inv == self.grav_inv {
            return;
        }
        self.grav_inv = inv;
        self.grav_air = 0;
        let p = &mut self.player;
        p.on_ground = false;
        p.coyote = 0;
        p.jump_buffer = 0;
        p.jump_rising = false;
        p.slamming = false;
        p.climbing = false;
        p.drill_up = 0;
        p.stuck = StuckState::None;
        p.vy = if inv { -1.5 } else { 1.5 };
        self.grav_flips += 1;
        let (x, y) = (self.pcx(), self.pcy());
        self.fx(fxk::RING, x, y, if inv { fxc::PURPLE } else { fxc::CYAN }, 14);
        self.fx(fxk::SPARKLE, x, y, fxc::YELLOW, 8);
        events.extend([RealmEvent::Sfx("grav_flip"), RealmEvent::Haptic("light")]);
    }

    /// X: invierte la gravedad (un uso por apoyo)
    pub(super) fn gravity_tool(&mut self, events: &mut Vec<RealmEvent>) {
        if self.player.tool_cooldown > 0 {
            return;
        }
        if self.player.swimming || self.player.climbing {
            self.show_hint("You can't flip gravity in water or while climbing", 120);
            events.push(RealmEvent::Sfx("goal_locked"));
            return;
        }
        if !self.grav_ready {
            let (x, y) = (self.pcx(), self.player.y);
            self.text(x, y - 10.0, "FIND A FOOTHOLD!", fxc::PURPLE);
            if self.astro_hint_cool == 0 {
                self.astro_hint_cool = 400;
                self.show_hint("One flip per foothold: touch the floor or ceiling to recharge X", 180);
            }
            events.push(RealmEvent::Sfx("goal_locked"));
            return;
        }
        self.player.tool_cooldown = 8;
        self.grav_ready = false;
        let inv = !self.grav_inv;
        self.set_gravity(events, inv);
    }

    /// Y: lanza una estrella fugaz hacia delante (▲ / ▼ en diagonal)
    pub(super) fn throw_astro_star(&mut self, events: &mut Vec<RealmEvent>, input: RealmInput) {
        if self.astro_cool > 0 {
            return;
        }
        self.astro_cool = ASTRO_COOL;
        let dir = if self.player.facing < 0.0 { -1.0 } else { 1.0 };
        let d = ASTRO_SPEED * 0.72;
        let (vx, vy) = if input.up {
            (dir * d, -d)
        } else if input.down {
            (dir * d, d)
        } else {
            (dir * ASTRO_SPEED, 0.0)
        };
        let id = self.next_id;
        self.next_id += 1;
        let (x, y) = (self.pcx() + dir * 10.0, self.pcy() - 2.0);
        self.astro_stars.push(AstroStar {
            id,
            x,
            y,
            vx,
            vy,
            life: ASTRO_LIFE,
        });
        self.stars_thrown += 1;
        self.fx(fxk::SPARKLE, x, y, fxc::YELLOW, 6);
        events.push(RealmEvent::Sfx("astro_throw"));
    }

    fn step_astro_stars(&mut self, events: &mut Vec<RealmEvent>) {
        let stars = std::mem::take(&mut self.astro_stars);
        let mut keep = Vec::with_capacity(stars.len());
        for mut s in stars {
            s.life -= 1;
            let mut alive = s.life > 0;
            for _ in 0..2 {
                if !alive {
                    break;
                }
                s.x += s.vx * 0.5;
                s.y += s.vy * 0.5;
                let (c, r) = ((s.x / TS).floor() as i32, (s.y / TS).floor() as i32);
                if is_solid(self.tile_at(c, r)) {
                    self.fx(fxk::SPARKLE, s.x, s.y, fxc::YELLOW, 6);
                    alive = false;
                    break;
                }
                let hit = (0..self.enemies.len()).find(|&i| {
                    let e = &self.enemies[i];
                    e.alive
                        && !self.enemy_dormant(i)
                        && s.x > e.x - 4.0
                        && s.x < e.x + e.w + 4.0
                        && s.y > e.y - 4.0
                        && s.y < e.y + e.h + 4.0
                });
                if let Some(idx) = hit {
                    self.astro_hit_enemy(events, idx, s.vx);
                    alive = false;
                    break;
                }
                let on_boss = self.guardian.as_ref().is_some_and(|g| {
                    g.active
                        && !g.defeated
                        && s.x > g.x - 2.0
                        && s.x < g.x + g.w + 2.0
                        && s.y > g.y - 2.0
                        && s.y < g.y + g.h + 2.0
                });
                if on_boss {
                    self.comet_struck(events, s.vy);
                    self.fx(fxk::BURST, s.x, s.y, fxc::YELLOW, 10);
                    alive = false;
                    break;
                }
            }
            if alive {
                keep.push(s);
            }
        }
        self.astro_stars = keep;
    }

    /// La estrella fugaz le invierte la gravedad a las selenitas y a los
    /// meteorines (caen derribados); a los demás les hace daño
    fn astro_hit_enemy(&mut self, events: &mut Vec<RealmEvent>, idx: usize, vx: f32) {
        let kind = self.enemies[idx].kind;
        if matches!(kind, EnemyKind::Selenite | EnemyKind::Meteorin) {
            let e = &mut self.enemies[idx];
            if e.state & 2 != 0 {
                return;
            }
            e.state = ((e.state ^ 1) | 2) & !4;
            e.vy = 0.0;
            e.vx = 0.0;
            e.timer = 0;
            e.on_ground = false;
            let (x, y) = (e.x + e.w * 0.5, e.y + e.h * 0.5);
            self.enemies_flipped += 1;
            self.fx(fxk::RING, x, y, fxc::PURPLE, 10);
            self.text(x, y - 16.0, "FLIPPED!", fxc::YELLOW);
            events.push(RealmEvent::Sfx("star_flip"));
        } else {
            self.damage_enemy(events, idx, 1, if vx >= 0.0 { 1.0 } else { -1.0 });
        }
    }

    /// Selenitas y meteorines: caminan con su propia gravedad
    pub(super) fn astro_walker(&mut self, events: &mut Vec<RealmEvent>, idx: usize) {
        let kind = self.enemies[idx].kind;
        let knocked = self.enemies[idx].state & 2 != 0;
        // El meteorín se voltea solo cada tanto, si tiene dónde caer
        if kind == EnemyKind::Meteorin && !knocked && self.enemies[idx].on_ground {
            let e = &mut self.enemies[idx];
            e.timer += 1;
            if e.timer >= FLIP_EVERY - FLIP_WARN {
                e.state |= 4;
            }
            if e.timer >= FLIP_EVERY {
                e.timer = 0;
                e.state &= !4;
                let inv = enemy_inv(e);
                let (c, r0) = (
                    ((e.x + e.w * 0.5) / TS).floor() as i32,
                    ((e.y + e.h * 0.5) / TS).floor() as i32,
                );
                let dr = if inv { 1 } else { -1 };
                let room = (1..FLIP_REACH).any(|k| self.solid_at(c, r0 + dr * k));
                if room {
                    let e = &mut self.enemies[idx];
                    e.state ^= 1;
                    e.on_ground = false;
                    e.vy = 0.0;
                    let (x, y) = (e.x + e.w * 0.5, e.y + e.h * 0.5);
                    self.fx(fxk::SPARKLE, x, y, fxc::ORANGE, 6);
                }
            }
        }
        let e = &self.enemies[idx];
        let inv = enemy_inv(e);
        let gs = if inv { -1.0 } else { 1.0 };
        let speed = if knocked {
            0.0
        } else if kind == EnemyKind::Selenite {
            0.9
        } else {
            1.1
        };
        let (accel, max_v) = if knocked { (0.6, 11.0) } else { (0.45, 8.0) };
        let e = &mut self.enemies[idx];
        if e.hurt_timer == 0 {
            e.vx = e.dir * speed;
        } else {
            e.vx *= 0.9;
        }
        e.vy = (e.vy + gs * accel).clamp(-max_v, max_v);
        let (x, y, w, h, vx, dir) = (e.x, e.y, e.w, e.h, e.vx, e.dir);
        if !knocked {
            let nx = x + vx;
            let c_edge = ((nx + if dir > 0.0 { w } else { 0.0 }) / TS).floor() as i32;
            let r_mid = ((y + h * 0.5) / TS).floor() as i32;
            let r_foot = if inv {
                ((y - 2.0) / TS).floor() as i32
            } else {
                ((y + h + 2.0) / TS).floor() as i32
            };
            let wall = self.solid_at(c_edge, r_mid);
            let ft = self.tile_at(c_edge, r_foot);
            let ledge = !is_solid(ft) && (inv || !is_one_way(ft, self.is_night));
            let grounded = self.enemies[idx].on_ground;
            let e = &mut self.enemies[idx];
            if wall || (ledge && grounded) {
                e.dir = -e.dir;
            } else {
                e.x = nx;
            }
        }
        let e = &mut self.enemies[idx];
        e.y += e.vy;
        let c_mid = ((e.x + e.w * 0.5) / TS).floor() as i32;
        let (vy, top, bottom) = (e.vy, e.y, e.y + e.h);
        let mut landed = false;
        if !inv && vy >= 0.0 {
            let r = (bottom / TS).floor() as i32;
            let t = self.tile_at(c_mid, r);
            if is_solid(t) || is_one_way(t, self.is_night) {
                let e = &mut self.enemies[idx];
                e.y = r as f32 * TS - e.h;
                landed = true;
            }
        } else if inv && vy <= 0.0 {
            let r = (top / TS).floor() as i32;
            if self.solid_at(c_mid, r) {
                self.enemies[idx].y = (r + 1) as f32 * TS;
                landed = true;
            }
        }
        let e = &mut self.enemies[idx];
        e.on_ground = landed;
        if landed {
            e.vy = 0.0;
            if knocked {
                // Derribado por una estrella: se estrella contra el otro lado
                e.state &= !2;
                let (x, y) = (e.x + e.w * 0.5, if inv { e.y } else { e.y + e.h });
                let dir = e.dir;
                self.fx(fxk::DEBRIS, x, y, fxc::STONE, 8);
                self.shake = self.shake.max(3.0);
                self.damage_enemy(events, idx, 2, dir);
            }
        }
        let e = &mut self.enemies[idx];
        if e.alive && (e.y > self.rows as f32 * TS || e.y < -2.0 * TS) {
            e.alive = false;
            e.respawn_timer = ENEMY_RESPAWN;
        }
    }

    /// Orbitón: gira alrededor de su casa; más rápido si estás cerca
    pub(super) fn orbiter_step(&mut self, idx: usize, dx: f32, dy: f32) {
        let e = &mut self.enemies[idx];
        let near = dx.abs() < 180.0 && dy.abs() < 140.0;
        e.timer += if near { 60 } else { 35 };
        let ang = e.timer as f32 / 1000.0;
        e.x = e.home_x + ang.cos() * 46.0;
        e.y = e.home_y + ang.sin() * 28.0;
        e.dir = if ang.sin() <= 0.0 { 1.0 } else { -1.0 };
        e.state = near as u8;
    }

    /// Choque vertical con la gravedad invertida: el techo es tu suelo
    pub(super) fn inverted_collide(
        &mut self,
        events: &mut Vec<RealmEvent>,
        was_ground: bool,
        fall_speed: f32,
    ) {
        let l0 = ((self.player.x + 2.0) / TS).floor() as i32;
        let r0 = ((self.player.x + self.player.w - 2.0) / TS).floor() as i32;
        if self.player.vy <= 0.0 {
            let tr = (self.player.y / TS).floor() as i32;
            if (l0..=r0).any(|c| self.player_solid(c, tr)) {
                self.player.y = (tr + 1) as f32 * TS;
                self.player.vy = 0.0;
                self.player.on_ground = true;
                if self.player.slamming {
                    // Pisotón hacia el techo: rompe lo que pisas allá arriba
                    self.execute_slam_impact(events);
                } else if !was_ground && fall_speed < -6.0 {
                    self.player.land_timer = 8;
                    let (x, y) = (self.pcx(), self.player.y);
                    self.fx(fxk::DUST, x, y, fxc::PURPLE, 6);
                    events.push(RealmEvent::Sfx("land"));
                }
            }
        } else {
            let br = ((self.player.y + self.player.h) / TS).floor() as i32;
            if (l0..=r0).any(|c| self.player_solid(c, br)) {
                self.player.y = br as f32 * TS - self.player.h;
                self.player.vy = 0.0;
                events.push(RealmEvent::Sfx("bump"));
            }
        }
    }

    /// Una caída muy fuerte (hacia abajo o hacia arriba) rompe la roca de
    /// meteorito que vas a tocar en este fotograma
    pub(super) fn meteor_impact(&mut self, events: &mut Vec<RealmEvent>) {
        let p = &self.player;
        let v = p.vy;
        if v.abs() < METEOR_BREAK {
            return;
        }
        let ny = p.y + v;
        let row = if v > 0.0 {
            ((ny + p.h) / TS).floor() as i32
        } else {
            (ny / TS).floor() as i32
        };
        let l0 = ((p.x + 2.0) / TS).floor() as i32;
        let r0 = ((p.x + p.w - 2.0) / TS).floor() as i32;
        if !(l0..=r0).any(|c| self.tile_at(c, row) == tile::METEOR) {
            return;
        }
        let mut broke = 0;
        for c in (l0 - 1)..=(r0 + 1) {
            if self.tile_at(c, row) == tile::METEOR {
                self.set_tile(c, row, tile::AIR);
                let (x, y) = (c as f32 * TS + 16.0, row as f32 * TS + 16.0);
                self.fx(fxk::DEBRIS, x, y, fxc::STONE, 8);
                self.fx(fxk::SPARKLE, x, y, fxc::ORANGE, 4);
                broke += 1;
            }
        }
        self.meteors_broken += broke;
        self.shake = self.shake.max(7.0);
        events.extend([RealmEvent::Sfx("meteor_break"), RealmEvent::Haptic("heavy")]);
    }

    /// Con la gravedad invertida, subir contra un enemigo desde abajo es un
    /// pisotón (también al Cometa aturdido en el techo)
    pub(super) fn inverted_stomps(&mut self, events: &mut Vec<RealmEvent>) {
        if !self.grav_inv || self.player.vy >= 0.0 || self.player.star_timer > 0 {
            return;
        }
        for idx in 0..self.enemies.len() {
            let p = &self.player;
            let e = &self.enemies[idx];
            if !e.alive || self.enemy_dormant(idx) {
                continue;
            }
            let overlap = p.x + p.w > e.x + 2.0
                && p.x < e.x + e.w - 2.0
                && p.y < e.y + e.h - 2.0
                && p.y + p.h > e.y;
            let from_below = p.y - p.vy >= e.y + e.h * 0.45;
            if !overlap || !from_below || e.kind == EnemyKind::Snail {
                continue;
            }
            let (bottom, dir) = (e.y + e.h, self.player.facing);
            self.damage_enemy(events, idx, 2, dir);
            self.player.y = bottom + 1.0;
            self.player.vy = if self.prev_jump { 11.0 } else { 8.6 };
            self.player.jump_rising = self.prev_jump;
            self.combo_timer = 90;
            return;
        }
        let Some(g) = self.guardian.as_ref() else {
            return;
        };
        let p = &self.player;
        if g.active
            && !g.defeated
            && g.kind == GuardianKind::WanderingComet
            && g.stun > 0
            && p.x + p.w > g.x + 4.0
            && p.x < g.x + g.w - 4.0
            && p.y < g.y + g.h - 4.0
            && p.y + p.h > g.y
            && p.y - p.vy >= g.y + g.h * 0.5
        {
            self.player.y = g.y + g.h + 1.0;
            self.player.vy = 10.5;
            self.damage_guardian(events, 2, None);
        }
    }

    /// La estrella fugaz da en el Cometa: cae hacia tu suelo, aturdido. En la
    /// fase 2 su cola lo protege de las estrellas que suben desde abajo.
    fn comet_struck(&mut self, events: &mut Vec<RealmEvent>, star_vy: f32) {
        let inv = self.grav_inv;
        let Some(g) = self.guardian.as_mut() else {
            return;
        };
        if g.kind != GuardianKind::WanderingComet || g.stun > 0 || g.hurt_timer > 0 {
            return;
        }
        let (x, y) = (g.x + g.w * 0.5, g.y + g.h * 0.5);
        if g.phase == 2 && star_vy < -0.1 {
            self.text(x, y - 30.0, "ITS TAIL PROTECTS IT!", fxc::ORANGE);
            self.show_hint(
                "Its tail covers it from below: flip gravity (X) and throw the star from the ceiling",
                240,
            );
            events.push(RealmEvent::Sfx("goal_locked"));
            return;
        }
        g.stun = COMET_STUN;
        g.state = 4;
        g.state_timer = 0;
        g.polarity = if inv { -1 } else { 1 };
        g.vy = 0.0;
        g.vx = 0.0;
        self.shake = self.shake.max(6.0);
        self.fx(fxk::BURST, x, y, fxc::YELLOW, 16);
        self.text(x, y - 30.0, "STARSTRUCK!", fxc::YELLOW);
        self.show_hint("The Comet fell stunned! Stomp it before it flies again", 200);
        events.extend([RealmEvent::Sfx("comet_fall"), RealmEvent::Haptic("heavy")]);
    }

    /// Vuelo del Cometa Errante: recorre la cúpula en ochos, suelta lluvias de
    /// esquirlas y embiste. En la fase 2 se pega al techo.
    fn update_comet(&mut self, events: &mut Vec<RealmEvent>) {
        let (px, py) = (self.pcx(), self.pcy());
        let mut shards: Vec<(f32, f32, f32, f32)> = Vec::new();
        let mut landed: Option<(f32, f32)> = None;
        let solid_floor = |w: &RealmWorld, x: f32, y: f32| w.solid_at((x / TS).floor() as i32, (y / TS).floor() as i32);
        let Some(g) = self.guardian.as_ref() else {
            return;
        };
        if g.kind != GuardianKind::WanderingComet || !g.active || g.defeated {
            return;
        }
        let mut g = g.clone();
        let top = (ARENA_CEIL + 1) as f32 * TS;
        let floor = ARENA_FLOOR as f32 * TS;
        let (lo, hi) = (g.home_x - COMET_SWAY, g.home_x + COMET_SWAY);
        let gx = g.x + g.w * 0.5;
        let gy = g.y + g.h * 0.5;
        let t = self.frame as f32;
        match g.state {
            4 => {
                // Cae hacia tu suelo (o tu techo), aturdido
                let pol = g.polarity as f32;
                g.vy = (g.vy + 0.6 * pol).clamp(-12.0, 12.0);
                g.y += g.vy;
                let cx = g.x + g.w * 0.5;
                if pol > 0.0 && (solid_floor(self, cx, g.y + g.h) || g.y + g.h >= floor) {
                    g.y = ((g.y + g.h) / TS).floor() * TS - g.h;
                    g.y = g.y.min(floor - g.h);
                    g.state = 5;
                    landed = Some((cx, g.y + g.h));
                } else if pol < 0.0 && (solid_floor(self, cx, g.y) || g.y <= top) {
                    g.y = ((g.y / TS).floor() + 1.0) * TS;
                    g.y = g.y.max(top);
                    g.state = 5;
                    landed = Some((cx, g.y));
                }
                g.stun = (g.stun - 1).max(1);
            }
            5 => {
                g.vy = 0.0;
                g.stun -= 1;
                if g.stun <= 0 {
                    g.stun = 0;
                    g.state = 3;
                    g.state_timer = 0;
                }
            }
            _ => {
                g.stun = 0;
                // Punto de su recorrido en ocho
                let rage = if g.phase == 2 { 1.4 } else { 1.0 };
                let tx = g.home_x + (t * 0.016 * rage).sin() * COMET_SWAY;
                let ty = if g.phase == 2 {
                    top + 4.0 + ((t * 0.05).sin() + 1.0) * 10.0
                } else {
                    COMET_ROW * TS - g.h * 0.5 + (t * 0.032).sin() * TS
                };
                match g.state {
                    1 => {
                        // Se enciende y suelta una lluvia de esquirlas
                        if g.state_timer == 34 {
                            let n = if g.phase == 2 { 8 } else { 6 };
                            for k in 0..n {
                                let a = k as f32 * std::f32::consts::TAU / n as f32 + t * 0.01;
                                shards.push((gx, gy, a.cos() * 3.2, a.sin() * 3.2));
                            }
                        }
                        if g.state_timer > 50 {
                            g.state = 0;
                            g.state_timer = 0;
                        }
                    }
                    2 => {
                        // Embestida: apunta y se lanza en línea recta
                        if g.state_timer < 26 {
                            let d = (px - gx).hypot(py - gy).max(1.0);
                            g.vx = (px - gx) / d;
                            g.vy = (py - gy) / d;
                        } else {
                            let sp = 6.2 * rage;
                            g.x += g.vx * sp;
                            g.y += g.vy * sp;
                            let out = g.x < lo || g.x > hi || g.y < top || g.y + g.h > floor;
                            g.x = g.x.clamp(lo, hi);
                            g.y = g.y.clamp(top, floor - g.h);
                            if out || g.state_timer > 80 {
                                g.state = 3;
                                g.state_timer = 0;
                            }
                        }
                    }
                    3 => {
                        // Vuelve a su recorrido
                        g.x += (tx - g.x) * 0.06;
                        g.y += (ty - g.y) * 0.06;
                        if g.state_timer > 45 {
                            g.state = 0;
                            g.state_timer = 0;
                        }
                    }
                    _ => {
                        g.state = 0;
                        g.x += (tx - g.x) * 0.05;
                        g.y += (ty - g.y) * 0.05;
                        g.vx = (tx - g.x).signum();
                        let every = if g.phase == 2 { 110 } else { 150 };
                        if g.state_timer >= every {
                            g.state_timer = 0;
                            g.needed_color = g.needed_color.wrapping_add(1);
                            g.state = if g.needed_color % 2 == 1 { 1 } else { 2 };
                        }
                    }
                }
            }
        }
        if self.frame % 600 == 1 && g.phase == 2 && !self.grav_inv && g.stun == 0 {
            self.show_hint(
                "The Comet sticks to the ceiling! Flip gravity (X) and throw a star at it from above",
                220,
            );
        }
        self.guardian = Some(g);
        if !shards.is_empty() {
            events.push(RealmEvent::Sfx("comet_shards"));
        }
        for (x, y, vx, vy) in shards {
            let id = self.next_id;
            self.next_id += 1;
            self.projectiles.push(Projectile {
                id,
                kind: ProjectileKind::Shard,
                x,
                y,
                vx,
                vy,
                color: paint::ORANGE,
                life: 150,
                max_life: 150,
                player_owned: false,
                radius: 7.0,
            });
        }
        if let Some((x, y)) = landed {
            self.shake = self.shake.max(8.0);
            self.fx(fxk::DUST, x, y, fxc::ORANGE, 14);
            self.fx(fxk::RING, x, y, fxc::YELLOW, 12);
            events.extend([RealmEvent::Sfx("slam"), RealmEvent::Haptic("heavy")]);
        }
    }

    /// El cuarzo estelar corta al que lo toca
    fn quartz_cut(&mut self, events: &mut Vec<RealmEvent>) {
        let p = &self.player;
        let c0 = ((p.x + 3.0) / TS).floor() as i32;
        let c1 = ((p.x + p.w - 3.0) / TS).floor() as i32;
        let r0 = ((p.y + 3.0) / TS).floor() as i32;
        let r1 = ((p.y + p.h - 3.0) / TS).floor() as i32;
        let hit = (r0..=r1)
            .flat_map(|r| (c0..=c1).map(move |c| (c, r)))
            .find(|&(c, r)| self.tile_at(c, r) == tile::QUARTZ);
        if let Some((c, _)) = hit {
            if self.player.invuln == 0 && self.player.star_timer == 0 {
                let (x, y) = (self.pcx(), self.pcy());
                self.fx(fxk::SPARKLE, x, y, fxc::CYAN, 5);
                self.hurt_player(events, c as f32 * TS + 16.0);
                if self.astro_hint_cool == 0 {
                    self.astro_hint_cool = 600;
                    self.show_hint("Star quartz! Flip gravity (X) and go across the ceiling", 240);
                }
            }
        }
    }

    pub(super) fn update_observatory(&mut self, events: &mut Vec<RealmEvent>) {
        if self.realm != RealmId::Observatory {
            return;
        }
        if self.astro_cool > 0 {
            self.astro_cool -= 1;
        }
        if self.astro_hint_cool > 0 {
            self.astro_hint_cool -= 1;
        }
        if self.pad_cool > 0 {
            self.pad_cool -= 1;
        }
        // En el agua o trepando, la gravedad vuelve a la normalidad
        if self.player.swimming || self.player.climbing {
            if self.grav_inv {
                self.set_gravity(events, false);
            }
            self.grav_ready = true;
        }
        if self.player.on_ground {
            self.grav_ready = true;
            self.grav_air = 0;
        } else if self.grav_inv {
            let p = &self.player;
            let l0 = ((p.x + 2.0) / TS).floor() as i32;
            let r0 = ((p.x + p.w - 2.0) / TS).floor() as i32;
            let tr = (p.y / TS).floor() as i32;
            let roof = (l0..=r0).any(|c| (1..40).any(|k| self.solid_at(c, tr - k)));
            self.grav_air += if roof { 1 } else { 3 };
            if self.grav_air > GRAV_AIR_MAX {
                self.set_gravity(events, false);
                self.grav_ready = false;
                self.show_hint("There's nothing to stand on up there! Gravity goes back to normal", 200);
            }
        }
        // Placas de gravedad: al pisarlas te invierten
        if self.player.on_ground && self.pad_cool == 0 {
            let p = &self.player;
            let l0 = ((p.x + 2.0) / TS).floor() as i32;
            let r0 = ((p.x + p.w - 2.0) / TS).floor() as i32;
            let row = if self.grav_inv {
                ((p.y - 2.0) / TS).floor() as i32
            } else {
                ((p.y + p.h + 2.0) / TS).floor() as i32
            };
            if (l0..=r0).any(|c| self.tile_at(c, row) == tile::GRAV_PAD) {
                self.pad_cool = 24;
                let inv = !self.grav_inv;
                self.set_gravity(events, inv);
                self.grav_ready = true;
                events.push(RealmEvent::Sfx("grav_pad"));
            }
        }
        self.quartz_cut(events);
        self.step_astro_stars(events);
        self.update_comet(events);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gen::build_realm_world;

    pub const OBSERVATORY_LEVEL: usize = 12;

    fn idle(w: &mut RealmWorld, n: usize) {
        for _ in 0..n {
            w.step(RealmInput::default(), 640.0, 360.0);
        }
    }

    fn hold(w: &mut RealmWorld, input: RealmInput, n: usize) {
        for _ in 0..n {
            w.step(input, 640.0, 360.0);
        }
    }

    /// Pone al jugador parado en la columna `c` con los pies sobre la fila `foot`.
    fn put(w: &mut RealmWorld, c: f32, foot: i32) {
        w.reset_gravity();
        w.player.x = c * TS - w.player.w * 0.5;
        w.player.y = foot as f32 * TS - w.player.h;
        w.player.vx = 0.0;
        w.player.vy = 0.0;
        w.player.invuln = 600;
        idle(w, 4);
    }

    /// X (gravedad) o Y (estrella), y suelta el botón
    fn tap(w: &mut RealmWorld, star: bool) {
        let input = RealmInput {
            fire: !star,
            spin: star,
            ..Default::default()
        };
        hold(w, input, 1);
        idle(w, 2);
    }

    fn observatory() -> RealmWorld {
        let mut w = build_realm_world(OBSERVATORY_LEVEL);
        idle(&mut w, 10);
        w
    }

    /// Sin enemigos, para probar el terreno a solas
    fn no_enemies(w: &mut RealmWorld) {
        for e in w.enemies.iter_mut() {
            e.alive = false;
            e.respawn_timer = 1_000_000;
        }
    }

    fn head_row(w: &RealmWorld) -> f32 {
        w.player.y / TS
    }

    fn feet_row(w: &RealmWorld) -> f32 {
        (w.player.y + w.player.h) / TS
    }

    #[test]
    fn the_map_has_its_pieces() {
        let w = build_realm_world(OBSERVATORY_LEVEL);
        assert_eq!(w.realm, RealmId::Observatory);
        assert_eq!((w.cols, w.play_rows()), (360, 100));
        let count = |t: u8| w.tiles.iter().filter(|&&x| x == t).count();
        assert!(count(tile::GRAV_PAD) >= 8, "gravity plates");
        assert!(count(tile::METEOR) >= 10, "meteor rocks");
        assert!(count(tile::QUARTZ) >= 20, "star quartz");
        assert!(count(tile::DOME) >= 40, "glass domes");
        for k in [EnemyKind::Selenite, EnemyKind::Orbiter, EnemyKind::Meteorin] {
            assert!(w.enemies.iter().filter(|e| e.kind == k).count() >= 4, "{:?}", k);
        }
        let g = w.guardian.as_ref().unwrap();
        assert_eq!(g.kind, GuardianKind::WanderingComet);
        let floor = ARENA_FLOOR as f32 * TS;
        let top = (ARENA_CEIL + 1) as f32 * TS;
        assert!(g.y > top && g.y + g.h < floor, "the Comet flies inside the dome");
        // La cúpula del Cometa: techo de vidrio y suelo donde dicen las constantes
        let gc = ((g.home_x + g.w * 0.5) / TS) as i32;
        assert_eq!(w.tile_at(gc, ARENA_CEIL), tile::DOME);
        assert!(is_solid(w.tile_at(gc, ARENA_FLOOR)));
        assert!(!is_solid(w.tile_at(gc, ARENA_FLOOR - 1)));
    }

    #[test]
    fn x_flips_gravity_once_per_support() {
        let mut w = observatory();
        no_enemies(&mut w);
        put(&mut w, 62.5, 80);
        assert!(w.player.on_ground && !w.grav_inv);
        tap(&mut w, false);
        assert!(w.grav_inv, "X flips gravity");
        assert!(!w.grav_ready, "it's used up until the next foothold");
        // En el aire no se puede volver a usar
        tap(&mut w, false);
        assert!(w.grav_inv, "without a foothold, X does nothing");
        idle(&mut w, 60);
        assert!(w.player.on_ground, "falls up to the ceiling");
        assert!((head_row(&w) - 70.0).abs() < 0.01, "head against the gallery ceiling");
        assert!(w.grav_ready, "touching the ceiling recharges");
        tap(&mut w, false);
        assert!(!w.grav_inv);
        idle(&mut w, 60);
        assert!(w.player.on_ground && (feet_row(&w) - 80.0).abs() < 0.01, "back to the floor");
        assert_eq!(w.grav_flips, 2);
    }

    #[test]
    fn under_the_open_sky_gravity_comes_back() {
        let mut w = observatory();
        no_enemies(&mut w);
        put(&mut w, 40.5, 80);
        tap(&mut w, false);
        assert!(w.grav_inv);
        idle(&mut w, 60);
        assert!(!w.grav_inv, "with nothing above, gravity returns on its own");
        idle(&mut w, 200);
        assert!(w.player.on_ground && (feet_row(&w) - 80.0).abs() < 0.01, "and you're back on the floor");
    }

    #[test]
    fn jumping_works_upside_down() {
        let mut w = observatory();
        no_enemies(&mut w);
        put(&mut w, 62.5, 80);
        tap(&mut w, false);
        idle(&mut w, 60);
        let y0 = w.player.y;
        hold(&mut w, RealmInput { jump: true, ..Default::default() }, 8);
        assert!(w.player.y > y0 + 20.0, "jumping from the ceiling takes you down");
        idle(&mut w, 80);
        assert!(w.player.on_ground && (head_row(&w) - 70.0).abs() < 0.01, "and you're back on the ceiling");
    }

    #[test]
    fn pads_flip_you_from_the_floor_and_from_the_ceiling() {
        let mut w = observatory();
        no_enemies(&mut w);
        put(&mut w, 49.0, 80);
        assert!(w.grav_inv, "the floor plate flips you");
        assert!(w.grav_ready, "and leaves X ready");
        assert!(w.grav_flips >= 1);
        // Caminando por el techo hasta la placa del final de la galería
        let right = RealmInput { right: true, ..Default::default() };
        let mut back = false;
        for _ in 0..600 {
            w.player.invuln = 0;
            hold(&mut w, right, 1);
            if !w.grav_inv {
                back = true;
                break;
            }
        }
        assert!(back, "the ceiling plate returns you to the floor");
        assert!(w.player.x > 86.0 * TS, "crossed the gallery along the ceiling");
        assert_eq!(w.player.hp, w.player.max_hp, "without getting cut by the quartz");
        idle(&mut w, 60);
        assert!(w.player.on_ground && (feet_row(&w) - 80.0).abs() < 0.01);
    }

    #[test]
    fn quartz_cuts() {
        let mut w = observatory();
        no_enemies(&mut w);
        put(&mut w, 56.5, 80);
        w.player.invuln = 0;
        let hp = w.player.hp;
        idle(&mut w, 3);
        assert!(w.player.hp < hp, "star quartz cuts");
    }

    #[test]
    fn a_long_fall_up_breaks_the_meteor_roof() {
        let mut w = observatory();
        no_enemies(&mut w);
        assert_eq!(w.tile_at(66, 69), tile::METEOR);
        // Una caída corta no basta
        put(&mut w, 66.5, 80);
        w.grav_inv = true;
        w.grav_ready = false;
        w.player.y = 70.0 * TS + 12.0;
        w.player.vy = 0.0;
        idle(&mut w, 20);
        assert_eq!(w.tile_at(66, 69), tile::METEOR, "a short fall doesn't break it");
        // Desde el suelo de la galería, sí
        put(&mut w, 66.5, 80);
        tap(&mut w, false);
        idle(&mut w, 70);
        assert_eq!(w.tile_at(66, 69), tile::AIR, "the rock breaks");
        assert_eq!(w.tile_at(66, 68), tile::AIR, "both layers");
        assert!(w.meteors_broken >= 5);
        assert!(w.player.on_ground && w.player.y < 68.0 * TS, "you enter the vault");
        assert!((head_row(&w) - 65.0).abs() < 0.01, "and stand on its ceiling");
    }

    #[test]
    fn a_slam_upside_down_breaks_the_meteor_floor() {
        let mut w = observatory();
        no_enemies(&mut w);
        assert_eq!(w.tile_at(66, 69), tile::METEOR);
        // De cabeza, parado bajo la roca de meteorito (que ahora es tu suelo)
        put(&mut w, 66.5, 80);
        w.grav_inv = true;
        w.grav_ready = false;
        w.player.y = 70.0 * TS;
        w.player.vy = -1.0;
        idle(&mut w, 4);
        assert!(w.player.on_ground && (head_row(&w) - 70.0).abs() < 0.01, "standing upside down under the rock");
        // Saltas (hacia abajo) y ▼ en el aire: pisotón hacia tus pies, el techo
        let jump = RealmInput { jump: true, ..Default::default() };
        hold(&mut w, jump, 1);
        idle(&mut w, 4);
        assert!(!w.player.on_ground && w.player.y > 70.0 * TS + 8.0, "the jump takes you away from the ceiling");
        let down = RealmInput { down: true, ..Default::default() };
        for _ in 0..30 {
            hold(&mut w, down, 1);
            if w.player.slamming {
                break;
            }
        }
        assert!(w.player.slamming && w.player.vy < -11.0, "upward slam ({})", w.player.vy);
        idle(&mut w, 40);
        assert_eq!(w.tile_at(66, 69), tile::AIR, "the slam breaks the rock");
        assert_eq!(w.tile_at(66, 68), tile::AIR, "both layers");
        assert!(!w.player.slamming && w.player.on_ground, "and you land on the vault's ceiling");
    }

    #[test]
    fn a_slam_upside_down_breaks_cracked_blocks_and_stomps_the_ceiling() {
        let mut w = observatory();
        no_enemies(&mut w);
        // Un bloque agrietado en el techo, sobre tu cabeza invertida
        put(&mut w, 66.5, 80);
        let c = 66;
        let r = 74;
        for dc in -1..=1 {
            w.set_tile(c + dc, r, tile::CRACKED);
        }
        w.grav_inv = true;
        w.grav_ready = false;
        w.player.y = (r + 1) as f32 * TS + 40.0;
        w.player.vy = 0.0;
        w.player.on_ground = false;
        let down = RealmInput { down: true, ..Default::default() };
        hold(&mut w, down, 1);
        assert!(w.player.slamming, "▼ in the air also works upside down");
        idle(&mut w, 20);
        assert_ne!(w.tile_at(c, r), tile::CRACKED, "the slam breaks the cracked ceiling block");
        assert!(!w.player.slamming);
    }

    #[test]
    fn the_meteor_slabs_of_the_tower_and_the_crater_break() {
        let mut w = observatory();
        no_enemies(&mut w);
        // Torre: desde la plataforma baja hasta la cúpula
        assert_eq!(w.tile_at(112, 50), tile::METEOR);
        put(&mut w, 112.5, 76);
        let foot = (76..=79).find(|&r| is_solid(w.tile_at(112, r))).unwrap_or(80);
        put(&mut w, 112.5, foot);
        tap(&mut w, false);
        idle(&mut w, 90);
        assert_eq!(w.tile_at(112, 50), tile::AIR, "the tower dome opens");
        assert!(w.player.y < 49.0 * TS, "and you enter the astronomer's room");
        // Cráter: X sube hasta el arco de roca y X otra vez baja con fuerza
        assert_eq!(w.tile_at(153, 88), tile::METEOR);
        put(&mut w, 153.5, 88);
        tap(&mut w, false);
        idle(&mut w, 60);
        assert!(w.grav_inv && w.player.on_ground, "hanging under the arch");
        assert_eq!(w.tile_at(153, 88), tile::METEOR, "going up doesn't break it");
        tap(&mut w, false);
        idle(&mut w, 60);
        assert_eq!(w.tile_at(153, 88), tile::AIR, "the crater floor breaks");
        assert!(w.player.y > 89.0 * TS, "and you fall into the grotto");
    }

    fn first(w: &RealmWorld, k: EnemyKind) -> usize {
        w.enemies.iter().position(|e| e.kind == k).unwrap()
    }

    /// Lleva un enemigo a la columna `c` con los pies en la fila `foot`
    fn place_enemy(w: &mut RealmWorld, idx: usize, c: f32, foot: i32, ceiling: bool) {
        let e = &mut w.enemies[idx];
        e.alive = true;
        e.x = c * TS - e.w * 0.5;
        e.y = if ceiling { foot as f32 * TS } else { foot as f32 * TS - e.h };
        e.home_x = e.x;
        e.home_y = e.y;
        e.vx = 0.0;
        e.vy = 0.0;
        e.state = 0;
        e.timer = 0;
        e.hurt_timer = 0;
    }

    #[test]
    fn a_star_knocks_a_meteorin_into_the_ceiling() {
        let mut w = observatory();
        no_enemies(&mut w);
        put(&mut w, 62.5, 80);
        w.player.facing = 1.0;
        let m = first(&w, EnemyKind::Meteorin);
        place_enemy(&mut w, m, 66.5, 80, false);
        let hp0 = w.enemies[m].hp;
        tap(&mut w, true);
        assert_eq!(w.stars_thrown, 1);
        assert_eq!(w.astro_stars.len(), 1, "the star flies");
        let mut flipped = false;
        for _ in 0..30 {
            idle(&mut w, 1);
            if w.enemies[m].state & 1 != 0 {
                flipped = true;
                break;
            }
        }
        assert!(flipped, "the star flips it");
        assert_eq!(w.enemies_flipped, 1);
        idle(&mut w, 60);
        let e = &w.enemies[m];
        assert!(!e.alive || e.hp < hp0, "it crashes against the ceiling");
    }

    #[test]
    fn a_star_brings_a_selenite_down() {
        let mut w = observatory();
        no_enemies(&mut w);
        put(&mut w, 62.5, 80);
        let s = first(&w, EnemyKind::Selenite);
        place_enemy(&mut w, s, 66.5, 70, true);
        idle(&mut w, 4);
        assert!(w.enemies[s].on_ground, "the selenite walks on the ceiling");
        assert!((w.enemies[s].y / TS - 70.0).abs() < 0.01);
        let mut ev = Vec::new();
        w.astro_hit_enemy(&mut ev, s, 1.0);
        assert!(!enemy_inv(&w.enemies[s]), "its gravity flips");
        let hp0 = w.enemies[s].hp;
        idle(&mut w, 60);
        let e = &w.enemies[s];
        assert!(!e.alive || e.hp < hp0, "falls and shatters on the floor");
    }

    #[test]
    fn meteorins_flip_on_their_own() {
        let mut w = observatory();
        no_enemies(&mut w);
        put(&mut w, 40.5, 80);
        let m = first(&w, EnemyKind::Meteorin);
        place_enemy(&mut w, m, 66.5, 80, false);
        idle(&mut w, 4);
        assert!(w.enemies[m].on_ground);
        let mut warned = false;
        let mut flipped = false;
        for _ in 0..(FLIP_EVERY + 10) {
            idle(&mut w, 1);
            warned |= w.enemies[m].state & 4 != 0;
            if w.enemies[m].state & 1 != 0 {
                flipped = true;
                break;
            }
        }
        assert!(warned && flipped, "warns and flips");
        idle(&mut w, 60);
        assert!(w.enemies[m].alive, "falling to the ceiling doesn't hurt it");
        assert!(w.enemies[m].y < 71.0 * TS, "walks on the ceiling");
    }

    #[test]
    fn upside_down_you_stomp_from_below() {
        let mut w = observatory();
        no_enemies(&mut w);
        put(&mut w, 62.5, 80);
        let m = first(&w, EnemyKind::Meteorin);
        place_enemy(&mut w, m, 66.5, 70, true);
        w.enemies[m].state = 1;
        idle(&mut w, 2);
        let hp0 = w.enemies[m].hp;
        w.grav_inv = true;
        w.player.x = 66.5 * TS - w.player.w * 0.5;
        w.player.y = w.enemies[m].y + w.enemies[m].h + 8.0;
        w.player.vy = -6.0;
        w.player.invuln = 0;
        let php = w.player.hp;
        idle(&mut w, 2);
        let e = &w.enemies[m];
        assert!(!e.alive || e.hp < hp0, "upward slam");
        assert_eq!(w.player.hp, php, "no damage");
    }

    #[test]
    fn orbiters_circle_their_home() {
        let mut w = observatory();
        let o = first(&w, EnemyKind::Orbiter);
        let (hx, hy) = (w.enemies[o].home_x, w.enemies[o].home_y);
        let oc = (hx / TS) as i32;
        put(&mut w, oc as f32 - 8.5, 80);
        w.player.invuln = 99_999;
        let mut far = 0.0f32;
        for _ in 0..200 {
            idle(&mut w, 1);
            let e = &w.enemies[o];
            far = far.max((e.x - hx).abs());
            assert!((e.y - hy).abs() <= 28.5);
        }
        assert!(far > 30.0, "spins around");
        let mut ev = Vec::new();
        let hp0 = w.enemies[o].hp;
        w.astro_hit_enemy(&mut ev, o, 1.0);
        assert!(w.enemies[o].hp < hp0 || !w.enemies[o].alive, "the star damages it");
    }

    fn wake_comet(w: &mut RealmWorld) {
        if let Some(g) = w.guardian.as_mut() {
            g.active = true;
            g.state = 0;
            g.state_timer = 0;
            g.x = g.home_x;
            g.y = g.home_y;
        }
    }

    #[test]
    fn the_comet_burns_until_a_star_knocks_it_down() {
        let mut w = observatory();
        let gc = ((w.guardian.as_ref().unwrap().home_x + 28.0) / TS) as i32;
        put(&mut w, gc as f32 - 6.5, 80);
        w.player.invuln = 99_999;
        wake_comet(&mut w);
        idle(&mut w, 2);
        let hp0 = w.guardian.as_ref().unwrap().hp;
        let mut ev = Vec::new();
        w.damage_guardian(&mut ev, 2, None);
        assert_eq!(w.guardian.as_ref().unwrap().hp, hp0, "while burning it can't be hit");
        w.comet_struck(&mut ev, 0.0);
        assert!(w.guardian.as_ref().unwrap().stun > 0, "the star stuns it");
        idle(&mut w, 60);
        let g = w.guardian.clone().unwrap();
        assert_eq!(g.state, 5, "it fell");
        assert!(((g.y + g.h) / TS - ARENA_FLOOR as f32).abs() < 0.05, "stays on the ground");
        w.player.x = g.x + g.w * 0.5 - w.player.w * 0.5;
        w.player.y = g.y - w.player.h - 2.0;
        w.player.vy = 5.0;
        idle(&mut w, 3);
        assert!(w.guardian.as_ref().unwrap().hp < hp0, "stunned, it does hurt");
        // Se recupera y vuelve a volar
        idle(&mut w, COMET_STUN as usize + 80);
        let g = w.guardian.clone().unwrap();
        assert_eq!(g.stun, 0);
        assert!(g.y + g.h < ARENA_FLOOR as f32 * TS - 8.0, "flies again");
    }

    #[test]
    fn the_camera_shows_the_comet_below_the_hud() {
        let mut w = observatory();
        let gc = ((w.guardian.as_ref().unwrap().home_x + 28.0) / TS) as i32;
        put(&mut w, gc as f32 - 6.5, 80);
        w.player.invuln = 99_999;
        wake_comet(&mut w);
        idle(&mut w, 90);
        for i in 0..400 {
            idle(&mut w, 1);
            let g = w.guardian.clone().unwrap();
            if g.state == 2 {
                continue;
            }
            assert!(g.y >= w.camera_y + 64.0, "phase 1, frame {}: the HUD covers it ({} vs {})", i, g.y, w.camera_y);
            assert!(g.y + g.h <= w.camera_y + 360.0);
        }
        // Fase 2, colgado del techo: la cámara te sigue y el Cometa se ve
        if let Some(g) = w.guardian.as_mut() {
            g.phase = 2;
            g.state = 0;
        }
        w.grav_inv = true;
        idle(&mut w, 200);
        assert!(w.player.on_ground);
        for _ in 0..200 {
            idle(&mut w, 1);
            let g = w.guardian.clone().unwrap();
            if g.state == 2 || g.state == 3 {
                continue;
            }
            assert!(g.y >= w.camera_y + 64.0 && g.y + g.h <= w.camera_y + 360.0);
        }
    }

    #[test]
    fn a_real_star_hits_the_comet() {
        let mut w = observatory();
        let g0 = w.guardian.clone().unwrap();
        let gc = (g0.home_x + g0.w * 0.5) / TS;
        put(&mut w, gc - 5.0, 80);
        w.player.invuln = 99_999;
        wake_comet(&mut w);
        w.player.facing = 1.0;
        let mut hit = false;
        for _ in 0..200 {
            // Apunta en diagonal hacia arriba cuando lo tiene delante
            let g = w.guardian.clone().unwrap();
            w.player.facing = if g.x + g.w * 0.5 > w.pcx() { 1.0 } else { -1.0 };
            let up = g.y + g.h < w.player.y - 20.0;
            hold(&mut w, RealmInput { spin: true, up, ..Default::default() }, 1);
            idle(&mut w, 1);
            if w.guardian.as_ref().unwrap().stun > 0 {
                hit = true;
                break;
            }
        }
        assert!(hit, "a thrown star knocks it down");
    }

    #[test]
    fn in_phase_two_only_stars_from_above_work() {
        let mut w = observatory();
        let gc = ((w.guardian.as_ref().unwrap().home_x + 28.0) / TS) as i32;
        put(&mut w, gc as f32 - 6.5, 80);
        w.player.invuln = 99_999;
        wake_comet(&mut w);
        if let Some(g) = w.guardian.as_mut() {
            g.phase = 2;
            g.hp = g.max_hp / 2;
        }
        idle(&mut w, 120);
        let g = w.guardian.clone().unwrap();
        assert!(g.y < (ARENA_CEIL + 3) as f32 * TS, "in phase 2 it sticks to the ceiling");
        let mut ev = Vec::new();
        w.comet_struck(&mut ev, -3.0);
        assert_eq!(w.guardian.as_ref().unwrap().stun, 0, "its tail protects it from below");
        // Desde el techo, con la gravedad invertida, sí: cae hacia el techo
        w.grav_inv = true;
        w.comet_struck(&mut ev, 3.0);
        assert!(w.guardian.as_ref().unwrap().stun > 0);
        idle(&mut w, 40);
        let g = w.guardian.clone().unwrap();
        assert_eq!(g.state, 5);
        assert!((g.y / TS - (ARENA_CEIL + 1) as f32).abs() < 0.05, "stays stuck to the glass");
        let hp0 = g.hp;
        w.player.x = g.x + g.w * 0.5 - w.player.w * 0.5;
        w.player.y = g.y + g.h + 6.0;
        w.player.vy = -6.0;
        idle(&mut w, 2);
        assert!(w.guardian.as_ref().unwrap().hp < hp0, "upward slam");
    }

    #[test]
    fn the_comet_can_be_beaten() {
        let mut w = observatory();
        let gc = ((w.guardian.as_ref().unwrap().home_x + 28.0) / TS) as i32;
        put(&mut w, gc as f32 - 6.5, 80);
        w.player.invuln = 99_999;
        wake_comet(&mut w);
        let mut ev = Vec::new();
        for _ in 0..12 {
            let g = w.guardian.clone().unwrap();
            if g.defeated {
                break;
            }
            w.grav_inv = g.phase == 2;
            if let Some(g) = w.guardian.as_mut() {
                g.hurt_timer = 0;
            }
            w.comet_struck(&mut ev, if g.phase == 2 { 3.0 } else { 0.0 });
            w.damage_guardian(&mut ev, 2, None);
            idle(&mut w, 30);
        }
        assert!(w.guardian.as_ref().unwrap().defeated, "the Comet falls");
        assert!(w.portal_open);
    }

    #[test]
    fn travel_resets_gravity_and_stats_are_saved() {
        let mut w = observatory();
        no_enemies(&mut w);
        put(&mut w, 62.5, 80);
        tap(&mut w, false);
        assert!(w.grav_inv);
        assert!(w.teleport_to_shrine(0));
        assert!(!w.grav_inv && w.grav_ready);
        w.stars_thrown = 9;
        w.enemies_flipped = 4;
        w.meteors_broken = 6;
        let save = w.to_save_string();
        let mut w2 = build_realm_world(OBSERVATORY_LEVEL);
        assert!(w2.apply_save(&save));
        assert_eq!(
            (w2.grav_flips, w2.stars_thrown, w2.enemies_flipped, w2.meteors_broken),
            (1, 9, 4, 6)
        );
        // Una partida sin la clave nueva carga igual
        let old: String = save
            .split('\n')
            .filter(|l| !l.starts_with("obs="))
            .collect::<Vec<_>>()
            .join("\n");
        let mut w3 = build_realm_world(OBSERVATORY_LEVEL);
        assert!(w3.apply_save(&old));
        assert_eq!(w3.grav_flips, 0);
    }

    #[test]
    fn water_and_vines_reset_gravity() {
        let mut w = observatory();
        no_enemies(&mut w);
        put(&mut w, 62.5, 80);
        tap(&mut w, false);
        assert!(w.grav_inv);
        // Al zambullirte en el estanque de la luna
        w.player.x = 250.5 * TS - w.player.w * 0.5;
        w.player.y = 82.0 * TS;
        w.player.vy = 0.0;
        idle(&mut w, 3);
        assert!(w.player.swimming);
        assert!(!w.grav_inv && w.grav_ready, "water restores gravity");
    }
}
