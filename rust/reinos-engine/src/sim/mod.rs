// ============================================================================
// Simulación 60 Hz: física del jugador, entorno, cámara y música por zona.
// ============================================================================

mod actors;
mod build;
mod clock;
pub(crate) mod elders;
pub(crate) mod music;
pub(crate) mod ice;
pub(crate) mod power;
pub(crate) mod brawl;
pub(crate) mod drill;
pub(crate) mod volcano;
pub(crate) mod mirror;
pub(crate) mod bubble;
pub(crate) mod lantern;
pub(crate) mod garden;
pub(crate) mod observatory;
pub(crate) mod rematch;
pub(crate) mod workshop;
pub(crate) mod dunes;
pub(crate) mod dreams;
pub(crate) mod fireworks;
pub(crate) mod railway;
pub(crate) mod tides;
pub(crate) mod seasons;
pub(crate) mod globe;
pub(crate) mod bamboo;
pub(crate) mod manor;
pub(crate) mod temple;
pub(crate) mod reverie;
pub(crate) mod halls;
pub(crate) mod odd;
pub(crate) mod cartridge;
pub(crate) mod plaza;
pub(crate) mod fair;
pub(crate) mod flipper;
pub(crate) mod highlands;
pub(crate) mod theater;
pub(crate) mod foundry;
pub(crate) mod savanna;
pub(crate) mod apiary;
pub(crate) mod caldera;
pub(crate) mod citadel;
pub(crate) mod alchemy;
pub(crate) mod beyond;
pub(crate) mod yarn;
pub(crate) mod post;
pub(crate) mod fossil;
pub(crate) mod wonders;
pub mod home;
mod ferry;
mod smash;
mod fishing;
mod interact;
mod storm;
mod tools;

use crate::types::*;

pub const GRAVITY: f32 = 0.55;
pub const MAX_FALL: f32 = 12.0;
pub const WALK: f32 = 3.4;
pub const RUN: f32 = 5.4;
pub const ORANGE_RUN: f32 = 9.6;
pub const JUMP_V: f32 = 10.7;
pub const RUN_JUMP_V: f32 = 11.5;
pub const DOUBLE_JUMP_V: f32 = 9.7;
pub const BLUE_BOUNCE: f32 = 14.2;
pub const MUSHROOM_BOUNCE: f32 = 15.5;
pub const SUNFLOWER_BOOST: f32 = 14.8;
/// R-16: rebote en las almohadas (caída mínima, ganancia, tope y extra con salto)
pub const PILLOW_MIN_FALL: f32 = 3.5;
pub const PILLOW_GAIN: f32 = 2.0;
pub const PILLOW_MAX: f32 = 14.0;
pub const PILLOW_JUMP: f32 = 1.5;
/// R-20: rebote en los montones de hojas (y extra con salto)
pub const LEAF_BOUNCE: f32 = 16.0;
pub const LEAF_JUMP: f32 = 1.8;
pub const COYOTE: i32 = 6;
pub const BUFFER: i32 = 7;
pub const MAGNET_LAUNCH: f32 = 18.0;
pub const RETURN_HOLD_FRAMES: i32 = 100;
/// 3.49, clear screen: A and B answer from CLEAR_MIN frames on; at CLEAR_MAX it
/// goes on to the next realm by itself
pub const CLEAR_MIN: i32 = 40;
pub const CLEAR_MAX: i32 = 600;
/// Mercy after a hit (frames), and with assist mode on
pub const HURT_MERCY: i32 = 75;
pub const ASSIST_MERCY: i32 = 150;

pub fn paint_fx(color: u8) -> u8 {
    match color {
        paint::BLUE => fxc::PAINT_BLUE,
        paint::ORANGE => fxc::ORANGE,
        paint::GREEN => fxc::PAINT_GREEN,
        _ => fxc::WHITE,
    }
}

/// Pista musical según la zona donde está el jugador.
pub fn music_for(w: &RealmWorld) -> &'static str {
    if let Some(g) = &w.guardian {
        if g.active && !g.defeated {
            return "boss";
        }
    }
    if w.player.star_timer > 0 {
        return "power";
    }
    if w.active_brawl.is_some() {
        return "boss";
    }
    // 3.32: inside a house, a calm tune
    if w.home_room_at(w.pcx(), w.pcy()) >= 0 {
        return "roots_night";
    }
    let pc = (((w.player.x + w.player.w * 0.5) / TS) as i32).clamp(0, w.cols as i32 - 1);
    let pr = ((w.player.y + w.player.h * 0.5) / TS) as i32;
    match w.realm {
        RealmId::Roots => {
            let sr = w.surface_row[pc as usize] as i32;
            if pr > sr + 5 {
                "caves"
            } else if w.is_night {
                "roots_night"
            } else {
                "roots_day"
            }
        }
        RealmId::Ink => {
            if pr < 32 {
                "sky"
            } else {
                "ink"
            }
        }
        RealmId::Magnet => {
            if w.water_row >= 0 && pr > w.water_row + 1 {
                "abyss"
            } else {
                "magnet"
            }
        }
        RealmId::Storm => {
            let (px, py) = (w.pcx(), w.pcy());
            let in_storm = w.zones.iter().any(|z| {
                z.kind == ZoneKind::Storm
                    && px > z.x
                    && px < z.x + z.w
                    && py > z.y
                    && py < z.y + z.h
            });
            if in_storm {
                "storm"
            } else {
                "sky"
            }
        }
        RealmId::Clock => "clock",
        RealmId::Music => "symphony",
        RealmId::Ice => "aurora",
        RealmId::Volcano => "forge",
        RealmId::Mirror => {
            if pr > 85 {
                "caves"
            } else {
                "mirror"
            }
        }
        RealmId::Bubble => {
            if pr > 85 {
                "caves"
            } else {
                "bubble"
            }
        }
        RealmId::Lantern => {
            if pr > 85 {
                "caves"
            } else {
                "lantern"
            }
        }
        RealmId::Garden => {
            if pr > 82 {
                "caves"
            } else {
                "garden"
            }
        }
        RealmId::Observatory => {
            if pr > 89 {
                "caves"
            } else {
                "observatory"
            }
        }
        RealmId::Workshop => {
            if pr > 89 {
                "caves"
            } else {
                "workshop"
            }
        }
        RealmId::Dunes => {
            if pr > 89 {
                "caves"
            } else {
                "dunes"
            }
        }
        RealmId::Dreams => {
            if pr > 89 {
                "caves"
            } else {
                "dreams"
            }
        }
        RealmId::Fireworks => {
            if pr > 84 {
                "caves"
            } else {
                "fireworks"
            }
        }
        RealmId::Railway => {
            if pr > 84 {
                "caves"
            } else {
                "railway"
            }
        }
        RealmId::Tides => "tides",
        RealmId::Seasons => {
            if pr > 86 {
                "caves"
            } else {
                "seasons"
            }
        }
        RealmId::Globe => {
            if pr > 86 {
                "caves"
            } else {
                "globe"
            }
        }
        RealmId::Bamboo => {
            if pr > 86 {
                "caves"
            } else {
                "bamboo"
            }
        }
        RealmId::Manor => "manor",
        RealmId::Temple => {
            if pr > 80 {
                "caves"
            } else {
                "temple"
            }
        }
        RealmId::Reverie => {
            if w.odd_place() {
                "liminal"
            } else if pr > 87 {
                "caves"
            } else {
                "reverie"
            }
        }
        RealmId::Halls => {
            if w.odd_place() {
                "liminal"
            } else if pr > 74 && pr <= 87 {
                "caves"
            } else {
                "halls"
            }
        }
        RealmId::Cartridge => {
            if (pr > 74 && pr <= 87) || ((cartridge::CAVE_L..=cartridge::CAVE_R).contains(&pc) && pr >= cartridge::CAVE_TOP) {
                "caves"
            } else {
                "cartridge"
            }
        }
        RealmId::Plaza => {
            if pr > 74 && pr <= 87 {
                "caves"
            } else {
                "plaza"
            }
        }
        RealmId::Fair => {
            if pr > 75 && pr <= 87 {
                "caves"
            } else {
                "fair"
            }
        }
        RealmId::Flipper => {
            if pr > flipper::G && pr <= flipper::MECH + 3 {
                "caves"
            } else {
                "flipper"
            }
        }
        RealmId::Highlands => {
            if pr > 80 {
                "caves"
            } else {
                "highlands"
            }
        }
        RealmId::Theater => {
            if pr > 80 {
                "caves"
            } else {
                "theater"
            }
        }
        RealmId::Foundry => {
            if pr > 80 {
                "caves"
            } else {
                "foundry"
            }
        }
        // (3.49: the riverbed is under the open sky too)
        RealmId::Savanna => "savanna",
        // (3.49: the meadow is at the bottom of the map; only the cave is deeper)
        RealmId::Apiary => {
            if pr > 114 {
                "caves"
            } else {
                "apiary"
            }
        }
        // (3.49: the crater is under the open sky down to its floor)
        RealmId::Caldera => {
            if pr > 111 {
                "caves"
            } else {
                "caldera"
            }
        }
        RealmId::Citadel => {
            if pr > 80 {
                "caves"
            } else {
                "citadel"
            }
        }
        RealmId::Alchemy => {
            if pr > 80 {
                "caves"
            } else {
                "alchemy"
            }
        }
        RealmId::Yarn => {
            if pr > 56 {
                "caves"
            } else {
                "yarn"
            }
        }
        RealmId::Post => {
            if pr > 84 {
                "caves"
            } else {
                "post"
            }
        }
        RealmId::Fossil => {
            if pr > 48 {
                "caves"
            } else {
                "fossil"
            }
        }
    }
}

impl RealmWorld {
    pub fn tile_at(&self, c: i32, r: i32) -> u8 {
        if c < 0 || c >= self.cols as i32 || r >= self.rows as i32 {
            return tile::BEDROCK;
        }
        if r < 0 {
            return tile::AIR;
        }
        self.tiles[r as usize * self.cols + c as usize]
    }

    pub fn solid_at(&self, c: i32, r: i32) -> bool {
        is_solid(self.tile_at(c, r))
    }

    pub fn paint_at(&self, c: i32, r: i32) -> u8 {
        if c < 0 || r < 0 || c >= self.cols as i32 || r >= self.rows as i32 {
            return paint::NONE;
        }
        self.paint[r as usize * self.cols + c as usize]
    }

    pub fn set_tile(&mut self, c: i32, r: i32, t: u8) {
        if c <= 0 || r < 0 || c >= self.cols as i32 - 1 || r >= self.rows as i32 - 1 {
            return;
        }
        // 3.32: nothing breaks or fills the rooms of the houses (or the rows under the map)
        if self.home_protects(c, r) {
            return;
        }
        let idx = r as usize * self.cols + c as usize;
        if self.tiles[idx] != t {
            self.tiles[idx] = t;
            self.dirty_tiles.push((c as usize, r as usize, t));
        }
    }

    pub fn set_paint(&mut self, c: i32, r: i32, col: u8) {
        if c < 0 || r < 0 || c >= self.cols as i32 || r >= self.rows as i32 {
            return;
        }
        if self.home_protects(c, r) {
            return;
        }
        let idx = r as usize * self.cols + c as usize;
        if self.paint[idx] != col {
            self.paint[idx] = col;
            self.dirty_paint.push((c as usize, r as usize, col));
        }
    }

    pub fn fx(&mut self, kind: u8, x: f32, y: f32, color: u8, n: u8) {
        if self.fx.len() < 48 {
            self.fx.push(FxEvent {
                kind,
                x,
                y,
                color,
                n,
            });
        }
    }

    pub fn text(&mut self, x: f32, y: f32, text: &str, color: u8) {
        if self.texts.len() < 12 {
            self.texts.push(TextEvent {
                x,
                y,
                color,
                text: text.to_string(),
            });
        }
    }

    pub fn show_hint(&mut self, text: &str, frames: i32) {
        self.hint = text.to_string();
        self.hint_timer = frames;
        self.hint_seq = self.hint_seq.wrapping_add(1);
    }

    pub fn pcx(&self) -> f32 {
        self.player.x + self.player.w * 0.5
    }

    pub fn pcy(&self) -> f32 {
        self.player.y + self.player.h * 0.5
    }

    pub fn fragments_collected(&self) -> i32 {
        let f_cnt = self.fragments.iter().filter(|f| f.taken).count() as i32;
        let b_cnt = self.beacons.iter().filter(|b| b.lit).count() as i32;
        let r_cnt = self.rods.iter().filter(|r| r.charged && !r.arena).count() as i32;
        f_cnt + b_cnt + r_cnt
    }

    pub fn explored_pct(&self) -> u32 {
        if self.explored.is_empty() {
            return 0;
        }
        let seen = self.explored.iter().filter(|&&v| v > 0).count();
        ((seen * 100) / self.explored.len()) as u32
    }

    pub fn teleport_to_shrine(&mut self, idx: usize) -> bool {
        if idx >= self.shrines.len() || !self.shrines[idx].active || self.cleared {
            return false;
        }
        let sx = self.shrines[idx].x;
        let sy = self.shrines[idx].y;
        self.smash.on = false;
        self.reset_size();
        self.reset_gravity();
        self.manor_reset();
        self.reverie_wake();
        self.halls_reset();
        self.odd_reset();
        self.cartridge_reset();
        self.plaza_reset();
        self.fair_reset();
        self.flipper_reset();
        self.highlands_reset();
        self.theater_reset();
        self.foundry_reset();
        self.savanna_reset();
        self.apiary_reset();
        self.caldera_reset();
        self.citadel_reset();
        self.alchemy_reset();
        self.yarn_reset();
        self.post_reset();
        self.fossil_reset();
        self.wonders_reset();
        self.player.x = sx - self.player.w * 0.5 + 26.0;
        self.player.y = sy - self.player.h;
        self.player.vx = 0.0;
        self.player.vy = 0.0;
        self.player.slamming = false;
        self.player.dash_timer = 0;
        self.player.drill_up = 0;
        self.player.stuck = StuckState::None;
        self.player.climbing = false;
        // 3.11.1: un respiro al llegar, como al despertar en el santuario
        self.player.invuln = self.player.invuln.max(90);
        self.player.last_safe_x = self.player.x;
        self.player.last_safe_y = self.player.y;
        self.respawn_shrine = idx;
        self.camera_x = self.pcx() - 320.0;
        self.camera_y = self.pcy() - 190.0;
        let name = self.shrines[idx].name;
        self.show_hint(&format!("Fast travel: {}", name), 180);
        self.fx(fxk::SPARKLE, sx, sy - 24.0, fxc::YELLOW, 20);
        self.fail_trial();
        true
    }

    fn respawn(&mut self) {
        self.reset_size();
        self.reset_gravity();
        self.manor_reset();
        self.reverie_wake();
        self.halls_reset();
        self.odd_reset();
        self.cartridge_reset();
        self.plaza_reset();
        self.fair_reset();
        self.flipper_reset();
        self.highlands_reset();
        self.theater_reset();
        self.foundry_reset();
        self.savanna_reset();
        self.apiary_reset();
        self.caldera_reset();
        self.citadel_reset();
        self.alchemy_reset();
        self.yarn_reset();
        self.post_reset();
        self.fossil_reset();
        self.wonders_reset();
        let s = &self.shrines[self.respawn_shrine];
        self.player.x = s.x - self.player.w * 0.5 + 26.0;
        self.player.y = s.y - self.player.h;
        self.player.vx = 0.0;
        self.player.vy = 0.0;
        self.player.hp = self.player.max_hp;
        self.player.oxygen = self.player.max_oxygen;
        self.player.invuln = 90;
        self.player.star_timer = 0;
        self.player.death_timer = 0;
        self.player.slamming = false;
        self.player.dash_timer = 0;
        self.player.drill_up = 0;
        self.player.stuck = StuckState::None;
        self.player.climbing = false;
        self.player.last_safe_x = self.player.x;
        self.player.last_safe_y = self.player.y;
        self.assist_half = 0;
        let lost = (self.orbs / 10).min(15);
        if lost > 0 && self.assist {
            self.show_hint("You wake up at the shrine • your orbs are safe", 200);
        } else if lost > 0 {
            self.orbs -= lost;
            self.show_hint(
                &format!("You wake up at the shrine • you lost {} orbs", lost),
                200,
            );
        }
    }

    /// Mercy frames after a hit
    pub fn hurt_mercy(&self) -> i32 {
        if self.assist {
            ASSIST_MERCY
        } else {
            HURT_MERCY
        }
    }

    /// Dangers that hurt through the mercy frames (spikes, seas, lightning,
    /// quakes, quicksand) call this right before `hurt_player`. With assist
    /// mode on, the mercy frames protect from them too.
    pub(super) fn pierce_mercy(&mut self) {
        if !self.assist {
            self.player.invuln = 0;
        }
    }

    /// Assist mode: the last hit cost no heart, so the next one will
    pub fn assist_half_lost(&self) -> bool {
        self.assist && self.assist_half > 0 && self.assist_half == self.player.hp
    }

    pub fn hurt_player(&mut self, events: &mut Vec<RealmEvent>, src_x: f32) {
        if self.player.invuln > 0
            || self.player.star_timer > 0
            || self.player.death_timer > 0
            || self.player.dash_timer > 0
            || self.player.drill_up > 0
            || self.smash.on
            || self.cleared
        {
            return;
        }
        // R-23: a possessed critter takes the blow and throws you out
        if self.possess_kind != 0 {
            self.release_host(events, true);
            return;
        }
        // R-41: Nub takes the blow and hides in its egg for a while
        if self.nub_on {
            self.nub_spooked(events);
            return;
        }
        if self.assist && !self.assist_half_lost() {
            // Assist mode: only every second hit costs a heart
            self.assist_half = self.player.hp;
            self.sprite_clean = false;
        } else {
            self.assist_half = 0;
            self.player.hp -= 1;
        }
        self.player.invuln = self.hurt_mercy();
        let px = self.pcx();
        self.player.vx = if px < src_x { -5.0 } else { 5.0 };
        self.player.vy = -6.0;
        self.player.stuck = StuckState::None;
        self.player.slamming = false;
        self.player.climbing = false;
        self.shake = self.shake.max(6.0);
        self.fx(fxk::BURST, px, self.pcy(), fxc::RED, 12);
        events.push(RealmEvent::Haptic("heavy"));
        if self.player.hp <= 0 {
            self.player.death_timer = 80;
            self.player.vy = -8.0;
            self.deaths += 1;
            self.fail_trial();
            if self.fury {
                self.end_fury(events, "You fell! The fury calmed down: ring the gong for a rematch");
            }
            events.push(RealmEvent::Sfx("die"));
        } else {
            events.push(RealmEvent::Sfx("power_down"));
        }
    }

    pub fn step(&mut self, input: RealmInput, view_w: f32, view_h: f32) -> Vec<RealmEvent> {
        let mut events = Vec::new();
        self.frame += 1;
        // Before anything rebuilds the input: assist mode is a setting, not a button
        self.assist = input.assist;
        if !self.assist {
            self.assist_half = 0;
        }
        // R-23: a possessed critter can't dash, drill or build; a ghost can't build
        let input = if self.realm == RealmId::Manor { self.manor_input(input) } else { input };
        // R-1: the Block Magnet. While it is on the buttons do nothing else: the
        // arrows steer it, and holding Y still takes you to the shrine
        self.smash_button(&mut events, input);
        let steer = input;
        let input = if self.smash.on {
            RealmInput { spin: input.spin, ..Default::default() }
        } else {
            input
        };
        let jump_pressed = input.jump && !self.prev_jump;
        let fire_pressed = input.fire && !self.prev_fire;
        let spin_pressed = input.spin && !self.prev_spin;
        let run_pressed = input.run && !self.prev_run;
        let up_pressed = input.up && !self.prev_up;
        let build_pressed = input.build && !self.prev_build;
        self.prev_build = input.build;
        self.prev_jump = input.jump;
        self.prev_fire = input.fire;
        self.prev_spin = input.spin;
        self.prev_up = input.up;
        self.prev_run = input.run;

        if self.hint_timer > 0 {
            self.hint_timer -= 1;
        }
        if self.shake > 0.0 {
            self.shake = (self.shake - 0.5).max(0.0);
        }
        if self.combo_timer > 0 {
            self.combo_timer -= 1;
            if self.combo_timer == 0 {
                self.combo = 0;
            }
        }

        if self.cleared {
            self.clear_timer += 1;
            if self.clear_timer % 10 == 0 {
                let c = [fxc::PINK, fxc::SKY, fxc::YELLOW, fxc::GREEN]
                    [(self.clear_timer as usize / 10) % 4];
                let sx = self.portal_x + ((self.clear_timer as f32) * 0.7).sin() * 90.0;
                let sy = self.portal_y - 90.0 - ((self.clear_timer as f32) * 0.3).cos() * 30.0;
                self.fx(fxk::BURST, sx, sy, c, 16);
            }
            // 3.49: the clear screen waits for you to read it. A goes on to the
            // next realm (it goes on by itself in the end) and B keeps playing here
            // (`request_next` lasts one step: the client loads the realm once)
            let ready = self.clear_timer > CLEAR_MIN;
            self.request_next = (ready && jump_pressed) || self.clear_timer == CLEAR_MAX;
            if ready && run_pressed && !self.request_next {
                self.cleared = false;
                self.clear_timer = 0;
                events.push(RealmEvent::Sfx("portal"));
            }
            self.update_camera(view_w, view_h);
            return events;
        }

        // Ciclo día/noche
        if self.has_day_night {
            self.clock += 1;
            let phase = (self.clock % self.day_length) as f32 / self.day_length as f32;
            let night = phase > 0.62;
            if night != self.is_night {
                self.is_night = night;
                self.show_hint(
                    if night {
                        "NIGHT FALLS: the firefly stairs glow and the shades come out"
                    } else {
                        "DAWN: the sunflowers boost you again"
                    },
                    240,
                );
                events.push(RealmEvent::Sfx(if night {
                    "chase_growl"
                } else {
                    "checkpoint"
                }));
            }
        }

        if self.player.death_timer > 0 {
            self.player.death_timer -= 1;
            self.player.vy = (self.player.vy + 0.3).min(6.0);
            self.player.y += self.player.vy;
            if self.player.death_timer <= 0 {
                self.respawn();
            }
            self.update_camera(view_w, view_h);
            return events;
        }

        let p = &mut self.player;
        if p.invuln > 0 {
            p.invuln -= 1;
        }
        if p.tool_cooldown > 0 {
            p.tool_cooldown -= 1;
        }
        if p.polarity_cooldown > 0 {
            p.polarity_cooldown -= 1;
        }
        if p.drilling > 0 {
            p.drilling -= 1;
        }
        if p.shooting > 0 {
            p.shooting -= 1;
        }
        if p.dash_timer > 0 {
            p.dash_timer -= 1;
        }
        if p.dash_cooldown > 0 {
            p.dash_cooldown -= 1;
        }
        if p.drill_up > 0 {
            p.drill_up -= 1;
            if p.drill_up == 0 {
                // Al terminar de perforar sigue subiendo un poco, sin tirón
                p.vy = p.vy.max(-4.0);
            }
        }
        if p.land_timer > 0 {
            p.land_timer -= 1;
        }
        p.anim = p.anim.wrapping_add(1);

        // 3.32: inside a house X and Y decorate (no tools, no going back)
        let at_home = self.home.enabled && self.home_room_at(self.pcx(), self.pcy()) >= 0;

        // Mantener Y: volver al último santuario
        self.return_hold = if input.spin && !at_home { self.return_hold + 1 } else { 0 };
        if self.return_hold == RETURN_HOLD_FRAMES {
            let target = self.respawn_shrine;
            if self.teleport_to_shrine(target) {
                events.extend([RealmEvent::Sfx("portal"), RealmEvent::Haptic("medium")]);
            }
        }

        // Super Taladro hacia arriba (B + ▲); si no, dash táctico con B
        // R-13: con la gravedad invertida no hay Super Taladro hacia arriba
        let drilled_up =
            run_pressed && input.up && !self.grav_inv && !at_home && self.try_drill_up(&mut events);
        if run_pressed
            && !drilled_up
            && !input.up
            && self.player.dash_cooldown <= 0
            && !self.player.swimming
        {
            let dir = if input.right {
                1.0
            } else if input.left {
                -1.0
            } else {
                self.player.facing
            };
            let turbo = self.upgrades.dash_turbo;
            let inv = self.grav_inv;
            let p = &mut self.player;
            p.facing = dir;
            p.dash_timer = if turbo { 13 } else { 11 };
            p.dash_cooldown = if turbo { 18 } else { 34 };
            p.vx = dir * 9.8;
            p.vy = if inv { p.vy.max(-0.5) } else { p.vy.min(0.5) };
            p.stuck = StuckState::None;
            p.climbing = false;
            let (x, y) = (self.pcx(), self.pcy());
            self.fx(fxk::DUST, x - dir * 10.0, y + 8.0, fxc::SKY, 8);
            events.extend([RealmEvent::Sfx("cape_spin"), RealmEvent::Haptic("light")]);
        }

        // Pisotón sísmico (▼ en el aire). R-13: con la gravedad invertida va
        // hacia tus pies (el techo) y rompe lo que pisas allá arriba
        let inv = self.grav_inv;
        if !self.player.on_ground
            && !self.player.swimming
            && !self.player.climbing
            && self.player.stuck == StuckState::None
            && input.down
            && !self.player.slamming
            && self.ghost_timer == 0
            && self.possess_kind == 0
            && (if inv { self.player.vy < 4.0 } else { self.player.vy > -4.0 })
        {
            self.player.slamming = true;
            self.player.slam_chain = false;
            self.player.vy = if inv { -13.5 } else { 13.5 };
            self.player.vx *= 0.2;
            events.push(RealmEvent::Sfx("wrench_throw"));
        }

        // Pesca (X junto a un lugar de pesca); si no, herramientas (X) y secundaria (Y)
        let was_fishing = self.fishing.is_some();
        let (at_home, home_up) = if self.home.enabled && !drilled_up && !self.smash.on {
            self.update_home(&mut events, fire_pressed, spin_pressed, up_pressed)
        } else {
            (false, false)
        };
        let up_pressed = up_pressed && !home_up;
        if at_home || self.smash.on {
            // X and Y belong to the decorating (or to nobody, with the Block Magnet)
        } else if !self.update_fishing(&mut events, input, fire_pressed, jump_pressed) {
            self.use_tools(&mut events, input, fire_pressed, spin_pressed);
        }
        let jump_pressed = jump_pressed && !was_fishing && self.fishing.is_none();

        // Construir bloques (🧱) y recarga lenta para no quedar varado
        if build_pressed && !at_home {
            self.try_build(&mut events, input);
        }
        if self.realm != RealmId::Roots && self.player.blocks < 6 && self.frame % 240 == 0 {
            self.player.blocks += 1;
        }

        // Conversar / comprar (▲)
        self.update_npcs(&mut events, up_pressed);

        // Entorno: agua, oxígeno, enredaderas, zonas
        self.update_smash_rebuild();
        if self.smash.on {
            self.update_smash(&mut events, steer);
            self.touch_shrines(&mut events);
        } else {
            self.physics(&mut events, input, jump_pressed);

            // Peligros, girasoles, santuarios
            self.hazards_and_landmarks(&mut events);
        }

        // 3.49: the portal is entered on purpose: a fresh ▲ standing at it, and
        // not while ▲ aims a tool, a block or the Super Drill
        if up_pressed
            && !(run_pressed || input.fire || input.spin || input.build)
            && self.at_portal()
        {
            self.enter_portal(&mut events);
            return events;
        }
        // 3.54: the wrong doors of R-25 and R-26
        if up_pressed && self.talk_npc < 0 && !(run_pressed || input.fire || input.spin || input.build) {
            self.open_odd_door(&mut events);
        }

        self.collect(&mut events);
        self.update_chests(&mut events);
        self.update_secrets(&mut events);
        self.update_vein_hint();
        self.update_trials(&mut events);
        self.update_brawls(&mut events, up_pressed);
        // R-13: pisotones hacia arriba con la gravedad invertida
        self.inverted_stomps(&mut events);
        self.update_rematch(&mut events, up_pressed);
        self.step_enemies(&mut events);
        self.ward_shrines();
        self.step_guardian(&mut events);
        self.mirror_projectiles(&mut events);
        self.step_projectiles(&mut events);
        self.update_bubble(&mut events);
        self.update_lantern(&mut events);
        self.update_garden(&mut events);
        self.update_observatory(&mut events);
        self.update_workshop(&mut events);
        self.update_dunes(&mut events, jump_pressed);
        self.update_dreams(&mut events);
        self.update_fireworks(&mut events);
        self.update_railway(&mut events);
        self.update_tides(&mut events);
        self.update_seasons(&mut events);
        self.update_globe(&mut events);
        self.update_bamboo(&mut events);
        self.update_manor(&mut events);
        self.update_temple(&mut events);
        self.update_reverie(&mut events);
        self.update_halls(&mut events);
        self.update_odd(&mut events);
        self.update_cartridge(&mut events);
        self.update_plaza(&mut events);
        self.update_fair(&mut events);
        self.update_flipper(&mut events, input);
        self.update_highlands(&mut events);
        self.update_theater(&mut events);
        self.update_foundry(&mut events);
        self.update_savanna(&mut events);
        self.update_ferries(&mut events);
        self.update_apiary(&mut events);
        self.update_caldera(&mut events);
        self.update_citadel(&mut events);
        self.update_alchemy(&mut events);
        self.update_yarn(&mut events);
        self.update_post(&mut events);
        self.update_fossil(&mut events);
        self.update_wonders(&mut events);
        self.update_storm(&mut events, view_w);
        self.update_clock(&mut events);
        self.update_symphony(&mut events);
        self.update_glacier(&mut events);
        self.update_volcano();
        self.update_mirror();
        self.update_star();
        self.explore();
        self.update_music();
        self.update_camera(view_w, view_h);
        events
    }

    fn physics(&mut self, events: &mut Vec<RealmEvent>, input: RealmInput, jump_pressed: bool) {
        // R-10: A dentro de la burbuja la revienta (no salta)
        let jump_pressed = if jump_pressed && self.float_timer > 0 {
            self.float_jump(events);
            false
        } else {
            jump_pressed
        };
        let cc = (self.pcx() / TS).floor() as i32;
        let cr = (self.pcy() / TS).floor() as i32;
        let hr = ((self.player.y + 4.0) / TS).floor() as i32;
        // R-29: you swim (slowly sinking) through the foam balls of the
        // ball pit, and never run out of air in there
        let in_pit = self.tile_at(cc, cr) == tile::BALL_PIT;
        let head_pit = self.tile_at(cc, hr) == tile::BALL_PIT;
        let in_water = is_water(self.tile_at(cc, cr)) || in_pit;
        let head_water = is_water(self.tile_at(cc, hr));
        if in_water && !self.player.swimming && self.player.vy > 3.0 {
            let (x, y) = (self.pcx(), self.player.y + self.player.h);
            if in_pit {
                self.fx(fxk::DEBRIS, x, y, fxc::PINK, 8);
                self.fx(fxk::DEBRIS, x, y, fxc::SKY, 6);
                events.push(RealmEvent::Sfx("ball_pit"));
            } else {
                self.fx(fxk::SPLASH, x, y, fxc::SKY, 12);
                events.push(RealmEvent::Sfx("splash"));
            }
        }
        self.player.swimming = in_water;
        if in_water {
            self.player.slamming = false;
            self.player.drill_up = 0;
        }

        // Columna de la enredadera que toca el jugador (si hay)
        let vine_col = {
            let p = &self.player;
            let l = ((p.x + 5.0) / TS).floor() as i32;
            let rr = ((p.x + p.w - 5.0) / TS).floor() as i32;
            let t0 = ((p.y + 4.0) / TS).floor() as i32;
            let b0 = ((p.y + p.h - 4.0) / TS).floor() as i32;
            let mut found = None;
            'outer: for r in t0..=b0 {
                for c in l..=rr {
                    if is_climbable(self.tile_at(c, r)) {
                        found = Some(c);
                        break 'outer;
                    }
                }
            }
            found
        };
        let on_vine = vine_col.is_some();
        // Tocando una enredadera (o justo sobre su punta) puedes saltar aunque no
        // estés trepando (3.11): en el tope de una enredadera el salto ya no falla
        let vine_below = {
            let p = &self.player;
            let fr = ((p.y + p.h + 2.0) / TS).floor() as i32;
            is_climbable(self.tile_at((self.pcx() / TS).floor() as i32, fr))
        };
        if (on_vine || vine_below)
            && !self.player.climbing
            && !self.player.slamming
            && !self.player.swimming
        {
            self.player.coyote = self.player.coyote.max(2);
        }
        if !on_vine {
            self.player.climbing = false;
        } else if (input.up || (input.down && !self.player.on_ground))
            && !self.player.climbing
            && !self.player.slamming
            && self.player.dash_timer == 0
            && self.player.drill_up == 0
        {
            self.player.climbing = true;
            self.player.drill_air = false;
            self.player.drill_extra = false;
        }

        if head_water {
            self.player.oxygen = (self.player.oxygen - 1).max(0);
            if self.player.oxygen == 0 && self.frame % 80 == 0 {
                self.player.invuln = 0;
                let px = self.pcx();
                self.hurt_player(events, px);
                self.show_hint(
                    "OUT OF AIR! Look for bubble columns or swim to the surface",
                    140,
                );
            }
        } else {
            self.player.oxygen = (self.player.oxygen + 14).min(self.player.max_oxygen);
        }

        let mut updraft = 0.0_f32;
        let mut in_bubbles = false;
        for z in &self.zones {
            let p = &self.player;
            if p.x + p.w > z.x && p.x < z.x + z.w && p.y + p.h > z.y && p.y < z.y + z.h {
                if z.kind == ZoneKind::Bubbles {
                    self.player.oxygen = (self.player.oxygen + 16).min(self.player.max_oxygen);
                    updraft = updraft.max(z.force * 0.5);
                    in_bubbles = true;
                } else {
                    updraft = updraft.max(z.force);
                }
            }
        }

        let dir_x = (input.right as i32 - input.left as i32) as f32;
        if dir_x != 0.0 && self.player.stuck == StuckState::None && self.player.dash_timer == 0 {
            self.player.facing = dir_x;
        }
        let floor_paint = if self.player.on_ground {
            let fc0 = ((self.player.x + 2.0) / TS).floor() as i32;
            let fc1 = ((self.player.x + self.player.w - 2.0) / TS).floor() as i32;
            let fr = ((self.player.y + self.player.h + 1.0) / TS).floor() as i32;
            let p0 = self.paint_at(fc0, fr);
            if p0 != paint::NONE {
                p0
            } else {
                self.paint_at(fc1, fr)
            }
        } else {
            paint::NONE
        };
        let mut max_speed = if floor_paint == paint::ORANGE {
            ORANGE_RUN
        } else if input.run {
            RUN
        } else {
            WALK
        };
        if in_water {
            max_speed = if input.run { 3.8 } else { 2.8 };
        }
        // R-23: a suit of armor is slow
        if self.possess_kind == manor::HOST_ARMOR {
            max_speed = max_speed.min(manor::ARMOR_SPEED);
        }
        // R-41: Nub runs faster than you, and wades through the tar
        if self.nub_on {
            max_speed = self.nub_speed(input.run);
        }

        let hooked = self.player.hooked;
        let jump_pressed = if hooked {
            self.hook_physics(events, input, jump_pressed);
            false
        } else {
            jump_pressed
        };
        if hooked {
            // El péndulo del gancho ya calculó la velocidad
        } else if self.player.climbing {
            // Trepando arriba/abajo, el lateral apenas desvía y el jugador se
            // centra solo en la enredadera: no te caes por rozar ◀ ▶.
            let vertical = input.up || input.down;
            self.player.vx = dir_x * if vertical { 1.1 } else { 2.5 };
            if let (Some(c), true) = (vine_col, dir_x == 0.0 && vertical) {
                let target = c as f32 * TS + TS * 0.5;
                self.player.vx = ((target - self.pcx()) * 0.25).clamp(-2.0, 2.0);
            }
            self.player.vy = (input.down as i32 - input.up as i32) as f32 * 3.2;
            self.player.air_jumps = if self.upgrades.double_jump { 1 } else { 0 };
            if jump_pressed {
                self.player.climbing = false;
                self.player.vy = -JUMP_V * 0.92;
                self.player.jump_rising = true;
                events.push(RealmEvent::Sfx("jump"));
            }
        } else if self.player.stuck != StuckState::None {
            self.player.vx = 0.0;
            self.player.vy = 0.0;
            if self.player.stuck == StuckState::Ceiling {
                self.player.vx = dir_x * 2.8;
            } else {
                self.player.vy = (input.down as i32 - input.up as i32) as f32 * 2.8;
            }
            let release = match self.player.stuck {
                StuckState::Ceiling => input.down,
                StuckState::WallLeft => input.right,
                StuckState::WallRight => input.left,
                StuckState::None => false,
            };
            if jump_pressed || release {
                let prev = self.player.stuck;
                self.player.stuck = StuckState::None;
                self.player.vy = if prev == StuckState::Ceiling {
                    2.0
                } else {
                    -JUMP_V * 0.92
                };
                if prev == StuckState::WallLeft {
                    self.player.vx = 5.5;
                } else if prev == StuckState::WallRight {
                    self.player.vx = -5.5;
                }
                events.push(RealmEvent::Sfx("wall_jump"));
            }
            // Si ya no hay pintura verde, se despega
            if !self.still_stuck() {
                self.player.stuck = StuckState::None;
            }
        } else if self.player.drill_up > 0 {
            // Super Taladro: sube recto, con un poco de control lateral
            self.player.vy = -drill::DRILL_UP_V;
            self.player.vx = dir_x * 2.2;
        } else if self.player.dash_timer > 0 {
            self.player.vy = if self.grav_inv {
                (self.player.vy - 0.1).max(-2.0)
            } else {
                (self.player.vy + 0.1).min(2.0)
            };
            if self.frame % 3 == 0 {
                let (x, y) = (self.pcx() - self.player.facing * 12.0, self.pcy());
                self.fx(fxk::DUST, x, y, fxc::SKY, 2);
            }
        } else if self.float_timer > 0 {
            // R-10: dentro de una burbuja
            self.float_physics(dir_x);
        } else {
            // En el hielo cuesta frenar y arrancar (R-7)
            let on_ice = self.player.on_ground && {
                let fc0 = ((self.player.x + 2.0) / TS).floor() as i32;
                let fc1 = ((self.player.x + self.player.w - 2.0) / TS).floor() as i32;
                let fr = ((self.player.y + self.player.h + 1.0) / TS).floor() as i32;
                is_slippery(self.tile_at(fc0, fr)) || is_slippery(self.tile_at(fc1, fr))
            };
            let accel = if on_ice {
                if dir_x == 0.0 {
                    0.05
                } else {
                    0.13
                }
            } else if self.player.on_ground {
                0.42
            } else if self.mirror_fling > 0 && dir_x * self.player.vx >= 0.0 {
                // R-9: tras salir disparado de un espejo casi no frenas en el aire
                0.04
            } else {
                0.28
            };
            let mut target_vx = dir_x * max_speed;
            // R-21: on a tilted globe you drift downhill (much faster on ice)
            if self.realm == RealmId::Globe && self.tilt != 0 && self.player.on_ground {
                let drift = if on_ice { globe::DRIFT_ICE } else { globe::DRIFT };
                target_vx += self.tilt as f32 * drift;
            }
            // R-31: with the glider open the wind carries you
            if let Some(v) = self.glide_target_vx(dir_x) {
                target_vx = v;
            }
            let p = &mut self.player;
            if (p.vx - target_vx).abs() <= accel {
                p.vx = target_vx;
            } else if p.vx < target_vx {
                p.vx += accel;
            } else {
                p.vx -= accel;
            }

            // R-18: en la vagoneta, ella decide la velocidad
            if self.cart_on {
                self.cart_drive(dir_x);
            }
            // R-41: head down, Nub goes straight ahead
            if self.nub_charge > 0 {
                self.player.vx = self.player.facing * fossil::CHARGE_SPEED;
            }

            if self.realm == RealmId::Magnet {
                let (ax, ay) = self.magnet_field();
                self.player.vx += ax * 0.5;
                self.player.vy += ay * 0.5;
            }

            if in_water {
                let p = &mut self.player;
                p.vy += 0.12;
                if input.up {
                    p.vy -= 0.45;
                }
                if input.down {
                    p.vy += 0.35;
                }
                let mut leap = false;
                if jump_pressed {
                    if !head_water && !head_pit {
                        // Cerca de la superficie: salto completo fuera del agua
                        p.vy = -10.4;
                        leap = true;
                        events.push(RealmEvent::Sfx("splash"));
                    } else {
                        p.vy = -5.8;
                        events.push(RealmEvent::Sfx("swim"));
                    }
                }
                // Elevador de burbujas: mantener ▲ o A dentro de una columna
                if in_bubbles && (input.up || input.jump) {
                    p.vy = (p.vy - 0.9).max(-7.5);
                    leap = leap || !head_water;
                }
                if !leap {
                    p.vy = p.vy.clamp(-7.5, 4.8);
                }
                if in_pit {
                    // The foam balls hold you up: you sink slowly
                    p.vy = p.vy.min(1.8);
                }
            } else if self.grav_inv {
                // R-13: gravedad invertida, caes hacia arriba
                let p = &mut self.player;
                p.gliding = false;
                p.vy = (p.vy - GRAVITY).max(-MAX_FALL);
            } else if self.highlands_float() {
                // R-31: the pinwheel glider (and the warm air of the vents)
            } else if self.caldera_float() {
                // R-36: rising hydrothermal geyser plume
            } else if self.apiary_cling(input, jump_pressed, events) {
                // R-35: clinging to a honey-coated wax wall
            } else if self.manor_float(input) {
                // R-23: a ghost floats down and a possessed bat flies
            } else {
                let moon = self.wonder_gravity();
                let p = &mut self.player;
                p.gliding = !p.on_ground
                    && p.vy > 0.0
                    && input.jump
                    && self.realm == RealmId::Ink
                    && !p.slamming;
                if p.gliding {
                    p.vy = (p.vy + 0.15).min(2.0) - updraft * 0.55;
                } else if moon < 1.0 {
                    // 3.41 Moon Hop: light as the moon, and a gentler fall
                    p.vy = (p.vy + GRAVITY * moon - updraft).min(MAX_FALL * 0.7);
                } else {
                    p.vy = (p.vy + GRAVITY - updraft).min(MAX_FALL);
                }
            }
        }

        // Coyote, buffer, salto y doble salto (R-12: el diminuto salta menos)
        // R-13: con la gravedad invertida se salta hacia abajo
        let gs = self.grav_sign();
        let jump_mul = garden::jump_mul(self.size_state) * gs * manor::jump_mul(self.ghost_timer, self.possess_kind);
        // R-28: no jumping on an escalator that runs down
        let esc_lock = self.realm == RealmId::Plaza && self.on_down_escalator();
        let p = &mut self.player;
        if p.on_ground {
            p.drill_air = false;
            p.drill_extra = false;
            p.coyote = COYOTE;
            p.air_jumps = if self.upgrades.double_jump { 1 } else { 0 };
            p.gusts = if self.upgrades.double_gust { 2 } else { 1 };
            if esc_lock {
                p.coyote = 0;
                p.air_jumps = 0;
            }
        } else if p.coyote > 0 {
            p.coyote -= 1;
        }
        if jump_pressed {
            p.jump_buffer = BUFFER;
        } else if p.jump_buffer > 0 {
            p.jump_buffer -= 1;
        }
        if p.jump_buffer > 0 && !p.swimming && !p.climbing && p.stuck == StuckState::None {
            if p.coyote > 0 {
                p.vy = -(if input.run || p.vx.abs() > RUN {
                    RUN_JUMP_V
                } else {
                    JUMP_V
                }) * jump_mul;
                p.on_ground = false;
                p.coyote = 0;
                p.jump_buffer = 0;
                p.jump_rising = true;
                p.slamming = false;
                let (x, y) = (p.x + p.w * 0.5, p.y + p.h);
                self.fx(fxk::DUST, x, y, fxc::CREAM, 5);
                events.extend([RealmEvent::Sfx("jump"), RealmEvent::Haptic("light")]);
            } else if p.air_jumps > 0 {
                p.air_jumps -= 1;
                p.vy = -DOUBLE_JUMP_V * jump_mul;
                p.jump_buffer = 0;
                p.jump_rising = true;
                p.slamming = false;
                let (x, y) = (p.x + p.w * 0.5, p.y + p.h);
                self.fx(fxk::RING, x, y, fxc::ICE, 10);
                events.extend([RealmEvent::Sfx("spin_jump"), RealmEvent::Haptic("light")]);
            }
        }
        let p = &mut self.player;
        if !input.jump && p.jump_rising && p.vy * gs < -3.5 {
            p.vy *= 0.55;
            p.jump_rising = false;
        }
        if p.vy * gs >= 0.0 {
            p.jump_rising = false;
        }

        if esc_lock && jump_pressed {
            self.plaza_no_jump();
        }

        // Dash = Super Taladro lateral: grietas, tus bloques y (en Raíces) la tierra
        if self.player.dash_timer > 0 {
            self.drill_sideways(events);
        }

        // R-9: cruzar un espejo antes de chocar con su panel
        if self.mirror_warp(events) {
            return;
        }

        // Colisión horizontal
        self.player.x += self.player.vx;
        let t0 = ((self.player.y + 2.0) / TS).floor() as i32;
        let b0 = ((self.player.y + self.player.h - 2.0) / TS).floor() as i32;
        if self.player.vx > 0.0 {
            let rc = ((self.player.x + self.player.w) / TS).floor() as i32;
            for r in t0..=b0 {
                if self.player_solid(rc, r) {
                    self.player.x = rc as f32 * TS - self.player.w;
                    self.player.vx = 0.0;
                    if self.paint_at(rc, r) == paint::GREEN
                        && !self.player.on_ground
                        && !self.player.swimming
                    {
                        self.player.stuck = StuckState::WallRight;
                        self.player.facing = 1.0;
                    }
                    break;
                }
            }
        } else if self.player.vx < 0.0 {
            let lc = (self.player.x / TS).floor() as i32;
            for r in t0..=b0 {
                if self.player_solid(lc, r) {
                    self.player.x = (lc + 1) as f32 * TS;
                    self.player.vx = 0.0;
                    if self.paint_at(lc, r) == paint::GREEN
                        && !self.player.on_ground
                        && !self.player.swimming
                    {
                        self.player.stuck = StuckState::WallLeft;
                        self.player.facing = -1.0;
                    }
                    break;
                }
            }
        }

        // Super Taladro: perfora el techo antes de chocar con él
        if self.player.drill_up > 0 {
            self.drill_ceiling(events);
        }

        // R-13: una caída muy fuerte rompe la roca de meteorito
        if self.realm == RealmId::Observatory {
            self.meteor_impact(events);
        }

        // Colisión vertical + pintura + hongos + pisotón
        let prev_bottom = self.player.y + self.player.h;
        let was_ground = self.player.on_ground;
        let fall_speed = self.player.vy;
        self.player.y += self.player.vy;
        self.player.on_ground = false;
        let l0 = ((self.player.x + 2.0) / TS).floor() as i32;
        let r0 = ((self.player.x + self.player.w - 2.0) / TS).floor() as i32;
        if self.grav_inv {
            // R-13: el techo es tu suelo
            self.inverted_collide(events, was_ground, fall_speed);
        } else if self.player.vy >= 0.0 {
            let bc = ((self.player.y + self.player.h) / TS).floor() as i32;
            for c in l0..=r0 {
                let t = self.tile_at(c, bc);
                // R-12: las hojas sólo aguantan al jugador diminuto
                let hit_one_way = (is_one_way(t, self.is_night)
                    || (t == tile::HOJA && self.size_state < 0)
                    || (t == tile::SPIRIT && self.ghost_timer > 0))
                    && !input.down
                    && prev_bottom <= bc as f32 * TS + 6.0;
                if self.player_blocks(t) || hit_one_way {
                    self.player.y = bc as f32 * TS - self.player.h;
                    if self.player.slamming {
                        self.player.vy = 0.0;
                        self.player.on_ground = true;
                        self.execute_slam_impact(events);
                    } else if t == tile::MUSHROOM && !input.down {
                        self.player.vy = -(if input.jump {
                            MUSHROOM_BOUNCE + 1.8
                        } else {
                            MUSHROOM_BOUNCE
                        });
                        self.player.air_jumps = if self.upgrades.double_jump { 1 } else { 0 };
                        let x = c as f32 * TS + 16.0;
                        let y = bc as f32 * TS;
                        self.fx(fxk::BURST, x, y, fxc::PINK, 10);
                        events.extend([RealmEvent::Sfx("bounce"), RealmEvent::Haptic("medium")]);
                    } else if (t == tile::BOUNCE_BYTE || t == tile::PASTE_BOUNCE) && !input.down {
                        // R-27: a bounce byte springs you very high
                        self.player.vy = -(cartridge::BYTE_BOUNCE + if input.jump { cartridge::BYTE_JUMP } else { 0.0 });
                        self.player.jump_rising = false;
                        self.player.air_jumps = if self.upgrades.double_jump { 1 } else { 0 };
                        let x = c as f32 * TS + 16.0;
                        let y = bc as f32 * TS;
                        self.fx(fxk::BURST, x, y, fxc::CYAN, 10);
                        self.fx(fxk::SPARKLE, x, y, fxc::MAGENTA, 6);
                        self.byte_bounces += 1;
                        events.extend([RealmEvent::Sfx("byte_bounce"), RealmEvent::Haptic("medium")]);
                    } else if t == tile::LEAF_PILE && !input.down {
                        // R-20: el montón de hojas del otoño te lanza muy alto
                        self.player.vy = -(LEAF_BOUNCE + if input.jump { LEAF_JUMP } else { 0.0 });
                        self.player.jump_rising = false;
                        self.player.air_jumps = if self.upgrades.double_jump { 1 } else { 0 };
                        let x = c as f32 * TS + 16.0;
                        let y = bc as f32 * TS;
                        self.fx(fxk::DEBRIS, x, y, fxc::ORANGE, 10);
                        self.fx(fxk::DEBRIS, x, y, fxc::GOLD, 6);
                        self.leaf_bounces += 1;
                        events.extend([RealmEvent::Sfx("leaf_bounce"), RealmEvent::Haptic("medium")]);
                    } else if t == tile::PILLOW && !input.down && fall_speed > PILLOW_MIN_FALL {
                        // R-16: la almohada te devuelve la caída y un poco más
                        // (con salto, todavía más alto)
                        let v = (fall_speed + PILLOW_GAIN).min(PILLOW_MAX)
                            + if input.jump { PILLOW_JUMP } else { 0.0 };
                        self.player.vy = -v;
                        self.player.jump_rising = false;
                        self.player.air_jumps = if self.upgrades.double_jump { 1 } else { 0 };
                        let x = c as f32 * TS + 16.0;
                        let y = bc as f32 * TS;
                        self.fx(fxk::DUST, x, y, fxc::WHITE, 8);
                        self.pillow_bounces += 1;
                        events.extend([RealmEvent::Sfx("pillow"), RealmEvent::Haptic("light")]);
                    } else if fair::bounce_of(t) > 0.0 && !input.down {
                        // R-29: taut inflatables (and puffy domes) throw you up
                        self.fair_bounce(events, c, bc, t, input.jump);
                    } else if self.paint_at(c, bc) == paint::BLUE && !input.down {
                        self.player.vy = -BLUE_BOUNCE;
                        let x = c as f32 * TS + 16.0;
                        let y = bc as f32 * TS;
                        self.fx(fxk::BURST, x, y, fxc::PAINT_BLUE, 12);
                        events.extend([RealmEvent::Sfx("spring"), RealmEvent::Haptic("medium")]);
                    } else {
                        self.player.vy = 0.0;
                        self.player.on_ground = true;
                        self.dome_chain = 0;
                        if !was_ground && fall_speed > 6.0 {
                            self.player.land_timer = 8;
                            let (x, y) = (self.pcx(), self.player.y + self.player.h);
                            self.fx(fxk::DUST, x, y, fxc::CREAM, 6);
                            events.push(RealmEvent::Sfx("land"));
                        }
                        if !hit_one_way
                            && t != tile::CRUMBLE
                            && !is_solid(self.tile_at(c, bc - 1))
                            && !is_water(self.tile_at(c, bc - 1))
                            && self.tile_at(c, bc - 1) != tile::QUICKSAND
                            && self.tile_at(c, bc - 1) != tile::REALM_SEA
                            && t != tile::BOULDER
                            && t != tile::LOOSE
                            && t != tile::DUNE
                            && t != tile::DREAM_SOLID
                            && t != tile::WAKE_SOLID
                            && t != tile::CABINET
                            && !cartridge::is_pasted(t)
                            && !fair::is_inflatable(t)
                        {
                            self.player.last_safe_x = self.player.x;
                            self.player.last_safe_y = self.player.y;
                        }
                    }
                    break;
                }
            }
        } else {
            let tcr = (self.player.y / TS).floor() as i32;
            for c in l0..=r0 {
                if self.player_solid(c, tcr) {
                    self.player.y = (tcr + 1) as f32 * TS;
                    self.player.vy = 0.0;
                    if self.player.drill_up > 0 {
                        self.drill_bonk(events);
                    } else if self.paint_at(c, tcr) == paint::GREEN && !self.player.swimming {
                        self.player.stuck = StuckState::Ceiling;
                    } else {
                        events.push(RealmEvent::Sfx("bump"));
                    }
                    break;
                }
            }
        }
        // R-10: pompas en las que te montas o rebotas
        if self.realm == RealmId::Bubble {
            self.pompa_land(events, prev_bottom, input);
        }
        // R-28: you stand (and ride) on your shopping cart
        if self.realm == RealmId::Plaza {
            self.cart_land(prev_bottom, input);
        }
        // R-29: you stand (and ride) on balloon platforms
        if self.realm == RealmId::Fair {
            self.balloon_land(prev_bottom, input);
        }
        // R-40: you stand on the parcels
        if self.realm == RealmId::Post {
            self.parcel_land(prev_bottom, input);
        }
        // 3.50: you stand (and ride) on the moving platforms
        if !self.ferries.is_empty() {
            self.ferry_land(prev_bottom, input);
        }
        // R-30: you stand (and get launched) on the flippers
        if self.realm == RealmId::Flipper {
            self.flipper_land(prev_bottom, input);
        }
        if self.player.on_ground {
            if self.player.hooked {
                self.player.hooked = false;
            }
            if self.combo > 0 && self.combo_timer == 0 {
                self.combo = 0;
            }
            if self.player.stuck != StuckState::None {
                self.player.stuck = StuckState::None;
            }
        }
    }

    fn still_stuck(&self) -> bool {
        let p = &self.player;
        match p.stuck {
            StuckState::None => false,
            StuckState::WallLeft | StuckState::WallRight => {
                let c = if p.stuck == StuckState::WallLeft {
                    ((p.x - 2.0) / TS).floor() as i32
                } else {
                    ((p.x + p.w + 2.0) / TS).floor() as i32
                };
                let t0 = ((p.y + 2.0) / TS).floor() as i32;
                let b0 = ((p.y + p.h - 2.0) / TS).floor() as i32;
                (t0..=b0).any(|r| self.solid_at(c, r) && self.paint_at(c, r) == paint::GREEN)
            }
            StuckState::Ceiling => {
                let r = ((p.y - 2.0) / TS).floor() as i32;
                let l = ((p.x + 2.0) / TS).floor() as i32;
                let rr = ((p.x + p.w - 2.0) / TS).floor() as i32;
                (l..=rr).any(|c| self.solid_at(c, r) && self.paint_at(c, r) == paint::GREEN)
            }
        }
    }

    /// 3.49: you stand at the open portal and ▲ would take you out (the client
    /// shows its sign with this same rule). Climbing, swimming or jumping, ▲
    /// keeps its other meaning.
    pub fn at_portal(&self) -> bool {
        self.portal_open
            && !self.cleared
            && (self.pcx() - self.portal_x).abs() < 36.0
            && (self.player.y + self.player.h - self.portal_y).abs() < 48.0
            && self.player.on_ground
            && !self.player.climbing
            && self.player.death_timer <= 0
            && self.active_brawl.is_none()
            && self.possess_kind == 0
    }

    /// Leaves the realm. The run goes on when you come back, so each exit only
    /// pays what the run's earlier exits didn't: the realm's bonus and its orbs
    /// count once, and its time is the one of the first exit.
    fn enter_portal(&mut self, events: &mut Vec<RealmEvent>) {
        self.cleared = true;
        self.clear_timer = 0;
        if self.exit_paid == 0 {
            self.exit_time = self.frame;
        }
        let bonus = 5000 + self.relics_collected * 1000 + self.secrets_found * 500;
        self.score += (bonus - self.exit_paid).max(0);
        self.exit_paid = self.exit_paid.max(bonus);
        let new_orbs = (self.orbs - self.exit_orbs).max(0);
        self.exit_orbs = self.exit_orbs.max(self.orbs);
        self.fail_trial();
        events.extend([
            RealmEvent::Sfx("stage_clear"),
            RealmEvent::Haptic("success"),
        ]);
        events.push(RealmEvent::Cleared {
            realm_index: self.level_index,
            score: self.score,
            new_orbs,
            relics: self.relics_collected,
            explored_pct: self.explored_pct(),
            time_frames: self.exit_time,
            secrets: self.secrets_found,
            chests: self.chests_opened,
        });
    }

    fn hazards_and_landmarks(&mut self, events: &mut Vec<RealmEvent>) {
        let feet_c = (self.pcx() / TS).floor() as i32;
        let feet_r = ((self.player.y + self.player.h - 2.0) / TS).floor() as i32;
        let center_t = self.tile_at(feet_c, feet_r);
        // R-23: spikes can't hurt a suit of armor
        let iron = self.possess_kind == manor::HOST_ARMOR;
        // R-41: Nub wades through the tar
        let wading = self.nub_on && center_t == tile::REALM_SEA;
        if ((center_t == tile::SPIKES && !iron) || is_hazard_sea(center_t)) && !wading {
            let sx = self.pcx();
            self.pierce_mercy();
            self.hurt_player(events, sx);
            if is_hazard_sea(center_t) && self.player.hp > 0 {
                let (x, y) = (self.pcx(), self.player.y + self.player.h);
                let col = match center_t {
                    tile::CLOUD_SEA => fxc::WHITE,
                    tile::LAVA => fxc::ORANGE,
                    _ => fxc::MAGENTA,
                };
                if center_t == tile::LAVA {
                    self.fx(fxk::BURST, x, y, fxc::RED, 10);
                    self.show_hint(
                        if self.realm == RealmId::Caldera {
                            "Lava burns! Cross it by jumping, or with the jet (X) out of a geyser"
                        } else {
                            "Lava burns! Cross it by jumping, with crates or with the Eruption (Y)"
                        },
                        240,
                    );
                }
                if center_t == tile::STATIC {
                    self.fx(fxk::SPARKLE, x, y, fxc::WHITE, 10);
                    self.show_hint("Static scrambles you! Bridge the pit with pasted data: copy a brick (Y), paste it ahead (X)", 260);
                }
                self.fx(fxk::SPLASH, x, y, col, 14);
                self.player.hooked = false;
                self.fishing = None;
                self.player.x = self.player.last_safe_x;
                self.player.y = self.player.last_safe_y;
                self.player.vx = 0.0;
                self.player.vy = 0.0;
            }
        }
        // Caída fuera del mundo: vuelve al último suelo seguro
        if self.player.y > self.rows as f32 * TS + 64.0 {
            self.player.x = self.player.last_safe_x;
            self.player.y = self.player.last_safe_y;
            self.player.vx = 0.0;
            self.player.vy = 0.0;
        }

        if !self.is_night {
            let mut boost: Option<(f32, f32)> = None;
            for sf in &self.sunflowers {
                if (self.pcx() - sf.x).abs() < 22.0
                    && (self.player.y + self.player.h - sf.y).abs() < 24.0
                    && self.player.vy >= -2.0
                {
                    boost = Some((sf.x, sf.y));
                    break;
                }
            }
            if let Some((sx, sy)) = boost {
                self.player.vy = -SUNFLOWER_BOOST;
                self.player.on_ground = false;
                self.player.slamming = false;
                self.fx(fxk::BURST, sx, sy - 24.0, fxc::YELLOW, 14);
                events.extend([RealmEvent::Sfx("spring"), RealmEvent::Haptic("medium")]);
            }
        }
        self.touch_shrines(events);
    }

    /// Shrines light up, heal and become the place you come back to
    fn touch_shrines(&mut self, events: &mut Vec<RealmEvent>) {
        for idx in 0..self.shrines.len() {
            let sx = self.shrines[idx].x;
            let sy = self.shrines[idx].y;
            if (self.pcx() - sx).abs() < 30.0 && (self.player.y + self.player.h - sy).abs() < 40.0 {
                self.respawn_shrine = idx;
                if self.player.hp < self.player.max_hp && self.frame % 40 == 0 {
                    self.player.hp += 1;
                } else if self.frame % 40 == 0 {
                    self.assist_half = 0;
                }
                if !self.shrines[idx].active {
                    self.shrines[idx].active = true;
                    let name = self.shrines[idx].name;
                    self.show_hint(
                        &format!("Shrine {} activated • open the MAP to travel", name),
                        240,
                    );
                    self.fx(fxk::SPARKLE, sx, sy - 30.0, fxc::YELLOW, 22);
                    self.score += 300;
                    events.extend([RealmEvent::Sfx("checkpoint"), RealmEvent::Haptic("success")]);
                }
            }
        }
    }

    fn explore(&mut self) {
        let ec = (self.pcx() / TS) as isize / EXPLORE_CELL as isize;
        let er = (self.pcy() / TS) as isize / EXPLORE_CELL as isize;
        for dr in -2..=2 {
            for dc in -3..=3 {
                let x = ec + dc;
                let y = er + dr;
                if x >= 0
                    && y >= 0
                    && (x as usize) < self.explored_cols
                    && (y as usize) < self.explored_rows
                {
                    let idx = y as usize * self.explored_cols + x as usize;
                    if self.explored[idx] == 0 {
                        self.explored[idx] = 1;
                        self.dirty_explore.push(idx);
                    }
                }
            }
        }
    }

    fn update_music(&mut self) {
        let want = music_for(self);
        if want == self.music {
            self.music_candidate = want;
            self.music_hold = 0;
            return;
        }
        if want == self.music_candidate {
            self.music_hold += 1;
        } else {
            self.music_candidate = want;
            self.music_hold = 0;
        }
        // Histéresis para no cortar la música al cruzar un borde. The Block
        // Magnet crosses them all the time: the song waits until it settles
        let wait = if self.smash.on { 600 } else { 40 };
        if self.music_hold > wait || want == "boss" || want == "power" || self.music == "power" {
            self.music = want;
            self.music_hold = 0;
        }
    }

    pub fn update_camera(&mut self, view_w: f32, view_h: f32) {
        let look_y = if self.player.vy > 7.0 {
            60.0
        } else if self.grav_inv && self.player.vy < -7.0 {
            -60.0
        } else {
            0.0
        };
        let tx = self.pcx() + self.player.facing * 48.0 - view_w * 0.5;
        // R-13: cayendo hacia arriba, la cámara deja lugar arriba para ver el
        // techo que te espera; ya parado en el techo, te deja más arriba para
        // que veas el suelo de abajo (sin quedar bajo el HUD)
        let frac = if !self.grav_inv {
            0.52
        } else if self.player.on_ground {
            0.4
        } else {
            0.62
        };
        // 3.32: inside a house the room fills the screen
        if let Some((hx, hy)) = self.home_camera(view_w, view_h) {
            // Just walked in: no long glide from the village
            let far = (hx - self.camera_x).abs() > 300.0 || (hy - self.camera_y).abs() > 200.0;
            let k = if far { 1.0 } else { 0.25 };
            self.camera_x += (hx - self.camera_x) * k;
            self.camera_y += (hy - self.camera_y) * k;
            return;
        }
        let mut ty = self.pcy() - view_h * frac + look_y;
        // Pescando: baja la cámara para ver el corcho (sin perder al jugador)
        if let Some(spot) = self.fishing.and_then(|(i, _, _)| self.fishing_spots.get(i)) {
            ty = ty.max(spot.bob_y + 60.0 - view_h).min(self.player.y - 40.0);
        }
        // Jefe que flota sobre ti (Titán, Arlequín): sube la cámara para verlo
        // entero bajo el HUD y su barra de vida, sin perderte
        if let Some(g) = &self.guardian {
            if g.active && !g.defeated && (g.x + g.w * 0.5 - self.pcx()).abs() < view_w * 0.75 {
                let p = &self.player;
                ty = ty.min(g.y - 84.0).max(p.y + p.h + 56.0 - view_h);
            }
        }
        let max_x = (self.cols as f32 * TS - view_w).max(0.0);
        let max_y = (self.play_rows() as f32 * TS - view_h).max(0.0);
        self.camera_x += (tx.clamp(0.0, max_x) - self.camera_x) * 0.14;
        self.camera_y += (ty.clamp(0.0, max_y) - self.camera_y) * 0.14;
    }
}
