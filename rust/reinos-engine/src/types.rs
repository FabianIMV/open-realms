// ============================================================================
// REINOS ABIERTOS 3.0 (Rust) - Tipos del motor
// Un único motor Rust que corre nativo (iOS staticlib) y en Expo Go (wasm2js).
// ============================================================================

pub const TS: f32 = 32.0;
pub const EXPLORE_CELL: usize = 4;
pub const MAX_HP_CAP: i32 = 12;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RealmId {
    Roots = 0,
    Ink = 1,
    Magnet = 2,
    Storm = 3,
    Clock = 4,
    Music = 5,
    Ice = 6,
    Volcano = 7,
    Mirror = 8,
    Bubble = 9,
    Lantern = 10,
    Garden = 11,
    Observatory = 12,
    Workshop = 13,
    Dunes = 14,
    Dreams = 15,
    Fireworks = 16,
    Railway = 17,
    Tides = 18,
    Seasons = 19,
    Globe = 20,
    Bamboo = 21,
    Manor = 22,
    Temple = 23,
    Reverie = 24,
    Halls = 25,
    Cartridge = 26,
    Plaza = 27,
    Fair = 28,
    Flipper = 29,
    Highlands = 30,
    Theater = 31,
    Foundry = 32,
    Savanna = 33,
    Apiary = 34,
    Caldera = 35,
    Citadel = 36,
    Alchemy = 37,
    Yarn = 38,
    Post = 39,
    Fossil = 40,
}

/// Number of realms (R-1 to R-41)
pub const REALM_COUNT: usize = 41;

impl RealmId {
    pub fn from_index(idx: usize) -> Self {
        match idx % REALM_COUNT {
            0 => RealmId::Roots,
            1 => RealmId::Ink,
            2 => RealmId::Magnet,
            3 => RealmId::Storm,
            4 => RealmId::Clock,
            5 => RealmId::Music,
            6 => RealmId::Ice,
            7 => RealmId::Volcano,
            8 => RealmId::Mirror,
            9 => RealmId::Bubble,
            10 => RealmId::Lantern,
            11 => RealmId::Garden,
            12 => RealmId::Observatory,
            13 => RealmId::Workshop,
            14 => RealmId::Dunes,
            15 => RealmId::Dreams,
            16 => RealmId::Fireworks,
            17 => RealmId::Railway,
            18 => RealmId::Tides,
            19 => RealmId::Seasons,
            20 => RealmId::Globe,
            21 => RealmId::Bamboo,
            22 => RealmId::Manor,
            23 => RealmId::Temple,
            24 => RealmId::Reverie,
            25 => RealmId::Halls,
            26 => RealmId::Cartridge,
            27 => RealmId::Plaza,
            28 => RealmId::Fair,
            29 => RealmId::Flipper,
            30 => RealmId::Highlands,
            31 => RealmId::Theater,
            32 => RealmId::Foundry,
            33 => RealmId::Savanna,
            34 => RealmId::Apiary,
            35 => RealmId::Caldera,
            36 => RealmId::Citadel,
            37 => RealmId::Alchemy,
            38 => RealmId::Yarn,
            39 => RealmId::Post,
            _ => RealmId::Fossil,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            RealmId::Roots => "roots",
            RealmId::Ink => "ink",
            RealmId::Magnet => "magnet",
            RealmId::Storm => "storm",
            RealmId::Clock => "clock",
            RealmId::Music => "music",
            RealmId::Ice => "ice",
            RealmId::Volcano => "volcano",
            RealmId::Mirror => "mirror",
            RealmId::Bubble => "bubble",
            RealmId::Lantern => "lantern",
            RealmId::Garden => "garden",
            RealmId::Observatory => "observatory",
            RealmId::Workshop => "workshop",
            RealmId::Dunes => "dunes",
            RealmId::Dreams => "dreams",
            RealmId::Fireworks => "fireworks",
            RealmId::Railway => "railway",
            RealmId::Tides => "tides",
            RealmId::Seasons => "seasons",
            RealmId::Globe => "globe",
            RealmId::Bamboo => "bamboo",
            RealmId::Manor => "manor",
            RealmId::Temple => "temple",
            RealmId::Reverie => "reverie",
            RealmId::Halls => "halls",
            RealmId::Cartridge => "cartridge",
            RealmId::Plaza => "plaza",
            RealmId::Fair => "fair",
            RealmId::Flipper => "flipper",
            RealmId::Highlands => "highlands",
            RealmId::Theater => "theater",
            RealmId::Foundry => "foundry",
            RealmId::Savanna => "savanna",
            RealmId::Apiary => "apiary",
            RealmId::Caldera => "caldera",
            RealmId::Citadel => "citadel",
            RealmId::Alchemy => "alchemy",
            RealmId::Yarn => "yarn",
            RealmId::Post => "post",
            RealmId::Fossil => "fossil",
        }
    }
}

pub mod tile {
    pub const AIR: u8 = 0;
    pub const DIRT: u8 = 1;
    pub const STONE: u8 = 2;
    pub const BEDROCK: u8 = 3;
    pub const GRASS: u8 = 4;
    pub const ORE: u8 = 5;
    pub const CRYSTAL: u8 = 6;
    pub const NIGHT_PLAT: u8 = 7;
    pub const VINE: u8 = 8;
    pub const CLOUD: u8 = 9;
    pub const ROCK: u8 = 10;
    pub const WATER: u8 = 11;
    pub const MAGNET_RED: u8 = 12;
    pub const MAGNET_BLUE: u8 = 13;
    pub const SPIKES: u8 = 14;
    pub const METAL: u8 = 15;
    pub const PLANK: u8 = 16;
    pub const CORAL: u8 = 17;
    pub const INK_SEA: u8 = 18;
    pub const ROOT: u8 = 19;
    pub const MUSHROOM: u8 = 20;
    pub const CRACKED: u8 = 21;
    pub const LEAVES: u8 = 22;
    pub const SAND: u8 = 23;
    pub const BRICK: u8 = 24;
    pub const GLASS: u8 = 25;
    pub const PIPE: u8 = 26;
    pub const KELP: u8 = 27;
    /// Bloque construido por el jugador (caja de madera en R-2)
    pub const BUILT: u8 = 28;
    /// Anillo de gancho (no sólido): punto de agarre para columpiarse (R-4)
    pub const ANCHOR: u8 = 29;
    /// Mármol de la ciudadela celeste (sólido)
    pub const MARBLE: u8 = 30;
    /// Mar de nubes de tormenta: dañino, devuelve al último suelo seguro
    pub const CLOUD_SEA: u8 = 31;
    /// Nube frágil: se desmorona al pisarla y reaparece
    pub const CRUMBLE: u8 = 32;
    /// Latón de la relojería (sólido)
    pub const BRASS: u8 = 33;
    /// Placa de presión: abre compuertas mientras alguien (tú o tu eco) la pisa
    pub const PLATE: u8 = 34;
    /// Compuerta cerrada (sólida) y abierta (se atraviesa)
    pub const GATE: u8 = 35;
    pub const GATE_OPEN: u8 = 36;
    /// Cintas transportadoras (sólidas): arrastran a la derecha / izquierda
    pub const BELT_R: u8 = 37;
    pub const BELT_L: u8 = 38;
    /// R-6: bloques del compás. Rojos sólidos en la fase 0, azules en la fase 1
    pub const BEAT_RED: u8 = 39;
    pub const BEAT_RED_OFF: u8 = 40;
    pub const BEAT_BLUE: u8 = 41;
    pub const BEAT_BLUE_OFF: u8 = 42;
    /// Tambor (sólido): rebota muy alto al pisarlo
    pub const DRUM: u8 = 43;
    // 44 queda libre: chr(48 + 44) es la barra invertida y rompería el JSON
    /// Tecla de piano (sólida): suena una nota distinta en cada tecla
    pub const PIANO: u8 = 45;
    /// Campana (sólida): suena al darle con una nota (X)
    pub const BELL: u8 = 46;
    /// Hielo de glaciar (sólido y resbaladizo)
    pub const ICE: u8 = 47;
    /// Nieve compacta (sólida)
    pub const SNOW: u8 = 48;
    /// Agua congelada con X (sólida, resbaladiza; el fuego la derrite)
    pub const FROZEN: u8 = 49;
    /// Muro de hielo grueso: el fuego (Y) lo derrite
    pub const ICE_WALL: u8 = 50;
    /// Brasero (sólido): se enciende con el fuego (Y)
    pub const BRAZIER: u8 = 51;
    /// Lava (R-8): quema y te devuelve al último suelo seguro
    pub const LAVA: u8 = 52;
    /// Veta perforable (3.11): material blando puesto a propósito en cada reino.
    /// La rompen el Super Taladro, el pisotón y el taladro de mano.
    pub const VEIN: u8 = 53;
    /// Veta de gemas (3.11): como la veta, pero suelta orbes al romperse
    pub const GEM_VEIN: u8 = 54;
    /// Espejo de azogue (R-9): sólido; sobre su cara se abren los portales
    /// Sol (X) y Luna (Y)
    pub const MIRROR: u8 = 55;
    /// Jabón (R-10): suelo sólido y resbaladizo, como el hielo
    pub const SOAP: u8 = 56;
    /// Burbujero (R-10): sólido e indestructible; suelta una pompa que sube y
    /// te lleva montado
    pub const VENT: u8 = 57;
    /// Bloque de luz (R-11) encendido: plataforma (se pisa desde arriba y se
    /// atraviesa desde abajo) mientras un farol lo alumbra
    pub const LUMEN: u8 = 58;
    /// Bloque de luz apagado: un contorno que se atraviesa
    pub const LUMEN_OFF: u8 = 59;
    /// Bloque de sombra (R-11): sólido en la oscuridad
    pub const UMBRA: u8 = 60;
    /// Bloque de sombra disuelto por la luz de un farol: se atraviesa
    pub const UMBRA_OFF: u8 = 61;
    /// Ratonera (R-12): rejilla de madera con agujeritos. Sólida, salvo para
    /// el jugador diminuto, que pasa por ella
    pub const RATONERA: u8 = 62;
    /// Hoja (R-12): sólo aguanta al jugador diminuto (se pisa desde arriba);
    /// a los demás se les dobla y la atraviesan
    pub const HOJA: u8 = 63;
    /// Galleta gigante (R-12): sólida; el jugador gigante la hace migas
    pub const GALLETA: u8 = 64;
    /// Zarza (R-12): espinas que se atraviesan pero pinchan; el gigante las
    /// pisotea y las aplasta
    pub const ZARZA: u8 = 65;
    /// Placa de gravedad (R-13): sólida; al pisarla (desde el suelo o desde el
    /// techo) tu gravedad se invierte
    pub const GRAV_PAD: u8 = 66;
    /// Roca de meteorito (R-13): sólida; se rompe si caes sobre ella con
    /// mucha fuerza, hacia abajo o hacia arriba
    pub const METEOR: u8 = 67;
    /// Cuarzo estelar (R-13): cristales que se atraviesan pero cortan
    pub const QUARTZ: u8 = 68;
    /// Vidrio de cúpula (R-13): sólido; deja ver las estrellas
    pub const DOME: u8 = 69;
    /// Hoja de papel (R-14): sólida; las tijeras (X) la recortan y se lleva
    /// encima; con Y se pega donde apuntas
    pub const PAPER: u8 = 70;
    /// Cartón (R-14): sólido; las tijeras no lo cortan
    pub const CARDBOARD: u8 = 71;
    /// Pliegue (R-14): sólido hasta que lo pisas un rato; entonces se dobla
    pub const FOLD: u8 = 72;
    /// Pliegue doblado (R-14): se atraviesa; al rato se vuelve a estirar
    pub const FOLD_BENT: u8 = 73;
    /// Arena suelta (R-15): sólida, pero cae si no tiene nada debajo y se
    /// desliza por los costados hasta formar montones. La pala (X) la cava
    pub const DUNE: u8 = 74;
    /// Arenas movedizas (R-15): se atraviesan, pero te hunden despacio. La
    /// arena que cae encima las rellena
    pub const QUICKSAND: u8 = 75;
    /// Arenisca (R-15): sólida y quieta; la pala no la cava
    pub const SANDSTONE: u8 = 76;
    /// Almohada (R-16): sólida y mullida; al caer encima rebotas más alto
    /// cuanto más rápido caes (con salto, todavía más)
    pub const PILLOW: u8 = 77;
    /// Espinas de pesadilla (R-16): sólidas y pinchan. La canción de cuna (X)
    /// las calma y las vuelve flores de sueño
    pub const NIGHTMARE: u8 = 78;
    /// Flor de sueño (R-16): plataforma que se atraviesa desde abajo
    pub const DREAM_FLOWER: u8 = 79;
    /// Sueño (R-16): la nube donde duerme un bicho arrullado. Es sólida mientras
    /// duerme; al despertar desaparece
    pub const DOZE: u8 = 80;
    // 81: libre
    /// Mecha (R-17): cordón trenzado que se pisa desde arriba (plataforma).
    /// Una chispa (X) la enciende y el fuego corre por toda la mecha
    pub const FUSE: u8 = 82;
    /// Mecha encendida (R-17): quema al tocarla y al rato se consume
    pub const FUSE_LIT: u8 = 83;
    /// Caja de pólvora (R-17): sólida; explota con el fuego, una chispa o un
    /// cohete, y hace explotar a las cajas vecinas
    pub const POWDER: u8 = 84;
    /// Mortero (R-17): sólido e indestructible. Cuando el fuego de una mecha lo
    /// alcanza, dispara: si estás parado encima te lanza por los aires
    pub const MORTAR: u8 = 85;
    /// Brasa de cohete (R-17): plataforma que deja la palmera de un cohete (Y)
    /// y se apaga a los pocos segundos
    pub const EMBER: u8 = 86;
    /// Lona de carpa (R-17): sólida, a rayas
    pub const TENT: u8 = 87;
    /// Riel (R-18): vía de tren que se pisa desde arriba (plataforma). Sobre
    /// ella, Y te sube a una vagoneta que corre sola por los rieles
    pub const RAIL: u8 = 88;
    /// Aguja recta (R-18): un riel con palanca. X la pone en subida
    pub const SWITCH: u8 = 89;
    /// Aguja en subida (R-18): la vagoneta que pasa por encima sale lanzada
    /// hacia arriba (y la Locomotora descarrila). X la vuelve a poner recta
    pub const SWITCH_UP: u8 = 90;
    /// Tope (R-18): sólido e indestructible; la vagoneta rebota y vuelve
    pub const BUMPER: u8 = 91;
    /// Carbón (R-18): bloque sólido que sólo rompe una vagoneta lanzada
    pub const COAL: u8 = 92;
    /// Riel tendido (R-18): el que tiendes tú con X desde el final de una vía
    pub const LAID_RAIL: u8 = 93;
    /// Caballete (R-18): andamio de madera bajo los viaductos; se atraviesa
    pub const TRESTLE: u8 = 94;
    /// Balsa (R-19): plataforma de madera que flota sobre el agua y sube y
    /// baja con la marea (te lleva con ella)
    pub const RAFT: u8 = 95;
    /// Almeja gigante cerrada (R-19): sólida. Sólo se abre bajo el agua
    pub const CLAM: u8 = 96;
    /// Almeja gigante abierta (R-19): sumergida, se cruza nadando
    pub const CLAM_OPEN: u8 = 97;
    /// Casco de barco (R-19): madera mojada, sólida e indestructible
    pub const HULL: u8 = 98;
    /// Capullo (R-20): flor cerrada; se atraviesa. En primavera se abre
    pub const BUD: u8 = 99;
    /// Flor abierta (R-20): plataforma que se atraviesa desde abajo; sólo
    /// en primavera
    pub const BLOOM: u8 = 100;
    /// Copa frondosa (R-20): hojas que se pisan, sólo en verano
    pub const CANOPY: u8 = 101;
    /// Rama pelada (R-20): la copa fuera del verano; se atraviesa
    pub const BOUGH: u8 = 102;
    /// Montón de hojas (R-20): sólido y mullido, sólo en otoño; al caer
    /// encima rebotas muy alto
    pub const LEAF_PILE: u8 = 103;
    /// Corteza (R-20): tronco de los robles, sólido e indestructible
    pub const BARK: u8 = 104;
    /// Gift box (R-21): solid and unbreakable. When the snow globe is tilted
    /// it slides downhill one cell at a time and falls into gaps
    pub const GIFT: u8 = 105;
    /// Gingerbread (R-21): walls of the bakery and the houses, solid
    pub const GINGER: u8 = 106;
    /// Bamboo stalk (R-22): solid. Water it (X) and it grows; cut it (Y) and
    /// it falls over as a bridge
    pub const BAMBOO: u8 = 107;
    /// Bamboo shoot (R-22): a sprout you can walk through. Water it and it
    /// grows into a stalk (and lifts you if you stand on it)
    pub const SHOOT: u8 = 108;
    /// Fallen bamboo (R-22): a bridge you can stand on and pass through from
    /// below
    pub const BRIDGE: u8 = 109;
    /// Haunted wall (R-23): solid, but a ghost (X) drifts right through it
    pub const HAUNTED: u8 = 110;
    /// Ectoplasm (R-23): a ghostly ledge. Only a ghost can stand on it;
    /// anything solid falls through
    pub const SPIRIT: u8 = 111;
    /// Heavy plate (R-23): a floor plate only a suit of armor is heavy enough
    /// to press. Pressed, it opens its iron gate for good
    pub const HEAVY_PLATE: u8 = 112;
    /// Pressed heavy plate (R-23): solid floor
    pub const HEAVY_DOWN: u8 = 113;
    /// Iron gate (R-23): a solid portcullis, raised by its heavy plate
    pub const IRON_GATE: u8 = 114;
    /// Raised iron gate (R-23): you walk under it
    pub const GATE_UP: u8 = 115;
    /// Temple wall (R-24): solid sandstone. Age it (Y) and it crumbles into
    /// rubble
    pub const RUIN: u8 = 116;
    /// Rubble (R-24): a crumbled wall you walk through. Rewind it (X) and it
    /// stands up again as a wall
    pub const RUBBLE: u8 = 117;
    /// Plank bridge (R-24): you stand on it and jump through it from below.
    /// Age it (Y) and it rots away
    pub const PLANKS: u8 = 118;
    /// Rotten planks (R-24): they hold nothing up. Rewind them (X) and the
    /// bridge is new again
    pub const ROTTEN: u8 = 119;
    /// Sapling (R-24): a sprout you walk through. Age it (Y) and it grows
    /// into a tree (and again, into an ancient tree)
    pub const SAPLING: u8 = 120;
    /// Tree trunk (R-24): you walk through it
    pub const TRUNK: u8 = 121;
    /// Tree crown (R-24): leaves you stand on and jump through from below
    pub const CROWN: u8 = 122;
    /// Fossil (R-24): a scarab aged into stone, solid for a while
    pub const FOSSIL: u8 = 123;
    /// Checkerboard tiles (R-25): solid pastel floor
    pub const CHECKER: u8 = 124;
    /// Dream step (R-25) while your eyes are open: a faint outline you walk
    /// through. Close your eyes (X) and it's solid
    pub const DREAM_FAINT: u8 = 125;
    /// Dream step (R-25) while your eyes are closed: solid
    pub const DREAM_SOLID: u8 = 126;
    /// Waking wall (R-25) while your eyes are open: solid. Close your eyes
    /// (X) and it fades away
    pub const WAKE_SOLID: u8 = 127;
    /// Waking wall (R-25) while your eyes are closed: you walk through it
    pub const WAKE_FAINT: u8 = 128;
    /// Damp beige carpet (R-26): the floor of the Humming Halls
    pub const CARPET: u8 = 129;
    /// Office wall (R-26): yellow wallpaper, with drop-ceiling tiles where
    /// there's a room under it
    pub const HALL_WALL: u8 = 130;
    /// A seam in the wallpaper (R-26): a hairline crack that's really a
    /// hidden doorway. Chalk a door on it (Y) and it opens
    pub const SEAM: u8 = 131;
    /// An opened seam (R-26): a chalk-outlined doorway you walk through
    pub const SEAM_OPEN: u8 = 132;
    /// Filing cabinet (R-26): solid. While the lights are off it shuffles
    /// across the floor towards you
    pub const CABINET: u8 = 133;
    /// White pool tiles (R-26): the floors and edges of the Pool Rooms
    pub const POOL_TILE: u8 = 134;
    /// Corrupted ground (R-27): the floor of the cartridge, in stripes of a
    /// palette that slipped
    pub const GLITCH_GROUND: u8 = 135;
    /// Missing texture (R-27): a magenta-and-black checker block, solid
    pub const MISSING: u8 = 136;
    /// Data brick (R-27): a plain solid data block. Y next to it copies it
    pub const DATA_BRICK: u8 = 137;
    /// Bounce byte (R-27): a springy data block that launches you up high
    pub const BOUNCE_BYTE: u8 = 138;
    /// Heavy byte (R-27): a dense data block. Copied and pasted in mid-air,
    /// it falls, presses the byte plates and crushes critters
    pub const HEAVY_BYTE: u8 = 139;
    /// The pasted copies (R-27): at most 3 at a time, never saved
    pub const PASTE_BRICK: u8 = 140;
    pub const PASTE_BOUNCE: u8 = 141;
    pub const PASTE_HEAVY: u8 = 142;
    /// A static pit (R-27): it stings and sends you back to safe ground.
    /// Bridge it with pasted bricks
    pub const STATIC: u8 = 143;
    /// Byte plate (R-27): only the weight of a heavy byte presses it, and
    /// it opens its corrupted gate for good
    pub const BYTE_PLATE: u8 = 144;
    pub const PLATE_DOWN: u8 = 145;
    /// Corrupted gate (R-27): a wall of scrambled pixels, opened by its plate
    pub const GLITCH_GATE: u8 = 146;
    /// The Checksum Altar (R-27): paste a shard of the Fragmented Sprite here
    pub const ALTAR: u8 = 147;
    /// Checkered marble floor (R-28): the floors of Dusk Plaza
    pub const PLAZA_FLOOR: u8 = 148;
    /// Pastel wall (R-28): the walls, slabs and decks of the mall
    pub const PLAZA_WALL: u8 = 149;
    /// Escalator steps (R-28). The name says how the stairs rise (R: up to
    /// the right, L: up to the left) and which way they run by default (U:
    /// up, D: down). X flips every escalator in the realm at once
    pub const ESC_UR: u8 = 150;
    pub const ESC_UL: u8 = 151;
    pub const ESC_DR: u8 = 152;
    pub const ESC_DL: u8 = 153;
    /// Moving walkways (R-28): flat belts that carry you right or left by
    /// default (X flips them too)
    pub const WALK_R: u8 = 154;
    pub const WALK_L: u8 = 155;
    /// Store shutter (R-28): a rolled-down metal shutter, raised for good by
    /// the cart plate linked to it
    pub const SHUTTER: u8 = 156;
    /// Cart plate (R-28): only a shopping cart that rolls (or drops) onto it
    /// fast enough presses it; you are much too light
    pub const CART_PLATE: u8 = 157;
    pub const CART_PLATE_DOWN: u8 = 158;
    /// Fairground boardwalk (R-29): the candy-striped floors of Bounce Fair
    pub const FAIR_FLOOR: u8 = 159;
    /// Striped tent canvas (R-29): the walls, towers and roofs of the fair
    pub const FAIR_WALL: u8 = 160;
    /// Inflatables (R-29), three stages each: flat (a thin, passable skin),
    /// puffy (a soft solid block) and taut (solid and bouncy). X pumps one
    /// stage up, Y lets one stage of air out. Never saved: they go back to
    /// how the map built them when you travel, respawn or load.
    /// Puffy blocks: they stack into walls and steps
    pub const PUFF_FLAT: u8 = 161;
    pub const PUFF_SOFT: u8 = 162;
    pub const PUFF_TAUT: u8 = 163;
    /// Bounce domes: trampolines set into the floor; the more air, the
    /// higher they throw you
    pub const DOME_FLAT: u8 = 164;
    pub const DOME_SOFT: u8 = 165;
    pub const DOME_TAUT: u8 = 166;
    /// Inflatable tubes: deflated in a gap they leave a pit, inflated they
    /// fill it; at head height, deflate one to crawl under it
    pub const TUBE_FLAT: u8 = 167;
    pub const TUBE_SOFT: u8 = 168;
    pub const TUBE_TAUT: u8 = 169;
    /// Foam balls (R-29): the Ball Pit Lagoon. You sink slowly through them
    /// and can swim back up, and you never run out of air
    pub const BALL_PIT: u8 = 170;
    /// Neon playfield (R-30): the lit floors of Flipper Heights
    pub const FLIP_FLOOR: u8 = 171;
    /// Cabinet side (R-30): the chrome-trimmed walls of the pinball tower
    pub const FLIP_WALL: u8 = 172;
    /// Chrome rail (R-30): the ramps of Flipper Heights; Rail Rollers race
    /// along them
    pub const FLIP_RAIL: u8 = 173;
    /// Drop targets (R-30): standing targets, solid until a steel ball or a
    /// stomp knocks them down (then they lie flat and you pass). A full bank
    /// down opens its gate. Saved (they stay down)
    pub const DROP_TARGET: u8 = 174;
    pub const DROP_DOWN: u8 = 175;
    /// Lit gate (R-30): opens for good when its rollover lanes are all lit
    /// or its bank of drop targets is all down
    pub const FLIP_GATE: u8 = 176;
    /// Sail-bridge of the west wind, lowered (R-31): its windmill lays it
    /// down while the wind blows west. You stand on it and jump through it
    /// from below
    pub const SAIL_WEST: u8 = 177;
    /// Sail-bridge of the west wind, raised (R-31): just air
    pub const SAIL_WEST_UP: u8 = 178;
    /// Sail-bridge of the east wind, lowered (R-31): down while the wind
    /// blows east
    pub const SAIL_EAST: u8 = 179;
    /// Sail-bridge of the east wind, raised (R-31): just air
    pub const SAIL_EAST_UP: u8 = 180;
    /// Updraft vent (R-31): a solid grate. While your pinwheel glider is open
    /// above it, its warm air lifts you
    pub const UPDRAFT: u8 = 181;
    /// Stage boards and the walls of the Shadow Playhouse (R-32)
    pub const STAGE_FLOOR: u8 = 182;
    pub const STAGE_WALL: u8 = 183;
    /// Cardboard prop (R-32): a solid flat of painted scenery. While a lamp
    /// burns it casts a shadow away from it
    pub const PROP: u8 = 184;
    /// Shadow edge (R-32): the top row of a prop's shadow. You stand on it
    /// and jump through it from below; it comes and goes with the lamp
    pub const SHADOW: u8 = 185;
    /// Paper screen, lit (R-32): a wall
    pub const SCREEN: u8 = 186;
    /// Paper screen in shadow (R-32): dark, you walk right through it
    pub const SCREEN_DARK: u8 = 187;
    /// Shadow body (R-32): the rest of a prop's shadow, under its edge. Just
    /// darkness: you move through it
    pub const SHADOW_FILL: u8 = 188;
    /// Foundry floor plates and brick walls (R-33)
    pub const FOUNDRY_FLOOR: u8 = 189;
    pub const FOUNDRY_WALL: u8 = 190;
    /// Gear hub (R-33): a solid brass hub; its rotor's arm turns around it
    pub const HUB: u8 = 191;
    /// Gear arm (R-33): a solid iron arm. X and Y turn every arm a quarter
    /// turn around its hub
    pub const ARM: u8 = 192;
    /// Golden savanna grass and red earth (R-34)
    pub const SAVANNA_GRASS: u8 = 193;
    pub const SAVANNA_DIRT: u8 = 194;
    /// Sun totem (R-34): solid. The boomerang lights it, and it opens its
    /// reed gates for good
    pub const TOTEM: u8 = 195;
    pub const TOTEM_LIT: u8 = 196;
    /// Reed gate (R-34): a solid fence of reeds, opened by its totem
    pub const REED_GATE: u8 = 197;
    /// Rope (R-34): you pass through it; the boomerang cuts it, and what it
    /// held comes down
    pub const ROPE: u8 = 198;
    /// Drawbridge deck (R-34): let down by cutting its rope. You stand on it
    /// and jump through it from below
    pub const DECK: u8 = 199;
    /// Honeycomb floor (R-35): warm hexagonal wax floor
    pub const COMB_FLOOR: u8 = 200;
    /// Smooth beeswax wall (R-35): solid; a Honey Glob (X) coats it into
    /// HONEY_WALL so you can cling and climb up it
    pub const WAX_WALL: u8 = 201;
    /// Honey-coated wax wall (R-35): solid and sticky; cling to its side and
    /// kick straight up
    pub const HONEY_WALL: u8 = 202;
    /// Buzzing bee swarm curtain (R-35): non-solid hazard that stings; a
    /// Smoker Puff (Y) calms it into SWARM_CALM for a while
    pub const SWARM: u8 = 203;
    /// Calmed bees (R-35): drowsy, safe to walk right through until they wake
    pub const SWARM_CALM: u8 = 204;
    /// Hive honey dish (R-35): solid; a Honey Glob (X) fills it into HIVE_FULL
    /// and opens its linked WAX_GATE for good
    pub const HIVE_VALVE: u8 = 205;
    pub const HIVE_FULL: u8 = 206;
    /// Sealed wax gate (R-35): solid; opened for good by its hive dish
    pub const WAX_GATE: u8 = 207;
    /// Dark volcanic reef stone and warm reef sand (R-36)
    pub const CORAL_ROCK: u8 = 208;
    pub const REEF_SAND: u8 = 209;
    /// Hydrothermal vent grate (R-36): solid; when pressure is ON (Y) it
    /// shoots a rising GEYSER_PLUME straight up
    pub const GEYSER_VENT: u8 = 210;
    /// Rising thermal geyser column (R-36): non-solid updraft that lifts you
    pub const GEYSER_PLUME: u8 = 211;
    /// Porous pink coral wall (R-36): solid; your Thermal Jet (X) shatters it
    pub const BRITTLE_CORAL: u8 = 212;
    /// Shell turbine (R-36): solid; your Thermal Jet (X) spins it into
    /// TURBINE_ON and opens its linked REEF_GATE for good
    pub const TURBINE: u8 = 213;
    pub const TURBINE_ON: u8 = 214;
    /// Coral reef gate (R-36): solid; opened for good by its turbine
    pub const REEF_GATE: u8 = 215;
    /// Cathedral limestone (R-37): pale carved stone floors and pillars
    pub const CITADEL_STONE: u8 = 216;
    /// Stained glass (R-37): Ruby (lens 1), Emerald (lens 2), Sapphire (lens 3).
    /// Solid only while its lens is active; otherwise a glowing outline
    pub const RUBY_ON: u8 = 217;
    pub const RUBY_OFF: u8 = 218;
    pub const EMERALD_ON: u8 = 219;
    pub const EMERALD_OFF: u8 = 220;
    pub const SAPPHIRE_ON: u8 = 221;
    pub const SAPPHIRE_OFF: u8 = 222;
    /// Prism pedestal (R-37): solid; a Prism Ray (Y) lights it into PRISM_LIT
    /// and opens its linked CRYSTAL_GATE for good
    pub const PRISM_LOCK: u8 = 223;
    pub const PRISM_LIT: u8 = 224;
    /// Crystal barrier gate (R-37): solid; opened for good by its pedestal
    pub const CRYSTAL_GATE: u8 = 225;
    /// Alchemist's cellar walls and flagstone floor (R-38)
    pub const CELLAR_STONE: u8 = 226;
    pub const CELLAR_FLOOR: u8 = 227;
    /// Bubbling acid vat (R-38): non-solid hazard; a Transmute Flask (X)
    /// crystallizes the surface into solid walkable SALT_CRUST
    pub const ACID_POOL: u8 = 228;
    /// Transmuted salt crust (R-38): solid sparkling floor over acid
    pub const SALT_CRUST: u8 = 229;
    /// Bronze cauldron (R-38): solid; a Transmute Flask (X) lights it into
    /// CAULDRON_LIT and opens its linked RUNE_GATE for good
    pub const CAULDRON: u8 = 230;
    pub const CAULDRON_LIT: u8 = 231;
    /// Rune-etched cellar gate (R-38): solid; opened for good by its cauldron
    pub const RUNE_GATE: u8 = 232;
    // 3.53: tiles shared by the realms from R-39 on (the client draws them in
    // each realm's own way). Reuse them before adding a new id: only a few
    // are left (the ids are one byte)
    /// Ground and rock of the realm
    pub const REALM_TOP: u8 = 233;
    pub const REALM_WALL: u8 = 234;
    /// Hazard sea of the realm: dye (R-39), glue (R-40), tar (R-41, Nub wades it)
    pub const REALM_SEA: u8 = 235;
    /// A lock: the realm's tool turns it into LOCK_LIT and its gate opens for
    /// good. Thread knob (R-39), parcel scale (R-40), bone chime (R-41)
    pub const LOCK: u8 = 236;
    pub const LOCK_LIT: u8 = 237;
    pub const LOCK_GATE: u8 = 238;
    /// R-39: a knitted bridge (one-way) and a scarf you climb. Never saved
    pub const KNIT: u8 = 239;
    pub const SCARF: u8 = 240;
    /// R-39: a peg the scarf hangs from, and a loose-knit wall a pull unravels
    pub const PEG: u8 = 241;
    pub const LOOSE: u8 = 242;
    /// R-40: a mail slot: solid for you, but stamps fly through
    pub const SLOT: u8 = 243;
    /// R-41: a boulder only Nub's charge can smash
    pub const BOULDER: u8 = 244;
    pub const COUNT: u8 = 245;
}

pub fn is_solid(t: u8) -> bool {
    !matches!(
        t,
        tile::AIR
            | tile::SHADOW
            | tile::SHADOW_FILL
            | tile::SCREEN_DARK
            | tile::ROPE
            | tile::DECK
            | tile::SWARM
            | tile::SWARM_CALM
            | tile::GEYSER_PLUME
            | tile::RUBY_OFF
            | tile::EMERALD_OFF
            | tile::SAPPHIRE_OFF
            | tile::ACID_POOL
            | tile::REALM_SEA
            | tile::KNIT
            | tile::SCARF
            | tile::PEG
            | tile::VINE
            | tile::WATER
            | tile::KELP
            | tile::CLOUD
            | tile::PLANK
            | tile::NIGHT_PLAT
            | tile::FLIP_RAIL
            | tile::SPIKES
            | tile::INK_SEA
            | tile::LAVA
            | tile::STATIC
            | tile::LEAVES
            | tile::ANCHOR
            | tile::CLOUD_SEA
            | tile::GATE_OPEN
            | tile::BEAT_RED_OFF
            | tile::BEAT_BLUE_OFF
            | tile::LUMEN
            | tile::LUMEN_OFF
            | tile::UMBRA_OFF
            | tile::HOJA
            | tile::ZARZA
            | tile::QUARTZ
            | tile::FOLD_BENT
            | tile::QUICKSAND
            | tile::DREAM_FLOWER
            | tile::FUSE
            | tile::FUSE_LIT
            | tile::EMBER
            | tile::RAIL
            | tile::SWITCH
            | tile::SWITCH_UP
            | tile::LAID_RAIL
            | tile::TRESTLE
            | tile::RAFT
            | tile::CLAM_OPEN
            | tile::BUD
            | tile::BLOOM
            | tile::CANOPY
            | tile::SHOOT
            | tile::BRIDGE
            | tile::BOUGH
            | tile::SPIRIT
            | tile::GATE_UP
            | tile::RUBBLE
            | tile::PLANKS
            | tile::ROTTEN
            | tile::SAPLING
            | tile::TRUNK
            | tile::CROWN
            | tile::DREAM_FAINT
            | tile::WAKE_FAINT
            | tile::SEAM_OPEN
            | tile::PUFF_FLAT
            | tile::DOME_FLAT
            | tile::TUBE_FLAT
            | tile::BALL_PIT
            | tile::DROP_DOWN
            | tile::SAIL_WEST
            | tile::SAIL_WEST_UP
            | tile::SAIL_EAST
            | tile::SAIL_EAST_UP
    )
}

/// R-18: casillas de vía por donde corre la vagoneta
pub fn is_rail(t: u8) -> bool {
    matches!(t, tile::RAIL | tile::SWITCH | tile::SWITCH_UP | tile::LAID_RAIL)
}

/// R-11: casillas que cambian con la luz de los faroles
pub fn is_light_tile(t: u8) -> bool {
    matches!(t, tile::LUMEN | tile::LUMEN_OFF | tile::UMBRA | tile::UMBRA_OFF)
}

/// Suelo firme y quieto (sin derrumbes, cintas, rebotes ni bloques que cambian):
/// sirve para la arena de los Desafíos de Combate.
pub fn is_stable_ground(t: u8) -> bool {
    matches!(
        t,
        tile::DIRT
            | tile::STONE
            | tile::BEDROCK
            | tile::GRASS
            | tile::ORE
            | tile::CRYSTAL
            | tile::ROCK
            | tile::METAL
            | tile::CORAL
            | tile::ROOT
            | tile::SAND
            | tile::BRICK
            | tile::MARBLE
            | tile::BRASS
            | tile::ICE
            | tile::SNOW
            | tile::MIRROR
            | tile::SOAP
            | tile::VENT
            | tile::CARDBOARD
            | tile::SANDSTONE
            | tile::TENT
            | tile::RAIL
            | tile::BUMPER
            | tile::CHECKER
            | tile::CARPET
            | tile::HALL_WALL
            | tile::POOL_TILE
            | tile::GLITCH_GROUND
            | tile::MISSING
            | tile::PLAZA_FLOOR
            | tile::PLAZA_WALL
            | tile::FAIR_FLOOR
            | tile::FAIR_WALL
            | tile::FLIP_FLOOR
            | tile::FLIP_WALL
            | tile::FLIP_RAIL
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

/// Suelos donde se patina (R-7)
pub fn is_slippery(t: u8) -> bool {
    t == tile::ICE || t == tile::FROZEN || t == tile::SOAP
}

/// Mares dañinos (tinta, nubes de tormenta): dañan y devuelven a suelo seguro.
pub fn is_hazard_sea(t: u8) -> bool {
    t == tile::INK_SEA
        || t == tile::CLOUD_SEA
        || t == tile::LAVA
        || t == tile::STATIC
        || t == tile::ACID_POOL
        || t == tile::REALM_SEA
}

pub fn is_one_way(t: u8, is_night: bool) -> bool {
    t == tile::CLOUD
        || t == tile::PLANK
        || t == tile::LEAVES
        || t == tile::LUMEN
        || t == tile::DREAM_FLOWER
        || t == tile::FUSE
        || t == tile::FUSE_LIT
        || t == tile::EMBER
        || is_rail(t)
        || t == tile::RAFT
        || t == tile::BLOOM
        || t == tile::CANOPY
        || t == tile::BRIDGE
        || t == tile::PLANKS
        || t == tile::CROWN
        || t == tile::FLIP_RAIL
        || t == tile::SAIL_WEST
        || t == tile::SAIL_EAST
        || t == tile::SHADOW
        || t == tile::DECK
        || t == tile::KNIT
        || (t == tile::NIGHT_PLAT && is_night)
}

/// What Rumbo climbs with ▲ and ▼: vines, and the scarves of R-39
pub fn is_climbable(t: u8) -> bool {
    t == tile::VINE || t == tile::SCARF
}

pub fn is_water(t: u8) -> bool {
    t == tile::WATER || t == tile::KELP || t == tile::CLAM_OPEN
}

pub fn magnet_polarity(t: u8) -> i8 {
    match t {
        tile::MAGNET_RED => 1,
        tile::MAGNET_BLUE => -1,
        _ => 0,
    }
}

/// Dureza para el taladro (golpes necesarios). i32::MAX = indestructible.
/// Golpes de taladro que aguanta una casilla (i32::MAX = no se rompe).
/// Con el Taladro de Diamante (3.8.1) todo lo perforable cede de un golpe,
/// también la piedra, el ladrillo, la mena y el cristal.
pub fn tile_hardness(t: u8, diamond: bool) -> i32 {
    match t {
        tile::DIRT | tile::GRASS | tile::ROOT | tile::SAND | tile::LEAVES | tile::DUNE => {
            if diamond {
                1
            } else {
                2
            }
        }
        tile::CRACKED | tile::VEIN | tile::GEM_VEIN => 1,
        tile::MUSHROOM => 2,
        tile::ORE => {
            if diamond {
                1
            } else {
                3
            }
        }
        tile::CRYSTAL => {
            if diamond {
                1
            } else {
                4
            }
        }
        tile::STONE | tile::BRICK | tile::SANDSTONE => {
            if diamond {
                1
            } else {
                i32::MAX
            }
        }
        _ => i32::MAX,
    }
}

pub mod paint {
    pub const NONE: u8 = 0;
    pub const BLUE: u8 = 1;
    pub const ORANGE: u8 = 2;
    pub const GREEN: u8 = 3;
}

/// Índices de color compartidos con el renderer (partículas, textos flotantes).
pub mod fxc {
    pub const WHITE: u8 = 0;
    pub const YELLOW: u8 = 1;
    pub const GOLD: u8 = 2;
    pub const RED: u8 = 3;
    pub const BLUE: u8 = 4;
    pub const SKY: u8 = 5;
    pub const GREEN: u8 = 6;
    pub const ORANGE: u8 = 7;
    pub const BROWN: u8 = 8;
    pub const DIRT: u8 = 9;
    pub const STONE: u8 = 10;
    pub const PURPLE: u8 = 11;
    pub const PINK: u8 = 12;
    pub const CYAN: u8 = 13;
    pub const PAINT_BLUE: u8 = 14;
    pub const PAINT_GREEN: u8 = 15;
    pub const CREAM: u8 = 16;
    pub const MINT: u8 = 17;
    pub const ICE: u8 = 18;
    pub const MAGENTA: u8 = 19;
}

/// Tipos de efecto visual (el cliente simula las partículas).
pub mod fxk {
    pub const BURST: u8 = 0;
    pub const SPARKLE: u8 = 1;
    pub const DUST: u8 = 2;
    pub const SPLASH: u8 = 3;
    pub const RING: u8 = 4;
    pub const DEBRIS: u8 = 5;
}

#[derive(Clone, Copy, Debug, Default)]
pub struct RealmInput {
    pub left: bool,
    pub right: bool,
    pub up: bool,
    pub down: bool,
    pub jump: bool,  // A
    pub run: bool,   // B
    pub fire: bool,  // X
    pub spin: bool,  // Y
    pub build: bool, // 🧱 construir
    /// Assist mode (bit 512): not a button, the client sends it on every step
    /// while the setting is on. `step` copies it to `RealmWorld::assist`.
    pub assist: bool,
    /// Block Magnet of R-1 (bit 1024, `sim/smash.rs`)
    pub smash: bool,
    /// Puts back every block of R-1 (bit 2048, from the pause menu, one step)
    pub rebuild: bool,
}

impl RealmInput {
    pub fn from_bits(bits: u32) -> Self {
        Self {
            left: (bits & 1) != 0,
            right: (bits & 2) != 0,
            up: (bits & 4) != 0,
            down: (bits & 8) != 0,
            jump: (bits & 16) != 0,
            run: (bits & 32) != 0,
            fire: (bits & 64) != 0,
            spin: (bits & 128) != 0,
            build: (bits & 256) != 0,
            assist: (bits & 512) != 0,
            smash: (bits & 1024) != 0,
            rebuild: (bits & 2048) != 0,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EnemyKind {
    Mole,
    Shade,
    Gull,
    Eraser,
    Jelly,
    Crab,
    Drone,
    Bat,
    Beetle,
    Puffer,
    Inkling,
    Chomper,
    InkShark,
    Eel,
    Turret,
    Gargoyle,
    StormCloud,
    Hawk,
    /// Péndulo con cuchilla (R-5): invencible; sólo se detiene congelando el tiempo
    Pendulum,
    /// Cucú: sale de su reloj y dispara engranajes
    Cuckoo,
    /// Soldadito de cuerda: marcha rápido y se para a darse cuerda
    Windup,
    /// Corchea saltarina (R-6): brinca al compás
    NoteHopper,
    /// Platillos (R-6): flotan y chocan con una onda que duele
    Cymbal,
    /// Pingüino (R-7): camina y de pronto se lanza deslizándose de panza
    Penguin,
    /// Muñeco de nieve (R-7): lanza bolas de nieve en arco
    Snowman,
    /// Carámbano (R-7): cuelga del techo y cae cuando pasas debajo
    Icicle,
    /// Salamandra (R-8): camina por la roca caliente y escupe bolas de magma
    Salamander,
    /// Reflejo (R-9): tu sombra de cristal; cerca de ti copia tus pasos al revés
    Mimic,
    /// Prisma Vigía (R-9): flota y dispara rayos de luz que tus espejos desvían
    Prism,
    /// Erizo de Espuma (R-10): camina con púas; no se pisa, pero sí se atrapa
    /// en una pompa
    Urchin,
    /// Pez Pompero (R-10): flota y sopla pompas que te encierran y te elevan
    BubbleFish,
    /// Polilla Lunar (R-11): revolotea hacia tus faroles y los apaga
    Moth,
    /// Sombrío (R-11): pura sombra; sólo se le puede pisar si un farol (o tu
    /// destello) lo alumbra
    Shadeling,
    /// Hormiga Obrera (R-12): camina y acelera cuando te ve
    Ant,
    /// Mariquita (R-12): revolotea y se lanza en picada hacia ti
    Ladybug,
    /// Caracol (R-12): su concha aguanta todo, salvo el pisotón de un gigante
    Snail,
    /// Selenita (R-13): piedrita lunar que camina por los techos; una estrella
    /// fugaz (Y) la hace caer al suelo
    Selenite,
    /// Orbitón (R-13): planetita que gira en órbita y te sigue un poco
    Orbiter,
    /// Meteorín (R-13): camina y cada tanto invierte su gravedad: cae hacia
    /// arriba y anda por el techo
    Meteorin,
    /// Grulla de Papel (R-14): flota y se lanza en picada si pasas debajo
    PaperCrane,
    /// Rana de Papel (R-14): salta hacia ti cada tanto
    PaperFrog,
    /// Avión de Papel (R-14): planea de lado a lado
    PaperPlane,
    /// Pez de Arena (R-15): nada bajo la arena suelta (sólo asoma la aleta) y
    /// salta fuera cuando pasas cerca
    SandFish,
    /// Escarabajo Rodador (R-15): camina y, si te ve, se hace bola y rueda
    RollerBeetle,
    /// Buitre de las Dunas (R-15): vuela en círculos y suelta terrones
    Vulture,
    /// Oveja Soñadora (R-16): da saltitos hacia ti
    DreamSheep,
    /// Pesadillo (R-16): sombra voladora que se lanza en picada
    Nightmare,
    /// Despertador Andante (R-16): camina y cada tanto suena, despertando a
    /// los dormidos de alrededor
    AlarmClock,
    /// Petardito (R-17): camina y, si te ve, enciende su mecha y corre hacia
    /// ti hasta explotar. Písalo antes
    Firecracker,
    /// Chispa Bailarina (R-17): revolotea y enciende las mechas que toca
    SparkSprite,
    /// Molinete (R-17): rueda echando chispas (no se pisa) y se marea al
    /// parar: ahí sí
    Pinwheel,
    /// Correvías (R-18): una zorrita de vía con ojos que corre por los rieles y da
    /// la vuelta al final de la vía
    RailRunner,
    /// Carbonilla (R-18): un carboncito que camina y salta hacia ti
    CoalImp,
    /// Humito (R-18): una bocanada de humo que flota y te persigue despacio;
    /// al pisarlo te impulsa muy alto
    SmokePuff,
    /// Saltarín del fango (R-19): en seco salta hacia ti; en el agua nada
    /// rápido hacia ti
    Mudskipper,
    /// Estrella de marea (R-19): bajo el agua gira como una sierra y no se
    /// puede pisar; en seco se arrastra y se pisa
    Tidestar,
    /// Pez sierra (R-19): patrulla el agua y embiste; en seco queda varado,
    /// dando coletazos
    Sawfish,
    /// Abejorro (R-20): en primavera y verano vuela y se lanza hacia ti; en
    /// otoño vuela lento y en invierno duerme en el suelo
    Bumblebee,
    /// Erizo (R-20): camina; en otoño se hace bola de púas y rueda hacia ti
    /// (no se pisa) y en invierno hiberna
    Hedgehog,
    /// Escarchín (R-20): en invierno patina rápido y lanza bolas de nieve; el
    /// resto del año anda despacio, medio derretido
    Frostling,
    /// Sled hare (R-21): hops along slowly; when the globe is tilted it rides
    /// its sled downhill at full speed and doesn't stop at ledges
    SledHare,
    /// Gumdrop (R-21): a candy that hops toward you; the tilt pushes its hops
    Gumdrop,
    /// Snow sprite (R-21): swirls around its home; when the globe tilts it is
    /// swept downhill with the snow
    SnowSprite,
    /// Mist frog (R-22): hops toward you; a splash of water stuns it
    MistFrog,
    /// Kite sparrow (R-22): glides around and swoops at you; a splash of water
    /// soaks its wings and it drops to the ground
    KiteSparrow,
    /// Nut monkey (R-22): perches on top of a stalk and throws nuts. Cut its
    /// stalk (or splash it) and it falls down dazed
    NutMonkey,
    /// Rattle armor (R-23): an empty suit of armor that clanks back and forth.
    /// A ghost can possess it (Y): heavy enough for the heavy plates and
    /// safe on spikes
    RattleArmor,
    /// Belfry bat (R-23): hangs from the rafters and flutters at you. A ghost
    /// can possess it (Y) and fly
    BelfryBat,
    /// Sheet specter (R-23): a haunting sheet that floats through walls
    /// toward you. Your body can't touch it; only a ghost (X) can spook it away
    SheetSpecter,
    /// Sun scarab (R-24): scuttles along and rolls at you when you come close.
    /// Rewind it (X) and it's an egg for a while; age it (Y) and it turns into
    /// a fossil you can stand on
    SunScarab,
    /// Dust mummy (R-24): shambles toward you and lunges. Rewind it (X) and
    /// it's a harmless little mummy; age it (Y) and it crumbles to dust
    DustMummy,
    /// Glyph hawk (R-24): circles high and dives at you. Rewind it (X) and
    /// it's a chick; age it (Y) and it's too old to fly
    GlyphHawk,
    /// Floatie telly (R-25, waking): a little floating TV that drifts after
    /// you and fires slow static sparks. With your eyes closed it's only a
    /// faint picture that can't touch you
    FloatieTelly,
    /// Pool ducky (R-25, waking): a big rubber duck that waddles and hops at
    /// you with a squeak. With your eyes closed it's a still toy
    PoolDucky,
    /// Daydream moth (R-25, dream): a pastel moth that only exists while your
    /// eyes are closed; then it flutters after you
    DaydreamMoth,
    /// Doorling (R-25, dream): a little door on legs. With your eyes closed
    /// it walks after you and swings open at you
    Doorling,
    /// Flicker tube (R-26): a fluorescent tube that creeps along the ceiling
    /// and drops buzzing sparks. Switch the lights off (X) and it drops to
    /// the floor, dazed and harmless, until the lights come back
    FlickerTube,
    /// Swivel chair (R-26): an office chair that sits perfectly still while
    /// the lights are on, and rolls after you in the dark
    SwivelChair,
    /// Caution hopper (R-26): a yellow wet-floor sign that hops after you
    /// while it can see you (lights on)
    CautionHopper,
    /// Buzzfly (R-26): a little moth of light that circles its lamp, and in
    /// the dark drifts after the only light left: you
    Buzzfly,
    /// Pixel mite (R-27): a tiny jittery speck that scuttles around in
    /// little swarms
    PixelMite,
    /// Lag ghost (R-27): drifts after you in stutters, and now and then
    /// snaps back to where it was a second ago
    LagGhost,
    /// Checker slime (R-27): a blob of missing texture. Stomp it once and it
    /// splits in two smaller blobs
    CheckerSlime,
    /// Scanline bat (R-27): flies back and forth along its scanline. It only
    /// hurts (and can only be stomped) while its line is switched on
    ScanlineBat,
    /// Runaway cart (R-28): an empty shopping cart that rolls after you. A
    /// stomp only clangs off its basket; flip the walkway under it (or let
    /// it crash into a wall) and it tips over, and then it can be stomped
    RunawayCart,
    /// Floor sweeper (R-28): a little cleaning machine on its rounds. It
    /// shoves you out of its way without hurting you
    FloorSweeper,
    /// Mannequin (R-28): only moves while you aren't looking at it
    Mannequin,
    /// Food court gull (R-28): swoops down and snatches your orbs
    CourtGull,
    /// Balloon hound (R-29): a balloon-animal dog that hops after you. A
    /// stomp pops it into a small squeaky one that runs away; stomp that
    /// one too and it pops for good
    BalloonHound,
    /// Jack-in-the-crate (R-29): a harmless crate until you walk near, then
    /// a spring-necked jester pops up out of it
    JackCrate,
    /// Streamer snake (R-29): slithers up and down a wall and lashes out a
    /// long party-streamer tongue
    StreamerSnake,
    /// Bouncing ball (R-29): a big striped ball that ricochets around
    BouncyBall,
    /// Tilt gremlin (R-30): a little wire-and-spring imp that scurries about
    /// and twitches the flippers near it when you least expect it
    TiltGremlin,
    /// Pop bug (R-30): a beetle with a bumper for a shell. Bump into it and
    /// it knocks you back; stomp it twice to pop it
    PopBug,
    /// Rail roller (R-30): a chrome bead with eyes that races along the rails
    RailRoller,
    /// Score sprite (R-30): a flying spark of light that flashes numbers,
    /// swoops at you and snatches your orbs
    ScoreSprite,
    /// Tumbleweed (R-31): a ball of dry brush the wind rolls along (and off
    /// ledges). In calm air it just wobbles toward you
    Tumbleweed,
    /// Kestrel (R-31): hovers into the wind over the hills and dives at you
    /// when you pass below
    Kestrel,
    /// Woolly ram (R-31): charges at you head down. A headwind stops it in
    /// its tracks and leaves it dizzy (harmless for a while); a tailwind
    /// makes it faster
    WoollyRam,
    /// Shadow hound (R-32): a hand-shadow dog that runs at you while a lamp
    /// burns and fades away under the house lights
    ShadowHound,
    /// Stage rat (R-32): scurries along the boards and hops
    StageRat,
    /// Marionette (R-32): dangles on its string and drops on you when you
    /// pass below, then it's reeled back up
    Marionette,
    /// Spotlight moth (R-32): flutters toward the burning lamp and swoops
    SpotlightMoth,
    /// Spark mite (R-33): a skittering spark that darts at you and hops
    SparkMite,
    /// Cog crab (R-33): a slow brass crab, two hits
    CogCrab,
    /// Steam imp (R-33): a grinning puff of steam that drifts toward you
    SteamImp,
    /// Rivet bat (R-33): hangs from the girders and swoops below
    RivetBat,
    /// Meerkat (R-34): pops up to look around, then scampers and hops at you
    Meerkat,
    /// Hornbill (R-34): glides over the grass and swoops from above
    Hornbill,
    /// Warthog (R-34): trots, lowers its tusks and charges
    Warthog,
    /// Termite soldier (R-34): a slow, big-jawed termite (two hits)
    TermiteSoldier,
    /// Drone bee (R-35): buzzes along in a gentle wave
    DroneBee,
    /// Wax grub (R-35): plump grub inching along honeycomb ledges
    WaxGrub,
    /// Pollen mite (R-35): fuzzy golden hopper leaping in tiny arcs
    PollenMite,
    /// Wasp guard (R-35): striped sentry that darts at you (two hits)
    WaspGuard,
    /// Puffer orb (R-36): floats and puffs spiky every few beats
    PufferOrb,
    /// Reef shrimp (R-36): snaps along the seabed in quick hops
    ReefShrimp,
    /// Vent crab (R-36): armored geothermal crab (two hits)
    VentCrab,
    /// Anemone jelly (R-36): drifts up and down in glowing ribbons
    AnemoneJelly,
    /// Glass moth (R-37): mosaic-winged moth drifting in figure-eights
    GlassMoth,
    /// Gargoyle imp (R-37): stone imp that hops toward you
    GargoyleImp,
    /// Bell wisp (R-37): floating golden chime orb
    BellWisp,
    /// Shard knight (R-37): stained-glass armored marcher (two hits)
    ShardKnight,
    /// Flask slime (R-38): bouncy emerald slime wearing a cork
    FlaskSlime,
    /// Little homunculus (R-38): hooded clay helper scurrying along
    Homunculus,
    /// Fume bat (R-38): smoky violet wisp hovering in waves
    FumeBat,
    /// Mortar golem (R-38): heavy apothecary pestle-crab (two hits)
    MortarGolem,
    /// Pin hog (R-39): a pincushion hedgehog that trots and then charges
    PinHog,
    /// Button bug (R-39): a ladybird with a coat button for a shell, hops at you
    ButtonBug,
    /// Wool moth (R-39): flutters in waves with a thread in its mouth
    WoolMoth,
    /// Sock snake (R-39): a lost sock that slithers after you
    SockSnake,
    /// Box hopper (R-40): an undelivered box that hops around
    BoxHopper,
    /// Letter owl (R-40): flies the night mail and swoops from above
    LetterOwl,
    /// Stamp roller (R-40): a heavy ink roller (two hits)
    StampRoller,
    /// Tube mouse (R-40): peeks out, then runs with somebody's letter
    TubeMouse,
    /// Raptorling (R-41): a hatchling that runs and leaps at you
    Raptorling,
    /// Pterling (R-41): glides over the canyon and dives
    Pterling,
    /// Ammonite (R-41): rolls at you inside its shell (two hits)
    Ammonite,
    /// Tar blob (R-41): a slow bubble of tar that bounces along
    TarBlob,
}

impl EnemyKind {
    /// Vuela (aparece en el aire en las oleadas del Desafío de Combate)
    pub fn is_flyer(&self) -> bool {
        matches!(
            self,
            EnemyKind::Bat
                | EnemyKind::Gull
                | EnemyKind::Drone
                | EnemyKind::Hawk
                | EnemyKind::Gargoyle
                | EnemyKind::Cymbal
                | EnemyKind::Jelly
                | EnemyKind::StormCloud
                | EnemyKind::Prism
                | EnemyKind::BubbleFish
                | EnemyKind::Moth
                | EnemyKind::Ladybug
                | EnemyKind::Orbiter
                | EnemyKind::PaperCrane
                | EnemyKind::PaperPlane
                | EnemyKind::Vulture
                | EnemyKind::Nightmare
                | EnemyKind::SparkSprite
                | EnemyKind::SmokePuff
                | EnemyKind::BelfryBat
                | EnemyKind::GlyphHawk
                | EnemyKind::FloatieTelly
                | EnemyKind::DaydreamMoth
                | EnemyKind::Buzzfly
                | EnemyKind::LagGhost
                | EnemyKind::ScanlineBat
                | EnemyKind::CourtGull
                | EnemyKind::ScoreSprite
                | EnemyKind::Kestrel
                | EnemyKind::Marionette
                | EnemyKind::SpotlightMoth
                | EnemyKind::SteamImp
                | EnemyKind::RivetBat
                | EnemyKind::Hornbill
                | EnemyKind::DroneBee
                | EnemyKind::WaspGuard
                | EnemyKind::PufferOrb
                | EnemyKind::AnemoneJelly
                | EnemyKind::GlassMoth
                | EnemyKind::BellWisp
                | EnemyKind::FumeBat
                | EnemyKind::WoolMoth
                | EnemyKind::LetterOwl
                | EnemyKind::Pterling
        )
    }

    /// Puede aparecer en versión dorada (no los péndulos ni los carámbanos)
    pub fn can_be_golden(&self) -> bool {
        // R-15: el pez de arena nada enterrado, así que no se lo puede arrollar
        !matches!(self, EnemyKind::Pendulum | EnemyKind::Icicle | EnemyKind::Turret | EnemyKind::SandFish)
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            EnemyKind::Mole => "mole",
            EnemyKind::Shade => "shade",
            EnemyKind::Gull => "gull",
            EnemyKind::Eraser => "eraser",
            EnemyKind::Jelly => "jelly",
            EnemyKind::Crab => "crab",
            EnemyKind::Drone => "drone",
            EnemyKind::Bat => "bat",
            EnemyKind::Beetle => "beetle",
            EnemyKind::Puffer => "puffer",
            EnemyKind::Inkling => "inkling",
            EnemyKind::Chomper => "chomper",
            EnemyKind::InkShark => "ink_shark",
            EnemyKind::Eel => "eel",
            EnemyKind::Turret => "turret",
            EnemyKind::Gargoyle => "gargoyle",
            EnemyKind::StormCloud => "storm_cloud",
            EnemyKind::Hawk => "hawk",
            EnemyKind::Pendulum => "pendulum",
            EnemyKind::Cuckoo => "cuckoo",
            EnemyKind::Windup => "windup",
            EnemyKind::NoteHopper => "note_hopper",
            EnemyKind::Cymbal => "cymbal",
            EnemyKind::Penguin => "penguin",
            EnemyKind::Snowman => "snowman",
            EnemyKind::Icicle => "icicle",
            EnemyKind::Salamander => "salamander",
            EnemyKind::Mimic => "mimic",
            EnemyKind::Prism => "prism",
            EnemyKind::Urchin => "urchin",
            EnemyKind::BubbleFish => "bubble_fish",
            EnemyKind::Moth => "moth",
            EnemyKind::Shadeling => "shadeling",
            EnemyKind::Ant => "ant",
            EnemyKind::Ladybug => "ladybug",
            EnemyKind::Snail => "snail",
            EnemyKind::Selenite => "selenite",
            EnemyKind::Orbiter => "orbiter",
            EnemyKind::Meteorin => "meteorin",
            EnemyKind::PaperCrane => "paper_crane",
            EnemyKind::PaperFrog => "paper_frog",
            EnemyKind::PaperPlane => "paper_plane",
            EnemyKind::SandFish => "sand_fish",
            EnemyKind::RollerBeetle => "roller_beetle",
            EnemyKind::Vulture => "vulture",
            EnemyKind::DreamSheep => "dream_sheep",
            EnemyKind::Nightmare => "nightmare",
            EnemyKind::AlarmClock => "alarm_clock",
            EnemyKind::Firecracker => "firecracker",
            EnemyKind::SparkSprite => "spark_sprite",
            EnemyKind::Pinwheel => "pinwheel",
            EnemyKind::RailRunner => "rail_runner",
            EnemyKind::CoalImp => "coal_imp",
            EnemyKind::SmokePuff => "smoke_puff",
            EnemyKind::Mudskipper => "mudskipper",
            EnemyKind::Tidestar => "tidestar",
            EnemyKind::Sawfish => "sawfish",
            EnemyKind::Bumblebee => "bumblebee",
            EnemyKind::Hedgehog => "hedgehog",
            EnemyKind::Frostling => "frostling",
            EnemyKind::SledHare => "sled_hare",
            EnemyKind::Gumdrop => "gumdrop",
            EnemyKind::SnowSprite => "snow_sprite",
            EnemyKind::MistFrog => "mist_frog",
            EnemyKind::KiteSparrow => "kite_sparrow",
            EnemyKind::NutMonkey => "nut_monkey",
            EnemyKind::RattleArmor => "rattle_armor",
            EnemyKind::BelfryBat => "belfry_bat",
            EnemyKind::SheetSpecter => "sheet_specter",
            EnemyKind::SunScarab => "sun_scarab",
            EnemyKind::DustMummy => "dust_mummy",
            EnemyKind::GlyphHawk => "glyph_hawk",
            EnemyKind::FloatieTelly => "floatie_telly",
            EnemyKind::PoolDucky => "pool_ducky",
            EnemyKind::DaydreamMoth => "daydream_moth",
            EnemyKind::Doorling => "doorling",
            EnemyKind::FlickerTube => "flicker_tube",
            EnemyKind::SwivelChair => "swivel_chair",
            EnemyKind::CautionHopper => "caution_hopper",
            EnemyKind::Buzzfly => "buzzfly",
            EnemyKind::PixelMite => "pixel_mite",
            EnemyKind::LagGhost => "lag_ghost",
            EnemyKind::CheckerSlime => "checker_slime",
            EnemyKind::ScanlineBat => "scanline_bat",
            EnemyKind::RunawayCart => "runaway_cart",
            EnemyKind::FloorSweeper => "floor_sweeper",
            EnemyKind::Mannequin => "mannequin",
            EnemyKind::CourtGull => "court_gull",
            EnemyKind::BalloonHound => "balloon_hound",
            EnemyKind::JackCrate => "jack_crate",
            EnemyKind::StreamerSnake => "streamer_snake",
            EnemyKind::BouncyBall => "bouncy_ball",
            EnemyKind::TiltGremlin => "tilt_gremlin",
            EnemyKind::PopBug => "pop_bug",
            EnemyKind::RailRoller => "rail_roller",
            EnemyKind::ScoreSprite => "score_sprite",
            EnemyKind::Tumbleweed => "tumbleweed",
            EnemyKind::Kestrel => "kestrel",
            EnemyKind::WoollyRam => "woolly_ram",
            EnemyKind::ShadowHound => "shadow_hound",
            EnemyKind::StageRat => "stage_rat",
            EnemyKind::Marionette => "marionette",
            EnemyKind::SpotlightMoth => "spotlight_moth",
            EnemyKind::SparkMite => "spark_mite",
            EnemyKind::CogCrab => "cog_crab",
            EnemyKind::SteamImp => "steam_imp",
            EnemyKind::RivetBat => "rivet_bat",
            EnemyKind::Meerkat => "meerkat",
            EnemyKind::Hornbill => "hornbill",
            EnemyKind::Warthog => "warthog",
            EnemyKind::TermiteSoldier => "termite_soldier",
            EnemyKind::DroneBee => "drone_bee",
            EnemyKind::WaxGrub => "wax_grub",
            EnemyKind::PollenMite => "pollen_mite",
            EnemyKind::WaspGuard => "wasp_guard",
            EnemyKind::PufferOrb => "puffer_orb",
            EnemyKind::ReefShrimp => "reef_shrimp",
            EnemyKind::VentCrab => "vent_crab",
            EnemyKind::AnemoneJelly => "anemone_jelly",
            EnemyKind::GlassMoth => "glass_moth",
            EnemyKind::GargoyleImp => "gargoyle_imp",
            EnemyKind::BellWisp => "bell_wisp",
            EnemyKind::ShardKnight => "shard_knight",
            EnemyKind::FlaskSlime => "flask_slime",
            EnemyKind::Homunculus => "homunculus",
            EnemyKind::FumeBat => "fume_bat",
            EnemyKind::MortarGolem => "mortar_golem",
            EnemyKind::PinHog => "pin_hog",
            EnemyKind::ButtonBug => "button_bug",
            EnemyKind::WoolMoth => "wool_moth",
            EnemyKind::SockSnake => "sock_snake",
            EnemyKind::BoxHopper => "box_hopper",
            EnemyKind::LetterOwl => "letter_owl",
            EnemyKind::StampRoller => "stamp_roller",
            EnemyKind::TubeMouse => "tube_mouse",
            EnemyKind::Raptorling => "raptorling",
            EnemyKind::Pterling => "pterling",
            EnemyKind::Ammonite => "ammonite",
            EnemyKind::TarBlob => "tar_blob",
        }
    }

    /// (ancho, alto, vida)
    pub fn stats(&self) -> (f32, f32, i32) {
        match self {
            EnemyKind::Mole => (24.0, 22.0, 2),
            EnemyKind::Shade => (24.0, 24.0, 1),
            EnemyKind::Gull => (26.0, 18.0, 2),
            EnemyKind::Eraser => (26.0, 22.0, 2),
            EnemyKind::Jelly => (22.0, 26.0, 2),
            EnemyKind::Crab => (28.0, 20.0, 2),
            EnemyKind::Drone => (24.0, 20.0, 1),
            EnemyKind::Bat => (24.0, 18.0, 1),
            EnemyKind::Beetle => (28.0, 22.0, 3),
            EnemyKind::Puffer => (24.0, 24.0, 2),
            EnemyKind::Inkling => (22.0, 20.0, 2),
            EnemyKind::Chomper => (24.0, 28.0, 3),
            EnemyKind::InkShark => (30.0, 20.0, 2),
            EnemyKind::Eel => (30.0, 14.0, 2),
            EnemyKind::Turret => (24.0, 24.0, 3),
            EnemyKind::Gargoyle => (26.0, 22.0, 3),
            EnemyKind::StormCloud => (32.0, 20.0, 2),
            EnemyKind::Hawk => (28.0, 18.0, 2),
            EnemyKind::Pendulum => (28.0, 28.0, 99),
            EnemyKind::Cuckoo => (26.0, 24.0, 2),
            EnemyKind::Windup => (24.0, 26.0, 2),
            EnemyKind::NoteHopper => (22.0, 26.0, 2),
            EnemyKind::Cymbal => (30.0, 20.0, 2),
            EnemyKind::Penguin => (24.0, 24.0, 2),
            EnemyKind::Snowman => (26.0, 34.0, 3),
            EnemyKind::Icicle => (14.0, 28.0, 1),
            EnemyKind::Salamander => (30.0, 18.0, 2),
            EnemyKind::Mimic => (20.0, 28.0, 2),
            EnemyKind::Prism => (24.0, 24.0, 2),
            EnemyKind::Urchin => (26.0, 22.0, 2),
            EnemyKind::BubbleFish => (28.0, 22.0, 2),
            EnemyKind::Moth => (24.0, 20.0, 1),
            EnemyKind::Shadeling => (22.0, 28.0, 2),
            EnemyKind::Ant => (24.0, 16.0, 1),
            EnemyKind::Ladybug => (22.0, 18.0, 1),
            EnemyKind::Snail => (28.0, 22.0, 3),
            EnemyKind::Selenite => (24.0, 20.0, 2),
            EnemyKind::Orbiter => (22.0, 22.0, 1),
            EnemyKind::Meteorin => (22.0, 22.0, 2),
            EnemyKind::PaperCrane => (26.0, 20.0, 1),
            EnemyKind::PaperFrog => (22.0, 18.0, 2),
            EnemyKind::PaperPlane => (26.0, 12.0, 1),
            EnemyKind::SandFish => (28.0, 16.0, 1),
            EnemyKind::RollerBeetle => (24.0, 20.0, 2),
            EnemyKind::Vulture => (32.0, 20.0, 1),
            EnemyKind::DreamSheep => (26.0, 20.0, 1),
            EnemyKind::Nightmare => (24.0, 22.0, 1),
            EnemyKind::AlarmClock => (22.0, 26.0, 2),
            EnemyKind::Firecracker => (20.0, 26.0, 2),
            EnemyKind::SparkSprite => (20.0, 20.0, 1),
            EnemyKind::Pinwheel => (26.0, 26.0, 2),
            EnemyKind::RailRunner => (26.0, 22.0, 1),
            EnemyKind::CoalImp => (22.0, 22.0, 2),
            EnemyKind::SmokePuff => (28.0, 20.0, 1),
            EnemyKind::Mudskipper => (26.0, 18.0, 1),
            EnemyKind::Tidestar => (26.0, 26.0, 1),
            EnemyKind::Sawfish => (40.0, 18.0, 2),
            EnemyKind::Bumblebee => (24.0, 20.0, 1),
            EnemyKind::Hedgehog => (26.0, 20.0, 1),
            EnemyKind::Frostling => (22.0, 24.0, 1),
            EnemyKind::SledHare => (30.0, 22.0, 1),
            EnemyKind::Gumdrop => (22.0, 22.0, 1),
            EnemyKind::SnowSprite => (22.0, 22.0, 1),
            EnemyKind::MistFrog => (24.0, 20.0, 1),
            EnemyKind::KiteSparrow => (26.0, 18.0, 1),
            EnemyKind::NutMonkey => (24.0, 26.0, 1),
            EnemyKind::RattleArmor => (24.0, 30.0, 2),
            EnemyKind::BelfryBat => (24.0, 18.0, 1),
            EnemyKind::SheetSpecter => (26.0, 28.0, 1),
            EnemyKind::SunScarab => (26.0, 20.0, 1),
            EnemyKind::DustMummy => (22.0, 30.0, 2),
            EnemyKind::GlyphHawk => (30.0, 20.0, 1),
            EnemyKind::FloatieTelly => (26.0, 24.0, 1),
            EnemyKind::PoolDucky => (26.0, 24.0, 1),
            EnemyKind::DaydreamMoth => (28.0, 20.0, 1),
            EnemyKind::Doorling => (22.0, 32.0, 2),
            EnemyKind::FlickerTube => (30.0, 12.0, 1),
            EnemyKind::SwivelChair => (24.0, 28.0, 2),
            EnemyKind::CautionHopper => (22.0, 28.0, 2),
            EnemyKind::Buzzfly => (22.0, 18.0, 1),
            EnemyKind::PixelMite => (16.0, 14.0, 1),
            EnemyKind::LagGhost => (24.0, 26.0, 1),
            EnemyKind::CheckerSlime => (28.0, 24.0, 3),
            EnemyKind::ScanlineBat => (30.0, 14.0, 1),
            EnemyKind::RunawayCart => (28.0, 24.0, 1),
            EnemyKind::FloorSweeper => (30.0, 20.0, 2),
            EnemyKind::Mannequin => (20.0, 40.0, 2),
            EnemyKind::CourtGull => (26.0, 18.0, 1),
            EnemyKind::BalloonHound => (30.0, 24.0, 3),
            EnemyKind::JackCrate => (26.0, 26.0, 1),
            EnemyKind::StreamerSnake => (16.0, 28.0, 1),
            EnemyKind::BouncyBall => (28.0, 28.0, 1),
            EnemyKind::TiltGremlin => (22.0, 24.0, 1),
            EnemyKind::PopBug => (28.0, 22.0, 2),
            EnemyKind::RailRoller => (24.0, 22.0, 1),
            EnemyKind::ScoreSprite => (24.0, 20.0, 1),
            EnemyKind::Tumbleweed => (24.0, 24.0, 1),
            EnemyKind::Kestrel => (28.0, 20.0, 1),
            EnemyKind::WoollyRam => (30.0, 26.0, 2),
            EnemyKind::ShadowHound => (30.0, 22.0, 1),
            EnemyKind::StageRat => (22.0, 16.0, 1),
            EnemyKind::Marionette => (22.0, 30.0, 1),
            EnemyKind::SpotlightMoth => (24.0, 20.0, 1),
            EnemyKind::SparkMite => (18.0, 16.0, 1),
            EnemyKind::CogCrab => (28.0, 20.0, 2),
            EnemyKind::SteamImp => (24.0, 24.0, 1),
            EnemyKind::RivetBat => (26.0, 18.0, 1),
            EnemyKind::Meerkat => (16.0, 22.0, 1),
            EnemyKind::Hornbill => (30.0, 20.0, 1),
            EnemyKind::Warthog => (30.0, 22.0, 2),
            EnemyKind::TermiteSoldier => (24.0, 18.0, 2),
            EnemyKind::DroneBee => (24.0, 18.0, 1),
            EnemyKind::WaxGrub => (24.0, 16.0, 1),
            EnemyKind::PollenMite => (18.0, 16.0, 1),
            EnemyKind::WaspGuard => (28.0, 20.0, 2),
            EnemyKind::PufferOrb => (24.0, 24.0, 1),
            EnemyKind::ReefShrimp => (26.0, 16.0, 1),
            EnemyKind::VentCrab => (28.0, 20.0, 2),
            EnemyKind::AnemoneJelly => (22.0, 26.0, 1),
            EnemyKind::GlassMoth => (26.0, 20.0, 1),
            EnemyKind::GargoyleImp => (24.0, 22.0, 1),
            EnemyKind::BellWisp => (22.0, 22.0, 1),
            EnemyKind::ShardKnight => (26.0, 28.0, 2),
            EnemyKind::FlaskSlime => (24.0, 22.0, 1),
            EnemyKind::Homunculus => (22.0, 24.0, 1),
            EnemyKind::FumeBat => (26.0, 18.0, 1),
            EnemyKind::MortarGolem => (28.0, 24.0, 2),
            EnemyKind::PinHog => (28.0, 20.0, 2),
            EnemyKind::ButtonBug => (24.0, 18.0, 1),
            EnemyKind::WoolMoth => (26.0, 20.0, 1),
            EnemyKind::SockSnake => (28.0, 18.0, 1),
            EnemyKind::BoxHopper => (24.0, 22.0, 1),
            EnemyKind::LetterOwl => (28.0, 22.0, 1),
            EnemyKind::StampRoller => (28.0, 24.0, 2),
            EnemyKind::TubeMouse => (20.0, 20.0, 1),
            EnemyKind::Raptorling => (24.0, 24.0, 1),
            EnemyKind::Pterling => (30.0, 20.0, 1),
            EnemyKind::Ammonite => (26.0, 24.0, 2),
            EnemyKind::TarBlob => (24.0, 20.0, 1),
        }
    }

    pub fn is_walker(&self) -> bool {
        matches!(
            self,
            EnemyKind::Mole
                | EnemyKind::Eraser
                | EnemyKind::Crab
                | EnemyKind::Beetle
                | EnemyKind::Windup
                | EnemyKind::NoteHopper
                | EnemyKind::Penguin
                | EnemyKind::Salamander
                | EnemyKind::Mimic
                | EnemyKind::Urchin
                | EnemyKind::Shadeling
                | EnemyKind::Ant
                | EnemyKind::Snail
                | EnemyKind::Meteorin
                | EnemyKind::PaperFrog
                | EnemyKind::RollerBeetle
                | EnemyKind::DreamSheep
                | EnemyKind::AlarmClock
                | EnemyKind::Firecracker
                | EnemyKind::Pinwheel
                | EnemyKind::RailRunner
                | EnemyKind::CoalImp
        )
    }
}

/// Balsa (R-19): `w` casillas desde la columna `c`; flota sobre el agua
/// pero no baja más que `floor` (la fila de su fondo) ni sube más que `top`.
/// `row` es la fila donde está ahora.
#[derive(Clone, Debug)]
pub struct Raft {
    pub c: i32,
    pub w: i32,
    pub top: i32,
    pub floor: i32,
    pub row: i32,
}

#[derive(Clone, Debug)]
pub struct Enemy {
    pub id: u32,
    pub kind: EnemyKind,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub vx: f32,
    pub vy: f32,
    pub hp: i32,
    pub max_hp: i32,
    pub alive: bool,
    pub dir: f32,
    pub home_x: f32,
    pub home_y: f32,
    pub tick: u32,
    pub hurt_timer: i32,
    pub state: u8,
    pub timer: i32,
    pub on_ground: bool,
    pub night_only: bool,
    pub respawn_timer: i32,
    /// Enemigo dorado: más resistente y suelta +10 orbes
    pub golden: bool,
    /// Pertenece a un Desafío de Combate: sólo aparece durante las oleadas
    pub arena: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GuardianKind {
    KingMole,
    ChromaKraken,
    MagnetLeviathan,
    StormTitan,
    ClockMaster,
    Maestro,
    Yeti,
    /// Coloso de Magma (R-8): sólo se le puede herir tras derribarlo en el
    /// aire con una Erupción (Y)
    MagmaColossus,
    /// Arlequín de Cristal (R-9): su cristal lo protege; sólo cae aturdido si
    /// le devuelves su propio rayo de luz a través de tus espejos
    GlassHarlequin,
    /// Ballena de Espuma (R-10): nada en el aire sobre la laguna. Sólo le duele
    /// que le pises el lomo; para llegar tan alto hay que subir en una pompa
    FoamWhale,
    /// Búho Eclipse (R-11): vuela en la oscuridad y ninguna luz lo toca...
    /// salvo un farol o un destello cerca: queda encandilado, cae y se le pisa
    EclipseOwl,
    /// Escarabajo Acorazado (R-12): embiste de lado a lado y su caparazón
    /// aguanta los pisotones. Sólo un GIGANTE lo frena y lo da vuelta: panza
    /// arriba se le pisa
    ArmoredBeetle,
    /// Cometa Errante (R-13): vuela por la cúpula y quema al tocarlo. Una
    /// estrella fugaz (Y) lo hace caer hacia tu suelo, aturdido: ahí se le
    /// pisa. En la fase 2 se pega al techo y su cola lo protege por debajo
    WanderingComet,
    /// Grulla Monarca (R-14): vuela alto y barre la arena en vuelo rasante.
    /// Si en su camino hay papel pegado (Y), choca, se arruga y cae: ahí se
    /// la pisa o se la recorta
    PaperMonarch,
    /// Escorpión del Reloj (R-15): camina, se entierra y avanza bajo la arena
    /// como un montículo para salir debajo de ti. Si le echas arena encima
    /// (Y) se atasca y sale aturdido: ahí se le pisa o se le da con la pala
    HourglassScorpion,
    /// El Insomne (R-16): flota sobre la alcoba y lanza pesadillas. Cada
    /// tanto bosteza: si le cantas una canción de cuna (X) con la boca
    /// abierta, se duerme y cae al suelo. Dormido se le pisa o se le asusta
    /// con el despertador (Y)
    Insomniac,
    /// Fénix de Pólvora (R-17): se posa sobre los morteros de su feria y
    /// ningún golpe lo toca. Si el fuego de una mecha llega al mortero donde
    /// está posado, el disparo lo derriba: aturdido en el suelo se le pisa
    PowderPhoenix,
    /// Expreso de Hierro (R-18): una locomotora que embiste de lado a lado
    /// por su cochera y ningún golpe la frena. Si pasa por la aguja puesta en
    /// subida, descarrila: volcada, se le pisa la caldera
    IronExpress,
    /// Rey Campana (R-19): un cangrejo ermitaño gigante que vive dentro de
    /// una campana hundida. En el agua es intocable; si bajas la marea queda
    /// varado boca arriba y se le pisa la panza
    BellshellKing,
    /// Ciervo Anciano (R-20): embiste por su claro y salta la charca. Si la
    /// charca está helada (invierno) resbala y cae de lado: se le pisa el
    /// lomo. Al levantarse brama y llama al verano
    ElderStag,
    /// Gingerbread Golem (R-21): walks toward you and stomps. Its icing
    /// armor only cracks when a sliding gift hits it: then it falls flat and
    /// you stomp its head. In its fury its stomps shake the globe level
    GingerbreadGolem,
    /// Jade Mantis (R-22): stalks you and slashes with its scythes, which
    /// also cut down bamboo. Grow a stalk right under it (or fell one on it)
    /// and it flips onto its back: then you stomp it. In its fury it throws
    /// leaf blades
    JadeMantis,
    /// Phantom Duke (R-23): floats around his ballroom, hides in the haunted
    /// pillars and throws ghost flames. Your body passes right through him;
    /// touch him as a ghost (X) and he turns solid with fright and drops to
    /// the floor: turn back (X) and stomp him. In his fury he throws three
    /// flames at a time
    PhantomDuke,
    /// Eon Sphinx (R-24): prowls and pounces; time can't touch it. Lure it
    /// onto the plank bridge of its hall and age the bridge (Y): it crashes
    /// into the pit, stuck, and can be stomped
    EonSphinx,
    /// The Dreaming Set (R-25): a giant pastel television that floats high
    /// over its stage, out of reach, and fires static. Close your eyes (X) to
    /// climb the dream stairs above it, then open them right over it: you
    /// drop onto it and stomp it. With your eyes closed it can't be touched.
    /// In its fury it drifts faster and fires three sparks at a time
    DreamingSet,
    /// Old Flicker (R-26): a giant fluorescent light fixture that slides
    /// along the ceiling rail of the Grand Room and drops buzzing sparks.
    /// Switch the lights off (X): it loses its power and crashes to the
    /// floor, dazed, and can be stomped. Then it switches the lights back on
    /// and climbs back up. In its fury it slides faster, drops three sparks
    /// and runs on its backup battery a little longer before it falls
    OldFlicker,
    /// The Fragmented Sprite (R-27): a broken sprite that blinks from place
    /// to place around the Checksum Vault, with three glitched shards of
    /// itself orbiting it. It can't be stomped: copy a shard (Y) and paste it
    /// into the Checksum Altar (X). It chases you faster while you carry one.
    /// In its fury it blinks more often and scatters its shards further
    FragmentedSprite,
    /// The Marble Bust (R-28): a huge marble head that rolls along the two
    /// moving decks over the dry fountain of the Fountain Court. Stomping
    /// solid marble does nothing: flip the decks (X) while it rolls towards
    /// the broken gap and they carry it over the edge into the fountain.
    /// Each splash hurts it, and it climbs back up faster. In its fury it
    /// flips the escalators itself now and then
    MarbleBust,
    /// Grand Puff, the Bounce Dragon (R-29): a huge inflatable dragon that
    /// bounces around the Big Top. Stomping it only bounces you off: when it
    /// sits dazed after a big bounce, pump (X) the air valve on its tail
    /// until a seam bursts. It patches itself up and bounces higher and
    /// faster each time. In its fury it bounces twice as often and puffs
    /// out bursts of confetti
    GrandPuff,
    /// The Jackpot Warden (R-30): a great scoring machine that floats atop
    /// the Backglass Arena with three glowing targets on its chest behind a
    /// sliding shield. Only steel balls get through: flip them up from the
    /// flippers below and dim all three targets for one hit. It throws tilt
    /// sparks; in its fury the targets move and the hoppers give multiball
    JackpotWarden,
    /// Tempest Kite (R-31): a giant living kite that only flies while the
    /// wind blows. Calm the wind (Y) and it flutters down to the grass, where
    /// it can be stomped; when it takes off again it whips the wind back up
    TempestKite,
    /// Grand Marionette (R-32): a huge puppet that dances on its strings
    /// over its stage and stamps sparks off the boards. Stomps bounce off it
    /// while it's lit; drop a prop's shadow over it and its strings go slack
    GrandMarionette,
    /// Brass Colossus (R-33): a steam-driven giant that stomps across its
    /// forge and spits rivets. Stomps clang off it; swing the great gear arm
    /// down onto its head and it sits dazed, open to stomps
    BrassColossus,
    /// Thunder Rhino (R-34): paws the ground and charges across its plain.
    /// Stomps bounce off its hide; cut a rope over it and the falling log
    /// leaves it dizzy, open to stomps
    ThunderRhino,
    /// Royal Hornet (R-35): buzzes above the Royal Comb and fires stingers.
    /// Stomps bounce off its crown; gum its wings with Honey Globs (X) and it
    /// drops drowsy to the floor, open to stomps
    RoyalHornet,
    /// Steam Nautilus (R-36): glides over the Caldera Basin inside its heavy
    /// spiral shell. Toggle the geyser vents ON (Y) when it drifts over one
    /// to flip it upside-down on the reef floor, open to stomps
    SteamNautilus,
    /// Prism Gargoyle (R-37): winged stone gargoyle whose stained-glass heart
    /// cycles Ruby, Emerald and Sapphire. Match its chest color with X and
    /// hit it with a Prism Ray (Y) to shatter its shield and drop it dazed
    PrismGargoyle,
    /// Grand Alembic (R-38): a walking copper potion still that splashes wild
    /// brews. Toss a Transmute Flask (X) into its bubbling dome so it foams
    /// over dizzy onto the flagstones, open to stomps
    GrandAlembic,
    /// King Tangle (R-39): a giant ball of wool. It rolls from wall to wall
    /// until its loose end comes out; pull it (Y) and it falls apart, open to
    /// stomps until it winds itself up again
    KingTangle,
    /// Grand Franker (R-40): a flying franking press that comes down on you.
    /// Trade places with a stamped parcel just before it lands and it jams
    GrandFranker,
    /// Old Bonehorn (R-41): a skeleton that charges until its horns stick in
    /// the wall; then Nub's charge (X) knocks it to pieces
    Bonehorn,
}

impl GuardianKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            GuardianKind::KingMole => "king_mole",
            GuardianKind::ChromaKraken => "chroma_kraken",
            GuardianKind::MagnetLeviathan => "magnet_leviathan",
            GuardianKind::StormTitan => "storm_titan",
            GuardianKind::ClockMaster => "clock_master",
            GuardianKind::Maestro => "maestro",
            GuardianKind::Yeti => "yeti",
            GuardianKind::MagmaColossus => "magma_colossus",
            GuardianKind::GlassHarlequin => "glass_harlequin",
            GuardianKind::FoamWhale => "foam_whale",
            GuardianKind::EclipseOwl => "eclipse_owl",
            GuardianKind::ArmoredBeetle => "armored_beetle",
            GuardianKind::WanderingComet => "wandering_comet",
            GuardianKind::PaperMonarch => "paper_monarch",
            GuardianKind::HourglassScorpion => "hourglass_scorpion",
            GuardianKind::Insomniac => "insomniac",
            GuardianKind::PowderPhoenix => "powder_phoenix",
            GuardianKind::IronExpress => "iron_express",
            GuardianKind::BellshellKing => "bellshell_king",
            GuardianKind::ElderStag => "elder_stag",
            GuardianKind::GingerbreadGolem => "gingerbread_golem",
            GuardianKind::JadeMantis => "jade_mantis",
            GuardianKind::PhantomDuke => "phantom_duke",
            GuardianKind::EonSphinx => "eon_sphinx",
            GuardianKind::DreamingSet => "dreaming_set",
            GuardianKind::OldFlicker => "old_flicker",
            GuardianKind::FragmentedSprite => "fragmented_sprite",
            GuardianKind::MarbleBust => "marble_bust",
            GuardianKind::GrandPuff => "grand_puff",
            GuardianKind::JackpotWarden => "jackpot_warden",
            GuardianKind::TempestKite => "tempest_kite",
            GuardianKind::GrandMarionette => "grand_marionette",
            GuardianKind::BrassColossus => "brass_colossus",
            GuardianKind::ThunderRhino => "thunder_rhino",
            GuardianKind::RoyalHornet => "royal_hornet",
            GuardianKind::SteamNautilus => "steam_nautilus",
            GuardianKind::PrismGargoyle => "prism_gargoyle",
            GuardianKind::GrandAlembic => "grand_alembic",
            GuardianKind::KingTangle => "king_tangle",
            GuardianKind::GrandFranker => "grand_franker",
            GuardianKind::Bonehorn => "bonehorn",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Guardian {
    pub kind: GuardianKind,
    pub name: &'static str,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub vx: f32,
    pub vy: f32,
    pub hp: i32,
    pub max_hp: i32,
    pub active: bool,
    pub defeated: bool,
    pub phase: u8,
    pub state: u8,
    pub state_timer: i32,
    pub hurt_timer: i32,
    pub polarity: i8,
    pub needed_color: u8,
    pub home_x: f32,
    pub home_y: f32,
    pub on_ground: bool,
    /// Fotogramas restantes de aturdimiento (Titán: sin escudo)
    pub stun: i32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PickupKind {
    Orb,
    BigOrb,
    Heart,
    Seed,
    Relic,
    HeartContainer,
    UpDoubleJump,
    UpDiamondDrill,
    /// Enredadera Relámpago (3.9, R-1): Y hace brotar 3 enredaderas en abanico
    UpVineBurst,
    UpPaintOrange,
    UpPaintGreen,
    UpOxygen,
    UpMagnetBoots,
    UpLongHook,
    UpDoubleGust,
    /// Turbotaladro (3.11): dos Super Taladros por salto. Está en la Cueva de
    /// Vetas de cada reino.
    UpTurboDrill,
    BlockCrate,
    QuestItem,
    /// Estrella Prisma: invencibilidad temporal que arrolla enemigos
    SuperStar,
}

impl PickupKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            PickupKind::Orb => "orb",
            PickupKind::BigOrb => "big_orb",
            PickupKind::Heart => "heart",
            PickupKind::Seed => "seed",
            PickupKind::Relic => "relic",
            PickupKind::HeartContainer => "heart_container",
            PickupKind::UpDoubleJump => "up_double_jump",
            PickupKind::UpDiamondDrill => "up_diamond_drill",
            PickupKind::UpVineBurst => "up_vine_burst",
            PickupKind::UpPaintOrange => "up_paint_orange",
            PickupKind::UpPaintGreen => "up_paint_green",
            PickupKind::UpOxygen => "up_oxygen",
            PickupKind::UpMagnetBoots => "up_magnet_boots",
            PickupKind::UpLongHook => "up_long_hook",
            PickupKind::UpDoubleGust => "up_double_gust",
            PickupKind::UpTurboDrill => "up_turbo_drill",
            PickupKind::BlockCrate => "block_crate",
            PickupKind::QuestItem => "quest_item",
            PickupKind::SuperStar => "super_star",
        }
    }

    pub fn is_upgrade(&self) -> bool {
        matches!(
            self,
            PickupKind::UpDoubleJump
                | PickupKind::UpDiamondDrill
                | PickupKind::UpVineBurst
                | PickupKind::UpPaintOrange
                | PickupKind::UpPaintGreen
                | PickupKind::UpOxygen
                | PickupKind::UpMagnetBoots
                | PickupKind::UpLongHook
                | PickupKind::UpDoubleGust
                | PickupKind::UpTurboDrill
        )
    }
}

#[derive(Clone, Debug)]
pub struct Pickup {
    pub id: u32,
    pub kind: PickupKind,
    pub x: f32,
    pub y: f32,
    pub taken: bool,
    pub respawn: i32,
    pub respawn_timer: i32,
    pub bob: i32,
}

#[derive(Clone, Debug)]
pub struct Fragment {
    pub id: u32,
    pub x: f32,
    pub y: f32,
    pub taken: bool,
    pub hint: &'static str,
}

#[derive(Clone, Debug)]
pub struct Shrine {
    pub id: usize,
    pub x: f32,
    pub y: f32,
    pub active: bool,
    pub name: &'static str,
}

#[derive(Clone, Debug)]
pub struct Beacon {
    pub id: u32,
    pub x: f32,
    pub y: f32,
    pub color: u8,
    pub lit: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ZoneKind {
    Updraft,
    Bubbles,
    /// Tormenta eléctrica: caen rayos sobre la columna del jugador
    Storm,
}

#[derive(Clone, Debug)]
pub struct Zone {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub kind: ZoneKind,
    pub force: f32,
}

#[derive(Clone, Debug)]
pub struct Sunflower {
    pub id: u32,
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ChestLoot {
    Orbs(i32),
    HeartContainer,
    Seeds(i32),
}

#[derive(Clone, Debug)]
pub struct Chest {
    pub id: u32,
    pub x: f32,
    pub y: f32,
    pub opened: bool,
    pub loot: ChestLoot,
    pub hidden: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NpcKind {
    Elder,
    Kid,
    Merchant,
    Sailor,
    Robot,
    Sage,
    /// Minera (3.11): vende las mejoras del taladro en todos los reinos
    Miner,
}

impl NpcKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            NpcKind::Elder => "elder",
            NpcKind::Kid => "kid",
            NpcKind::Merchant => "merchant",
            NpcKind::Sailor => "sailor",
            NpcKind::Robot => "robot",
            NpcKind::Sage => "sage",
            NpcKind::Miner => "miner",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ShopKind {
    HeartContainer,
    TreasureMap,
    OrbMagnet,
    DashTurbo,
    SeedPouch,
    RapidInk,
    PulseAmp,
    BlockPack,
    /// Broca Ancha (3.11): el Super Taladro y el pisotón abren 5 de ancho
    WideDrill,
    /// Detector de Vetas (3.11): las vetas brillan y las de gemas dan el doble
    VeinSense,
}

impl ShopKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            ShopKind::HeartContainer => "heart_container",
            ShopKind::TreasureMap => "treasure_map",
            ShopKind::OrbMagnet => "orb_magnet",
            ShopKind::DashTurbo => "dash_turbo",
            ShopKind::SeedPouch => "seed_pouch",
            ShopKind::RapidInk => "rapid_ink",
            ShopKind::PulseAmp => "pulse_amp",
            ShopKind::BlockPack => "block_pack",
            ShopKind::WideDrill => "wide_drill",
            ShopKind::VeinSense => "vein_sense",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            ShopKind::HeartContainer => "EXTRA HEART",
            ShopKind::TreasureMap => "TREASURE MAP",
            ShopKind::OrbMagnet => "ORB MAGNET",
            ShopKind::DashTurbo => "TURBO DASH",
            ShopKind::SeedPouch => "SEED BAG",
            ShopKind::RapidInk => "QUICK INK",
            ShopKind::PulseAmp => "AMPLIFIED PULSE",
            ShopKind::BlockPack => "BOX OF 20 BLOCKS",
            ShopKind::WideDrill => "WIDE BIT",
            ShopKind::VeinSense => "VEIN SENSE",
        }
    }
}

#[derive(Clone, Debug)]
pub struct ShopItem {
    pub kind: ShopKind,
    pub price: i32,
    pub sold: bool,
}

#[derive(Clone, Debug)]
pub struct Npc {
    pub id: u32,
    pub kind: NpcKind,
    pub name: &'static str,
    pub x: f32,
    pub y: f32,
    pub lines: Vec<&'static str>,
    pub line: usize,
    pub shop: Vec<ShopItem>,
}

/// Misión de un aldeano: buscar un objeto perdido y devolvérselo.
#[derive(Clone, Debug)]
pub struct Quest {
    pub npc: usize,
    pub item: &'static str,
    pub offer: &'static str,
    pub waiting: &'static str,
    pub thanks: &'static str,
    /// 0 sin aceptar, 1 aceptada, 2 objeto encontrado, 3 completada
    pub state: u8,
    pub found: bool,
    pub reward_orbs: i32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TrialState {
    Idle,
    Running,
    Done,
}

#[derive(Clone, Debug)]
pub struct Trial {
    pub id: u32,
    pub name: &'static str,
    pub x: f32,
    pub y: f32,
    pub rings: Vec<(f32, f32)>,
    pub time_limit: i32,
    pub timer: i32,
    pub mask: u32,
    pub state: TrialState,
    pub cooldown: i32,
}

/// Desafío de Combate (3.7): tótem que lanza 3 oleadas de enemigos del reino.
#[derive(Clone, Debug)]
pub struct Brawl {
    pub id: u32,
    pub name: &'static str,
    pub x: f32,
    pub y: f32,
    pub c: i32,
    pub foot_row: i32,
    pub kinds: Vec<EnemyKind>,
    /// Índices (en `enemies`) de los enemigos reservados para las oleadas
    pub enemies: Vec<usize>,
    pub running: bool,
    pub wave: u8,
    pub timer: i32,
    /// Respiro entre oleadas (fotogramas)
    pub pause: i32,
    pub cooldown: i32,
    pub wins: i32,
}

#[derive(Clone, Debug)]
pub struct Secret {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub found: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DecorKind {
    HouseA,
    HouseB,
    Lamp,
    Sign,
    Fence,
    Crate,
    Barrel,
    Bush,
    BigTree,
    Crane,
    Chimney,
    Lighthouse,
    Mast,
    Statue,
    Rock,
    Flowers,
    Tent,
    Pillar,
    Anchor,
    Antenna,
    Clock,
    Gear,
    Organ,
    Harp,
    Igloo,
    SnowPine,
    /// Yunque y horno de la Aldea de la Forja (R-8)
    Anvil,
    Furnace,
    /// Tina de jabón y aro de pompas gigante de la Aldea Jabonera (R-10)
    Tub,
    Wand,
    /// Arco de faroles de papel y tótem del búho del Bosque de Faroles (R-11)
    LanternArch,
    OwlTotem,
    /// Regadera, maceta con flor y dedal del Jardín del Gigante (R-12)
    WateringCan,
    FlowerPot,
    Thimble,
    /// Telescopio, planetario de esferas y roca lunar del Observatorio (R-13)
    Telescope,
    Orrery,
    MoonRock,
    /// Tijeras gigantes, lápices de colores y barquito de papel del Taller (R-14)
    GiantScissors,
    Pencils,
    PaperBoat,
    /// Palmera, cactus y reloj de arena gigante de las Dunas (R-15)
    Palm,
    Cactus,
    Hourglass,
    /// Cama, cubos de juguete y lamparita del Valle de los Sueños (R-16)
    Bed,
    ToyBlocks,
    NightLamp,
    /// Carrusel, puesto de feria y estante de cohetes de la Feria de Fuegos (R-17)
    Carousel,
    FairStall,
    RocketRack,
    /// Poste de señales, tanque de agua y vagón de carbón de las Cumbres (R-18)
    SignalPost,
    WaterTower,
    CoalWagon,
    /// Boya y secadero de redes del Puerto de Mareas (R-19)
    Buoy,
    NetRack,
    /// Espantapájaros y casita de pájaros del Bosque de las Estaciones (R-20)
    Scarecrow,
    Birdhouse,
    /// Sled and stack of presents of the Snow Globe Village (R-21)
    Sled,
    GiftStack,
    /// Pagoda and stone lantern of the Bamboo Peaks (R-22)
    Pagoda,
    StoneLantern,
    /// Gravestone and candelabra of the Haunted Manor (R-23)
    Gravestone,
    Candelabra,
    /// Obelisk and sundial of the Temple of Ages (R-24)
    Obelisk,
    Sundial,
    /// A door standing alone in a field, a giant flower and an empty swing
    /// set of Pastel Reverie (R-25)
    LoneDoor,
    GiantFlower,
    SwingSet,
    /// Humming Halls (R-26): an honest exit sign (it only glows in the dark),
    /// a lying exit sign (it only glows while the lights are on), a door set
    /// into the wall that doesn't open, a water cooler and an office plant
    ExitSign,
    FalseExit,
    WallDoor,
    WaterCooler,
    OfficePlant,
    /// Corrupted Cartridge (R-27): a sign whose letters keep swapping, a
    /// floating fragment of a tile, a debug terminal, a column of colour
    /// bars and a giant mouse cursor stuck in the scenery
    GarbledSign,
    TileFragment,
    DebugTerminal,
    ColorBars,
    BigCursor,
    /// Dusk Plaza (R-28): a potted palm, a marble bust on a plinth, a neon
    /// sign, a mall bench and a dry fountain with a coin-wishing basin
    PottedPalm,
    PlinthBust,
    NeonSign,
    MallBench,
    DryFountain,
    /// Bounce Fair (R-29): a bunting pole, a candy-striped tent, a bunch of
    /// balloons, a Ferris wheel and a prize stand
    BuntingPole,
    CandyTent,
    BalloonBunch,
    FerrisWheel,
    PrizeStand,
    /// Flipper Heights (R-30): a blinking neon arrow, a scoreboard, a gear
    /// and spring of the tilt mechanism and an arcade stool
    NeonArrow,
    Scoreboard,
    GearSpring,
    ArcadeStool,
    /// Windmill and hay bale of the Windmill Highlands (R-31)
    Windmill,
    HayBale,
    /// Velvet curtain, footlight row, costume rack and prompter's box of the
    /// Shadow Playhouse (R-32)
    Curtain,
    Footlights,
    CostumeRack,
    PromptBox,
    /// Gear pile and steam pipe of the Gearwork Foundry (R-33; its furnaces
    /// and anvils are the ones of the Ember Volcano)
    GearPile,
    SteamPipe,
    /// Acacia tree, termite mound and talking drum of the Boomerang Savanna
    /// (R-34)
    Acacia,
    TermiteMound,
    TalkingDrum,
    /// Giant hive, clover patch and honey pot of the Honeycomb Apiary (R-35)
    GiantHive,
    CloverPatch,
    HoneyPot,
    /// Sea fan, anchor post and coral arch of the Coral Caldera (R-36)
    SeaFan,
    AnchorPost,
    CoralArch,
    /// Rose window, stone pillar and brazier stand of the Prism Citadel (R-37)
    RoseWindow,
    StonePillar,
    BrazierStand,
    /// Alchemy shelf, copper still and book stack of the Alchemist's Cellar (R-38)
    AlchemyShelf,
    CopperStill,
    BookStack,
    /// Giant spool, knitted tree and button flower of Yarnwick (R-39)
    SpoolTower,
    KnitTree,
    ButtonFlower,
    /// Letter box, pile of parcels and pigeon perch of Postmark Station (R-40)
    MailPost,
    ParcelPile,
    PigeonPerch,
    /// Rib arch, tree fern and dinosaur egg of Fossil Hollow (R-41)
    RibArch,
    FernTree,
    DinoEgg,
}

impl DecorKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            DecorKind::HouseA => "house_a",
            DecorKind::HouseB => "house_b",
            DecorKind::Lamp => "lamp",
            DecorKind::Sign => "sign",
            DecorKind::Fence => "fence",
            DecorKind::Crate => "crate",
            DecorKind::Barrel => "barrel",
            DecorKind::Bush => "bush",
            DecorKind::BigTree => "big_tree",
            DecorKind::Crane => "crane",
            DecorKind::Chimney => "chimney",
            DecorKind::Lighthouse => "lighthouse",
            DecorKind::Mast => "mast",
            DecorKind::Statue => "statue",
            DecorKind::Rock => "rock",
            DecorKind::Flowers => "flowers",
            DecorKind::Tent => "tent",
            DecorKind::Pillar => "pillar",
            DecorKind::Anchor => "anchor",
            DecorKind::Antenna => "antenna",
            DecorKind::Clock => "clock",
            DecorKind::Gear => "gear",
            DecorKind::Organ => "organ",
            DecorKind::Harp => "harp",
            DecorKind::Igloo => "igloo",
            DecorKind::SnowPine => "snow_pine",
            DecorKind::Anvil => "anvil",
            DecorKind::Furnace => "furnace",
            DecorKind::Tub => "tub",
            DecorKind::Wand => "wand",
            DecorKind::LanternArch => "lantern_arch",
            DecorKind::OwlTotem => "owl_totem",
            DecorKind::WateringCan => "watering_can",
            DecorKind::FlowerPot => "flower_pot",
            DecorKind::Thimble => "thimble",
            DecorKind::Telescope => "telescope",
            DecorKind::Orrery => "orrery",
            DecorKind::MoonRock => "moon_rock",
            DecorKind::GiantScissors => "giant_scissors",
            DecorKind::Pencils => "pencils",
            DecorKind::PaperBoat => "paper_boat",
            DecorKind::Palm => "palm",
            DecorKind::Cactus => "cactus",
            DecorKind::Hourglass => "hourglass",
            DecorKind::Bed => "bed",
            DecorKind::ToyBlocks => "toy_blocks",
            DecorKind::NightLamp => "night_lamp",
            DecorKind::Carousel => "carousel",
            DecorKind::FairStall => "fair_stall",
            DecorKind::RocketRack => "rocket_rack",
            DecorKind::SignalPost => "signal_post",
            DecorKind::WaterTower => "water_tower",
            DecorKind::CoalWagon => "coal_wagon",
            DecorKind::Buoy => "buoy",
            DecorKind::NetRack => "net_rack",
            DecorKind::Scarecrow => "scarecrow",
            DecorKind::Birdhouse => "birdhouse",
            DecorKind::Sled => "sled",
            DecorKind::GiftStack => "gift_stack",
            DecorKind::Pagoda => "pagoda",
            DecorKind::StoneLantern => "stone_lantern",
            DecorKind::Gravestone => "gravestone",
            DecorKind::Candelabra => "candelabra",
            DecorKind::Obelisk => "obelisk",
            DecorKind::Sundial => "sundial",
            DecorKind::LoneDoor => "lone_door",
            DecorKind::GiantFlower => "giant_flower",
            DecorKind::SwingSet => "swing_set",
            DecorKind::ExitSign => "exit_sign",
            DecorKind::FalseExit => "false_exit",
            DecorKind::WallDoor => "wall_door",
            DecorKind::WaterCooler => "water_cooler",
            DecorKind::OfficePlant => "office_plant",
            DecorKind::GarbledSign => "garbled_sign",
            DecorKind::TileFragment => "tile_fragment",
            DecorKind::DebugTerminal => "debug_terminal",
            DecorKind::ColorBars => "color_bars",
            DecorKind::BigCursor => "big_cursor",
            DecorKind::PottedPalm => "potted_palm",
            DecorKind::PlinthBust => "plinth_bust",
            DecorKind::NeonSign => "neon_sign",
            DecorKind::MallBench => "mall_bench",
            DecorKind::DryFountain => "dry_fountain",
            DecorKind::BuntingPole => "bunting_pole",
            DecorKind::CandyTent => "candy_tent",
            DecorKind::BalloonBunch => "balloon_bunch",
            DecorKind::FerrisWheel => "ferris_wheel",
            DecorKind::PrizeStand => "prize_stand",
            DecorKind::NeonArrow => "neon_arrow",
            DecorKind::Scoreboard => "scoreboard",
            DecorKind::GearSpring => "gear_spring",
            DecorKind::ArcadeStool => "arcade_stool",
            DecorKind::Windmill => "windmill",
            DecorKind::HayBale => "hay_bale",
            DecorKind::Curtain => "curtain",
            DecorKind::Footlights => "footlights",
            DecorKind::CostumeRack => "costume_rack",
            DecorKind::PromptBox => "prompt_box",
            DecorKind::GearPile => "gear_pile",
            DecorKind::SteamPipe => "steam_pipe",
            DecorKind::Acacia => "acacia",
            DecorKind::TermiteMound => "termite_mound",
            DecorKind::TalkingDrum => "talking_drum",
            DecorKind::GiantHive => "giant_hive",
            DecorKind::CloverPatch => "clover_patch",
            DecorKind::HoneyPot => "honey_pot",
            DecorKind::SeaFan => "sea_fan",
            DecorKind::AnchorPost => "anchor_post",
            DecorKind::CoralArch => "coral_arch",
            DecorKind::RoseWindow => "rose_window",
            DecorKind::StonePillar => "stone_pillar",
            DecorKind::BrazierStand => "brazier_stand",
            DecorKind::AlchemyShelf => "alchemy_shelf",
            DecorKind::CopperStill => "copper_still",
            DecorKind::BookStack => "book_stack",
            DecorKind::SpoolTower => "spool_tower",
            DecorKind::KnitTree => "knit_tree",
            DecorKind::ButtonFlower => "button_flower",
            DecorKind::MailPost => "mail_post",
            DecorKind::ParcelPile => "parcel_pile",
            DecorKind::PigeonPerch => "pigeon_perch",
            DecorKind::RibArch => "rib_arch",
            DecorKind::FernTree => "fern_tree",
            DecorKind::DinoEgg => "dino_egg",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Decor {
    pub kind: DecorKind,
    /// Centro horizontal y pie (y del suelo) en píxeles lógicos.
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProjectileKind {
    Paint,
    Pulse,
    Shockwave,
    BossOrb,
    Rock,
    /// Estrella fugaz (se atrapa para ganar orbes)
    Star,
    /// Rayito que deja caer el Nubarrón
    Bolt,
    /// Semilla escupida por la Planta Mordisco
    Seed,
    /// Engranaje lanzado por el Cucú y el Gran Relojero
    Gear,
    /// Nota musical: la tuya (X en R-6) o las del Maestro Sinfónico
    Note,
    /// Esquirla de hielo (X en R-7): vuela en arco y congela el agua
    Ice,
    /// Bola de nieve del muñeco y del Yeti
    Snowball,
    /// Bola de magma de la salamandra y del Coloso de Magma (R-8)
    Magma,
    /// Rayo de luz del Prisma Vigía y del Arlequín (R-9). Si cruza uno de tus
    /// espejos, sale reflejado: pasa a ser tuyo y busca al Arlequín
    Light,
    /// Gota de espuma que deja caer la Ballena de Espuma (R-10)
    Foam,
    /// Pluma de sombra que suelta el Búho Eclipse (R-11)
    Feather,
    /// Esquirla de cometa que suelta el Cometa Errante (R-13)
    Shard,
    /// Dardo de papel que suelta la Grulla Monarca (R-14)
    PaperDart,
    /// Terrón de arena que suelta el Buitre de las Dunas (R-15)
    SandClump,
    /// Aguijón que lanza el Escorpión del Reloj en su furia (R-15)
    Stinger,
    /// Pesadilla que lanza El Insomne (R-16)
    NightmareOrb,
    /// Brasa que escupe el Fénix de Pólvora (R-17)
    Ember,
    /// Carbón encendido que lanza el Expreso de Hierro en su furia (R-18)
    Coal,
    /// Perla que escupe el Rey Campana (R-19)
    Pearl,
    /// Bellota que cae de las copas cuando brama el Ciervo Anciano (R-20)
    Acorn,
    /// Gumdrops that rain down when the Gingerbread Golem shakes the globe (R-21)
    Candy,
    /// Leaf blade that the Jade Mantis throws along the ground in its fury (R-22)
    LeafBlade,
    /// Ghost flame of the Phantom Duke (R-23): drifts right through walls
    GhostFlame,
    /// Static spark of the floatie tellies and the Dreaming Set (R-25):
    /// drifts straight through anything
    StaticSpark,
    /// Buzz spark of the flicker tubes and Old Flicker (R-26): falls from
    /// the ceiling and fizzles out on the floor
    BuzzSpark,
    /// Glitch pixel of the Fragmented Sprite (R-27): flies straight and
    /// pops on the first wall
    GlitchPixel,
    /// Confetti (R-29): bursts of it puffed out by Grand Puff in its fury;
    /// it flutters down slowly
    Confetti,
    /// Tilt spark (R-30): a crackling spark the Jackpot Warden throws at
    /// you; it flies straight and fizzles on walls
    TiltSpark,
}

impl ProjectileKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            ProjectileKind::Paint => "paint",
            ProjectileKind::Pulse => "pulse",
            ProjectileKind::Shockwave => "shockwave",
            ProjectileKind::BossOrb => "boss_orb",
            ProjectileKind::Rock => "rock",
            ProjectileKind::Star => "star",
            ProjectileKind::Bolt => "bolt",
            ProjectileKind::Seed => "seed",
            ProjectileKind::Gear => "gear",
            ProjectileKind::Note => "note",
            ProjectileKind::Ice => "ice",
            ProjectileKind::Snowball => "snowball",
            ProjectileKind::Magma => "magma",
            ProjectileKind::Light => "light",
            ProjectileKind::Foam => "foam",
            ProjectileKind::Feather => "feather",
            ProjectileKind::Shard => "shard",
            ProjectileKind::PaperDart => "paper_dart",
            ProjectileKind::SandClump => "sand_clump",
            ProjectileKind::Stinger => "stinger",
            ProjectileKind::NightmareOrb => "nightmare_orb",
            ProjectileKind::Ember => "ember",
            ProjectileKind::Coal => "coal",
            ProjectileKind::Pearl => "pearl",
            ProjectileKind::Acorn => "acorn",
            ProjectileKind::Candy => "candy",
            ProjectileKind::LeafBlade => "leaf_blade",
            ProjectileKind::GhostFlame => "ghost_flame",
            ProjectileKind::StaticSpark => "static_spark",
            ProjectileKind::BuzzSpark => "buzz_spark",
            ProjectileKind::GlitchPixel => "glitch_pixel",
            ProjectileKind::Confetti => "confetti",
            ProjectileKind::TiltSpark => "tilt_spark",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Projectile {
    pub id: u32,
    pub kind: ProjectileKind,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub color: u8,
    pub life: i32,
    pub max_life: i32,
    pub player_owned: bool,
    pub radius: f32,
}

#[derive(Clone, Debug, Default)]
pub struct Upgrades {
    pub double_jump: bool,
    pub diamond_drill: bool,
    pub paint_orange: bool,
    pub paint_green: bool,
    pub oxygen_tank: bool,
    pub magnet_boots: bool,
    pub treasure_map: bool,
    pub orb_magnet: bool,
    pub dash_turbo: bool,
    pub rapid_ink: bool,
    pub pulse_amp: bool,
    pub long_hook: bool,
    pub double_gust: bool,
    /// Enredadera Relámpago (3.9, R-1)
    pub vine_burst: bool,
    /// Broca Ancha (3.11)
    pub wide_drill: bool,
    /// Detector de Vetas (3.11)
    pub vein_sense: bool,
    /// Turbotaladro (3.11)
    pub turbo_drill: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StuckState {
    None,
    WallLeft,
    WallRight,
    Ceiling,
}

impl StuckState {
    pub fn as_str(&self) -> &'static str {
        match self {
            StuckState::None => "none",
            StuckState::WallLeft => "wall_left",
            StuckState::WallRight => "wall_right",
            StuckState::Ceiling => "ceiling",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Player {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub vx: f32,
    pub vy: f32,
    pub facing: f32,
    pub on_ground: bool,
    pub coyote: i32,
    pub jump_buffer: i32,
    pub air_jumps: i32,
    pub jump_rising: bool,
    pub hp: i32,
    pub max_hp: i32,
    pub invuln: i32,
    pub climbing: bool,
    pub swimming: bool,
    pub gliding: bool,
    pub stuck: StuckState,
    pub oxygen: i32,
    pub max_oxygen: i32,
    pub polarity: i8,
    pub polarity_cooldown: i32,
    pub paint_color: u8,
    pub seeds: i32,
    pub max_seeds: i32,
    pub tool_cooldown: i32,
    pub drilling: i32,
    pub shooting: i32,
    pub dash_timer: i32,
    pub dash_cooldown: i32,
    pub slamming: bool,
    pub anim: u32,
    pub land_timer: i32,
    pub last_safe_x: f32,
    pub last_safe_y: f32,
    pub death_timer: i32,
    pub blocks: i32,
    pub max_blocks: i32,
    pub hooked: bool,
    pub hook_x: f32,
    pub hook_y: f32,
    pub rope: f32,
    pub gusts: i32,
    /// Fotogramas restantes de Estrella Prisma (invencible)
    pub star_timer: i32,
    /// Super Taladro hacia arriba (3.8): fotogramas restantes
    pub drill_up: i32,
    /// Ya usaste el Super Taladro en este salto (se recarga al tocar suelo)
    pub drill_air: bool,
    /// Ya usaste también la carga extra del Turbotaladro (3.11)
    pub drill_extra: bool,
    /// 3.11.1: el pisotón viene atravesando vetas en cadena (no pinta ni cava al caer)
    pub slam_chain: bool,
}

/// Pararrayos: se carga cuando un rayo cae cerca. Los de arena aturden al Titán.
#[derive(Clone, Debug)]
pub struct Rod {
    pub x: f32,
    pub y: f32,
    pub charged: bool,
    pub arena: bool,
    pub glow: i32,
}

/// 3.41 Wonders: a golden orb of an Orb Shower (falling, or resting on the
/// ground until `life` runs out)
#[derive(Clone, Copy, Debug)]
pub struct WonderOrb {
    pub x: f32,
    pub y: f32,
    pub vy: f32,
    pub life: i32,
    pub resting: bool,
}

/// 3.41 Wonders: the Wishing Star (falling, then on the ground for `life`
/// frames)
#[derive(Clone, Copy, Debug)]
pub struct WishStar {
    pub x: f32,
    pub y: f32,
    pub vy: f32,
    pub landed: bool,
    pub life: i32,
}

/// R-32: a cardboard prop that casts a shadow. Its body is the block of
/// cells (c, r) with size w x h; `len` is how far its shadow reaches and
/// `cur` its signed length right now (positive to the right)
#[derive(Clone, Copy, Debug)]
pub struct Caster {
    pub c: i32,
    pub r: i32,
    pub w: i32,
    pub h: i32,
    pub len: i32,
    pub cur: i32,
}

/// R-33: a gear rotor: its hub at (c, r) and one arm `len` cells long
/// pointing `dir` (0 north, 1 east, 2 south, 3 west)
#[derive(Clone, Copy, Debug)]
pub struct Rotor {
    pub c: i32,
    pub r: i32,
    pub len: i32,
    pub dir: u8,
}

/// R-34: the boomerang in flight (`back` once it turned for your hand)
#[derive(Clone, Copy, Debug)]
pub struct Boomerang {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub t: i32,
    pub back: bool,
}

/// R-35: a flying glob of golden honey (X)
#[derive(Clone, Copy, Debug)]
pub struct HoneyGlob {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub life: i32,
}

/// R-37: a chromatic prism beam (Y) of the active lens color (1 ruby, 2 emerald, 3 sapphire)
#[derive(Clone, Copy, Debug)]
pub struct PrismRay {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub color: u8,
    pub life: i32,
}

/// R-38: an arcing transmutation flask (X)
#[derive(Clone, Copy, Debug)]
pub struct AlchemyFlask {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub life: i32,
}

/// R-40: a parcel you can stand on and trade places with once it wears your
/// stamp. `x` is its center and `y` the floor under it
#[derive(Clone, Copy, Debug)]
pub struct Parcel {
    pub x: f32,
    pub y: f32,
    pub vy: f32,
    pub home_x: f32,
    pub home_y: f32,
    /// It fell into the glue or got flattened: frames until it is back home
    pub lost: i32,
    /// Frames it has been away from its shelf
    pub away: i32,
}

/// R-40: what your stamp is stuck to
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stamped {
    Nothing,
    Parcel(usize),
    Critter(usize),
}

/// R-40 (stamps) and R-41 (pebbles): something small you throw
#[derive(Clone, Copy, Debug)]
pub struct Toss {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub life: i32,
}

/// R-34: what a totem or a rope does when the boomerang hits it (c, r):
/// open the reed gates, lay the drawbridge or drop a log, in the cells
/// c0..=c1 x r0..=r1 (see `sim/savanna.rs`)
#[derive(Clone, Copy, Debug)]
pub struct Link {
    pub c: i32,
    pub r: i32,
    pub c0: i32,
    pub r0: i32,
    pub c1: i32,
    pub r1: i32,
    pub kind: u8,
}

/// R-34: a log falling from a cut rope
#[derive(Clone, Copy, Debug)]
pub struct FallingLog {
    pub x: f32,
    pub y: f32,
    pub vy: f32,
}

/// Rayo: aviso en la columna `x` y luego impacto.
#[derive(Clone, Debug)]
pub struct Strike {
    pub x: f32,
    pub top: f32,
    pub bottom: f32,
    pub warn: i32,
    pub hit: i32,
    pub from_boss: bool,
}

/// Lugar de pesca: X lanza el sedal, A recoge cuando pica.
#[derive(Clone, Debug)]
pub struct FishingSpot {
    pub x: f32,
    pub y: f32,
    pub bob_x: f32,
    pub bob_y: f32,
}

/// Compuerta del tiempo: se abre mientras se pisan sus placas (todas si `need_all`).
#[derive(Clone, Debug)]
pub struct TimeGate {
    pub plates: Vec<(i32, i32)>,
    pub gates: Vec<(i32, i32)>,
    pub need_all: bool,
    pub open: bool,
    /// Sigue abierta unos instantes tras soltar la placa
    pub hold: i32,
    /// Ya se contó que el eco la sostuvo (logro y aviso)
    pub echo_credit: bool,
}

/// R-6: campana que suena al darle con una nota.
#[derive(Clone, Debug)]
pub struct Bell {
    pub c: i32,
    pub r: i32,
    /// Fotogramas que sigue vibrando (en la arena, el acorde dura mientras vibra)
    pub lit: i32,
    /// Campana de la arena del Maestro (las tres juntas lo aturden)
    pub arena: bool,
    /// Ya sonó alguna vez (premio y logro)
    pub rung: bool,
}

#[derive(Clone, Debug)]
pub enum RealmEvent {
    Sfx(&'static str),
    Haptic(&'static str),
    /// 3.19: un enemigo cayó (para el Bestiario del cliente)
    Kill {
        kind: &'static str,
        golden: bool,
    },
    Cleared {
        realm_index: usize,
        score: i32,
        /// 3.49: orbs earned since this run last went through the portal
        new_orbs: i32,
        relics: i32,
        explored_pct: u32,
        time_frames: u64,
        secrets: i32,
        chests: i32,
    },
}

#[derive(Clone, Debug)]
pub struct FxEvent {
    pub kind: u8,
    pub x: f32,
    pub y: f32,
    pub color: u8,
    pub n: u8,
}

#[derive(Clone, Debug)]
pub struct TextEvent {
    pub x: f32,
    pub y: f32,
    pub color: u8,
    pub text: String,
}

/// R-9: portal abierto sobre la cara de un espejo. (c, r) es la casilla del
/// espejo y (nx, ny) la normal que apunta al lado libre por donde se sale.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MirrorPortal {
    pub c: i32,
    pub r: i32,
    pub nx: i8,
    pub ny: i8,
}

/// R-10: tipos de pompa
pub mod pompa {
    /// Disparada con X: avanza, frena y sube. Si toca un enemigo lo atrapa;
    /// si caes encima, revienta y rebotas
    pub const SHOT: u8 = 0;
    /// Con un enemigo adentro: sube despacio y te lleva montado
    pub const TRAP: u8 = 1;
    /// Del burbujero: sube recto y te lleva montado
    pub const VENT: u8 = 2;
    /// Del Pez Pompero: si te toca, te encierra y te eleva un rato
    pub const HOSTILE: u8 = 3;
}

/// R-10: pompa de jabón
#[derive(Clone, Debug)]
pub struct Pompa {
    pub id: u32,
    pub kind: u8,
    pub x: f32,
    pub y: f32,
    pub r: f32,
    pub vx: f32,
    pub vy: f32,
    pub life: i32,
    /// Enemigo atrapado (índice) o -1
    pub enemy: i32,
    /// Altura (centro) donde deja de subir
    pub top: f32,
}

/// R-13: estrella fugaz que lanzas con Y
#[derive(Clone, Copy, Debug)]
pub struct AstroStar {
    pub id: u32,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub life: i32,
}

/// R-16: bicho dormido por la canción de cuna; duerme en la casilla DOZE (c, r)
#[derive(Clone, Copy, Debug)]
pub struct Sleeper {
    pub enemy: i32,
    pub c: i32,
    pub r: i32,
    pub timer: i32,
}

/// R-16: nota de la canción de cuna que vuela
#[derive(Clone, Copy, Debug)]
pub struct Lullaby {
    pub id: u32,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub life: i32,
}

/// R-17: chispa (X, `kind` 0) o cohete (Y, `kind` 1) en vuelo
#[derive(Clone, Copy, Debug)]
pub struct FwShot {
    pub id: u32,
    pub kind: u8,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub life: i32,
    /// Altura (y) donde el cohete abre su palmera
    pub burst_y: f32,
}

/// R-10: burbujero (casilla VENT) y su temporizador
#[derive(Clone, Copy, Debug)]
pub struct Vent {
    pub c: i32,
    pub r: i32,
    pub timer: i32,
}

/// R-11: farol lanzado con X. Vuela en arco y se queda donde cae (en el suelo
/// o colgado de una pared); su luz enciende los bloques de luz y disuelve los
/// de sombra en un radio de 3,5 casillas
#[derive(Clone, Debug)]
pub struct Farol {
    pub id: u32,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    /// 0 = en el aire, 1 = apoyado en el suelo, 2 = colgado de una pared
    pub rest: u8,
    /// Lado de la pared de la que cuelga (-1 / 1)
    pub wall: f32,
    pub age: i32,
}

/// 3.32: what stands in one room of a house. Each spot holds a furniture id
/// (0 = empty); `paper` and `flooring` index the wallpapers and floors.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HomeRoom {
    pub floor: [u8; HOME_FLOOR_SLOTS],
    pub wall: [u8; HOME_WALL_SLOTS],
    pub paper: u8,
    pub flooring: u8,
}

pub const HOME_FLOOR_SLOTS: usize = 4;
pub const HOME_WALL_SLOTS: usize = 3;

/// 3.32: the enterable houses of a realm (3.33: every realm has at least
/// one; R-1 Root Village has two). See `sim/home.rs`.
#[derive(Clone, Debug)]
pub struct Home {
    pub enabled: bool,
    /// The realm (picks the save keys, the names and the starter look)
    pub level: usize,
    /// Rows of the realm you play in (the rooms go in rows under them)
    pub base_rows: usize,
    /// One per house. In R-1: 0 = your house (House A), 1 = the guest
    /// cottage (House B)
    pub rooms: Vec<HomeRoom>,
    /// Bits of the furniture ids bought from the Barter Owl (shared by the
    /// houses of every realm)
    pub owned: u32,
    /// From the client: guardians beaten, fish caught, chests opened,
    /// achievements earned (they unlock furniture)
    pub prog: [i32; 4],
    /// The room you are in (-1 = outdoors)
    pub inside: i8,
    /// The spot you stand at inside (-1 = none)
    pub at: i8,
    /// The door you stand at outdoors (-1 = none)
    pub near: i8,
    /// Outdoor doors (x center, y of the ground), one per house
    pub doors: Vec<(f32, f32)>,
    /// Top-left cell of each room's shell
    pub origin: Vec<(i32, i32)>,
    /// Changes whenever the layout changes (the client saves it then)
    pub seq: u32,
    pub sent_seq: u32,
}

/// R-28: your shopping cart (Y drops it, Y again calls it back). It is
/// pushed, carried by escalators and walkways, ridden, and presses the cart
/// plates. Not saved: it rolls home when you travel or respawn
#[derive(Clone, Copy, Debug, Default)]
pub struct Trolley {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub on_ground: bool,
    /// Frames left of the lift up the next escalator step
    pub lift: i32,
}

/// R-29: a balloon platform: a board hung under a big balloon. Pumped taut
/// it rises slowly (carrying you), puffy it hovers, flat it sinks back down.
/// Not saved: it goes back home when you travel, respawn or load
#[derive(Clone, Copy, Debug, Default)]
pub struct Balloon {
    /// Left edge and top of the board (you stand at `y`)
    pub x: f32,
    pub y: f32,
    /// The lowest and highest the board goes
    pub low_y: f32,
    pub high_y: f32,
    /// Where it starts (and goes back to)
    pub start_y: f32,
    pub stage: u8,
    pub start_stage: u8,
    /// Frames left of the shake after you pump it past taut
    pub wobble: i32,
}

/// 3.50: how a moving platform travels
#[derive(Clone, Copy, Debug)]
pub enum FerryPath {
    /// Back and forth between two points (left edge, top), smoothly
    Line { x0: f32, y0: f32, x1: f32, y1: f32, period: f32 },
    /// R-3: it goes to the second point while your pole is red (+) and to the
    /// first one while it is blue (-)
    Pole { x0: f32, y0: f32, x1: f32, y1: f32 },
    /// R-5: around a dial (a negative period turns the other way)
    Dial { cx: f32, cy: f32, r: f32, period: f32 },
}

/// 3.50: a moving platform (see sim/ferry.rs). Not saved
#[derive(Clone, Copy, Debug)]
pub struct Ferry {
    /// Left edge and top (you stand at `y`)
    pub x: f32,
    pub y: f32,
    pub w: f32,
    /// Where it is along its path (0 to 1)
    pub t: f32,
    pub path: FerryPath,
}

/// R-30: a flipper. Every left flipper swings with X and every right one
/// with Y. It pivots at (`x`, `y`) on its wall and its tip points away from
/// it (`side` -1: pivot on the left, tip to the right). Not saved
#[derive(Clone, Copy, Debug, Default)]
pub struct Flipper {
    pub x: f32,
    pub y: f32,
    pub side: i8,
    pub len: f32,
    /// Current angle in radians: positive is tip down (at rest)
    pub angle: f32,
    /// Frames it stays up after a tap (or a gremlin's twitch)
    pub up_timer: i32,
    /// It rose this frame (what launches you, balls and critters)
    pub rising: bool,
}

/// R-30: a steel ball. Heavy: it rolls along flippers, bounces off bumpers,
/// knocks down drop targets and bowls over critters. When it drains (rests
/// off a flipper, or strays too far) it comes back to its hopper. Not saved
#[derive(Clone, Copy, Debug, Default)]
pub struct SteelBall {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub home_x: f32,
    pub home_y: f32,
    /// Frames until it drops out of its hopper again (it is gone till then)
    pub respawn: i32,
    /// Frames it has lain still off a flipper
    pub idle: i32,
    /// Only rolls in a fury rematch (multiball)
    pub fury_only: bool,
}

/// R-30: a pop bumper (a round post that pops you away)
#[derive(Clone, Copy, Debug, Default)]
pub struct Bumper {
    pub x: f32,
    pub y: f32,
    pub r: f32,
    pub flash: i32,
}

/// R-30: a slingshot (a rubber kicker that throws you sideways): its box and
/// the way it kicks
#[derive(Clone, Copy, Debug, Default)]
pub struct Sling {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub side: i8,
    pub flash: i32,
}

/// R-30: a rollover lane: run (or fly) through it to light its letter. All
/// the lanes of a group lit open that group's gate (group 255: the hidden
/// bonus lane)
#[derive(Clone, Copy, Debug, Default)]
pub struct Lane {
    pub x: f32,
    pub y: f32,
    pub group: u8,
    pub letter: u8,
    pub lit: bool,
}

/// R-30: a plunger: stand on it and hold ▼ to pull it back, let go to fly
#[derive(Clone, Copy, Debug, Default)]
pub struct Plunger {
    pub x: f32,
    pub y: f32,
    pub charge: i32,
}

/// R-30: a bank of drop targets and the gate it opens (-1 none)
#[derive(Clone, Debug, Default)]
pub struct TargetBank {
    pub cells: Vec<(i32, i32)>,
    pub gate: i32,
}

/// Block Magnet of R-1 (`sim/smash.rs`)
#[derive(Clone, Debug)]
pub struct Smash {
    pub on: bool,
    /// On only while the button is held
    pub held: bool,
    /// The button in the last step, and how long it has been held (-1: not counting)
    pub prev: bool,
    pub hold: i32,
    /// The block it flies to and the arrows it was chosen with
    pub target: Option<(i32, i32)>,
    pub steer: (f32, f32),
    /// Blocks of this streak
    pub count: i32,
    /// Row the rebuild is at (-1: not rebuilding)
    pub rebuild: i32,
    /// Frame it was last turned off: soon after it, the streak goes on
    pub ended: u64,
    /// Frames of the last sound, vibration, sparks and "+orbs" text
    pub sound: u64,
    pub buzz: u64,
    pub spark: u64,
    pub told: u64,
    /// Orbs the next text will tell
    pub orbs: i32,
    /// Ground it never breaks, by cell (filled in when it starts)
    pub keep: Vec<bool>,
}

impl Default for Smash {
    fn default() -> Self {
        Smash {
            on: false,
            held: false,
            prev: false,
            hold: -1,
            target: None,
            steer: (0.0, 0.0),
            count: 0,
            rebuild: -1,
            ended: 0,
            sound: 0,
            buzz: 0,
            spark: 0,
            told: 0,
            orbs: 0,
            keep: Vec::new(),
        }
    }
}

pub struct RealmWorld {
    pub realm: RealmId,
    pub level_index: usize,
    pub cols: usize,
    pub rows: usize,
    pub tiles: Vec<u8>,
    pub paint: Vec<u8>,
    pub tile_damage: Vec<u8>,
    pub explored: Vec<u8>,
    pub explored_cols: usize,
    pub explored_rows: usize,
    /// Fila de superficie por columna (cielo arriba, subsuelo abajo).
    pub surface_row: Vec<i16>,
    /// Fila donde empieza el mar (-1 si no hay).
    pub water_row: i32,
    pub player: Player,
    pub upgrades: Upgrades,
    pub enemies: Vec<Enemy>,
    pub guardian: Option<Guardian>,
    pub pickups: Vec<Pickup>,
    pub fragments: Vec<Fragment>,
    pub fragments_needed: i32,
    pub relics_total: i32,
    pub relics_collected: i32,
    pub shrines: Vec<Shrine>,
    pub beacons: Vec<Beacon>,
    pub zones: Vec<Zone>,
    pub sunflowers: Vec<Sunflower>,
    pub chests: Vec<Chest>,
    pub npcs: Vec<Npc>,
    pub trials: Vec<Trial>,
    pub secrets: Vec<Secret>,
    pub decor: Vec<Decor>,
    pub projectiles: Vec<Projectile>,
    pub portal_x: f32,
    pub portal_y: f32,
    pub portal_open: bool,
    pub respawn_shrine: usize,
    pub orbs: i32,
    pub score: i32,
    pub clock: u32,
    pub day_length: u32,
    pub has_day_night: bool,
    pub is_night: bool,
    pub camera_x: f32,
    pub camera_y: f32,
    pub shake: f32,
    pub frame: u64,
    pub hint: String,
    pub hint_timer: i32,
    pub hint_seq: u32,
    pub hint_sent_seq: u32,
    pub cleared: bool,
    pub clear_timer: i32,
    pub request_next: bool,
    /// 3.49: the bonus and the orbs this run has already paid through the
    /// portal, and the frame of its first exit (0: it never left)
    pub exit_paid: i32,
    pub exit_orbs: i32,
    pub exit_time: u64,
    pub prev_jump: bool,
    pub prev_fire: bool,
    pub prev_spin: bool,
    pub prev_up: bool,
    pub prev_run: bool,
    pub next_id: u32,
    pub deaths: u32,
    pub return_hold: i32,
    pub music: &'static str,
    pub music_candidate: &'static str,
    pub music_hold: i32,
    pub active_trial: Option<usize>,
    pub brawls: Vec<Brawl>,
    pub active_brawl: Option<usize>,
    /// Desafíos de Combate superados (cuenta repeticiones)
    pub brawl_wins: i32,
    /// 3.16: gong de la revancha (centro y suelo; 0 si el reino no tiene)
    pub gong_x: f32,
    pub gong_y: f32,
    /// 3.16: revancha en curso (guardián furioso), victorias, tiempo de la
    /// revancha actual, mejor tiempo (fotogramas, 0 = sin récord), espera
    /// tras calmarse y vida base del guardián
    pub fury: bool,
    pub fury_wins: i32,
    pub fury_time: i32,
    pub fury_best: i32,
    pub fury_cool: i32,
    pub fury_base_hp: i32,
    pub secrets_found: i32,
    pub chests_opened: i32,
    pub talk_npc: i32,
    pub quest: Option<Quest>,
    pub prev_build: bool,
    /// Assist mode is on this step (the client's setting; never saved)
    pub assist: bool,
    /// Assist mode: the hearts you had when a hit cost none (0 = no such hit).
    /// While it matches your hearts, the next hit costs one; healing clears it.
    pub assist_half: i32,
    pub blocks_placed: i32,
    /// Copia del mapa recién generado (el guardado sólo guarda diferencias)
    pub pristine_tiles: Vec<u8>,
    pub pristine_paint: Vec<u8>,
    pub rods: Vec<Rod>,
    pub strikes: Vec<Strike>,
    pub storm_timer: i32,
    /// Casillas de nube frágil: (índice, temporizador, fase 0 temblando / 1 rota)
    pub crumbles: Vec<(usize, i32, u8)>,
    pub fishing_spots: Vec<FishingSpot>,
    /// Pesca: (lugar, estado 0 nada / 1 esperando / 2 ¡pica! / 3 atrapado, temporizador)
    pub fishing: Option<(usize, u8, i32)>,
    pub last_catch: &'static str,
    pub fish_caught: i32,
    pub golden_fish: i32,
    pub star_timer: i32,
    pub stars_caught: i32,
    pub hooks_used: i32,
    /// R-5: tiempo congelado (X) y espera hasta poder volver a congelarlo
    pub time_freeze: i32,
    pub freeze_cool: i32,
    pub freezes_used: i32,
    /// R-5: eco temporal (Y): posición del eco (x, y del jugador) y vida restante
    pub echo: Option<(f32, f32, i32)>,
    pub echo_cool: i32,
    pub echoes_used: i32,
    /// Posiciones recientes del jugador (para volver 2 s atrás)
    pub history: Vec<(f32, f32)>,
    pub history_head: usize,
    pub time_gates: Vec<TimeGate>,
    /// Veces que tu eco abrió una compuerta (logro)
    pub echo_opens: i32,
    /// R-6: fase del compás (0 rojos sólidos / 1 azules sólidos) y su reloj
    pub beat_phase: u8,
    pub beat_timer: i32,
    /// Bloques del compás: (índice, es rojo)
    pub beat_cells: Vec<(usize, bool)>,
    /// Bloques que deberían ser sólidos pero estás dentro (esperan a que salgas)
    pub beat_pending: Vec<usize>,
    /// Espera del metrónomo (Y) y veces que lo usaste
    pub metro_cool: i32,
    pub metro_used: i32,
    pub bells: Vec<Bell>,
    /// Última tecla de piano pisada (para no repetir la nota) y notas tocadas
    pub piano_col: i32,
    pub piano_notes: i32,
    /// R-7: casillas de agua congeladas, llamaradas y frío en el agua helada
    pub frozen_made: i32,
    pub flames_used: i32,
    /// R-8: erupciones (Y) y veces que derribaste al Coloso de Magma
    pub eruptions: i32,
    pub knockdowns: i32,
    /// R-9: portales Sol (0, X) y Luna (1, Y) abiertos sobre espejos
    pub mirrors: [Option<MirrorPortal>; 2],
    /// R-9: fotogramas sin poder cruzar otro espejo tras atravesar uno
    pub mirror_cool: i32,
    /// R-9: portal por el que acabas de salir (no lo cruzas de vuelta hasta alejarte)
    pub mirror_exit: i8,
    /// R-9: fotogramas de vuelo con poco roce del aire tras salir disparado
    pub mirror_fling: i32,
    /// R-9: espejos abiertos, viajes por ellos y rayos de luz devueltos
    pub mirrors_made: i32,
    pub warps: i32,
    pub reflects: i32,
    pub mirror_hinted: bool,
    /// R-9: guía de puntería (desde, hasta) cuando X / Y abrirían un espejo
    pub mirror_guide: Option<(f32, f32, f32, f32)>,
    /// R-10: pompas en el aire y burbujeros del mapa
    pub pompas: Vec<Pompa>,
    pub vents: Vec<Vent>,
    /// R-10: pompa en la que vas montado (id)
    pub riding: Option<u32>,
    /// R-10: burbuja (Y) que te envuelve: fotogramas restantes, si es la de un
    /// Pez Pompero (no la controlas) y si ya la usaste en este salto
    pub float_timer: i32,
    pub float_forced: bool,
    pub float_spent: bool,
    /// R-10: pompas sopladas, enemigos atrapados, pompas reventadas con un
    /// enemigo adentro, viajes en pompa y burbujas (Y)
    pub pompas_blown: i32,
    pub traps: i32,
    pub pops: i32,
    pub rides: i32,
    pub floats: i32,
    pub pompa_hinted: bool,
    pub whale_hint: i32,
    /// R-11: faroles encendidos y casillas de luz y sombra del mapa (índices)
    pub faroles: Vec<Farol>,
    pub light_cells: Vec<usize>,
    /// R-11: destello (Y): fotogramas de luz, enfriamiento y si ya se usó en
    /// este salto
    pub flash_timer: i32,
    pub flash_cool: i32,
    pub flash_spent: bool,
    /// R-11: faroles lanzados, destellos, sombríos derrotados y faroles que
    /// apagaron las polillas
    pub faroles_thrown: i32,
    pub flashes: i32,
    pub shades_lit: i32,
    pub faroles_lost: i32,
    pub farol_hinted: bool,
    pub light_sfx_cool: i32,
    /// R-11: fotogramas en los que el Búho no se deja encandilar de nuevo
    pub owl_cool: i32,
    /// R-12: tamaño del jugador (-1 diminuto, 0 normal, 1 gigante), tiempo
    /// que le queda de gigante y enfriamiento para volver a crecer
    pub size_state: i8,
    pub giant_timer: i32,
    pub giant_cool: i32,
    /// R-12: velocidad de caída del fotograma anterior (para el pisotón del
    /// gigante sobre las galletas)
    pub garden_fall: f32,
    pub garden_hint_cool: i32,
    /// R-12: veces que te encogiste y que creciste, galletas rotas y cosas
    /// aplastadas siendo gigante (enemigos y zarzas)
    pub shrinks: i32,
    pub grows: i32,
    pub cookies_broken: i32,
    pub giant_crushes: i32,
    /// R-13: gravedad invertida, si X está lista (se recarga al apoyarte),
    /// fotogramas cayendo hacia arriba sin apoyo y enfriamiento de las placas
    pub grav_inv: bool,
    pub grav_ready: bool,
    pub grav_air: i32,
    pub pad_cool: i32,
    /// R-13: estrellas fugaces lanzadas con Y y su enfriamiento
    pub astro_stars: Vec<AstroStar>,
    pub astro_cool: i32,
    pub astro_hint_cool: i32,
    /// R-13: veces que invertiste la gravedad, estrellas lanzadas, enemigos
    /// volteados con una estrella y rocas de meteorito rotas
    pub grav_flips: i32,
    pub stars_thrown: i32,
    pub enemies_flipped: i32,
    pub meteors_broken: i32,
    /// R-14: papeles que llevas (hasta 3), enfriamiento de las tijeras y del
    /// pegamento, pliegues doblados [c, r, tiempo] y casillas de las resmas
    /// de la arena que se reponen solas
    pub paper_carry: i32,
    pub snip_cool: i32,
    pub paste_cool: i32,
    pub fold_press: i32,
    pub bent_folds: Vec<(i32, i32, i32)>,
    pub paper_refill: Vec<(i32, i32)>,
    pub paper_hint_cool: i32,
    /// R-14: papeles recortados y pegados, origamis recortados y veces que
    /// la Grulla Monarca chocó contra tu papel
    pub papers_cut: i32,
    pub papers_pasted: i32,
    pub origami_cut: i32,
    pub monarch_crashes: i32,
    /// R-15: puñados de arena que llevas (hasta 5), enfriamiento de la pala y
    /// del vertido, fotogramas hundido en arenas movedizas y aviso
    pub sand_carry: i32,
    pub dig_cool: i32,
    pub pour_cool: i32,
    pub quick_sink: i32,
    pub sand_hint_cool: i32,
    /// R-15: arena cavada y vertida, enemigos enterrados y veces que el
    /// Escorpión del Reloj se atascó bajo tu arena
    pub sand_dug: i32,
    pub sand_poured: i32,
    pub sand_buried: i32,
    pub scorpion_stucks: i32,
    /// R-16: notas de la canción de cuna en el aire, bichos dormidos y
    /// enfriamientos de la canción (X) y del despertador (Y)
    pub lullabies: Vec<Lullaby>,
    pub sleepers: Vec<Sleeper>,
    pub lullaby_cool: i32,
    pub alarm_cool: i32,
    pub dream_hint_cool: i32,
    /// R-16: bichos dormidos, espinas vueltas flores, despegues desde un
    /// dormido y sustos al Insomne
    pub dream_sleeps: i32,
    pub dream_flowers: i32,
    pub dream_launches: i32,
    pub insomniac_scares: i32,
    /// R-16: rebotes en almohadas
    pub pillow_bounces: i32,
    /// R-17: chispas y cohetes en vuelo y su enfriamiento; casillas de mecha
    /// ardiendo [c, r, edad], consumidas [c, r, espera para reponerse], cajas
    /// de pólvora por estallar [c, r, espera], brasas [c, r, vida] y morteros
    /// que acaban de disparar [c, r, espera]
    pub fw_shots: Vec<FwShot>,
    pub spark_cool: i32,
    pub rocket_cool: i32,
    pub fuse_fire: Vec<(i32, i32, i32)>,
    pub fuse_burnt: Vec<(i32, i32, i32)>,
    pub powder_queue: Vec<(i32, i32, i32)>,
    pub embers: Vec<(i32, i32, i32)>,
    pub mortar_lock: Vec<(i32, i32, i32)>,
    pub fw_hint_cool: i32,
    /// R-17: morteros donde se posa el Fénix (c, r), en cuál está y su vuelo
    /// (desde x, y, hacia x, y, y la x donde barre el suelo en picada)
    pub phoenix_perches: Vec<(i32, i32)>,
    pub phoenix_perch: i32,
    pub phoenix_path: [f32; 5],
    /// R-17: mechas encendidas, cajas de pólvora reventadas, viajes en
    /// mortero, cohetes lanzados y veces que derribaste al Fénix
    pub fuses_lit: i32,
    pub powder_blown: i32,
    pub mortar_launches: i32,
    pub rockets_fired: i32,
    pub phoenix_falls: i32,
    /// R-18: vas en vagoneta, hacia dónde corre y su velocidad en el aire;
    /// enfriamiento del riel y aviso; rieles tendidos [c, r] (los más viejos
    /// se recogen) y la aguja que acaba de lanzar (para no lanzar dos veces)
    pub cart_on: bool,
    pub cart_dir: f32,
    pub cart_vx: f32,
    pub rail_cool: i32,
    pub rail_hint_cool: i32,
    pub laid_rails: Vec<(i32, i32)>,
    pub switch_lock: i32,
    /// R-18: la Locomotora: hacia dónde embiste
    pub express_dir: f32,
    /// R-18: viajes en vagoneta, rieles tendidos, saltos de aguja, carbón
    /// roto con la vagoneta, enemigos arrollados y descarrilamientos del
    /// Expreso
    pub cart_rides: i32,
    pub rails_laid: i32,
    pub switch_jumps: i32,
    pub coal_smashed: i32,
    pub cart_rams: i32,
    pub express_derails: i32,
    /// R-19: nivel de la marea que pediste (0 baja, 1 media, 2 alta), fila
    /// de la superficie del agua ahora (sube o baja de a una), enfriamiento
    /// de la caracola, casillas que cubre la marea, balsas y almejas
    pub tide_level: i32,
    pub tide_row: i32,
    pub tide_cool: i32,
    pub tide_tick: i32,
    pub tide_cells: Vec<u32>,
    pub rafts: Vec<Raft>,
    pub clams: Vec<(i32, i32)>,
    /// R-19: el Rey Campana mira hacia este lado
    pub king_dir: f32,
    /// R-19: cambios de marea, filas que te subió una balsa, almejas cruzadas
    /// nadando y veces que el Rey Campana quedó varado
    pub tide_shifts: i32,
    pub raft_lifts: i32,
    pub clam_swims: i32,
    pub king_strands: i32,
    /// R-19: estabas dentro de una almeja abierta (para contarla una vez)
    pub in_clam: bool,
    /// R-20: estación (0 primavera, 1 verano, 2 otoño, 3 invierno),
    /// enfriamiento del cambio y casillas que cambian con la estación
    /// (índice y tipo: `sim::seasons::FLOWER`, `CANOPY`, `LEAF`, `DRIFT`, `POND`)
    pub season: i32,
    pub season_cool: i32,
    pub season_cells: Vec<(u32, u8)>,
    /// R-20: el Ciervo Anciano mira hacia este lado
    pub stag_dir: f32,
    /// R-20: cambios de estación, rebotes en hojas, pasos sobre hielo de la
    /// charca y veces que el Ciervo resbaló en el hielo
    pub season_shifts: i32,
    pub leaf_bounces: i32,
    pub ice_steps: i32,
    pub stag_slips: i32,
    /// R-21: tilt of the snow globe (-1 left, 0 level, 1 right), cooldown
    /// of the change and cells of the gift boxes
    pub tilt: i32,
    pub tilt_cool: i32,
    pub gifts: Vec<u32>,
    /// R-21: the Gingerbread Golem faces this way
    pub golem_dir: f32,
    /// R-21: tilts, cells slid by gifts, critters squashed by gifts and
    /// times a gift knocked the Golem down
    pub tilt_shifts: i32,
    pub gift_slides: i32,
    pub gift_crushes: i32,
    pub golem_knocks: i32,
    /// R-21: cells each gift has slid in a row (only a moving gift knocks
    /// the Golem down; not saved)
    pub gift_runs: Vec<u8>,
    /// R-22: bamboo that is growing (column, base row, segments left, timer;
    /// not saved) and the cooldowns of the watering can and the sickle
    pub bamboo_grow: Vec<[i32; 4]>,
    pub water_cool: i32,
    pub cut_cool: i32,
    /// R-22: the Jade Mantis faces this way
    pub mantis_dir: f32,
    /// R-22: waterings, stalks felled into bridges, rows lifted riding a
    /// growing stalk and times the Mantis was flipped
    pub bamboo_waters: i32,
    pub bamboo_cuts: i32,
    pub bamboo_rides: i32,
    pub mantis_flips: i32,
    /// R-23: frames left as a ghost (0 = in your body), frames before you
    /// can turn into a ghost again, the critter you possess (index in
    /// `enemies`, -1 = none) and what it is (0 none, 1 armor, 2 bat)
    pub ghost_timer: i32,
    pub ghost_cool: i32,
    pub possess_idx: i32,
    pub possess_kind: u8,
    /// R-23: heavy plates and the iron gate each one raises
    /// (plate column, plate row, gate column, gate row)
    pub manor_links: Vec<[i32; 4]>,
    /// R-23: the Phantom Duke faces this way, and where he swoops (or the
    /// pillar he hides in; not saved)
    pub duke_dir: f32,
    pub duke_tx: f32,
    /// R-23: the first-armor and first-bat hints were shown (not saved)
    pub armor_hinted: bool,
    pub bat_hinted: bool,
    /// R-23: times you turned into a ghost, critters possessed, heavy plates
    /// pressed, sheet specters spooked away and times the Duke was spooked
    pub ghost_shifts: i32,
    pub possessions: i32,
    pub plates_pressed: i32,
    pub specters_spooked: i32,
    pub duke_spooks: i32,
    /// R-24: cooldowns of the hourglass (X rewinds, Y ages)
    pub rewind_cool: i32,
    pub age_cool: i32,
    /// R-24: scarabs aged into fossils (enemy index, column and row of their
    /// stone, -1 if none, frames left; not saved)
    pub fossils: Vec<[i32; 4]>,
    /// R-24: the Eon Sphinx faces this way, and where its pounce lands (not
    /// saved)
    pub sphinx_dir: f32,
    pub sphinx_tx: f32,
    /// R-24: things rewound and aged, trees grown into ancient trees,
    /// critters rewound or aged, and times the Sphinx crashed into its pit
    pub time_rewinds: i32,
    pub time_ages: i32,
    pub ancient_trees: i32,
    pub critters_aged: i32,
    pub sphinx_falls: i32,
    /// R-25: your eyes are closed (the dream layer is solid and the waking
    /// one faint), and the cooldowns of the blink (X) and the door (Y)
    pub eyes_closed: bool,
    pub blink_cool: i32,
    pub door_cool: i32,
    /// R-25: cells that turn solid as soon as you step out of them (not
    /// saved)
    pub blink_pending: Vec<usize>,
    /// R-25: your memory door (column and foot row, -1 if none; not saved)
    pub door_c: i32,
    pub door_r: i32,
    /// R-25: where the Dreaming Set drifts and faces (not saved)
    pub set_dir: f32,
    /// 3.54 (R-25 and R-26, `sim/odd.rs`): bits of the oddities found, trips
    /// through wrong doors, slips through walls and deep dreams
    pub odd_seen: u32,
    pub wrong_doors: i32,
    pub slips: i32,
    pub deep_dreams: i32,
    /// R-25: frames left in the deep dream, and frames X has been held since
    /// your eyes closed (-1: not held)
    pub deep: i32,
    pub deep_hold: i32,
    /// R-25: times the hole put you back at the top. R-26: times the last
    /// door of the shy hallway kept its distance
    pub hole_trips: i32,
    pub shy_trips: i32,
    /// R-26: frames left of the blur of a slip
    pub slip_time: i32,
    /// R-26: frames in the dark, and where the Tenant stands
    pub tenant_time: i32,
    pub tenant_x: Option<f32>,
    pub tenant_y: f32,
    /// R-25: blinks, trips through your door, dream critters beaten and
    /// times you dropped onto the Dreaming Set
    pub blinks: i32,
    pub door_trips: i32,
    pub dream_critters: i32,
    pub set_drops: i32,
    /// R-26: the lights are off (X), and the cooldowns of the light switch
    /// and the chalk (Y)
    pub lights_off: bool,
    pub switch_cool: i32,
    pub chalk_cool: i32,
    /// R-26: your chalk marks (column, row, facing), the oldest first
    pub chalk_marks: Vec<(i32, i32, i8)>,
    /// R-26: the Looping Hallway stopped looping (a chalk mark gave it away)
    pub loop_broken: bool,
    /// R-26: times the Looping Hallway sent you back (not saved)
    pub loop_trips: i32,
    /// R-26: frames until the filing cabinets shuffle again (not saved)
    pub cabinet_timer: i32,
    /// R-26: where Old Flicker slides along its rail (not saved)
    pub flicker_dir: f32,
    /// R-26: switches flipped, chalk marks drawn, seams opened and times Old
    /// Flicker crashed to the floor
    pub switches_flipped: i32,
    pub chalk_drawn: i32,
    pub seams_opened: i32,
    pub flicker_falls: i32,
    /// R-27: what's on your clipboard (0 empty, 1 data brick, 2 bounce
    /// byte, 3 heavy byte, 4 a shard of the Fragmented Sprite) and the
    /// cooldowns of the copy (Y) and the paste (X)
    pub clipboard: u8,
    pub byte_copy_cool: i32,
    pub byte_paste_cool: i32,
    /// R-27: your pasted blocks, the oldest first: column, row, kind (1-3)
    /// and the tile that was there before (not saved: they vanish when you
    /// travel or respawn)
    pub pasted: Vec<(i32, i32, u8, u8)>,
    /// R-27: byte plates and the corrupted gates they open (plate column,
    /// plate row, gate column, gate row; built with the map, not saved)
    pub byte_links: Vec<[i32; 4]>,
    /// R-27: checker slimes and the twin each one splits off (built with
    /// the map, not saved)
    pub slime_twins: Vec<(usize, usize)>,
    /// R-27: where each lag ghost was a second ago (enemy, x, y; not saved)
    pub lag_marks: Vec<(usize, f32, f32)>,
    /// R-27: the Fragmented Sprite's shards (x, y, state: 0 loose, 1 on your
    /// clipboard, 2 back in the altar, and where it flies when scattered),
    /// how long they stay scattered and where the sprite drifts (not saved)
    pub shards: Vec<(f32, f32, u8, f32, f32)>,
    pub shard_scatter: i32,
    pub sprite_tx: f32,
    pub sprite_ty: f32,
    /// R-27: no hit taken in this fight with the Fragmented Sprite, and
    /// the health it is checked against (not saved)
    pub sprite_clean: bool,
    pub sprite_hp_seen: i32,
    /// R-27: blocks copied and pasted, critters crushed by a heavy byte,
    /// shards restored, flawless wins against the Fragmented Sprite, and
    /// whether you found the hidden debug menu
    pub blocks_copied: i32,
    pub blocks_pasted: i32,
    pub heavy_crushes: i32,
    pub shards_restored: i32,
    pub sprite_flawless: i32,
    pub debug_menu_found: bool,
    /// R-27: times a bounce byte sprang you up
    pub byte_bounces: i32,
    /// R-28: whether every escalator and walkway runs the other way, and the
    /// cooldown of the flip (X). Not saved: they run their own way again
    /// when you travel, respawn or load
    pub esc_flipped: bool,
    pub flip_cool: i32,
    /// R-28: frames left of your lift up an escalator step (not saved)
    pub esc_lift: i32,
    /// R-28: your shopping cart, its cooldown (Y) and whether you ride it
    /// (not saved)
    pub trolley: Option<Trolley>,
    pub cart_cool: i32,
    pub riding_cart: bool,
    /// R-28: cart plates and the shutters they raise (plate column, plate
    /// row, a shutter cell; built with the map, not saved)
    pub shutter_links: Vec<[i32; 4]>,
    /// R-28: the Marble Bust's fight: frames until its own flip in its fury,
    /// whether you haven't touched the court floor yet (not saved)
    pub bust_flip_timer: i32,
    pub bust_floorless: bool,
    /// R-28: flips, critters bowled over by a rolling cart, carts dropped,
    /// splashes of the Marble Bust, wins without touching the court floor,
    /// and whether you found the hidden store behind the shutters
    pub plaza_flips: i32,
    pub cart_knocks: i32,
    pub cart_drops: i32,
    pub bust_splashes: i32,
    pub bust_skyhigh: i32,
    pub hidden_store_found: bool,
    /// R-29: cooldown of the pump (X) and the valve (Y), the balloon
    /// platforms, which one you ride, the cells of an inflatable shaking
    /// after you pumped it past taut and the frames left of that shake, and
    /// what the pump would work on now (kind, stage, x, y; kind 0 is
    /// nothing). None of it is saved
    pub pump_cool: i32,
    pub balloons: Vec<Balloon>,
    /// 3.50: moving platforms of R-1 to R-5, and the one you stand on
    pub ferries: Vec<Ferry>,
    /// The rule of the realm's moving platforms was already explained
    pub ferry_hinted: bool,
    /// 3.51: the Block Magnet of R-1 (never saved)
    pub smash: Smash,
    pub riding_ferry: Option<usize>,
    pub riding_balloon: Option<usize>,
    pub wobble_cells: Vec<(i32, i32)>,
    pub wobble_timer: i32,
    pub pump_target: [f32; 4],
    /// R-29: taut-dome bounces in a row without landing (not saved)
    pub dome_chain: i32,
    /// R-29: the Grand Puff fight: whether it started, its small hops since
    /// the last big bounce and which way it faces (not saved; the pumps
    /// since it sat down are kept in the guardian's `polarity`)
    pub puff_fight: bool,
    pub puff_hops: i32,
    pub puff_face: f32,
    /// R-29: pumps, valves, hounds popped for good, the best run of taut-dome
    /// bounces, seams burst on Grand Puff and whether you found the hidden
    /// prize booth
    pub fair_pumps: i32,
    pub fair_valves: i32,
    pub hound_pops: i32,
    pub dome_chain_best: i32,
    pub puff_bursts: i32,
    pub prize_booth_found: bool,
    /// R-30: the flippers, steel balls, bumpers, slingshots, rollover lanes,
    /// plungers, the cells of each lit gate, the banks of drop targets, which
    /// side's button you hold (left, right), the flipper you ride, the frame
    /// you landed on it, where your feet were when a flipper launched you
    /// (0 none) and that launch's rise so far (tenths of a row). None of it is
    /// saved: gates and targets live in the tiles
    pub flippers: Vec<Flipper>,
    pub steel_balls: Vec<SteelBall>,
    pub bumpers: Vec<Bumper>,
    pub slings: Vec<Sling>,
    pub lanes: Vec<Lane>,
    pub plungers: Vec<Plunger>,
    pub flip_gates: Vec<Vec<(i32, i32)>>,
    pub target_banks: Vec<TargetBank>,
    pub flip_held: [bool; 2],
    pub riding_flipper: Option<usize>,
    pub flip_landed: i64,
    pub flip_prev_vy: f32,
    pub flip_launch_y: f32,
    pub flip_rise: i32,
    /// R-30: the Jackpot Warden fight: which chest targets are lit, frames
    /// until they light up again, whether the fight started and the frames
    /// to its next tilt spark (not saved)
    pub warden_lit: [bool; 3],
    pub warden_relight: i32,
    pub warden_fight: bool,
    pub warden_spark: i32,
    /// R-30: flips, bumper pops, drop targets knocked down, the best rise
    /// from one flipper launch (tenths of a row), jackpots on the Warden and
    /// whether you found the hidden bonus lane
    pub flips: i32,
    pub bumper_pops: i32,
    pub targets_dropped: i32,
    pub flip_best_rise: i32,
    pub jackpots: i32,
    pub bonus_lane_found: bool,
    /// R-31: the wind (-1 blows west, 0 calm, 1 blows east) and the cooldown
    /// of turning it (Y)
    pub wind: i32,
    pub wind_cool: i32,
    /// R-31: the pinwheel glider is open (X), and you are riding an updraft
    /// right now (not saved)
    pub glider: bool,
    pub on_updraft: bool,
    /// R-31: sail-bridge spans [first col, last col, row, wind side] (rebuilt
    /// from the tiles; not saved) and the frames they still creak
    pub sail_spans: Vec<[i32; 4]>,
    pub sail_creak: i32,
    /// R-31: the Tempest Kite faces this way (not saved)
    pub kite_dir: f32,
    /// R-31: times you turned the wind, opened the glider, rode an updraft,
    /// stopped a ram with a headwind and grounded the Kite
    pub wind_turns: i32,
    pub glider_opens: i32,
    pub updraft_rides: i32,
    pub ram_stops: i32,
    pub kite_drops: i32,
    /// R-32: the lamp that burns (-1 left wing, 0 house lights, 1 right
    /// wing) and the cooldown of switching it
    pub lamp: i32,
    pub lamp_cool: i32,
    /// R-32: the props that cast shadows, the cells in shadow right now, a
    /// reusable mask of the cells that should be, and whether a dark screen
    /// waits for someone to step out of it (none of it saved but the lamp)
    pub casters: Vec<Caster>,
    pub shadow_cells: Vec<usize>,
    pub shadow_mark: Vec<u8>,
    pub shadow_lingering: bool,
    /// R-32: the Grand Marionette faces this way (not saved)
    pub puppet_dir: f32,
    /// R-32: lamps switched and times the Marionette's strings went slack
    pub lamp_turns: i32,
    pub puppet_slumps: i32,
    /// R-33: the gear rotors, the cooldown of turning them, and the way the
    /// Brass Colossus walks (not saved)
    pub rotors: Vec<Rotor>,
    pub rotor_cool: i32,
    pub colossus_dir: f32,
    /// R-33: times the gears were turned, rotors jammed and the Colossus
    /// bonked by an arm
    pub rotor_turns: i32,
    pub rotor_jams: i32,
    pub colossus_bonks: i32,
    /// R-34: the boomerang in flight, the cooldown between throws, what the
    /// totems and ropes do, the falling logs, the ropes over the plain that
    /// grow back (col, top row, bottom row, frames left) and the way the
    /// Thunder Rhino faces (none of it saved: gates and bridges stay as
    /// tiles)
    pub boomerang: Option<Boomerang>,
    pub boom_cool: i32,
    pub links: Vec<Link>,
    pub logs: Vec<FallingLog>,
    pub rope_regrow: Vec<(i32, i32, i32, i32)>,
    pub rhino_dir: f32,
    /// R-35 (3.49): honey stuck to the Royal Hornet's wings (globs) and the
    /// frames until it dries, and the bees that cover it in phase 2: what's
    /// left of the cloak (0 none) and the frames until they come back
    pub hornet_gum: i32,
    pub hornet_gum_t: i32,
    pub hornet_swoops: i32,
    pub hornet_bees: bool,
    pub hornet_bees_t: i32,
    /// R-34 (3.49): charges the Thunder Rhino made since it last rested
    pub rhino_charges: i32,
    /// R-34: throws, totems lit, ropes cut, logs dropped on the Rhino and
    /// orbs the boomerang fetched
    pub boomerang_throws: i32,
    pub totems_lit: i32,
    pub ropes_cut: i32,
    pub rhino_drops: i32,
    pub boomerang_orbs: i32,
    /// R-35 Honeycomb Apiary: flying honey globs, cooldowns, smoker cloud
    /// timer, calmed swarm cells (col, row, frames left), honey wall cling
    /// flag and Royal Hornet facing (none of it saved)
    pub honey_shots: Vec<HoneyGlob>,
    pub honey_cool: i32,
    pub smoke_cool: i32,
    pub smoke_timer: i32,
    pub swarm_calm: Vec<(i32, i32, i32)>,
    pub honey_cling: bool,
    pub hornet_dir: f32,
    /// R-35 counters (saved under "colmena")
    pub apiary_shots: i32,
    pub apiary_puffs: i32,
    pub apiary_valves: i32,
    pub hornet_drops: i32,
    /// R-36 Coral Caldera: whether geothermal pressure is ON, cooldowns,
    /// active Thermal Jet burst frames, vent nozzle list (col, row, height)
    /// and Steam Nautilus facing (only pressure and counters are saved)
    pub pressure: bool,
    pub pressure_cool: i32,
    pub jet_cool: i32,
    pub jet_timer: i32,
    /// The jet is spent until you touch the ground or a geyser (3.49)
    pub jet_air: bool,
    /// Frames the geysers have been calm (steam builds up), frames left of the
    /// eruption that can flip the Nautilus, and what it does next (3.49)
    pub steam: i32,
    pub erupt_t: i32,
    pub nautilus_turn: i32,
    pub nautilus_rolls: i32,
    /// Arena vents it has clogged with coral (columns; never saved)
    pub nautilus_plugs: Vec<i32>,
    pub geyser_vents: Vec<(i32, i32, i32)>,
    pub nautilus_dir: f32,
    /// R-36 counters (saved under "caldera")
    pub caldera_jets: i32,
    pub caldera_valves: i32,
    pub corals_broken: i32,
    pub nautilus_flips: i32,
    /// R-37 Prism Citadel: active lens (1 ruby, 2 emerald, 3 sapphire),
    /// cooldowns, active prism rays, glass cells waiting for Rumbo to step
    /// out before turning solid, Prism Gargoyle facing and chest color
    pub lens: u8,
    pub lens_cool: i32,
    pub prism_cool: i32,
    pub prism_rays: Vec<PrismRay>,
    pub lens_pending: Vec<(i32, i32, u8)>,
    pub gargoyle_dir: f32,
    pub gargoyle_color: u8,
    /// Shield layers left (two in phase 2), frames since its heart last changed
    /// color, attacks made so far and where its dive is aimed
    pub gargoyle_layers: i32,
    pub gargoyle_clock: i32,
    pub gargoyle_turn: i32,
    pub gargoyle_aim: f32,
    /// R-37 counters (saved under "ciudadela")
    pub lens_shifts: i32,
    pub prism_shots: i32,
    pub prisms_lit: i32,
    pub gargoyle_drops: i32,
    /// R-38 Alchemist's Cellar: arcing transmutation flasks, cooldown,
    /// whether the mid-air Fizz Boost has been used, fizz visual timer, and
    /// Grand Alembic facing
    pub flasks: Vec<AlchemyFlask>,
    pub flask_cool: i32,
    pub fizz_used: bool,
    pub fizz_timer: i32,
    pub alembic_dir: f32,
    /// Flasks the Grand Alembic still takes before it foams over (two in phase 2)
    pub alembic_room: i32,
    /// R-38 counters (saved under "alquimia")
    pub flasks_thrown: i32,
    pub acid_cured: i32,
    pub cauldrons_lit: i32,
    pub fizz_boosts: i32,
    pub alembic_drops: i32,
    /// R-39 Yarnwick: knitted cells with what was there before (the oldest one
    /// unravels first), the scarf's cells, cooldown, the thread of the last
    /// pull (from, to and frames left), and King Tangle's facing, pulls it
    /// still takes and walls it has hit in this roll
    pub knit: Vec<(i32, i32, u8)>,
    pub scarf: Vec<(i32, i32)>,
    pub yarn_cool: i32,
    pub thread: [f32; 4],
    pub thread_timer: i32,
    pub tangle_dir: f32,
    pub tangle_pulls: i32,
    pub tangle_bumps: i32,
    /// R-39 counters (saved under "ovillo")
    pub stitches: i32,
    pub scarves: i32,
    pub unravels: i32,
    pub knobs_pulled: i32,
    pub tangle_falls: i32,
    /// R-40 Postmark Station: parcels, the one you stand on, stamps in the
    /// air, what wears your stamp, cooldowns and where the Grand Franker aims
    pub parcels: Vec<Parcel>,
    pub riding_parcel: Option<usize>,
    pub stamp_shots: Vec<Toss>,
    pub stamped: Stamped,
    pub stamp_cool: i32,
    pub swap_cool: i32,
    pub franker_presses: i32,
    /// R-40 counters (saved under "correo")
    pub stamps_thrown: i32,
    pub swaps: i32,
    pub scales_tipped: i32,
    pub franker_jams: i32,
    /// R-41 Fossil Hollow: riding Nub, frames before Nub comes back, Nub's
    /// charge and its cooldown, pebbles in the air and Old Bonehorn's facing,
    /// charges of this round and rams it still takes
    pub nub_on: bool,
    pub nub_cool: i32,
    pub nub_charge: i32,
    pub nub_charge_cool: i32,
    pub pebbles: Vec<Toss>,
    pub pebble_cool: i32,
    pub bone_dir: f32,
    pub bone_charges: i32,
    pub bone_rams: i32,
    /// R-41 counters (saved under "fosil")
    pub nub_rides: i32,
    pub nub_leaps: i32,
    pub boulders_smashed: i32,
    pub chimes_rung: i32,
    pub bone_falls: i32,
    /// 3.41 Wonders (every realm): the wonder going on (0 none) and its
    /// frames left, the frames before the next one can start, how far you
    /// walked since the last one (and your x last frame), the orbs of an
    /// Orb Shower, the Guiding Wisp and the Wishing Star. None of it is saved
    pub wonder: u8,
    pub wonder_timer: i32,
    pub wonder_wait: i32,
    pub wonder_walk: f32,
    pub wonder_last_x: f32,
    pub wonder_orbs: Vec<WonderOrb>,
    pub wisp: Option<(f32, f32)>,
    pub wish_star: Option<WishStar>,
    /// 3.41: wonders seen, orbs caught from Orb Showers and Wishing Stars
    /// caught (saved under "maravillas")
    pub wonders_seen: i32,
    pub shower_orbs: i32,
    pub wish_stars: i32,
    /// 3.32: the little houses you can walk into and decorate (R-1 has two,
    /// 3.33: every other realm one; see `sim/home.rs`)
    pub home: Home,
    /// Enemigos arrollados con la Estrella Prisma
    pub star_kills: i32,
    /// Enemigos dorados derrotados
    pub golden_kills: i32,
    /// Bloques rotos con el Super Taladro (3.8)
    pub drill_breaks: i32,
    pub drill_hinted: bool,
    /// Vetas y vetas de gemas rotas (3.11)
    pub veins_broken: i32,
    pub gems_broken: i32,
    pub vein_hinted: bool,
    pub cold: i32,
    pub rng: u32,
    pub combo: i32,
    pub combo_timer: i32,
    // Cambios incrementales para que el puente JSON sea liviano a 60 Hz
    pub dirty_tiles: Vec<(usize, usize, u8)>,
    pub dirty_paint: Vec<(usize, usize, u8)>,
    pub dirty_explore: Vec<usize>,
    pub dirty_pickups: Vec<usize>,
    pub fx: Vec<FxEvent>,
    pub texts: Vec<TextEvent>,
}
