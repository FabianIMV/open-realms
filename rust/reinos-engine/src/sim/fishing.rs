// ============================================================================
// Pesca: junto a un lugar de pesca, X lanza el sedal; cuando aparece "¡PICA!"
// pulsa A (o X) a tiempo. Peces comunes, plateados, dorados... y sorpresas.
// ============================================================================

use crate::types::*;

impl RealmWorld {
    fn near_spot(&self) -> Option<usize> {
        let (px, foot) = (self.pcx(), self.player.y + self.player.h);
        self.fishing_spots
            .iter()
            .position(|s| (px - s.x).abs() < 30.0 && (foot - s.y).abs() < 20.0)
    }

    /// Devuelve true si la pesca consumió la entrada de herramientas de este paso.
    pub(super) fn update_fishing(
        &mut self,
        events: &mut Vec<RealmEvent>,
        input: RealmInput,
        fire_pressed: bool,
        jump_pressed: bool,
    ) -> bool {
        let Some((spot, state, timer)) = self.fishing else {
            if fire_pressed && self.player.on_ground && !self.player.hooked {
                if let Some(spot) = self.near_spot() {
                    let wait = 80 + (self.rand() % 160) as i32;
                    self.fishing = Some((spot, 1, wait));
                    let s = &self.fishing_spots[spot];
                    let (bx, by) = (s.bob_x, s.bob_y);
                    self.player.facing = if bx > self.pcx() { 1.0 } else { -1.0 };
                    self.fx(fxk::SPLASH, bx, by, fxc::SKY, 6);
                    events.extend([RealmEvent::Sfx("cast"), RealmEvent::Haptic("light")]);
                    return true;
                }
            }
            return false;
        };
        // Alejarse cancela la pesca
        if self.near_spot() != Some(spot) || input.left || input.right {
            if state < 3 {
                self.fishing = None;
                return false;
            }
        }
        let reel = jump_pressed || fire_pressed;
        match state {
            1 => {
                if reel {
                    self.fishing = None;
                    let (x, y) = (self.pcx(), self.player.y - 12.0);
                    self.text(x, y, "NOTHING BIT...", fxc::STONE);
                } else if timer <= 1 {
                    self.fishing = Some((spot, 2, 38));
                    let s = &self.fishing_spots[spot];
                    let (bx, by) = (s.bob_x, s.bob_y);
                    self.fx(fxk::SPLASH, bx, by, fxc::WHITE, 10);
                    events.extend([RealmEvent::Sfx("bite"), RealmEvent::Haptic("medium")]);
                } else {
                    self.fishing = Some((spot, 1, timer - 1));
                }
            }
            2 => {
                if reel {
                    self.catch_fish(events, spot);
                } else if timer <= 1 {
                    self.fishing = None;
                    let (x, y) = (self.pcx(), self.player.y - 12.0);
                    self.text(x, y, "IT GOT AWAY!", fxc::RED);
                    events.push(RealmEvent::Sfx("goal_locked"));
                } else {
                    self.fishing = Some((spot, 2, timer - 1));
                }
            }
            _ => {
                if timer <= 1 {
                    self.fishing = None;
                } else {
                    self.fishing = Some((spot, 3, timer - 1));
                }
            }
        }
        true
    }

    fn catch_fish(&mut self, events: &mut Vec<RealmEvent>, spot: usize) {
        let roll = self.rand() % 100;
        let common = match self.realm {
            RealmId::Roots => "A TROUT!",
            RealmId::Ink => "AN INK FISH!",
            RealmId::Magnet => "A LANTERNFISH!",
            RealmId::Storm => "A CLOUD FISH!",
            RealmId::Clock => "A WIND-UP FISH!",
            RealmId::Music => "A SINGING FISH!",
            RealmId::Ice => "AN ICE FISH!",
            RealmId::Volcano => "A LAVA FISH!",
            RealmId::Mirror => "A MIRROR FISH!",
            RealmId::Bubble => "A BUBBLE FISH!",
            RealmId::Lantern => "A FIREFLY FISH!",
            RealmId::Garden => "A GIANT TADPOLE!",
            RealmId::Observatory => "A MOONFISH!",
            RealmId::Workshop => "AN ORIGAMI FISH!",
            RealmId::Dunes => "AN OASIS FISH!",
            RealmId::Dreams => "A MOON-POND FISH!",
            RealmId::Fireworks => "A SPARKLER FISH!",
            RealmId::Railway => "AN ENGINEER FISH!",
            RealmId::Tides => "A MOONFISH!",
            RealmId::Seasons => "A MAPLE TROUT!",
            RealmId::Globe => "A SNOW GLOBE FISH!",
            RealmId::Bamboo => "A JADE KOI!",
            RealmId::Manor => "A GHOST CARP!",
            RealmId::Temple => "AN ANCIENT CARP!",
            RealmId::Reverie => "A BUBBLEGUM GUPPY!",
            RealmId::Halls => "A PALE POOL PERCH!",
            RealmId::Cartridge => "A PALETTE PIKE!",
            RealmId::Plaza => "A WISHING-COIN CARP!",
            RealmId::Fair => "A PRIZE GOLDFISH!",
            RealmId::Flipper => "A CHROME COOLANT CARP!",
            RealmId::Highlands => "A HIGHLAND TROUT!",
            RealmId::Theater => "A FOUNTAIN KOI!",
            RealmId::Foundry => "A COPPER CATFISH!",
            RealmId::Savanna => "A WATERHOLE TILAPIA!",
            RealmId::Apiary => "A NECTAR MINNOW!",
            RealmId::Caldera => "A CORAL PARROTFISH!",
            RealmId::Citadel => "A STAINED-GLASS CARP!",
            RealmId::Alchemy => "A PHOSPHOR GUPPY!",
            RealmId::Yarn => "A WOOLLY PERCH!",
            RealmId::Post => "AN ENVELOPE RAY!",
            RealmId::Fossil => "A COELACANTH!",
        };
        let (label, orbs, color): (&'static str, i32, u8) = if roll < 52 {
            (common, 3, fxc::SKY)
        } else if roll < 72 {
            ("A SILVER FISH!", 10, fxc::ICE)
        } else if roll < 82 {
            ("AN OLD BOOT... ?", 0, fxc::BROWN)
        } else if roll < 91 {
            ("GOLDEN FISH!!", 30, fxc::GOLD)
        } else if roll < 97 {
            ("A BOTTLE WITH A TREASURE MAP", 5, fxc::CREAM)
        } else {
            ("A HEART ON THE HOOK!", 0, fxc::RED)
        };
        match roll {
            82..=90 => self.golden_fish += 1,
            91..=96 => self.upgrades.treasure_map = true,
            97.. => {
                self.player.max_hp = (self.player.max_hp + 1).min(MAX_HP_CAP);
                self.player.hp = self.player.max_hp;
            }
            _ => {}
        }
        if !(72..82).contains(&roll) {
            self.fish_caught += 1;
        }
        self.orbs += orbs;
        self.score += 200 + orbs * 20;
        self.last_catch = label;
        self.fishing = Some((spot, 3, 80));
        let (x, y) = (self.pcx(), self.player.y - 20.0);
        self.text(x, y, label, color);
        self.fx(fxk::SPARKLE, x, y, color, 16);
        let sfx = if (82..91).contains(&roll) {
            "treasure"
        } else {
            "catch"
        };
        events.extend([RealmEvent::Sfx(sfx), RealmEvent::Haptic("success")]);
    }
}
