// ============================================================================
// Super Taladro (3.8), en todos los reinos. Hace lo mismo que el pisotón (▼ en
// el aire), pero hacia arriba y hacia los lados:
//  - B + ▲: sales disparado hacia arriba perforando el techo (3 casillas de
//    ancho). Una vez por salto; se recarga al tocar el suelo o una enredadera.
//  - Dash (B, o B + ◀ ▶): perfora un túnel de 2 casillas de alto.
// Rompe lo mismo que el pisotón: grietas y tus bloques en todos los reinos, y
// en el Reino de las Raíces también la tierra blanda; con el Taladro de
// Diamante, además la piedra, el ladrillo, la mena y el cristal (3.8.1). El
// lecho de roca, el metal y los mecanismos no se rompen, y el suelo de los
// santuarios tampoco (el taladro de mano sí puede, a propósito).
//
// Vetas (3.11): en los 8 reinos hay vetas perforables y vetas de gemas puestas
// a propósito (atajos, la Cueva de Vetas y gemas en las paredes). Mejoras:
//  - Broca Ancha (Minera): 5 de ancho hacia arriba y en el pisotón, 3 de alto
//    en el dash.
//  - Detector de Vetas (Minera): las vetas de gemas dan el doble de orbes.
//  - Turbotaladro (Cueva de Vetas): dos Super Taladros por salto.
// ============================================================================

use super::tools::tile_fx;
use crate::types::*;

/// Duración del vuelo perforador hacia arriba
pub const DRILL_UP_TIME: i32 = 15;
/// Velocidad de subida mientras perforas
pub const DRILL_UP_V: f32 = 10.5;
/// Radio del golpe al chocar contra un techo que no se rompe
const DRILL_BONK_RADIUS: f32 = 72.0;
/// Radio ampliado de la Onda Raíz al chocar contra un techo duro en R-1
const ROOTS_WAVE_RADIUS: f32 = 108.0;

/// Color de las esquirlas de las vetas de cada reino
pub fn vein_fx(realm: RealmId) -> u8 {
    match realm {
        RealmId::Roots => fxc::BROWN,
        RealmId::Ink => fxc::CREAM,
        RealmId::Magnet => fxc::PINK,
        RealmId::Storm => fxc::WHITE,
        RealmId::Clock => fxc::GOLD,
        RealmId::Music => fxc::PURPLE,
        RealmId::Ice => fxc::CYAN,
        RealmId::Volcano => fxc::ORANGE,
        RealmId::Mirror => fxc::SKY,
        RealmId::Bubble => fxc::PINK,
        RealmId::Lantern => fxc::YELLOW,
        RealmId::Garden => fxc::GREEN,
        RealmId::Observatory => fxc::CYAN,
        RealmId::Workshop => fxc::WHITE,
        RealmId::Dunes => fxc::GOLD,
        RealmId::Dreams => fxc::PURPLE,
        RealmId::Fireworks => fxc::ORANGE,
        RealmId::Railway => fxc::STONE,
        RealmId::Tides => fxc::SKY,
        RealmId::Seasons => fxc::GOLD,
        RealmId::Globe => fxc::PINK,
        RealmId::Bamboo => fxc::GREEN,
        RealmId::Manor => fxc::PURPLE,
        RealmId::Temple => fxc::GOLD,
        RealmId::Reverie => fxc::PINK,
        RealmId::Halls => fxc::CREAM,
        RealmId::Cartridge => fxc::GOLD,
        RealmId::Plaza => fxc::PINK,
        RealmId::Fair => fxc::YELLOW,
        RealmId::Flipper => fxc::CYAN,
        RealmId::Highlands => fxc::CREAM,
        RealmId::Theater => fxc::PURPLE,
        RealmId::Foundry => fxc::ORANGE,
        RealmId::Savanna => fxc::YELLOW,
        RealmId::Apiary => fxc::GOLD,
        RealmId::Caldera => fxc::CYAN,
        RealmId::Citadel => fxc::MAGENTA,
        RealmId::Alchemy => fxc::MINT,
        RealmId::Yarn => fxc::PINK,
        RealmId::Post => fxc::RED,
        RealmId::Fossil => fxc::GOLD,
    }
}

impl RealmWorld {
    /// ¿El Super Taladro puede romper esta casilla? Mismas reglas que el pisotón,
    /// salvo los hongos saltarines (nunca se rompen por accidente).
    pub fn super_breakable(&self, t: u8) -> bool {
        match t {
            tile::CRACKED | tile::BUILT | tile::VEIN | tile::GEM_VEIN => true,
            tile::AIR | tile::MUSHROOM => false,
            _ => {
                self.realm == RealmId::Roots
                    && is_solid(t)
                    && tile_hardness(t, self.upgrades.diamond_drill) <= 2
            }
        }
    }

    /// ¿Es parte del suelo de un santuario? El pisotón y el Super Taladro no lo
    /// rompen (rompen muchos bloques de golpe y sería fácil hacerlo sin querer);
    /// el taladro de mano sí puede, a propósito.
    pub fn shrine_pad(&self, c: i32, r: i32) -> bool {
        self.shrines.iter().any(|s| {
            let sc = (s.x / TS).floor() as i32;
            let sr = (s.y / TS).round() as i32;
            r == sr && (c - sc).abs() <= 2
        })
    }

    /// What is left where one of your crates was (3.27.1): the season's tile on
    /// the seasonal cells of R-20 (water or ice on the Elder's pond) and water
    /// where the map had water (except R-19, where the tide decides).
    fn crate_leaves(&self, c: i32, r: i32) -> u8 {
        let i = r as usize * self.cols + c as usize;
        if self.realm == RealmId::Seasons {
            if let Some(&(_, kind)) = self.season_cells.iter().find(|&&(j, _)| j as usize == i) {
                return crate::sim::seasons::slot_tile(kind, self.season);
            }
        }
        if self.realm != RealmId::Tides && self.pristine_tiles.get(i) == Some(&tile::WATER) {
            return tile::WATER;
        }
        tile::AIR
    }

    /// Rompe la casilla (c, r) con el Super Taladro. Devuelve true si rompió algo.
    pub(super) fn super_break(&mut self, events: &mut Vec<RealmEvent>, c: i32, r: i32) -> bool {
        if c <= 0 || r <= 0 || c >= self.cols as i32 - 1 || r >= self.rows as i32 - 1 {
            return false;
        }
        if self.shrine_pad(c, r) {
            return false;
        }
        let t = self.tile_at(c, r);
        if !self.super_breakable(t) {
            return false;
        }
        self.drill_breaks += 1;
        if t == tile::CRACKED {
            self.break_cracked(events, c, r);
            return true;
        }
        let left = if t == tile::BUILT { self.crate_leaves(c, r) } else { tile::AIR };
        self.set_tile(c, r, left);
        self.set_paint(c, r, paint::NONE);
        self.tile_damage[r as usize * self.cols + c as usize] = 0;
        let (x, y) = (c as f32 * TS + 16.0, r as f32 * TS + 16.0);
        if t == tile::VEIN || t == tile::GEM_VEIN {
            self.vein_reward(events, t, c, r);
            return true;
        }
        if t == tile::BUILT {
            // Recuperas tus propios bloques
            self.player.blocks = (self.player.blocks + 1).min(self.player.max_blocks);
            self.fx(fxk::DEBRIS, x, y, fxc::BROWN, 8);
            return true;
        }
        self.fx(fxk::DEBRIS, x, y, tile_fx(t), 6);
        // Igual que el taladro de mano: la tierra se guarda como bloques…
        if matches!(t, tile::DIRT | tile::GRASS | tile::SAND | tile::ROOT)
            && self.player.blocks < self.player.max_blocks
        {
            self.player.blocks += 1;
        }
        // En el Reino de las Raíces, cada 4 bloques perforados brota una semilla extra
        if self.realm == RealmId::Roots
            && matches!(t, tile::DIRT | tile::GRASS | tile::ROOT)
            && self.drill_breaks % 4 == 0
            && self.player.seeds < self.player.max_seeds
        {
            self.player.seeds += 1;
            self.fx(fxk::SPARKLE, x, y, fxc::GOLD, 6);
        }
        // …y la mena y el cristal sueltan orbes
        if t == tile::ORE || t == tile::CRYSTAL {
            let crystal = t == tile::CRYSTAL;
            self.orbs += if crystal { 3 } else { 1 };
            self.score += if crystal { 150 } else { 80 };
            self.text(x, r as f32 * TS, if crystal { "+3 ●" } else { "+1 ●" }, fxc::GOLD);
            self.fx(fxk::SPARKLE, x, y, if crystal { fxc::PURPLE } else { fxc::GOLD }, 8);
            events.push(RealmEvent::Sfx("gem"));
        }
        true
    }

    /// B + ▲: intenta lanzar el Super Taladro hacia arriba.
    pub(super) fn try_drill_up(&mut self, events: &mut Vec<RealmEvent>) -> bool {
        let p = &self.player;
        let turbo = self.upgrades.turbo_drill;
        // Con el Turbotaladro tienes una segunda carga en el mismo salto
        let spare = turbo && !p.drill_extra;
        if p.dash_cooldown > 0
            || (p.drill_air && !spare)
            || p.swimming
            || p.hooked
            || p.death_timer > 0
            || self.fishing.is_some()
        {
            return false;
        }
        let p = &mut self.player;
        let second = p.drill_air;
        if second {
            p.drill_extra = true;
        }
        p.drill_up = DRILL_UP_TIME;
        p.drill_air = true;
        p.dash_timer = 0;
        // El Turbotaladro recarga antes de que termine el vuelo perforador
        p.dash_cooldown = if turbo {
            DRILL_UP_TIME - 1
        } else if self.upgrades.dash_turbo {
            18
        } else {
            34
        };
        p.vy = -DRILL_UP_V;
        p.vx *= 0.3;
        p.on_ground = false;
        p.coyote = 0;
        p.jump_rising = false;
        p.slamming = false;
        p.climbing = false;
        p.stuck = StuckState::None;
        let (x, y) = (self.pcx(), self.player.y + self.player.h);
        self.fx(fxk::DUST, x, y, fxc::CREAM, 10);
        self.fx(fxk::RING, x, y, if second { fxc::CYAN } else { fxc::ORANGE }, 10);
        if second {
            self.text(x, self.player.y - 6.0, "TURBO!", fxc::CYAN);
        }
        events.extend([
            RealmEvent::Sfx("drill"),
            RealmEvent::Sfx("cape_spin"),
            RealmEvent::Haptic("medium"),
        ]);
        if !self.drill_hinted {
            self.drill_hinted = true;
            self.show_hint(
                "SUPER DRILL! B+▲ drills upward and the dash (B) breaks blocks sideways",
                240,
            );
        }
        true
    }

    /// Mientras sube: perfora la fila que está por tocar la cabeza (3 de ancho;
    /// 5 con la Broca Ancha).
    pub(super) fn drill_ceiling(&mut self, events: &mut Vec<RealmEvent>) {
        let head = self.player.y + self.player.vy - 1.0;
        let r = (head / TS).floor() as i32;
        let c = (self.pcx() / TS).floor() as i32;
        let half = self.drill_half_width();
        let mut broke = 0;
        for dc in -half..=half {
            if self.super_break(events, c + dc, r) {
                broke += 1;
            }
        }
        if self.frame % 2 == 0 {
            let (x, y) = (self.pcx(), self.player.y + self.player.h);
            self.fx(fxk::DUST, x, y, fxc::ORANGE, 2);
        }
        if broke > 0 {
            self.shake = self.shake.max(3.0);
            events.extend([RealmEvent::Sfx("break_block"), RealmEvent::Haptic("light")]);
        }
    }

    /// Casillas a cada lado del centro que abre el Super Taladro hacia arriba y
    /// el pisotón: 1 (3 de ancho) o 2 con la Broca Ancha (5 de ancho).
    pub fn drill_half_width(&self) -> i32 {
        if self.upgrades.wide_drill {
            2
        } else {
            1
        }
    }

    /// Rompe una veta o una veta de gemas que ya se quitó del mapa: suelta su
    /// recompensa, cuenta para las estadísticas y hace sus efectos.
    pub(super) fn vein_reward(&mut self, events: &mut Vec<RealmEvent>, t: u8, c: i32, r: i32) {
        let (x, y) = (c as f32 * TS + 16.0, r as f32 * TS + 16.0);
        let color = vein_fx(self.realm);
        // The Block Magnet breaks many at once and shows them all together
        let quiet = self.smash.on;
        if !quiet {
            self.fx(fxk::DEBRIS, x, y, color, 7);
        }
        if t == tile::GEM_VEIN {
            self.gems_broken += 1;
            let n = if self.upgrades.vein_sense { 4 } else { 2 };
            self.orbs += n;
            self.score += 60 * n;
            if !quiet {
                self.text(x, r as f32 * TS, &format!("+{} ●", n), fxc::GOLD);
                self.fx(fxk::SPARKLE, x, y, fxc::GOLD, 10);
                events.push(RealmEvent::Sfx("gem"));
            }
        } else {
            self.veins_broken += 1;
            self.score += 20;
            // La veta se guarda como material para construir
            if self.player.blocks < self.player.max_blocks {
                self.player.blocks += 1;
            }
            // La enredadera de la Cueva de Vetas crece por el hueco del tapón
            // hasta la superficie, para que puedas volver a subir trepando
            if self.tile_at(c, r + 1) == tile::VINE {
                let mut rr = r;
                loop {
                    self.set_tile(c, rr, tile::VINE);
                    rr -= 1;
                    let i = rr.max(0) as usize * self.cols + c as usize;
                    if rr < 1 || self.tile_at(c, rr) != tile::AIR {
                        break;
                    }
                    if self.pristine_tiles.get(i) != Some(&tile::VEIN) {
                        // Asoma un brote sobre la superficie para salir caminando
                        let pristine_vein_below = self
                            .pristine_tiles
                            .get((rr + 1) as usize * self.cols + c as usize)
                            == Some(&tile::VEIN);
                        if pristine_vein_below && self.tile_at(c, rr + 1) == tile::VINE {
                            self.set_tile(c, rr, tile::VINE);
                        }
                        break;
                    }
                }
                self.fx(fxk::SPARKLE, x, y, fxc::GREEN, 8);
            }
        }
    }

    /// Dash = Super Taladro lateral: perfora lo que tiene delante (2 de alto;
    /// 3 con la Broca Ancha).
    pub(super) fn drill_sideways(&mut self, events: &mut Vec<RealmEvent>) {
        let p = &self.player;
        let reach = p.vx.abs() + 8.0;
        let (c0, c1) = if p.facing > 0.0 {
            (((p.x + p.w) / TS).floor() as i32, ((p.x + p.w + reach) / TS).floor() as i32)
        } else {
            (((p.x - reach) / TS).floor() as i32, (p.x / TS).floor() as i32)
        };
        let t0 = ((p.y + 2.0) / TS).floor() as i32;
        let b0 = ((p.y + p.h - 2.0) / TS).floor() as i32;
        let extra = if self.upgrades.wide_drill { 2 } else { 1 };
        let mut broke = 0;
        for c in c0..=c1 {
            for r in (t0 - extra)..=b0 {
                // Sobre la cabeza no deshace tus puentes: solo lo que tienes delante
                if r < t0 && self.tile_at(c, r) == tile::BUILT {
                    continue;
                }
                if self.super_break(events, c, r) {
                    broke += 1;
                }
            }
        }
        if broke > 0 {
            self.shake = self.shake.max(2.5);
            events.extend([RealmEvent::Sfx("break_block"), RealmEvent::Haptic("light")]);
        }
    }

    /// Chocó contra un techo que no se rompe: golpe que aturde alrededor.
    /// En el Reino de las Raíces (R-1), el impacto desata una Onda Raíz de mayor
    /// radio que recarga el salto aéreo y regala 1 semilla si estás en cero.
    pub(super) fn drill_bonk(&mut self, events: &mut Vec<RealmEvent>) {
        self.player.drill_up = 0;
        self.player.vy = 1.0;
        let (cx, hy) = (self.pcx(), self.player.y);
        let in_roots = self.realm == RealmId::Roots;
        let radius = if in_roots { ROOTS_WAVE_RADIUS } else { DRILL_BONK_RADIUS };
        self.shake = self.shake.max(if in_roots { 5.0 } else { 4.0 });
        self.fx(fxk::RING, cx, hy, fxc::ORANGE, 14);
        self.fx(fxk::DEBRIS, cx, hy, fxc::STONE, 6);
        if in_roots {
            self.player.drill_air = false;
            self.player.drill_extra = false;
            self.player.air_jumps = if self.upgrades.double_jump { 1 } else { 0 };
            if self.player.seeds == 0 && self.player.max_seeds > 0 {
                self.player.seeds = 1;
            }
            self.fx(fxk::RING, cx, hy, fxc::GOLD, 18);
            self.text(cx, hy - 8.0, "ROOT WAVE!", fxc::GOLD);
        }
        events.extend([RealmEvent::Sfx("slam"), RealmEvent::Haptic("medium")]);
        for idx in 0..self.enemies.len() {
            if !self.enemies[idx].alive || self.enemy_dormant(idx) {
                continue;
            }
            let e = &self.enemies[idx];
            let (ex, ey) = (e.x + e.w * 0.5, e.y + e.h * 0.5);
            if (ex - cx).hypot(ey - hy) < radius {
                self.damage_enemy(events, idx, 2, if ex >= cx { 1.0 } else { -1.0 });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::gen::build_realm_world;

    #[test]
    fn roots_drill_bonk_triggers_root_wave_and_recharges() {
        let mut w = build_realm_world(0);
        w.player.drill_air = true;
        w.upgrades.double_jump = true;
        w.player.air_jumps = 0;
        w.player.seeds = 0;
        let mut events = Vec::new();
        w.drill_bonk(&mut events);
        assert!(!w.player.drill_air, "Root Wave in R-1 recharges the air Super Drill");
        assert_eq!(w.player.air_jumps, 1, "Root Wave in R-1 recharges the double jump");
        assert_eq!(w.player.seeds, 1, "Root Wave in R-1 gives 1 seed if you have 0");
    }

    #[test]
    fn non_roots_drill_bonk_does_not_trigger_root_wave() {
        let mut w = build_realm_world(1);
        w.player.drill_air = true;
        w.upgrades.double_jump = true;
        w.player.air_jumps = 0;
        let mut events = Vec::new();
        w.drill_bonk(&mut events);
        assert!(w.player.drill_air, "Outside R-1 a ceiling hit doesn't recharge drill_air");
        assert_eq!(w.player.air_jumps, 0, "Outside R-1 a ceiling hit doesn't recharge air_jumps");
    }
}
