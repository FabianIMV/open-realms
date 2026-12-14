// ============================================================================
// R-15 DUNAS DEL RELOJ DE ARENA: la arena se cava, se carga y se vierte.
//  - X: PALA. Cava la primera casilla de arena suelta que tengas delante (con
//    ▲ hacia arriba, con ▼ bajo tus pies) y te la llevas: hasta 5 puñados.
//    También golpea a los bichos y al Escorpión cuando está aturdido.
//  - Y: VERTER. Suelta un puñado de arena delante de ti (con ▼, en el hueco
//    de delante). La arena cae, se desliza por los costados y se apila: así
//    se arman rampas, se rellenan fosos, púas y arenas movedizas, y se
//    entierra a los bichos.
//  - La arena suelta del mapa también cae si le quitas el apoyo.
//  - Las arenas movedizas te hunden despacio: salta para salir.
//  - El Escorpión del Reloj se entierra y avanza bajo la arena como un
//    montículo. Si le cae arena encima (o pasa bajo un montón), se atasca y
//    sale aturdido: ahí se le pisa o se le da con la pala.
// ============================================================================

use crate::types::*;

use super::RealmEvent;

/// Puñados de arena que puedes llevar a la vez
pub const SAND_MAX: i32 = 5;
pub const DIG_COOL: i32 = 10;
pub const POUR_COOL: i32 = 8;
/// Cada cuántos fotogramas cae (o se desliza) una casilla la arena
pub const FALL_EVERY: u64 = 3;
/// Fotogramas con la cabeza bajo las arenas movedizas antes de que te ahoguen
pub const QUICK_HOLD: i32 = 50;
/// Guarida del Escorpión: suelo de arena y paredes
pub const ARENA_FLOOR: i32 = 80;
pub const ARENA_L: i32 = 297;
pub const ARENA_R: i32 = 347;
pub const SCORPION_STUN: i32 = 230;
/// Fotogramas hasta que reaparece un bicho caído fuera del mapa
const ENEMY_RESPAWN: i32 = 1800;

/// Asienta toda la arena suelta del mapa (se usa al generar el reino, sin
/// jugador): la deja caer y deslizarse hasta que no se mueve más.
pub fn settle_all(w: &mut RealmWorld) {
    let (cols, rows) = (w.cols as i32, w.rows as i32);
    let at = |w: &RealmWorld, c: i32, r: i32| -> u8 {
        if c < 0 || c >= cols || r < 0 || r >= rows {
            tile::BEDROCK
        } else {
            w.tiles[r as usize * w.cols + c as usize]
        }
    };
    let set = |w: &mut RealmWorld, c: i32, r: i32, t: u8| {
        w.tiles[r as usize * w.cols + c as usize] = t;
    };
    for pass in 0..400 {
        let mut moved = false;
        for r in (1..rows - 2).rev() {
            for k in 1..cols - 1 {
                let c = if (pass + r) % 2 == 0 { k } else { cols - 1 - k };
                if at(w, c, r) != tile::DUNE {
                    continue;
                }
                let below = at(w, c, r + 1);
                if below == tile::AIR {
                    set(w, c, r, tile::AIR);
                    set(w, c, r + 1, tile::DUNE);
                    moved = true;
                } else if below == tile::QUICKSAND || below == tile::SPIKES {
                    set(w, c, r, tile::AIR);
                    set(w, c, r + 1, tile::DUNE);
                    moved = true;
                } else if is_water(below) {
                    set(w, c, r, tile::AIR);
                    moved = true;
                } else {
                    let d0 = if (c + r + pass) % 2 == 0 { 1 } else { -1 };
                    for d in [d0, -d0] {
                        if at(w, c + d, r) == tile::AIR && at(w, c + d, r + 1) == tile::AIR {
                            set(w, c, r, tile::AIR);
                            set(w, c + d, r + 1, tile::DUNE);
                            moved = true;
                            break;
                        }
                    }
                }
            }
        }
        if !moved {
            break;
        }
    }
}

impl RealmWorld {
    /// Columna justo delante del jugador (la primera que no ocupa)
    fn dune_front_col(&self) -> i32 {
        let p = &self.player;
        if p.facing >= 0.0 {
            ((p.x + p.w - 1.0) / TS).floor() as i32 + 1
        } else {
            (p.x / TS).floor() as i32 - 1
        }
    }

    /// Fila de los pies (por dentro) y de la cabeza del jugador
    fn dune_rows(&self) -> (i32, i32) {
        let p = &self.player;
        (((p.y + p.h - 1.0) / TS).floor() as i32, (p.y / TS).floor() as i32)
    }

    /// ¿El jugador ocupa la casilla?
    fn player_in_cell(&self, c: i32, r: i32) -> bool {
        let p = &self.player;
        let (x0, y0) = (c as f32 * TS, r as f32 * TS);
        p.x + p.w > x0 + 1.0 && p.x < x0 + TS - 1.0 && p.y + p.h > y0 + 1.0 && p.y < y0 + TS - 1.0
    }

    /// Entierra a los bichos que ocupan la casilla donde cae la arena
    fn bury_at(&mut self, events: &mut Vec<RealmEvent>, c: i32, r: i32) {
        let (x0, y0) = (c as f32 * TS, r as f32 * TS);
        for idx in 0..self.enemies.len() {
            let e = &self.enemies[idx];
            if !e.alive || self.enemy_dormant(idx) {
                continue;
            }
            // El pez de arena nadando bajo la arena no se entierra
            if e.kind == EnemyKind::SandFish && e.state == 0 {
                continue;
            }
            let (cx, cy) = (e.x + e.w * 0.5, e.y + e.h * 0.5);
            if cx >= x0 - 4.0 && cx <= x0 + TS + 4.0 && cy >= y0 - 4.0 && cy <= y0 + TS + 6.0 {
                self.enemies[idx].hurt_timer = 0;
                self.damage_enemy(events, idx, 99, 0.0);
                if !self.enemies[idx].alive {
                    self.sand_buried += 1;
                    self.text(cx, cy - 18.0, "BURIED!", fxc::GOLD);
                    self.fx(fxk::DUST, cx, cy, fxc::CREAM, 10);
                }
            }
        }
    }

    /// El terrón del buitre se vuelve arena suelta donde cae
    pub(super) fn clump_lands(&mut self, c: i32, r: i32) {
        if self.realm != RealmId::Dunes {
            return;
        }
        let t = self.tile_at(c, r);
        if (t == tile::AIR && !self.player_in_cell(c, r)) || t == tile::QUICKSAND {
            self.set_tile(c, r, tile::DUNE);
        }
    }

    /// Un paso de la arena alrededor del jugador: cae, rellena y se desliza
    fn update_sand(&mut self, events: &mut Vec<RealmEvent>) {
        if self.frame % FALL_EVERY != 0 {
            return;
        }
        let pc = (self.pcx() / TS).floor() as i32;
        let pr = (self.pcy() / TS).floor() as i32;
        let c0 = (pc - 46).max(1);
        let c1 = (pc + 46).min(self.cols as i32 - 2);
        let r0 = (pr - 34).max(1);
        let r1 = (pr + 24).min(self.rows as i32 - 3);
        let tick = (self.frame / FALL_EVERY) as i32;
        let mut sound = false;
        for r in (r0..=r1).rev() {
            let flip = (tick + r) % 2 == 0;
            for k in 0..=(c1 - c0) {
                let c = if flip { c0 + k } else { c1 - k };
                if self.tile_at(c, r) != tile::DUNE {
                    continue;
                }
                let below = self.tile_at(c, r + 1);
                if below == tile::AIR {
                    if self.player_in_cell(c, r + 1) {
                        continue;
                    }
                    self.set_tile(c, r, tile::AIR);
                    self.set_tile(c, r + 1, tile::DUNE);
                    self.bury_at(events, c, r + 1);
                } else if below == tile::QUICKSAND || below == tile::SPIKES {
                    // Rellena las arenas movedizas y tapa las púas
                    self.set_tile(c, r, tile::AIR);
                    self.set_tile(c, r + 1, tile::DUNE);
                    let (x, y) = (c as f32 * TS + 16.0, (r + 1) as f32 * TS);
                    self.fx(fxk::DUST, x, y, fxc::CREAM, 6);
                    sound = true;
                } else if is_water(below) {
                    // Se hunde en el agua y se deshace
                    self.set_tile(c, r, tile::AIR);
                    let (x, y) = (c as f32 * TS + 16.0, (r + 1) as f32 * TS);
                    self.fx(fxk::SPLASH, x, y, fxc::CREAM, 6);
                } else {
                    let d0 = if (c + r + tick) % 2 == 0 { 1 } else { -1 };
                    for d in [d0, -d0] {
                        if self.tile_at(c + d, r) == tile::AIR
                            && self.tile_at(c + d, r + 1) == tile::AIR
                            && !self.player_in_cell(c + d, r)
                            && !self.player_in_cell(c + d, r + 1)
                        {
                            self.set_tile(c, r, tile::AIR);
                            self.set_tile(c + d, r + 1, tile::DUNE);
                            self.bury_at(events, c + d, r + 1);
                            break;
                        }
                    }
                }
            }
        }
        if sound {
            events.push(RealmEvent::Sfx("quicksand"));
        }
    }

    /// X: la pala
    pub(super) fn dig_tool(&mut self, events: &mut Vec<RealmEvent>, input: RealmInput) {
        if self.dig_cool > 0 {
            return;
        }
        self.dig_cool = DIG_COOL;
        let dir = if self.player.facing >= 0.0 { 1.0 } else { -1.0 };
        let (px, py) = (self.pcx(), self.pcy());
        let (hx0, hx1, hy0, hy1) = if input.up {
            (px - 22.0, px + 22.0, py - 64.0, py)
        } else if input.down {
            (px - 22.0, px + 22.0, py, py + 40.0)
        } else if dir > 0.0 {
            (px, px + 46.0, py - 22.0, py + 20.0)
        } else {
            (px - 46.0, px, py - 22.0, py + 20.0)
        };
        // 1) Un bicho al alcance (el pez bajo la arena no)
        let hit = (0..self.enemies.len()).find(|&i| {
            let e = &self.enemies[i];
            e.alive
                && !self.enemy_dormant(i)
                && !(e.kind == EnemyKind::SandFish && e.state == 0)
                && e.x < hx1
                && e.x + e.w > hx0
                && e.y < hy1
                && e.y + e.h > hy0
        });
        if let Some(idx) = hit {
            events.push(RealmEvent::Sfx("kick"));
            self.damage_enemy(events, idx, 1, dir);
            let e = &self.enemies[idx];
            let (x, y) = (e.x + e.w * 0.5, e.y + e.h * 0.5);
            self.fx(fxk::DUST, x, y, fxc::CREAM, 6);
            return;
        }
        // 2) El Escorpión, aturdido
        let on_boss = self.guardian.as_ref().is_some_and(|g| {
            g.kind == GuardianKind::HourglassScorpion
                && g.active
                && !g.defeated
                && g.stun > 0
                && g.x < hx1 + 8.0
                && g.x + g.w > hx0 - 8.0
                && g.y < hy1 + 8.0
                && g.y + g.h > hy0 - 8.0
        });
        if on_boss {
            events.push(RealmEvent::Sfx("kick"));
            self.damage_guardian(events, 2, None);
            return;
        }
        // 3) La primera casilla sólida en la mira
        let (body, top) = self.dune_rows();
        let cc = (px / TS).floor() as i32;
        let cells: Vec<(i32, i32)> = if input.up {
            vec![(cc, top - 1), (cc, top - 2)]
        } else if input.down {
            vec![(cc, body + 1)]
        } else {
            let f = self.dune_front_col();
            let d = if dir > 0.0 { 1 } else { -1 };
            let mut v = vec![(f, body), (f + d, body)];
            if top < body {
                v.push((f, top));
                v.push((f + d, top));
            }
            v
        };
        for (c, r) in cells {
            let t = self.tile_at(c, r);
            let (x, y) = (c as f32 * TS + 16.0, r as f32 * TS + 16.0);
            if t == tile::DUNE {
                if self.sand_carry >= SAND_MAX {
                    self.text(px, py - 30.0, "CARRYING 5 HANDFULS!", fxc::ORANGE);
                    events.push(RealmEvent::Sfx("goal_locked"));
                    if self.sand_hint_cool == 0 {
                        self.sand_hint_cool = 300;
                        self.show_hint("Your sack is full: pour sand (Y) to dig more", 200);
                    }
                    return;
                }
                self.set_tile(c, r, tile::AIR);
                self.sand_carry += 1;
                self.sand_dug += 1;
                self.fx(fxk::DUST, x, y, fxc::CREAM, 10);
                self.text(x, y - 20.0, &format!("SAND {}/{}", self.sand_carry, SAND_MAX), fxc::GOLD);
                events.push(RealmEvent::Sfx("sand_dig"));
                // Un pez de arena que nadaba justo ahí salta afuera
                for e in self.enemies.iter_mut() {
                    if e.alive && e.kind == EnemyKind::SandFish && e.state == 0 {
                        let ec = ((e.x + e.w * 0.5) / TS).floor() as i32;
                        let er = ((e.y + e.h * 0.5) / TS).floor() as i32;
                        if (ec - c).abs() <= 1 && er == r {
                            e.state = 1;
                            e.vy = -5.0;
                            e.vx = 0.0;
                            e.timer = 0;
                        }
                    }
                }
                if self.sand_dug == 1 {
                    self.show_hint("A handful of sand! Press Y to pour it in front of you (with ▼, into the gap)", 260);
                }
                return;
            }
            if t == tile::SANDSTONE || t == tile::SAND {
                self.fx(fxk::DUST, x, y, fxc::STONE, 4);
                events.push(RealmEvent::Sfx("bump"));
                if self.sand_hint_cool == 0 {
                    self.sand_hint_cool = 300;
                    self.show_hint("Sandstone and firm sand can't be dug: the shovel only digs loose (golden) sand", 220);
                }
                return;
            }
            if is_solid(t) {
                events.push(RealmEvent::Sfx("bump"));
                return;
            }
        }
        events.push(RealmEvent::Sfx("sand_whoosh"));
    }

    /// ¿Se puede verter arena en la casilla?
    fn pour_free(&self, c: i32, r: i32) -> bool {
        let t = self.tile_at(c, r);
        (t == tile::AIR || t == tile::QUICKSAND || t == tile::SPIKES) && !self.player_in_cell(c, r)
    }

    /// Y: vierte un puñado de arena
    pub(super) fn pour_tool(&mut self, events: &mut Vec<RealmEvent>, input: RealmInput) {
        if self.pour_cool > 0 {
            return;
        }
        if self.sand_carry <= 0 {
            self.pour_cool = POUR_COOL;
            let (x, y) = (self.pcx(), self.pcy());
            self.text(x, y - 30.0, "NO SAND", fxc::ORANGE);
            events.push(RealmEvent::Sfx("goal_locked"));
            if self.sand_hint_cool == 0 {
                self.sand_hint_cool = 300;
                self.show_hint("No sand: dig loose sand with the shovel (X)", 200);
            }
            return;
        }
        let (body, top) = self.dune_rows();
        let f = self.dune_front_col();
        let mut cells = Vec::new();
        if input.down {
            cells.push((f, body + 1));
        }
        cells.extend([(f, top), (f, top - 1), (f, top - 2)]);
        let Some((c, r)) = cells.into_iter().find(|&(c, r)| self.pour_free(c, r)) else {
            self.pour_cool = POUR_COOL;
            events.push(RealmEvent::Sfx("goal_locked"));
            return;
        };
        self.pour_cool = POUR_COOL;
        self.set_tile(c, r, tile::DUNE);
        self.sand_carry -= 1;
        self.sand_poured += 1;
        self.bury_at(events, c, r);
        let (x, y) = (c as f32 * TS + 16.0, r as f32 * TS + 16.0);
        self.fx(fxk::DUST, x, y, fxc::GOLD, 8);
        events.push(RealmEvent::Sfx("sand_pour"));
    }

    /// Arenas movedizas: te hunden despacio; con A das un salto para salir
    fn update_quicksand(&mut self, events: &mut Vec<RealmEvent>, jump_pressed: bool) {
        let p = &self.player;
        if p.death_timer > 0 {
            self.quick_sink = 0;
            return;
        }
        let c = (self.pcx() / TS).floor() as i32;
        let feet = ((p.y + p.h - 2.0) / TS).floor() as i32;
        let mid = (self.pcy() / TS).floor() as i32;
        let head = ((p.y + 3.0) / TS).floor() as i32;
        let inside = self.tile_at(c, feet) == tile::QUICKSAND || self.tile_at(c, mid) == tile::QUICKSAND;
        if !inside {
            self.quick_sink = 0;
            return;
        }
        let p = &mut self.player;
        p.vy = p.vy.min(0.9);
        p.vx *= 0.72;
        if jump_pressed {
            p.vy = -6.6;
            let (x, y) = (self.pcx(), self.player.y + self.player.h);
            self.fx(fxk::DUST, x, y, fxc::CREAM, 8);
            events.push(RealmEvent::Sfx("sand_whoosh"));
        }
        if self.sand_hint_cool == 0 {
            self.sand_hint_cool = 400;
            self.show_hint("Quicksand! Jump (A) to get out • pour sand on it (Y) to fill it", 240);
        }
        if self.tile_at(c, head) == tile::QUICKSAND {
            self.quick_sink += 1;
            if self.quick_sink >= QUICK_HOLD {
                self.quick_sink = 0;
                let sx = self.pcx();
                self.player.invuln = 0;
                self.hurt_player(events, sx);
                if self.player.hp > 0 {
                    let (x, y) = (self.pcx(), self.player.y);
                    self.fx(fxk::DUST, x, y, fxc::CREAM, 14);
                    self.player.x = self.player.last_safe_x;
                    self.player.y = self.player.last_safe_y;
                    self.player.vx = 0.0;
                    self.player.vy = 0.0;
                }
            }
        } else {
            self.quick_sink = 0;
        }
    }

    /// Superficie de arena suelta (fila) cerca de `near` en la columna `c`
    fn sand_surface(&self, c: i32, near: i32) -> Option<i32> {
        (near - 2..=near + 2).find(|&r| self.tile_at(c, r) == tile::DUNE && self.tile_at(c, r - 1) != tile::DUNE)
    }

    /// Pez de Arena: nada bajo la arena suelta y salta cuando pasas cerca
    pub(super) fn sandfish_step(&mut self, events: &mut Vec<RealmEvent>, idx: usize, dx: f32, dy: f32) {
        let (x, y, w, h, dir, state) = {
            let e = &self.enemies[idx];
            (e.x, e.y, e.w, e.h, e.dir, e.state)
        };
        match state {
            0 => {
                let cc = ((x + w * 0.5) / TS).floor() as i32;
                let near = ((y - 6.0) / TS).floor() as i32;
                let Some(here) = self.sand_surface(cc, near) else {
                    // Le quitaron la arena: queda afuera
                    let e = &mut self.enemies[idx];
                    e.state = 1;
                    e.vy = -3.0;
                    e.vx = 0.0;
                    return;
                };
                let nx = x + dir * 1.3;
                let nc = ((nx + w * 0.5) / TS).floor() as i32;
                let far = (nx - self.enemies[idx].home_x).abs() > 220.0;
                let next = self.sand_surface(nc, here).filter(|&r| (r - here).abs() <= 1);
                let e = &mut self.enemies[idx];
                e.timer += 1;
                match next {
                    Some(r) if !far => {
                        e.x = nx;
                        e.y = r as f32 * TS + 6.0;
                    }
                    _ => {
                        e.dir = -dir;
                        e.y = here as f32 * TS + 6.0;
                    }
                }
                if e.timer > 70 && dx.abs() < 150.0 && dy < 30.0 && dy > -220.0 && e.hurt_timer == 0 {
                    e.state = 1;
                    e.timer = 0;
                    e.vy = -8.4;
                    e.vx = (dx / 40.0).clamp(-2.6, 2.6);
                    e.dir = if dx > 0.0 { 1.0 } else { -1.0 };
                    e.y = here as f32 * TS - h + 4.0;
                    let (fx, fy) = (e.x + w * 0.5, here as f32 * TS);
                    self.fx(fxk::DUST, fx, fy, fxc::CREAM, 10);
                    events.push(RealmEvent::Sfx("sand_whoosh"));
                }
            }
            1 => {
                // En el aire: cae de vuelta a la arena (se zambulle) o al suelo
                let e = &mut self.enemies[idx];
                e.vy = (e.vy + 0.38).min(9.0);
                let nx = e.x + e.vx;
                let ny = e.y + e.vy;
                let vy = e.vy;
                let edge = ((nx + if e.vx > 0.0 { w } else { 0.0 }) / TS).floor() as i32;
                let wall = self.solid_at(edge, ((ny + h * 0.5) / TS).floor() as i32)
                    && self.tile_at(edge, ((ny + h * 0.5) / TS).floor() as i32) != tile::DUNE;
                let cc = ((nx + w * 0.5) / TS).floor() as i32;
                let rb = ((ny + h) / TS).floor() as i32;
                let tb = self.tile_at(cc, rb);
                let e = &mut self.enemies[idx];
                if wall {
                    e.vx = -e.vx * 0.4;
                } else {
                    e.x = nx;
                }
                e.y = ny;
                if vy > 0.0 {
                    if tb == tile::DUNE {
                        let r = self.sand_surface(cc, rb).unwrap_or(rb);
                        let e = &mut self.enemies[idx];
                        e.state = 0;
                        e.timer = 0;
                        e.vy = 0.0;
                        e.y = r as f32 * TS + 6.0;
                        let fx = e.x + w * 0.5;
                        self.fx(fxk::DUST, fx, r as f32 * TS, fxc::CREAM, 10);
                    } else if is_solid(tb) || is_one_way(tb, self.is_night) {
                        let e = &mut self.enemies[idx];
                        e.y = rb as f32 * TS - h;
                        e.vy = 0.0;
                        e.vx = 0.0;
                        e.state = 2;
                        e.timer = 0;
                        e.on_ground = true;
                    }
                }
                let e = &mut self.enemies[idx];
                if e.y > self.rows as f32 * TS {
                    e.alive = false;
                    e.respawn_timer = ENEMY_RESPAWN;
                }
            }
            _ => {
                // Coletea en tierra firme y da saltitos buscando arena
                self.walker_step(idx, 0.0);
                let e = &mut self.enemies[idx];
                e.timer += 1;
                if e.timer >= 100 && e.on_ground {
                    e.timer = 0;
                    e.state = 1;
                    e.vy = -6.4;
                    e.vx = e.dir * 2.2;
                    e.on_ground = false;
                }
            }
        }
    }

    /// Escarabajo Rodador: camina y, si te ve, se hace bola y rueda hacia ti
    pub(super) fn roller_step(&mut self, events: &mut Vec<RealmEvent>, idx: usize, dx: f32, dy: f32) {
        let state = self.enemies[idx].state;
        match state {
            1 => {
                self.walker_step(idx, 3.3);
                let e = &mut self.enemies[idx];
                e.timer += 1;
                if e.timer >= 110 {
                    e.state = 2;
                    e.timer = 0;
                }
            }
            2 => {
                self.walker_step(idx, 0.0);
                let e = &mut self.enemies[idx];
                e.timer += 1;
                if e.timer >= 70 {
                    e.state = 0;
                    e.timer = 0;
                }
            }
            _ => {
                self.walker_step(idx, 0.8);
                let e = &mut self.enemies[idx];
                e.timer += 1;
                if e.on_ground && e.hurt_timer == 0 && e.timer > 90 && dx.abs() < 220.0 && dy.abs() < 70.0 {
                    e.state = 1;
                    e.timer = 0;
                    e.dir = if dx > 0.0 { 1.0 } else { -1.0 };
                    events.push(RealmEvent::Sfx("beetle_roll"));
                }
            }
        }
    }

    /// Buitre de las Dunas: vuela en círculos sobre ti y suelta terrones que
    /// se vuelven arena suelta al caer
    pub(super) fn vulture_step(&mut self, events: &mut Vec<RealmEvent>, idx: usize, dx: f32, dy: f32) {
        let (px, py) = (self.pcx(), self.pcy());
        let mut drop: Option<(f32, f32, f32)> = None;
        {
            let e = &mut self.enemies[idx];
            let t = e.tick as f32;
            let near = dx.abs() < 420.0 && dy.abs() < 300.0;
            let (tx, ty) = if near {
                (px + (t * 0.025).sin() * 110.0 - e.w * 0.5, (py - 150.0).min(e.home_y + 60.0))
            } else {
                (e.home_x + (t * 0.02).sin() * 90.0, e.home_y + (t * 0.05).sin() * 8.0)
            };
            if e.hurt_timer > 0 {
                e.x += e.vx * 0.5;
                e.vx *= 0.9;
            } else {
                let vx = ((tx - e.x) * 0.025).clamp(-2.4, 2.4);
                let vy = ((ty - e.y) * 0.03).clamp(-1.8, 1.8);
                e.x += vx;
                e.y += vy;
                if vx.abs() > 0.2 {
                    e.dir = vx.signum();
                }
            }
            e.timer += 1;
            e.state = if e.timer < 14 { 1 } else { 0 };
            if near && e.timer >= 140 && dx.abs() < 70.0 && dy > 40.0 {
                e.timer = 0;
                e.state = 1;
                drop = Some((e.x + e.w * 0.5, e.y + e.h, e.dir * 0.6));
            }
        }
        if let Some((x, y, vx)) = drop {
            events.push(RealmEvent::Sfx("vulture_cry"));
            let id = self.next_id;
            self.next_id += 1;
            self.projectiles.push(Projectile {
                id,
                kind: ProjectileKind::SandClump,
                x,
                y,
                vx,
                vy: 1.0,
                color: paint::NONE,
                life: 220,
                max_life: 220,
                player_owned: false,
                radius: 7.0,
            });
        }
    }

    /// El Escorpión del Reloj: camina, se entierra, avanza bajo la arena y
    /// sale debajo de ti. Si le cae arena encima mientras va bajo tierra, se
    /// atasca y sale aturdido.
    fn update_scorpion(&mut self, events: &mut Vec<RealmEvent>) {
        let (px, _py) = (self.pcx(), self.pcy());
        let Some(g) = self.guardian.as_ref() else {
            return;
        };
        if g.kind != GuardianKind::HourglassScorpion || !g.active || g.defeated {
            return;
        }
        let mut g = g.clone();
        let floor = ARENA_FLOOR as f32 * TS;
        let lo = ARENA_L as f32 * TS + 4.0;
        let hi = ARENA_R as f32 * TS - g.w - 4.0;
        let gx = g.x + g.w * 0.5;
        let rage = g.phase == 2;
        let toward = if px >= gx { 1.0 } else { -1.0 };
        let mut stingers: Vec<(f32, f32, f32, f32)> = Vec::new();
        let mut stuck_cells: Vec<(i32, i32)> = Vec::new();
        let mut burst = false;
        let mut dig = false;
        let mut landed = false;
        match g.state {
            1 => {
                // Se entierra
                g.y += 1.3;
                if g.y >= floor + 4.0 {
                    g.y = floor + 4.0;
                    g.state = 2;
                    g.state_timer = 0;
                }
                if g.state_timer % 6 == 0 {
                    dig = true;
                }
            }
            2 => {
                // Bajo la arena: un montículo que te sigue
                g.y = floor + 4.0;
                let sp = if rage { 2.7 } else { 2.1 };
                if (px - gx).abs() > 6.0 {
                    g.x = (g.x + toward * sp).clamp(lo, hi);
                    g.vx = toward;
                }
                let c0 = ((g.x + 8.0) / TS).floor() as i32;
                let c1 = ((g.x + g.w - 8.0) / TS).floor() as i32;
                for c in c0..=c1 {
                    if self.tile_at(c, ARENA_FLOOR - 1) == tile::DUNE {
                        stuck_cells.push((c, ARENA_FLOOR - 1));
                    }
                }
                if !stuck_cells.is_empty() {
                    g.state = 4;
                    g.state_timer = 0;
                    g.stun = if rage { SCORPION_STUN - 50 } else { SCORPION_STUN };
                    g.y = floor - g.h;
                    g.vy = -4.0;
                } else if g.state_timer >= 130 || (g.state_timer > 30 && (px - gx).abs() < 14.0) {
                    g.state = 3;
                    g.state_timer = 0;
                    g.y = floor - g.h;
                    g.vy = if rage { -10.0 } else { -9.0 };
                    g.vx = toward * 1.2;
                    burst = true;
                }
                if g.state_timer % 8 == 0 {
                    dig = true;
                }
            }
            3 => {
                // Sale de un salto
                g.vy = (g.vy + 0.5).min(10.0);
                g.y += g.vy;
                g.x = (g.x + g.vx).clamp(lo, hi);
                if g.vy > 0.0 && g.y + g.h >= floor {
                    g.y = floor - g.h;
                    g.vy = 0.0;
                    g.vx = 0.0;
                    g.state = 0;
                    g.state_timer = 0;
                    landed = true;
                }
            }
            4 => {
                // Atascado y aturdido, panza arriba
                if g.y + g.h < floor || g.vy < 0.0 {
                    g.vy = (g.vy + 0.5).min(10.0);
                    g.y = (g.y + g.vy).min(floor - g.h);
                    if g.y + g.h >= floor {
                        g.vy = 0.0;
                    }
                }
                g.stun -= 1;
                if g.stun <= 0 {
                    g.stun = 0;
                    g.state = 0;
                    g.state_timer = 0;
                    g.y = floor - g.h;
                }
            }
            _ => {
                // Camina hacia ti; en su furia lanza aguijones
                g.state = 0;
                g.stun = 0;
                g.y = floor - g.h;
                let sp = if rage { 1.8 } else { 1.3 };
                if (px - gx).abs() > 10.0 {
                    g.x = (g.x + toward * sp).clamp(lo, hi);
                    g.vx = toward;
                }
                if rage && g.state_timer % 80 == 40 {
                    let dx = px - gx;
                    stingers.push((gx - g.vx.signum() * g.w * 0.3, g.y, (dx / 50.0).clamp(-4.0, 4.0), -5.5));
                }
                let every = if rage { 110 } else { 140 };
                if g.state_timer >= every {
                    g.state = 1;
                    g.state_timer = 0;
                }
            }
        }
        self.guardian = Some(g.clone());
        let (cx, fy) = (g.x + g.w * 0.5, floor);
        if dig {
            self.fx(fxk::DUST, cx, fy, fxc::CREAM, 6);
        }
        if burst {
            self.fx(fxk::BURST, cx, fy, fxc::CREAM, 16);
            self.shake = self.shake.max(6.0);
            events.push(RealmEvent::Sfx("scorpion_burst"));
            if self.sand_hint_cool == 0 && self.scorpion_stucks == 0 {
                self.sand_hint_cool = 420;
                self.show_hint("It's under the sand! Pour sand (Y) on the mound to get it stuck", 240);
            }
        }
        if landed {
            self.fx(fxk::DUST, cx, fy, fxc::CREAM, 12);
            events.push(RealmEvent::Sfx("slam"));
        }
        if !stuck_cells.is_empty() {
            for (c, r) in stuck_cells {
                self.set_tile(c, r, tile::AIR);
            }
            self.scorpion_stucks += 1;
            self.shake = self.shake.max(7.0);
            self.fx(fxk::BURST, cx, fy, fxc::GOLD, 18);
            self.text(cx, g.y - 16.0, "STUCK!", fxc::YELLOW);
            events.push(RealmEvent::Sfx("scorpion_stuck"));
            self.show_hint("It got stuck! Stomp it or hit it with the shovel (X) before it gets loose", 220);
        }
        if !stingers.is_empty() {
            events.push(RealmEvent::Sfx("scorpion_burst"));
        }
        for (x, y, vx, vy) in stingers {
            let id = self.next_id;
            self.next_id += 1;
            self.projectiles.push(Projectile {
                id,
                kind: ProjectileKind::Stinger,
                x,
                y,
                vx,
                vy,
                color: paint::NONE,
                life: 180,
                max_life: 180,
                player_owned: false,
                radius: 6.0,
            });
        }
    }

    pub(super) fn update_dunes(&mut self, events: &mut Vec<RealmEvent>, jump_pressed: bool) {
        if self.realm != RealmId::Dunes {
            return;
        }
        if self.dig_cool > 0 {
            self.dig_cool -= 1;
        }
        if self.pour_cool > 0 {
            self.pour_cool -= 1;
        }
        if self.sand_hint_cool > 0 {
            self.sand_hint_cool -= 1;
        }
        self.update_quicksand(events, jump_pressed);
        self.update_sand(events);
        self.update_scorpion(events);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gen::build_realm_world;

    pub const DUNES_LEVEL: usize = 14;

    fn idle(w: &mut RealmWorld, n: usize) {
        for _ in 0..n {
            w.step(RealmInput::default(), 760.0, 360.0);
        }
    }

    fn hold(w: &mut RealmWorld, input: RealmInput, n: usize) {
        for _ in 0..n {
            w.step(input, 760.0, 360.0);
        }
    }

    /// Pone al jugador con el centro en la columna `c` y los pies en la fila `foot`
    fn put(w: &mut RealmWorld, c: f32, foot: i32) {
        w.player.x = c * TS - w.player.w * 0.5;
        w.player.y = foot as f32 * TS - w.player.h;
        w.player.vx = 0.0;
        w.player.vy = 0.0;
        w.player.on_ground = true;
        w.camera_x = w.player.x - 380.0;
        w.camera_y = w.player.y - 180.0;
    }

    fn dunes() -> RealmWorld {
        let mut w = build_realm_world(DUNES_LEVEL);
        idle(&mut w, 5);
        w
    }

    fn no_enemies(w: &mut RealmWorld) {
        for e in w.enemies.iter_mut() {
            e.alive = false;
            e.respawn_timer = 1_000_000;
        }
    }

    fn dig(w: &mut RealmWorld, up: bool, down: bool) {
        let mut ev = Vec::new();
        w.dig_cool = 0;
        w.dig_tool(&mut ev, RealmInput { up, down, ..Default::default() });
    }

    fn pour(w: &mut RealmWorld, down: bool) {
        let mut ev = Vec::new();
        w.pour_cool = 0;
        w.pour_tool(&mut ev, RealmInput { down, ..Default::default() });
    }

    fn first(w: &RealmWorld, k: EnemyKind) -> usize {
        w.enemies.iter().position(|e| e.kind == k && !e.arena).unwrap()
    }

    fn dune_count(w: &RealmWorld) -> usize {
        w.tiles.iter().filter(|&&t| t == tile::DUNE).count()
    }

    #[test]
    fn the_map_has_its_pieces() {
        let w = build_realm_world(DUNES_LEVEL);
        assert_eq!(w.realm, RealmId::Dunes);
        assert_eq!((w.cols, w.play_rows()), (360, 100));
        assert!(w.shrines.len() >= 6);
        assert_eq!(w.fragments_needed, 6);
        assert!(w.chests.len() >= 8);
        assert!(w.secrets.len() >= 3);
        assert_eq!(w.trials.len(), 2);
        assert_eq!(w.brawls.len(), 1);
        assert!(w.fishing_spots.len() >= 2);
        let count = |t: u8| w.tiles.iter().filter(|&&x| x == t).count();
        assert!(count(tile::DUNE) > 100 && count(tile::QUICKSAND) >= 10 && count(tile::SANDSTONE) > 40);
        let kinds = |k: EnemyKind| w.enemies.iter().filter(|e| e.kind == k && !e.arena).count();
        assert!(kinds(EnemyKind::SandFish) >= 4 && kinds(EnemyKind::RollerBeetle) >= 4 && kinds(EnemyKind::Vulture) >= 4);
        let g = w.guardian.as_ref().unwrap();
        assert_eq!(g.kind, GuardianKind::HourglassScorpion);
        // Al generar, ninguna arena suelta queda flotando
        for r in 1..w.rows as i32 - 2 {
            for c in 1..w.cols as i32 - 1 {
                if w.tile_at(c, r) == tile::DUNE {
                    assert_ne!(w.tile_at(c, r + 1), tile::AIR, "sand floating at ({}, {})", c, r);
                }
            }
        }
        // Los peces de arena empiezan nadando dentro de la arena
        for e in w.enemies.iter().filter(|e| e.kind == EnemyKind::SandFish && !e.arena) {
            let c = ((e.x + e.w * 0.5) / TS).floor() as i32;
            let r = ((e.y - 6.0) / TS).floor() as i32;
            assert_eq!(w.tile_at(c, r), tile::DUNE, "fish at ({}, {})", c, r);
        }
    }

    #[test]
    fn the_shovel_digs_loose_sand_and_carries_five() {
        let mut w = dunes();
        no_enemies(&mut w);
        put(&mut w, 38.5, 80);
        w.player.facing = 1.0;
        for n in 1..=SAND_MAX {
            w.set_tile(39, 79, tile::DUNE);
            dig(&mut w, false, false);
            assert_eq!(w.tile_at(39, 79), tile::AIR);
            assert_eq!(w.sand_carry, n);
        }
        w.set_tile(39, 79, tile::DUNE);
        dig(&mut w, false, false);
        assert_eq!(w.tile_at(39, 79), tile::DUNE, "with a full sack it doesn't dig");
        assert_eq!(w.sand_carry, SAND_MAX);
        assert_eq!(w.sand_dug, SAND_MAX);
        // La arena firme y la arenisca no se cavan
        w.sand_carry = 0;
        for t in [tile::SAND, tile::SANDSTONE] {
            w.set_tile(39, 79, t);
            dig(&mut w, false, false);
            assert_eq!(w.tile_at(39, 79), t);
            assert_eq!(w.sand_carry, 0);
        }
        // Hacia arriba y bajo los pies
        w.set_tile(39, 79, tile::AIR);
        w.set_tile(38, 77, tile::DUNE);
        dig(&mut w, true, false);
        assert_eq!(w.tile_at(38, 77), tile::AIR, "▲ digs the ceiling");
        w.set_tile(38, 80, tile::DUNE);
        dig(&mut w, false, true);
        assert_eq!(w.tile_at(38, 80), tile::AIR, "▼ digs under your feet");
        assert_eq!(w.sand_carry, 2);
    }

    #[test]
    fn pouring_piles_sand_in_front_and_fills_holes() {
        let mut w = dunes();
        no_enemies(&mut w);
        put(&mut w, 38.5, 80);
        w.player.facing = 1.0;
        w.sand_carry = 0;
        pour(&mut w, false);
        assert_eq!(w.tile_at(39, 79), tile::AIR, "without sand it doesn't pour");
        w.sand_carry = 3;
        pour(&mut w, false);
        assert_eq!(w.tile_at(39, 79), tile::DUNE);
        pour(&mut w, false);
        assert_eq!(w.tile_at(39, 78), tile::DUNE, "it piles up on top");
        w.set_tile(39, 79, tile::AIR);
        w.set_tile(39, 78, tile::AIR);
        w.set_tile(39, 80, tile::AIR);
        pour(&mut w, true);
        assert_eq!(w.tile_at(39, 80), tile::DUNE, "▼ fills the gap");
        assert_eq!((w.sand_carry, w.sand_poured), (0, 3));
        // Nunca encima del jugador
        w.sand_carry = 5;
        w.player.facing = -1.0;
        for _ in 0..5 {
            pour(&mut w, false);
        }
        assert!(!w.player_in_cell(38, 79) || w.tile_at(38, 79) != tile::DUNE);
    }

    #[test]
    fn loose_sand_falls_and_slides_into_a_slope() {
        let mut w = dunes();
        no_enemies(&mut w);
        put(&mut w, 36.5, 80);
        for c in 43..=47 {
            for r in 70..80 {
                w.set_tile(c, r, tile::AIR);
            }
        }
        w.set_tile(45, 72, tile::DUNE);
        idle(&mut w, 40);
        assert_eq!(w.tile_at(45, 72), tile::AIR);
        assert_eq!(w.tile_at(45, 79), tile::DUNE, "falls to the ground");
        w.set_tile(45, 75, tile::DUNE);
        idle(&mut w, 40);
        assert_eq!(w.tile_at(45, 78), tile::AIR, "doesn't stay as a tower: it slides");
        let row: usize = (44..=46).filter(|&c| w.tile_at(c, 79) == tile::DUNE).count();
        assert_eq!(row, 2);
    }

    #[test]
    fn sand_fills_quicksand() {
        let mut w = dunes();
        no_enemies(&mut w);
        let (c, r) = (0..w.cols as i32)
            .flat_map(|c| (0..w.rows as i32).map(move |r| (c, r)))
            .find(|&(c, r)| w.tile_at(c, r) == tile::QUICKSAND && w.tile_at(c, r - 1) == tile::AIR)
            .unwrap();
        put(&mut w, c as f32 - 8.5, 80);
        w.set_tile(c, r - 1, tile::DUNE);
        idle(&mut w, 30);
        assert_ne!(w.tile_at(c, r), tile::QUICKSAND, "the sand fills the quicksand");
        let mut depth = r;
        while w.tile_at(c, depth + 1) == tile::QUICKSAND || w.tile_at(c, depth + 1) == tile::AIR {
            depth += 1;
        }
        assert_eq!(w.tile_at(c, depth + 1), tile::DUNE, "and settles at the bottom");
    }

    fn quicksand_cell(w: &RealmWorld) -> (i32, i32) {
        (0..w.cols as i32)
            .flat_map(|c| (0..w.rows as i32).map(move |r| (c, r)))
            .find(|&(c, r)| {
                w.tile_at(c, r) == tile::QUICKSAND
                    && w.tile_at(c - 1, r) == tile::QUICKSAND
                    && w.tile_at(c + 1, r) == tile::QUICKSAND
                    && w.tile_at(c, r + 1) == tile::QUICKSAND
            })
            .unwrap()
    }

    #[test]
    fn quicksand_swallows_you_if_you_stay() {
        let mut w = dunes();
        no_enemies(&mut w);
        let (c, r) = quicksand_cell(&w);
        put(&mut w, c as f32 + 0.5, r + 1);
        w.player.invuln = 0;
        w.player.last_safe_x = (c - 8) as f32 * TS;
        w.player.last_safe_y = r as f32 * TS - w.player.h;
        let hp0 = w.player.hp;
        idle(&mut w, QUICK_HOLD as usize + 30);
        assert!(w.player.hp < hp0, "it drowns you");
        assert!(w.pcx() < (c - 4) as f32 * TS, "and you're back on firm ground");
    }

    #[test]
    fn jumping_gets_you_out_of_quicksand() {
        let mut w = dunes();
        no_enemies(&mut w);
        let (c, r) = quicksand_cell(&w);
        put(&mut w, c as f32 + 0.5, r + 1);
        let hp0 = w.player.hp;
        let mut out = false;
        for i in 0..80 {
            let jump = i % 2 == 0;
            hold(&mut w, RealmInput { jump, left: true, ..Default::default() }, 1);
            if w.player.on_ground && w.quick_sink == 0 && w.tile_at((w.pcx() / TS).floor() as i32, ((w.player.y + w.player.h - 2.0) / TS).floor() as i32) != tile::QUICKSAND {
                out = true;
                break;
            }
        }
        assert!(out, "jumping gets you out");
        assert_eq!(w.player.hp, hp0);
    }

    #[test]
    fn pouring_sand_buries_critters() {
        let mut w = dunes();
        no_enemies(&mut w);
        put(&mut w, 38.5, 80);
        w.player.facing = 1.0;
        let i = first(&w, EnemyKind::RollerBeetle);
        {
            let e = &mut w.enemies[i];
            e.alive = true;
            e.golden = false;
            e.hp = 2;
            e.x = 39.5 * TS - e.w * 0.5;
            e.y = 80.0 * TS - e.h;
        }
        w.sand_carry = 1;
        pour(&mut w, false);
        assert!(!w.enemies[i].alive, "buried");
        assert_eq!(w.sand_buried, 1);
    }

    #[test]
    fn the_shovel_hits_critters() {
        for k in [EnemyKind::RollerBeetle, EnemyKind::Vulture] {
            let mut w = dunes();
            let i = first(&w, k);
            w.enemies[i].golden = false;
            let hp = w.enemies[i].hp;
            let (ex, ey) = (w.enemies[i].x + w.enemies[i].w * 0.5, w.enemies[i].y + w.enemies[i].h * 0.5);
            w.player.x = ex - 30.0 - w.player.w * 0.5;
            w.player.y = ey - w.player.h * 0.5;
            w.player.facing = 1.0;
            w.player.invuln = 9999;
            dig(&mut w, false, false);
            assert!(w.enemies[i].hp < hp || !w.enemies[i].alive, "{:?} hit", k);
        }
    }

    #[test]
    fn sand_fish_leap_out_and_dig_out() {
        let mut w = dunes();
        let f = first(&w, EnemyKind::SandFish);
        let e = w.enemies[f].clone();
        let ec = ((e.x + e.w * 0.5) / TS).floor() as i32;
        let surf = ((e.y - 6.0) / TS).floor() as i32;
        put(&mut w, ec as f32 - 2.5, surf);
        w.player.invuln = 99_999;
        let mut leapt = false;
        for _ in 0..240 {
            idle(&mut w, 1);
            if w.enemies[f].state == 1 {
                leapt = true;
                break;
            }
        }
        assert!(leapt, "the fish leaps");
        // Cavarle la arena encima lo saca de golpe
        let mut w = dunes();
        let f = first(&w, EnemyKind::SandFish);
        let e = w.enemies[f].clone();
        let ec = ((e.x + e.w * 0.5) / TS).floor() as i32;
        let er = ((e.y + e.h * 0.5) / TS).floor() as i32;
        put(&mut w, ec as f32 + 0.5, er);
        w.set_tile(ec, er, tile::DUNE);
        dig(&mut w, false, true);
        assert_eq!(w.enemies[f].state, 1, "you dig it out");
    }

    #[test]
    fn rollers_curl_up_and_charge() {
        let mut w = dunes();
        let i = first(&w, EnemyKind::RollerBeetle);
        let e = w.enemies[i].clone();
        put(&mut w, (e.x + e.w * 0.5) / TS - 4.0, ((e.y + e.h) / TS).round() as i32);
        w.player.invuln = 99_999;
        let mut rolled = false;
        for _ in 0..240 {
            idle(&mut w, 1);
            if w.enemies[i].state == 1 {
                rolled = true;
                break;
            }
        }
        assert!(rolled, "the beetle rolls");
    }

    #[test]
    fn vultures_drop_clumps_that_become_sand() {
        let mut w = dunes();
        let v = first(&w, EnemyKind::Vulture);
        for (j, e) in w.enemies.iter_mut().enumerate() {
            if j != v {
                e.alive = false;
                e.respawn_timer = 1_000_000;
            }
        }
        let e = w.enemies[v].clone();
        let c = ((e.x + e.w * 0.5) / TS).floor() as i32;
        let mut foot = ((e.y + e.h) / TS).ceil() as i32;
        while !w.solid_at(c, foot) {
            foot += 1;
        }
        put(&mut w, c as f32 + 0.5, foot);
        w.player.invuln = 99_999;
        let before = dune_count(&w);
        let mut dropped = false;
        for _ in 0..600 {
            idle(&mut w, 1);
            if w.projectiles.iter().any(|p| p.kind == ProjectileKind::SandClump) {
                dropped = true;
                break;
            }
        }
        assert!(dropped, "the vulture drops a clod");
        // Que caiga en el suelo y no en ti
        let px = w.player.x;
        w.player.x = px + 5.0 * TS;
        for _ in 0..200 {
            idle(&mut w, 1);
            if !w.projectiles.iter().any(|p| p.kind == ProjectileKind::SandClump) {
                break;
            }
        }
        idle(&mut w, 2);
        assert_eq!(dune_count(&w), before + 1, "the clod turns into sand");
    }

    fn wake_scorpion(w: &mut RealmWorld) {
        if let Some(g) = w.guardian.as_mut() {
            g.active = true;
            g.state = 0;
            g.state_timer = 0;
            g.x = g.home_x;
            g.y = g.home_y;
        }
    }

    #[test]
    fn the_scorpion_only_hurts_once_it_gets_stuck() {
        let mut w = dunes();
        no_enemies(&mut w);
        let g0 = w.guardian.clone().unwrap();
        let gc = (g0.home_x + g0.w * 0.5) / TS;
        put(&mut w, gc - 8.0, ARENA_FLOOR);
        w.player.invuln = 99_999;
        wake_scorpion(&mut w);
        idle(&mut w, 2);
        let mut ev = Vec::new();
        w.damage_guardian(&mut ev, 2, None);
        assert_eq!(w.guardian.as_ref().unwrap().hp, g0.hp, "without getting it stuck it doesn't hurt");
        // Espera a que se entierre y échale arena delante
        let mut stuck = false;
        for _ in 0..900 {
            let g = w.guardian.clone().unwrap();
            w.sand_carry = SAND_MAX;
            w.player.facing = if g.x + g.w * 0.5 > w.pcx() { 1.0 } else { -1.0 };
            if g.state == 2 {
                hold(&mut w, RealmInput { spin: true, ..Default::default() }, 1);
            } else {
                idle(&mut w, 1);
            }
            if w.guardian.as_ref().unwrap().stun > 0 {
                stuck = true;
                break;
            }
        }
        assert!(stuck, "gets stuck under the sand");
        assert_eq!(w.scorpion_stucks, 1);
        idle(&mut w, 40);
        let g = w.guardian.clone().unwrap();
        assert_eq!(g.state, 4);
        assert!(((g.y + g.h) / TS - ARENA_FLOOR as f32).abs() < 0.05, "stunned on the sand");
        // La pala le duele
        w.player.x = g.x - w.player.w - 6.0;
        w.player.y = ARENA_FLOOR as f32 * TS - w.player.h;
        w.player.facing = 1.0;
        dig(&mut w, false, false);
        assert!(w.guardian.as_ref().unwrap().hp < g0.hp, "the shovel hits it");
        idle(&mut w, SCORPION_STUN as usize + 20);
        let g = w.guardian.clone().unwrap();
        assert_eq!(g.stun, 0, "it gets loose");
    }

    #[test]
    fn the_scorpion_bursts_out_under_you() {
        let mut w = dunes();
        no_enemies(&mut w);
        let g0 = w.guardian.clone().unwrap();
        put(&mut w, (g0.home_x + g0.w * 0.5) / TS - 4.0, ARENA_FLOOR);
        wake_scorpion(&mut w);
        let hp0 = w.player.hp;
        let mut hurt = false;
        for _ in 0..900 {
            idle(&mut w, 1);
            if w.player.hp < hp0 {
                hurt = true;
                break;
            }
        }
        assert!(hurt, "the Scorpion strikes");
    }

    #[test]
    fn phase_two_throws_stingers_and_the_scorpion_can_be_beaten() {
        let mut w = dunes();
        no_enemies(&mut w);
        let g0 = w.guardian.clone().unwrap();
        let gc = (g0.home_x + g0.w * 0.5) / TS;
        put(&mut w, gc - 8.0, ARENA_FLOOR);
        w.player.invuln = 99_999;
        wake_scorpion(&mut w);
        if let Some(g) = w.guardian.as_mut() {
            g.phase = 2;
        }
        let mut stingers = false;
        for _ in 0..200 {
            idle(&mut w, 1);
            if w.projectiles.iter().any(|p| p.kind == ProjectileKind::Stinger) {
                stingers = true;
                break;
            }
        }
        assert!(stingers, "phase 2: stingers");
        let mut won = false;
        for _ in 0..15_000 {
            let g = w.guardian.clone().unwrap();
            if g.defeated {
                won = true;
                break;
            }
            w.sand_carry = SAND_MAX;
            w.player.hp = w.player.max_hp;
            if g.state == 4 && g.hurt_timer == 0 && g.vy == 0.0 {
                w.player.x = g.x + g.w * 0.5 - w.player.w * 0.5;
                w.player.y = g.y - w.player.h - 2.0;
                w.player.vy = 5.0;
                w.player.on_ground = false;
                idle(&mut w, 3);
                continue;
            }
            w.player.facing = if g.x + g.w * 0.5 > w.pcx() { 1.0 } else { -1.0 };
            if g.state == 2 {
                hold(&mut w, RealmInput { spin: true, ..Default::default() }, 1);
            } else {
                idle(&mut w, 1);
            }
        }
        assert!(won, "the Hourglass Scorpion can be beaten");
        assert!(w.portal_open);
    }

    #[test]
    fn travel_save_and_old_saves() {
        let mut w = dunes();
        w.sand_carry = 4;
        w.sand_dug = 11;
        w.sand_poured = 7;
        w.sand_buried = 3;
        w.scorpion_stucks = 2;
        let s = w.to_save_string();
        let mut w2 = build_realm_world(DUNES_LEVEL);
        assert!(w2.apply_save(&s));
        assert_eq!(
            (w2.sand_carry, w2.sand_dug, w2.sand_poured, w2.sand_buried, w2.scorpion_stucks),
            (4, 11, 7, 3, 2)
        );
        let old: String = s.split('\n').filter(|l| !l.starts_with("dun=")).collect::<Vec<_>>().join("\n");
        let mut w3 = build_realm_world(DUNES_LEVEL);
        assert!(w3.apply_save(&old));
        assert_eq!(w3.sand_carry, 0);
    }
}
