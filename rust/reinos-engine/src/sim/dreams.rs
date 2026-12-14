// ============================================================================
// R-16 VALLE DE LOS SUEÑOS: un valle de almohadas bajo la luna, donde todo
// tiene sueño menos las pesadillas.
//  - X: CANCIÓN DE CUNA. Lanza una nota (con ▲/▼ en diagonal). Si toca a un
//    bicho, se duerme sobre una nube sólida: sirve de escalón, también en el
//    aire. Si toca espinas de pesadilla, las calma y las vuelve flores de
//    sueño (plataformas que se atraviesan desde abajo).
//  - Y: DESPERTADOR. Suena y despierta de un susto a los dormidos cercanos:
//    si estás parado sobre uno, te lanza por los aires (¡DESPEGUE!).
//  - Las almohadas te devuelven la caída: cuanto más alto caes, más alto
//    rebotas (con salto, todavía más).
//  - El Despertador Andante suena cada tanto y despierta a los de alrededor.
//  - El Insomne flota y lanza pesadillas. Cuando bosteza, cántale: se duerme
//    y cae. Dormido se le pisa o se le asusta con el despertador.
// ============================================================================

use crate::types::*;

use super::RealmEvent;

pub const LULLABY_COOL: i32 = 22;
pub const LULLABY_SPEED: f32 = 4.5;
pub const LULLABY_LIFE: i32 = 48;
/// Notas en el aire a la vez
pub const LULLABY_MAX: usize = 3;
/// Fotogramas que duerme un bicho (el despertador andante, menos)
pub const SLEEP: i32 = 420;
pub const SLEEP_ALARM: i32 = 200;
pub const ALARM_COOL: i32 = 40;
/// Radio del despertador (en casillas)
pub const ALARM_RADIUS: f32 = 5.0;
/// Cada cuántos fotogramas suena el Despertador Andante
pub const CLOCK_RING_EVERY: i32 = 240;
/// Impulso del despegue desde un dormido
pub const LAUNCH_V: f32 = 14.5;
/// Espinas que se calman de una sola nota
pub const FLOWER_MAX: usize = 40;
/// Alcoba del Insomne: suelo y paredes
pub const ARENA_FLOOR: i32 = 80;
pub const ARENA_L: i32 = 297;
pub const ARENA_R: i32 = 347;
/// Fila donde flota el Insomne
pub const INSOMNIAC_ROW: i32 = 72;
pub const INSOMNIAC_SLEEP: i32 = 260;

impl RealmWorld {
    /// ¿El bicho está dormido?
    pub(super) fn is_sleeping(&self, idx: usize) -> bool {
        self.sleepers.iter().any(|s| s.enemy == idx as i32)
    }

    /// X: lanza una nota de la canción de cuna
    pub(super) fn lullaby_tool(&mut self, events: &mut Vec<RealmEvent>, input: RealmInput) {
        if self.lullaby_cool > 0 {
            return;
        }
        if self.lullabies.len() >= LULLABY_MAX {
            self.lullabies.remove(0);
        }
        self.lullaby_cool = LULLABY_COOL;
        let f = if self.player.facing >= 0.0 { 1.0 } else { -1.0 };
        let (vx, vy) = if input.up {
            (f * LULLABY_SPEED * 0.75, -LULLABY_SPEED * 0.75)
        } else if input.down && !self.player.on_ground {
            (f * LULLABY_SPEED * 0.75, LULLABY_SPEED * 0.75)
        } else {
            (f * LULLABY_SPEED, 0.0)
        };
        let id = self.next_id;
        self.next_id += 1;
        let (x, y) = (self.pcx() + f * 12.0, self.pcy() - 4.0);
        self.lullabies.push(Lullaby { id, x, y, vx, vy, life: LULLABY_LIFE });
        self.fx(fxk::SPARKLE, x, y, fxc::PINK, 4);
        events.push(RealmEvent::Sfx("lullaby"));
    }

    /// Duerme al bicho sobre una nube sólida en su casilla
    pub(super) fn put_to_sleep(&mut self, events: &mut Vec<RealmEvent>, idx: usize) {
        if self.is_sleeping(idx) {
            return;
        }
        let (cx, cy, w, h, kind) = {
            let e = &self.enemies[idx];
            (e.x + e.w * 0.5, e.y + e.h * 0.5, e.w, e.h, e.kind)
        };
        let c = (cx / TS).floor() as i32;
        let r = ((cy + h * 0.5 - 1.0) / TS).floor() as i32;
        let free = self.tile_at(c, r) == tile::AIR && !self.dream_player_in_cell(c, r);
        let (sc, sr) = if free { (c, r) } else { (-1, -1) };
        if free {
            self.set_tile(c, r, tile::DOZE);
            let e = &mut self.enemies[idx];
            e.x = c as f32 * TS + (TS - w) * 0.5;
            e.y = r as f32 * TS + TS - h;
        }
        {
            let e = &mut self.enemies[idx];
            e.vx = 0.0;
            e.vy = 0.0;
            e.state = 0;
            e.timer = 0;
        }
        let timer = if kind == EnemyKind::AlarmClock { SLEEP_ALARM } else { SLEEP };
        self.sleepers.push(Sleeper { enemy: idx as i32, c: sc, r: sr, timer });
        self.dream_sleeps += 1;
        self.text(cx, cy - 20.0, "Zzz", fxc::SKY);
        self.fx(fxk::SPARKLE, cx, cy, fxc::PURPLE, 10);
        events.push(RealmEvent::Sfx("doze"));
        if self.dream_sleeps == 1 {
            self.show_hint("It fell asleep on a cloud! Hop on top • Y (alarm) launches you into the air", 260);
        }
    }

    /// Despierta al dormido `i` de la lista. Si es de un susto (despertador),
    /// salta asustado y lanza por los aires a quien esté parado encima.
    fn wake_sleeper(&mut self, events: &mut Vec<RealmEvent>, i: usize, scared: bool) {
        let s = self.sleepers.remove(i);
        let mut launched = false;
        if s.c >= 0 {
            let p = &self.player;
            let (x0, top) = (s.c as f32 * TS, s.r as f32 * TS);
            let on_top = p.on_ground
                && p.x + p.w > x0 + 2.0
                && p.x < x0 + TS - 2.0
                && (p.y + p.h - top).abs() < 3.0;
            if self.tile_at(s.c, s.r) == tile::DOZE {
                self.set_tile(s.c, s.r, tile::AIR);
            }
            if scared && on_top {
                self.player.vy = -LAUNCH_V;
                self.player.on_ground = false;
                self.player.jump_rising = false;
                self.player.air_jumps = if self.upgrades.double_jump { 1 } else { 0 };
                self.dream_launches += 1;
                launched = true;
            }
        }
        let idx = s.enemy as usize;
        if idx < self.enemies.len() && self.enemies[idx].alive {
            let (x, y) = {
                let e = &mut self.enemies[idx];
                if scared {
                    e.vy = -5.0;
                    e.on_ground = false;
                    e.hurt_timer = e.hurt_timer.max(10);
                }
                (e.x + e.w * 0.5, e.y)
            };
            if scared {
                self.text(x, y - 10.0, "¡!", fxc::YELLOW);
            }
        }
        if launched {
            let (x, y) = (self.pcx(), self.player.y + self.player.h);
            self.text(x, y - 46.0, "LIFTOFF!", fxc::PINK);
            self.fx(fxk::BURST, x, y, fxc::PINK, 14);
            events.extend([RealmEvent::Sfx("launch"), RealmEvent::Haptic("medium")]);
        }
    }

    fn dream_player_in_cell(&self, c: i32, r: i32) -> bool {
        let p = &self.player;
        let (x0, y0) = (c as f32 * TS, r as f32 * TS);
        p.x + p.w > x0 + 1.0 && p.x < x0 + TS - 1.0 && p.y + p.h > y0 + 1.0 && p.y < y0 + TS - 1.0
    }

    /// Calma las espinas de pesadilla conectadas a (c, r): se vuelven flores
    fn calm_thorns(&mut self, events: &mut Vec<RealmEvent>, c: i32, r: i32) {
        let mut stack = vec![(c, r)];
        let mut done = 0usize;
        while let Some((cc, rr)) = stack.pop() {
            if done >= FLOWER_MAX || self.tile_at(cc, rr) != tile::NIGHTMARE {
                continue;
            }
            self.set_tile(cc, rr, tile::DREAM_FLOWER);
            done += 1;
            let (x, y) = (cc as f32 * TS + 16.0, rr as f32 * TS + 16.0);
            if done % 2 == 1 {
                self.fx(fxk::SPARKLE, x, y, fxc::PINK, 3);
            }
            stack.extend([(cc + 1, rr), (cc - 1, rr), (cc, rr + 1), (cc, rr - 1)]);
        }
        if done > 0 {
            self.dream_flowers += done as i32;
            let (x, y) = (c as f32 * TS + 16.0, r as f32 * TS);
            self.text(x, y - 10.0, "FLOWERS!", fxc::PINK);
            events.push(RealmEvent::Sfx("bloom"));
            if self.dream_flowers == done as i32 {
                self.show_hint("The thorns calmed down: you can cross the dream flowers from below", 220);
            }
        }
    }

    /// Las notas vuelan y duermen a quien tocan
    fn update_lullabies(&mut self, events: &mut Vec<RealmEvent>) {
        let notes = std::mem::take(&mut self.lullabies);
        let mut keep = Vec::with_capacity(notes.len());
        for mut n in notes {
            n.life -= 1;
            n.x += n.vx;
            n.y += n.vy + ((n.life as f32) * 0.5).sin() * 0.9;
            if n.life % 5 == 0 {
                self.fx(fxk::SPARKLE, n.x, n.y, fxc::PINK, 1);
            }
            // Espinas y paredes
            let (c, r) = ((n.x / TS).floor() as i32, (n.y / TS).floor() as i32);
            let t = self.tile_at(c, r);
            if t == tile::NIGHTMARE {
                self.calm_thorns(events, c, r);
                continue;
            }
            if is_solid(t) && t != tile::DOZE {
                self.fx(fxk::SPARKLE, n.x, n.y, fxc::PURPLE, 4);
                continue;
            }
            // Bichos
            let mut hit = None;
            for idx in 0..self.enemies.len() {
                let e = &self.enemies[idx];
                if !e.alive || self.enemy_dormant(idx) || self.is_sleeping(idx) {
                    continue;
                }
                if n.x > e.x - 6.0 && n.x < e.x + e.w + 6.0 && n.y > e.y - 6.0 && n.y < e.y + e.h + 6.0 {
                    hit = Some(idx);
                    break;
                }
            }
            if let Some(idx) = hit {
                self.put_to_sleep(events, idx);
                continue;
            }
            // El Insomne: sólo se duerme si está bostezando
            if self.lullaby_hits_insomniac(events, n.x, n.y) {
                continue;
            }
            if n.life > 0 {
                keep.push(n);
            }
        }
        self.lullabies = keep;
    }

    fn lullaby_hits_insomniac(&mut self, events: &mut Vec<RealmEvent>, x: f32, y: f32) -> bool {
        let Some(g) = self.guardian.as_mut() else {
            return false;
        };
        if g.kind != GuardianKind::Insomniac || !g.active || g.defeated {
            return false;
        }
        if !(x > g.x - 6.0 && x < g.x + g.w + 6.0 && y > g.y - 6.0 && y < g.y + g.h + 6.0) {
            return false;
        }
        let (gx, gy) = (g.x + g.w * 0.5, g.y);
        match g.state {
            2 => {
                g.state = 4;
                g.state_timer = 0;
                g.stun = if g.phase == 2 { INSOMNIAC_SLEEP - 40 } else { INSOMNIAC_SLEEP };
                g.vy = 0.0;
                g.vx = 0.0;
                self.text(gx, gy - 14.0, "FELL ASLEEP!", fxc::SKY);
                self.fx(fxk::SPARKLE, gx, gy + 20.0, fxc::PURPLE, 18);
                events.extend([RealmEvent::Sfx("doze"), RealmEvent::Haptic("success")]);
                self.show_hint("It's asleep! Stomp it or give it a scare with the alarm (Y)", 240);
            }
            4 => {}
            _ => {
                self.text(gx, gy - 14.0, "IT'S NOT SLEEPY! Wait for it to yawn", fxc::PURPLE);
                events.push(RealmEvent::Sfx("goal_locked"));
            }
        }
        true
    }

    /// Y: el despertador suena y despierta de un susto a los de alrededor
    pub(super) fn alarm_tool(&mut self, events: &mut Vec<RealmEvent>) {
        if self.alarm_cool > 0 {
            return;
        }
        self.alarm_cool = ALARM_COOL;
        let (px, py) = (self.pcx(), self.pcy());
        let radius = ALARM_RADIUS * TS;
        self.fx(fxk::RING, px, py, fxc::YELLOW, 18);
        events.push(RealmEvent::Sfx("alarm"));
        let woke = self.wake_near(events, px, py, radius, usize::MAX);
        // Los despiertos se espantan y retroceden
        for idx in 0..self.enemies.len() {
            let e = &mut self.enemies[idx];
            if !e.alive || e.night_only {
                continue;
            }
            let (dx, dy) = (e.x + e.w * 0.5 - px, e.y + e.h * 0.5 - py);
            if dx.hypot(dy) < radius * 0.6 {
                e.x += dx.signum() * 6.0;
                e.dir = if dx >= 0.0 { 1.0 } else { -1.0 };
            }
        }
        // El Insomne dormido: ¡susto!
        let scare = match self.guardian.as_ref() {
            Some(g) => {
                g.kind == GuardianKind::Insomniac
                    && g.active
                    && !g.defeated
                    && g.state == 4
                    && (g.x + g.w * 0.5 - px).hypot(g.y + g.h * 0.5 - py) < radius + g.w * 0.5
            }
            None => false,
        };
        if scare {
            self.insomniac_scares += 1;
            let (gx, gy) = {
                let g = self.guardian.as_ref().unwrap();
                (g.x + g.w * 0.5, g.y)
            };
            self.text(gx, gy - 30.0, "BOO!", fxc::YELLOW);
            self.shake = self.shake.max(6.0);
            self.damage_guardian(events, 3, None);
            if let Some(g) = self.guardian.as_mut() {
                if !g.defeated {
                    g.stun = 0;
                    g.state = 3;
                    g.state_timer = 0;
                    g.vy = -4.0;
                }
            }
        } else if woke == 0 {
            self.text(px, py - 30.0, "RIIING!", fxc::YELLOW);
        }
    }

    /// Los dormidos cuentan su sueño y se despiertan solos al terminar
    fn update_sleepers(&mut self, events: &mut Vec<RealmEvent>) {
        let mut i = 0;
        while i < self.sleepers.len() {
            let idx = self.sleepers[i].enemy as usize;
            let alive = idx < self.enemies.len() && self.enemies[idx].alive;
            if !alive {
                let s = self.sleepers.remove(i);
                if s.c >= 0 && self.tile_at(s.c, s.r) == tile::DOZE {
                    self.set_tile(s.c, s.r, tile::AIR);
                }
                continue;
            }
            self.sleepers[i].timer -= 1;
            let t = self.sleepers[i].timer;
            if t % 45 == 0 {
                let e = &self.enemies[idx];
                let (x, y) = (e.x + e.w * 0.5 + 6.0, e.y - 4.0);
                self.fx(fxk::SPARKLE, x, y, fxc::SKY, 1);
            }
            if t <= 0 {
                self.wake_sleeper(events, i, false);
                continue;
            }
            i += 1;
        }
    }

    /// Despierta (de un susto) a los dormidos a menos de `radius` de (x, y)
    fn wake_near(&mut self, events: &mut Vec<RealmEvent>, x: f32, y: f32, radius: f32, except: usize) -> i32 {
        let mut woke = 0;
        let mut i = 0;
        while i < self.sleepers.len() {
            let idx = self.sleepers[i].enemy as usize;
            let near = idx != except && idx < self.enemies.len() && {
                let e = &self.enemies[idx];
                (e.x + e.w * 0.5 - x).hypot(e.y + e.h * 0.5 - y) < radius
            };
            if near {
                self.wake_sleeper(events, i, true);
                woke += 1;
            } else {
                i += 1;
            }
        }
        woke
    }

    /// Las espinas de pesadilla pinchan al tocarlas
    fn thorn_touch(&mut self, events: &mut Vec<RealmEvent>) {
        let p = &self.player;
        let c0 = ((p.x - 1.0) / TS).floor() as i32;
        let c1 = ((p.x + p.w + 1.0) / TS).floor() as i32;
        let r0 = ((p.y - 1.0) / TS).floor() as i32;
        let r1 = ((p.y + p.h + 1.0) / TS).floor() as i32;
        let mut hit: Option<f32> = None;
        for r in r0..=r1 {
            for c in c0..=c1 {
                if self.tile_at(c, r) == tile::NIGHTMARE {
                    hit = Some(c as f32 * TS + 16.0);
                }
            }
        }
        if let Some(x) = hit {
            let fresh = self.player.invuln == 0;
            self.hurt_player(events, x);
            if fresh && self.dream_hint_cool == 0 {
                self.dream_hint_cool = 600;
                self.show_hint("Nightmare thorns! Sing them a lullaby (X) to calm them", 240);
            }
        }
    }

    /// Oveja Soñadora: da saltitos hacia ti
    pub(super) fn sheep_step(&mut self, idx: usize, dx: f32, dy: f32) {
        {
            let e = &mut self.enemies[idx];
            if e.on_ground && e.hurt_timer == 0 {
                e.timer += 1;
                let near = dx.abs() < 240.0 && dy.abs() < 120.0;
                if (near && e.timer >= 55) || e.timer >= 110 {
                    if near {
                        e.dir = if dx > 0.0 { 1.0 } else { -1.0 };
                    }
                    e.timer = 0;
                    e.vy = -6.5;
                    e.on_ground = false;
                }
            }
        }
        let airborne = !self.enemies[idx].on_ground;
        self.walker_step(idx, if airborne { 1.9 } else { 0.0 });
        let e = &mut self.enemies[idx];
        e.state = if e.on_ground { 0 } else { 1 };
    }

    /// Pesadillo: flota sobre su casa y, si pasas por debajo, se lanza en
    /// picada; luego vuelve
    pub(super) fn nightmare_step(&mut self, idx: usize, dx: f32, dy: f32) {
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
                let step = 1.5_f32.min(d);
                e.x += hx / d * step;
                e.y += hy / d * step;
                if hx.abs() > 2.0 {
                    e.dir = if hx > 0.0 { 1.0 } else { -1.0 };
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
                let tx = e.home_x + (t * 0.025).sin() * 50.0;
                let ty = e.home_y + (t * 0.06).sin() * 10.0;
                if (tx - e.x).abs() > 1.0 {
                    e.dir = if tx > e.x { 1.0 } else { -1.0 };
                }
                e.x += (tx - e.x) * 0.05;
                e.y += (ty - e.y) * 0.05;
                if e.timer == 0 && dx.abs() < 170.0 && dy > 20.0 && dy < 240.0 {
                    let d = dx.hypot(dy).max(1.0);
                    e.vx = dx / d * 3.0;
                    e.vy = dy / d * 3.0;
                    e.dir = if dx > 0.0 { 1.0 } else { -1.0 };
                    e.state = 1;
                    e.timer = ((d / 3.0) as i32 + 14).min(80);
                }
            }
        }
    }

    /// Despertador Andante: camina y cada tanto suena (state 1), despertando
    /// de un susto a los dormidos de alrededor
    pub(super) fn alarm_clock_step(&mut self, events: &mut Vec<RealmEvent>, idx: usize) {
        let ringing = self.enemies[idx].state == 1;
        self.walker_step(idx, if ringing { 0.0 } else { 0.9 });
        let (ring, x, y) = {
            let e = &mut self.enemies[idx];
            e.timer += 1;
            let mut ring = false;
            if ringing {
                if e.timer >= 40 {
                    e.state = 0;
                    e.timer = 0;
                }
            } else if e.timer >= CLOCK_RING_EVERY {
                e.state = 1;
                e.timer = 0;
                ring = true;
            }
            (ring, e.x + e.w * 0.5, e.y + e.h * 0.5)
        };
        if ring {
            let near = (x - self.pcx()).abs() < 520.0 && (y - self.pcy()).abs() < 360.0;
            if near {
                events.push(RealmEvent::Sfx("clock_ring"));
                self.fx(fxk::RING, x, y, fxc::YELLOW, 10);
            }
            self.wake_near(events, x, y, ALARM_RADIUS * TS, idx);
        }
    }

    /// El Insomne: flota y lanza pesadillas; cada tanto baja a bostezar.
    /// state: 0 flota, 1 baja, 2 bosteza, 3 sube, 4 duerme
    fn update_insomniac(&mut self, events: &mut Vec<RealmEvent>) {
        let (px, py) = (self.pcx(), self.pcy());
        let Some(g) = self.guardian.as_ref() else {
            return;
        };
        if g.kind != GuardianKind::Insomniac || !g.active || g.defeated {
            return;
        }
        let mut g = g.clone();
        let floor = ARENA_FLOOR as f32 * TS;
        let lo = ARENA_L as f32 * TS + 6.0;
        let hi = ARENA_R as f32 * TS - g.w - 6.0;
        let low_y = floor - g.h - 8.0;
        let rage = g.phase == 2;
        let gx = g.x + g.w * 0.5;
        let mut orbs: Vec<(f32, f32, f32, f32)> = Vec::new();
        let mut yawn = false;
        let mut thud = false;
        // (step_guardian ya avanza state_timer en cada fotograma)
        match g.state {
            1 => {
                g.y = (g.y + 2.2).min(low_y);
                if g.y >= low_y {
                    g.state = 2;
                    g.state_timer = 0;
                    yawn = true;
                }
            }
            2 => {
                let len = if rage { 75 } else { 110 };
                g.y = low_y + (g.state_timer as f32 * 0.1).sin() * 2.0;
                if g.state_timer >= len {
                    g.state = 3;
                    g.state_timer = 0;
                }
            }
            3 => {
                g.vy = 0.0;
                g.y = (g.y - 2.0).max(g.home_y);
                if g.y <= g.home_y {
                    g.state = 0;
                    g.state_timer = 0;
                }
            }
            4 => {
                // Dormido: cae al suelo y ronca
                if g.y + g.h < floor {
                    g.vy = (g.vy + 0.45).min(9.0);
                    g.y = (g.y + g.vy).min(floor - g.h);
                    if g.y + g.h >= floor {
                        thud = true;
                        g.vy = 0.0;
                    }
                }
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
                let tx = (px - g.w * 0.5).clamp(lo, hi);
                let sp = if rage { 2.2 } else { 1.6 };
                g.x += ((tx - g.x) * 0.03).clamp(-sp, sp);
                g.vx = if tx > g.x { 1.0 } else { -1.0 };
                g.y = g.home_y + (g.state_timer as f32 * 0.05).sin() * 10.0;
                let every = if rage { 70 } else { 100 };
                if g.state_timer % every == every / 2 {
                    let (ox, oy) = (gx, g.y + g.h * 0.7);
                    let (dx, dy) = (px - ox, py - oy);
                    let d = dx.hypot(dy).max(1.0);
                    let sp = if rage { 3.6 } else { 3.0 };
                    orbs.push((ox, oy, dx / d * sp, dy / d * sp));
                    if rage {
                        let a = 0.35_f32;
                        let (cs, sn) = (a.cos(), a.sin());
                        let (vx, vy) = (dx / d * sp, dy / d * sp);
                        orbs.push((ox, oy, vx * cs - vy * sn, vx * sn + vy * cs));
                        orbs.push((ox, oy, vx * cs + vy * sn, -vx * sn + vy * cs));
                    }
                }
                let wait = if rage { 230 } else { 300 };
                if g.state_timer >= wait {
                    g.state = 1;
                    g.state_timer = 0;
                }
            }
        }
        g.x = g.x.clamp(lo, hi);
        self.guardian = Some(g.clone());
        let cx = g.x + g.w * 0.5;
        if yawn {
            events.push(RealmEvent::Sfx("yawn"));
            self.text(cx, g.y - 12.0, "YAWN!", fxc::SKY);
            if self.dream_hint_cool == 0 {
                self.dream_hint_cool = 420;
                self.show_hint("It's yawning! Sing it a lullaby (X) now", 200);
            }
        }
        if thud {
            self.shake = self.shake.max(5.0);
            self.fx(fxk::DUST, cx, floor, fxc::WHITE, 12);
            events.push(RealmEvent::Sfx("slam"));
        }
        if g.state == 4 && g.state_timer % 40 == 0 {
            self.fx(fxk::SPARKLE, cx + 20.0, g.y, fxc::SKY, 2);
        }
        if !orbs.is_empty() {
            events.push(RealmEvent::Sfx("nightmare_orb"));
        }
        for (x, y, vx, vy) in orbs {
            let id = self.next_id;
            self.next_id += 1;
            self.projectiles.push(Projectile {
                id,
                kind: ProjectileKind::NightmareOrb,
                x,
                y,
                vx,
                vy,
                color: paint::NONE,
                life: 200,
                max_life: 200,
                player_owned: false,
                radius: 8.0,
            });
        }
    }

    pub(super) fn update_dreams(&mut self, events: &mut Vec<RealmEvent>) {
        if self.realm != RealmId::Dreams {
            return;
        }
        if self.lullaby_cool > 0 {
            self.lullaby_cool -= 1;
        }
        if self.alarm_cool > 0 {
            self.alarm_cool -= 1;
        }
        if self.dream_hint_cool > 0 {
            self.dream_hint_cool -= 1;
        }
        self.update_lullabies(events);
        self.update_sleepers(events);
        self.thorn_touch(events);
        self.update_insomniac(events);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gen::build_realm_world;

    pub const DREAMS_LEVEL: usize = 15;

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

    fn dreams() -> RealmWorld {
        let mut w = build_realm_world(DREAMS_LEVEL);
        idle(&mut w, 5);
        w
    }

    fn no_enemies(w: &mut RealmWorld) {
        for e in w.enemies.iter_mut() {
            e.alive = false;
            e.respawn_timer = 1_000_000;
        }
    }

    fn first(w: &RealmWorld, k: EnemyKind) -> usize {
        w.enemies.iter().position(|e| e.kind == k && !e.arena).unwrap()
    }

    /// Revive al bicho `idx` con el centro en la columna `c` y los pies en `foot`
    fn revive(w: &mut RealmWorld, idx: usize, c: i32, foot: i32) {
        let e = &mut w.enemies[idx];
        e.alive = true;
        e.hp = e.max_hp;
        e.respawn_timer = 0;
        e.x = c as f32 * TS + (TS - e.w) * 0.5;
        e.y = foot as f32 * TS - e.h;
        e.home_x = e.x;
        e.home_y = e.y;
        e.vx = 0.0;
        e.vy = 0.0;
        e.state = 0;
        e.timer = -100_000;
        e.on_ground = true;
        e.hurt_timer = 0;
    }

    fn sing(w: &mut RealmWorld, up: bool) {
        let mut ev = Vec::new();
        w.lullaby_cool = 0;
        w.lullaby_tool(&mut ev, RealmInput { up, ..Default::default() });
    }

    fn ring(w: &mut RealmWorld) {
        let mut ev = Vec::new();
        w.alarm_cool = 0;
        w.alarm_tool(&mut ev);
    }

    #[test]
    fn the_map_has_its_pieces() {
        let w = build_realm_world(DREAMS_LEVEL);
        assert_eq!(w.realm, RealmId::Dreams);
        assert_eq!((w.cols, w.play_rows()), (360, 100));
        assert!(w.shrines.len() >= 6);
        assert_eq!(w.fragments_needed, 6);
        assert!(w.chests.len() >= 8);
        assert!(w.secrets.len() >= 3);
        assert_eq!(w.trials.len(), 2);
        assert_eq!(w.brawls.len(), 1);
        assert!(w.fishing_spots.len() >= 2);
        let count = |t: u8| w.tiles.iter().filter(|&&x| x == t).count();
        assert!(count(tile::PILLOW) >= 40, "pillows: {}", count(tile::PILLOW));
        assert!(count(tile::NIGHTMARE) >= 30, "thorns: {}", count(tile::NIGHTMARE));
        assert!(count(tile::DREAM_FLOWER) >= 8);
        assert_eq!(count(tile::DOZE), 0);
        let kinds = |k: EnemyKind| w.enemies.iter().filter(|e| e.kind == k && !e.arena).count();
        assert!(kinds(EnemyKind::DreamSheep) >= 4 && kinds(EnemyKind::Nightmare) >= 4 && kinds(EnemyKind::AlarmClock) >= 4);
        let g = w.guardian.as_ref().unwrap();
        assert_eq!(g.kind, GuardianKind::Insomniac);
        // Los objetivos no quedan enterrados
        for f in &w.fragments {
            let (c, r) = ((f.x / TS).floor() as i32, (f.y / TS).floor() as i32);
            assert!(!is_solid(w.tile_at(c, r)), "star inside a block at ({}, {})", c, r);
        }
    }

    #[test]
    fn the_lullaby_puts_critters_to_sleep_on_a_solid_cloud() {
        let mut w = dreams();
        no_enemies(&mut w);
        let idx = first(&w, EnemyKind::DreamSheep);
        revive(&mut w, idx, 47, 80);
        put(&mut w, 43.5, 80);
        w.player.facing = 1.0;
        sing(&mut w, false);
        for _ in 0..60 {
            idle(&mut w, 1);
            if w.is_sleeping(idx) {
                break;
            }
        }
        assert!(w.is_sleeping(idx), "the note puts it to sleep");
        assert_eq!(w.tile_at(47, 79), tile::DOZE, "sleeps on a cloud");
        assert_eq!(w.dream_sleeps, 1);
        assert!(w.lullabies.is_empty(), "the note gets used up");
        // Dormida no muerde y no se mueve
        let (x0, hp0) = (w.enemies[idx].x, w.player.hp);
        w.player.invuln = 0;
        put(&mut w, 46.5, 80);
        idle(&mut w, 60);
        assert_eq!(w.player.hp, hp0, "asleep it doesn't hurt");
        assert_eq!(w.enemies[idx].x, x0);
        // Se puede subir encima
        put(&mut w, 47.5, 76);
        w.player.on_ground = false;
        idle(&mut w, 40);
        assert!(w.player.on_ground);
        assert!(((w.player.y + w.player.h) / TS - 79.0).abs() < 0.05, "standing on the cloud");
        // Al rato se despierta sola y la nube desaparece
        idle(&mut w, SLEEP as usize);
        assert!(!w.is_sleeping(idx));
        assert_eq!(w.tile_at(47, 79), tile::AIR);
    }

    #[test]
    fn a_sleeping_flyer_is_a_floating_platform() {
        let mut w = dreams();
        no_enemies(&mut w);
        let idx = first(&w, EnemyKind::Nightmare);
        revive(&mut w, idx, 46, 75);
        put(&mut w, 42.5, 80);
        let mut ev = Vec::new();
        w.put_to_sleep(&mut ev, idx);
        assert_eq!(w.tile_at(46, 74), tile::DOZE);
        let x0 = (w.enemies[idx].x, w.enemies[idx].y);
        put(&mut w, 46.5, 71);
        w.player.on_ground = false;
        idle(&mut w, 40);
        assert!(w.player.on_ground);
        assert!(((w.player.y + w.player.h) / TS - 74.0).abs() < 0.05, "the cloud floats in the air");
        assert_eq!((w.enemies[idx].x, w.enemies[idx].y), x0, "asleep it doesn't fly");
    }

    #[test]
    fn the_alarm_launches_you_from_a_sleeper() {
        let mut w = dreams();
        no_enemies(&mut w);
        let idx = first(&w, EnemyKind::DreamSheep);
        revive(&mut w, idx, 46, 80);
        let mut ev = Vec::new();
        w.put_to_sleep(&mut ev, idx);
        put(&mut w, 46.5, 79);
        idle(&mut w, 2);
        assert!(w.player.on_ground);
        let foot0 = w.player.y + w.player.h;
        ring(&mut w);
        assert!(!w.is_sleeping(idx), "the alarm wakes it up");
        assert_eq!(w.tile_at(46, 79), tile::AIR);
        assert_eq!(w.dream_launches, 1);
        let mut top = foot0;
        for _ in 0..60 {
            idle(&mut w, 1);
            top = top.min(w.player.y + w.player.h);
        }
        assert!(foot0 - top > 5.0 * TS, "liftoff! went up {} px", foot0 - top);
        // Sin nadie dormido no pasa nada
        put(&mut w, 46.5, 80);
        idle(&mut w, 60);
        ring(&mut w);
        assert_eq!(w.dream_launches, 1);
    }

    #[test]
    fn walking_alarm_clocks_wake_the_sleepers_around() {
        let mut w = dreams();
        no_enemies(&mut w);
        let sheep = first(&w, EnemyKind::DreamSheep);
        let clock = first(&w, EnemyKind::AlarmClock);
        revive(&mut w, sheep, 45, 80);
        revive(&mut w, clock, 49, 80);
        let mut ev = Vec::new();
        w.put_to_sleep(&mut ev, sheep);
        put(&mut w, 40.5, 80);
        w.enemies[clock].timer = CLOCK_RING_EVERY - 2;
        idle(&mut w, 4);
        assert_eq!(w.enemies[clock].state, 1, "rings");
        assert!(!w.is_sleeping(sheep), "wakes up the sheep");
        // Al despertador andante la canción le dura menos
        w.put_to_sleep(&mut ev, clock);
        let s = w.sleepers.iter().find(|s| s.enemy == clock as i32).unwrap();
        assert_eq!(s.timer, SLEEP_ALARM);
    }

    #[test]
    fn the_lullaby_turns_thorns_into_flowers() {
        let mut w = dreams();
        no_enemies(&mut w);
        assert_eq!(w.tile_at(112, 76), tile::NIGHTMARE);
        // Las espinas pinchan
        put(&mut w, 111.5, 80);
        w.player.x = 112.0 * TS - w.player.w - 0.5;
        w.player.invuln = 0;
        let hp0 = w.player.hp;
        idle(&mut w, 2);
        assert!(w.player.hp < hp0, "the thorns prick");
        // La canción las calma: el muro entero se vuelve flores
        put(&mut w, 109.5, 80);
        w.player.facing = 1.0;
        sing(&mut w, false);
        idle(&mut w, 30);
        let flowers = (73..80).flat_map(|r| (112..114).map(move |c| (c, r)));
        for (c, r) in flowers {
            assert_eq!(w.tile_at(c, r), tile::DREAM_FLOWER, "flower at ({}, {})", c, r);
        }
        assert_eq!(w.dream_flowers, 14);
        // Las flores se cruzan caminando
        w.player.invuln = 0;
        hold(&mut w, RealmInput { right: true, ..Default::default() }, 60);
        assert!(w.pcx() > 114.0 * TS, "goes through the flowers");
        // El foso: calmado se pisa, y con ▼ se baja a la gruta
        put(&mut w, 118.5, 80);
        w.player.facing = 1.0;
        sing(&mut w, false);
        w.lullabies[0].vy = 2.0;
        idle(&mut w, 30);
        assert_eq!(w.tile_at(125, 80), tile::DREAM_FLOWER);
        assert_eq!(w.tile_at(125, 81), tile::DREAM_FLOWER);
        put(&mut w, 125.5, 80);
        idle(&mut w, 20);
        assert!(((w.player.y + w.player.h) / TS - 80.0).abs() < 0.05, "you can walk on the flowers");
        hold(&mut w, RealmInput { down: true, ..Default::default() }, 40);
        assert!(w.player.y > 82.0 * TS, "with ▼ you go down to the grotto");
    }

    #[test]
    fn pillows_bounce_higher_the_more_you_fall() {
        let mut w = dreams();
        no_enemies(&mut w);
        assert_eq!(w.tile_at(67, 80), tile::PILLOW);
        put(&mut w, 67.5, 77);
        w.player.on_ground = false;
        // Apex de cada rebote (en píxeles sobre el suelo)
        let floor = 80.0 * TS;
        let mut apexes = Vec::new();
        let mut prev_vy = 0.0_f32;
        let mut top = floor;
        for _ in 0..400 {
            idle(&mut w, 1);
            top = top.min(w.player.y + w.player.h);
            if prev_vy < 0.0 && w.player.vy >= 0.0 {
                apexes.push(floor - top);
                top = floor;
            }
            prev_vy = w.player.vy;
            if apexes.len() >= 4 {
                break;
            }
        }
        assert!(apexes.len() >= 3, "bounces: {:?}", apexes);
        assert!(apexes[1] > apexes[0] && apexes[2] >= apexes[1] - 2.0, "higher each time: {:?}", apexes);
        assert!(w.pillow_bounces >= 3);
        // Con salto, todavía más alto (llega a la columna de 6 casillas)
        let mut best = 0.0_f32;
        for _ in 0..400 {
            hold(&mut w, RealmInput { jump: true, ..Default::default() }, 1);
            best = best.max(floor - (w.player.y + w.player.h));
        }
        assert!(best > 6.0 * TS, "with a jump it goes up {} px", best);
        // Con ▼ se queda quieto
        put(&mut w, 67.5, 77);
        w.player.on_ground = false;
        hold(&mut w, RealmInput { down: true, ..Default::default() }, 60);
        assert!(w.player.on_ground && w.player.vy == 0.0, "with ▼ it doesn't bounce");
    }

    fn wake_insomniac(w: &mut RealmWorld) {
        if let Some(g) = w.guardian.as_mut() {
            g.active = true;
            g.state = 0;
            g.state_timer = 0;
            g.x = g.home_x;
            g.y = g.home_y;
        }
    }

    #[test]
    fn the_insomniac_only_sleeps_while_it_yawns() {
        let mut w = dreams();
        no_enemies(&mut w);
        let g0 = w.guardian.clone().unwrap();
        let gc = (g0.home_x + g0.w * 0.5) / TS;
        put(&mut w, gc, ARENA_FLOOR);
        w.player.invuln = 99_999;
        wake_insomniac(&mut w);
        idle(&mut w, 2);
        let mut ev = Vec::new();
        w.damage_guardian(&mut ev, 2, None);
        assert_eq!(w.guardian.as_ref().unwrap().hp, g0.hp, "awake it doesn't hurt");
        // Una nota sin bostezo no lo duerme
        let g = w.guardian.clone().unwrap();
        assert!(w.lullaby_hits_insomniac(&mut ev, g.x + g.w * 0.5, g.y + g.h * 0.5));
        assert_eq!(w.guardian.as_ref().unwrap().state, 0);
        // Lanza pesadillas
        let mut orbs = false;
        for _ in 0..200 {
            idle(&mut w, 1);
            orbs |= w.projectiles.iter().any(|p| p.kind == ProjectileKind::NightmareOrb);
        }
        assert!(orbs, "throws nightmares");
        // Espera el bostezo y cántale
        let mut slept = false;
        for _ in 0..600 {
            let g = w.guardian.clone().unwrap();
            w.player.facing = if g.x + g.w * 0.5 > w.pcx() { 1.0 } else { -1.0 };
            if g.state == 2 {
                hold(&mut w, RealmInput { fire: true, ..Default::default() }, 1);
            } else {
                idle(&mut w, 1);
            }
            if w.guardian.as_ref().unwrap().state == 4 {
                slept = true;
                break;
            }
        }
        assert!(slept, "falls asleep when it yawns");
        idle(&mut w, 40);
        let g = w.guardian.clone().unwrap();
        assert!(((g.y + g.h) / TS - ARENA_FLOOR as f32).abs() < 0.05, "asleep it falls to the ground");
        // El despertador le da un susto
        put(&mut w, (g.x + g.w * 0.5) / TS - 3.0, ARENA_FLOOR);
        ring(&mut w);
        let g2 = w.guardian.clone().unwrap();
        assert!(g2.hp < g0.hp, "boo!");
        assert_eq!(w.insomniac_scares, 1);
        assert_eq!(g2.state, 3, "wakes up and rises");
    }

    #[test]
    fn phase_two_throws_more_and_the_insomniac_can_be_beaten() {
        let mut w = dreams();
        no_enemies(&mut w);
        let g0 = w.guardian.clone().unwrap();
        let gc = (g0.home_x + g0.w * 0.5) / TS;
        put(&mut w, gc - 4.0, ARENA_FLOOR);
        w.player.invuln = 99_999;
        wake_insomniac(&mut w);
        if let Some(g) = w.guardian.as_mut() {
            g.phase = 2;
        }
        let mut most = 0;
        for _ in 0..120 {
            idle(&mut w, 1);
            most = most.max(w.projectiles.iter().filter(|p| p.kind == ProjectileKind::NightmareOrb).count());
        }
        assert!(most >= 3, "phase 2: three nightmares at once");
        let mut won = false;
        for _ in 0..20_000 {
            let g = w.guardian.clone().unwrap();
            if g.defeated {
                won = true;
                break;
            }
            w.player.hp = w.player.max_hp;
            if g.state == 4 && g.hurt_timer == 0 && g.vy == 0.0 && g.y + g.h >= ARENA_FLOOR as f32 * TS - 0.5 {
                w.player.x = g.x + g.w * 0.5 - w.player.w * 0.5;
                w.player.y = g.y - w.player.h - 2.0;
                w.player.vy = 5.0;
                w.player.on_ground = false;
                idle(&mut w, 3);
                continue;
            }
            if g.state == 1 && g.state_timer == 1 {
                // Se aparta para cantarle de lado
                let side = if g.x + g.w * 0.5 > ARENA_L as f32 * TS + 12.0 * TS { -4.0 } else { 4.0 };
                put(&mut w, (g.x + g.w * 0.5) / TS + side, ARENA_FLOOR);
            }
            w.player.facing = if g.x + g.w * 0.5 > w.pcx() { 1.0 } else { -1.0 };
            if g.state == 2 && w.lullaby_cool == 0 && w.lullabies.is_empty() {
                hold(&mut w, RealmInput { fire: true, ..Default::default() }, 1);
            } else {
                idle(&mut w, 1);
            }
        }
        assert!(won, "The Insomniac can be beaten");
        assert!(w.portal_open);
    }

    #[test]
    fn travel_save_and_old_saves() {
        let mut w = dreams();
        no_enemies(&mut w);
        let idx = first(&w, EnemyKind::DreamSheep);
        revive(&mut w, idx, 46, 80);
        let mut ev = Vec::new();
        w.put_to_sleep(&mut ev, idx);
        w.set_tile(112, 76, tile::DREAM_FLOWER);
        w.dream_sleeps = 9;
        w.dream_flowers = 14;
        w.dream_launches = 3;
        w.insomniac_scares = 2;
        w.pillow_bounces = 21;
        let s = w.to_save_string();
        let mut w2 = build_realm_world(DREAMS_LEVEL);
        assert!(w2.apply_save(&s));
        assert_eq!(
            (w2.dream_sleeps, w2.dream_flowers, w2.dream_launches, w2.insomniac_scares, w2.pillow_bounces),
            (9, 14, 3, 2, 21)
        );
        assert_eq!(w2.tile_at(112, 76), tile::DREAM_FLOWER, "the flowers are saved");
        assert_eq!(w2.tile_at(46, 79), tile::AIR, "the sleeper's cloud isn't saved");
        let old: String = s.split('\n').filter(|l| !l.starts_with("sue=")).collect::<Vec<_>>().join("\n");
        let mut w3 = build_realm_world(DREAMS_LEVEL);
        assert!(w3.apply_save(&old));
        assert_eq!(w3.dream_sleeps, 0);
    }
}
