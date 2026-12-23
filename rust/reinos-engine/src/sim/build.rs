// ============================================================================
// Construcción: el botón 🧱 coloca un bloque.
//  - En el aire o nadando: bajo tus pies (pilares para salir del agua o salvar
//    una caída).
//  - En el suelo: alarga el piso hacia delante (puentes, hasta 3 casillas).
//    Con ▲: escalón/muro delante, a la altura del cuerpo.
// R-1 coloca tierra (la ganas taladrando), R-2 cajas de madera pintables y
// R-3 imanes de polaridad opuesta (¡pon uno bajo tus pies y pulsa Y!) y R-4
// cajas de madera sobre el mar de nubes.
// ============================================================================

use crate::types::*;

fn free(t: u8) -> bool {
    t == tile::AIR || is_water(t) || is_hazard_sea(t)
}

impl RealmWorld {
    fn block_tile(&self) -> u8 {
        match self.realm {
            RealmId::Roots => tile::DIRT,
            RealmId::Ink
            | RealmId::Storm
            | RealmId::Clock
            | RealmId::Music
            | RealmId::Ice
            | RealmId::Volcano
            | RealmId::Mirror
            | RealmId::Bubble
            | RealmId::Lantern
            | RealmId::Garden
            | RealmId::Observatory
            | RealmId::Workshop
            | RealmId::Dunes
            | RealmId::Dreams
            | RealmId::Fireworks
            | RealmId::Railway
            | RealmId::Tides
            | RealmId::Seasons
            | RealmId::Globe
            | RealmId::Bamboo
            | RealmId::Manor
            | RealmId::Temple
            | RealmId::Reverie
            | RealmId::Halls
            | RealmId::Cartridge
            | RealmId::Plaza
            | RealmId::Fair
            | RealmId::Flipper
            | RealmId::Highlands
            | RealmId::Theater
            | RealmId::Foundry
            | RealmId::Savanna
            | RealmId::Apiary
            | RealmId::Caldera
            | RealmId::Citadel
            | RealmId::Alchemy
            | RealmId::Yarn
            | RealmId::Post
            | RealmId::Fossil => tile::BUILT,
            RealmId::Magnet => {
                if self.player.polarity == 1 {
                    tile::MAGNET_BLUE
                } else {
                    tile::MAGNET_RED
                }
            }
        }
    }

    pub(super) fn try_build(&mut self, events: &mut Vec<RealmEvent>, input: RealmInput) {
        if self.player.blocks <= 0 {
            let how = match self.realm {
                RealmId::Roots => "No blocks • drill dirt with X to gather more",
                _ => "No blocks • look for orange crates or wait: they recharge on their own",
            };
            self.show_hint(how, 160);
            events.push(RealmEvent::Sfx("goal_locked"));
            return;
        }
        let p = self.player.clone();
        let cc = (self.pcx() / TS).floor() as i32;
        let foot_r = ((p.y + p.h + 2.0) / TS).floor() as i32;
        let body_r = ((p.y + p.h - 4.0) / TS).floor() as i32;
        let mut target: Option<(i32, i32)> = None;
        // En el aire: la fila justo debajo de la que ocupan los pies
        let under_r = ((p.y + p.h - 1.0) / TS).floor() as i32 + 1;
        if !p.on_ground && !p.climbing && free(self.tile_at(cc, under_r)) {
            target = Some((cc, under_r));
        }
        if target.is_none() {
            let dir = if p.facing < 0.0 { -1 } else { 1 };
            let fc = ((self.pcx() + p.facing * (p.w * 0.5 + 12.0)) / TS).floor() as i32;
            let mut options: Vec<(i32, i32)> = Vec::with_capacity(4);
            if input.up {
                // ▲: escalón / muro delante
                options.extend([(fc, body_r), (fc, body_r - 1)]);
            } else {
                // Puente: alarga el piso hasta 3 casillas por delante
                for k in 0..3 {
                    let c = fc + dir * k;
                    let t = self.tile_at(c, foot_r);
                    if free(t) {
                        options.push((c, foot_r));
                        break;
                    }
                    if !is_solid(t) && !is_one_way(t, self.is_night) {
                        break;
                    }
                }
            }
            target = options
                .into_iter()
                .find(|&(c, r)| free(self.tile_at(c, r)) && !self.overlaps_player(c, r));
        }
        let Some((c, r)) = target else {
            events.push(RealmEvent::Sfx("bump"));
            return;
        };
        if c <= 0 || r <= 0 || c >= self.cols as i32 - 1 || r >= self.rows as i32 - 1 {
            return;
        }
        // Bajo los pies: si el jugador ya se hundió un poco, lo subimos encima
        if self.overlaps_player(c, r) {
            let top = r as f32 * TS;
            if p.y + p.h - top < 14.0 {
                self.player.y = top - p.h;
                self.player.vy = self.player.vy.min(0.0);
            } else {
                events.push(RealmEvent::Sfx("bump"));
                return;
            }
        }
        // R-27: static scrambles a crate; only pasted data holds over it
        if self.realm == RealmId::Cartridge && self.tile_at(c, r) == tile::STATIC {
            self.show_hint("Static scrambles crates! Paste data over the pit instead: Y copies a brick, X pastes it", 220);
            events.push(RealmEvent::Sfx("bump"));
            return;
        }
        let t = self.block_tile();
        self.set_tile(c, r, t);
        self.set_paint(c, r, paint::NONE);
        self.player.blocks -= 1;
        self.blocks_placed += 1;
        let (x, y) = (c as f32 * TS + 16.0, r as f32 * TS + 16.0);
        let col = match self.realm {
            RealmId::Roots => fxc::DIRT,
            RealmId::Ink
            | RealmId::Storm
            | RealmId::Clock
            | RealmId::Music
            | RealmId::Ice
            | RealmId::Volcano
            | RealmId::Mirror
            | RealmId::Bubble
            | RealmId::Lantern
            | RealmId::Garden
            | RealmId::Observatory
            | RealmId::Workshop
            | RealmId::Dunes
            | RealmId::Dreams
            | RealmId::Fireworks
            | RealmId::Railway
            | RealmId::Tides
            | RealmId::Seasons
            | RealmId::Globe
            | RealmId::Bamboo
            | RealmId::Manor
            | RealmId::Temple
            | RealmId::Reverie
            | RealmId::Halls
            | RealmId::Cartridge
            | RealmId::Plaza
            | RealmId::Fair
            | RealmId::Flipper
            | RealmId::Highlands
            | RealmId::Theater
            | RealmId::Foundry
            | RealmId::Savanna
            | RealmId::Apiary
            | RealmId::Caldera
            | RealmId::Citadel
            | RealmId::Alchemy
            | RealmId::Yarn
            | RealmId::Post
            | RealmId::Fossil => fxc::ORANGE,
            RealmId::Magnet => {
                if t == tile::MAGNET_RED {
                    fxc::RED
                } else {
                    fxc::BLUE
                }
            }
        };
        self.fx(fxk::DUST, x, y, col, 8);
        events.extend([RealmEvent::Sfx("build"), RealmEvent::Haptic("light")]);
        if self.blocks_placed == 1 {
            let tip = match self.realm {
                RealmId::Roots => {
                    "Dirt block! Build stairs and bridges with what you drill"
                }
                RealmId::Ink => {
                    "Crate built! Paint it blue to bounce • B (Dash) or ▼ in the air takes it back"
                }
                RealmId::Magnet => "Magnet built! Stand on it and press Y to shoot off",
                RealmId::Storm => {
                    "Crate over the clouds! Bridges between islands • B (Dash) or ▼ in the air takes it back"
                }
                RealmId::Clock => "Gear crate! Steps and bridges • B (Dash) or ▼ in the air takes it back",
                RealmId::Music => "Music crate! Steps and bridges • B (Dash) or ▼ in the air takes it back",
                RealmId::Ice => "Crate on the ice! Steps and bridges • B (Dash) or ▼ in the air takes it back",
                RealmId::Volcano => {
                    "Basalt crate! Steps and bridges over the forge • B (Dash) or ▼ in the air takes it back"
                }
                RealmId::Mirror => {
                    "Glass crate! Careful: it blocks mirrors if you put it in front • B (Dash) or ▼ in the air takes it back"
                }
                RealmId::Bubble => {
                    "Soap crate! Careful: it stops the bubble vent's bubbles • B (Dash) or ▼ in the air takes it back"
                }
                RealmId::Lantern => {
                    "Wax crate! Steps and bridges in the dark • B (Dash) or ▼ in the air takes it back"
                }
                RealmId::Garden => {
                    "Cardboard crate! A step for any size • B (Dash) or ▼ in the air takes it back"
                }
                RealmId::Observatory => {
                    "Instrument crate! A foothold to recharge gravity • B (Dash) or ▼ in the air takes it back"
                }
                RealmId::Workshop => {
                    "Cardboard crate! The scissors can't cut it • B (Dash) or ▼ in the air takes it back"
                }
                RealmId::Dunes => {
                    "Caravan crate! Sand piles up on top • B (Dash) or ▼ in the air takes it back"
                }
                RealmId::Dreams => {
                    "Toy crate! A step between pillows • B (Dash) or ▼ in the air takes it back"
                }
                RealmId::Fireworks => {
                    "Fireproof crate! Explosions don't break it • B (Dash) or ▼ in the air takes it back"
                }
                RealmId::Railway => {
                    "Cargo crate! It works as a buffer for the mine cart • B (Dash) or ▼ in the air takes it back"
                }
                RealmId::Tides => {
                    "Driftwood crate! It doesn't float away with the tide • B (Dash) or ▼ in the air takes it back"
                }
                RealmId::Seasons => {
                    "Oak crate! It stays put through every season • B (Dash) or ▼ in the air takes it back"
                }
                RealmId::Globe => {
                    "Toy crate! It doesn't slide when the globe tilts • B (Dash) or ▼ in the air takes it back"
                }
                RealmId::Bamboo => {
                    "Tea crate! Bamboo can't grow through it • B (Dash) or ▼ in the air takes it back"
                }
                RealmId::Manor => {
                    "Coffin crate! A ghost drifts right through it • B (Dash) or ▼ in the air takes it back"
                }
                RealmId::Temple => {
                    "Cedar crate! Time can't touch it • B (Dash) or ▼ in the air takes it back"
                }
                RealmId::Reverie => {
                    "Toy-block crate! It's there with your eyes open or closed • B (Dash) or ▼ in the air takes it back"
                }
                RealmId::Halls => {
                    "Cardboard box! It stays put, lights on or off • B (Dash) or ▼ in the air takes it back"
                }
                RealmId::Cartridge => {
                    "Pixel crate! Static scrambles it: only pasted data holds over a static pit • B (Dash) or ▼ in the air takes it back"
                }
                RealmId::Plaza => {
                    "Shipping box! Too light for a cart plate: only a rolling cart presses one • B (Dash) or ▼ in the air takes it back"
                }
                RealmId::Fair => {
                    "Prize crate! It never takes air: pump and valve leave it alone • B (Dash) or ▼ in the air takes it back"
                }
                RealmId::Flipper => {
                    "Coin crate! Steel balls bounce off it like a wall • B (Dash) or ▼ in the air takes it back"
                }
                RealmId::Highlands => {
                    "Hay crate! The wind can't budge it • B (Dash) or ▼ in the air takes it back"
                }
                RealmId::Theater => {
                    "Prop crate! It casts no shadow • B (Dash) or ▼ in the air takes it back"
                }
                RealmId::Foundry => {
                    "Iron crate! A gear arm jams against it • B (Dash) or ▼ in the air takes it back"
                }
                RealmId::Savanna => {
                    "Grass crate! The boomerang bounces off it • B (Dash) or ▼ in the air takes it back"
                }
                RealmId::Apiary => {
                    "Beehive crate! Honey globs bounce right off it • B (Dash) or ▼ in the air takes it back"
                }
                RealmId::Caldera => {
                    "Reef crate! Careful: it caps a geyser if you put it over a vent • B (Dash) or ▼ in the air takes it back"
                }
                RealmId::Citadel => {
                    "Prism crate! Solid under every lens color • B (Dash) or ▼ in the air takes it back"
                }
                RealmId::Alchemy => {
                    "Apothecary crate! Solid stone and wood, immune to flasks • B (Dash) or ▼ in the air takes it back"
                }
                RealmId::Yarn => {
                    "Sewing box! Firm enough to knit from • B (Dash) or ▼ in the air takes it back"
                }
                RealmId::Post => {
                    "Mail crate! Stamps don't stick to it: only parcels travel • B (Dash) or ▼ in the air takes it back"
                }
                RealmId::Fossil => {
                    "Dig crate! It holds even with Pip on top • B (Dash) or ▼ in the air takes it back"
                }
            };
            self.show_hint(tip, 300);
        }
    }

    fn overlaps_player(&self, c: i32, r: i32) -> bool {
        let p = &self.player;
        let (bx, by) = (c as f32 * TS, r as f32 * TS);
        p.x + p.w > bx + 1.0 && p.x < bx + TS - 1.0 && p.y + p.h > by + 1.0 && p.y < by + TS - 1.0
    }
}
