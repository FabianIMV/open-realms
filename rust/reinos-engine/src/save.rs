// ============================================================================
// Guardado de partida: texto "clave=valor" por línea, compacto y fácil de leer
// en cualquier plataforma. Los mapas se generan de forma determinista, así que
// sólo se guardan las casillas que cambiaron (taladro, bloques, grietas, tinta).
// ============================================================================

use crate::types::*;

const VERSION: u32 = 1;

/// 3.49: number of the current map of each realm. Saves only store what is
/// different from the generated map, by cell, so a save made on an older map
/// can't be laid over a new one: `apply_save` then drops what belongs to the
/// old map and keeps everything you earned. If a realm's map is ever redrawn
/// again, add one to its number here (and look at `pickups_from_old_map`).
/// Missing in the save = 1. The shrines, chests, secrets, goals, ring trials
/// and villagers are saved by index: a new map keeps their number and order.
pub fn layout_of(realm: RealmId) -> u32 {
    match realm {
        RealmId::Savanna | RealmId::Apiary | RealmId::Caldera | RealmId::Citadel | RealmId::Alchemy => 2,
        _ => 1,
    }
}

/// Keys of a save that only make sense on the map they were made on: changed
/// tiles, paint and explored cells, and the mechanisms saved by position
/// (R-9 mirrors, R-26 chalk marks).
const MAP_KEYS: [&str; 5] = ["tiles", "paint", "explored", "espp", "tiza"];

/// The collected-pickups flags of a save made on map 1 of R-34..R-38, moved to
/// today's pickup list. There the quest item came first, then the 5 relics,
/// and the Turbo Drill of the Vein Cave came last. The orbs of the new map are
/// new, so they are all there to be picked up.
fn pickups_from_old_map(old: &str, pickups: &mut [Pickup]) {
    let mut relic = 0;
    for p in pickups.iter_mut() {
        match p.kind {
            PickupKind::QuestItem => p.taken = bit(old, 0),
            PickupKind::Relic => {
                relic += 1;
                p.taken = relic <= 5 && bit(old, relic);
            }
            PickupKind::UpTurboDrill => p.taken = old.trim_end().ends_with('1'),
            _ => {}
        }
    }
}

fn flags<I: Iterator<Item = bool>>(it: I) -> String {
    it.map(|b| if b { '1' } else { '0' }).collect()
}

/// Changed cells as `index:value`, or `index:value*n` for a row of 4 or more
/// alike (3.51: with the Block Magnet they can be thousands)
fn diff(cur: &[u8], base: &[u8]) -> String {
    let mut s = String::new();
    let n = cur.len().min(base.len());
    let mut i = 0;
    while i < n {
        // Most of the map is untouched: skip it four cells at a time
        while i + 4 <= n && word(cur, i) == word(base, i) {
            i += 4;
        }
        if i == n {
            break;
        }
        if cur[i] == base[i] {
            i += 1;
            continue;
        }
        let mut len = 1;
        while i + len < n && cur[i + len] == cur[i] && cur[i + len] != base[i + len] {
            len += 1;
        }
        let (items, each) = if len >= 4 { (1, len) } else { (len, 1) };
        for k in 0..items {
            if !s.is_empty() {
                s.push(',');
            }
            s.push_str(&(i + k).to_string());
            s.push(':');
            s.push_str(&cur[i].to_string());
            if each > 1 {
                s.push('*');
                s.push_str(&each.to_string());
            }
        }
        i += len;
    }
    s
}

fn word(v: &[u8], i: usize) -> u32 {
    u32::from_ne_bytes([v[i], v[i + 1], v[i + 2], v[i + 3]])
}

fn bit(s: &str, i: usize) -> bool {
    s.as_bytes().get(i) == Some(&b'1')
}

fn num<T: std::str::FromStr>(v: Option<&&str>) -> Option<T> {
    v.and_then(|x| x.trim().parse().ok())
}

impl RealmWorld {
    pub fn to_save_string(&self) -> String {
        let p = &self.player;
        let u = &self.upgrades;
        let ups = [
            u.double_jump,
            u.diamond_drill,
            u.paint_orange,
            u.paint_green,
            u.oxygen_tank,
            u.magnet_boots,
            u.treasure_map,
            u.orb_magnet,
            u.dash_turbo,
            u.rapid_ink,
            u.pulse_amp,
            u.long_hook,
            u.double_gust,
            u.vine_burst,
            u.wide_drill,
            u.vein_sense,
            u.turbo_drill,
        ];
        let mut out = String::with_capacity(8192);
        let mut kv = |k: &str, v: String| {
            out.push_str(k);
            out.push('=');
            out.push_str(&v);
            out.push('\n');
        };
        kv("v", VERSION.to_string());
        kv("level", self.level_index.to_string());
        // 3.49: which map of the realm the cells below belong to
        if layout_of(self.realm) != 1 {
            kv("layout", layout_of(self.realm).to_string());
        }
        kv("frame", self.frame.to_string());
        kv("clock", self.clock.to_string());
        kv("orbs", self.orbs.to_string());
        kv("score", self.score.to_string());
        kv("relics", self.relics_collected.to_string());
        kv("secrets", self.secrets_found.to_string());
        kv("chests", self.chests_opened.to_string());
        kv("deaths", self.deaths.to_string());
        kv("respawn", self.respawn_shrine.to_string());
        kv("portal", (self.portal_open as u8).to_string());
        kv("built", self.blocks_placed.to_string());
        kv(
            "player",
            format!(
                "{},{},{},{},{},{},{},{},{},{},{}",
                p.x.round() as i32,
                p.y.round() as i32,
                p.hp,
                p.max_hp,
                p.max_oxygen,
                p.seeds,
                p.max_seeds,
                p.blocks,
                p.max_blocks,
                p.paint_color,
                p.polarity
            ),
        );
        kv("up", flags(ups.into_iter()));
        // Las nubes frágiles caídas reaparecen: se guardan como intactas
        let mut tiles = self.tiles.clone();
        for &(idx, _, phase) in &self.crumbles {
            if phase == 1 && idx < tiles.len() {
                tiles[idx] = tile::CRUMBLE;
            }
        }
        // Los bloques del compás se guardan como al empezar (fase 0)
        for &(idx, red) in &self.beat_cells {
            if idx < tiles.len() {
                tiles[idx] = if red { tile::BEAT_RED } else { tile::BEAT_BLUE_OFF };
            }
        }
        // Las compuertas del tiempo se guardan cerradas
        for g in &self.time_gates {
            for &(c, r) in &g.gates {
                tiles[r as usize * self.cols + c as usize] = tile::GATE;
            }
        }
        // R-14: los pliegues doblados se guardan estirados
        for &(c, r, _) in &self.bent_folds {
            tiles[r as usize * self.cols + c as usize] = tile::FOLD;
        }
        // R-1 has none of the tiles below, and the Block Magnet can leave its map
        // full of holes: going over all of it five times made the game stutter
        let scan = if self.realm == RealmId::Roots { 0 } else { tiles.len() };
        // R-24: fossils turn back into scarabs on load: their stone isn't saved
        // R-25: the dream and waking layers are saved with your eyes open
        for t in tiles[..scan].iter_mut() {
            if *t == tile::FOSSIL {
                *t = tile::AIR;
            } else if *t == tile::DREAM_SOLID {
                *t = tile::DREAM_FAINT;
            } else if *t == tile::WAKE_FAINT {
                *t = tile::WAKE_SOLID;
            }
        }
        // R-16: los bichos dormidos se despiertan al cargar: su nube no se guarda
        for s in &self.sleepers {
            if s.c >= 0 {
                let idx = s.r as usize * self.cols + s.c as usize;
                if idx < tiles.len() && tiles[idx] == tile::DOZE {
                    tiles[idx] = tile::AIR;
                }
            }
        }
        // R-17: las mechas encendidas o consumidas se guardan enteras y las
        // brasas de la palmera, apagadas
        for (i, t) in tiles[..scan].iter_mut().enumerate() {
            if *t == tile::FUSE_LIT {
                *t = tile::FUSE;
            } else if *t == tile::EMBER {
                *t = self.pristine_tiles.get(i).copied().unwrap_or(tile::AIR);
            }
        }
        // R-18: los rieles tendidos se recogen y las agujas vuelven a como
        // estaban
        for (i, t) in tiles[..scan].iter_mut().enumerate() {
            if *t == tile::LAID_RAIL {
                *t = tile::AIR;
            } else if *t == tile::SWITCH_UP || *t == tile::SWITCH {
                *t = self.pristine_tiles.get(i).copied().unwrap_or(*t);
            }
        }
        // R-19: el agua, las balsas y las almejas se guardan como al crear el
        // mapa (marea media); al cargar se pone la marea guardada
        for &i in &self.tide_cells {
            let i = i as usize;
            if i < tiles.len() {
                tiles[i] = self.pristine_tiles.get(i).copied().unwrap_or(tiles[i]);
            }
        }
        for &(c, r) in &self.clams {
            let i = r as usize * self.cols + c as usize;
            if i < tiles.len() {
                tiles[i] = self.pristine_tiles.get(i).copied().unwrap_or(tiles[i]);
            }
        }
        // R-20: las casillas de la estación se guardan como al crear el mapa
        // (primavera); al cargar se pone la estación guardada
        for &(i, _) in &self.season_cells {
            let i = i as usize;
            if i < tiles.len() {
                tiles[i] = self.pristine_tiles.get(i).copied().unwrap_or(tiles[i]);
            }
        }
        // R-32: shadows aren't saved (the lamp is: they're cast again on load)
        if self.realm == RealmId::Theater {
            for t in tiles.iter_mut() {
                match *t {
                    tile::SHADOW | tile::SHADOW_FILL => *t = tile::AIR,
                    tile::SCREEN_DARK => *t = tile::SCREEN,
                    _ => {}
                }
            }
        }
        // R-33: the gear arms are saved as they were built (the rotors'
        // directions are saved apart and the arms laid again on load)
        if self.realm == RealmId::Foundry {
            for (i, t) in tiles.iter_mut().enumerate() {
                let p = self.pristine_tiles.get(i).copied().unwrap_or(*t);
                if *t == tile::ARM || p == tile::ARM {
                    *t = p;
                }
            }
        }
        // R-34: the ropes over the Rhino's plain grow back: they're saved whole
        if self.realm == RealmId::Savanna {
            for l in &self.links {
                if l.kind != crate::sim::savanna::LINK_LOG {
                    continue;
                }
                let mut r = l.r;
                while r >= 0 && self.pristine_tiles.get(r as usize * self.cols + l.c as usize) == Some(&tile::ROPE) {
                    let i = r as usize * self.cols + l.c as usize;
                    tiles[i] = tile::ROPE;
                    r -= 1;
                }
                let mut r = l.r + 1;
                while (r as usize) < self.rows && self.pristine_tiles.get(r as usize * self.cols + l.c as usize) == Some(&tile::ROPE) {
                    let i = r as usize * self.cols + l.c as usize;
                    tiles[i] = tile::ROPE;
                    r += 1;
                }
            }
        }
        // R-35..R-37: calmed swarms, active geyser plumes and stained glass
        // polarity are transient (restored cleanly from realm state on load)
        for (i, t) in tiles[..scan].iter_mut().enumerate() {
            if let Some(&p) = self.pristine_tiles.get(i) {
                if *t == tile::SWARM_CALM {
                    *t = tile::SWARM;
                } else if *t == tile::GEYSER_PLUME || (*t == tile::BRITTLE_CORAL && p == tile::AIR) {
                    // (and the coral the Nautilus clogs its vents with)
                    *t = tile::AIR;
                } else if matches!(
                    p,
                    tile::RUBY_ON
                        | tile::RUBY_OFF
                        | tile::EMERALD_ON
                        | tile::EMERALD_OFF
                        | tile::SAPPHIRE_ON
                        | tile::SAPPHIRE_OFF
                ) {
                    *t = p;
                }
            }
        }
        // R-29: the air in the inflatables isn't saved
        for (i, t) in tiles[..scan].iter_mut().enumerate() {
            if let Some(&p) = self.pristine_tiles.get(i) {
                if crate::sim::fair::is_inflatable(p) {
                    *t = p;
                }
            }
        }
        // R-27: pasted blocks are only a copy: they aren't saved
        for &(c, r, _, under) in &self.pasted {
            let i = r as usize * self.cols + c as usize;
            if c >= 0 && r >= 0 && i < tiles.len() && crate::sim::cartridge::is_pasted(tiles[i]) {
                tiles[i] = under;
            }
        }
        // R-39: knitted bridges and scarves unravel: they aren't saved
        for &(c, r, under) in &self.knit {
            tiles[r as usize * self.cols + c as usize] = under;
        }
        for &(c, r) in &self.scarf {
            tiles[r as usize * self.cols + c as usize] = tile::AIR;
        }
        for &(c, r, _) in &self.fuse_burnt {
            let i = r as usize * self.cols + c as usize;
            if i < tiles.len() && tiles[i] == tile::AIR {
                tiles[i] = tile::FUSE;
            }
        }
        kv("tiles", diff(&tiles, &self.pristine_tiles));
        kv("paint", diff(&self.paint, &self.pristine_paint));
        kv("explored", flags(self.explored.iter().map(|&e| e > 0)));
        kv(
            "pk",
            flags(self.pickups.iter().map(|p| p.taken && p.respawn == 0)),
        );
        kv("frag", flags(self.fragments.iter().map(|f| f.taken)));
        kv("beac", flags(self.beacons.iter().map(|b| b.lit)));
        kv("rods", flags(self.rods.iter().map(|r| r.charged)));
        kv(
            "fun",
            format!(
                "{},{},{},{}",
                self.fish_caught, self.golden_fish, self.stars_caught, self.hooks_used
            ),
        );
        kv(
            "time",
            format!(
                "{},{},{}",
                self.freezes_used, self.echoes_used, self.echo_opens
            ),
        );
        kv(
            "song",
            format!("{},{}", self.piano_notes, self.metro_used),
        );
        kv("ice", format!("{},{}", self.frozen_made, self.flames_used));
        kv("lava", format!("{},{}", self.eruptions, self.knockdowns));
        // R-9 (3.12): espejos abiertos, viajes y luz devuelta
        kv("esp", format!("{},{},{}", self.mirrors_made, self.warps, self.reflects));
        let port = |m: Option<MirrorPortal>| match m {
            Some(m) => format!("{},{},{},{}", m.c, m.r, m.nx, m.ny),
            None => "-".to_string(),
        };
        kv("espp", format!("{};{}", port(self.mirrors[0]), port(self.mirrors[1])));
        // R-10 (3.13): pompas, atrapados, reventadas, viajes y burbujas
        kv(
            "pom",
            format!(
                "{},{},{},{},{}",
                self.pompas_blown, self.traps, self.pops, self.rides, self.floats
            ),
        );
        // R-11 (3.14): faroles lanzados, destellos, sombríos y faroles apagados
        kv(
            "far",
            format!(
                "{},{},{},{}",
                self.faroles_thrown, self.flashes, self.shades_lit, self.faroles_lost
            ),
        );
        // R-12 (3.15): veces encogido y gigante, galletas rotas y aplastados
        kv(
            "jar",
            format!(
                "{},{},{},{}",
                self.shrinks, self.grows, self.cookies_broken, self.giant_crushes
            ),
        );
        // R-13 (3.17): giros de gravedad, estrellas, enemigos volteados y meteoritos
        kv(
            "obs",
            format!(
                "{},{},{},{}",
                self.grav_flips, self.stars_thrown, self.enemies_flipped, self.meteors_broken
            ),
        );
        // R-14 (3.18): hojas que llevas, recortadas, pegadas, origamis
        // recortados y choques de la Grulla Monarca
        kv(
            "tal",
            format!(
                "{},{},{},{},{}",
                self.paper_carry, self.papers_cut, self.papers_pasted, self.origami_cut, self.monarch_crashes
            ),
        );
        // R-15 (3.20): arena que llevas, cavada, vertida, enemigos enterrados
        // y atascos del Escorpión del Reloj
        kv(
            "dun",
            format!(
                "{},{},{},{},{}",
                self.sand_carry, self.sand_dug, self.sand_poured, self.sand_buried, self.scorpion_stucks
            ),
        );
        // R-16 (3.21): bichos dormidos, espinas vueltas flores, despegues,
        // sustos al Insomne y rebotes en almohadas
        kv(
            "sue",
            format!(
                "{},{},{},{},{}",
                self.dream_sleeps, self.dream_flowers, self.dream_launches, self.insomniac_scares, self.pillow_bounces
            ),
        );
        // R-17 (3.22): mechas encendidas, cajas de pólvora, vuelos en el
        // mortero, cohetes y derribos del Fénix
        kv(
            "fer",
            format!(
                "{},{},{},{},{}",
                self.fuses_lit, self.powder_blown, self.mortar_launches, self.rockets_fired, self.phoenix_falls
            ),
        );
        // R-18 (3.23): viajes en vagoneta, rieles tendidos, saltos de aguja,
        // carbón roto, bichos arrollados y descarrilamientos del Expreso
        kv(
            "rwy",
            format!(
                "{},{},{},{},{},{}",
                self.cart_rides, self.rails_laid, self.switch_jumps, self.coal_smashed, self.cart_rams, self.express_derails
            ),
        );
        // R-19 (3.26): marea, cambios de marea, filas en balsa, almejas cruzadas
        // y veces que el Rey Campana quedó varado
        if self.realm == RealmId::Tides {
            kv(
                "tid",
                format!(
                    "{},{},{},{},{}",
                    self.tide_level, self.tide_shifts, self.raft_lifts, self.clam_swims, self.king_strands
                ),
            );
        }
        // R-20 (3.27): estación, cambios de estación, rebotes en hojas, pasos
        // sobre el hielo y resbalones del Ciervo
        if self.realm == RealmId::Seasons {
            kv(
                "est",
                format!(
                    "{},{},{},{},{}",
                    self.season, self.season_shifts, self.leaf_bounces, self.ice_steps, self.stag_slips
                ),
            );
        }
        // R-21 (3.28): tilt of the globe, tilts, cells slid by gifts, critters
        // squashed and times the Golem was knocked down. Where the gifts are is
        // already in the tile changes.
        if self.realm == RealmId::Globe {
            kv(
                "globo",
                format!(
                    "{},{},{},{},{}",
                    self.tilt, self.tilt_shifts, self.gift_slides, self.gift_crushes, self.golem_knocks
                ),
            );
        }
        // R-22 (3.29): times you watered, stalks felled, rows ridden up and
        // times the Mantis was flipped. The stalks and bridges themselves are
        // already in the tile changes.
        if self.realm == RealmId::Bamboo {
            kv(
                "bambu",
                format!(
                    "{},{},{},{}",
                    self.bamboo_waters, self.bamboo_cuts, self.bamboo_rides, self.mantis_flips
                ),
            );
        }
        // R-23 (3.30): times you turned into a ghost, critters possessed,
        // heavy plates pressed, specters spooked away and times the Duke was
        // spooked. The plates and gates themselves are in the tile changes.
        if self.realm == RealmId::Manor {
            kv(
                "mansion",
                format!(
                    "{},{},{},{},{}",
                    self.ghost_shifts, self.possessions, self.plates_pressed, self.specters_spooked, self.duke_spooks
                ),
            );
        }
        // R-24 (3.31): things rewound and aged, ancient trees grown, critters
        // rewound or aged and times the Sphinx crashed into its pit. The
        // walls, bridges and trees themselves are in the tile changes.
        if self.realm == RealmId::Temple {
            kv(
                "templo",
                format!(
                    "{},{},{},{},{}",
                    self.time_rewinds, self.time_ages, self.ancient_trees, self.critters_aged, self.sphinx_falls
                ),
            );
        }
        // R-25 and R-26 (3.54): oddities found, wrong doors, slips and deep
        // dreams. The deep dream and the Tenant aren't saved: you wake up.
        if self.is_odd() && self.odd_seen | (self.wrong_doors + self.slips + self.deep_dreams) as u32 != 0 {
            kv("raro", format!("{},{},{},{}", self.odd_seen, self.wrong_doors, self.slips, self.deep_dreams));
        }
        // R-25 (3.34): blinks, trips through the memory door, dream critters
        // beaten and times the Dreaming Set was dropped on. Your eyes and the
        // door aren't saved: you always load awake, with no door planted.
        if self.realm == RealmId::Reverie {
            kv(
                "ensueno",
                format!("{},{},{},{}", self.blinks, self.door_trips, self.dream_critters, self.set_drops),
            );
        }
        // R-26 (3.35): switches flipped, chalk drawn, seams opened, times Old
        // Flicker fell and whether the Looping Hallway was broken, plus the
        // chalk marks. The lights aren't saved: you always load with them on.
        if self.realm == RealmId::Halls {
            kv(
                "zumbido",
                format!(
                    "{},{},{},{},{}",
                    self.switches_flipped, self.chalk_drawn, self.seams_opened, self.flicker_falls, self.loop_broken as i32
                ),
            );
            let marks: Vec<String> = self.chalk_marks.iter().map(|(c, r, d)| format!("{},{},{}", c, r, d)).collect();
            kv("tiza", marks.join(";"));
        }
        // R-27 (3.36): blocks copied and pasted, heavy-byte crushes, shards
        // restored, flawless wins, bounce-byte springs and the hidden debug
        // menu, plus what's on the clipboard (a shard isn't saved). The
        // pasted blocks aren't saved either: they're only copies.
        if self.realm == RealmId::Cartridge {
            kv(
                "cartucho",
                format!(
                    "{},{},{},{},{},{},{}",
                    self.blocks_copied,
                    self.blocks_pasted,
                    self.heavy_crushes,
                    self.shards_restored,
                    self.sprite_flawless,
                    self.byte_bounces,
                    self.debug_menu_found as i32
                ),
            );
            let clip = if self.clipboard <= 3 { self.clipboard } else { 0 };
            kv("portapapeles", clip.to_string());
        }
        // R-28 (3.37): flips, critters bowled over by the cart, carts dropped,
        // splashes of the Marble Bust, wins without touching the court floor
        // and the hidden store. The escalators and the cart aren't saved:
        // you always load with them running their own way and no cart out.
        if self.realm == RealmId::Plaza {
            kv(
                "plaza",
                format!(
                    "{},{},{},{},{},{}",
                    self.plaza_flips,
                    self.cart_knocks,
                    self.cart_drops,
                    self.bust_splashes,
                    self.bust_skyhigh,
                    self.hidden_store_found as i32
                ),
            );
        }
        // R-29 (3.38): pumps, valves, hounds popped for good, the best run of
        // taut-dome bounces, seams burst on Grand Puff and the hidden prize
        // booth. The air in the inflatables and balloons isn't saved: you
        // always load with everything as it was built.
        if self.realm == RealmId::Fair {
            kv(
                "feria",
                format!(
                    "{},{},{},{},{},{}",
                    self.fair_pumps,
                    self.fair_valves,
                    self.hound_pops,
                    self.dome_chain_best,
                    self.puff_bursts,
                    self.prize_booth_found as i32
                ),
            );
        }
        // R-30 (3.39): flips, bumper pops, drop targets knocked down, the best
        // rise from one flipper launch, jackpots on the Warden and the hidden
        // bonus lane. Flippers, balls and plungers aren't saved; the opened
        // gates and knocked-down targets are in the tiles.
        if self.realm == RealmId::Flipper {
            kv(
                "flipper",
                format!(
                    "{},{},{},{},{},{}",
                    self.flips,
                    self.bumper_pops,
                    self.targets_dropped,
                    self.flip_best_rise,
                    self.jackpots,
                    self.bonus_lane_found as i32
                ),
            );
        }
        // R-31 (3.40): the wind, times it was turned, glider opens, updrafts
        // ridden, rams stopped by a headwind and times the Kite was grounded.
        // The sail-bridges follow the wind when the game loads.
        // 3.41 Wonders: seen, shower orbs caught and Wishing Stars caught
        if self.wonders_seen > 0 {
            kv("maravillas", format!("{},{},{}", self.wonders_seen, self.shower_orbs, self.wish_stars));
        }
        if self.realm == RealmId::Highlands {
            kv(
                "altos",
                format!(
                    "{},{},{},{},{},{}",
                    self.wind, self.wind_turns, self.glider_opens, self.updraft_rides, self.ram_stops, self.kite_drops
                ),
            );
        }
        // R-32 (3.42): the lamp, lamps switched and times the Marionette's
        // strings went slack. The shadows are cast again when the game loads.
        if self.realm == RealmId::Theater {
            kv("teatro", format!("{},{},{}", self.lamp, self.lamp_turns, self.puppet_slumps));
        }
        // R-33 (3.43): the rotors' directions (one digit each), gear turns,
        // jams and bonks on the Colossus
        if self.realm == RealmId::Foundry {
            let dirs: String = self.rotors.iter().map(|r| char::from(b'0' + r.dir % 4)).collect();
            kv(
                "fundicion",
                format!("{},{},{},{}", dirs, self.rotor_turns, self.rotor_jams, self.colossus_bonks),
            );
        }
        // R-34 (3.44): throws, totems lit, ropes cut, logs on the Rhino and
        // orbs fetched (the totems, gates and bridges are saved as tiles)
        if self.realm == RealmId::Savanna {
            kv(
                "sabana",
                format!(
                    "{},{},{},{},{}",
                    self.boomerang_throws, self.totems_lit, self.ropes_cut, self.rhino_drops, self.boomerang_orbs
                ),
            );
        }
        // R-35 Honeycomb Apiary (3.45)
        if self.realm == RealmId::Apiary {
            kv(
                "colmena",
                format!(
                    "{},{},{},{}",
                    self.apiary_shots, self.apiary_puffs, self.apiary_valves, self.hornet_drops
                ),
            );
        }
        // R-36 Coral Caldera (3.46)
        if self.realm == RealmId::Caldera {
            kv(
                "caldera",
                format!(
                    "{},{},{},{},{}",
                    self.pressure as i32,
                    self.caldera_jets,
                    self.caldera_valves,
                    self.corals_broken,
                    self.nautilus_flips
                ),
            );
        }
        // R-37 Prism Citadel (3.47)
        if self.realm == RealmId::Citadel {
            kv(
                "ciudadela",
                format!(
                    "{},{},{},{},{}",
                    self.lens, self.lens_shifts, self.prism_shots, self.prisms_lit, self.gargoyle_drops
                ),
            );
        }
        // R-38 Alchemist's Cellar (3.48)
        if self.realm == RealmId::Alchemy {
            kv(
                "alquimia",
                format!(
                    "{},{},{},{},{}",
                    self.flasks_thrown, self.acid_cured, self.cauldrons_lit, self.fizz_boosts, self.alembic_drops
                ),
            );
        }
        // R-39 Yarnwick (3.53)
        if self.realm == RealmId::Yarn {
            kv(
                "ovillo",
                [self.stitches, self.scarves, self.unravels, self.knobs_pulled, self.tangle_falls]
                    .map(|n| n.to_string())
                    .join(","),
            );
        }
        // R-40 Postmark Station (3.53)
        if self.realm == RealmId::Post {
            kv(
                "correo",
                [self.stamps_thrown, self.swaps, self.scales_tipped, self.franker_jams]
                    .map(|n| n.to_string())
                    .join(","),
            );
        }
        // R-41 Fossil Hollow (3.53)
        if self.realm == RealmId::Fossil {
            kv(
                "fosil",
                [self.nub_rides, self.nub_leaps, self.boulders_smashed, self.chimes_rung, self.bone_falls]
                    .map(|n| n.to_string())
                    .join(","),
            );
        }
        kv(
            "vetas",
            format!(
                "{},{},{}",
                self.veins_broken, self.gems_broken, self.vein_hinted as i32
            ),
        );
        kv("pow", format!("{},{},{}", self.star_kills, self.golden_kills, self.drill_breaks));
        kv("brw", flags(self.brawls.iter().map(|b| b.wins > 0)));
        kv("brn", format!("{}", self.brawl_wins));
        kv("bell", flags(self.bells.iter().map(|b| b.rung)));
        kv("shr", flags(self.shrines.iter().map(|s| s.active)));
        kv("chs", flags(self.chests.iter().map(|c| c.opened)));
        kv("sec", flags(self.secrets.iter().map(|s| s.found)));
        kv(
            "trd",
            flags(self.trials.iter().map(|t| t.state == TrialState::Done)),
        );
        kv(
            "lines",
            self.npcs
                .iter()
                .map(|n| n.line.to_string())
                .collect::<Vec<_>>()
                .join(","),
        );
        kv(
            "sold",
            self.npcs
                .iter()
                .map(|n| flags(n.shop.iter().map(|s| s.sold)))
                .collect::<Vec<_>>()
                .join(","),
        );
        if let Some(q) = &self.quest {
            kv("quest", format!("{},{}", q.state, q.found as u8));
        }
        if let Some(g) = &self.guardian {
            // 3.16: a media revancha se guarda vencido (al cargar, el gong espera)
            let (defeated, active) = if self.fury { (true, false) } else { (g.defeated, g.active) };
            kv("guardian", format!("{},{}", defeated as u8, active as u8));
        }
        if self.fury_wins > 0 {
            kv("fury", format!("{},{}", self.fury_wins, self.fury_best));
        }
        // 3.49 (optional): what this run already paid through the portal
        if self.exit_paid > 0 {
            kv("exit", format!("{},{},{}", self.exit_paid, self.exit_orbs, self.exit_time));
        }
        // 3.32/3.33: what's in the realm's houses (optional keys)
        if self.home.enabled {
            out.push_str(&self.home.to_text());
        }
        out
    }

    /// Aplica un guardado sobre un mundo recién generado. Devuelve false si no corresponde.
    pub fn apply_save(&mut self, text: &str) -> bool {
        let mut map: std::collections::HashMap<&str, &str> = std::collections::HashMap::new();
        for line in text.lines() {
            if let Some((k, v)) = line.split_once('=') {
                map.insert(k.trim(), v);
            }
        }
        // 3.32: only the houses' layout and the progress that unlocks
        // furniture (the client keeps them, so clearing a realm never loses
        // them; 3.33: keys of other realms' houses are ignored)
        if map.contains_key("homeonly") {
            if !self.home.enabled {
                return false;
            }
            self.home.apply(&map);
            return true;
        }
        if num::<u32>(map.get("v")) != Some(VERSION)
            || num::<usize>(map.get("level")) != Some(self.level_index)
        {
            return false;
        }
        // 3.49: a save made on an older map of this realm. What belongs to the
        // old map goes (you wake up at the first shrine, on the new one, with
        // its gates closed again: the tools that open them are always yours);
        // orbs, relics, chests, upgrades, shrines, the quest, the guardian,
        // the houses and the counters stay.
        let old_map = num::<u32>(map.get("layout")).unwrap_or(1) != layout_of(self.realm);
        if old_map {
            for k in MAP_KEYS {
                map.remove(k);
            }
            map.remove("respawn");
        }
        self.frame = num(map.get("frame")).unwrap_or(self.frame);
        self.clock = num(map.get("clock")).unwrap_or(self.clock);
        self.orbs = num(map.get("orbs")).unwrap_or(0);
        self.score = num(map.get("score")).unwrap_or(0);
        self.relics_collected = num(map.get("relics")).unwrap_or(0);
        self.secrets_found = num(map.get("secrets")).unwrap_or(0);
        self.chests_opened = num(map.get("chests")).unwrap_or(0);
        self.deaths = num(map.get("deaths")).unwrap_or(0);
        self.blocks_placed = num(map.get("built")).unwrap_or(0);
        self.portal_open = map.get("portal") == Some(&"1");
        // 3.16 (opcional): revanchas ganadas y mejor tiempo; a media revancha
        // se guardó con el portal cerrado
        if let Some(v) = map.get("fury") {
            let mut parts = v.split(',');
            self.fury_wins = parts.next().and_then(|x| x.parse().ok()).unwrap_or(0).max(0);
            self.fury_best = parts.next().and_then(|x| x.parse().ok()).unwrap_or(0).max(0);
        }
        // 3.49 (optional): bonus and orbs already paid, time of the first exit
        if let Some(v) = map.get("exit") {
            let f: Vec<u64> = v.split(',').filter_map(|x| x.parse().ok()).collect();
            if f.len() == 3 {
                self.exit_paid = i32::try_from(f[0]).unwrap_or(i32::MAX);
                self.exit_orbs = i32::try_from(f[1]).unwrap_or(i32::MAX);
                self.exit_time = f[2];
            }
        }
        let rs: usize = num(map.get("respawn")).unwrap_or(0);
        if rs < self.shrines.len() {
            self.respawn_shrine = rs;
        }

        // Casillas y pintura cambiadas
        for (key, is_tiles) in [("tiles", true), ("paint", false)] {
            if let Some(v) = map.get(key) {
                for pair in v.split(',').filter(|x| !x.is_empty()) {
                    let Some((i, t)) = pair.split_once(':') else {
                        continue;
                    };
                    let (t, n) = t.split_once('*').unwrap_or((t, "1"));
                    let (Ok(i), Ok(t), Ok(n)) = (i.parse::<usize>(), t.parse::<u8>(), n.parse::<usize>()) else {
                        continue;
                    };
                    let (cells, valid) = if is_tiles {
                        (&mut self.tiles, t < tile::COUNT)
                    } else {
                        (&mut self.paint, t <= paint::GREEN)
                    };
                    if valid {
                        for x in cells.iter_mut().skip(i).take(n) {
                            *x = t;
                        }
                    }
                }
            }
        }
        if let Some(v) = map.get("explored") {
            for (i, e) in self.explored.iter_mut().enumerate() {
                *e = bit(v, i) as u8;
            }
        }
        if old_map {
            if let Some(v) = map.remove("pk") {
                pickups_from_old_map(v, &mut self.pickups);
            }
        }
        if let Some(v) = map.get("pk") {
            for (i, p) in self.pickups.iter_mut().enumerate() {
                if p.respawn == 0 {
                    p.taken = bit(v, i);
                }
            }
        }
        if let Some(v) = map.get("frag") {
            for (i, f) in self.fragments.iter_mut().enumerate() {
                f.taken = bit(v, i);
            }
        }
        if let Some(v) = map.get("beac") {
            for (i, b) in self.beacons.iter_mut().enumerate() {
                b.lit = bit(v, i);
            }
        }
        if let Some(v) = map.get("rods") {
            for (i, r) in self.rods.iter_mut().enumerate() {
                r.charged = bit(v, i);
            }
        }
        if let Some(v) = map.get("fun") {
            let f: Vec<i32> = v.split(',').filter_map(|x| x.parse().ok()).collect();
            if f.len() == 4 {
                self.fish_caught = f[0].max(0);
                self.golden_fish = f[1].max(0);
                self.stars_caught = f[2].max(0);
                self.hooks_used = f[3].max(0);
            }
        }
        if let Some(v) = map.get("time") {
            let f: Vec<i32> = v.split(',').filter_map(|x| x.parse().ok()).collect();
            if f.len() == 3 {
                self.freezes_used = f[0].max(0);
                self.echoes_used = f[1].max(0);
                self.echo_opens = f[2].max(0);
            }
        }
        if let Some(v) = map.get("song") {
            let f: Vec<i32> = v.split(',').filter_map(|x| x.parse().ok()).collect();
            if f.len() == 2 {
                self.piano_notes = f[0].max(0);
                self.metro_used = f[1].max(0);
            }
        }
        if let Some(v) = map.get("ice") {
            let f: Vec<i32> = v.split(',').filter_map(|x| x.parse().ok()).collect();
            if f.len() == 2 {
                self.frozen_made = f[0].max(0);
                self.flames_used = f[1].max(0);
            }
        }
        if let Some(v) = map.get("pow") {
            let f: Vec<i32> = v.split(',').filter_map(|x| x.parse().ok()).collect();
            if f.len() >= 2 {
                self.star_kills = f[0].max(0);
                self.golden_kills = f[1].max(0);
                // 3.8: bloques rotos con el Super Taladro (partidas viejas no lo traen)
                self.drill_breaks = f.get(2).copied().unwrap_or(0).max(0);
                self.drill_hinted = self.drill_breaks > 0;
            }
        }
        if let Some(v) = map.get("brw") {
            for (i, b) in self.brawls.iter_mut().enumerate() {
                if bit(v, i) {
                    b.wins = b.wins.max(1);
                }
            }
        }
        if let Some(v) = map.get("brn") {
            self.brawl_wins = v.parse::<i32>().unwrap_or(0).max(0);
        }
        if let Some(v) = map.get("lava") {
            let f: Vec<i32> = v.split(',').filter_map(|x| x.parse().ok()).collect();
            if f.len() == 2 {
                self.eruptions = f[0].max(0);
                self.knockdowns = f[1].max(0);
            }
        }
        // Espejos (3.12): opcional, las partidas viejas no lo traen
        if let Some(v) = map.get("esp") {
            let f: Vec<i32> = v.split(',').filter_map(|x| x.parse().ok()).collect();
            if f.len() == 3 {
                self.mirrors_made = f[0].max(0);
                self.warps = f[1].max(0);
                self.reflects = f[2].max(0);
            }
        }
        if let Some(v) = map.get("espp") {
            for (i, part) in v.split(';').take(2).enumerate() {
                let f: Vec<i32> = part.split(',').filter_map(|x| x.parse().ok()).collect();
                if f.len() != 4 || (f[2].abs() + f[3].abs()) != 1 {
                    continue;
                }
                let m = MirrorPortal {
                    c: f[0],
                    r: f[1],
                    nx: f[2] as i8,
                    ny: f[3] as i8,
                };
                // Sólo si sigue habiendo un espejo con su lado libre
                if self.tile_at(m.c, m.r) == tile::MIRROR
                    && !self.solid_at(m.c + m.nx as i32, m.r + m.ny as i32)
                {
                    self.mirrors[i] = Some(m);
                }
            }
        }
        // Pompas (3.13): opcional, las partidas viejas no lo traen
        if let Some(v) = map.get("pom") {
            let f: Vec<i32> = v.split(',').filter_map(|x| x.parse().ok()).collect();
            if f.len() == 5 {
                self.pompas_blown = f[0].max(0);
                self.traps = f[1].max(0);
                self.pops = f[2].max(0);
                self.rides = f[3].max(0);
                self.floats = f[4].max(0);
            }
        }
        // Faroles (3.14): opcional, las partidas viejas no lo traen
        if let Some(v) = map.get("far") {
            let f: Vec<i32> = v.split(',').filter_map(|x| x.parse().ok()).collect();
            if f.len() == 4 {
                self.faroles_thrown = f[0].max(0);
                self.flashes = f[1].max(0);
                self.shades_lit = f[2].max(0);
                self.faroles_lost = f[3].max(0);
            }
        }
        // Jardín (3.15): opcional, las partidas viejas no lo traen
        if let Some(v) = map.get("jar") {
            let f: Vec<i32> = v.split(',').filter_map(|x| x.parse().ok()).collect();
            if f.len() == 4 {
                self.shrinks = f[0].max(0);
                self.grows = f[1].max(0);
                self.cookies_broken = f[2].max(0);
                self.giant_crushes = f[3].max(0);
            }
        }
        // Observatorio (3.17): opcional, las partidas viejas no lo traen
        if let Some(v) = map.get("obs") {
            let f: Vec<i32> = v.split(',').filter_map(|x| x.parse().ok()).collect();
            if f.len() == 4 {
                self.grav_flips = f[0].max(0);
                self.stars_thrown = f[1].max(0);
                self.enemies_flipped = f[2].max(0);
                self.meteors_broken = f[3].max(0);
            }
        }
        // Taller (3.18): opcional, las partidas viejas no lo traen
        if let Some(v) = map.get("tal") {
            let f: Vec<i32> = v.split(',').filter_map(|x| x.parse().ok()).collect();
            if f.len() == 5 {
                self.paper_carry = f[0].clamp(0, crate::sim::workshop::PAPER_MAX);
                self.papers_cut = f[1].max(0);
                self.papers_pasted = f[2].max(0);
                self.origami_cut = f[3].max(0);
                self.monarch_crashes = f[4].max(0);
            }
        }
        // Dunas (3.20): opcional, las partidas viejas no lo traen
        if let Some(v) = map.get("dun") {
            let f: Vec<i32> = v.split(',').filter_map(|x| x.parse().ok()).collect();
            if f.len() == 5 {
                self.sand_carry = f[0].clamp(0, crate::sim::dunes::SAND_MAX);
                self.sand_dug = f[1].max(0);
                self.sand_poured = f[2].max(0);
                self.sand_buried = f[3].max(0);
                self.scorpion_stucks = f[4].max(0);
            }
        }
        // Sueños (3.21): opcional, las partidas viejas no lo traen
        if let Some(v) = map.get("sue") {
            let f: Vec<i32> = v.split(',').filter_map(|x| x.parse().ok()).collect();
            if f.len() == 5 {
                self.dream_sleeps = f[0].max(0);
                self.dream_flowers = f[1].max(0);
                self.dream_launches = f[2].max(0);
                self.insomniac_scares = f[3].max(0);
                self.pillow_bounces = f[4].max(0);
            }
        }
        // Feria de fuegos (3.22): opcional, las partidas viejas no la traen
        if let Some(v) = map.get("fer") {
            let f: Vec<i32> = v.split(',').filter_map(|x| x.parse().ok()).collect();
            if f.len() == 5 {
                self.fuses_lit = f[0].max(0);
                self.powder_blown = f[1].max(0);
                self.mortar_launches = f[2].max(0);
                self.rockets_fired = f[3].max(0);
                self.phoenix_falls = f[4].max(0);
            }
        }
        // Rieles del Expreso (3.23): opcional, las partidas viejas no la traen
        if let Some(v) = map.get("rwy") {
            let f: Vec<i32> = v.split(',').filter_map(|x| x.parse().ok()).collect();
            if f.len() == 6 {
                self.cart_rides = f[0].max(0);
                self.rails_laid = f[1].max(0);
                self.switch_jumps = f[2].max(0);
                self.coal_smashed = f[3].max(0);
                self.cart_rams = f[4].max(0);
                self.express_derails = f[5].max(0);
            }
        }
        // Puerto de Mareas (3.26): opcional, las partidas viejas no la traen
        if let Some(v) = map.get("tid") {
            let f: Vec<i32> = v.split(',').filter_map(|x| x.parse().ok()).collect();
            if f.len() == 5 {
                self.tide_level = f[0].clamp(0, 2);
                self.tide_shifts = f[1].max(0);
                self.raft_lifts = f[2].max(0);
                self.clam_swims = f[3].max(0);
                self.king_strands = f[4].max(0);
            }
        }
        if self.realm == RealmId::Tides {
            self.set_tide_now();
        }
        // Bosque de las Estaciones (3.27): opcional, las partidas viejas no la traen
        if let Some(v) = map.get("est") {
            let f: Vec<i32> = v.split(',').filter_map(|x| x.parse().ok()).collect();
            if f.len() == 5 {
                self.season = f[0].rem_euclid(4);
                self.season_shifts = f[1].max(0);
                self.leaf_bounces = f[2].max(0);
                self.ice_steps = f[3].max(0);
                self.stag_slips = f[4].max(0);
            }
        }
        if self.realm == RealmId::Seasons {
            self.set_season_now();
        }
        if let Some(v) = map.get("globo") {
            let f: Vec<i32> = v.split(',').filter_map(|x| x.parse().ok()).collect();
            if f.len() == 5 {
                self.tilt = f[0].clamp(-1, 1);
                self.tilt_shifts = f[1].max(0);
                self.gift_slides = f[2].max(0);
                self.gift_crushes = f[3].max(0);
                self.golem_knocks = f[4].max(0);
            }
        }
        if self.realm == RealmId::Globe {
            self.rescan_gifts();
        }
        if let Some(v) = map.get("bambu") {
            let f: Vec<i32> = v.split(',').filter_map(|x| x.parse().ok()).collect();
            if f.len() == 4 {
                self.bamboo_waters = f[0].max(0);
                self.bamboo_cuts = f[1].max(0);
                self.bamboo_rides = f[2].max(0);
                self.mantis_flips = f[3].max(0);
            }
        }
        if let Some(v) = map.get("mansion") {
            let f: Vec<i32> = v.split(',').filter_map(|x| x.parse().ok()).collect();
            if f.len() == 5 {
                self.ghost_shifts = f[0].max(0);
                self.possessions = f[1].max(0);
                self.plates_pressed = f[2].max(0);
                self.specters_spooked = f[3].max(0);
                self.duke_spooks = f[4].max(0);
            }
        }
        if let Some(v) = map.get("templo") {
            let f: Vec<i32> = v.split(',').filter_map(|x| x.parse().ok()).collect();
            if f.len() == 5 {
                self.time_rewinds = f[0].max(0);
                self.time_ages = f[1].max(0);
                self.ancient_trees = f[2].max(0);
                self.critters_aged = f[3].max(0);
                self.sphinx_falls = f[4].max(0);
            }
        }
        // R-26 (3.35): optional, older saves don't have them
        if let Some(v) = map.get("zumbido") {
            let f: Vec<i32> = v.split(',').filter_map(|x| x.parse().ok()).collect();
            if f.len() == 5 {
                self.switches_flipped = f[0].max(0);
                self.chalk_drawn = f[1].max(0);
                self.seams_opened = f[2].max(0);
                self.flicker_falls = f[3].max(0);
                self.loop_broken = f[4] == 1;
            }
        }
        if let Some(v) = map.get("tiza") {
            self.chalk_marks.clear();
            for part in v.split(';').take(crate::sim::halls::MAX_MARKS) {
                let f: Vec<i32> = part.split(',').filter_map(|x| x.parse().ok()).collect();
                if f.len() == 3 && f[0] > 0 && f[1] > 0 && (f[0] as usize) < self.cols && (f[1] as usize) < self.rows {
                    self.chalk_marks.push((f[0], f[1], f[2].signum() as i8));
                }
            }
        }
        // R-27 (3.36): optional, older saves don't have them
        if let Some(v) = map.get("cartucho") {
            let f: Vec<i32> = v.split(',').filter_map(|x| x.parse().ok()).collect();
            if f.len() == 7 {
                self.blocks_copied = f[0].max(0);
                self.blocks_pasted = f[1].max(0);
                self.heavy_crushes = f[2].max(0);
                self.shards_restored = f[3].max(0);
                self.sprite_flawless = f[4].max(0);
                self.byte_bounces = f[5].max(0);
                self.debug_menu_found = f[6] == 1;
            }
        }
        // R-28 (3.37): optional, older saves don't have it
        if let Some(v) = map.get("plaza") {
            let f: Vec<i32> = v.split(',').filter_map(|x| x.parse().ok()).collect();
            if f.len() == 6 {
                self.plaza_flips = f[0].max(0);
                self.cart_knocks = f[1].max(0);
                self.cart_drops = f[2].max(0);
                self.bust_splashes = f[3].max(0);
                self.bust_skyhigh = f[4].max(0);
                self.hidden_store_found = f[5] == 1;
            }
        }
        // R-29 (3.38): optional, older saves don't have it
        if let Some(v) = map.get("feria") {
            let f: Vec<i32> = v.split(',').filter_map(|x| x.parse().ok()).collect();
            if f.len() == 6 {
                self.fair_pumps = f[0].max(0);
                self.fair_valves = f[1].max(0);
                self.hound_pops = f[2].max(0);
                self.dome_chain_best = f[3].max(0);
                self.puff_bursts = f[4].max(0);
                self.prize_booth_found = f[5] == 1;
            }
        }
        // R-30 (3.39): optional, older saves don't have it
        if let Some(v) = map.get("flipper") {
            let f: Vec<i32> = v.split(',').filter_map(|x| x.parse().ok()).collect();
            if f.len() == 6 {
                self.flips = f[0].max(0);
                self.bumper_pops = f[1].max(0);
                self.targets_dropped = f[2].max(0);
                self.flip_best_rise = f[3].max(0);
                self.jackpots = f[4].max(0);
                self.bonus_lane_found = f[5] == 1;
            }
        }
        // R-31 Windmill Highlands (3.40): optional, older saves don't have it
        if let Some(v) = map.get("altos") {
            let f: Vec<i32> = v.split(',').filter_map(|x| x.parse().ok()).collect();
            if f.len() == 6 {
                self.wind = f[0].clamp(-1, 1);
                self.wind_turns = f[1].max(0);
                self.glider_opens = f[2].max(0);
                self.updraft_rides = f[3].max(0);
                self.ram_stops = f[4].max(0);
                self.kite_drops = f[5].max(0);
            }
        }
        if self.realm == RealmId::Highlands {
            self.set_sails_now();
        }
        // R-32 Shadow Playhouse (3.42): optional, older saves don't have it
        if let Some(v) = map.get("teatro") {
            let f: Vec<i32> = v.split(',').filter_map(|x| x.parse().ok()).collect();
            if f.len() == 3 {
                self.lamp = f[0].clamp(-1, 1);
                self.lamp_turns = f[1].max(0);
                self.puppet_slumps = f[2].max(0);
            }
        }
        if self.realm == RealmId::Theater {
            self.reset_shadows();
        }
        // R-33 Gearwork Foundry (3.43): optional, older saves don't have it
        if let Some(v) = map.get("fundicion") {
            let f: Vec<&str> = v.split(',').collect();
            if f.len() == 4 {
                let dirs = f[0].as_bytes();
                if dirs.len() == self.rotors.len() {
                    for (k, &d) in dirs.iter().enumerate() {
                        if d.is_ascii_digit() {
                            self.rotors[k].dir = (d - b'0') % 4;
                        }
                    }
                }
                self.rotor_turns = f[1].parse::<i32>().unwrap_or(0).max(0);
                self.rotor_jams = f[2].parse::<i32>().unwrap_or(0).max(0);
                self.colossus_bonks = f[3].parse::<i32>().unwrap_or(0).max(0);
            }
        }
        if self.realm == RealmId::Foundry {
            self.set_arms_now();
        }
        // R-34 Boomerang Savanna (3.44): optional, older saves don't have it
        if let Some(v) = map.get("sabana") {
            let f: Vec<i32> = v.split(',').filter_map(|x| x.parse().ok()).collect();
            if f.len() == 5 {
                self.boomerang_throws = f[0].max(0);
                self.totems_lit = f[1].max(0);
                self.ropes_cut = f[2].max(0);
                self.rhino_drops = f[3].max(0);
                self.boomerang_orbs = f[4].max(0);
            }
        }
        // R-35 Honeycomb Apiary (3.45): optional, older saves don't have it
        if let Some(v) = map.get("colmena") {
            let f: Vec<i32> = v.split(',').filter_map(|x| x.parse().ok()).collect();
            if f.len() == 4 {
                self.apiary_shots = f[0].max(0);
                self.apiary_puffs = f[1].max(0);
                self.apiary_valves = f[2].max(0);
                self.hornet_drops = f[3].max(0);
            }
        }
        // R-36 Coral Caldera (3.46): optional, older saves don't have it
        if let Some(v) = map.get("caldera") {
            let f: Vec<i32> = v.split(',').filter_map(|x| x.parse().ok()).collect();
            if f.len() == 5 {
                self.pressure = f[0] != 0 && !old_map;
                self.caldera_jets = f[1].max(0);
                self.caldera_valves = f[2].max(0);
                self.corals_broken = f[3].max(0);
                self.nautilus_flips = f[4].max(0);
            }
        }
        if self.realm == RealmId::Caldera {
            self.set_geysers_now();
        }
        // R-37 Prism Citadel (3.47): optional, older saves don't have it
        if let Some(v) = map.get("ciudadela") {
            let f: Vec<i32> = v.split(',').filter_map(|x| x.parse().ok()).collect();
            if f.len() == 5 {
                self.lens = f[0].clamp(1, 3) as u8;
                self.lens_shifts = f[1].max(0);
                self.prism_shots = f[2].max(0);
                self.prisms_lit = f[3].max(0);
                self.gargoyle_drops = f[4].max(0);
            }
        }
        if self.realm == RealmId::Citadel {
            self.apply_lens(false);
        }
        // R-38 Alchemist's Cellar (3.48): optional, older saves don't have it
        if let Some(v) = map.get("alquimia") {
            let f: Vec<i32> = v.split(',').filter_map(|x| x.parse().ok()).collect();
            if f.len() == 5 {
                self.flasks_thrown = f[0].max(0);
                self.acid_cured = f[1].max(0);
                self.cauldrons_lit = f[2].max(0);
                self.fizz_boosts = f[3].max(0);
                self.alembic_drops = f[4].max(0);
            }
        }
        // R-39 Yarnwick (3.53): optional
        if let Some(v) = map.get("ovillo") {
            let f: Vec<i32> = v.split(',').filter_map(|x| x.parse().ok()).collect();
            if f.len() == 5 {
                self.stitches = f[0].max(0);
                self.scarves = f[1].max(0);
                self.unravels = f[2].max(0);
                self.knobs_pulled = f[3].max(0);
                self.tangle_falls = f[4].max(0);
            }
        }
        // R-40 Postmark Station (3.53): optional
        if let Some(v) = map.get("correo") {
            let f: Vec<i32> = v.split(',').filter_map(|x| x.parse().ok()).collect();
            if f.len() == 4 {
                self.stamps_thrown = f[0].max(0);
                self.swaps = f[1].max(0);
                self.scales_tipped = f[2].max(0);
                self.franker_jams = f[3].max(0);
            }
        }
        // R-41 Fossil Hollow (3.53): optional
        if let Some(v) = map.get("fosil") {
            let f: Vec<i32> = v.split(',').filter_map(|x| x.parse().ok()).collect();
            if f.len() == 5 {
                self.nub_rides = f[0].max(0);
                self.nub_leaps = f[1].max(0);
                self.boulders_smashed = f[2].max(0);
                self.chimes_rung = f[3].max(0);
                self.bone_falls = f[4].max(0);
            }
        }
        // Wonders (3.41): optional, older saves don't have it
        if let Some(v) = map.get("maravillas") {
            let f: Vec<i32> = v.split(',').filter_map(|x| x.parse().ok()).collect();
            if f.len() == 3 {
                self.wonders_seen = f[0].max(0);
                self.shower_orbs = f[1].max(0);
                self.wish_stars = f[2].max(0);
            }
        }
        if let Some(v) = map.get("portapapeles") {
            if let Ok(k) = v.trim().parse::<u8>() {
                self.clipboard = if k <= 3 { k } else { 0 };
            }
        }
        // 3.54: optional, older saves don't have it
        if let Some(v) = map.get("raro") {
            let f: Vec<i32> = v.split(',').filter_map(|x| x.parse().ok()).collect();
            if f.len() == 4 && self.is_odd() {
                self.odd_seen = (f[0].max(0) as u32) & ((1 << crate::sim::odd::ODDITIES) - 1);
                self.wrong_doors = f[1].max(0);
                self.slips = f[2].max(0);
                self.deep_dreams = f[3].max(0);
            }
        }
        if let Some(v) = map.get("ensueno") {
            let f: Vec<i32> = v.split(',').filter_map(|x| x.parse().ok()).collect();
            if f.len() == 4 {
                self.blinks = f[0].max(0);
                self.door_trips = f[1].max(0);
                self.dream_critters = f[2].max(0);
                self.set_drops = f[3].max(0);
            }
        }
        // Vetas (3.11): opcional, las partidas viejas no la tienen
        if let Some(v) = map.get("vetas") {
            let f: Vec<i32> = v.split(',').filter_map(|x| x.parse().ok()).collect();
            if f.len() == 3 {
                self.veins_broken = f[0].max(0);
                self.gems_broken = f[1].max(0);
                self.vein_hinted = f[2] != 0;
            }
        }
        if let Some(v) = map.get("bell") {
            for (i, b) in self.bells.iter_mut().enumerate() {
                b.rung = b.rung || bit(v, i);
            }
        }
        if let Some(v) = map.get("shr") {
            for (i, s) in self.shrines.iter_mut().enumerate() {
                s.active = s.active || bit(v, i);
            }
        }
        if let Some(v) = map.get("chs") {
            for (i, c) in self.chests.iter_mut().enumerate() {
                c.opened = bit(v, i);
            }
        }
        if let Some(v) = map.get("sec") {
            for (i, s) in self.secrets.iter_mut().enumerate() {
                s.found = bit(v, i);
            }
        }
        if let Some(v) = map.get("trd") {
            for (i, t) in self.trials.iter_mut().enumerate() {
                if bit(v, i) {
                    t.state = TrialState::Done;
                }
            }
        }
        if let Some(v) = map.get("lines") {
            for (n, l) in self.npcs.iter_mut().zip(v.split(',')) {
                if let Ok(l) = l.parse::<usize>() {
                    n.line = l % n.lines.len().max(1);
                }
            }
        }
        if let Some(v) = map.get("sold") {
            for (n, s) in self.npcs.iter_mut().zip(v.split(',')) {
                for (i, it) in n.shop.iter_mut().enumerate() {
                    it.sold = bit(s, i);
                }
            }
        }
        if let (Some(q), Some(v)) = (self.quest.as_mut(), map.get("quest")) {
            let mut parts = v.split(',');
            q.state = parts
                .next()
                .and_then(|x| x.parse().ok())
                .unwrap_or(0)
                .min(3);
            q.found = parts.next() == Some("1");
        }
        if let (Some(g), Some(v)) = (self.guardian.as_mut(), map.get("guardian")) {
            let mut parts = v.split(',');
            g.defeated = parts.next() == Some("1");
            g.active = !g.defeated && parts.next() == Some("1");
            g.x = g.home_x;
            g.y = g.home_y;
            if g.defeated {
                self.portal_open = true;
            }
        }

        // Mejoras
        if let Some(v) = map.get("up") {
            let u = &mut self.upgrades;
            u.double_jump = bit(v, 0);
            u.diamond_drill = bit(v, 1);
            u.paint_orange = bit(v, 2);
            u.paint_green = bit(v, 3);
            u.oxygen_tank = bit(v, 4);
            u.magnet_boots = bit(v, 5);
            u.treasure_map = bit(v, 6);
            u.orb_magnet = bit(v, 7);
            u.dash_turbo = bit(v, 8);
            u.rapid_ink = bit(v, 9);
            u.pulse_amp = bit(v, 10);
            u.long_hook = bit(v, 11);
            u.double_gust = bit(v, 12);
            u.vine_burst = bit(v, 13);
            u.wide_drill = bit(v, 14);
            u.vein_sense = bit(v, 15);
            u.turbo_drill = bit(v, 16);
        }

        // Jugador
        if let Some(v) = map.get("player") {
            let f: Vec<i32> = v.split(',').filter_map(|x| x.parse().ok()).collect();
            if f.len() == 11 {
                let p = &mut self.player;
                p.x = f[0] as f32;
                p.y = f[1] as f32;
                p.max_hp = f[3].clamp(1, MAX_HP_CAP);
                p.hp = f[2].clamp(1, p.max_hp);
                p.max_oxygen = f[4].max(600);
                p.oxygen = p.max_oxygen;
                p.max_seeds = f[6].max(1);
                p.seeds = f[5].clamp(0, p.max_seeds);
                p.max_blocks = f[8].max(1);
                p.blocks = f[7].clamp(0, p.max_blocks);
                p.paint_color = (f[9] as u8).clamp(paint::BLUE, paint::GREEN);
                p.polarity = if f[10] < 0 { -1 } else { 1 };
            }
        }
        // Si quedó dentro de un bloque o fuera del mapa, vuelve a su santuario
        // (3.49: también si la partida es de un mapa anterior de este reino)
        let pc = (self.pcx() / TS) as i32;
        let pr = (self.pcy() / TS) as i32;
        if old_map || self.solid_at(pc, pr) || pr < 0 || pr >= self.rows as i32 || self.player.hp <= 0 {
            let s = &self.shrines[self.respawn_shrine];
            self.player.x = s.x - self.player.w * 0.5 + 26.0;
            self.player.y = s.y - self.player.h;
        }
        self.player.vx = 0.0;
        self.player.vy = 0.0;
        self.player.invuln = 90;
        self.player.last_safe_x = self.player.x;
        self.player.last_safe_y = self.player.y;
        self.camera_x = self.pcx() - 320.0;
        self.camera_y = self.pcy() - 190.0;
        self.home.apply(&map);
        self.home_after_load();
        self.dirty_tiles.clear();
        self.dirty_paint.clear();
        self.dirty_explore.clear();
        self.dirty_pickups.clear();
        let place = self.shrines[self.respawn_shrine].name;
        if old_map {
            self.show_hint("This realm has a brand new map! Everything you earned is still yours", 420);
        } else {
            self.show_hint(
                &format!("Game loaded • last shrine: {}", place),
                220,
            );
        }
        self.music = crate::sim::music_for(self);
        self.music_candidate = self.music;
        true
    }
}
