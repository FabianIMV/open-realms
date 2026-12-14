// ============================================================================
// R-14 TALLER DE PAPEL: todo se recorta y se pega.
//  - X: TIJERAS. Recortan la primera hoja de papel que tengas delante (hasta 3
//    casillas; con ▲ hacia arriba, con ▼ bajo tus pies) y te la llevas: puedes
//    cargar hasta 3. También cortan a los origamis y a la Grulla Monarca
//    cuando está arrugada en el suelo.
//  - Y: PEGAMENTO. Pega una hoja de las que llevas donde apuntas: delante de
//    ti (un muro), con ▼ en el suelo, en el hueco de delante (un puente), con
//    ▼ en el aire, bajo tus pies (un escalón) y con ▲, sobre tu cabeza.
//  - Los pliegues aguantan un momento: si te quedas parado encima se doblan y
//    caes. Al rato se vuelven a estirar.
//  - Las resmas (hojas marcadas en el suelo de algunas salas) se reponen solas.
//  - La Grulla Monarca barre la arena en vuelo rasante: si en su camino hay
//    una hoja pegada, choca, se arruga y cae. Ahí se la pisa o se la recorta.
// ============================================================================

use crate::types::*;

use super::RealmEvent;

/// Papeles que puedes llevar a la vez
pub const PAPER_MAX: i32 = 3;
/// Alcance de las tijeras (casillas)
pub const SNIP_REACH: i32 = 3;
pub const SNIP_COOL: i32 = 12;
pub const PASTE_COOL: i32 = 10;
/// Fotogramas parado sobre un pliegue antes de que se doble, y cuánto tarda en
/// volver a estirarse
pub const FOLD_HOLD: i32 = 30;
pub const FOLD_BACK: i32 = 150;
/// Cada cuánto se reponen las resmas
pub const REFILL_EVERY: i32 = 240;
/// Arena de la Grulla Monarca: suelo, columnas interiores y fila (centro) de
/// su vuelo de patrulla (baja, para que la cámara la muestre bajo el HUD)
pub const ARENA_FLOOR: i32 = 80;
pub const ARENA_ROOF: i32 = 66;
pub const ARENA_L: i32 = 297;
pub const ARENA_R: i32 = 347;
pub const MONARCH_ROW: f32 = 74.6;
pub const MONARCH_SWAY: f32 = 520.0;
pub const MONARCH_STUN: i32 = 220;

/// ¿Es un origami (las tijeras los cortan de un tajo)?
pub fn is_origami(kind: EnemyKind) -> bool {
    matches!(kind, EnemyKind::PaperCrane | EnemyKind::PaperFrog | EnemyKind::PaperPlane)
}

impl RealmWorld {
    /// Columna justo delante del jugador (la primera que no ocupa)
    fn front_col(&self) -> i32 {
        let p = &self.player;
        if p.facing >= 0.0 {
            ((p.x + p.w - 1.0) / TS).floor() as i32 + 1
        } else {
            (p.x / TS).floor() as i32 - 1
        }
    }

    /// Fila donde está el cuerpo del jugador (la de sus pies, por dentro)
    fn body_row(&self) -> i32 {
        let p = &self.player;
        ((p.y + p.h - 1.0) / TS).floor() as i32
    }

    /// Casillas que miran las tijeras, en orden (paran en la primera sólida)
    fn snip_ray(&self, input: RealmInput) -> Vec<(i32, i32)> {
        let p = &self.player;
        let cc = (self.pcx() / TS).floor() as i32;
        let body = self.body_row();
        let top = (p.y / TS).floor() as i32;
        if input.up {
            (1..=SNIP_REACH).map(|k| (cc, top - k)).collect()
        } else if input.down {
            vec![(cc, body + 1)]
        } else {
            let f = self.front_col();
            let d = if p.facing >= 0.0 { 1 } else { -1 };
            let mut v: Vec<(i32, i32)> = (0..SNIP_REACH).map(|k| (f + d * k, body)).collect();
            // Si el cuerpo ocupa dos filas, también mira a la altura de la cabeza
            if top < body {
                v.extend((0..SNIP_REACH).map(|k| (f + d * k, top)));
            }
            v
        }
    }

    /// X: las tijeras
    pub(super) fn snip_tool(&mut self, events: &mut Vec<RealmEvent>, input: RealmInput) {
        if self.snip_cool > 0 {
            return;
        }
        self.snip_cool = SNIP_COOL;
        let dir = if self.player.facing >= 0.0 { 1.0 } else { -1.0 };
        let (px, py) = (self.pcx(), self.pcy());
        let (hx0, hx1, hy0, hy1) = if input.up {
            (px - 22.0, px + 22.0, py - 70.0, py)
        } else if input.down {
            (px - 22.0, px + 22.0, py, py + 40.0)
        } else if dir > 0.0 {
            (px, px + 52.0, py - 24.0, py + 20.0)
        } else {
            (px - 52.0, px, py - 24.0, py + 20.0)
        };
        let fx_x = if input.up || input.down { px } else { px + dir * 30.0 };
        let fx_y = if input.up {
            py - 36.0
        } else if input.down {
            py + 20.0
        } else {
            py
        };
        events.push(RealmEvent::Sfx("paper_snip"));
        // 1) Un origami (o cualquier enemigo) al alcance
        let hit = (0..self.enemies.len()).find(|&i| {
            let e = &self.enemies[i];
            e.alive
                && !self.enemy_dormant(i)
                && e.x < hx1
                && e.x + e.w > hx0
                && e.y < hy1
                && e.y + e.h > hy0
        });
        if let Some(idx) = hit {
            let origami = is_origami(self.enemies[idx].kind);
            self.damage_enemy(events, idx, if origami { 2 } else { 1 }, dir);
            let e = &self.enemies[idx];
            let (x, y) = (e.x + e.w * 0.5, e.y + e.h * 0.5);
            if origami && !e.alive {
                self.origami_cut += 1;
                self.text(x, y - 18.0, "SNIPPED!", fxc::WHITE);
            }
            self.fx(fxk::DEBRIS, x, y, fxc::CREAM, 8);
            return;
        }
        // 2) La Grulla Monarca, arrugada en el suelo
        let on_boss = self.guardian.as_ref().is_some_and(|g| {
            g.kind == GuardianKind::PaperMonarch
                && g.active
                && !g.defeated
                && g.x < hx1 + 8.0
                && g.x + g.w > hx0 - 8.0
                && g.y < hy1 + 8.0
                && g.y + g.h > hy0 - 8.0
        });
        if on_boss {
            self.fx(fxk::DEBRIS, fx_x, fx_y, fxc::CREAM, 10);
            self.damage_guardian(events, 2, None);
            return;
        }
        // 3) La primera casilla del rayo que no sea aire
        let ray = self.snip_ray(input);
        let target = ray.into_iter().find(|&(c, r)| is_solid(self.tile_at(c, r)));
        let Some((c, r)) = target else {
            self.fx(fxk::SPARKLE, fx_x, fx_y, fxc::WHITE, 3);
            return;
        };
        let t = self.tile_at(c, r);
        let (x, y) = (c as f32 * TS + 16.0, r as f32 * TS + 16.0);
        if t != tile::PAPER {
            self.fx(fxk::SPARKLE, x, y, fxc::WHITE, 3);
            if self.paper_hint_cool == 0 {
                self.paper_hint_cool = 300;
                let msg = if t == tile::CARDBOARD {
                    "Cardboard is too thick: the scissors only cut paper"
                } else {
                    "The scissors only cut paper (the white sheets with lines)"
                };
                self.show_hint(msg, 200);
            }
            return;
        }
        if self.paper_carry >= PAPER_MAX {
            self.text(x, y - 16.0, "CARRYING 3 SHEETS!", fxc::ORANGE);
            events.push(RealmEvent::Sfx("goal_locked"));
            if self.paper_hint_cool == 0 {
                self.paper_hint_cool = 300;
                self.show_hint("You already carry 3 sheets: glue one with Y before cutting another", 220);
            }
            return;
        }
        self.set_tile(c, r, tile::AIR);
        self.paper_carry += 1;
        self.papers_cut += 1;
        self.fx(fxk::DEBRIS, x, y, fxc::WHITE, 10);
        self.text(x, y - 16.0, &format!("SHEET {}/{}", self.paper_carry, PAPER_MAX), fxc::WHITE);
        if self.papers_cut == 1 {
            self.show_hint("A sheet of paper! Press Y to glue it where you aim (▲ ▼ or ahead)", 260);
        }
    }

    /// Casillas donde Y pega la hoja, en orden de preferencia
    fn paste_targets(&self, input: RealmInput) -> Vec<(i32, i32)> {
        let p = &self.player;
        let cc = (self.pcx() / TS).floor() as i32;
        let body = self.body_row();
        let top = (p.y / TS).floor() as i32;
        let f = self.front_col();
        if input.up {
            vec![(cc, top - 1)]
        } else if input.down {
            if p.on_ground {
                vec![(f, body + 1), (f, body + 2)]
            } else {
                vec![(cc, body + 1)]
            }
        } else if top < body {
            vec![(f, body), (f, top)]
        } else {
            vec![(f, body)]
        }
    }

    fn paper_overlaps_player(&self, c: i32, r: i32) -> bool {
        let p = &self.player;
        let (bx, by) = (c as f32 * TS, r as f32 * TS);
        p.x + p.w > bx + 1.0 && p.x < bx + TS - 1.0 && p.y + p.h > by + 1.0 && p.y < by + TS - 1.0
    }

    fn cell_has_actor(&self, c: i32, r: i32) -> bool {
        let (bx, by) = (c as f32 * TS, r as f32 * TS);
        let over = |x: f32, y: f32, w: f32, h: f32| x + w > bx + 2.0 && x < bx + TS - 2.0 && y + h > by + 2.0 && y < by + TS - 2.0;
        self.enemies.iter().any(|e| e.alive && over(e.x, e.y, e.w, e.h))
            || self
                .guardian
                .as_ref()
                .is_some_and(|g| g.active && !g.defeated && over(g.x, g.y, g.w, g.h))
    }

    /// Y: el pegamento
    pub(super) fn paste_tool(&mut self, events: &mut Vec<RealmEvent>, input: RealmInput) {
        if self.paste_cool > 0 {
            return;
        }
        self.paste_cool = PASTE_COOL;
        if self.paper_carry <= 0 {
            let (x, y) = (self.pcx(), self.pcy());
            self.text(x, y - 30.0, "NO PAPER", fxc::ORANGE);
            events.push(RealmEvent::Sfx("goal_locked"));
            if self.paper_hint_cool == 0 {
                self.paper_hint_cool = 300;
                self.show_hint("You have no paper: cut a sheet with the scissors (X)", 220);
            }
            return;
        }
        let free = |t: u8| t == tile::AIR || is_water(t) || is_hazard_sea(t);
        let mut placed: Option<(i32, i32)> = None;
        for (c, r) in self.paste_targets(input) {
            if !free(self.tile_at(c, r)) || self.cell_has_actor(c, r) {
                continue;
            }
            if self.paper_overlaps_player(c, r) {
                // En el aire, si apenas te hundiste en la casilla, te sube encima
                let sink = self.player.y + self.player.h - r as f32 * TS;
                if input.down && !self.player.on_ground && sink > 0.0 && sink < 14.0 {
                    self.player.y = r as f32 * TS - self.player.h;
                } else {
                    continue;
                }
            }
            placed = Some((c, r));
            break;
        }
        let Some((c, r)) = placed else {
            let (x, y) = (self.pcx(), self.pcy());
            self.text(x, y - 30.0, "IT DOESN'T FIT!", fxc::ORANGE);
            events.push(RealmEvent::Sfx("goal_locked"));
            return;
        };
        self.set_tile(c, r, tile::PAPER);
        if input.down && !self.player.on_ground && self.player.vy > 0.0 {
            self.player.vy = 0.0;
        }
        self.paper_carry -= 1;
        self.papers_pasted += 1;
        let (x, y) = (c as f32 * TS + 16.0, r as f32 * TS + 16.0);
        self.fx(fxk::DUST, x, y, fxc::WHITE, 8);
        self.fx(fxk::SPARKLE, x, y, fxc::CREAM, 4);
        events.extend([RealmEvent::Sfx("paper_paste"), RealmEvent::Haptic("light")]);
    }

    /// Los pliegues se doblan si te quedas parado encima
    fn update_folds(&mut self, events: &mut Vec<RealmEvent>) {
        let mut on_fold: Option<(i32, i32)> = None;
        if self.player.on_ground {
            let p = &self.player;
            let l0 = ((p.x + 2.0) / TS).floor() as i32;
            let r0 = ((p.x + p.w - 2.0) / TS).floor() as i32;
            let row = ((p.y + p.h + 2.0) / TS).floor() as i32;
            on_fold = (l0..=r0).map(|c| (c, row)).find(|&(c, r)| self.tile_at(c, r) == tile::FOLD);
        }
        if let Some((c, r)) = on_fold {
            self.fold_press += 1;
            if self.fold_press == 8 || self.fold_press == 20 {
                let (x, y) = (self.pcx(), r as f32 * TS);
                self.fx(fxk::DUST, x, y, fxc::CREAM, 4);
                events.push(RealmEvent::Sfx("paper_creak"));
            }
            if self.fold_press >= FOLD_HOLD {
                self.fold_press = 0;
                // Se dobla todo el pliegue (la tira seguida de casillas)
                let mut c0 = c;
                while c - c0 < 12 && self.tile_at(c0 - 1, r) == tile::FOLD {
                    c0 -= 1;
                }
                let mut c1 = c;
                while c1 - c < 12 && self.tile_at(c1 + 1, r) == tile::FOLD {
                    c1 += 1;
                }
                for cc in c0..=c1 {
                    self.set_tile(cc, r, tile::FOLD_BENT);
                    self.bent_folds.push((cc, r, FOLD_BACK));
                    let (x, y) = (cc as f32 * TS + 16.0, r as f32 * TS + 8.0);
                    self.fx(fxk::DUST, x, y, fxc::CREAM, 3);
                }
                self.player.on_ground = false;
                events.extend([RealmEvent::Sfx("paper_fold"), RealmEvent::Haptic("medium")]);
            }
        } else {
            self.fold_press = 0;
        }
        // Se vuelven a estirar (esperan si hay alguien en medio)
        let mut bent = std::mem::take(&mut self.bent_folds);
        for b in bent.iter_mut() {
            b.2 -= 1;
            if b.2 <= 0 {
                if self.paper_overlaps_player(b.0, b.1) || self.cell_has_actor(b.0, b.1) {
                    b.2 = 10;
                } else if self.tile_at(b.0, b.1) == tile::FOLD_BENT {
                    self.set_tile(b.0, b.1, tile::FOLD);
                    let (x, y) = (b.0 as f32 * TS + 16.0, b.1 as f32 * TS + 8.0);
                    self.fx(fxk::SPARKLE, x, y, fxc::CREAM, 2);
                }
            }
        }
        bent.retain(|b| b.2 > 0);
        self.bent_folds = bent;
    }

    /// Las resmas se reponen solas
    fn update_refills(&mut self, events: &mut Vec<RealmEvent>) {
        if self.frame % REFILL_EVERY as u64 != 0 || self.paper_refill.is_empty() {
            return;
        }
        let mut any = false;
        for i in 0..self.paper_refill.len() {
            let (c, r) = self.paper_refill[i];
            if self.tile_at(c, r) == tile::AIR && !self.paper_overlaps_player(c, r) && !self.cell_has_actor(c, r) {
                self.set_tile(c, r, tile::PAPER);
                let (x, y) = (c as f32 * TS + 16.0, r as f32 * TS + 16.0);
                self.fx(fxk::SPARKLE, x, y, fxc::WHITE, 4);
                any = true;
            }
        }
        let near = self
            .paper_refill
            .iter()
            .any(|&(c, r)| (c as f32 * TS - self.pcx()).abs() < 400.0 && (r as f32 * TS - self.pcy()).abs() < 300.0);
        if any && near {
            events.push(RealmEvent::Sfx("paper_paste"));
        }
    }

    /// Grulla de Papel: flota sobre su casa y, si pasas por debajo, se lanza en
    /// picada; luego vuelve
    pub(super) fn crane_step(&mut self, idx: usize, dx: f32, dy: f32) {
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
                let step = 1.6_f32.min(d);
                e.x += hx / d * step;
                e.y += hy / d * step;
                if hx.abs() > 2.0 {
                    e.dir = hx.signum();
                }
                if d < 4.0 {
                    e.state = 0;
                    e.timer = 110;
                }
            }
            _ => {
                if e.timer > 0 {
                    e.timer -= 1;
                }
                let tx = e.home_x + (t * 0.025).sin() * 48.0;
                let ty = e.home_y + (t * 0.06).sin() * 10.0;
                if (tx - e.x).abs() > 1.0 {
                    e.dir = if tx > e.x { 1.0 } else { -1.0 };
                }
                e.x += (tx - e.x) * 0.05;
                e.y += (ty - e.y) * 0.05;
                if e.timer == 0 && dx.abs() < 140.0 && dy > 30.0 && dy < 230.0 {
                    let d = dx.hypot(dy).max(1.0);
                    e.vx = dx / d * 3.6;
                    e.vy = dy / d * 3.6;
                    e.dir = dx.signum();
                    e.state = 1;
                    e.timer = ((d / 3.6) as i32 + 10).min(70);
                }
            }
        }
    }

    /// Avión de Papel: planea de lado a lado y acelera si te tiene delante
    pub(super) fn plane_step(&mut self, idx: usize, dx: f32, dy: f32) {
        let (x, y, w, h, dir) = {
            let e = &self.enemies[idx];
            (e.x, e.y, e.w, e.h, e.dir)
        };
        let ahead = (dx > 0.0) == (dir > 0.0) && dx.abs() < 230.0 && dy.abs() < 48.0;
        let speed = if ahead { 3.2 } else { 1.5 };
        let nx = x + dir * speed;
        let edge = ((nx + if dir > 0.0 { w } else { 0.0 }) / TS).floor() as i32;
        let wall = self.solid_at(edge, ((y + h * 0.5) / TS).floor() as i32);
        let e = &mut self.enemies[idx];
        e.state = ahead as u8;
        if e.hurt_timer > 0 {
            e.x += e.vx * 0.5;
            e.vx *= 0.9;
            return;
        }
        let far = (nx - e.home_x).abs() > 150.0 && (nx - e.home_x).signum() == dir;
        if wall || far {
            e.dir = -dir;
        } else {
            e.x = nx;
        }
        let t = e.tick as f32;
        e.y = e.home_y + (t * 0.05).sin() * 10.0;
    }

    /// Choque de la Grulla Monarca contra una hoja pegada
    fn monarch_crash(&mut self, events: &mut Vec<RealmEvent>, c: i32, r: i32) {
        self.set_tile(c, r, tile::AIR);
        self.monarch_crashes += 1;
        let (x, y) = (c as f32 * TS + 16.0, r as f32 * TS + 16.0);
        self.shake = self.shake.max(8.0);
        self.fx(fxk::DEBRIS, x, y, fxc::WHITE, 16);
        self.fx(fxk::BURST, x, y, fxc::CREAM, 12);
        self.text(x, y - 30.0, "CRUMPLED!", fxc::YELLOW);
        self.show_hint("It crashed into your paper! Stomp it or snip it (X) before it smooths out", 220);
        events.extend([RealmEvent::Sfx("monarch_crash"), RealmEvent::Haptic("heavy")]);
    }

    /// Vuelo de la Grulla Monarca: patrulla en lo alto, toma vuelo y barre la
    /// arena a ras del suelo. En la fase 2 es más rápida y suelta dardos.
    fn update_monarch(&mut self, events: &mut Vec<RealmEvent>) {
        let (px, py) = (self.pcx(), self.pcy());
        let Some(g) = self.guardian.as_ref() else {
            return;
        };
        if g.kind != GuardianKind::PaperMonarch || !g.active || g.defeated {
            return;
        }
        let mut g = g.clone();
        let floor = ARENA_FLOOR as f32 * TS;
        let lo = ARENA_L as f32 * TS + 4.0;
        let hi = ARENA_R as f32 * TS - g.w - 4.0;
        let low_y = floor - g.h - 2.0;
        let gx = g.x + g.w * 0.5;
        let gy = g.y + g.h * 0.5;
        let t = self.frame as f32;
        let rage = if g.phase == 2 { 1.3 } else { 1.0 };
        let tx = (g.home_x + (t * 0.012 * rage).sin() * MONARCH_SWAY).clamp(lo, hi);
        let ty = MONARCH_ROW * TS - g.h * 0.5 + (t * 0.03).sin() * 14.0;
        let mut darts: Vec<(f32, f32, f32, f32)> = Vec::new();
        let mut crash: Option<(i32, i32)> = None;
        let mut landed: Option<(f32, f32)> = None;
        let mut swoosh = false;
        match g.state {
            1 => {
                // Toma vuelo: se sacuda en el aire antes de lanzarse
                g.y += (ty - g.y) * 0.08;
                g.x += (t * 0.9).sin() * 1.5;
                if g.state_timer == 1 {
                    g.vx = if px >= gx { 1.0 } else { -1.0 };
                }
                if g.state_timer >= 40 {
                    g.state = 2;
                    g.state_timer = 0;
                    swoosh = true;
                }
            }
            2 => {
                // Vuelo rasante: baja en diagonal y barre a ras del suelo
                let dir = if g.vx >= 0.0 { 1.0 } else { -1.0 };
                let sp = 5.4 * rage;
                let descending = g.y < low_y;
                let step_x = if descending { sp * 0.6 } else { sp };
                if descending {
                    g.y = (g.y + 4.2).min(low_y);
                }
                let lead = if dir > 0.0 { g.x + g.w + step_x } else { g.x - step_x };
                let c = (lead / TS).floor() as i32;
                let r0 = ((g.y + 4.0) / TS).floor() as i32;
                let r1 = ((g.y + g.h - 4.0) / TS).floor() as i32;
                let paper = (r0..=r1).find(|&r| self.tile_at(c, r) == tile::PAPER);
                let wall = (r0..=r1).any(|r| is_solid(self.tile_at(c, r)));
                if let Some(r) = paper {
                    crash = Some((c, r));
                    g.state = 4;
                    g.state_timer = 0;
                    g.stun = if g.phase == 2 { MONARCH_STUN - 50 } else { MONARCH_STUN };
                    g.vy = -3.0;
                    g.vx = -dir * 1.5;
                } else if wall || lead < lo || lead > hi + g.w {
                    g.state = 3;
                    g.state_timer = 0;
                } else {
                    g.x += dir * step_x;
                }
                g.x = g.x.clamp(lo, hi);
            }
            3 => {
                // Vuelve a su patrulla
                g.x += (tx - g.x) * 0.06;
                g.y += (ty - g.y) * 0.06;
                if g.state_timer > 50 {
                    g.state = 0;
                    g.state_timer = 0;
                }
            }
            4 => {
                // Arrugada: rebota hacia atrás y cae al suelo
                g.vy = (g.vy + 0.55).min(10.0);
                g.y += g.vy;
                g.x = (g.x + g.vx).clamp(lo, hi);
                g.vx *= 0.94;
                if g.y + g.h >= floor {
                    g.y = floor - g.h;
                    g.vy = 0.0;
                    g.vx = 0.0;
                    g.state = 5;
                    landed = Some((g.x + g.w * 0.5, floor));
                }
                g.stun = (g.stun - 1).max(1);
            }
            5 => {
                g.stun -= 1;
                if g.stun <= 0 {
                    g.stun = 0;
                    g.state = 3;
                    g.state_timer = 0;
                }
            }
            _ => {
                g.state = 0;
                g.stun = 0;
                g.x += (tx - g.x) * 0.04;
                g.y += (ty - g.y) * 0.05;
                g.vx = (tx - g.x).signum();
                if g.phase == 2 && g.state_timer % 70 == 35 {
                    let (dx, dy) = (px - gx, py - gy);
                    let d = dx.hypot(dy).max(1.0);
                    darts.push((gx, gy + g.h * 0.3, dx / d * 3.4, dy / d * 3.4));
                }
                let every = if g.phase == 2 { 120 } else { 170 };
                if g.state_timer >= every {
                    g.state = 1;
                    g.state_timer = 0;
                }
            }
        }
        self.guardian = Some(g);
        if swoosh {
            events.push(RealmEvent::Sfx("monarch_swoop"));
            if self.paper_hint_cool == 0 && self.monarch_crashes == 0 {
                self.paper_hint_cool = 400;
                self.show_hint("Low swoop! Glue a sheet (Y) in front of you so it crashes, or jump", 240);
            }
        }
        if let Some((c, r)) = crash {
            self.monarch_crash(events, c, r);
        }
        if let Some((x, y)) = landed {
            self.fx(fxk::DUST, x, y, fxc::CREAM, 14);
            events.push(RealmEvent::Sfx("slam"));
        }
        if !darts.is_empty() {
            events.push(RealmEvent::Sfx("paper_dart"));
        }
        for (x, y, vx, vy) in darts {
            let id = self.next_id;
            self.next_id += 1;
            self.projectiles.push(Projectile {
                id,
                kind: ProjectileKind::PaperDart,
                x,
                y,
                vx,
                vy,
                color: paint::NONE,
                life: 160,
                max_life: 160,
                player_owned: false,
                radius: 6.0,
            });
        }
    }

    pub(super) fn update_workshop(&mut self, events: &mut Vec<RealmEvent>) {
        if self.realm != RealmId::Workshop {
            return;
        }
        if self.snip_cool > 0 {
            self.snip_cool -= 1;
        }
        if self.paste_cool > 0 {
            self.paste_cool -= 1;
        }
        if self.paper_hint_cool > 0 {
            self.paper_hint_cool -= 1;
        }
        self.update_folds(events);
        self.update_refills(events);
        self.update_monarch(events);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gen::build_realm_world;

    pub const WORKSHOP_LEVEL: usize = 13;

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

    fn workshop() -> RealmWorld {
        let mut w = build_realm_world(WORKSHOP_LEVEL);
        idle(&mut w, 5);
        w
    }

    fn no_enemies(w: &mut RealmWorld) {
        for e in w.enemies.iter_mut() {
            e.alive = false;
            e.respawn_timer = 1_000_000;
        }
    }

    fn snip(w: &mut RealmWorld, up: bool, down: bool) {
        hold(w, RealmInput { fire: true, up, down, ..Default::default() }, 1);
        idle(w, SNIP_COOL as usize + 1);
    }

    fn paste(w: &mut RealmWorld, up: bool, down: bool) {
        hold(w, RealmInput { spin: true, up, down, ..Default::default() }, 1);
        idle(w, PASTE_COOL as usize + 1);
    }

    #[test]
    fn the_map_has_its_pieces() {
        let w = build_realm_world(WORKSHOP_LEVEL);
        assert_eq!(w.realm, RealmId::Workshop);
        assert_eq!((w.cols, w.play_rows()), (360, 100));
        assert!(w.shrines.len() >= 6);
        assert_eq!(w.fragments_needed, 6);
        assert!(w.chests.len() >= 8);
        assert!(w.secrets.len() >= 3);
        assert_eq!(w.trials.len(), 2);
        assert!(w.brawls.len() == 1);
        assert!(w.fishing_spots.len() >= 2);
        assert!(w.paper_refill.len() >= 4);
        for (c, r) in w.paper_refill.iter() {
            assert_eq!(w.tile_at(*c, *r), tile::PAPER, "ream at ({}, {})", c, r);
        }
        let count = |t: u8| w.tiles.iter().filter(|&&x| x == t).count();
        assert!(count(tile::PAPER) > 40 && count(tile::CARDBOARD) > 40 && count(tile::FOLD) >= 8);
        let kinds = |k: EnemyKind| w.enemies.iter().filter(|e| e.kind == k && !e.arena).count();
        assert!(kinds(EnemyKind::PaperCrane) >= 4 && kinds(EnemyKind::PaperFrog) >= 4 && kinds(EnemyKind::PaperPlane) >= 4);
        let g = w.guardian.as_ref().unwrap();
        assert_eq!(g.kind, GuardianKind::PaperMonarch);
        let first_gold = w.enemies.iter().find(|e| e.golden).unwrap();
        assert!(!first_gold.kind.is_flyer() || first_gold.kind == EnemyKind::PaperCrane);
    }

    #[test]
    fn scissors_cut_paper_and_you_carry_up_to_three() {
        let mut w = workshop();
        no_enemies(&mut w);
        // Un muro de papel de prueba delante
        for r in 74..80 {
            for c in 30..34 {
                w.set_tile(c, r, tile::PAPER);
            }
        }
        put(&mut w, 28.5, 80);
        w.player.facing = 1.0;
        snip(&mut w, false, false);
        assert_eq!(w.paper_carry, 1);
        assert_eq!(w.tile_at(30, 79), tile::AIR, "cuts the sheet in front");
        snip(&mut w, false, false);
        assert_eq!(w.paper_carry, 2);
        assert_eq!(w.tile_at(31, 79), tile::AIR, "reaches the next one (3 tiles)");
        put(&mut w, 30.5, 80);
        w.player.facing = 1.0;
        snip(&mut w, false, false);
        snip(&mut w, false, false);
        assert_eq!(w.paper_carry, PAPER_MAX, "carries no more than 3");
        assert_eq!(w.tile_at(33, 79), tile::PAPER);
        assert_eq!(w.papers_cut, 3);
        // El cartón no se corta
        w.set_tile(27, 79, tile::CARDBOARD);
        w.player.facing = -1.0;
        w.paper_carry = 0;
        snip(&mut w, false, false);
        assert_eq!(w.tile_at(27, 79), tile::CARDBOARD);
        assert_eq!(w.paper_carry, 0);
    }

    #[test]
    fn glue_pastes_a_wall_a_bridge_and_a_step() {
        let mut w = workshop();
        no_enemies(&mut w);
        put(&mut w, 28.5, 80);
        w.player.facing = 1.0;
        w.paper_carry = 0;
        paste(&mut w, false, false);
        assert_eq!(w.tile_at(29, 79), tile::AIR, "without paper it doesn't glue");
        w.paper_carry = 3;
        paste(&mut w, false, false);
        assert_eq!(w.tile_at(29, 79), tile::PAPER, "wall ahead");
        // Puente: hueco en el suelo de delante
        put(&mut w, 26.5, 80);
        w.player.facing = -1.0;
        w.set_tile(25, 80, tile::AIR);
        paste(&mut w, false, true);
        assert_eq!(w.tile_at(25, 80), tile::PAPER, "bridge with ▼");
        // Escalón en el aire: salta y pega bajo los pies
        put(&mut w, 22.5, 80);
        hold(&mut w, RealmInput { jump: true, ..Default::default() }, 1);
        let mut placed = false;
        for _ in 0..40 {
            hold(&mut w, RealmInput { jump: true, ..Default::default() }, 1);
            if w.player.vy >= -0.5 {
                hold(&mut w, RealmInput { spin: true, down: true, ..Default::default() }, 1);
                placed = true;
                break;
            }
        }
        assert!(placed);
        idle(&mut w, 30);
        assert_eq!(w.paper_carry, 0);
        assert!(w.player.on_ground);
        assert!(w.player.y + w.player.h <= 78.0 * TS + 0.5, "stood on its step");
        assert_eq!(w.papers_pasted, 3);
    }

    #[test]
    fn scissors_reach_up_through_a_paper_ceiling() {
        let mut w = workshop();
        no_enemies(&mut w);
        for c in 20..26 {
            w.set_tile(c, 76, tile::PAPER);
        }
        put(&mut w, 22.5, 80);
        w.paper_carry = 0;
        snip(&mut w, true, false);
        assert_eq!(w.tile_at(22, 76), tile::AIR, "▲ cuts the paper ceiling");
        assert_eq!(w.paper_carry, 1);
    }

    #[test]
    fn folds_bend_if_you_wait_and_come_back() {
        let mut w = workshop();
        no_enemies(&mut w);
        let (c, r) = (0..w.cols as i32)
            .flat_map(|c| (0..w.rows as i32).map(move |r| (c, r)))
            .find(|&(c, r)| w.tile_at(c, r) == tile::FOLD)
            .unwrap();
        put(&mut w, c as f32 + 0.5, r);
        idle(&mut w, 10);
        assert_eq!(w.tile_at(c, r), tile::FOLD, "holds for a moment");
        idle(&mut w, FOLD_HOLD as usize);
        assert_eq!(w.tile_at(c, r), tile::FOLD_BENT, "it folds");
        assert!(w.player.y + w.player.h > r as f32 * TS + 4.0, "and you fall");
        idle(&mut w, FOLD_BACK as usize + 60);
        assert_eq!(w.tile_at(c, r), tile::FOLD, "it straightens again");
    }

    #[test]
    fn running_over_a_fold_is_safe() {
        let mut w = workshop();
        no_enemies(&mut w);
        let (c, r) = (0..w.cols as i32)
            .flat_map(|c| (0..w.rows as i32).map(move |r| (c, r)))
            .find(|&(c, r)| w.tile_at(c, r) == tile::FOLD && w.tile_at(c - 1, r) != tile::FOLD)
            .unwrap();
        put(&mut w, c as f32 - 1.5, r);
        let right = RealmInput { right: true, ..Default::default() };
        hold(&mut w, right, 60);
        assert_eq!(w.tile_at(c, r), tile::FOLD, "running, it doesn't fold");
    }

    #[test]
    fn refills_come_back() {
        let mut w = workshop();
        no_enemies(&mut w);
        let (c, r) = w.paper_refill[0];
        w.set_tile(c, r, tile::AIR);
        put(&mut w, c as f32 - 4.5, r);
        idle(&mut w, REFILL_EVERY as usize + 2);
        assert_eq!(w.tile_at(c, r), tile::PAPER);
    }

    fn first(w: &RealmWorld, k: EnemyKind) -> usize {
        w.enemies.iter().position(|e| e.kind == k && !e.arena).unwrap()
    }

    #[test]
    fn scissors_cut_origami_in_one_go() {
        for k in [EnemyKind::PaperCrane, EnemyKind::PaperFrog, EnemyKind::PaperPlane] {
            let mut w = workshop();
            let i = first(&w, k);
            let (ex, ey) = (w.enemies[i].x + w.enemies[i].w * 0.5, w.enemies[i].y + w.enemies[i].h * 0.5);
            w.player.x = ex - 30.0 - w.player.w * 0.5;
            w.player.y = ey - w.player.h * 0.5;
            w.player.facing = 1.0;
            w.player.invuln = 9999;
            let mut ev = Vec::new();
            w.snip_tool(&mut ev, RealmInput::default());
            assert!(!w.enemies[i].alive, "{:?} snipped", k);
            assert_eq!(w.origami_cut, 1);
        }
    }

    #[test]
    fn origami_can_be_stomped() {
        for k in [EnemyKind::PaperCrane, EnemyKind::PaperFrog, EnemyKind::PaperPlane] {
            let mut w = workshop();
            let i = first(&w, k);
            let hp0 = w.enemies[i].hp;
            w.enemies[i].golden = false;
            w.enemies[i].hp = hp0.min(k.stats().2);
            let mut ok = false;
            for _ in 0..3 {
                let e = w.enemies[i].clone();
                w.player.x = e.x + e.w * 0.5 - w.player.w * 0.5;
                w.player.y = e.y - w.player.h - 4.0;
                w.player.vy = 6.0;
                w.player.on_ground = false;
                idle(&mut w, 2);
                if !w.enemies[i].alive {
                    ok = true;
                    break;
                }
                idle(&mut w, 20);
            }
            assert!(ok, "{:?} is defeated by stomping", k);
        }
    }

    #[test]
    fn frogs_hop_and_cranes_dive() {
        let mut w = workshop();
        let f = first(&w, EnemyKind::PaperFrog);
        let e = w.enemies[f].clone();
        put(&mut w, (e.x + e.w * 0.5) / TS - 4.0, ((e.y + e.h) / TS).round() as i32);
        w.player.invuln = 99_999;
        let mut hopped = false;
        for _ in 0..200 {
            idle(&mut w, 1);
            if !w.enemies[f].on_ground {
                hopped = true;
                break;
            }
        }
        assert!(hopped, "the frog jumps");
        let mut w = workshop();
        let c = first(&w, EnemyKind::PaperCrane);
        let e = w.enemies[c].clone();
        let ec = ((e.x + e.w * 0.5) / TS).floor() as i32;
        let mut foot = ((e.y + e.h) / TS).ceil() as i32;
        while !w.solid_at(ec + 1, foot) {
            foot += 1;
        }
        put(&mut w, (e.x + e.w * 0.5) / TS + 1.0, foot);
        w.player.invuln = 99_999;
        let mut dove = false;
        for _ in 0..200 {
            idle(&mut w, 1);
            if w.enemies[c].state == 1 {
                dove = true;
                break;
            }
        }
        assert!(dove, "the crane dives");
    }

    fn wake_monarch(w: &mut RealmWorld) {
        if let Some(g) = w.guardian.as_mut() {
            g.active = true;
            g.state = 0;
            g.state_timer = 0;
            g.x = g.home_x;
            g.y = g.home_y;
        }
    }

    #[test]
    fn the_monarch_only_hurts_once_it_crashes_into_paper() {
        let mut w = workshop();
        no_enemies(&mut w);
        let g0 = w.guardian.clone().unwrap();
        let gc = (g0.home_x + g0.w * 0.5) / TS;
        put(&mut w, gc - 8.0, ARENA_FLOOR);
        w.player.invuln = 99_999;
        wake_monarch(&mut w);
        idle(&mut w, 2);
        let mut ev = Vec::new();
        w.damage_guardian(&mut ev, 2, None);
        assert_eq!(w.guardian.as_ref().unwrap().hp, g0.hp, "while flying it can't be hit");
        // Espera su vuelo rasante y pega una hoja delante
        w.paper_carry = 3;
        let mut crashed = false;
        for _ in 0..800 {
            let g = w.guardian.clone().unwrap();
            w.player.facing = if g.x + g.w * 0.5 > w.pcx() { 1.0 } else { -1.0 };
            if g.state == 2 && w.paper_carry > 0 {
                hold(&mut w, RealmInput { spin: true, ..Default::default() }, 1);
            } else {
                idle(&mut w, 1);
            }
            if w.guardian.as_ref().unwrap().stun > 0 {
                crashed = true;
                break;
            }
        }
        assert!(crashed, "crashes into the glued sheet");
        assert_eq!(w.monarch_crashes, 1);
        idle(&mut w, 60);
        let g = w.guardian.clone().unwrap();
        assert_eq!(g.state, 5, "fell crumpled");
        assert!(((g.y + g.h) / TS - ARENA_FLOOR as f32).abs() < 0.05);
        // Recortarla le duele
        w.player.x = g.x - w.player.w - 6.0;
        w.player.y = ARENA_FLOOR as f32 * TS - w.player.h;
        w.player.facing = 1.0;
        let mut ev = Vec::new();
        w.snip_cool = 0;
        w.snip_tool(&mut ev, RealmInput::default());
        assert!(w.guardian.as_ref().unwrap().hp < g0.hp, "the scissors cut it");
        idle(&mut w, MONARCH_STUN as usize + 80);
        let g = w.guardian.clone().unwrap();
        assert_eq!(g.stun, 0);
        assert!(g.y + g.h < ARENA_FLOOR as f32 * TS - 40.0, "flies again");
    }

    #[test]
    fn the_monarch_swoop_hurts_if_you_stand_still() {
        let mut w = workshop();
        no_enemies(&mut w);
        let g0 = w.guardian.clone().unwrap();
        put(&mut w, (g0.home_x + g0.w * 0.5) / TS - 3.0, ARENA_FLOOR);
        wake_monarch(&mut w);
        let hp0 = w.player.hp;
        let mut hurt = false;
        for _ in 0..900 {
            idle(&mut w, 1);
            if w.player.hp < hp0 {
                hurt = true;
                break;
            }
        }
        assert!(hurt, "the low swoop hits");
    }

    #[test]
    fn the_camera_shows_the_monarch_below_the_hud() {
        let mut w = workshop();
        no_enemies(&mut w);
        let g0 = w.guardian.clone().unwrap();
        put(&mut w, (g0.home_x + g0.w * 0.5) / TS - 6.0, ARENA_FLOOR);
        w.player.invuln = 99_999;
        wake_monarch(&mut w);
        idle(&mut w, 150);
        let mut seen = 0;
        for i in 0..500 {
            idle(&mut w, 1);
            let g = w.guardian.clone().unwrap();
            // Sólo importa mientras está en pantalla
            if g.x + g.w < w.camera_x || g.x > w.camera_x + 760.0 {
                continue;
            }
            seen += 1;
            assert!(g.y >= w.camera_y + 64.0, "frame {}: the HUD covers it ({} vs {})", i, g.y, w.camera_y);
            assert!(g.y + g.h <= w.camera_y + 360.0);
        }
        assert!(seen > 100, "it's visible almost all the time");
    }

    #[test]
    fn phase_two_throws_darts_and_the_monarch_can_be_beaten() {
        let mut w = workshop();
        no_enemies(&mut w);
        let g0 = w.guardian.clone().unwrap();
        let gc = (g0.home_x + g0.w * 0.5) / TS;
        put(&mut w, gc - 8.0, ARENA_FLOOR);
        w.player.invuln = 99_999;
        wake_monarch(&mut w);
        if let Some(g) = w.guardian.as_mut() {
            g.phase = 2;
        }
        let mut darts = false;
        for _ in 0..200 {
            idle(&mut w, 1);
            if w.projectiles.iter().any(|p| p.kind == ProjectileKind::PaperDart) {
                darts = true;
                break;
            }
        }
        assert!(darts, "phase 2: paper darts");
        // Pelea completa: hoja en su camino, y pisotón cuando cae
        let mut won = false;
        for _ in 0..12_000 {
            let g = w.guardian.clone().unwrap();
            if g.defeated {
                won = true;
                break;
            }
            w.paper_carry = 3;
            w.player.hp = w.player.max_hp;
            if g.state == 5 && g.hurt_timer == 0 {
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
        assert!(won, "the Monarch Crane can be beaten");
        assert!(w.portal_open);
    }

    #[test]
    fn travel_save_and_old_saves() {
        let mut w = workshop();
        w.paper_carry = 2;
        w.papers_cut = 7;
        w.papers_pasted = 5;
        w.origami_cut = 3;
        w.monarch_crashes = 1;
        // Un pliegue doblado al guardar vuelve estirado
        let (c, r) = (0..w.cols as i32)
            .flat_map(|c| (0..w.rows as i32).map(move |r| (c, r)))
            .find(|&(c, r)| w.tile_at(c, r) == tile::FOLD)
            .unwrap();
        w.set_tile(c, r, tile::FOLD_BENT);
        w.bent_folds.push((c, r, 50));
        let s = w.to_save_string();
        let mut w2 = build_realm_world(WORKSHOP_LEVEL);
        assert!(w2.apply_save(&s));
        assert_eq!(
            (w2.paper_carry, w2.papers_cut, w2.papers_pasted, w2.origami_cut, w2.monarch_crashes),
            (2, 7, 5, 3, 1)
        );
        assert_eq!(w2.tile_at(c, r), tile::FOLD);
        // Una partida vieja sin la clave del taller
        let old: String = s.split('\n').filter(|l| !l.starts_with("tal=")).collect::<Vec<_>>().join("\n");
        let mut w3 = build_realm_world(WORKSHOP_LEVEL);
        assert!(w3.apply_save(&old));
        assert_eq!(w3.paper_carry, 0);
    }
}
