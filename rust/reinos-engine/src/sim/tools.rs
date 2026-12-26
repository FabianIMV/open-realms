// ============================================================================
// Herramientas de cada reino: taladro y semillas (R-1), tinta (R-2),
// polaridad y pulso EMP (R-3), además del Pisotón Sísmico y las grietas.
// ============================================================================

use super::{paint_fx, MAGNET_LAUNCH};
use crate::types::*;

/// Largo máximo de la enredadera que planta la semilla (Y)
const VINE_LEN: i32 = 16;
/// Enredadera Relámpago (3.9): separación y largo de los brotes laterales
const VINE_BURST_GAP: i32 = 2;
const VINE_BURST_LEN: i32 = 12;
/// Velocidad con la que un brote lanza hacia arriba a un enemigo
const VINE_LAUNCH_V: f32 = 8.5;

pub(super) fn tile_fx(t: u8) -> u8 {
    match t {
        tile::DIRT => fxc::DIRT,
        tile::GRASS | tile::LEAVES => fxc::GREEN,
        tile::STONE | tile::BRICK | tile::CRACKED => fxc::STONE,
        tile::ORE => fxc::GOLD,
        tile::CRYSTAL => fxc::PURPLE,
        tile::ROOT => fxc::BROWN,
        tile::MUSHROOM => fxc::PINK,
        tile::SAND | tile::DUNE | tile::SANDSTONE => fxc::CREAM,
        _ => fxc::STONE,
    }
}

impl RealmWorld {
    pub(super) fn use_tools(
        &mut self,
        events: &mut Vec<RealmEvent>,
        input: RealmInput,
        fire_pressed: bool,
        spin_pressed: bool,
    ) {
        match self.realm {
            RealmId::Roots => {
                if input.fire && self.player.tool_cooldown <= 0 {
                    self.drill(events, input);
                    self.player.tool_cooldown = 8;
                }
                if spin_pressed {
                    self.plant_seed(events);
                }
            }
            RealmId::Ink => {
                if (fire_pressed || input.fire) && self.player.tool_cooldown <= 0 {
                    self.shoot_paint(events, input);
                    let rapid = self.upgrades.rapid_ink;
                    self.player.tool_cooldown = match (fire_pressed, rapid) {
                        (true, true) => 7,
                        (true, false) => 11,
                        (false, true) => 9,
                        (false, false) => 15,
                    };
                }
                if spin_pressed {
                    self.cycle_paint(events);
                }
            }
            RealmId::Magnet => {
                if fire_pressed && self.player.tool_cooldown <= 0 {
                    self.magnet_pulse(events);
                    self.player.tool_cooldown = if self.upgrades.pulse_amp { 18 } else { 28 };
                }
                if spin_pressed && self.player.polarity_cooldown <= 0 {
                    self.flip_polarity(events);
                }
            }
            RealmId::Storm => {
                if fire_pressed {
                    self.try_hook(events);
                }
                if spin_pressed {
                    self.gust(events);
                }
            }
            RealmId::Clock => {
                if fire_pressed {
                    self.freeze_time(events);
                }
                if spin_pressed {
                    self.time_echo(events);
                }
            }
            RealmId::Music => {
                if (fire_pressed || input.fire) && self.player.tool_cooldown <= 0 {
                    self.shoot_note(events, input);
                    self.player.tool_cooldown = if fire_pressed { 12 } else { 18 };
                }
                if spin_pressed {
                    self.metronome(events);
                }
            }
            RealmId::Ice => {
                if fire_pressed && self.player.tool_cooldown <= 0 {
                    self.shoot_ice(events, input);
                    self.player.tool_cooldown = 16;
                }
                if spin_pressed {
                    self.flame(events);
                }
            }
            RealmId::Volcano => {
                if fire_pressed && self.player.tool_cooldown <= 0 {
                    self.magma_blast(events);
                    self.player.tool_cooldown = 18;
                }
                if spin_pressed {
                    self.volcano_eruption(events);
                }
            }
            RealmId::Mirror => {
                self.update_mirror_guide(input);
                if fire_pressed && self.player.tool_cooldown <= 0 {
                    self.place_mirror(events, input, 0);
                    self.player.tool_cooldown = 8;
                }
                if spin_pressed {
                    self.place_mirror(events, input, 1);
                }
            }
            RealmId::Bubble => {
                if fire_pressed && self.player.tool_cooldown <= 0 {
                    self.blow_pompa(events);
                    self.player.tool_cooldown = 14;
                }
                if spin_pressed {
                    self.bubble_float(events);
                }
            }
            RealmId::Lantern => {
                if fire_pressed && self.player.tool_cooldown <= 0 {
                    self.throw_farol(events, input);
                    self.player.tool_cooldown = 12;
                }
                if spin_pressed {
                    self.lantern_flash(events);
                }
            }
            RealmId::Garden => {
                // X: diminuto ↔ normal; Y: gigante
                if fire_pressed {
                    self.size_tool(events, false);
                } else if spin_pressed {
                    self.size_tool(events, true);
                }
            }
            RealmId::Observatory => {
                // X: invierte la gravedad; Y: estrella fugaz
                if fire_pressed {
                    self.gravity_tool(events);
                }
                if spin_pressed {
                    self.throw_astro_star(events, input);
                }
            }
            RealmId::Workshop => {
                // X: tijeras (recortan papel); Y: pegamento (pega una hoja)
                if fire_pressed {
                    self.snip_tool(events, input);
                } else if spin_pressed {
                    self.paste_tool(events, input);
                }
            }
            RealmId::Dunes => {
                // X: pala (cava arena suelta); Y: vierte un puñado de arena
                if fire_pressed {
                    self.dig_tool(events, input);
                } else if spin_pressed {
                    self.pour_tool(events, input);
                }
            }
            RealmId::Dreams => {
                // X: canción de cuna (duerme bichos, calma espinas); Y: despertador
                if fire_pressed {
                    self.lullaby_tool(events, input);
                } else if spin_pressed {
                    self.alarm_tool(events);
                }
            }
            RealmId::Fireworks => {
                // X: chispa (enciende mechas); Y: cohete (palmera de brasas)
                if fire_pressed {
                    self.spark_tool(events, input);
                } else if spin_pressed {
                    self.rocket_tool(events, input);
                }
            }
            RealmId::Railway => {
                // X: tiende rieles (o mueve la aguja); Y: sube o baja de la vagoneta
                if fire_pressed {
                    self.rail_tool(events, input);
                } else if spin_pressed {
                    self.cart_tool(events);
                }
            }
            RealmId::Tides => {
                // X: sube la marea; Y: la baja
                if fire_pressed {
                    self.tide_tool(events, true);
                } else if spin_pressed {
                    self.tide_tool(events, false);
                }
            }
            RealmId::Seasons => {
                // X: la estación siguiente; Y: la anterior
                if fire_pressed {
                    self.season_tool(events, true);
                } else if spin_pressed {
                    self.season_tool(events, false);
                }
            }
            RealmId::Globe => {
                // X: tilts the globe to the left; Y: to the right
                if fire_pressed {
                    self.tilt_tool(events, -1);
                } else if spin_pressed {
                    self.tilt_tool(events, 1);
                }
            }
            RealmId::Bamboo => {
                // X: waters the bamboo; Y: fells a stalk with the sickle
                if fire_pressed {
                    self.water_tool(events);
                } else if spin_pressed {
                    self.cut_tool(events);
                }
            }
            RealmId::Manor => {
                // X: ghost form; Y: possess a critter (both leave the host)
                if fire_pressed {
                    self.ghost_tool(events);
                } else if spin_pressed {
                    self.possess_tool(events);
                }
            }
            RealmId::Temple => {
                // X: rewinds what's in front of you; Y: ages it
                if fire_pressed {
                    self.hourglass_tool(events, false);
                } else if spin_pressed {
                    self.hourglass_tool(events, true);
                }
            }
            RealmId::Reverie => {
                // X: blink (dream layer / waking layer); Y: the memory door
                if fire_pressed {
                    self.blink_tool(events);
                } else if spin_pressed {
                    self.door_tool(events);
                }
            }
            RealmId::Halls => {
                // X: the light switch; Y: the chalk
                if fire_pressed {
                    self.switch_tool(events);
                } else if spin_pressed && self.chalk_cool == 0 {
                    // With ▲, ▼ or a wall ahead you slip through it (3.54)
                    if !((input.up || input.down) && self.slip_tool(events, input.up, input.down)) {
                        self.chalk_tool(events);
                    }
                }
            }
            RealmId::Cartridge => {
                // X: paste; Y: copy
                if fire_pressed {
                    self.paste_data_tool(events);
                } else if spin_pressed {
                    self.copy_data_tool(events);
                }
            }
            RealmId::Plaza => {
                // X: flips the escalators; Y: drops (or calls back) the cart
                if fire_pressed {
                    self.flip_tool(events);
                } else if spin_pressed {
                    self.trolley_tool(events);
                }
            }
            RealmId::Flipper => {
                // X: the left flippers; Y: the right flippers
                self.flipper_tool(events, input, fire_pressed, spin_pressed);
            }
            RealmId::Highlands => {
                // X: opens or folds the glider; Y: turns the wind
                if fire_pressed {
                    self.glider_tool(events);
                } else if spin_pressed {
                    self.wind_tool(events);
                }
            }
            RealmId::Theater => {
                // X: the left lamp; Y: the right lamp (the same again: house lights)
                if fire_pressed {
                    self.lamp_tool(events, -1);
                } else if spin_pressed {
                    self.lamp_tool(events, 1);
                }
            }
            RealmId::Foundry => {
                // X: every gear a quarter turn left; Y: right
                if fire_pressed {
                    self.gear_tool(events, -1);
                } else if spin_pressed {
                    self.gear_tool(events, 1);
                }
            }
            RealmId::Savanna => {
                // X: throw the boomerang forward; Y: throw it up
                if fire_pressed {
                    self.boomerang_tool(events, false);
                } else if spin_pressed {
                    self.boomerang_tool(events, true);
                }
            }
            RealmId::Apiary => {
                // X: Honey Glob; Y: Smoker puff
                if fire_pressed {
                    self.honey_tool(events, input);
                } else if spin_pressed {
                    self.smoker_tool(events);
                }
            }
            RealmId::Caldera => {
                // X: Thermal Jet; Y: toggle Geyser pressure
                if fire_pressed {
                    self.jet_tool(events, input);
                } else if spin_pressed {
                    self.pressure_tool(events);
                }
            }
            RealmId::Citadel => {
                // X: shift Chromatic Lens; Y: fire Prism Ray
                if fire_pressed {
                    self.lens_tool(events);
                } else if spin_pressed {
                    self.prism_ray_tool(events, input);
                }
            }
            RealmId::Alchemy => {
                // X: toss Transmute Flask; Y: mid-air Fizz Boost
                if fire_pressed {
                    self.flask_tool(events);
                } else if spin_pressed {
                    self.fizz_tool(events);
                }
            }
            RealmId::Yarn => {
                // X: knit a bridge (▲+X: throw a scarf up to a peg); Y: pull a thread
                if fire_pressed {
                    self.knit_tool(events, input);
                } else if spin_pressed {
                    self.pull_tool(events, input);
                }
            }
            RealmId::Post => {
                // X: throw a stamp; Y: trade places with what wears it
                if fire_pressed {
                    self.stamp_tool(events, input);
                } else if spin_pressed {
                    self.swap_tool(events);
                }
            }
            RealmId::Fossil => {
                // On foot X throws a pebble; on Nub it charges. Y: hop on and off
                if fire_pressed && self.nub_on {
                    self.charge_tool(events);
                } else if fire_pressed {
                    self.pebble_tool(events, input);
                } else if spin_pressed {
                    self.nub_tool(events);
                }
            }
            RealmId::Fair => {
                // X: the pump; Y: the valve
                if fire_pressed {
                    self.pump_tool(events);
                } else if spin_pressed {
                    self.valve_tool(events);
                }
            }
        }
    }

    pub fn break_cracked(&mut self, events: &mut Vec<RealmEvent>, c: i32, r: i32) {
        // Rompe la grieta y sus vecinas verticales conectadas
        let mut rr = r;
        while rr > 0 && self.tile_at(c, rr - 1) == tile::CRACKED {
            rr -= 1;
        }
        let mut broke = 0;
        while self.tile_at(c, rr) == tile::CRACKED {
            self.set_tile(c, rr, tile::AIR);
            let (x, y) = (c as f32 * TS + 16.0, rr as f32 * TS + 16.0);
            self.fx(fxk::DEBRIS, x, y, fxc::STONE, 8);
            rr += 1;
            broke += 1;
        }
        // y las horizontales del mismo bloque (suelos agrietados)
        for dc in [-1, 1] {
            let mut cc = c + dc;
            while self.tile_at(cc, r) == tile::CRACKED {
                self.set_tile(cc, r, tile::AIR);
                let (x, y) = (cc as f32 * TS + 16.0, r as f32 * TS + 16.0);
                self.fx(fxk::DEBRIS, x, y, fxc::STONE, 8);
                cc += dc;
                broke += 1;
            }
        }
        if broke > 0 {
            self.shake = self.shake.max(5.0);
            events.extend([RealmEvent::Sfx("crumble"), RealmEvent::Haptic("heavy")]);
        }
    }

    fn drill(&mut self, events: &mut Vec<RealmEvent>, input: RealmInput) {
        let px = self.pcx();
        let py = self.pcy();
        let (dx, dy) = if input.down {
            (0.0, 1.0)
        } else if input.up {
            (0.0, -1.0)
        } else {
            (self.player.facing, 0.0)
        };
        let tcol = ((px + dx * (self.player.w * 0.5 + 14.0)) / TS).floor() as i32;
        let trow = ((py + dy * (self.player.h * 0.5 + 14.0)) / TS).floor() as i32;
        if tcol < 0 || trow < 0 || tcol >= self.cols as i32 || trow >= self.rows as i32 {
            return;
        }
        self.player.drilling = 10;

        let hx = tcol as f32 * TS + TS * 0.5;
        let hy = trow as f32 * TS + TS * 0.5;
        for idx in 0..self.enemies.len() {
            let en = &self.enemies[idx];
            if en.alive
                && (hx - (en.x + en.w * 0.5)).abs() < 28.0
                && (hy - (en.y + en.h * 0.5)).abs() < 28.0
            {
                let dir = self.player.facing;
                self.damage_enemy(events, idx, 2, dir);
            }
        }
        if let Some(ref g) = self.guardian {
            if g.active
                && !g.defeated
                && (hx - (g.x + g.w * 0.5)).abs() < 48.0
                && (hy - (g.y + g.h * 0.5)).abs() < 48.0
            {
                self.damage_guardian(events, 1, None);
            }
        }

        let t = self.tile_at(tcol, trow);
        let hard = tile_hardness(t, self.upgrades.diamond_drill);
        if hard == i32::MAX {
            if (t == tile::STONE || t == tile::BRICK)
                && !self.upgrades.diamond_drill
                && self.frame % 4 == 0
            {
                self.text(hx, trow as f32 * TS, "NEEDS DIAMOND!", fxc::STONE);
                events.push(RealmEvent::Sfx("bump"));
            }
            return;
        }
        let key = trow as usize * self.cols + tcol as usize;
        let acc = self.tile_damage[key].saturating_add(1);
        self.tile_damage[key] = acc;
        self.fx(fxk::DEBRIS, hx, hy, tile_fx(t), 5);
        if acc as i32 >= hard {
            self.tile_damage[key] = 0;
            if t == tile::CRACKED {
                self.break_cracked(events, tcol, trow);
                return;
            }
            self.set_tile(tcol, trow, tile::AIR);
            self.set_paint(tcol, trow, paint::NONE);
            if t == tile::VEIN || t == tile::GEM_VEIN {
                self.vein_reward(events, t, tcol, trow);
                events.extend([RealmEvent::Sfx("break_block"), RealmEvent::Haptic("light")]);
                return;
            }
            // La tierra excavada se guarda como bloques para construir
            if matches!(
                t,
                tile::DIRT | tile::GRASS | tile::SAND | tile::ROOT | tile::LEAVES | tile::MUSHROOM
            ) && self.player.blocks < self.player.max_blocks
            {
                self.player.blocks += 1;
            }
            if t == tile::ORE || t == tile::CRYSTAL {
                let crystal = t == tile::CRYSTAL;
                self.orbs += if crystal { 3 } else { 1 };
                self.score += if crystal { 150 } else { 80 };
                self.text(
                    hx,
                    trow as f32 * TS,
                    if crystal { "+3 ●" } else { "+1 ●" },
                    fxc::GOLD,
                );
                self.fx(
                    fxk::SPARKLE,
                    hx,
                    hy,
                    if crystal { fxc::PURPLE } else { fxc::GOLD },
                    8,
                );
                events.push(RealmEvent::Sfx("gem"));
            }
            events.extend([RealmEvent::Sfx("break_block"), RealmEvent::Haptic("light")]);
            self.shake = self.shake.max(1.5);
        } else {
            events.push(RealmEvent::Sfx("drill"));
        }
    }

    fn plant_seed(&mut self, events: &mut Vec<RealmEvent>) {
        if self.player.seeds <= 0 {
            self.show_hint(
                "No seeds • pick up green sprouts or buy a Seed Bag",
                150,
            );
            events.push(RealmEvent::Sfx("goal_locked"));
            return;
        }
        let c = (self.pcx() / TS).floor() as i32;
        let r0 = ((self.player.y + self.player.h - 2.0) / TS).floor() as i32;
        let placed = self.grow_vine(c, r0, VINE_LEN);
        // Enredadera Relámpago (3.9): dos brotes más, a 2 casillas a cada lado,
        // por la misma semilla. Los brotes salen con fuerza y lanzan a los
        // enemigos que tocan.
        let mut sprouts = Vec::new();
        if placed > 0 {
            sprouts.push((c, r0, placed));
        }
        if self.upgrades.vine_burst {
            for dc in [-VINE_BURST_GAP, VINE_BURST_GAP] {
                // En terreno irregular, el brote nace un poco más arriba
                for lift in 0..3 {
                    let r = r0 - lift;
                    if self.tile_at(c + dc, r) != tile::AIR {
                        continue;
                    }
                    let n = self.grow_vine(c + dc, r, VINE_BURST_LEN);
                    if n > 0 {
                        sprouts.push((c + dc, r, n));
                    }
                    break;
                }
            }
        }
        if sprouts.is_empty() {
            return;
        }
        self.player.seeds -= 1;
        if placed > 0 {
            self.player.climbing = true;
        }
        let burst = self.upgrades.vine_burst;
        for &(sc, base, n) in &sprouts {
            let (x, y) = (sc as f32 * TS + 16.0, base as f32 * TS);
            self.fx(fxk::SPARKLE, x, y, fxc::GREEN, if burst { 10 } else { 14 });
            if burst {
                self.fx(fxk::RING, x, y + TS * 0.5, fxc::MINT, 10);
                self.vine_strike(events, sc, base, n);
            }
        }
        if burst && sprouts.len() > 1 {
            self.shake = self.shake.max(3.0);
            events.extend([
                RealmEvent::Sfx("grow"),
                RealmEvent::Sfx("cape_spin"),
                RealmEvent::Haptic("heavy"),
            ]);
        } else {
            events.extend([RealmEvent::Sfx("grow"), RealmEvent::Haptic("medium")]);
        }
    }

    /// Hace crecer una enredadera hacia arriba desde (c, r0) por casillas de
    /// aire. Devuelve cuántas casillas creció.
    fn grow_vine(&mut self, c: i32, r0: i32, max_len: i32) -> i32 {
        if c <= 0 || c >= self.cols as i32 - 1 {
            return 0;
        }
        let mut placed = 0;
        for dr in 0..max_len {
            let r = r0 - dr;
            if r < 2 || self.tile_at(c, r) != tile::AIR {
                break;
            }
            self.set_tile(c, r, tile::VINE);
            placed += 1;
        }
        placed
    }

    /// Brote de la Enredadera Relámpago: golpea y lanza hacia arriba a los
    /// enemigos que estén en la columna donde crece (o pegados a ella).
    fn vine_strike(&mut self, events: &mut Vec<RealmEvent>, c: i32, base: i32, len: i32) {
        let x0 = c as f32 * TS - 6.0;
        let x1 = (c + 1) as f32 * TS + 6.0;
        let y0 = (base - len + 1) as f32 * TS;
        let y1 = (base + 1) as f32 * TS;
        let mid = c as f32 * TS + TS * 0.5;
        for idx in 0..self.enemies.len() {
            if !self.enemies[idx].alive || self.enemy_dormant(idx) {
                continue;
            }
            let e = &self.enemies[idx];
            if e.x + e.w < x0 || e.x > x1 || e.y + e.h < y0 || e.y > y1 {
                continue;
            }
            let dir = if e.x + e.w * 0.5 >= mid { 1.0 } else { -1.0 };
            self.damage_enemy(events, idx, 1, dir);
            let e = &mut self.enemies[idx];
            if e.alive {
                e.vy = -VINE_LAUNCH_V;
            }
            let (ex, ey) = (e.x + e.w * 0.5, e.y + e.h * 0.5);
            self.fx(fxk::SPARKLE, ex, ey, fxc::GREEN, 8);
        }
    }

    fn shoot_paint(&mut self, events: &mut Vec<RealmEvent>, input: RealmInput) {
        let f = self.player.facing;
        let (vx, vy) = if input.up {
            (f * 4.5, -7.8)
        } else if input.down {
            (f * 5.2, 4.6)
        } else {
            (f * 8.4, -2.2)
        };
        let id = self.next_id;
        self.next_id += 1;
        self.projectiles.push(Projectile {
            id,
            kind: ProjectileKind::Paint,
            x: self.pcx() + f * 10.0,
            y: self.player.y + self.player.h * 0.42,
            vx,
            vy,
            color: self.player.paint_color,
            life: 70,
            max_life: 70,
            player_owned: true,
            radius: 6.0,
        });
        self.player.shooting = 10;
        events.extend([RealmEvent::Sfx("paint"), RealmEvent::Haptic("tick")]);
    }

    fn cycle_paint(&mut self, events: &mut Vec<RealmEvent>) {
        let mut avail = vec![paint::BLUE];
        if self.upgrades.paint_orange {
            avail.push(paint::ORANGE);
        }
        if self.upgrades.paint_green {
            avail.push(paint::GREEN);
        }
        if avail.len() <= 1 {
            self.show_hint(
                "You only have BLUE ink • look for the orange and green upgrades",
                160,
            );
            events.push(RealmEvent::Sfx("bump"));
            return;
        }
        let pos = avail
            .iter()
            .position(|&c| c == self.player.paint_color)
            .unwrap_or(0);
        let next = avail[(pos + 1) % avail.len()];
        self.player.paint_color = next;
        let name = match next {
            paint::BLUE => "BLUE",
            paint::ORANGE => "ORANGE",
            _ => "GREEN",
        };
        let (x, y) = (self.pcx(), self.player.y - 10.0);
        self.text(x, y, name, paint_fx(next));
        self.fx(fxk::RING, self.pcx(), self.pcy(), paint_fx(next), 10);
        events.extend([RealmEvent::Sfx("switch_toggle"), RealmEvent::Haptic("tick")]);
    }

    pub(super) fn splash_paint(&mut self, c: i32, r: i32, color: u8) {
        for dr in -1..=1 {
            for dc in -1..=1 {
                let t = self.tile_at(c + dc, r + dr);
                if is_solid(t) && t != tile::BEDROCK && t != tile::CRACKED {
                    self.set_paint(c + dc, r + dr, color);
                }
            }
        }
    }

    fn flip_polarity(&mut self, events: &mut Vec<RealmEvent>) {
        self.player.polarity = -self.player.polarity;
        self.player.polarity_cooldown = 10;
        events.extend([RealmEvent::Sfx("switch_toggle"), RealmEvent::Haptic("tick")]);
        let pol_col = if self.player.polarity == 1 {
            fxc::RED
        } else {
            fxc::BLUE
        };
        self.fx(fxk::RING, self.pcx(), self.pcy(), pol_col, 12);
        if let Some((tpol, side)) = self.touching_magnet() {
            if tpol == self.player.polarity {
                let boost = if self.upgrades.magnet_boots {
                    MAGNET_LAUNCH + 3.0
                } else {
                    MAGNET_LAUNCH
                };
                match side {
                    0 => self.player.vy = -boost,
                    1 => self.player.vy = boost * 0.6,
                    2 => self.player.vx = boost * 0.7,
                    _ => self.player.vx = -boost * 0.7,
                }
                self.player.on_ground = false;
                self.fx(fxk::BURST, self.pcx(), self.pcy(), pol_col, 16);
                events.push(RealmEvent::Sfx("magnet_launch"));
            }
        }
    }

    fn magnet_pulse(&mut self, events: &mut Vec<RealmEvent>) {
        let cx = self.pcx();
        let cy = self.pcy();
        let radius = if self.upgrades.pulse_amp {
            170.0
        } else {
            112.0
        };
        let id = self.next_id;
        self.next_id += 1;
        self.projectiles.push(Projectile {
            id,
            kind: ProjectileKind::Pulse,
            x: cx,
            y: cy,
            vx: 0.0,
            vy: 0.0,
            color: paint::BLUE,
            life: 20,
            max_life: 20,
            player_owned: true,
            radius,
        });
        for idx in 0..self.enemies.len() {
            if !self.enemies[idx].alive || self.enemy_dormant(idx) {
                continue;
            }
            let dx = self.enemies[idx].x + self.enemies[idx].w * 0.5 - cx;
            let dy = self.enemies[idx].y + self.enemies[idx].h * 0.5 - cy;
            let d = dx.hypot(dy);
            if d < radius {
                self.damage_enemy(events, idx, 1, if dx >= 0.0 { 1.0 } else { -1.0 });
                self.enemies[idx].vx = (dx / d.max(1.0)) * 6.0;
                self.enemies[idx].vy = (dy / d.max(1.0)) * 6.0;
            }
        }
        if let Some(ref g) = self.guardian {
            if g.active && !g.defeated {
                let d = (g.x + g.w * 0.5 - cx).hypot(g.y + g.h * 0.5 - cy);
                if d < radius + 10.0 {
                    self.damage_guardian(events, 2, None);
                }
            }
        }
        // El pulso rompe grietas cercanas
        let rc = (radius / TS).ceil() as i32;
        let pc = (cx / TS).floor() as i32;
        let pr = (cy / TS).floor() as i32;
        for r in (pr - rc)..=(pr + rc) {
            for c in (pc - rc)..=(pc + rc) {
                if self.tile_at(c, r) == tile::CRACKED {
                    let d = ((c as f32 + 0.5) * TS - cx).hypot((r as f32 + 0.5) * TS - cy);
                    if d < radius {
                        self.break_cracked(events, c, r);
                    }
                }
            }
        }
        self.shake = self.shake.max(3.5);
        events.extend([
            RealmEvent::Sfx("gravity_flip"),
            RealmEvent::Haptic("medium"),
        ]);
    }

    pub(super) fn execute_slam_impact(&mut self, events: &mut Vec<RealmEvent>) {
        self.player.slamming = false;
        let chained = self.player.slam_chain;
        self.player.slam_chain = false;
        // R-13: con la gravedad invertida tus pies (y lo que pisas) están arriba
        let inv = self.grav_inv;
        let cx = self.pcx();
        let fy = if inv {
            self.player.y
        } else {
            self.player.y + self.player.h
        };
        let id = self.next_id;
        self.next_id += 1;
        let color = if self.realm == RealmId::Ink {
            self.player.paint_color
        } else {
            paint::ORANGE
        };
        self.projectiles.push(Projectile {
            id,
            kind: ProjectileKind::Shockwave,
            x: cx,
            y: if inv { fy + 6.0 } else { fy - 6.0 },
            vx: 0.0,
            vy: 0.0,
            color,
            life: 16,
            max_life: 16,
            player_owned: true,
            radius: 96.0,
        });
        self.shake = self.shake.max(6.0);
        events.extend([RealmEvent::Sfx("slam"), RealmEvent::Haptic("heavy")]);

        let foot_c = (cx / TS).floor() as i32;
        let foot_r = if inv {
            ((fy - 3.0) / TS).floor() as i32
        } else {
            ((fy + 3.0) / TS).floor() as i32
        };
        let half = self.drill_half_width();
        let mut veins = 0;
        let mut crates = 0;
        for dc in -half..=half {
            let t = self.tile_at(foot_c + dc, foot_r);
            if t == tile::CRACKED && dc.abs() <= 1 {
                self.break_cracked(events, foot_c + dc, foot_r);
            } else if (t == tile::VEIN || t == tile::GEM_VEIN)
                && self.super_break(events, foot_c + dc, foot_r)
            {
                veins += 1;
            } else if t == tile::BUILT && dc.abs() <= 1 && self.super_break(events, foot_c + dc, foot_r) {
                // 3.27.1: the slam takes back your own crates under your feet,
                // in every realm (the blocks go back to your pack)
                crates += 1;
            }
        }
        if crates > 0 {
            events.push(RealmEvent::Sfx("break_block"));
            let y = foot_r as f32 * TS;
            self.text(cx, y - 8.0, "CRATES BACK!", fxc::ORANGE);
        }
        // El pisotón atraviesa vetas en cadena (3.11): si debajo de tus pies
        // quedó un hueco, sigues cayendo con fuerza hasta tocar algo firme.
        // Your own crates chain too, so a stack of them breaks in one slam.
        if veins + crates > 0 && !is_solid(self.tile_at(foot_c, foot_r)) {
            self.player.slamming = true;
            self.player.slam_chain = true;
            self.player.on_ground = false;
            self.player.vy = if inv { -9.0 } else { 9.0 };
        }
        match self.realm {
            RealmId::Roots => {
                // Tras atravesar vetas en cadena el pisotón ya no cava el piso
                if !chained && veins == 0 && crates == 0 {
                    for dc in -1..=1 {
                        let t = self.tile_at(foot_c + dc, foot_r);
                        if t != tile::AIR
                            && tile_hardness(t, self.upgrades.diamond_drill) <= 2
                            && !self.shrine_pad(foot_c + dc, foot_r)
                        {
                            self.set_tile(foot_c + dc, foot_r, tile::AIR);
                            let (x, y) =
                                ((foot_c + dc) as f32 * TS + 16.0, foot_r as f32 * TS + 16.0);
                            self.fx(fxk::DEBRIS, x, y, tile_fx(t), 6);
                        }
                    }
                }
                self.fx(fxk::DUST, cx, fy, fxc::BROWN, 14);
            }
            RealmId::Ink => {
                let col = self.player.paint_color;
                // 3.11.1: al caer atravesando vetas no pinta (en la Cueva de
                // Vetas el azul te sacaba rebotando)
                if !chained && veins == 0 && crates == 0 {
                    self.splash_paint(foot_c, foot_r, col);
                }
                self.fx(fxk::BURST, cx, fy, paint_fx(col), 18);
            }
            RealmId::Magnet => {
                self.fx(fxk::RING, cx, fy, fxc::SKY, 18);
            }
            RealmId::Storm => {
                self.fx(fxk::RING, cx, fy, fxc::ICE, 18);
                self.fx(fxk::DUST, cx, fy, fxc::WHITE, 12);
            }
            RealmId::Clock => {
                self.fx(fxk::RING, cx, fy, fxc::GOLD, 18);
                self.fx(fxk::DUST, cx, fy, fxc::ORANGE, 12);
            }
            RealmId::Music => {
                self.fx(fxk::RING, cx, fy, fxc::PINK, 18);
                self.fx(fxk::SPARKLE, cx, fy, fxc::GOLD, 12);
            }
            RealmId::Ice => {
                self.fx(fxk::RING, cx, fy, fxc::ICE, 18);
                self.fx(fxk::SPARKLE, cx, fy, fxc::WHITE, 12);
            }
            RealmId::Volcano => {
                self.fx(fxk::RING, cx, fy, fxc::ORANGE, 18);
                self.fx(fxk::BURST, cx, fy, fxc::RED, 14);
            }
            RealmId::Mirror => {
                self.fx(fxk::RING, cx, fy, fxc::CYAN, 18);
                self.fx(fxk::SPARKLE, cx, fy, fxc::WHITE, 12);
            }
            RealmId::Bubble => {
                self.fx(fxk::RING, cx, fy, fxc::PINK, 18);
                self.fx(fxk::SPLASH, cx, fy, fxc::SKY, 12);
            }
            RealmId::Lantern => {
                self.fx(fxk::RING, cx, fy, fxc::YELLOW, 18);
                self.fx(fxk::DUST, cx, fy, fxc::PURPLE, 12);
            }
            RealmId::Garden => {
                self.fx(fxk::RING, cx, fy, fxc::GREEN, 18);
                self.fx(fxk::DEBRIS, cx, fy, fxc::BROWN, 10);
            }
            RealmId::Observatory => {
                self.fx(fxk::RING, cx, fy, fxc::CYAN, 18);
                self.fx(fxk::SPARKLE, cx, fy, fxc::YELLOW, 12);
            }
            RealmId::Workshop => {
                self.fx(fxk::RING, cx, fy, fxc::WHITE, 18);
                self.fx(fxk::DEBRIS, cx, fy, fxc::CREAM, 12);
            }
            RealmId::Dunes => {
                self.fx(fxk::RING, cx, fy, fxc::GOLD, 18);
                self.fx(fxk::DUST, cx, fy, fxc::CREAM, 14);
            }
            RealmId::Dreams => {
                self.fx(fxk::RING, cx, fy, fxc::PURPLE, 18);
                self.fx(fxk::SPARKLE, cx, fy, fxc::PINK, 14);
            }
            RealmId::Fireworks => {
                self.fx(fxk::RING, cx, fy, fxc::ORANGE, 18);
                self.fx(fxk::SPARKLE, cx, fy, fxc::YELLOW, 12);
            }
            RealmId::Railway => {
                self.fx(fxk::RING, cx, fy, fxc::STONE, 18);
                self.fx(fxk::DUST, cx, fy, fxc::WHITE, 12);
            }
            RealmId::Tides => {
                self.fx(fxk::RING, cx, fy, fxc::SKY, 18);
                self.fx(fxk::SPLASH, cx, fy, fxc::WHITE, 12);
            }
            RealmId::Seasons => {
                self.fx(fxk::RING, cx, fy, fxc::GOLD, 18);
                self.fx(fxk::DEBRIS, cx, fy, fxc::ORANGE, 12);
            }
            RealmId::Globe => {
                self.fx(fxk::RING, cx, fy, fxc::ICE, 18);
                self.fx(fxk::SPARKLE, cx, fy, fxc::WHITE, 12);
            }
            RealmId::Bamboo => {
                self.fx(fxk::RING, cx, fy, fxc::GREEN, 18);
                self.fx(fxk::DEBRIS, cx, fy, fxc::GREEN, 12);
            }
            RealmId::Manor => {
                self.fx(fxk::RING, cx, fy, fxc::PURPLE, 18);
                self.fx(fxk::DUST, cx, fy, fxc::WHITE, 12);
            }
            RealmId::Temple => {
                self.fx(fxk::RING, cx, fy, fxc::GOLD, 18);
                self.fx(fxk::DUST, cx, fy, fxc::CREAM, 12);
            }
            RealmId::Reverie => {
                self.fx(fxk::RING, cx, fy, fxc::PINK, 18);
                self.fx(fxk::SPARKLE, cx, fy, fxc::SKY, 12);
            }
            RealmId::Halls => {
                self.fx(fxk::RING, cx, fy, fxc::YELLOW, 18);
                self.fx(fxk::DUST, cx, fy, fxc::CREAM, 12);
            }
            RealmId::Cartridge => {
                self.fx(fxk::RING, cx, fy, fxc::MAGENTA, 18);
                self.fx(fxk::SPARKLE, cx, fy, fxc::CYAN, 12);
            }
            RealmId::Plaza => {
                self.fx(fxk::RING, cx, fy, fxc::PINK, 18);
                self.fx(fxk::SPARKLE, cx, fy, fxc::CYAN, 12);
            }
            RealmId::Fair => {
                self.fx(fxk::RING, cx, fy, fxc::YELLOW, 18);
                self.fx(fxk::SPARKLE, cx, fy, fxc::PINK, 12);
            }
            RealmId::Flipper => {
                self.fx(fxk::RING, cx, fy, fxc::CYAN, 18);
                self.fx(fxk::SPARKLE, cx, fy, fxc::MAGENTA, 12);
            }
            RealmId::Highlands => {
                self.fx(fxk::RING, cx, fy, fxc::SKY, 18);
                self.fx(fxk::DUST, cx, fy, fxc::GREEN, 12);
            }
            RealmId::Theater => {
                self.fx(fxk::RING, cx, fy, fxc::YELLOW, 18);
                self.fx(fxk::SPARKLE, cx, fy, fxc::PURPLE, 12);
            }
            RealmId::Foundry => {
                self.fx(fxk::RING, cx, fy, fxc::ORANGE, 18);
                self.fx(fxk::SPARKLE, cx, fy, fxc::YELLOW, 12);
            }
            RealmId::Savanna => {
                self.fx(fxk::RING, cx, fy, fxc::YELLOW, 18);
                self.fx(fxk::DUST, cx, fy, fxc::ORANGE, 12);
            }
            RealmId::Apiary => {
                self.fx(fxk::RING, cx, fy, fxc::GOLD, 18);
                self.fx(fxk::SPLASH, cx, fy, fxc::YELLOW, 12);
            }
            RealmId::Caldera => {
                self.fx(fxk::RING, cx, fy, fxc::CYAN, 18);
                self.fx(fxk::SPLASH, cx, fy, fxc::PINK, 12);
            }
            RealmId::Citadel => {
                self.fx(fxk::RING, cx, fy, fxc::MAGENTA, 18);
                self.fx(fxk::SPARKLE, cx, fy, fxc::CYAN, 12);
            }
            RealmId::Alchemy => {
                self.fx(fxk::RING, cx, fy, fxc::MINT, 18);
                self.fx(fxk::SPARKLE, cx, fy, fxc::PURPLE, 12);
            }
            RealmId::Yarn => {
                self.fx(fxk::RING, cx, fy, fxc::PINK, 18);
                self.fx(fxk::DUST, cx, fy, fxc::CREAM, 12);
            }
            RealmId::Post => {
                self.fx(fxk::RING, cx, fy, fxc::RED, 18);
                self.fx(fxk::DEBRIS, cx, fy, fxc::CREAM, 12);
            }
            RealmId::Fossil => {
                self.fx(fxk::RING, cx, fy, fxc::ORANGE, 18);
                self.fx(fxk::DUST, cx, fy, fxc::BROWN, 12);
            }
        }

        for idx in 0..self.enemies.len() {
            if !self.enemies[idx].alive || self.enemy_dormant(idx) {
                continue;
            }
            let ex = self.enemies[idx].x + self.enemies[idx].w * 0.5;
            let ey = self.enemies[idx].y + self.enemies[idx].h * 0.5;
            if (ex - cx).hypot(ey - fy) < 96.0 {
                self.damage_enemy(events, idx, 2, if ex >= cx { 1.0 } else { -1.0 });
                self.enemies[idx].vy = if inv { 6.0 } else { -6.0 };
            }
        }
        if let Some(ref g) = self.guardian {
            if g.active && !g.defeated && (g.x + g.w * 0.5 - cx).hypot(g.y + g.h * 0.5 - fy) < 110.0
            {
                let color_opt = if self.realm == RealmId::Ink {
                    Some(self.player.paint_color)
                } else {
                    None
                };
                self.damage_guardian(events, 2, color_opt);
            }
        }
    }

    pub(super) fn magnet_field(&self) -> (f32, f32) {
        let range = if self.upgrades.magnet_boots { 8 } else { 6 };
        let gain = if self.upgrades.magnet_boots {
            1.45
        } else {
            1.0
        };
        let cap = if self.upgrades.magnet_boots {
            1.9
        } else {
            1.35
        };
        let cx = self.pcx() / TS;
        let cy = self.pcy() / TS;
        let c0 = (cx.floor() as i32 - range).max(0);
        let c1 = (cx.floor() as i32 + range).min(self.cols as i32 - 1);
        let r0 = (cy.floor() as i32 - range).max(0);
        let r1 = (cy.floor() as i32 + range).min(self.rows as i32 - 1);
        let mut ax = 0.0;
        let mut ay = 0.0;
        for r in r0..=r1 {
            let row = r as usize * self.cols;
            for c in c0..=c1 {
                let pol = magnet_polarity(self.tiles[row + c as usize]);
                if pol == 0 {
                    continue;
                }
                let dx = c as f32 + 0.5 - cx;
                let dy = r as f32 + 0.5 - cy;
                let d = dx.hypot(dy);
                if d > range as f32 || d < 0.01 {
                    continue;
                }
                let sign = if pol == self.player.polarity {
                    -0.3
                } else {
                    1.0
                };
                let mag = (gain * 0.55) / d.max(1.0).powf(1.25);
                ax += (dx / d) * mag * sign;
                ay += (dy / d) * mag * sign;
            }
        }
        let len = ax.hypot(ay);
        if len > cap {
            ax = (ax / len) * cap;
            ay = (ay / len) * cap;
        }
        (ax, ay)
    }

    /// (polaridad, lado: 0 abajo, 1 arriba, 2 izquierda, 3 derecha)
    fn touching_magnet(&self) -> Option<(i8, u8)> {
        let p = &self.player;
        let l = ((p.x + 2.0) / TS).floor() as i32;
        let rr = ((p.x + p.w - 2.0) / TS).floor() as i32;
        let below = ((p.y + p.h + 2.0) / TS).floor() as i32;
        let above = ((p.y - 2.0) / TS).floor() as i32;
        for c in l..=rr {
            let pb = magnet_polarity(self.tile_at(c, below));
            if pb != 0 {
                return Some((pb, 0));
            }
            let pa = magnet_polarity(self.tile_at(c, above));
            if pa != 0 {
                return Some((pa, 1));
            }
        }
        let t0 = ((p.y + 2.0) / TS).floor() as i32;
        let t1 = ((p.y + p.h - 2.0) / TS).floor() as i32;
        let lc = ((p.x - 2.0) / TS).floor() as i32;
        let rc = ((p.x + p.w + 2.0) / TS).floor() as i32;
        for r in t0..=t1 {
            let pl = magnet_polarity(self.tile_at(lc, r));
            if pl != 0 {
                return Some((pl, 2));
            }
            let pr = magnet_polarity(self.tile_at(rc, r));
            if pr != 0 {
                return Some((pr, 3));
            }
        }
        None
    }
}
