// ============================================================================
// R-17 FERIA DE FUEGOS: todo arde en cadena.
//  - X: CHISPA. Vuela en arco (con ▲ más alta, con ▼ hacia el suelo). Enciende
//    la mecha que toca, revienta las cajas de pólvora y daña a los enemigos.
//  - Y: COHETE. Sube recto y abre una palmera a 3 casillas sobre tus pies (con
//    ▲, mucho más arriba). La palmera deja 5 BRASAS que se pisan unos segundos,
//    enciende mechas, revienta pólvora y espanta al Fénix.
//  - El fuego corre por la mecha casilla a casilla: quema al tocarlo y la mecha
//    se consume; al rato se repone. Si el fuego llega a una caja de pólvora, la
//    revienta (y a sus vecinas, en cadena). Si llega a un mortero, dispara: si
//    estás parado encima, te lanza por los aires.
//  - El Fénix de Pólvora se posa sobre los tres morteros de su arena. Sólo lo
//    derriba el disparo del mortero donde está posado: ahí, aturdido en el
//    suelo, se le pisa.
// ============================================================================

use crate::types::*;

use super::RealmEvent;

/// Arena del Fénix: suelo, columnas de las torres y fila de sus morteros
pub const ARENA_FLOOR: i32 = 80;
pub const PERCH_COLS: [i32; 3] = [306, 322, 338];
pub const PERCH_ROW: i32 = 75;
pub const ARENA_L: i32 = 296;
pub const ARENA_R: i32 = 349;
/// Fotogramas que tarda el fuego en pasar a la casilla vecina y que arde cada
/// casilla antes de consumirse; espera hasta que la mecha se repone
pub const BURN_STEP: i32 = 8;
pub const BURN_LIFE: i32 = 16;
pub const FUSE_REGROW: i32 = 330;
pub const SPARK_COOL: i32 = 16;
pub const ROCKET_COOL: i32 = 34;
/// Vida de las brasas de la palmera (las últimas `EMBER_FADE` parpadean)
pub const EMBER_LIFE: i32 = 300;
pub const EMBER_FADE: i32 = 60;
/// Altura (casillas sobre tus pies) de la palmera normal y de la alta
pub const BLOOM_ROWS: i32 = 3;
pub const BLOOM_ROWS_HIGH: i32 = 9;
/// Espera entre una caja y su vecina en la reacción en cadena
pub const CHAIN_DELAY: i32 = 6;
/// Velocidad con la que el mortero te lanza (unas 11 casillas)
pub const MORTAR_LAUNCH: f32 = 19.8;
/// Vida de la mecha del petardito antes de explotar
pub const CRACKER_FUSE: i32 = 100;
/// Lo que queda tiznado y mareado tras explotar
pub const CRACKER_SOOT: i32 = 150;
/// El Fénix: tiempo posado (fase 1 / fase 2), vuelo entre torres y
/// aturdimiento tras el disparo del mortero
pub const PERCH_TIME: [i32; 2] = [270, 180];
pub const FLY_TIME: [i32; 2] = [60, 46];
pub const PHOENIX_STUN: i32 = 230;

fn blast_dist(ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    (ax - bx).hypot(ay - by)
}

impl RealmWorld {
    fn fw_cell_center(c: i32, r: i32) -> (f32, f32) {
        (c as f32 * TS + 16.0, r as f32 * TS + 16.0)
    }

    fn fw_overlaps_player(&self, c: i32, r: i32) -> bool {
        let p = &self.player;
        let (bx, by) = (c as f32 * TS, r as f32 * TS);
        p.x + p.w > bx + 1.0 && p.x < bx + TS - 1.0 && p.y + p.h > by + 1.0 && p.y < by + TS - 1.0
    }

    fn fw_cell_has_actor(&self, c: i32, r: i32) -> bool {
        let (bx, by) = (c as f32 * TS, r as f32 * TS);
        let over = |x: f32, y: f32, w: f32, h: f32| x + w > bx + 2.0 && x < bx + TS - 2.0 && y + h > by + 2.0 && y < by + TS - 2.0;
        self.enemies.iter().any(|e| e.alive && over(e.x, e.y, e.w, e.h))
    }

    /// Enciende la mecha de (c, r). Devuelve si prendió.
    pub fn ignite(&mut self, events: &mut Vec<RealmEvent>, c: i32, r: i32) -> bool {
        if self.tile_at(c, r) != tile::FUSE {
            return false;
        }
        self.set_tile(c, r, tile::FUSE_LIT);
        self.fuse_fire.push((c, r, 0));
        self.fuses_lit += 1;
        let (x, y) = Self::fw_cell_center(c, r);
        self.fx(fxk::SPARKLE, x, y, fxc::YELLOW, 6);
        events.push(RealmEvent::Sfx("fuse_hiss"));
        if self.fuses_lit == 1 {
            self.show_hint("The fuse is burning! The fire runs along it: don't stand in its way", 220);
        }
        true
    }

    /// Enciende las mechas en un radio (casillas) alrededor de (x, y)
    fn ignite_around(&mut self, events: &mut Vec<RealmEvent>, x: f32, y: f32, radius: f32) {
        let (c0, r0) = ((x / TS).floor() as i32, (y / TS).floor() as i32);
        let k = radius.ceil() as i32;
        for r in r0 - k..=r0 + k {
            for c in c0 - k..=c0 + k {
                let (cx, cy) = Self::fw_cell_center(c, r);
                if blast_dist(x, y, cx, cy) <= radius * TS && self.tile_at(c, r) == tile::FUSE {
                    self.ignite(events, c, r);
                }
            }
        }
    }

    /// Hace estallar las cajas de pólvora en un radio alrededor de (x, y)
    fn blast_powder_around(&mut self, x: f32, y: f32, radius: f32) {
        let (c0, r0) = ((x / TS).floor() as i32, (y / TS).floor() as i32);
        let k = radius.ceil() as i32;
        for r in r0 - k..=r0 + k {
            for c in c0 - k..=c0 + k {
                let (cx, cy) = Self::fw_cell_center(c, r);
                if blast_dist(x, y, cx, cy) <= radius * TS && self.tile_at(c, r) == tile::POWDER {
                    self.queue_powder(c, r, 0);
                }
            }
        }
    }

    fn queue_powder(&mut self, c: i32, r: i32, delay: i32) {
        if !self.powder_queue.iter().any(|q| q.0 == c && q.1 == r) {
            self.powder_queue.push((c, r, delay));
        }
    }

    /// Estalla la caja de pólvora de (c, r): se encadena a las vecinas,
    /// enciende las mechas de al lado y daña a quien esté cerca
    pub fn explode_powder(&mut self, events: &mut Vec<RealmEvent>, c: i32, r: i32) {
        if self.tile_at(c, r) != tile::POWDER {
            return;
        }
        self.set_tile(c, r, tile::AIR);
        self.powder_blown += 1;
        for dr in -1..=1 {
            for dc in -1..=1 {
                let (nc, nr) = (c + dc, r + dr);
                match self.tile_at(nc, nr) {
                    tile::POWDER => self.queue_powder(nc, nr, CHAIN_DELAY),
                    tile::FUSE => {
                        self.ignite(events, nc, nr);
                    }
                    _ => {}
                }
            }
        }
        let (x, y) = Self::fw_cell_center(c, r);
        self.blast_hurt(events, x, y, 1.3, 1.7);
        self.shake = self.shake.max(6.0);
        self.fx(fxk::BURST, x, y, fxc::ORANGE, 14);
        self.fx(fxk::DEBRIS, x, y, fxc::BROWN, 8);
        self.fx(fxk::SPARKLE, x, y, fxc::YELLOW, 6);
        events.push(RealmEvent::Sfx("crate_boom"));
        if self.powder_blown == 1 {
            self.show_hint("Powder! Neighboring crates blow up in a chain", 200);
        }
    }

    /// Daño de una explosión: al jugador a `hurt` casillas, a los enemigos a `hit`
    fn blast_hurt(&mut self, events: &mut Vec<RealmEvent>, x: f32, y: f32, hurt: f32, hit: f32) {
        if blast_dist(x, y, self.pcx(), self.pcy()) < hurt * TS {
            self.hurt_player(events, x);
        }
        for i in 0..self.enemies.len() {
            let e = &self.enemies[i];
            if !e.alive || self.enemy_dormant(i) {
                continue;
            }
            let (ex, ey) = (e.x + e.w * 0.5, e.y + e.h * 0.5);
            if blast_dist(x, y, ex, ey) < hit * TS {
                let dir = if ex >= x { 1.0 } else { -1.0 };
                self.damage_enemy(events, i, 2, dir);
            }
        }
    }

    /// El fuego avanza por las mechas y las consume; la pólvora estalla
    fn update_fuses(&mut self, events: &mut Vec<RealmEvent>) {
        let mut fire = std::mem::take(&mut self.fuse_fire);
        let mut spread: Vec<(i32, i32)> = Vec::new();
        let mut mortars: Vec<(i32, i32)> = Vec::new();
        let mut powder: Vec<(i32, i32)> = Vec::new();
        for f in fire.iter_mut() {
            f.2 += 1;
            if f.2 == BURN_STEP {
                for (dc, dr) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    if self.tile_at(f.0 + dc, f.1 + dr) == tile::FUSE {
                        spread.push((f.0 + dc, f.1 + dr));
                    }
                }
                for dr in -1..=1 {
                    for dc in -1..=1 {
                        match self.tile_at(f.0 + dc, f.1 + dr) {
                            tile::MORTAR => mortars.push((f.0 + dc, f.1 + dr)),
                            tile::POWDER => powder.push((f.0 + dc, f.1 + dr)),
                            _ => {}
                        }
                    }
                }
            }
            if f.2 % 5 == 0 {
                let (x, y) = Self::fw_cell_center(f.0, f.1);
                self.fx(fxk::SPARKLE, x, y - 6.0, fxc::ORANGE, 2);
            }
        }
        // Las casillas que terminan de arder se consumen
        for f in fire.iter() {
            if f.2 >= BURN_LIFE {
                if self.tile_at(f.0, f.1) == tile::FUSE_LIT {
                    self.set_tile(f.0, f.1, tile::AIR);
                }
                self.fuse_burnt.push((f.0, f.1, FUSE_REGROW));
            }
        }
        fire.retain(|f| f.2 < BURN_LIFE);
        self.fuse_fire = fire;
        for (c, r) in spread {
            if self.tile_at(c, r) == tile::FUSE {
                self.set_tile(c, r, tile::FUSE_LIT);
                self.fuse_fire.push((c, r, 0));
            }
        }
        for (c, r) in powder {
            self.queue_powder(c, r, 0);
        }
        for (c, r) in mortars {
            self.fire_mortar(events, c, r);
        }
        // Las mechas consumidas se reponen (esperan si hay alguien en medio)
        let mut burnt = std::mem::take(&mut self.fuse_burnt);
        let mut regrown = false;
        for b in burnt.iter_mut() {
            b.2 -= 1;
            if b.2 <= 0 {
                if self.fw_overlaps_player(b.0, b.1) || self.fw_cell_has_actor(b.0, b.1) {
                    b.2 = 10;
                } else {
                    if self.tile_at(b.0, b.1) == tile::AIR {
                        self.set_tile(b.0, b.1, tile::FUSE);
                        regrown = true;
                    }
                }
            }
        }
        burnt.retain(|b| b.2 > 0);
        self.fuse_burnt = burnt;
        if regrown && self.frame % 4 == 0 {
            let (x, y) = (self.pcx(), self.pcy());
            self.fx(fxk::SPARKLE, x, y + 60.0, fxc::CREAM, 1);
        }
        // Tocar el fuego quema
        let p = &self.player;
        let (c0, c1) = (((p.x + 4.0) / TS).floor() as i32, ((p.x + p.w - 4.0) / TS).floor() as i32);
        let (r0, r1) = (((p.y + 4.0) / TS).floor() as i32, ((p.y + p.h - 4.0) / TS).floor() as i32);
        let burning = (r0..=r1).any(|r| (c0..=c1).any(|c| self.tile_at(c, r) == tile::FUSE_LIT));
        if burning {
            let x = self.pcx();
            if self.player.invuln == 0 && self.fw_hint_cool == 0 {
                self.fw_hint_cool = 240;
                self.show_hint("It burns! Outrun the fire or jump over the fuse", 200);
            }
            self.hurt_player(events, x);
        }
    }

    /// Las cajas en espera estallan en orden (la reacción en cadena)
    fn update_powder(&mut self, events: &mut Vec<RealmEvent>) {
        if self.powder_queue.is_empty() {
            return;
        }
        let mut q = std::mem::take(&mut self.powder_queue);
        let mut now = Vec::new();
        for item in q.iter_mut() {
            item.2 -= 1;
            if item.2 <= 0 {
                now.push((item.0, item.1));
            }
        }
        q.retain(|i| i.2 > 0);
        self.powder_queue = q;
        for (c, r) in now {
            self.explode_powder(events, c, r);
        }
    }

    /// El fuego llegó al mortero de (c, r): dispara
    pub fn fire_mortar(&mut self, events: &mut Vec<RealmEvent>, c: i32, r: i32) {
        if self.mortar_lock.iter().any(|m| m.0 == c && m.1 == r) {
            return;
        }
        self.mortar_lock.push((c, r, 50));
        let (x, top) = (c as f32 * TS + 16.0, r as f32 * TS);
        self.shake = self.shake.max(8.0);
        self.fx(fxk::BURST, x, top, fxc::ORANGE, 18);
        self.fx(fxk::DUST, x, top, fxc::STONE, 10);
        events.extend([RealmEvent::Sfx("mortar_boom"), RealmEvent::Haptic("heavy")]);
        // ¿El jugador está parado encima?
        let p = &self.player;
        let feet = p.y + p.h;
        let on_top = (feet - top).abs() < 6.0 && p.vy >= -0.5 && self.pcx() > c as f32 * TS - 6.0 && self.pcx() < (c + 1) as f32 * TS + 6.0;
        if on_top && self.player.death_timer <= 0 {
            let p = &mut self.player;
            p.vy = -MORTAR_LAUNCH;
            p.on_ground = false;
            p.slamming = false;
            p.jump_rising = false;
            p.coyote = 0;
            p.climbing = false;
            self.mortar_launches += 1;
            let (px, py) = (self.pcx(), self.pcy());
            self.text(px, py - 30.0, "BOOM!", fxc::YELLOW);
            if self.mortar_launches == 1 {
                self.show_hint("Human cannonball! Use ◀ ▶ in the air to pick where you land", 220);
            }
        }
        // ¿El Fénix está posado sobre este mortero?
        let perch = self.phoenix_perch;
        let struck = self.guardian.as_ref().is_some_and(|g| {
            g.kind == GuardianKind::PowderPhoenix && g.active && !g.defeated && g.state == 0 && g.stun <= 0
        }) && self.phoenix_perches.get(perch as usize) == Some(&(c, r));
        if struck {
            if let Some(g) = self.guardian.as_mut() {
                g.state = 3;
                g.state_timer = 0;
                g.vy = -7.0;
                g.stun = if g.phase == 2 { PHOENIX_STUN - 40 } else { PHOENIX_STUN };
            }
            self.phoenix_falls += 1;
            self.fx(fxk::RING, x, top - 30.0, fxc::YELLOW, 22);
            self.text(x, top - 60.0, "KNOCKED DOWN!", fxc::GOLD);
            self.show_hint("The shot knocked down the Phoenix! Stomp it before it flies again", 240);
            events.extend([RealmEvent::Sfx("phoenix_fall")]);
        } else {
            // Un fuego artificial de adorno
            self.fx(fxk::RING, x, top - 7.0 * TS, fxc::PINK, 18);
            self.fx(fxk::SPARKLE, x, top - 7.0 * TS, fxc::YELLOW, 16);
        }
    }

    /// X: la chispa
    pub(super) fn spark_tool(&mut self, events: &mut Vec<RealmEvent>, input: RealmInput) {
        if self.spark_cool > 0 {
            return;
        }
        self.spark_cool = SPARK_COOL;
        let f = if self.player.facing >= 0.0 { 1.0 } else { -1.0 };
        let (vx, vy) = if input.up {
            (f * 2.6, -9.0)
        } else if input.down {
            (f * 3.6, 1.0)
        } else {
            (f * 6.4, -3.4)
        };
        let id = self.next_id;
        self.next_id += 1;
        let (x, y) = (self.pcx() + f * 8.0, self.pcy() - 4.0);
        self.fw_shots.push(FwShot { id, kind: 0, x, y, vx, vy, life: 70, burst_y: 0.0 });
        self.player.shooting = 10;
        events.push(RealmEvent::Sfx("fw_spark"));
    }

    /// Y: el cohete
    pub(super) fn rocket_tool(&mut self, events: &mut Vec<RealmEvent>, input: RealmInput) {
        if self.rocket_cool > 0 || self.fw_shots.iter().any(|s| s.kind == 1) {
            return;
        }
        self.rocket_cool = ROCKET_COOL;
        let feet_row = ((self.player.y + self.player.h - 2.0) / TS).floor() as i32 + 1;
        let rows = if input.up { BLOOM_ROWS_HIGH } else { BLOOM_ROWS };
        let burst_y = (feet_row - rows) as f32 * TS + 16.0;
        let id = self.next_id;
        self.next_id += 1;
        let (x, y) = (self.pcx(), self.player.y + 4.0);
        self.fw_shots.push(FwShot { id, kind: 1, x, y, vx: 0.0, vy: -6.0, life: 120, burst_y });
        self.rockets_fired += 1;
        self.player.shooting = 12;
        events.extend([RealmEvent::Sfx("rocket_launch"), RealmEvent::Haptic("light")]);
        if self.rockets_fired == 1 {
            self.show_hint("You can stand on the burst's embers! Climb them before they go out", 240);
        }
    }

    /// La palmera del cohete: brasas, fuego y espanto
    fn bloom(&mut self, events: &mut Vec<RealmEvent>, x: f32, y: f32) {
        let (c, r) = ((x / TS).floor() as i32, (y / TS).floor() as i32);
        for cc in c - 2..=c + 2 {
            if self.tile_at(cc, r) == tile::AIR && !self.fw_overlaps_player(cc, r) && !self.fw_cell_has_actor(cc, r) {
                self.set_tile(cc, r, tile::EMBER);
                self.embers.retain(|e| !(e.0 == cc && e.1 == r));
                self.embers.push((cc, r, EMBER_LIFE));
            }
        }
        self.ignite_around(events, x, y, 2.0);
        self.blast_powder_around(x, y, 1.6);
        for i in 0..self.enemies.len() {
            let e = &self.enemies[i];
            if !e.alive || self.enemy_dormant(i) {
                continue;
            }
            let (ex, ey) = (e.x + e.w * 0.5, e.y + e.h * 0.5);
            if blast_dist(x, y, ex, ey) < 2.0 * TS {
                let dir = if ex >= x { 1.0 } else { -1.0 };
                self.damage_enemy(events, i, 2, dir);
            }
        }
        let near_phoenix = self.guardian.as_ref().is_some_and(|g| {
            g.kind == GuardianKind::PowderPhoenix
                && g.active
                && !g.defeated
                && g.stun <= 0
                && g.state == 0
                && blast_dist(x, y, g.x + g.w * 0.5, g.y + g.h * 0.5) < 4.0 * TS
        });
        if near_phoenix {
            self.phoenix_flinch(events);
        }
        let colors = [fxc::PINK, fxc::SKY, fxc::YELLOW, fxc::GREEN, fxc::MAGENTA];
        let col = colors[(self.rockets_fired as usize) % colors.len()];
        self.fx(fxk::RING, x, y, col, 20);
        self.fx(fxk::SPARKLE, x, y, col, 18);
        self.fx(fxk::BURST, x, y, fxc::YELLOW, 10);
        events.push(RealmEvent::Sfx("rocket_bloom"));
    }

    /// Chispas y cohetes en vuelo
    fn update_fw_shots(&mut self, events: &mut Vec<RealmEvent>) {
        let shots = std::mem::take(&mut self.fw_shots);
        let mut keep = Vec::with_capacity(shots.len());
        for mut s in shots {
            s.life -= 1;
            if s.kind == 0 {
                s.vy = (s.vy + 0.3).min(9.0);
            } else {
                s.vy = (s.vy - 0.35).max(-10.5);
                if s.life % 2 == 0 {
                    self.fx(fxk::DUST, s.x, s.y + 10.0, fxc::ORANGE, 1);
                }
            }
            s.x += s.vx;
            s.y += s.vy;
            let mut dead = s.life <= 0 || s.y > self.rows as f32 * TS;
            // Enemigos
            if !dead {
                let hit = (0..self.enemies.len()).find(|&i| {
                    let e = &self.enemies[i];
                    e.alive && !self.enemy_dormant(i) && s.x > e.x - 4.0 && s.x < e.x + e.w + 4.0 && s.y > e.y - 4.0 && s.y < e.y + e.h + 4.0
                });
                if let Some(i) = hit {
                    dead = true;
                    if s.kind == 0 {
                        let dir = if s.vx >= 0.0 { 1.0 } else { -1.0 };
                        self.damage_enemy(events, i, 1, dir);
                        self.fx(fxk::SPARKLE, s.x, s.y, fxc::YELLOW, 6);
                    } else {
                        self.bloom(events, s.x, s.y);
                    }
                }
            }
            // El Fénix
            if !dead {
                let on_boss = self.guardian.as_ref().is_some_and(|g| {
                    g.kind == GuardianKind::PowderPhoenix
                        && g.active
                        && !g.defeated
                        && s.x > g.x
                        && s.x < g.x + g.w
                        && s.y > g.y
                        && s.y < g.y + g.h
                });
                if on_boss {
                    dead = true;
                    if s.kind == 0 {
                        self.damage_guardian(events, 1, None);
                    } else {
                        self.bloom(events, s.x, s.y);
                    }
                }
            }
            // Casillas
            if !dead {
                let (c, r) = ((s.x / TS).floor() as i32, (s.y / TS).floor() as i32);
                let t = self.tile_at(c, r);
                if s.kind == 0 {
                    if t == tile::FUSE {
                        self.ignite(events, c, r);
                        dead = true;
                    } else if t == tile::POWDER {
                        self.explode_powder(events, c, r);
                        dead = true;
                    } else if is_solid(t) || is_water(t) {
                        self.fx(fxk::SPARKLE, s.x, s.y, fxc::ORANGE, 4);
                        dead = true;
                        if t == tile::MORTAR && self.fw_hint_cool == 0 {
                            self.fw_hint_cool = 300;
                            self.show_hint("A mortar only fires when the fire from its fuse reaches it", 220);
                        }
                    }
                } else {
                    let ahead = self.tile_at(c, ((s.y - 12.0) / TS).floor() as i32);
                    if is_solid(t) || is_solid(ahead) || s.y <= s.burst_y || s.life <= 0 {
                        let by = if is_solid(t) { (r + 1) as f32 * TS + 16.0 } else { s.y };
                        self.bloom(events, s.x, by);
                        dead = true;
                    }
                }
            } else if s.kind == 1 && s.life <= 0 {
                self.bloom(events, s.x, s.y);
            }
            if !dead {
                keep.push(s);
            }
        }
        self.fw_shots = keep;
    }

    /// Las brasas se apagan
    fn update_embers(&mut self) {
        let mut em = std::mem::take(&mut self.embers);
        for e in em.iter_mut() {
            e.2 -= 1;
            if e.2 <= 0 && self.tile_at(e.0, e.1) == tile::EMBER {
                self.set_tile(e.0, e.1, tile::AIR);
                let (x, y) = Self::fw_cell_center(e.0, e.1);
                self.fx(fxk::DUST, x, y - 8.0, fxc::STONE, 2);
            }
        }
        em.retain(|e| e.2 > 0);
        self.embers = em;
    }

    // ------------------------------------------------------------------
    // Enemigos
    // ------------------------------------------------------------------

    /// El petardito explota: daña alrededor, enciende mechas y revienta
    /// pólvora. Él queda tiznado y mareado un rato (ahí se le pisa fácil)
    pub(super) fn firecracker_blast(&mut self, events: &mut Vec<RealmEvent>, idx: usize) {
        let e = &mut self.enemies[idx];
        e.state = 2;
        e.timer = CRACKER_SOOT;
        let (x, y) = (e.x + e.w * 0.5, e.y + e.h * 0.5);
        self.shake = self.shake.max(6.0);
        self.fx(fxk::BURST, x, y, fxc::ORANGE, 16);
        self.fx(fxk::RING, x, y, fxc::YELLOW, 12);
        events.push(RealmEvent::Sfx("crate_boom"));
        if blast_dist(x, y, self.pcx(), self.pcy()) < 1.7 * TS {
            self.hurt_player(events, x);
        }
        self.ignite_around(events, x, y, 1.5);
        self.blast_powder_around(x, y, 1.6);
    }

    /// Chispa Bailarina: dibuja ochos sobre su casa y, si pasas cerca, se
    /// lanza hacia ti. Enciende las mechas que toca
    pub(super) fn sprite_step(&mut self, events: &mut Vec<RealmEvent>, idx: usize, dx: f32, dy: f32) {
        {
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
                    let step = 1.8_f32.min(d);
                    e.x += hx / d * step;
                    e.y += hy / d * step;
                    if d < 4.0 {
                        e.state = 0;
                        e.timer = 120;
                    }
                }
                _ => {
                    if e.timer > 0 {
                        e.timer -= 1;
                    }
                    let tx = e.home_x + (t * 0.03).sin() * 54.0;
                    let ty = e.home_y + (t * 0.06).sin() * 16.0;
                    e.dir = if tx > e.x { 1.0 } else { -1.0 };
                    e.x += (tx - e.x) * 0.08;
                    e.y += (ty - e.y) * 0.08;
                    if e.timer == 0 && dx.abs() < 150.0 && dy.abs() < 140.0 {
                        let d = dx.hypot(dy).max(1.0);
                        e.vx = dx / d * 3.2;
                        e.vy = dy / d * 3.2;
                        e.dir = dx.signum();
                        e.state = 1;
                        e.timer = 55;
                    }
                }
            }
        }
        let e = &self.enemies[idx];
        let (c, r) = (((e.x + e.w * 0.5) / TS).floor() as i32, ((e.y + e.h * 0.5) / TS).floor() as i32);
        if self.tile_at(c, r) == tile::FUSE {
            self.ignite(events, c, r);
        }
    }

    // ------------------------------------------------------------------
    // El Fénix de Pólvora
    // ------------------------------------------------------------------

    fn perch_pos(&self, k: i32, gw: f32, gh: f32) -> (f32, f32) {
        let (c, r) = self.phoenix_perches.get(k as usize).copied().unwrap_or((PERCH_COLS[1], PERCH_ROW));
        (c as f32 * TS + 16.0 - gw * 0.5, r as f32 * TS - gh)
    }

    /// Un cohete lo espanta: vuela a la torre siguiente
    fn phoenix_flinch(&mut self, events: &mut Vec<RealmEvent>) {
        let n = self.phoenix_perches.len().max(1) as i32;
        let next = (self.phoenix_perch + 1) % n;
        let Some(g) = self.guardian.as_ref() else {
            return;
        };
        let (tx, ty) = self.perch_pos(next, g.w, g.h);
        let (gx, gy) = (g.x, g.y);
        self.phoenix_path = [gx, gy, tx, ty, 0.0];
        self.phoenix_perch = next;
        if let Some(g) = self.guardian.as_mut() {
            g.state = 1;
            g.state_timer = 0;
        }
        let (x, y) = (gx + 24.0, gy + 24.0);
        self.text(x, y - 30.0, "SPOOKED!", fxc::ORANGE);
        events.push(RealmEvent::Sfx("phoenix_cry"));
        if self.fw_hint_cool == 0 {
            self.fw_hint_cool = 300;
            self.show_hint("A rocket scares it off to the next tower (to the right)", 200);
        }
    }

    fn update_phoenix(&mut self, events: &mut Vec<RealmEvent>) {
        let (px, py) = (self.pcx(), self.pcy());
        let Some(g0) = self.guardian.as_ref() else {
            return;
        };
        if g0.kind != GuardianKind::PowderPhoenix || !g0.active || g0.defeated {
            return;
        }
        let mut g = g0.clone();
        let n = self.phoenix_perches.len().max(1) as i32;
        let ph = if g.phase == 2 { 1 } else { 0 };
        let floor = ARENA_FLOOR as f32 * TS;
        let lo = ARENA_L as f32 * TS + 4.0;
        let hi = ARENA_R as f32 * TS - g.w - 4.0;
        let gx = g.x + g.w * 0.5;
        let gy = g.y + g.h * 0.5;
        let mut embers: Vec<(f32, f32, f32, f32)> = Vec::new();
        let mut cry = false;
        let mut landed: Option<f32> = None;
        // Recién despierto (o tras la revancha): vuela a la torre más cercana
        if g.state == 0 && g.state_timer <= 1 {
            let mut best = (f32::MAX, 0);
            for k in 0..n {
                let (x, _) = self.perch_pos(k, g.w, g.h);
                let d = (x - g.x).abs();
                if d < best.0 {
                    best = (d, k);
                }
            }
            self.phoenix_perch = best.1;
            let (tx, ty) = self.perch_pos(best.1, g.w, g.h);
            if (tx - g.x).hypot(ty - g.y) > 4.0 {
                self.phoenix_path = [g.x, g.y, tx, ty, 0.0];
                g.state = 1;
                g.state_timer = 0;
            }
        }
        match g.state {
            1 => {
                // Vuela de una torre a otra en arco
                let [fx0, fy0, tx, ty, _] = self.phoenix_path;
                let t = (g.state_timer as f32 / FLY_TIME[ph] as f32).min(1.0);
                g.x = fx0 + (tx - fx0) * t;
                g.y = fy0 + (ty - fy0) * t - (t * std::f32::consts::PI).sin() * 2.0 * TS;
                g.vx = (tx - fx0).signum();
                if t >= 1.0 {
                    g.state = 0;
                    g.state_timer = 2;
                }
            }
            2 => {
                // Picada: baja a barrer el suelo bajo tus pies y sube a otra torre
                let [fx0, fy0, tx, ty, mx] = self.phoenix_path;
                let total = FLY_TIME[ph] * 2;
                let t = (g.state_timer as f32 / total as f32).min(1.0);
                let low = floor - g.h - 2.0;
                if t < 0.5 {
                    let k = t * 2.0;
                    g.x = fx0 + (mx - fx0) * k;
                    g.y = fy0 + (low - fy0) * (k * std::f32::consts::FRAC_PI_2).sin();
                } else {
                    let k = (t - 0.5) * 2.0;
                    g.x = mx + (tx - mx) * k;
                    g.y = low + (ty - low) * (1.0 - (k * std::f32::consts::FRAC_PI_2).cos());
                }
                g.x = g.x.clamp(lo, hi);
                g.vx = if t < 0.5 { (mx - fx0).signum() } else { (tx - mx).signum() };
                if t >= 1.0 {
                    g.x = tx;
                    g.y = ty;
                    g.state = 0;
                    g.state_timer = 2;
                }
            }
            3 => {
                // Derribado: sale despedido hacia la izquierda de su torre (lejos
                // de la mecha) y cae al suelo
                g.vy = (g.vy + 0.5).min(11.0);
                g.y += g.vy;
                let (px0, _) = self.perch_pos(self.phoenix_perch, g.w, g.h);
                let target = px0 - 3.0 * TS;
                g.x = (g.x + (target - g.x).clamp(-3.2, 3.2)).clamp(lo, hi);
                if g.y + g.h >= floor {
                    g.y = floor - g.h;
                    g.vy = 0.0;
                    g.state = 4;
                    g.state_timer = 0;
                    landed = Some(g.x + g.w * 0.5);
                }
                g.stun = (g.stun - 1).max(1);
            }
            4 => {
                g.stun -= 1;
                if g.stun <= 0 {
                    g.stun = 0;
                    // Vuelve a la torre más lejos de ti
                    let mut best = (-1.0, 0);
                    for k in 0..n {
                        let (x, _) = self.perch_pos(k, g.w, g.h);
                        let d = (x + g.w * 0.5 - px).abs();
                        if d > best.0 {
                            best = (d, k);
                        }
                    }
                    let (tx, ty) = self.perch_pos(best.1, g.w, g.h);
                    self.phoenix_path = [g.x, g.y, tx, ty, 0.0];
                    self.phoenix_perch = best.1;
                    g.state = 1;
                    g.state_timer = 0;
                    cry = true;
                }
            }
            _ => {
                // Posado sobre su mortero
                g.state = 0;
                g.stun = 0;
                let (x, y) = self.perch_pos(self.phoenix_perch, g.w, g.h);
                g.x = x;
                g.y = y;
                g.vx = if px > gx { 1.0 } else { -1.0 };
                if g.phase == 2 && g.state_timer % 70 == 35 {
                    let (dx, dy) = (px - gx, py - gy);
                    let d = dx.hypot(dy).max(1.0);
                    embers.push((gx, gy, dx / d * 3.6, dy / d * 3.6 - 1.5));
                }
                if g.state_timer >= PERCH_TIME[ph] {
                    // A otra torre: cada tercer cambio, en picada sobre ti
                    let step = if (g.polarity.unsigned_abs() as i32) % 2 == 0 { 1 } else { 2 };
                    let next = (self.phoenix_perch + step) % n;
                    let (tx, ty) = self.perch_pos(next, g.w, g.h);
                    let swoop = g.polarity.rem_euclid(3) == 2;
                    g.polarity = g.polarity.wrapping_add(1);
                    let mx = (px - g.w * 0.5).clamp(lo, hi);
                    self.phoenix_path = [g.x, g.y, tx, ty, mx];
                    self.phoenix_perch = next;
                    g.state = if swoop { 2 } else { 1 };
                    g.state_timer = 0;
                    cry = swoop;
                }
            }
        }
        self.guardian = Some(g);
        if cry {
            events.push(RealmEvent::Sfx("phoenix_cry"));
        }
        if let Some(x) = landed {
            self.fx(fxk::DUST, x, floor, fxc::STONE, 14);
            self.fx(fxk::SPARKLE, x, floor - 20.0, fxc::YELLOW, 10);
            events.extend([RealmEvent::Sfx("slam"), RealmEvent::Haptic("heavy")]);
        }
        if !embers.is_empty() {
            events.push(RealmEvent::Sfx("boss_shot"));
        }
        for (x, y, vx, vy) in embers {
            let id = self.next_id;
            self.next_id += 1;
            self.projectiles.push(Projectile {
                id,
                kind: ProjectileKind::Ember,
                x,
                y,
                vx,
                vy,
                color: paint::NONE,
                life: 160,
                max_life: 160,
                player_owned: false,
                radius: 7.0,
            });
        }
    }

    pub(super) fn update_fireworks(&mut self, events: &mut Vec<RealmEvent>) {
        if self.realm != RealmId::Fireworks {
            return;
        }
        if self.spark_cool > 0 {
            self.spark_cool -= 1;
        }
        if self.rocket_cool > 0 {
            self.rocket_cool -= 1;
        }
        if self.fw_hint_cool > 0 {
            self.fw_hint_cool -= 1;
        }
        for m in self.mortar_lock.iter_mut() {
            m.2 -= 1;
        }
        self.mortar_lock.retain(|m| m.2 > 0);
        self.update_fw_shots(events);
        self.update_fuses(events);
        self.update_powder(events);
        self.update_embers();
        self.update_phoenix(events);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gen::build_realm_world;

    pub const FIREWORKS_LEVEL: usize = 16;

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

    fn fair() -> RealmWorld {
        let mut w = build_realm_world(FIREWORKS_LEVEL);
        idle(&mut w, 5);
        w
    }

    fn no_enemies(w: &mut RealmWorld) {
        for e in w.enemies.iter_mut() {
            e.alive = false;
            e.respawn_timer = 1_000_000;
        }
    }

    fn count(w: &RealmWorld, t: u8) -> usize {
        w.tiles.iter().filter(|&&x| x == t).count()
    }

    #[test]
    fn the_map_has_its_pieces() {
        let w = build_realm_world(FIREWORKS_LEVEL);
        assert_eq!(w.realm, RealmId::Fireworks);
        assert_eq!((w.cols, w.play_rows()), (360, 100));
        assert!(w.shrines.len() >= 6);
        assert_eq!(w.fragments_needed, 6);
        assert!(w.chests.len() >= 8);
        assert!(w.secrets.len() >= 3);
        assert_eq!(w.trials.len(), 2);
        assert_eq!(w.brawls.len(), 1);
        assert!(w.fishing_spots.len() >= 2);
        assert!(count(&w, tile::FUSE) >= 60 && count(&w, tile::POWDER) >= 20 && count(&w, tile::MORTAR) >= 6);
        assert!(count(&w, tile::TENT) >= 80);
        let kinds = |k: EnemyKind| w.enemies.iter().filter(|e| e.kind == k && !e.arena).count();
        assert!(kinds(EnemyKind::Firecracker) >= 4 && kinds(EnemyKind::SparkSprite) >= 4 && kinds(EnemyKind::Pinwheel) >= 4);
        let g = w.guardian.as_ref().unwrap();
        assert_eq!(g.kind, GuardianKind::PowderPhoenix);
        assert_eq!(w.phoenix_perches.len(), 3);
        for &(c, r) in &w.phoenix_perches {
            assert_eq!(w.tile_at(c, r), tile::MORTAR);
            assert_eq!(w.tile_at(c + 1, r), tile::FUSE, "the fuse reaches the mortar");
        }
    }

    fn spark(w: &mut RealmWorld, up: bool, down: bool) {
        hold(w, RealmInput { fire: true, up, down, ..Default::default() }, 1);
        idle(w, SPARK_COOL as usize + 1);
    }

    #[test]
    fn a_spark_lights_a_fuse_and_the_fire_runs_along_it() {
        let mut w = fair();
        no_enemies(&mut w);
        // La mecha del Cañón Humano: 74..=83 en la fila 79
        put(&mut w, 71.5, 80);
        w.player.facing = 1.0;
        spark(&mut w, false, false);
        let lit = (74..=83).any(|c| w.tile_at(c, 79) == tile::FUSE_LIT || w.tile_at(c, 79) == tile::AIR);
        assert!(lit, "the spark lights the fuse");
        assert!(w.fuses_lit >= 1);
        idle(&mut w, 12 * BURN_STEP as usize + BURN_LIFE as usize);
        assert!((74..=83).all(|c| w.tile_at(c, 79) != tile::FUSE), "the fire ran along the whole fuse");
        idle(&mut w, FUSE_REGROW as usize + 20);
        assert!((74..=83).all(|c| w.tile_at(c, 79) == tile::FUSE), "the fuse refills");
    }

    #[test]
    fn powder_explodes_in_a_chain() {
        let mut w = fair();
        no_enemies(&mut w);
        assert_eq!(w.tile_at(112, 71), tile::POWDER);
        let mut ev = Vec::new();
        w.explode_powder(&mut ev, 112, 79);
        idle(&mut w, 9 * CHAIN_DELAY as usize + 4);
        assert!((71..=79).all(|r| w.tile_at(112, r) == tile::AIR), "the whole partition blows up in a chain");
        assert!(w.powder_blown >= 9);
    }

    #[test]
    fn explosions_hurt_if_you_stand_too_close() {
        let mut w = fair();
        no_enemies(&mut w);
        put(&mut w, 99.4, 80);
        w.player.invuln = 0;
        let hp = w.player.hp;
        let mut ev = Vec::new();
        w.explode_powder(&mut ev, 100, 79);
        assert!(w.player.hp < hp, "the explosion next to you hurts");
        let mut w = fair();
        no_enemies(&mut w);
        put(&mut w, 96.5, 80);
        let hp = w.player.hp;
        w.explode_powder(&mut ev, 100, 79);
        assert_eq!(w.player.hp, hp, "3 tiles away, it doesn't");
    }

    #[test]
    fn the_human_cannon_launches_you_to_the_lookout() {
        let mut w = fair();
        no_enemies(&mut w);
        // Parado sobre el mortero; el fuego llega desde la mecha
        put(&mut w, 84.5, 79);
        idle(&mut w, 3);
        let mut ev = Vec::new();
        w.ignite(&mut ev, 80, 79);
        let mut top = f32::MAX;
        for _ in 0..140 {
            idle(&mut w, 1);
            top = top.min(w.player.y + w.player.h);
        }
        assert_eq!(w.mortar_launches, 1);
        assert!(top < 70.0 * TS, "flies higher than the Lookout ({})", top / TS);
        // Con ▶ en el aire cae sobre el Mirador
        let mut w = fair();
        no_enemies(&mut w);
        put(&mut w, 84.5, 79);
        idle(&mut w, 3);
        w.ignite(&mut ev, 82, 79);
        let right = RealmInput { right: true, ..Default::default() };
        for _ in 0..200 {
            let input = if w.player.vy > 0.0 && w.player.y + w.player.h < 70.0 * TS { right } else { RealmInput::default() };
            hold(&mut w, input, 1);
            if w.player.on_ground && w.mortar_launches == 1 {
                break;
            }
        }
        assert!(w.player.on_ground && ((w.player.y + w.player.h) / TS - 70.0).abs() < 0.05, "lands on the Lookout");
    }

    #[test]
    fn a_rocket_leaves_embers_you_can_climb() {
        let mut w = fair();
        no_enemies(&mut w);
        put(&mut w, 141.5, 80);
        idle(&mut w, 4);
        hold(&mut w, RealmInput { spin: true, ..Default::default() }, 1);
        idle(&mut w, 30);
        assert!(count(&w, tile::EMBER) >= 3, "the burst leaves embers");
        assert_eq!(w.tile_at(141, 77), tile::EMBER, "3 tiles above your feet");
        // Salta y queda parado en las brasas
        hold(&mut w, RealmInput { jump: true, ..Default::default() }, 22);
        idle(&mut w, 30);
        assert!(w.player.on_ground && ((w.player.y + w.player.h) / TS - 77.0).abs() < 0.05, "standing on the embers");
        idle(&mut w, EMBER_LIFE as usize);
        assert_eq!(count(&w, tile::EMBER), 0, "the embers go out");
        assert!(w.player.y + w.player.h > 77.5 * TS, "and you fall");
    }

    #[test]
    fn a_high_rocket_opens_the_powder_roof() {
        let mut w = fair();
        no_enemies(&mut w);
        put(&mut w, 128.5, 79);
        idle(&mut w, 4);
        assert_eq!(w.tile_at(128, 70), tile::POWDER);
        hold(&mut w, RealmInput { spin: true, up: true, ..Default::default() }, 1);
        idle(&mut w, 60);
        assert!((127..=129).all(|c| w.tile_at(c, 70) == tile::AIR), "the high rocket bursts the ceiling");
    }

    #[test]
    fn burning_fuse_hurts_and_bridges_collapse() {
        let mut w = fair();
        no_enemies(&mut w);
        put(&mut w, 61.5, 80);
        idle(&mut w, 3);
        let mut ev = Vec::new();
        w.ignite(&mut ev, 61, 80);
        idle(&mut w, BURN_LIFE as usize + 10);
        assert!(w.player.y + w.player.h > 80.5 * TS, "the bridge burns away and you fall");
        idle(&mut w, 60);
        // La jaula de pólvora reventó
        assert!((59..=63).all(|c| w.tile_at(c, 81) == tile::AIR));
        assert!(w.player.on_ground, "you fall onto the cage floor");
        assert_eq!(w.secrets_found, 1);
    }

    #[test]
    fn enemies_light_up_and_can_be_beaten() {
        // Petardito: si lo dejas, enciende su mecha y explota
        let mut w = fair();
        let i = w.enemies.iter().position(|e| e.kind == EnemyKind::Firecracker && !e.arena).unwrap();
        let e = w.enemies[i].clone();
        put(&mut w, (e.x + e.w * 0.5) / TS - 3.0, ((e.y + e.h) / TS).round() as i32);
        w.player.invuln = 99_999;
        let mut lit = false;
        for _ in 0..400 {
            idle(&mut w, 1);
            if w.enemies[i].state == 1 {
                lit = true;
            }
            if lit && w.enemies[i].state == 2 {
                break;
            }
        }
        assert!(lit && w.enemies[i].state == 2, "lights its fuse and blows up");
        assert!(w.enemies[i].alive, "ends up sooty");
        // Todos se derrotan con chispas
        for k in [EnemyKind::Firecracker, EnemyKind::SparkSprite, EnemyKind::Pinwheel] {
            let mut w = fair();
            let i = w.enemies.iter().position(|e| e.kind == k && !e.arena).unwrap();
            w.enemies[i].golden = false;
            w.enemies[i].hp = k.stats().2;
            let mut ev = Vec::new();
            for _ in 0..3 {
                w.enemies[i].hurt_timer = 0;
                w.damage_enemy(&mut ev, i, 1, 1.0);
            }
            assert!(!w.enemies[i].alive, "{:?} is defeated", k);
        }
    }

    #[test]
    fn the_pinwheel_is_only_stompable_when_dizzy() {
        let mut w = fair();
        let i = w.enemies.iter().position(|e| e.kind == EnemyKind::Pinwheel && !e.arena).unwrap();
        w.enemies[i].golden = false;
        w.enemies[i].hp = 2;
        idle(&mut w, 2);
        let stomp = |w: &mut RealmWorld| {
            let e = w.enemies[i].clone();
            w.player.x = e.x + e.w * 0.5 - w.player.w * 0.5;
            w.player.y = e.y - w.player.h - 4.0;
            w.player.vy = 6.0;
            w.player.on_ground = false;
            w.player.invuln = 0;
            idle(w, 2);
        };
        w.enemies[i].state = 0;
        w.enemies[i].timer = 0;
        stomp(&mut w);
        assert!(w.enemies[i].alive, "while spinning it can't be stomped");
        w.enemies[i].state = 1;
        w.enemies[i].timer = 0;
        w.enemies[i].hurt_timer = 0;
        stomp(&mut w);
        let e = &w.enemies[i];
        assert!(!e.alive, "dizzy, it can");
    }

    #[test]
    fn spark_sprites_light_fuses() {
        let mut w = fair();
        let i = w.enemies.iter().position(|e| e.kind == EnemyKind::SparkSprite && !e.arena).unwrap();
        let mut ev = Vec::new();
        w.set_tile(40, 70, tile::FUSE);
        w.enemies[i].x = 40.0 * TS + 6.0;
        w.enemies[i].y = 70.0 * TS + 6.0;
        w.enemies[i].home_x = w.enemies[i].x;
        w.enemies[i].home_y = w.enemies[i].y;
        w.sprite_step(&mut ev, i, 900.0, 900.0);
        assert_ne!(w.tile_at(40, 70), tile::FUSE, "the dancing spark lights it");
    }

    /// Despierta al Fénix y espera a que se pose en su torre
    fn wake(w: &mut RealmWorld) {
        if let Some(g) = w.guardian.as_mut() {
            g.active = true;
            g.state = 0;
            g.state_timer = 0;
            g.x = g.home_x;
            g.y = g.home_y;
        }
        for _ in 0..200 {
            idle(w, 1);
            let g = w.guardian.as_ref().unwrap();
            if g.state == 0 && g.state_timer > 3 {
                break;
            }
        }
    }

    #[test]
    fn the_phoenix_only_falls_to_its_own_mortar() {
        let mut w = fair();
        no_enemies(&mut w);
        put(&mut w, 300.5, ARENA_FLOOR);
        w.player.invuln = 99_999;
        wake(&mut w);
        idle(&mut w, 3);
        let hp0 = w.guardian.as_ref().unwrap().hp;
        let mut ev = Vec::new();
        w.damage_guardian(&mut ev, 2, None);
        assert_eq!(w.guardian.as_ref().unwrap().hp, hp0, "while perched it can't be hit");
        // Un mortero que no es el suyo no lo toca
        let k = w.phoenix_perch as usize;
        let other = w.phoenix_perches[(k + 1) % 3];
        w.fire_mortar(&mut ev, other.0, other.1);
        assert_eq!(w.guardian.as_ref().unwrap().state, 0);
        // El suyo, sí: se enciende su mecha y el fuego sube hasta el mortero
        let (c, r) = w.phoenix_perches[k];
        w.ignite(&mut ev, c + 3, ARENA_FLOOR - 1);
        let mut fell = false;
        for _ in 0..200 {
            idle(&mut w, 1);
            if w.guardian.as_ref().unwrap().state >= 3 {
                fell = true;
                break;
            }
        }
        assert!(fell, "its mortar's shot knocks it down ({}, {})", c, r);
        assert_eq!(w.phoenix_falls, 1);
        idle(&mut w, 60);
        let g = w.guardian.clone().unwrap();
        assert_eq!(g.state, 4, "stunned on the ground");
        assert!(((g.y + g.h) / TS - ARENA_FLOOR as f32).abs() < 0.05);
        // Pisarlo duele
        w.player.x = g.x + g.w * 0.5 - w.player.w * 0.5;
        w.player.y = g.y - w.player.h - 2.0;
        w.player.vy = 5.0;
        w.player.on_ground = false;
        idle(&mut w, 3);
        assert!(w.guardian.as_ref().unwrap().hp < hp0, "stomped on the ground, it hurts");
        idle(&mut w, PHOENIX_STUN as usize + 120);
        let g = w.guardian.clone().unwrap();
        assert_eq!(g.state, 0, "perches again");
    }

    #[test]
    fn a_rocket_scares_the_phoenix_to_the_next_tower() {
        let mut w = fair();
        no_enemies(&mut w);
        wake(&mut w);
        idle(&mut w, 3);
        let k = w.phoenix_perch;
        let (c, _) = w.phoenix_perches[k as usize];
        put(&mut w, c as f32 - 1.5, ARENA_FLOOR);
        w.player.invuln = 99_999;
        hold(&mut w, RealmInput { spin: true, up: true, ..Default::default() }, 1);
        let mut moved = false;
        for _ in 0..60 {
            idle(&mut w, 1);
            if w.phoenix_perch != k {
                moved = true;
                break;
            }
        }
        assert!(moved, "the rocket scares it off");
        assert_eq!(w.phoenix_perch, (k + 1) % 3);
    }

    #[test]
    fn the_phoenix_swoops_spits_embers_and_can_be_beaten() {
        let mut w = fair();
        no_enemies(&mut w);
        put(&mut w, 300.5, ARENA_FLOOR);
        w.player.invuln = 99_999;
        wake(&mut w);
        if let Some(g) = w.guardian.as_mut() {
            g.phase = 2;
        }
        let mut embers = false;
        let mut swoop = false;
        for _ in 0..1200 {
            idle(&mut w, 1);
            embers |= w.projectiles.iter().any(|p| p.kind == ProjectileKind::Ember);
            swoop |= w.guardian.as_ref().unwrap().state == 2;
        }
        assert!(embers, "phase 2: spits embers");
        assert!(swoop, "sometimes it dives");
        // Pelea completa: enciende la mecha de su torre y písalo en el suelo
        let mut won = false;
        let mut ev = Vec::new();
        for _ in 0..20_000 {
            let g = w.guardian.clone().unwrap();
            if g.defeated {
                won = true;
                break;
            }
            w.player.hp = w.player.max_hp;
            if g.state == 4 && g.hurt_timer == 0 {
                w.player.x = g.x + g.w * 0.5 - w.player.w * 0.5;
                w.player.y = g.y - w.player.h - 2.0;
                w.player.vy = 5.0;
                w.player.on_ground = false;
                idle(&mut w, 3);
                continue;
            }
            if g.state == 0 && g.state_timer == 5 {
                let (c, _) = w.phoenix_perches[w.phoenix_perch as usize];
                w.ignite(&mut ev, c + 1, ARENA_FLOOR - 1);
            }
            idle(&mut w, 1);
        }
        assert!(won, "the Powder Phoenix can be beaten");
        assert!(w.portal_open);
    }

    #[test]
    fn the_camera_shows_the_perched_phoenix_below_the_hud() {
        let mut w = fair();
        no_enemies(&mut w);
        for (k, &(c, _)) in w.phoenix_perches.clone().iter().enumerate() {
            put(&mut w, c as f32 - 4.5, ARENA_FLOOR);
            w.player.invuln = 99_999;
            wake(&mut w);
            w.phoenix_perch = k as i32;
            idle(&mut w, 80);
            let g = w.guardian.clone().unwrap();
            if g.state != 0 {
                continue;
            }
            assert!(g.y >= w.camera_y + 64.0, "tower {}: the HUD covers it", k);
        }
    }

    #[test]
    fn travel_save_and_old_saves() {
        let mut w = fair();
        // Una mecha consumida y una brasa al guardar: la mecha vuelve y la brasa no
        let mut ev = Vec::new();
        w.ignite(&mut ev, 54, 80);
        idle(&mut w, 2);
        w.fuses_lit = 7;
        w.powder_blown = 12;
        w.mortar_launches = 3;
        w.rockets_fired = 9;
        w.phoenix_falls = 2;
        w.set_tile(20, 70, tile::EMBER);
        w.embers.push((20, 70, 100));
        let s = w.to_save_string();
        let mut w2 = build_realm_world(FIREWORKS_LEVEL);
        assert!(w2.apply_save(&s));
        assert_eq!(
            (w2.fuses_lit, w2.powder_blown, w2.mortar_launches, w2.rockets_fired, w2.phoenix_falls),
            (7, 12, 3, 9, 2)
        );
        assert_eq!(w2.tile_at(54, 80), tile::FUSE);
        assert_eq!(w2.tile_at(20, 70), tile::AIR);
        let old: String = s.split('\n').filter(|l| !l.starts_with("fer=")).collect::<Vec<_>>().join("\n");
        let mut w3 = build_realm_world(FIREWORKS_LEVEL);
        assert!(w3.apply_save(&old));
        assert_eq!(w3.rockets_fired, 0);
    }
}
