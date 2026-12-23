// ============================================================================
// Vetas (3.11): en los 8 reinos se agregan, al final de la generación,
//  - una Minera en la aldea del inicio, que vende el Detector de Vetas y la
//    Broca Ancha,
//  - una Cueva de Vetas: una sala sellada bajo tierra a la que solo se entra
//    rompiendo un tapón de vetas. Adentro hay un cofre, vetas de gemas y el
//    Turbotaladro, y cuenta como sala secreta,
//  - bolsas de vetas en paredes y techos: una veta delante y vetas de gemas
//    detrás.
//
// Todo se ubica buscando roca común maciza (piedra, ladrillo, tierra...) lejos
// de santuarios, aldeanos, cofres, guardianes y mecanismos, y siempre con un
// anillo de roca alrededor. Así, romper una veta nunca abre paso a otra zona:
// solo a la cueva o a la bolsa misma. El test `veins_never_open_new_paths` lo
// comprueba con un relleno por inundación en los 8 reinos.
//
// Se agrega después de `finish()` para que los índices de objetos, cofres,
// aldeanos y secretos que guardan las partidas viejas no cambien.
// ============================================================================

use super::{Gen, Rng};
use crate::types::*;

/// Profundidad del tapón de vetas sobre la cueva
pub const PLUG_DEPTH: i32 = 2;
/// Medio ancho interior de la cueva (5 casillas de ancho)
pub const CAVE_HALF: i32 = 2;
/// Alto interior de la cueva
pub const CAVE_H: i32 = 3;
/// Bolsas de vetas por reino como máximo
const MAX_POCKETS: usize = 12;
/// Separación mínima entre bolsas (columnas)
const POCKET_GAP: i32 = 18;

struct RealmVeins {
    miner: &'static str,
    lines: [&'static str; 4],
}

fn realm_veins(realm: RealmId) -> RealmVeins {
    let tail = [
        "Veins break with the Super Drill: B+▲ upward, the dash (B) sideways, or a slam (▼ in the air).",
        "This realm has a Vein Cave with a Turbo Drill. Look for a vein plug in the ground and stomp it hard.",
        "Gem veins drop orbs. With my Vein Sense they drop double and you see them on the map.",
    ];
    let (miner, first) = match realm {
        RealmId::Roots => ("MINER CLAY", "I'm Clay, a miner. Everything here can be drilled, but gem veins are the most valuable."),
        RealmId::Ink => ("MINER SALINA", "I'm Salina, a miner. Sandstone veins hide in the rock of these islands."),
        RealmId::Magnet => ("MINER FILINGS", "I'm Filings, a miner. Coral veins open up even when the stone won't budge."),
        RealmId::Storm => ("MINER ZEPHYR", "I'm Zephyr, a miner. Even the sky islands have veins of hard cloud."),
        RealmId::Clock => ("MINER HINGE", "I'm Hinge, a miner. Behind the brick there are veins of old brass."),
        RealmId::Music => ("MINER QUAVER", "I'm Quaver, a miner. The veins in this realm ring when they break."),
        RealmId::Ice => ("MINER FROST", "I'm Frost, a miner. Under the snow there are veins of brittle ice."),
        RealmId::Volcano => ("MINER ASH", "I'm Ash, a miner. Pumice breaks like nothing."),
        RealmId::Mirror => ("MINER MERCURY", "I'm Mercury, a miner. Under the palace marble there are veins of ground glass."),
        RealmId::Bubble => ("MINER MERINGUE", "I'm Meringue, a miner. Under the lagoon there are salt veins, soft as soap."),
        RealmId::Lantern => ("MINER WICK", "I'm Wick, a miner. Under the woods there are veins of old wax that break like candles."),
        RealmId::Garden => ("MINER PEARL", "I'm Pearl, a miner. Under the garden there are veins of sugar lumps."),
        RealmId::Observatory => ("MINER SELENE", "I'm Selene, a miner. Under the observatory there are veins of moon dust."),
        RealmId::Workshop => ("MINER CARD", "I'm Card, a miner. Under the workshop there are chalk veins that crumble when you touch them."),
        RealmId::Dunes => ("MINER AMBER", "I'm Amber, a miner. Under the dunes there are amber veins with bugs from a thousand years ago."),
        RealmId::Dreams => ("MINER DROWSY", "I'm Drowsy, a miner. Under the valley there are veins of stardust that make you sleepy."),
        RealmId::Railway => ("MINER COAL", "I'm Coal, a miner. Under the tracks there are iron veins: that's where the Peaks' rails came from."),
        RealmId::Bamboo => ("MINER JADE", "I'm Jade, a miner. Under the peaks there are veins of green jade, as hard as the Mantis's scythes."),
        RealmId::Globe => ("MINER PEPPER", "I'm Pepper, a miner. Under the village there are veins of rock candy: sweet, but hard as glass."),
        RealmId::Seasons => ("MINER ROWAN", "I'm Rowan, a miner. Under the grove there are amber sap veins: they smell like honey all year long."),
        RealmId::Tides => ("MINER NACRE", "I'm Nacre, a miner. Under the harbor there are mother-of-pearl veins that shine like the moon."),
        RealmId::Manor => ("MINER ONYX", "I'm Onyx, a miner. Under the manor there are onyx veins, black as a moonless night."),
        RealmId::Temple => ("MINER AMBER", "I'm Amber, a miner. Under the temple there are amber veins with bugs older than the Sphinx inside."),
        RealmId::Flipper => ("MINER TOKEN", "I'm Token, a miner. Under the cabinet there are veins of neon glass, and coins that rolled down the slot years ago."),
        RealmId::Savanna => ("MINER OCHRE", "I'm Ochre, a miner. Under the savanna there are veins of red ochre, and tiger-eye stones the termites dug up long ago."),
        RealmId::Foundry => ("MINER COBALT", "I'm Cobalt, a miner. Under the foundry there are cobalt veins, blue as a gas flame, and slag older than the first furnace."),
        RealmId::Theater => ("MINER PEARL", "I'm Pearl, a miner. Under the stage there are veins of mother-of-pearl, and buttons that fell off a hundred costumes."),
        RealmId::Highlands => ("MINER FLINT", "I'm Flint, a miner. Under the highlands there are flint veins: the shepherds strike them to light their lamps."),
        RealmId::Fair => ("MINER CONFETTI", "I'm Confetti, a miner. Under the fair there are veins of candy-striped rock, and prize tokens that fell through the boardwalk."),
        RealmId::Plaza => ("MINER ROSE", "I'm Rose, a miner. Under the mall there are veins of pink terrazzo, and coins that slipped out of the wishing fountains."),
        RealmId::Cartridge => ("MINER BITSY", "I'm Bitsy, a miner. Under the cartridge there are veins of solder and gold contacts. Shiny, and a little bit warm."),
        RealmId::Halls => ("MINER GROUT", "I'm Grout, a miner. Under the carpet there are veins of old plaster, and gems nobody has dusted in years."),
        RealmId::Reverie => ("MINER TAFFY", "I'm Taffy, a miner. Under the meadow there are veins of pastel quartz: they hum a little if you listen."),
        RealmId::Fireworks => ("MINER SULFUR", "I'm Sulfur, a miner. Under the fair there are veins of soft coal: don't even think about bringing a spark near them!"),
        RealmId::Apiary => ("MINER BEESWAX", "I'm Beeswax, a miner. Under the apiary there are veins of honey-gold calcite that smell faintly of clover."),
        RealmId::Caldera => ("MINER CORALINE", "I'm Coraline, a miner. Under the caldera there are veins of sea-glass and warm volcanic pearl."),
        RealmId::Citadel => ("MINER PRISMA", "I'm Prisma, a miner. Under the citadel there are veins of stained quartz that shine in three colors."),
        RealmId::Alchemy => ("MINER SALTPETER", "I'm Saltpeter, a miner. Under the cellar there are veins of glowing crystal salt from old experiments."),
        RealmId::Yarn => ("MINER THIMBLE", "I'm Thimble, a miner. Under Yarnwick there are veins of old buttons: pearl, brass and one that winks."),
        RealmId::Post => ("MINER WAX", "I'm Wax, a miner. Under the station there are veins of red sealing wax, and letters nobody ever claimed."),
        RealmId::Fossil => ("MINER TRILO", "I'm Trilo, a miner. Under the hollow there are amber veins. Mind the bones: some of them get up."),
    };
    RealmVeins {
        miner,
        lines: [first, tail[0], tail[1], tail[2]],
    }
}

/// Roca común donde se puede excavar sin tocar nada propio del reino.
pub fn plain(t: u8) -> bool {
    matches!(
        t,
        tile::DIRT
            | tile::STONE
            | tile::GRASS
            | tile::ROCK
            | tile::SAND
            | tile::BRICK
            | tile::MARBLE
            | tile::SNOW
            | tile::ROOT
            | tile::ORE
            | tile::CARPET
            | tile::GLITCH_GROUND
            | tile::PLAZA_FLOOR
            | tile::FAIR_FLOOR
            | tile::FLIP_FLOOR
            | tile::STAGE_FLOOR
            | tile::STAGE_WALL
            | tile::FOUNDRY_FLOOR
            | tile::FOUNDRY_WALL
            | tile::SAVANNA_GRASS
            | tile::SAVANNA_DIRT
            | tile::COMB_FLOOR
            | tile::WAX_WALL
            | tile::CORAL_ROCK
            | tile::REEF_SAND
            | tile::CITADEL_STONE
            | tile::CELLAR_STONE
            | tile::CELLAR_FLOOR
            | tile::REALM_TOP
            | tile::REALM_WALL
    )
}

/// Casillas por donde se puede andar o caer (para el relleno por inundación).
/// Las grietas y tus bloques cuentan como abiertas: se rompen sin mejoras.
pub fn walkable(t: u8) -> bool {
    !is_solid(t) || t == tile::CRACKED || t == tile::BUILT
}

/// Como `walkable`, pero también abre los mecanismos que el juego abre tarde o
/// temprano (muros de hielo, compuertas, bloques al ritmo, derrumbes, agua
/// congelada). Sirve para saber qué partes del mapa visita el jugador.
fn walkable_eventually(t: u8) -> bool {
    walkable(t)
        || matches!(
            t,
            tile::ICE_WALL
                | tile::UMBRA
                | tile::GALLETA
                | tile::RATONERA
                | tile::METEOR
                | tile::POWDER
                | tile::GATE
                | tile::BEAT_RED
                | tile::BEAT_BLUE
                | tile::CRUMBLE
                | tile::FROZEN
                | tile::BAMBOO
                | tile::HAUNTED
                | tile::IRON_GATE
                | tile::RUIN
                | tile::RUBBLE
                | tile::PLANKS
                | tile::ROTTEN
                | tile::SAPLING
                | tile::DREAM_FAINT
                | tile::WAKE_SOLID
                | tile::SEAM
                | tile::GLITCH_GATE
                | tile::SHUTTER
                | tile::PUFF_SOFT
                | tile::PUFF_TAUT
                | tile::DOME_SOFT
                | tile::DOME_TAUT
                | tile::TUBE_SOFT
                | tile::TUBE_TAUT
                | tile::DROP_TARGET
                | tile::FLIP_GATE
                | tile::SAIL_WEST
                | tile::SAIL_WEST_UP
                | tile::SAIL_EAST
                | tile::SAIL_EAST_UP
                | tile::SCREEN
                | tile::ARM
                | tile::REED_GATE
                | tile::TOTEM
                | tile::WAX_GATE
                | tile::HIVE_VALVE
                | tile::BRITTLE_CORAL
                | tile::REEF_GATE
                | tile::TURBINE
                | tile::RUBY_ON
                | tile::EMERALD_ON
                | tile::SAPPHIRE_ON
                | tile::CRYSTAL_GATE
                | tile::PRISM_LOCK
                | tile::RUNE_GATE
                | tile::CAULDRON
                | tile::LOCK
                | tile::LOCK_GATE
                | tile::LOOSE
                | tile::BOULDER
        )
}

/// Casillas alcanzables desde el jugador sin romper nada (inundación 4-vecinos).
#[cfg(test)]
pub fn flood_from_player(w: &RealmWorld) -> Vec<bool> {
    flood(w, walkable)
}

fn flood(w: &RealmWorld, open: fn(u8) -> bool) -> Vec<bool> {
    let (cols, rows) = (w.cols as i32, w.rows as i32);
    let mut seen = vec![false; w.cols * w.rows];
    let c0 = ((w.player.x + w.player.w * 0.5) / TS).floor() as i32;
    let r0 = ((w.player.y + w.player.h * 0.5) / TS).floor() as i32;
    let mut stack = vec![(c0, r0)];
    while let Some((c, r)) = stack.pop() {
        if c < 0 || r < 0 || c >= cols || r >= rows {
            continue;
        }
        let i = r as usize * w.cols + c as usize;
        if seen[i] || !open(w.tiles[i]) {
            continue;
        }
        seen[i] = true;
        stack.extend([(c + 1, r), (c - 1, r), (c, r + 1), (c, r - 1)]);
    }
    seen
}

/// Lo que ya hay en el mapa y no se debe tapar ni pisar.
struct Clearance {
    /// Puntos sueltos (objetos, cofres, aldeanos, decoración, mecanismos)
    pts: Vec<(f32, f32)>,
    /// Zonas grandes (santuarios, guardián, salas secretas, zonas de viento)
    rects: Vec<(f32, f32, f32, f32)>,
    /// R-19: casillas que cubre la marea (vacío en los demás reinos)
    wet: Vec<bool>,
    cols: i32,
    rows: i32,
}

impl Clearance {
    fn new(w: &RealmWorld) -> Self {
        // Los objetos sueltos (orbes, fragmentos) flotan en el aire y las vetas
        // solo reemplazan roca maciza, así que no estorban. Sí importa todo lo
        // que se apoya en el suelo o es un mecanismo.
        let mut pts: Vec<(f32, f32)> = Vec::new();
        pts.extend(w.chests.iter().map(|c| (c.x, c.y - 1.0)));
        pts.extend(w.npcs.iter().map(|n| (n.x, n.y - 1.0)));
        pts.extend(w.decor.iter().map(|d| (d.x, d.y - 1.0)));
        pts.extend(w.beacons.iter().map(|b| (b.x, b.y)));
        pts.extend(w.sunflowers.iter().map(|s| (s.x, s.y - 1.0)));
        pts.extend(w.fishing_spots.iter().map(|f| (f.x, f.y)));
        pts.extend(w.rods.iter().map(|r| (r.x, r.y)));
        pts.extend(w.bells.iter().map(|b| (b.c as f32 * TS + 16.0, b.r as f32 * TS + 16.0)));
        pts.extend(w.trials.iter().map(|t| (t.x, t.y - 1.0)));
        pts.extend(w.brawls.iter().map(|b| (b.x, b.y - 1.0)));
        for tg in &w.time_gates {
            pts.extend(tg.plates.iter().map(|&(c, r)| (c as f32 * TS + 16.0, r as f32 * TS + 16.0)));
            pts.extend(tg.gates.iter().map(|&(c, r)| (c as f32 * TS + 16.0, r as f32 * TS + 16.0)));
        }
        let mut rects: Vec<(f32, f32, f32, f32)> = Vec::new();
        for s in &w.shrines {
            rects.push((s.x - 6.0 * TS, s.y - 6.0 * TS, s.x + 6.0 * TS, s.y + 3.0 * TS));
        }
        if let Some(g) = &w.guardian {
            let (cx, cy) = (g.x + g.w * 0.5, g.y + g.h * 0.5);
            rects.push((cx - 26.0 * TS, cy - 16.0 * TS, cx + 26.0 * TS, cy + 14.0 * TS));
        }
        for s in &w.secrets {
            rects.push((s.x - 3.0 * TS, s.y - 3.0 * TS, s.x + s.w + 3.0 * TS, s.y + s.h + 3.0 * TS));
        }
        for z in &w.zones {
            rects.push((z.x - TS, z.y - TS, z.x + z.w + TS, z.y + z.h + TS));
        }
        // R-9: nadie se para junto a los espejos. Ahí se apunta con ▲ y, con
        // un aldeano al lado, se abriría la conversación en vez del espejo.
        if w.realm == RealmId::Mirror {
            for r in 0..w.rows {
                for c in 0..w.cols {
                    if w.tiles[r * w.cols + c] == tile::MIRROR {
                        let (x, y) = (c as f32 * TS, r as f32 * TS);
                        rects.push((x - 5.0 * TS, y - 4.0 * TS, x + 6.0 * TS, y + 4.0 * TS));
                    }
                }
            }
        }
        // R-10: ni la Minera ni las cuevas sobre los burbujeros ni en su
        // columna; tampoco junto a una enredadera (▲ trepa en vez de hablar)
        if w.realm == RealmId::Bubble {
            for r in 0..w.rows {
                for c in 0..w.cols {
                    let (x, y) = (c as f32 * TS, r as f32 * TS);
                    match w.tiles[r * w.cols + c] {
                        tile::VENT => {
                            rects.push((x - TS, y - 12.0 * TS, x + 2.0 * TS, y + 2.0 * TS))
                        }
                        tile::VINE => rects.push((x - 2.0 * TS, y - TS, x + 3.0 * TS, y + 2.0 * TS)),
                        _ => {}
                    }
                }
            }
        }
        // R-11: lejos de los bloques de luz y de sombra (cambian con los
        // faroles) y de las enredaderas (▲ trepa en vez de hablar)
        if w.realm == RealmId::Lantern {
            for r in 0..w.rows {
                for c in 0..w.cols {
                    let (x, y) = (c as f32 * TS, r as f32 * TS);
                    let t = w.tiles[r * w.cols + c];
                    if is_light_tile(t) {
                        rects.push((x - 2.0 * TS, y - 2.0 * TS, x + 3.0 * TS, y + 3.0 * TS));
                    } else if t == tile::VINE {
                        rects.push((x - 2.0 * TS, y - TS, x + 3.0 * TS, y + 2.0 * TS));
                    }
                }
            }
        }
        // R-12: lejos de las ratoneras, hojas, galletas y zarzas (cambian con
        // tu tamaño) y de las enredaderas
        if w.realm == RealmId::Garden {
            for r in 0..w.rows {
                for c in 0..w.cols {
                    let (x, y) = (c as f32 * TS, r as f32 * TS);
                    match w.tiles[r * w.cols + c] {
                        tile::RATONERA | tile::HOJA | tile::GALLETA | tile::ZARZA => {
                            rects.push((x - 2.0 * TS, y - 2.0 * TS, x + 3.0 * TS, y + 3.0 * TS))
                        }
                        tile::VINE => rects.push((x - 2.0 * TS, y - TS, x + 3.0 * TS, y + 2.0 * TS)),
                        _ => {}
                    }
                }
            }
        }
        // R-13: lejos de las placas de gravedad, las rocas de meteorito, el
        // cuarzo y las enredaderas
        if w.realm == RealmId::Observatory {
            for r in 0..w.rows {
                for c in 0..w.cols {
                    let (x, y) = (c as f32 * TS, r as f32 * TS);
                    match w.tiles[r * w.cols + c] {
                        tile::GRAV_PAD | tile::METEOR | tile::QUARTZ => {
                            rects.push((x - 2.0 * TS, y - 2.0 * TS, x + 3.0 * TS, y + 3.0 * TS))
                        }
                        tile::VINE => rects.push((x - 2.0 * TS, y - TS, x + 3.0 * TS, y + 2.0 * TS)),
                        _ => {}
                    }
                }
            }
        }
        // R-18: lejos de las vías, las agujas, los topes, el carbón y los
        // caballetes (y de las enredaderas)
        if w.realm == RealmId::Railway {
            for r in 0..w.rows {
                for c in 0..w.cols {
                    let (x, y) = (c as f32 * TS, r as f32 * TS);
                    match w.tiles[r * w.cols + c] {
                        t if is_rail(t) || t == tile::BUMPER || t == tile::COAL || t == tile::TRESTLE => {
                            rects.push((x - 2.0 * TS, y - 2.0 * TS, x + 3.0 * TS, y + 3.0 * TS))
                        }
                        tile::VINE => rects.push((x - 2.0 * TS, y - TS, x + 3.0 * TS, y + 2.0 * TS)),
                        _ => {}
                    }
                }
            }
        }
        // R-19: lejos del mar del puerto (la marea sube y baja por él)
        let mut wet = Vec::new();
        if w.realm == RealmId::Tides {
            wet = vec![false; w.cols * w.rows];
            for &i in &w.tide_cells {
                wet[i as usize] = true;
            }
        }
        // R-20: lejos de las casillas que cambian con la estación
        if w.realm == RealmId::Seasons {
            wet = vec![false; w.cols * w.rows];
            for &(i, _) in &w.season_cells {
                wet[i as usize] = true;
            }
        }
        // R-21: away from the gift boxes and the cells they slide through
        if w.realm == RealmId::Globe {
            wet = vec![false; w.cols * w.rows];
            for &i in &w.gifts {
                let (c, r) = ((i as usize % w.cols) as i32, (i as usize / w.cols) as i32);
                for dr in -1..=3 {
                    for dc in -12..=12 {
                        let (cc, rr) = (c + dc, r + dr);
                        if cc >= 0 && rr >= 0 && (cc as usize) < w.cols && (rr as usize) < w.rows {
                            wet[rr as usize * w.cols + cc as usize] = true;
                        }
                    }
                }
            }
        }
        // R-17: lejos de las mechas, la pólvora, los morteros y las enredaderas
        if w.realm == RealmId::Fireworks {
            for r in 0..w.rows {
                for c in 0..w.cols {
                    let (x, y) = (c as f32 * TS, r as f32 * TS);
                    match w.tiles[r * w.cols + c] {
                        tile::FUSE | tile::POWDER | tile::MORTAR => {
                            rects.push((x - 2.0 * TS, y - 2.0 * TS, x + 3.0 * TS, y + 3.0 * TS))
                        }
                        tile::VINE => rects.push((x - 2.0 * TS, y - TS, x + 3.0 * TS, y + 2.0 * TS)),
                        _ => {}
                    }
                }
            }
        }
        // R-14: lejos del papel (se recorta y se pega), los pliegues y las
        // enredaderas
        if w.realm == RealmId::Workshop {
            for r in 0..w.rows {
                for c in 0..w.cols {
                    let (x, y) = (c as f32 * TS, r as f32 * TS);
                    match w.tiles[r * w.cols + c] {
                        tile::PAPER | tile::FOLD | tile::FOLD_BENT => {
                            rects.push((x - 2.0 * TS, y - 2.0 * TS, x + 3.0 * TS, y + 3.0 * TS))
                        }
                        tile::VINE => rects.push((x - 2.0 * TS, y - TS, x + 3.0 * TS, y + 2.0 * TS)),
                        _ => {}
                    }
                }
            }
        }
        // R-15: lejos de la arena suelta (cae y se desliza) y de las arenas
        // movedizas, para no dejarla sin apoyo
        if w.realm == RealmId::Dunes {
            for r in 0..w.rows {
                for c in 0..w.cols {
                    let (x, y) = (c as f32 * TS, r as f32 * TS);
                    match w.tiles[r * w.cols + c] {
                        tile::DUNE | tile::QUICKSAND => {
                            rects.push((x - 2.0 * TS, y - 2.0 * TS, x + 3.0 * TS, y + 3.0 * TS))
                        }
                        tile::VINE => rects.push((x - 2.0 * TS, y - TS, x + 3.0 * TS, y + 2.0 * TS)),
                        _ => {}
                    }
                }
            }
        }
        // R-29: away from the inflatables (they puff up and go flat), the
        // ball pit, the vines and the paths of the balloon platforms
        if w.realm == RealmId::Fair {
            for r in 0..w.rows {
                for c in 0..w.cols {
                    let (x, y) = (c as f32 * TS, r as f32 * TS);
                    let t = w.tiles[r * w.cols + c];
                    if crate::sim::fair::is_inflatable(t) || t == tile::BALL_PIT {
                        rects.push((x - 2.0 * TS, y - 2.0 * TS, x + 3.0 * TS, y + 3.0 * TS));
                    } else if t == tile::VINE {
                        rects.push((x - 2.0 * TS, y - TS, x + 3.0 * TS, y + 2.0 * TS));
                    }
                }
            }
            for b in &w.balloons {
                rects.push((b.x - 2.0 * TS, b.high_y - 4.0 * TS, b.x + crate::sim::fair::BALLOON_W + 2.0 * TS, b.low_y + 2.0 * TS));
            }
        }
        // R-30: away from the flippers, bumpers, slingshots, lanes, plungers,
        // the hoppers of the steel balls, the drop targets and the lit gates
        if w.realm == RealmId::Flipper {
            for f in &w.flippers {
                let (x0, x1) = if f.side < 0 { (f.x, f.x + f.len) } else { (f.x - f.len, f.x) };
                rects.push((x0 - 2.0 * TS, f.y - 4.0 * TS, x1 + 2.0 * TS, f.y + 3.0 * TS));
            }
            for b in &w.bumpers {
                rects.push((b.x - 3.0 * TS, b.y - 3.0 * TS, b.x + 3.0 * TS, b.y + 3.0 * TS));
            }
            for s in &w.slings {
                rects.push((s.x - 2.0 * TS, s.y - 2.0 * TS, s.x + s.w + 2.0 * TS, s.y + s.h + 2.0 * TS));
            }
            for l in &w.lanes {
                rects.push((l.x - 2.0 * TS, l.y - 3.0 * TS, l.x + 2.0 * TS, l.y + 2.0 * TS));
            }
            for p in &w.plungers {
                rects.push((p.x - 2.0 * TS, p.y - 6.0 * TS, p.x + 2.0 * TS, p.y + 2.0 * TS));
            }
            for b in &w.steel_balls {
                rects.push((b.home_x - 3.0 * TS, b.home_y - 2.0 * TS, b.home_x + 3.0 * TS, b.home_y + 3.0 * TS));
            }
            for r in 0..w.rows {
                for c in 0..w.cols {
                    let (x, y) = (c as f32 * TS, r as f32 * TS);
                    let t = w.tiles[r * w.cols + c];
                    if matches!(t, tile::DROP_TARGET | tile::DROP_DOWN | tile::FLIP_GATE) {
                        rects.push((x - 2.0 * TS, y - 2.0 * TS, x + 3.0 * TS, y + 3.0 * TS));
                    } else if t == tile::VINE {
                        rects.push((x - 2.0 * TS, y - TS, x + 3.0 * TS, y + 2.0 * TS));
                    }
                }
            }
        }
        // 3.50: away from the paths of the moving platforms
        for f in &w.ferries {
            let (x0, y0, x1, y1) = f.bounds();
            rects.push((x0 - TS, y0 - 4.0 * TS, x1 + TS, y1 + 2.0 * TS));
        }
        // La arena del Desafío de Combate necesita suelo firme y parejo
        for b in &w.brawls {
            rects.push((b.x - 9.0 * TS, b.y - 7.0 * TS, b.x + 9.0 * TS, b.y + 2.0 * TS));
        }
        Self {
            pts,
            rects,
            wet,
            cols: w.cols as i32,
            rows: w.rows as i32,
        }
    }

    /// ¿Ninguna casilla de [c0, c1] x [r0, r1] la cubre la marea?
    fn dry(&self, c0: i32, r0: i32, c1: i32, r1: i32) -> bool {
        if self.wet.is_empty() {
            return true;
        }
        let (c0, c1) = (c0.max(0), c1.min(self.cols - 1));
        let (r0, r1) = (r0.max(0), r1.min(self.rows - 1));
        !(r0..=r1).any(|r| (c0..=c1).any(|c| self.wet[(r * self.cols + c) as usize]))
    }

    /// ¿No hay puntos dentro de las casillas [c0, c1] x [r0, r1]?
    fn no_pts(&self, c0: i32, r0: i32, c1: i32, r1: i32) -> bool {
        let (x0, y0) = (c0 as f32 * TS, r0 as f32 * TS);
        let (x1, y1) = ((c1 + 1) as f32 * TS, (r1 + 1) as f32 * TS);
        !self
            .pts
            .iter()
            .any(|&(x, y)| x >= x0 && x < x1 && y >= y0 && y < y1)
    }

    /// ¿Las casillas [c0, c1] x [r0, r1] quedan fuera de las zonas grandes?
    fn no_rects(&self, c0: i32, r0: i32, c1: i32, r1: i32) -> bool {
        let (x0, y0) = (c0 as f32 * TS, r0 as f32 * TS);
        let (x1, y1) = ((c1 + 1) as f32 * TS, (r1 + 1) as f32 * TS);
        !self
            .rects
            .iter()
            .any(|&(a0, b0, a1, b1)| a0 < x1 && a1 > x0 && b0 < y1 && b1 > y0)
            && self.dry(c0, r0, c1, r1)
    }

    fn free(&self, c0: i32, r0: i32, c1: i32, r1: i32) -> bool {
        self.no_pts(c0, r0, c1, r1) && self.no_rects(c0, r0, c1, r1)
    }

    fn mark(&mut self, c0: i32, r0: i32, c1: i32, r1: i32) {
        self.rects.push((
            c0 as f32 * TS,
            r0 as f32 * TS,
            (c1 + 1) as f32 * TS,
            (r1 + 1) as f32 * TS,
        ));
    }
}

fn all_of(g: &Gen, c0: i32, r0: i32, c1: i32, r1: i32, ok: fn(u8) -> bool) -> bool {
    if c0 < 2 || r0 < 2 || c1 > g.cols() - 3 || r1 > g.rows() - 3 {
        return false;
    }
    (r0..=r1).all(|r| (c0..=c1).all(|c| ok(g.get(c, r))))
}

fn all_plain(g: &Gen, c0: i32, r0: i32, c1: i32, r1: i32) -> bool {
    all_of(g, c0, r0, c1, r1, plain)
}

/// El tapón también puede atravesar un piso de metal (en R-3 la única tierra
/// firme es metal); la sala de abajo siempre queda en roca común.
fn plug_host(t: u8) -> bool {
    plain(t) || t == tile::METAL
}

/// Aire libre (ni sólido ni peligroso) para estar de pie.
fn open_air(t: u8) -> bool {
    !is_solid(t) && !is_water(t) && !is_hazard_sea(t) && t != tile::SPIKES
}

fn at(g: &Gen, reach: &[bool], c: i32, r: i32) -> bool {
    c >= 0 && r >= 0 && c < g.cols() && r < g.rows() && reach[r as usize * g.w.cols + c as usize]
}

/// Columnas en orden de cercanía a `pref` (primero la misma, luego ±1, ±2...).
fn around(pref: i32, cols: i32) -> impl Iterator<Item = i32> {
    (0..cols)
        .flat_map(move |d| if d == 0 { vec![pref] } else { vec![pref + d, pref - d] })
        .filter(move |&c| c > 2 && c < cols - 3)
}

/// Busca el lugar de la Cueva de Vetas: suelo plano alcanzable con roca común
/// maciza debajo. Devuelve (columna central, fila del suelo).
fn find_cave(g: &Gen, reach: &[bool], clear: &Clearance, pref: i32) -> Option<(i32, i32)> {
    let depth = PLUG_DEPTH + CAVE_H;
    let half = CAVE_HALF + 2; // pared doble a cada lado
    for c in around(pref, g.cols()) {
        for s in 4..(g.rows() - depth - 4) {
            // Suelo plano de 3 casillas con aire alcanzable encima
            let flat = (c - 1..=c + 1).all(|cc| {
                plug_host(g.get(cc, s))
                    && (1..=3).all(|k| open_air(g.get(cc, s - k)))
                    && at(g, reach, cc, s - 1)
            });
            if !flat {
                continue;
            }
            // Roca maciza para el tapón, y roca común para la sala y su pared doble
            if !all_of(g, c - half, s, c + half, s + PLUG_DEPTH - 1, plug_host)
                || !all_plain(g, c - half, s + PLUG_DEPTH, c + half, s + depth)
            {
                continue;
            }
            if !clear.no_pts(c - 1, s - 3, c + 1, s + depth)
                || !clear.no_rects(c - half, s - 3, c + half, s + depth)
            {
                continue;
            }
            return Some((c, s));
        }
    }
    None
}

/// Excava la Cueva de Vetas con su tapón, el cofre y el Turbotaladro.
fn build_cave(g: &mut Gen, c: i32, s: i32) {
    let room_top = s + PLUG_DEPTH;
    let floor = room_top + CAVE_H;
    // Tapón de vetas de 3 de ancho
    g.rect(c - 1, s, 3, PLUG_DEPTH, tile::VEIN);
    // La sala
    g.rect(c - CAVE_HALF, room_top, CAVE_HALF * 2 + 1, CAVE_H, tile::AIR);
    // Vetas de gemas en las paredes (la pared exterior queda intacta)
    for r in room_top..floor {
        g.set(c - CAVE_HALF - 1, r, tile::GEM_VEIN);
        g.set(c + CAVE_HALF + 1, r, tile::GEM_VEIN);
    }
    // Una enredadera bajo el tapón para volver a subir
    for r in room_top..floor {
        g.set(c, r, tile::VINE);
    }
    g.chest(c + 2, floor, ChestLoot::Orbs(12), false);
    g.pickup(PickupKind::UpTurboDrill, c - 2, floor - 1, 0);
    g.secret(c - CAVE_HALF, room_top, CAVE_HALF * 2 + 1, CAVE_H);
}

/// Plan B (R-3, donde la única tierra firme son losas de metal): la cueva va
/// dentro de una losa de 4 de grueso que hace de techo y paredes, y se le pone
/// un piso nuevo debajo, sobre aire libre (sin tubos ni agua).
fn find_slab_cave(g: &Gen, reach: &[bool], clear: &Clearance, pref: i32) -> Option<(i32, i32)> {
    let half = CAVE_HALF + 2;
    for c in around(pref, g.cols()) {
        for s in 4..(g.rows() - 8) {
            let flat = (c - 1..=c + 1).all(|cc| {
                plug_host(g.get(cc, s))
                    && (1..=3).all(|k| open_air(g.get(cc, s - k)))
                    && at(g, reach, cc, s - 1)
            });
            if !flat || !all_of(g, c - half, s, c + half, s + 3, plug_host) {
                continue;
            }
            let room_for_floor = (c - half..=c + half)
                .all(|cc| g.get(cc, s + 4) == tile::AIR && open_air(g.get(cc, s + 5)));
            if !room_for_floor
                || !clear.no_pts(c - 1, s - 3, c + 1, s + 5)
                || !clear.no_rects(c - half, s - 3, c + half, s + 5)
            {
                continue;
            }
            return Some((c, s));
        }
    }
    None
}

/// Excava la cueva del plan B: sala de 2 de alto dentro de la losa, con el
/// piso como viga entre los pilares del muelle.
fn build_slab_cave(g: &mut Gen, c: i32, s: i32) {
    let half = CAVE_HALF + 2;
    let host = g.get(c, s + 3);
    let (room_top, floor) = (s + PLUG_DEPTH, s + 4);
    g.rect(c - half, floor, half * 2 + 1, 1, host);
    // El piso nuevo sigue como viga bajo la losa hasta los pilares (o el borde
    // de la losa): así no queda una placa suelta que delate la cueva
    for dir in [-1i32, 1] {
        let mut cc = c + dir * (half + 1);
        for _ in 0..16 {
            if g.get(cc, floor) != tile::AIR || !plug_host(g.get(cc, floor - 1)) || !open_air(g.get(cc, floor + 1)) {
                break;
            }
            g.set(cc, floor, host);
            cc += dir;
        }
    }
    g.rect(c - 1, s, 3, PLUG_DEPTH, tile::VEIN);
    g.rect(c - CAVE_HALF, room_top, CAVE_HALF * 2 + 1, floor - room_top, tile::AIR);
    for r in room_top..floor {
        g.set(c - CAVE_HALF - 1, r, tile::GEM_VEIN);
        g.set(c + CAVE_HALF + 1, r, tile::GEM_VEIN);
        g.set(c, r, tile::VINE);
    }
    g.chest(c + 2, floor, ChestLoot::Orbs(12), false);
    g.pickup(PickupKind::UpTurboDrill, c - 2, floor - 1, 0);
    g.secret(c - CAVE_HALF, room_top, CAVE_HALF * 2 + 1, floor - room_top);
}

/// Busca dónde se para la Minera: suelo firme con aire alcanzable encima, cerca
/// de `pref` y sin nada a menos de 2 casillas.
/// ¿Hay otro aldeano a menos de `npc_gap` casillas, o un objeto justo donde se para?
fn near_npc_or_item(g: &Gen, c: i32, s: i32, npc_gap: f32) -> bool {
    let (cx, fy) = (c as f32 * TS + 16.0, s as f32 * TS);
    g.w.npcs
        .iter()
        .any(|n| (n.x - cx).abs() < npc_gap * TS && (n.y - fy).abs() < 4.0 * TS)
        || g.w
            .pickups
            .iter()
            .any(|p| (p.x - cx).abs() < 1.5 * TS && p.y < fy && p.y > fy - 4.0 * TS)
}

fn find_spot(g: &Gen, reach: &[bool], clear: &Clearance, pref: i32, row_hint: i32) -> Option<(i32, i32)> {
    // Primero un lugar muy cercano sin aldeanos a menos de 4 casillas; si no
    // hay, a menos de 3 y un poco más lejos; y si no, el más cercano posible.
    [(4.0, 12), (3.0, 25), (3.0, 60), (0.0, 60)]
        .into_iter()
        .find_map(|(gap, span)| find_spot_with(g, reach, clear, pref, row_hint, gap, span))
}

fn find_spot_with(
    g: &Gen,
    reach: &[bool],
    clear: &Clearance,
    pref: i32,
    row_hint: i32,
    npc_gap: f32,
    span: i32,
) -> Option<(i32, i32)> {
    for c in around(pref, g.cols()).filter(|c| (c - pref).abs() < span) {
        for dr in 0..12 {
            for s in [row_hint + dr, row_hint - dr] {
                let ok = is_solid(g.get(c, s))
                    && g.get(c, s) != tile::CRUMBLE
                    && (1..=3).all(|k| open_air(g.get(c, s - k)))
                    && at(g, reach, c, s - 1)
                    && clear.no_pts(c - 1, s - 3, c + 1, s)
                    && clear.no_rects(c - 2, s - 3, c + 2, s)
                    // 3.11.1: lejos de otros aldeanos (que no la tape su
                    // burbuja) y sin pararse encima de un objeto
                    && !near_npc_or_item(g, c, s, npc_gap);
                if ok {
                    return Some((c, s));
                }
            }
        }
    }
    None
}

/// Roca donde van las bolsas: la común, y en R-3 también el metal (allí no hay
/// otra tierra firme).
fn pocket_host(g: &Gen) -> fn(u8) -> bool {
    if g.w.realm == RealmId::Magnet {
        plug_host
    } else {
        plain
    }
}

/// Forma de una bolsa de vetas.
#[derive(Clone, Copy, PartialEq)]
enum Pocket {
    /// En el suelo: veta arriba y veta de gemas debajo (1 o 2 de ancho).
    Floor { wide: bool },
    /// En el techo: una veta y dos vetas de gemas encima.
    Ceiling,
    /// En una pared: veta delante y dos vetas de gemas detrás (`dir` hacia adentro).
    Wall { dir: i32 },
}

/// Bolsa en el suelo: aire alcanzable encima (2 de alto) y roca común alrededor.
/// Se abre con un pisotón. La ancha (2 columnas) suelta el doble de gemas.
fn fits_floor(g: &Gen, reach: &[bool], clear: &Clearance, c: i32, r: i32, wide: bool) -> bool {
    let c1 = if wide { c + 1 } else { c };
    let ok_above = (c..=c1).all(|cc| (1..=2).all(|k| open_air(g.get(cc, r - k)) && at(g, reach, cc, r - k)))
        && (c - 1..=c1 + 1).all(|cc| open_air(g.get(cc, r - 1)));
    ok_above && all_of(g, c - 1, r, c1 + 1, r + 2, pocket_host(g)) && clear.free(c - 2, r - 3, c1 + 2, r + 2)
}

/// Bolsa en el techo: aire alcanzable debajo (3 de alto) con suelo. Se abre
/// con el Super Taladro hacia arriba.
fn fits_ceiling(g: &Gen, reach: &[bool], clear: &Clearance, c: i32, r: i32) -> bool {
    let ok_below = (1..=3).all(|k| open_air(g.get(c, r + k)) && at(g, reach, c, r + k))
        && is_solid(g.get(c, r + 4));
    ok_below && all_of(g, c - 1, r - 3, c + 1, r, pocket_host(g)) && clear.free(c - 2, r - 4, c + 2, r + 4)
}

/// Bolsa en una pared a la altura del suelo (2 de alto). Se abre con el dash.
fn fits_wall(g: &Gen, reach: &[bool], clear: &Clearance, c: i32, r: i32) -> Option<i32> {
    [1i32, -1].into_iter().find(|&dir| {
        let front = c - dir;
        let ok_front = (0..2).all(|k| open_air(g.get(front, r + k)) && at(g, reach, front, r + k))
            && is_solid(g.get(front, r + 2));
        // Bloque de 3 de fondo x 2 de alto, con anillo de roca común
        let (b0, b1) = if dir > 0 { (c, c + 3) } else { (c - 3, c) };
        ok_front && all_of(g, b0, r - 1, b1, r + 2, pocket_host(g)) && clear.free(b0 - 2, r - 3, b1 + 2, r + 3)
    })
}

fn put_pocket(g: &mut Gen, c: i32, r: i32, p: Pocket) {
    match p {
        Pocket::Floor { wide } => {
            for cc in c..=(if wide { c + 1 } else { c }) {
                g.set(cc, r, tile::VEIN);
                g.set(cc, r + 1, tile::GEM_VEIN);
            }
        }
        Pocket::Ceiling => {
            g.set(c, r, tile::VEIN);
            g.set(c, r - 1, tile::GEM_VEIN);
            g.set(c, r - 2, tile::GEM_VEIN);
        }
        Pocket::Wall { dir } => {
            for k in 0..2 {
                g.set(c, r + k, tile::VEIN);
                g.set(c + dir, r + k, tile::GEM_VEIN);
                g.set(c + 2 * dir, r + k, tile::GEM_VEIN);
            }
        }
    }
}

/// Bolsas de vetas repartidas por el mapa, siempre rodeadas de roca común.
/// Primero se anotan todos los lugares posibles; luego se eligen columnas al
/// azar (fijo por reino) para que cada isla o pared no tenga la bolsa en el
/// mismo sitio, y se alternan suelos, techos y paredes. De varias tiradas se
/// queda la que reparte más bolsas.
fn place_pockets(g: &mut Gen, reach: &[bool], clear: &Clearance, placed: Vec<i32>) {
    let (cols, rows) = (g.cols(), g.rows());
    // Por columna: el primer lugar donde cabe cada forma
    let mut spots: Vec<(i32, Vec<(i32, Pocket)>)> = Vec::new();
    for c in 4..(cols - 6) {
        if placed.iter().any(|&p| (p - c).abs() < POCKET_GAP) {
            continue;
        }
        let mut here: Vec<(i32, Pocket)> = Vec::new();
        if let Some((r, dir)) = (3..rows - 4).find_map(|r| fits_wall(g, reach, clear, c, r).map(|d| (r, d))) {
            here.push((r, Pocket::Wall { dir }));
        }
        if let Some(r) = (3..rows - 4).find(|&r| fits_floor(g, reach, clear, c, r, false)) {
            let wide = fits_floor(g, reach, clear, c, r, true);
            here.push((r, Pocket::Floor { wide }));
        }
        if let Some(r) = (3..rows - 4).find(|&r| fits_ceiling(g, reach, clear, c, r)) {
            here.push((r, Pocket::Ceiling));
        }
        if !here.is_empty() {
            spots.push((c, here));
        }
    }
    let mut best: Vec<(i32, i32, Pocket)> = Vec::new();
    for _ in 0..6 {
        // Orden al azar de las columnas (Fisher-Yates)
        let mut order: Vec<usize> = (0..spots.len()).collect();
        for i in (1..order.len()).rev() {
            let j = g.rng.range(0, i as i32) as usize;
            order.swap(i, j);
        }
        let mut chosen: Vec<(i32, i32, Pocket)> = Vec::new();
        let mut used = [0usize; 3];
        for &k in &order {
            if chosen.len() >= MAX_POCKETS {
                break;
            }
            let (c, here) = &spots[k];
            if chosen.iter().any(|&(p, _, _)| (p - c).abs() < POCKET_GAP) {
                continue;
            }
            // La forma menos usada hasta ahora (en el empate, al azar)
            let kind = |p: &Pocket| match p {
                Pocket::Wall { .. } => 0,
                Pocket::Floor { .. } => 1,
                Pocket::Ceiling => 2,
            };
            let least = here.iter().map(|(_, p)| used[kind(p)]).min().unwrap_or(0);
            let options: Vec<&(i32, Pocket)> = here.iter().filter(|(_, p)| used[kind(p)] == least).collect();
            let &(r, mut p) = options[g.rng.range(0, options.len() as i32 - 1) as usize];
            // No todas las bolsas anchas: una de cada dos
            if let Pocket::Floor { wide: true } = p {
                p = Pocket::Floor { wide: g.rng.chance(0.5) };
            }
            used[kind(&p)] += 1;
            chosen.push((*c, r, p));
        }
        if chosen.len() > best.len() {
            best = chosen;
        }
    }
    for (c, r, p) in best {
        put_pocket(g, c, r, p);
    }
}

/// Agrega las vetas al mundo ya terminado.
pub fn add(w: RealmWorld) -> RealmWorld {
    let seed = 0x7E7A_0000 ^ w.realm as u32;
    let mut g = Gen {
        w,
        rng: Rng::new(seed),
    };
    let info = realm_veins(g.w.realm);
    let reach = flood(&g.w, walkable_eventually);
    let mut clear = Clearance::new(&g.w);
    let start_c = ((g.w.player.x + g.w.player.w * 0.5) / TS).floor() as i32;
    let start_r = ((g.w.player.y + g.w.player.h) / TS).round() as i32;
    let mut placed = Vec::new();
    // La cueva, lo más cerca posible a unas pantallas del punto de partida
    if let Some((c, s)) = find_cave(&g, &reach, &clear, start_c + 22) {
        build_cave(&mut g, c, s);
        clear.mark(c - CAVE_HALF - 3, s - 4, c + CAVE_HALF + 3, s + PLUG_DEPTH + CAVE_H + 2);
        placed.push(c);
    } else if let Some((c, s)) = find_slab_cave(&g, &reach, &clear, start_c + 18) {
        build_slab_cave(&mut g, c, s);
        clear.mark(c - CAVE_HALF - 3, s - 4, c + CAVE_HALF + 3, s + 6);
        placed.push(c);
    }
    // La Minera, en la aldea del inicio
    if let Some((c, s)) = find_spot(&g, &reach, &clear, start_c + 9, start_r) {
        g.npc(
            NpcKind::Miner,
            info.miner,
            c,
            s,
            &info.lines,
            &[(ShopKind::VeinSense, 30), (ShopKind::WideDrill, 60)],
        );
        clear.mark(c - 2, s - 3, c + 2, s);
    }
    place_pockets(&mut g, &reach, &clear, placed);
    g.w
}
