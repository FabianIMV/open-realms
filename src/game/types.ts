// ============================================================================
// REINOS ABIERTOS 3.0 — Tipos compartidos (vista del mundo que simula Rust)
// ============================================================================

export type RealmId = 'roots' | 'ink' | 'magnet' | 'storm' | 'clock' | 'music' | 'ice' | 'volcano' | 'mirror' | 'bubble' | 'lantern' | 'garden' | 'observatory' | 'workshop' | 'dunes' | 'dreams' | 'fireworks' | 'railway' | 'tides' | 'seasons' | 'globe' | 'bamboo' | 'manor' | 'temple' | 'reverie' | 'halls' | 'cartridge' | 'plaza' | 'fair' | 'flipper' | 'highlands' | 'theater' | 'foundry' | 'savanna' | 'apiary' | 'caldera' | 'citadel' | 'alchemy' | 'yarn' | 'post' | 'fossil';

export const LOGICAL_HEIGHT = 360;
export const REALM_TILE = 32;
export const EXPLORE_CELL = 4;

export interface InputState {
  left: boolean;
  right: boolean;
  up: boolean; // ▲: trepar / conversar / comprar / apuntar
  down: boolean;
  jump: boolean; // A: Saltar / Nadar / Planear / Doble Salto
  run: boolean; // B: Correr / Dash
  fire: boolean; // X: Herramienta (Taladro / Tinta / Pulso / Gancho / Pausa) — y pescar
  spin: boolean; // Y: Semilla / Color / Polo / Ráfaga / Eco — mantener: volver al santuario
  build: boolean; // 🧱: colocar un bloque
  smash: boolean; // 🧲: Block Magnet of R-1 (held: while you hold it, tap: on its own)
}

export type BgmTrackId =
  | 'title'
  | 'roots_day'
  | 'roots_night'
  | 'caves'
  | 'ink'
  | 'sky'
  | 'magnet'
  | 'abyss'
  | 'storm'
  | 'clock'
  | 'symphony'
  | 'aurora'
  | 'forge'
  | 'mirror'
  | 'bubble'
  | 'lantern'
  | 'garden'
  | 'observatory'
  | 'workshop'
  | 'dunes'
  | 'dreams'
  | 'fireworks'
  | 'railway'
  | 'tides'
  | 'seasons'
  | 'globe'
  | 'bamboo'
  | 'manor'
  | 'temple'
  | 'reverie'
  | 'halls'
  | 'cartridge'
  | 'plaza'
  | 'fair'
  | 'flipper'
  | 'highlands'
  | 'theater'
  | 'foundry'
  | 'savanna'
  | 'apiary'
  | 'caldera'
  | 'citadel'
  | 'alchemy'
  | 'yarn'
  | 'post'
  | 'fossil'
  | 'liminal'
  | 'power'
  | 'boss';

export const ALL_BGM: BgmTrackId[] = [
  'title',
  'roots_day',
  'roots_night',
  'caves',
  'ink',
  'sky',
  'magnet',
  'abyss',
  'storm',
  'clock',
  'symphony',
  'aurora',
  'forge',
  'mirror',
  'bubble',
  'lantern',
  'garden',
  'observatory',
  'workshop',
  'dunes',
  'dreams',
  'fireworks',
  'railway',
  'tides',
  'seasons',
  'globe',
  'bamboo',
  'manor',
  'temple',
  'reverie',
  'halls',
  'cartridge',
  'plaza',
  'fair',
  'flipper',
  'highlands',
  'theater',
  'foundry',
  'savanna',
  'apiary',
  'caldera',
  'citadel',
  'alchemy',
  'yarn',
  'post',
  'fossil',
  'liminal',
  'power',
  'boss',
];

export const ALL_SFX = [
  'achievement',
  'arena_wave',
  'beat_flip',
  'bestiary',
  'bell',
  'bite',
  'boss_defeat',
  'boss_hit',
  'boss_roar',
  'boss_shot',
  'bounce',
  'brazier',
  'break_block',
  'bubble_blow',
  'bubble_pop',
  'bubble_trap',
  'build',
  'bump',
  'buy',
  'cape_spin',
  'cast',
  'catch',
  'chase_growl',
  'checkpoint',
  'chest',
  'chord',
  'clock',
  'coin',
  'combo',
  'crumble',
  'cuckoo',
  'cymbal',
  'die',
  'drill',
  'drum',
  'echo',
  'echo_open',
  'astro_throw',
  'beetle_flip',
  'comet_fall',
  'comet_shards',
  'crunch',
  'farol_hang',
  'farol_out',
  'farol_throw',
  'flame',
  'flash',
  'float',
  'fragment',
  'freeze',
  'giant_warn',
  'grav_flip',
  'grav_pad',
  'monarch_crash',
  'monarch_swoop',
  'paper_creak',
  'paper_dart',
  'paper_fold',
  'paper_paste',
  'paper_snip',
  'beetle_roll',
  'quicksand',
  'sand_dig',
  'sand_pour',
  'sand_whoosh',
  'scorpion_burst',
  'scorpion_stuck',
  'vulture_cry',
  'alarm',
  'bloom',
  'clock_ring',
  'doze',
  'launch',
  'lullaby',
  'nightmare_orb',
  'pillow',
  'yawn',
  'fw_spark',
  'fuse_hiss',
  'crate_boom',
  'mortar_boom',
  'rocket_launch',
  'rocket_bloom',
  'phoenix_cry',
  'phoenix_fall',
  'cart_board',
  'cart_exit',
  'cart_bump',
  'cart_crash',
  'cart_ram',
  'rail_lay',
  'switch_flip',
  'switch_launch',
  'coal_smash',
  'express_whistle',
  'express_brake',
  'express_crash',
  'tide_rise',
  'tide_fall',
  'clam_open',
  'clam_shut',
  'saw_lunge',
  'king_stranded',
  'bell_toll',
  'season_spring',
  'season_summer',
  'season_autumn',
  'season_winter',
  'leaf_bounce',
  'stag_charge',
  'stag_slip',
  'stag_bellow',
  'globe_tilt',
  'globe_level',
  'gift_slide',
  'gift_land',
  'gift_squash',
  'golem_step',
  'golem_lift',
  'golem_stomp',
  'golem_fall',
  'bamboo_water',
  'bamboo_grow',
  'bamboo_cut',
  'bamboo_fall',
  'bamboo_swish',
  'monkey_fall',
  'acorn_throw',
  'mantis_step',
  'mantis_raise',
  'mantis_slash',
  'mantis_flip',
  'mantis_land',
  'leaf_blade',
  'ghost_on',
  'ghost_off',
  'ghost_warn',
  'possess',
  'unpossess',
  'plate_clunk',
  'gate_raise',
  'specter_poof',
  'duke_laugh',
  'duke_swoop',
  'duke_spooked',
  'duke_thud',
  'ghost_flame',
  'time_rewind',
  'time_age',
  'ruin_crumble',
  'ruin_rise',
  'bridge_rot',
  'bridge_mend',
  'tree_grow',
  'tree_shrink',
  'critter_young',
  'critter_old',
  'mummy_dust',
  'fossil',
  'sphinx_step',
  'sphinx_roar',
  'sphinx_pounce',
  'sphinx_land',
  'sphinx_crash',
  'sphinx_sand',
  'blink_close',
  'blink_open',
  'door_plant',
  'door_fold',
  'door_through',
  'telly_static',
  'ducky_squeak',
  'doorling_creak',
  'set_static',
  'lights_off',
  'lights_on',
  'seam_open',
  'chalk_draw',
  'loop_break',
  'loop_hum',
  'cabinet_shuffle',
  'tube_buzz',
  'caution_hop',
  'flicker_fall',
  'flicker_buzz',
  'copy',
  'paste',
  'paste_dissolve',
  'byte_bounce',
  'heavy_thud',
  'glitch_gate',
  'shard_copy',
  'shard_restore',
  'sprite_blink',
  'glitch_shot',
  'slime_split',
  'esc_flip',
  'cart_drop',
  'cart_roll',
  'cart_rattle',
  'cart_plate',
  'shutter_open',
  'cart_knock',
  'gull_steal',
  'bust_roll',
  'bust_tumble',
  'bust_splash',
  'pump',
  'pump_taut',
  'pump_empty',
  'valve_hiss',
  'inflate_wobble',
  'boing',
  'boing_big',
  'balloon_pop',
  'balloon_squeak',
  'balloon_creak',
  'jack_pop',
  'streamer_lash',
  'ball_thump',
  'ball_pit',
  'seam_burst',
  'puff_refill',
  'confetti',
  'flipper_clack',
  'flipper_launch',
  'perfect_flip',
  'bumper_pop',
  'slingshot',
  'rollover',
  'jackpot',
  'target_drop',
  'bank_down',
  'plunger_pull',
  'plunger',
  'ball_launch',
  'ball_hit',
  'ball_roll',
  'sprite_steal',
  'tilt_buzz',
  'shield_clang',
  'targets_relit',
  'target_hit',
  'wind_turn',
  'wind_calm',
  'glider_open',
  'glider_close',
  'sail_creak',
  'bridge_down',
  'ram_charge',
  'ram_dizzy',
  'kestrel_dive',
  'kite_whip',
  'kite_swoop',
  'kite_fall',
  'kite_crash',
  'wonder',
  'wonder_end',
  'wish_star_fall',
  'wish_star_land',
  'wisp_chime',
  'lamp_click',
  'house_lights',
  'shadow_stretch',
  'puppet_drop',
  'puppet_windup',
  'puppet_stamp',
  'puppet_rise',
  'puppet_slump',
  'gear_turn',
  'gear_jam',
  'colossus_step',
  'colossus_vent',
  'colossus_bonk',
  'colossus_wake',
  'boomerang_throw',
  'boomerang_whirr',
  'boomerang_catch',
  'boomerang_tink',
  'totem_lit',
  'rope_cut',
  'bridge_drop',
  'rope_regrow',
  'log_thud',
  'warthog_snort',
  'rhino_paw',
  'rhino_charge',
  'rhino_crash',
  'rhino_dazed',
  'rhino_shake',
  'honey_splat',
  'honey_coat',
  'honey_climb',
  'smoke_puff',
  'valve_fill',
  'hornet_drop',
  'hornet_sting',
  'hornet_buzz',
  'thermal_jet',
  'geyser_on',
  'geyser_off',
  'coral_break',
  'turbine_spin',
  'nautilus_flip',
  'nautilus_steam',
  'lens_shift',
  'prism_ray',
  'prism_chime',
  'gargoyle_shatter',
  'flask_toss',
  'flask_splash',
  'acid_cure',
  'cauldron_lit',
  'fizz_boost',
  'alembic_foam',
  'oddity',
  'wrong_door',
  'deep_in',
  'deep_out',
  'slip',
  'tenant',
  'knit',
  'scarf',
  'thread',
  'unravel',
  'knob',
  'yarn_roll',
  'stamp_throw',
  'stamp_miss',
  'stamped',
  'swap',
  'scale',
  'parcel_land',
  'press_warn',
  'press_jam',
  'nub_leap',
  'nub_call',
  'nub_hide',
  'nub_charge',
  'pebble',
  'pebble_hit',
  'bone_chime',
  'boulder_smash',
  'bone_fall',
  'bone_rattle',
  'grow',
  'gargoyle',
  'gate_close',
  'gate_open',
  'gem',
  'glass',
  'goal_locked',
  'gong',
  'gravity_flip',
  'grow',
  'gust',
  'hawk',
  'heart',
  'hook',
  'ice_shot',
  'icicle',
  'jump',
  'kick',
  'land',
  'light',
  'lumen',
  'magnet_launch',
  'melt',
  'menu_select',
  'metronome',
  'mirror',
  'note',
  'one_up',
  'owl_dazzle',
  'owl_hoot',
  'paint',
  'shrink',
  'star_flip',
  'meteor_break',
  'trample',
  'piano_0',
  'piano_1',
  'piano_2',
  'piano_3',
  'piano_4',
  'piano_5',
  'piano_6',
  'piano_7',
  'portal',
  'power_down',
  'power_star',
  'powerup',
  'powerup_collect',
  'quest',
  'ring',
  'secret',
  'seed_spit',
  'slam',
  'snow_throw',
  'spin_jump',
  'splash',
  'splat',
  'spring',
  'stage_clear',
  'star',
  'stomp',
  'swim',
  'switch_toggle',
  'talk',
  'thunder',
  'thunder_warn',
  'tick',
  'time_resume',
  'time_stop',
  'treasure',
  'vault_open',
  'vent',
  'wall_jump',
  'wardrobe',
  'warp',
  'wrench_throw',
  'zap',
] as const;
export type SfxId = (typeof ALL_SFX)[number];

export type HapticKind = 'tick' | 'light' | 'medium' | 'heavy' | 'rigid' | 'success' | 'warning' | 'error';

export type GameEvent =
  | { type: 'sfx'; id: SfxId }
  | { type: 'haptic'; kind: HapticKind }
  /** 3.19: un enemigo cayó (Bestiario) */
  | { type: 'kill'; kind: EnemyKind; golden: boolean }
  | {
      type: 'realm_cleared';
      realmIndex: number;
      score: number;
      /** 3.49: orbs earned since this run last left the realm */
      newOrbs: number;
      relics: number;
      exploredPct: number;
      timeFrames: number;
      secrets: number;
      chests: number;
    };

export const T = {
  AIR: 0,
  DIRT: 1,
  STONE: 2,
  BEDROCK: 3,
  GRASS: 4,
  ORE: 5,
  CRYSTAL: 6,
  NIGHT_PLAT: 7,
  VINE: 8,
  CLOUD: 9,
  ROCK: 10,
  WATER: 11,
  MAGNET_RED: 12,
  MAGNET_BLUE: 13,
  SPIKES: 14,
  METAL: 15,
  PLANK: 16,
  CORAL: 17,
  INK_SEA: 18,
  ROOT: 19,
  MUSHROOM: 20,
  CRACKED: 21,
  LEAVES: 22,
  SAND: 23,
  BRICK: 24,
  GLASS: 25,
  PIPE: 26,
  KELP: 27,
  BUILT: 28,
  ANCHOR: 29,
  MARBLE: 30,
  CLOUD_SEA: 31,
  CRUMBLE: 32,
  BRASS: 33,
  PLATE: 34,
  GATE: 35,
  GATE_OPEN: 36,
  BELT_R: 37,
  BELT_L: 38,
  BEAT_RED: 39,
  BEAT_RED_OFF: 40,
  BEAT_BLUE: 41,
  BEAT_BLUE_OFF: 42,
  DRUM: 43,
  // 44 libre (chr(48 + 44) sería la barra invertida en el JSON)
  PIANO: 45,
  BELL: 46,
  ICE: 47,
  SNOW: 48,
  FROZEN: 49,
  ICE_WALL: 50,
  BRAZIER: 51,
  LAVA: 52,
  /** Vetas (3.11): roca blanda que el Super Taladro, el pisotón y el dash rompen en todos los reinos */
  VEIN: 53,
  /** Veta de gemas (3.11): al romperla suelta orbes */
  GEM_VEIN: 54,
  /** Espejo de azogue (R-9): sólido; X / Y abren portales sobre su cara */
  MIRROR: 55,
  /** Jabón (R-10): sólido y resbaladizo */
  SOAP: 56,
  /** Burbujero (R-10): sólido; suelta pompas que suben */
  VENT: 57,
  /** Bloque de luz encendido (R-11): plataforma mientras un farol lo alumbra */
  LUMEN: 58,
  /** Bloque de luz apagado: contorno que se atraviesa */
  LUMEN_OFF: 59,
  /** Bloque de sombra (R-11): sólido en la oscuridad */
  UMBRA: 60,
  /** Bloque de sombra disuelto por la luz: se atraviesa */
  UMBRA_OFF: 61,
  /** Ratonera (R-12): sólida, salvo para el jugador diminuto */
  RATONERA: 62,
  /** Hoja (R-12): sólo aguanta al jugador diminuto */
  HOJA: 63,
  /** Galleta gigante (R-12): sólida; el gigante la hace migas */
  GALLETA: 64,
  /** Zarza (R-12): se atraviesa pero pincha; el gigante la aplasta */
  ZARZA: 65,
  /** Placa de gravedad (R-13): sólida; al pisarla te invierte la gravedad */
  GRAV_PAD: 66,
  /** Roca de meteorito (R-13): sólida; una caída muy fuerte la rompe */
  METEOR: 67,
  /** Cuarzo estelar (R-13): se atraviesa pero corta */
  QUARTZ: 68,
  /** Vidrio de cúpula (R-13): sólido y transparente */
  DOME: 69,
  /** Hoja de papel (R-14): sólida; las tijeras (X) la recortan y Y la pega */
  PAPER: 70,
  /** Cartón (R-14): sólido; las tijeras no lo cortan */
  CARDBOARD: 71,
  /** Pliegue (R-14): sólido; se dobla si te quedas parado encima */
  FOLD: 72,
  /** Pliegue doblado (R-14): se atraviesa; al rato se vuelve a estirar */
  FOLD_BENT: 73,
  /** Arena suelta (R-15): sólida; cae, se desliza y la pala (X) la cava */
  DUNE: 74,
  /** Arenas movedizas (R-15): te hunden despacio; salta para salir */
  QUICKSAND: 75,
  /** Arenisca (R-15): sólida; la pala no la cava */
  SANDSTONE: 76,
  /** Almohada (R-16): sólida; al caer encima rebotas más alto cuanto más alto caes */
  PILLOW: 77,
  /** Espinas de pesadilla (R-16): pinchan; la canción de cuna (X) las vuelve flores */
  NIGHTMARE: 78,
  /** Flor de sueño (R-16): plataforma que se cruza desde abajo (con ▼ bajas) */
  DREAM_FLOWER: 79,
  /** Nube de un bicho dormido (R-16): sólida mientras duerme */
  DOZE: 80,
  // 74 a 81: reservadas para R-15 y R-16
  /** Mecha (R-17): se pisa desde arriba; una chispa (X) la enciende y el fuego corre por ella */
  FUSE: 82,
  /** Mecha encendida (R-17): quema al tocarla y al rato se consume */
  FUSE_LIT: 83,
  /** Caja de pólvora (R-17): estalla con el fuego y revienta a sus vecinas */
  POWDER: 84,
  /** Mortero (R-17): dispara cuando le llega el fuego; si estás encima, te lanza */
  MORTAR: 85,
  /** Brasa de cohete (R-17): plataforma de la palmera (Y) que se apaga sola */
  EMBER: 86,
  /** Lona de carpa (R-17): sólida, a rayas */
  TENT: 87,
  /** Riel (R-18): se pisa desde arriba; sobre él, Y te sube a la vagoneta */
  RAIL: 88,
  /** Aguja recta (R-18): X la pone en subida */
  SWITCH: 89,
  /** Aguja en subida (R-18): lanza la vagoneta (y descarrila al Expreso) */
  SWITCH_UP: 90,
  /** Tope (R-18): sólido; la vagoneta rebota */
  BUMPER: 91,
  /** Carbón (R-18): sólo lo rompe la vagoneta lanzada */
  COAL: 92,
  /** Riel tendido (R-18): el que tiendes tú con X */
  LAID_RAIL: 93,
  /** Caballete (R-18): andamio de madera bajo los viaductos; se atraviesa */
  TRESTLE: 94,
  /** Balsa (R-19): flota sobre el agua y sube o baja con la marea; se pisa desde arriba */
  RAFT: 95,
  /** Almeja gigante cerrada (R-19): sólida; sólo se abre bajo el agua */
  CLAM: 96,
  /** Almeja abierta (R-19): agua por donde se nada a la gruta de detrás */
  CLAM_OPEN: 97,
  /** Casco de barco (R-19): madera vieja, sólida */
  HULL: 98,
  /** Capullo (R-20): flor cerrada; se atraviesa. Se abre en primavera */
  BUD: 99,
  /** Flor abierta (R-20): se pisa desde arriba; sólo en primavera */
  BLOOM: 100,
  /** Copa frondosa (R-20): hojas que se pisan desde arriba; sólo en verano */
  CANOPY: 101,
  /** Rama pelada (R-20): la copa fuera del verano; se atraviesa */
  BOUGH: 102,
  /** Montón de hojas (R-20): sólido y mullido, sólo en otoño; rebota muy alto */
  LEAF_PILE: 103,
  /** Corteza (R-20): tronco de los robles, sólido */
  BARK: 104,
  /** Gift box (R-21): solid; slides downhill when the globe is tilted */
  GIFT: 105,
  /** Gingerbread (R-21): kerbs and walls of the village, solid */
  GINGER: 106,
  /** Bamboo stalk (R-22): solid; grows when watered (X), felled with Y */
  BAMBOO: 107,
  /** Bamboo shoot (R-22): you walk through it; water it and it grows */
  SHOOT: 108,
  /** Felled bamboo (R-22): a one-way bridge, like planks */
  BRIDGE: 109,
  /** Haunted wall (R-23): solid, but a ghost drifts through it */
  HAUNTED: 110,
  /** Ectoplasm (R-23): only a ghost stands on it; everything else falls through */
  SPIRIT: 111,
  /** Heavy plate (R-23): only a possessed suit of armor presses it */
  HEAVY_PLATE: 112,
  /** Pressed heavy plate (R-23) */
  HEAVY_DOWN: 113,
  /** Iron gate (R-23): raised for good by its heavy plate */
  IRON_GATE: 114,
  /** Raised iron gate (R-23): you walk under it */
  GATE_UP: 115,
  /** Temple wall (R-24): solid; age it (Y) and it crumbles */
  RUIN: 116,
  /** Rubble (R-24): you walk through it; rewind it (X) and it's a wall again */
  RUBBLE: 117,
  /** Plank bridge (R-24): one-way; age it and it rots */
  PLANKS: 118,
  /** Rotten planks (R-24): they hold nothing; rewind them and they're a bridge */
  ROTTEN: 119,
  /** Sapling (R-24): age it into a tree, then an ancient tree */
  SAPLING: 120,
  /** Tree trunk (R-24): you walk through it */
  TRUNK: 121,
  /** Tree crown (R-24): one-way leaves */
  CROWN: 122,
  /** Fossil (R-24): an aged scarab, solid stone for a while */
  FOSSIL: 123,
  /** Pastel checkerboard (R-25): solid in both layers */
  CHECKER: 124,
  /** Dream tile, eyes open (R-25): only a faint picture you walk through */
  DREAM_FAINT: 125,
  /** Dream tile, eyes closed (R-25): solid */
  DREAM_SOLID: 126,
  /** Waking tile, eyes open (R-25): solid */
  WAKE_SOLID: 127,
  /** Waking tile, eyes closed (R-25): only a faint picture you walk through */
  WAKE_FAINT: 128,
  /** Damp beige carpet (R-26): the floor of the halls */
  CARPET: 129,
  /** Mono-yellow wallpaper wall (R-26) */
  HALL_WALL: 130,
  /** A seam in the wallpaper (R-26): a wall until you chalk a door on it */
  SEAM: 131,
  /** A seam with a chalk door on it (R-26): open, you walk through */
  SEAM_OPEN: 132,
  /** Filing cabinet (R-26): solid; shuffles towards you in the dark */
  CABINET: 133,
  /** White pool tiles (R-26) */
  POOL_TILE: 134,
  /** Corrupted ground (R-27): stripes of a palette that slipped */
  GLITCH_GROUND: 135,
  /** Missing texture (R-27): a magenta-and-black checker block */
  MISSING: 136,
  /** Data brick (R-27): a plain data block; Y next to it copies it */
  DATA_BRICK: 137,
  /** Bounce byte (R-27): a springy data block that launches you up high */
  BOUNCE_BYTE: 138,
  /** Heavy byte (R-27): pasted in the air it falls, presses plates and crushes critters */
  HEAVY_BYTE: 139,
  /** Your pasted copies (R-27): at most 3 at a time, never saved */
  PASTE_BRICK: 140,
  PASTE_BOUNCE: 141,
  PASTE_HEAVY: 142,
  /** A static pit (R-27): it stings and sends you back to safe ground */
  STATIC: 143,
  /** Byte plate (R-27): a heavy byte presses it and opens its gate */
  BYTE_PLATE: 144,
  PLATE_DOWN: 145,
  /** Corrupted gate (R-27): a wall of scrambled pixels, opened by its plate */
  GLITCH_GATE: 146,
  /** The Checksum Altar (R-27): paste a shard of the Fragmented Sprite here */
  ALTAR: 147,
  /** Checkered marble floor (R-28) */
  PLAZA_FLOOR: 148,
  /** Pastel mall wall (R-28) */
  PLAZA_WALL: 149,
  /** Escalator steps (R-28): diagonal conveyors named by the way they run
   * before a flip (up-right, up-left, down-right, down-left); X reverses
   * them all */
  ESC_UR: 150,
  ESC_UL: 151,
  ESC_DR: 152,
  ESC_DL: 153,
  /** Moving walkways (R-28): they carry you sideways; X reverses them */
  WALK_R: 154,
  WALK_L: 155,
  /** A rolled-down shop shutter (R-28): a cart on its plate raises it */
  SHUTTER: 156,
  /** Cart plate (R-28): only your rolling shopping cart presses it */
  CART_PLATE: 157,
  CART_PLATE_DOWN: 158,
  /** Fairground boardwalk (R-29) */
  FAIR_FLOOR: 159,
  /** Candy-striped funfair wall (R-29) */
  FAIR_WALL: 160,
  /** Puffy Blocks (R-29) in their three stages: flat (a skin you walk
   * through), puffy (solid) and taut (solid and bouncy). X pumps air in,
   * Y lets it out */
  PUFF_FLAT: 161,
  PUFF_SOFT: 162,
  PUFF_TAUT: 163,
  /** Bounce Domes (R-29): puffy ones give a small bounce, taut ones a huge one */
  DOME_FLAT: 164,
  DOME_SOFT: 165,
  DOME_TAUT: 166,
  /** Inflatable Tubes (R-29): bridges over pits and tubes across halls */
  TUBE_FLAT: 167,
  TUBE_SOFT: 168,
  TUBE_TAUT: 169,
  /** Foam-ball pit (R-29): you sink slowly and swim through it, never short of air */
  BALL_PIT: 170,
  /** Cabinet floor and wall of Flipper Heights (R-30) */
  FLIP_FLOOR: 171,
  FLIP_WALL: 172,
  /** Chrome rail (R-30): jump-through, and rail rollers race on it */
  FLIP_RAIL: 173,
  /** Drop target (R-30): solid until a steel ball, a stomp or a dash knocks
   * it down; a whole bank down opens its gate */
  DROP_TARGET: 174,
  DROP_DOWN: 175,
  /** Lit gate (R-30): opens for good when its lanes are lit or its bank of
   * targets is down */
  FLIP_GATE: 176,
  /** Sail-bridge of the west wind (R-31): one-way, down while the wind blows west */
  SAIL_WEST: 177,
  /** Folded sail of the west wind (R-31): just air */
  SAIL_WEST_UP: 178,
  /** Sail-bridge of the east wind (R-31): one-way, down while the wind blows east */
  SAIL_EAST: 179,
  /** Folded sail of the east wind (R-31): just air */
  SAIL_EAST_UP: 180,
  /** Updraft vent (R-31): a solid grate; its warm air lifts an open glider */
  UPDRAFT: 181,
  /** Stage boards and walls (R-32) */
  STAGE_FLOOR: 182,
  STAGE_WALL: 183,
  /** Cardboard prop (R-32): solid; casts a shadow away from the lamp */
  PROP: 184,
  /** Shadow edge (R-32): one-way, the top row of a prop's shadow */
  SHADOW: 185,
  /** Paper screen (R-32): a wall while lit */
  SCREEN: 186,
  /** Paper screen in shadow (R-32): walk through it */
  SCREEN_DARK: 187,
  /** Shadow body (R-32): just darkness */
  SHADOW_FILL: 188,
  /** Foundry floor plates and brick (R-33) */
  FOUNDRY_FLOOR: 189,
  FOUNDRY_WALL: 190,
  /** Gear hub (R-33): solid */
  HUB: 191,
  /** Gear arm (R-33): solid; turns a quarter turn with X or Y */
  ARM: 192,
  /** Golden grass and red earth (R-34) */
  SAVANNA_GRASS: 193,
  SAVANNA_DIRT: 194,
  /** Sun totem (R-34): solid; the boomerang lights it and opens its gates */
  TOTEM: 195,
  TOTEM_LIT: 196,
  /** Reed gate (R-34): solid until its totem is lit */
  REED_GATE: 197,
  /** Rope (R-34): the boomerang cuts it */
  ROPE: 198,
  /** Drawbridge deck (R-34): one-way */
  DECK: 199,
  /** R-35 Honeycomb Apiary */
  COMB_FLOOR: 200,
  WAX_WALL: 201,
  HONEY_WALL: 202,
  SWARM: 203,
  SWARM_CALM: 204,
  HIVE_VALVE: 205,
  HIVE_FULL: 206,
  WAX_GATE: 207,
  /** R-36 Coral Caldera */
  CORAL_ROCK: 208,
  REEF_SAND: 209,
  GEYSER_VENT: 210,
  GEYSER_PLUME: 211,
  BRITTLE_CORAL: 212,
  TURBINE: 213,
  TURBINE_ON: 214,
  REEF_GATE: 215,
  /** R-37 Prism Citadel */
  CITADEL_STONE: 216,
  RUBY_ON: 217,
  RUBY_OFF: 218,
  EMERALD_ON: 219,
  EMERALD_OFF: 220,
  SAPPHIRE_ON: 221,
  SAPPHIRE_OFF: 222,
  PRISM_LOCK: 223,
  PRISM_LIT: 224,
  CRYSTAL_GATE: 225,
  /** R-38 Alchemist's Cellar */
  CELLAR_STONE: 226,
  CELLAR_FLOOR: 227,
  ACID_POOL: 228,
  SALT_CRUST: 229,
  CAULDRON: 230,
  CAULDRON_LIT: 231,
  RUNE_GATE: 232,
  /** R-39 to R-41 share these, each drawn its own way: ground, wall, the
   * sea that hurts, and locks (a thread knob, a scale, a bone chime) */
  REALM_TOP: 233,
  REALM_WALL: 234,
  REALM_SEA: 235,
  LOCK: 236,
  LOCK_LIT: 237,
  LOCK_GATE: 238,
  /** R-39 Yarnwick: your stitches, your scarves, pegs and loose-knit walls */
  KNIT: 239,
  SCARF: 240,
  PEG: 241,
  LOOSE: 242,
  /** R-40 Postmark Station: stamps fly through, you don't */
  SLOT: 243,
  /** R-41 Fossil Hollow: only Nub's charge breaks them */
  BOULDER: 244,
} as const;
export const TILE_COUNT = 245;

export function isSolidTile(t: number): boolean {
  return !(
    t === T.AIR ||
    t === T.VINE ||
    t === T.WATER ||
    t === T.KELP ||
    t === T.CLOUD ||
    t === T.PLANK ||
    t === T.NIGHT_PLAT ||
    t === T.SPIKES ||
    t === T.INK_SEA ||
    t === T.LAVA ||
    t === T.LEAVES ||
    t === T.ANCHOR ||
    t === T.CLOUD_SEA ||
    t === T.GATE_OPEN ||
    t === T.BEAT_RED_OFF ||
    t === T.BEAT_BLUE_OFF ||
    t === T.LUMEN ||
    t === T.LUMEN_OFF ||
    t === T.UMBRA_OFF ||
    t === T.HOJA ||
    t === T.ZARZA ||
    t === T.QUARTZ ||
    t === T.FOLD_BENT ||
    t === T.QUICKSAND ||
    t === T.DREAM_FLOWER ||
    t === T.FUSE ||
    t === T.FUSE_LIT ||
    t === T.EMBER ||
    t === T.RAIL ||
    t === T.SWITCH ||
    t === T.SWITCH_UP ||
    t === T.LAID_RAIL ||
    t === T.TRESTLE ||
    t === T.RAFT ||
    t === T.CLAM_OPEN ||
    t === T.BUD ||
    t === T.BLOOM ||
    t === T.CANOPY ||
    t === T.BOUGH ||
    t === T.SHOOT ||
    t === T.BRIDGE ||
    t === T.SPIRIT ||
    t === T.GATE_UP ||
    t === T.RUBBLE ||
    t === T.PLANKS ||
    t === T.ROTTEN ||
    t === T.SAPLING ||
    t === T.TRUNK ||
    t === T.CROWN ||
    t === T.DREAM_FAINT ||
    t === T.WAKE_FAINT ||
    t === T.SEAM_OPEN ||
    t === T.STATIC ||
    t === T.PUFF_FLAT ||
    t === T.DOME_FLAT ||
    t === T.TUBE_FLAT ||
    t === T.BALL_PIT ||
    t === T.FLIP_RAIL ||
    t === T.DROP_DOWN ||
    t === T.SAIL_WEST ||
    t === T.SAIL_WEST_UP ||
    t === T.SAIL_EAST ||
    t === T.SAIL_EAST_UP ||
    t === T.SHADOW ||
    t === T.SHADOW_FILL ||
    t === T.SCREEN_DARK ||
    t === T.ROPE ||
    t === T.DECK ||
    t === T.SWARM ||
    t === T.SWARM_CALM ||
    t === T.GEYSER_PLUME ||
    t === T.RUBY_OFF ||
    t === T.EMERALD_OFF ||
    t === T.SAPPHIRE_OFF ||
    t === T.ACID_POOL ||
    t === T.REALM_SEA ||
    t === T.KNIT ||
    t === T.SCARF ||
    t === T.PEG
  );
}

export const PAINT = { NONE: 0, BLUE: 1, ORANGE: 2, GREEN: 3 } as const;
export type PaintColor = 1 | 2 | 3;

/** Colores de efectos (mismo orden que `fxc` en Rust). */
export const FX_COLORS = [
  '#ffffff',
  '#fde047',
  '#facc15',
  '#f87171',
  '#60a5fa',
  '#38bdf8',
  '#4ade80',
  '#f97316',
  '#a16207',
  '#8b5a2b',
  '#9ca3af',
  '#c084fc',
  '#f472b6',
  '#67e8f9',
  '#3b82f6',
  '#22c55e',
  '#fef9c3',
  '#bbf7d0',
  '#e0f2fe',
  '#e879f9',
];

export const FX_KIND = { BURST: 0, SPARKLE: 1, DUST: 2, SPLASH: 3, RING: 4, DEBRIS: 5 } as const;

export type EnemyKind =
  | 'mole'
  | 'shade'
  | 'gull'
  | 'eraser'
  | 'jelly'
  | 'crab'
  | 'drone'
  | 'bat'
  | 'beetle'
  | 'puffer'
  | 'inkling'
  | 'chomper'
  | 'ink_shark'
  | 'eel'
  | 'turret'
  | 'gargoyle'
  | 'storm_cloud'
  | 'pendulum'
  | 'cuckoo'
  | 'windup'
  | 'note_hopper'
  | 'cymbal'
  | 'penguin'
  | 'snowman'
  | 'icicle'
  | 'salamander'
  | 'mimic'
  | 'prism'
  | 'urchin'
  | 'bubble_fish'
  | 'moth'
  | 'shadeling'
  | 'ant'
  | 'ladybug'
  | 'snail'
  | 'selenite'
  | 'orbiter'
  | 'meteorin'
  | 'paper_crane'
  | 'paper_frog'
  | 'paper_plane'
  | 'sand_fish'
  | 'roller_beetle'
  | 'vulture'
  | 'dream_sheep'
  | 'nightmare'
  | 'alarm_clock'
  | 'firecracker'
  | 'spark_sprite'
  | 'pinwheel'
  | 'rail_runner'
  | 'coal_imp'
  | 'smoke_puff'
  | 'mudskipper'
  | 'tidestar'
  | 'sawfish'
  | 'bumblebee'
  | 'hedgehog'
  | 'frostling'
  | 'sled_hare'
  | 'gumdrop'
  | 'snow_sprite'
  | 'mist_frog'
  | 'kite_sparrow'
  | 'nut_monkey'
  | 'rattle_armor'
  | 'belfry_bat'
  | 'sheet_specter'
  | 'sun_scarab'
  | 'dust_mummy'
  | 'glyph_hawk'
  | 'floatie_telly'
  | 'pool_ducky'
  | 'daydream_moth'
  | 'doorling'
  | 'flicker_tube'
  | 'swivel_chair'
  | 'caution_hopper'
  | 'buzzfly'
  | 'pixel_mite'
  | 'lag_ghost'
  | 'checker_slime'
  | 'scanline_bat'
  | 'runaway_cart'
  | 'floor_sweeper'
  | 'mannequin'
  | 'court_gull'
  | 'balloon_hound'
  | 'jack_crate'
  | 'streamer_snake'
  | 'bouncy_ball'
  | 'tilt_gremlin'
  | 'pop_bug'
  | 'rail_roller'
  | 'score_sprite'
  | 'tumbleweed'
  | 'kestrel'
  | 'woolly_ram'
  | 'shadow_hound'
  | 'stage_rat'
  | 'marionette'
  | 'spotlight_moth'
  | 'spark_mite'
  | 'cog_crab'
  | 'steam_imp'
  | 'rivet_bat'
  | 'meerkat'
  | 'hornbill'
  | 'warthog'
  | 'termite_soldier'
  | 'drone_bee'
  | 'wax_grub'
  | 'pollen_mite'
  | 'wasp_guard'
  | 'puffer_orb'
  | 'reef_shrimp'
  | 'vent_crab'
  | 'anemone_jelly'
  | 'glass_moth'
  | 'gargoyle_imp'
  | 'bell_wisp'
  | 'shard_knight'
  | 'flask_slime'
  | 'homunculus'
  | 'fume_bat'
  | 'mortar_golem'
  | 'pin_hog'
  | 'button_bug'
  | 'wool_moth'
  | 'sock_snake'
  | 'box_hopper'
  | 'letter_owl'
  | 'stamp_roller'
  | 'tube_mouse'
  | 'raptorling'
  | 'pterling'
  | 'ammonite'
  | 'tar_blob'
  | 'hawk';

export type GuardianKind = 'king_mole' | 'chroma_kraken' | 'magnet_leviathan' | 'storm_titan' | 'clock_master' | 'maestro' | 'yeti' | 'magma_colossus' | 'glass_harlequin' | 'foam_whale' | 'eclipse_owl' | 'armored_beetle' | 'wandering_comet' | 'paper_monarch' | 'hourglass_scorpion' | 'insomniac' | 'powder_phoenix' | 'iron_express' | 'bellshell_king' | 'elder_stag' | 'gingerbread_golem' | 'jade_mantis' | 'phantom_duke' | 'eon_sphinx' | 'dreaming_set' | 'old_flicker' | 'fragmented_sprite' | 'marble_bust' | 'grand_puff' | 'jackpot_warden' | 'tempest_kite' | 'grand_marionette' | 'brass_colossus' | 'thunder_rhino' | 'royal_hornet' | 'steam_nautilus' | 'prism_gargoyle' | 'grand_alembic' | 'king_tangle' | 'grand_franker' | 'bonehorn';

export type PickupKind =
  | 'orb'
  | 'big_orb'
  | 'heart'
  | 'seed'
  | 'relic'
  | 'heart_container'
  | 'up_double_jump'
  | 'up_diamond_drill'
  | 'up_vine_burst'
  | 'up_turbo_drill'
  | 'up_paint_orange'
  | 'up_paint_green'
  | 'up_oxygen'
  | 'up_magnet_boots'
  | 'up_long_hook'
  | 'up_double_gust'
  | 'block_crate'
  | 'quest_item'
  | 'super_star';

export type NpcKind = 'elder' | 'kid' | 'merchant' | 'sailor' | 'robot' | 'sage' | 'miner';

export type DecorKind =
  | 'house_a'
  | 'house_b'
  | 'lamp'
  | 'sign'
  | 'fence'
  | 'crate'
  | 'barrel'
  | 'bush'
  | 'big_tree'
  | 'crane'
  | 'chimney'
  | 'lighthouse'
  | 'mast'
  | 'statue'
  | 'rock'
  | 'flowers'
  | 'tent'
  | 'pillar'
  | 'anchor'
  | 'antenna'
  | 'clock'
  | 'gear'
  | 'organ'
  | 'harp'
  | 'igloo'
  | 'snow_pine'
  | 'anvil'
  | 'furnace'
  | 'tub'
  | 'wand'
  | 'lantern_arch'
  | 'owl_totem'
  | 'watering_can'
  | 'flower_pot'
  | 'thimble'
  | 'telescope'
  | 'orrery'
  | 'moon_rock'
  | 'giant_scissors'
  | 'pencils'
  | 'paper_boat'
  | 'palm'
  | 'cactus'
  | 'hourglass'
  | 'bed'
  | 'toy_blocks'
  | 'night_lamp'
  | 'carousel'
  | 'fair_stall'
  | 'rocket_rack'
  | 'signal_post'
  | 'water_tower'
  | 'coal_wagon'
  | 'buoy'
  | 'net_rack'
  | 'scarecrow'
  | 'birdhouse'
  | 'sled'
  | 'gift_stack'
  | 'pagoda'
  | 'stone_lantern'
  | 'gravestone'
  | 'candelabra'
  | 'obelisk'
  | 'sundial'
  | 'lone_door'
  | 'giant_flower'
  | 'swing_set'
  | 'exit_sign'
  | 'false_exit'
  | 'wall_door'
  | 'water_cooler'
  | 'office_plant'
  | 'garbled_sign'
  | 'tile_fragment'
  | 'debug_terminal'
  | 'color_bars'
  | 'big_cursor'
  | 'potted_palm'
  | 'plinth_bust'
  | 'neon_sign'
  | 'mall_bench'
  | 'dry_fountain'
  | 'bunting_pole'
  | 'candy_tent'
  | 'balloon_bunch'
  | 'ferris_wheel'
  | 'prize_stand'
  | 'neon_arrow'
  | 'scoreboard'
  | 'gear_spring'
  | 'arcade_stool'
  | 'windmill'
  | 'hay_bale'
  | 'curtain'
  | 'footlights'
  | 'costume_rack'
  | 'prompt_box'
  | 'gear_pile'
  | 'steam_pipe'
  | 'acacia'
  | 'termite_mound'
  | 'talking_drum'
  | 'giant_hive'
  | 'clover_patch'
  | 'honey_pot'
  | 'sea_fan'
  | 'anchor_post'
  | 'coral_arch'
  | 'rose_window'
  | 'stone_pillar'
  | 'brazier_stand'
  | 'alchemy_shelf'
  | 'copper_still'
  | 'book_stack'
  | 'spool_tower'
  | 'knit_tree'
  | 'button_flower'
  | 'mail_post'
  | 'parcel_pile'
  | 'pigeon_perch'
  | 'rib_arch'
  | 'fern_tree'
  | 'dino_egg';

export type ProjectileKind = 'paint' | 'pulse' | 'shockwave' | 'boss_orb' | 'rock' | 'star' | 'bolt' | 'seed' | 'gear' | 'note' | 'ice' | 'snowball' | 'magma' | 'light' | 'foam' | 'feather' | 'shard' | 'paper_dart' | 'sand_clump' | 'stinger' | 'nightmare_orb' | 'ember' | 'coal' | 'pearl' | 'acorn' | 'candy' | 'leaf_blade' | 'ghost_flame' | 'static_spark' | 'buzz_spark' | 'glitch_pixel' | 'confetti' | 'tilt_spark';

export interface PlayerView {
  x: number;
  y: number;
  w: number;
  h: number;
  vx: number;
  vy: number;
  facing: number;
  onGround: boolean;
  hp: number;
  maxHp: number;
  invuln: number;
  /** Assist mode is on in the engine (it sends this only while it is) */
  assist?: boolean;
  /** Assist mode: the last hit cost no heart, the next one will */
  halfHeart?: boolean;
  /** Fotogramas restantes de Estrella Prisma (invencible) */
  starTimer: number;
  climbing: boolean;
  swimming: boolean;
  gliding: boolean;
  stuck: 'none' | 'wall_left' | 'wall_right' | 'ceiling';
  oxygen: number;
  maxOxygen: number;
  polarity: number;
  paintColor: PaintColor;
  seeds: number;
  maxSeeds: number;
  drilling: number;
  shooting: number;
  dashTimer: number;
  dashCooldown: number;
  slamming: boolean;
  /** Super Taladro hacia arriba (3.8): fotogramas restantes */
  drillUp: number;
  anim: number;
  landTimer: number;
  deathTimer: number;
  blocks: number;
  maxBlocks: number;
  hooked: boolean;
  hookX: number;
  hookY: number;
  gusts: number;
}

export interface UpgradesView {
  doubleJump: boolean;
  diamondDrill: boolean;
  paintOrange: boolean;
  paintGreen: boolean;
  oxygenTank: boolean;
  magnetBoots: boolean;
  treasureMap: boolean;
  orbMagnet: boolean;
  dashTurbo: boolean;
  rapidInk: boolean;
  pulseAmp: boolean;
  longHook: boolean;
  doubleGust: boolean;
  /** Enredadera Relámpago (3.9, R-1): Y hace brotar 3 enredaderas */
  vineBurst: boolean;
  /** Broca Ancha (3.11): el Super Taladro y el pisotón abren 5 de ancho, el dash 3 de alto */
  wideDrill: boolean;
  /** Detector de Vetas (3.11): las vetas brillan y las de gemas dan el doble */
  veinSense: boolean;
  /** Turbotaladro (3.11): dos Super Taladros por salto */
  turboDrill: boolean;
}

/** 3.50: a moving platform: left edge, top and width, and the two ends of its
 * path (on a clock dial: its center, its radius in `bx`, and `by` = -1) */
export interface FerryView {
  x: number;
  y: number;
  w: number;
  ax: number;
  ay: number;
  bx: number;
  by: number;
}

export interface GuardianView {
  kind: GuardianKind;
  name: string;
  x: number;
  y: number;
  w: number;
  h: number;
  hp: number;
  maxHp: number;
  active: boolean;
  defeated: boolean;
  phase: number;
  state: number;
  hurtTimer: number;
  polarity: number;
  neededColor: PaintColor;
  onGround: boolean;
  stun: number;
  /** 3.15: velocidad horizontal (el Escarabajo mira hacia donde embiste) */
  vx?: number;
}

export interface EnemyView {
  idx: number;
  kind: EnemyKind;
  x: number;
  y: number;
  w: number;
  h: number;
  dir: number;
  hurt: number;
  state: number;
  tick: number;
  /** Enemigo dorado (3.6): aguanta un golpe más y suelta +10 orbes */
  golden: boolean;
}

export interface PickupView {
  id: number;
  kind: PickupKind;
  x: number;
  y: number;
  bob: number;
  taken: boolean;
}

export interface ShrineView {
  id: number;
  x: number;
  y: number;
  active: boolean;
  name: string;
}

export interface FragmentView {
  id: number;
  x: number;
  y: number;
  hint: string;
  taken: boolean;
}

export interface BeaconView {
  id: number;
  x: number;
  y: number;
  color: PaintColor;
  lit: boolean;
}

export interface ZoneView {
  x: number;
  y: number;
  w: number;
  h: number;
  kind: 'updraft' | 'bubbles' | 'storm';
}

export interface RodView {
  x: number;
  y: number;
  arena: boolean;
  charged: boolean;
  glow: number;
}

export interface StrikeView {
  x: number;
  top: number;
  bottom: number;
  warn: number;
  hit: number;
  fromBoss: boolean;
}

export interface FishingSpotView {
  x: number;
  y: number;
  bobX: number;
  bobY: number;
}

export interface ChestView {
  x: number;
  y: number;
  hidden: boolean;
  heart: boolean;
  opened: boolean;
}

export interface ShopItemView {
  kind: string;
  label: string;
  price: number;
}

export interface NpcView {
  kind: NpcKind;
  name: string;
  x: number;
  y: number;
  lines: string[];
  shop: ShopItemView[];
  line: number;
  soldMask: number;
}

export interface TrialView {
  name: string;
  x: number;
  y: number;
  time: number;
  rings: Array<[number, number]>;
  done: boolean;
}

/** Desafío de Combate (3.7): tótem que lanza 3 oleadas de enemigos */
export interface BrawlView {
  name: string;
  x: number;
  y: number;
  /** Ya lo superaste alguna vez en este reino */
  won: boolean;
}

export interface SecretView {
  x: number;
  y: number;
  w: number;
  h: number;
  found: boolean;
}

export interface DecorView {
  kind: DecorKind;
  x: number;
  y: number;
}

export interface ProjectileView {
  id: number;
  kind: ProjectileKind;
  x: number;
  y: number;
  color: number;
  life: number;
  maxLife: number;
  radius: number;
  vx: number;
}

export interface Particle {
  x: number;
  y: number;
  vx: number;
  vy: number;
  life: number;
  maxLife: number;
  color: string;
  size: number;
  gravity: number;
  shape: 0 | 1 | 2; // 0 cuadrado, 1 destello, 2 anillo
}

export interface FloatText {
  x: number;
  y: number;
  text: string;
  color: string;
  life: number;
}

/** R-9: portal sobre la cara de un espejo: casilla (c, r) y normal (nx, ny) hacia el lado libre */
export type MirrorPortalView = [number, number, number, number];

/** R-11: farol [id, x, y, apoyo (0 en el aire, 1 en el suelo, 2 colgado de una pared)] */
export type FarolView = [number, number, number, number];
/** R-13: estrella fugaz lanzada con Y: [id, x, y, vx, vy] */
export type AstroStarView = [number, number, number, number, number];
/** R-16: nota de la canción de cuna [id, x, y] */
export type LullabyView = [number, number, number];
/** R-16: bicho dormido [índice del enemigo, col, fila de su nube (-1 sin nube), fotogramas que le quedan] */
export type SleeperView = [number, number, number, number];
/** R-17: chispa (tipo 0) o cohete (tipo 1) en vuelo: [id, tipo, x, y, vx, vy] */
export type FwShotView = [number, number, number, number, number, number];
/** R-11: radio de la luz de un farol y del destello (px), como en `sim/lantern.rs` */
export const LIGHT_RADIUS = 3.5 * 32;

/** R-10: tipos de pompa (ver `pompa` en types.rs) */
export const POMPA = { SHOT: 0, TRAP: 1, VENT: 2, HOSTILE: 3 } as const;
/** R-10: pompa [id, tipo, x, y, radio, vida, índice del enemigo atrapado o -1] */
export type PompaView = [number, number, number, number, number, number, number];

export interface QuestView {
  npc: number;
  item: string;
  offer: string;
  waiting: string;
  thanks: string;
}

/** 3.32: one room of a house (pixels) */
export interface HomeRoomGeo {
  x: number;
  y: number;
  w: number;
  h: number;
  /** y of the floor you stand on */
  floorY: number;
  exitX: number;
  bookX: number;
  /** x of the 4 floor spots */
  floorX: number[];
  /** x of the 3 wall spots, and their y */
  wallX: number[];
  wallY: number;
}

/** 3.32: what stands in a room: 4 floor spots, 3 wall spots (furniture ids,
 *  0 = empty), the wallpaper and the floor */
export interface HomeLayout {
  floor: number[];
  wall: number[];
  paper: number;
  flooring: number;
}

export interface HomeView {
  rooms: HomeRoomGeo[];
  /** Outdoor doors (x center, y of the ground) */
  doors: Array<[number, number]>;
  /** Room you're in (-1 = outdoors), spot you stand at, door you stand at */
  inside: number;
  at: number;
  near: number;
  layout: HomeLayout[];
  /** Bits of the spots that only show a preview (for sale, not bought) */
  ghosts: number[];
  /** The layout as the engine saves it (set when it changes) */
  text: string | null;
  textVersion: number;
}

export interface RealmView {
  realm: RealmId;
  levelIndex: number;
  name: string;
  code: string;
  cols: number;
  rows: number;
  /** 3.32: rows of the realm you play in (the houses' rooms live in rows
   *  under it; the map, the minimap and explored % stop here) */
  mapRows: number;
  /** 3.32: the houses you can walk into (R-1 has two; 3.33: every other realm
   *  one; null in an engine older than 3.32) */
  home: HomeView | null;
  tiles: Uint8Array;
  /** Casillas originales del mapa, solo si se cargó una partida (para el fondo) */
  baseTiles?: Uint8Array;
  paint: Uint8Array;
  surface: Int16Array;
  waterRow: number;
  dayLength: number;
  hasDayNight: boolean;
  explored: Uint8Array;
  exploredCols: number;
  exploredRows: number;
  exploredVersion: number;
  tileVersion: number;
  shrines: ShrineView[];
  fragments: FragmentView[];
  beacons: BeaconView[];
  zones: ZoneView[];
  sunflowers: Array<{ x: number; y: number }>;
  pickups: PickupView[];
  chests: ChestView[];
  npcs: NpcView[];
  trials: TrialView[];
  brawls: BrawlView[];
  /** Desafíos de Combate superados en este reino (cuenta repeticiones) */
  brawlWins: number;
  secrets: SecretView[];
  decor: DecorView[];
  /** near (3.49): you stand at it and ▲ goes in */
  portal: { x: number; y: number; open: boolean; near: boolean };
  fragmentsNeeded: number;
  relicsTotal: number;
  guardianName: string;
  frame: number;
  clock: number;
  isNight: boolean;
  cameraX: number;
  cameraY: number;
  shake: number;
  orbs: number;
  score: number;
  relics: number;
  secretsFound: number;
  chestsOpened: number;
  respawnShrine: number;
  cleared: boolean;
  clearTimer: number;
  requestNext: boolean;
  returnHold: number;
  hint: string;
  hintTimer: number;
  music: BgmTrackId;
  combo: number;
  talk: number;
  quest: QuestView | null;
  questState: number;
  blocksPlaced: number;
  rods: RodView[];
  strikes: StrikeView[];
  fishingSpots: FishingSpotView[];
  /** [lugar, estado (1 espera, 2 ¡pica!, 3 captura), fotogramas] */
  fishing: [number, number, number] | null;
  lastCatch: string;
  fishCaught: number;
  goldenFish: number;
  starsCaught: number;
  hooksUsed: number;
  /** R-5: tiempo detenido / recarga, eco [x, y, vida], destino del eco y placas pisadas */
  timeFreeze: number;
  freezeCool: number;
  echoCool: number;
  echo: [number, number, number] | null;
  rewindTo: [number, number] | null;
  platesDown: number[];
  freezesUsed: number;
  echoesUsed: number;
  echoOpens: number;
  /** R-6: fase del compás (0 rojos / 1 azules), reloj del compás (0..120) y recarga del metrónomo */
  beatPhase: number;
  beatTimer: number;
  metroCool: number;
  /** Campanas planas: [c, r, vibrando, arena(0/1), sonó(0/1), ...] */
  bells: number[];
  bellsRung: number;
  bellsTotal: number;
  pianoNotes: number;
  metroUsed: number;
  /** R-7: casillas congeladas, llamaradas y frío acumulado en el agua helada */
  frozenMade: number;
  flamesUsed: number;
  /** R-8: erupciones (Y) y veces que derribaste al Coloso de Magma */
  eruptions: number;
  knockdowns: number;
  /** R-9: portales Sol (X) y Luna (Y): [c, r, nx, ny] del espejo, o null */
  mirrors: [MirrorPortalView | null, MirrorPortalView | null];
  /** R-9: guía de puntería [x0, y0, x1, y1] cuando X / Y abrirían un espejo */
  mirrorGuide: [number, number, number, number] | null;
  /** R-9: espejos abiertos, viajes por ellos y rayos de luz devueltos */
  mirrorsMade: number;
  warps: number;
  reflects: number;
  /** R-10: pompas cerca de la cámara */
  pompas: PompaView[];
  /** R-10: burbuja que te envuelve (fotogramas), si es la del Pez Pompero y si ya la usaste en este salto */
  floatTimer: number;
  floatForced: boolean;
  floatSpent: boolean;
  /** R-10: id de la pompa en la que vas montado, o -1 */
  riding: number;
  /** R-10: pompas sopladas, enemigos atrapados, pompas reventadas, viajes y burbujas */
  pompasBlown: number;
  traps: number;
  pops: number;
  rides: number;
  floats: number;
  /** R-11: faroles encendidos y destello (fotogramas, enfriamiento y si ya se usó en este salto) */
  faroles: FarolView[];
  flashTimer: number;
  flashCool: number;
  flashSpent: boolean;
  /** R-11: faroles lanzados, destellos, sombríos derrotados y faroles que apagaron las polillas */
  farolesThrown: number;
  flashes: number;
  shadesLit: number;
  farolesLost: number;
  /** 3.16: gong de la revancha (centro y suelo; 0 si no hay), revancha en curso,
   *  revanchas ganadas en este reino, tiempo de la actual y mejor tiempo (fotogramas) */
  gongX: number;
  gongY: number;
  fury: boolean;
  furyWins: number;
  furyTime: number;
  furyBest: number;
  /** R-12: tamaño (-1 diminuto, 0 normal, 1 gigante), tiempo de gigante y enfriamiento */
  sizeState: number;
  giantTimer: number;
  giantCool: number;
  /** R-12: veces encogido y gigante, galletas rotas y cosas aplastadas siendo gigante */
  shrinks: number;
  grows: number;
  cookiesBroken: number;
  giantCrushes: number;
  /** R-13: gravedad invertida, X lista, tiempo cayendo hacia arriba y enfriamiento de la estrella */
  gravInv: boolean;
  gravReady: boolean;
  gravAir: number;
  astroCool: number;
  /** R-13: estrellas fugaces en vuelo */
  astroStars: AstroStarView[];
  /** R-13: giros de gravedad, estrellas lanzadas, enemigos volteados y rocas de meteorito rotas */
  gravFlips: number;
  starsThrown: number;
  enemiesFlipped: number;
  meteorsBroken: number;
  /** R-14: hojas que llevas (0 a 3), enfriamiento de las tijeras y del pegamento y
   * fotogramas parado sobre un pliegue */
  paperCarry: number;
  snipCool: number;
  pasteCool: number;
  foldPress: number;
  /** R-14: hojas recortadas y pegadas, origamis recortados y choques de la Grulla Monarca */
  papersCut: number;
  papersPasted: number;
  origamiCut: number;
  monarchCrashes: number;
  /** R-15: puñados de arena que llevas (0 a 5), enfriamiento de la pala y de verter, y
   * fotogramas con la cabeza bajo las arenas movedizas */
  sandCarry: number;
  digCool: number;
  pourCool: number;
  quickSink: number;
  /** R-15: arena cavada y vertida, bichos enterrados y atascos del Escorpión del Reloj */
  sandDug: number;
  sandPoured: number;
  sandBuried: number;
  scorpionStucks: number;
  /** R-16: enfriamiento de la canción de cuna (X) y del despertador (Y), notas en vuelo y bichos dormidos */
  lullabyCool: number;
  alarmCool: number;
  lullabies: LullabyView[];
  sleepers: SleeperView[];
  /** R-16: bichos dormidos, espinas vueltas flores, despegues, sustos al Insomne y rebotes en almohadas */
  dreamSleeps: number;
  dreamFlowers: number;
  dreamLaunches: number;
  insomniacScares: number;
  pillowBounces: number;
  /** R-17: enfriamiento de la chispa y del cohete, chispas y cohetes en vuelo,
   * brasas que ya se apagan ([col, fila, col, fila, ...]) y torre del Fénix */
  sparkCool: number;
  rocketCool: number;
  fwShots: FwShotView[];
  embersFading: number[];
  phoenixPerch: number;
  /** R-17: mechas encendidas, cajas de pólvora, vuelos en mortero, cohetes y derribos del Fénix */
  fusesLit: number;
  powderBlown: number;
  mortarLaunches: number;
  rocketsFired: number;
  phoenixFalls: number;
  /** R-18: vas en vagoneta y hacia dónde corre, enfriamiento del riel,
   * rieles tendidos, el más viejo ([col, fila]) y hacia dónde embiste el Expreso */
  cartOn: number;
  cartDir: number;
  railCool: number;
  railsOut: number;
  railOldest: number[];
  expressDir: number;
  /** R-18: viajes en vagoneta, rieles tendidos, saltos de aguja, carbón roto,
   * bichos arrollados y descarrilamientos del Expreso */
  cartRides: number;
  railsLaid: number;
  switchJumps: number;
  coalSmashed: number;
  cartRams: number;
  expressDerails: number;
  /** R-19: nivel de la marea (0 baja, 1 media, 2 alta), fila de la superficie,
   * enfriamiento de la caracola y hacia dónde nada el Rey Campanacha */
  tideLevel: number;
  tideRow: number;
  tideCool: number;
  kingDir: number;
  /** R-19: cambios de marea, filas subidas en balsa, almejas cruzadas a nado
   * y veces que el Rey quedó varado */
  tideShifts: number;
  raftLifts: number;
  clamSwims: number;
  kingStrands: number;
  /** R-20: estación (0 primavera, 1 verano, 2 otoño, 3 invierno), enfriamiento
   * del cambio y hacia dónde mira el Ciervo Anciano */
  season: number;
  seasonCool: number;
  stagDir: number;
  /** R-20: cambios de estación, rebotes en hojas, pasos sobre el hielo y
   * resbalones del Ciervo */
  seasonShifts: number;
  leafBounces: number;
  iceSteps: number;
  stagSlips: number;
  /** R-21: tilt of the snow globe (-1 left, 0 level, 1 right), cooldown of
   * the tilt and where the Gingerbread Golem faces */
  tilt: number;
  tiltCool: number;
  golemDir: number;
  /** R-21: tilts, cells slid by gifts, critters squashed by gifts and times
   * the Golem was knocked down */
  tiltShifts: number;
  giftSlides: number;
  giftCrushes: number;
  golemKnocks: number;
  /** R-22: cooldowns of the watering can and the sickle, and where the Jade
   * Mantis faces */
  waterCool: number;
  cutCool: number;
  mantisDir: number;
  /** R-22: times you watered, stalks felled, rows ridden up on a growing
   * stalk and times the Mantis was flipped */
  bambooWaters: number;
  bambooCuts: number;
  bambooRides: number;
  mantisFlips: number;
  /** R-23: frames left as a ghost (0 = in your body), frames before you can
   * turn into one again, what you possess (0 nothing, 1 an armor, 2 a bat)
   * and where the Phantom Duke faces */
  ghostTimer: number;
  ghostCool: number;
  possess: number;
  dukeDir: number;
  /** R-23: times you turned into a ghost, critters possessed, heavy plates
   * pressed, specters spooked away and times the Duke was spooked */
  ghostShifts: number;
  possessions: number;
  platesPressed: number;
  specterSpooks: number;
  dukeSpooks: number;
  /** R-24: cooldowns of the hourglass (X rewinds, Y ages) and where the Eon
   * Sphinx faces */
  rewindCool: number;
  ageCool: number;
  sphinxDir: number;
  /** R-24: things rewound and aged, ancient trees grown, critters rewound or
   * aged and times the Sphinx crashed into its pit */
  timeRewinds: number;
  timeAges: number;
  ancientTrees: number;
  crittersAged: number;
  sphinxFalls: number;
  /** 3.54 (R-25 and R-26): bits of the oddities found, whether ▲ opens the
   * door you stand at, frames left in the deep dream, frames X has been held
   * since your eyes closed (-1: not held), frames left of the blur of a slip,
   * times the shy door kept its distance and where the Tenant stands */
  oddSeen: number;
  oddDoor: boolean;
  deep: number;
  deepHold: number;
  slipTime: number;
  shyTrips: number;
  tenant: { x: number; y: number } | null;
  /** R-25: your eyes (closed = the dream layer is solid), the cooldowns of
   * the blink (X) and the memory door (Y), where the door stands (-1 = not
   * planted) and where the Dreaming Set drifts */
  eyesClosed: boolean;
  blinkCool: number;
  doorCool: number;
  doorC: number;
  doorR: number;
  setDir: number;
  /** R-25: blinks, trips through the memory door, dream critters beaten and
   * times you dropped onto the Dreaming Set */
  blinks: number;
  doorTrips: number;
  dreamCritters: number;
  setDrops: number;
  /** R-26: the lights (off = the dark, where cabinets shuffle and tubes
   * fall), the cooldowns of the switch (X) and the chalk (Y), whether the
   * Looping Hallway was marked, where Old Flicker slides and the chalk marks
   * on the walls ([col, row, dir]) */
  lightsOff: boolean;
  switchCool: number;
  chalkCool: number;
  loopBroken: boolean;
  flickerDir: number;
  chalkMarks: [number, number, number][];
  /** R-26: switches flipped, chalk strokes, seams opened and times Old
   * Flicker crashed to the floor */
  switchesFlipped: number;
  chalkDrawn: number;
  seamsOpened: number;
  flickerFalls: number;
  /** R-27: what is on the clipboard (0 empty, 1 data brick, 2 bounce byte,
   * 3 heavy byte, 4 a shard of the Fragmented Sprite), the cooldowns of the
   * copy (Y) and the paste (X), your pasted copies ([col, row, kind], the
   * oldest first) and the sprite's shards ([x, y, state]: 0 loose, 1 carried,
   * 2 restored in the altar) */
  clipboard: number;
  byteCopyCool: number;
  bytePasteCool: number;
  pasted: [number, number, number][];
  shards: [number, number, number][];
  /** R-27: blocks copied and pasted, critters crushed by heavy bytes, shards
   * restored, flawless wins over the Fragmented Sprite, bounces on bounce
   * bytes and whether the hidden debug menu was found */
  blocksCopied: number;
  blocksPasted: number;
  heavyCrushes: number;
  shardsRestored: number;
  spriteFlawless: number;
  byteBounces: number;
  debugMenuFound: boolean;
  /** R-28: whether the escalators and walkways run reversed (X flips them;
   * realm state, never saved), the cooldowns of the flip (X) and the cart
   * (Y), whether you ride your cart and the cart itself ([x, y, vx] in
   * pixels, null when it isn't out) */
  escalatorsFlipped: boolean;
  flipCool: number;
  cartCool: number;
  ridingCart: boolean;
  cart: [number, number, number] | null;
  /** R-28: flips, critters bowled over by the cart, carts dropped, splashes
   * of the Marble Bust, wins over it without touching the court floor and
   * whether the hidden store was found */
  plazaFlips: number;
  cartKnocks: number;
  cartDrops: number;
  bustSplashes: number;
  bustSkyhigh: number;
  hiddenStoreFound: boolean;
  /** R-29: the pump's cooldown, what X and Y work on now ([kind, stage, x,
   * y]: kind 0 nothing, 1 puffy block, 2 dome, 3 tube, 4 balloon, 5 Grand
   * Puff's valve, whose stage is then the pumps so far), the shaking
   * over-pumped inflatable ([frames, c, r, c, r...], empty when none), the
   * balloon platforms ([x, y, stage, wobble] each), the balloon you ride
   * (-1 none), taut domes bounced in a row and the way Grand Puff faces */
  pumpCool: number;
  pumpTarget: [number, number, number, number];
  wobble: number[];
  balloons: { x: number; y: number; stage: number; wobble: number }[];
  ridingBalloon: number;
  /** 3.50: moving platforms of R-1 to R-5, and the one you stand on (-1 none) */
  ferries: FerryView[];
  ridingFerry: number;
  domeChain: number;
  puffFace: number;
  /** R-29: pumps, valves, Balloon Hounds popped, best run of taut-dome
   * bounces, seams of Grand Puff burst and whether the prize booth was found */
  fairPumps: number;
  fairValves: number;
  houndPops: number;
  domeChainBest: number;
  puffBursts: number;
  prizeBoothFound: boolean;
  /** R-30: the flippers ([x, y] of the pivot, side -1 left / 1 right, length
   * and angle in degrees, positive tip down), the steel balls in play, the
   * pop bumpers and slingshots (with their flash), the rollover lanes (x, y
   * of the floor, letter, lit, group: 255 is the bonus lane), the plungers
   * (pull 0..60), which flipper buttons are held, the flipper you ride (-1
   * none), the rise of the launch in flight (tenths of a row) and the
   * Jackpot Warden (its shield's x, its three chest targets and the frames
   * until they light again; null without one) */
  flippers: { x: number; y: number; side: number; len: number; angle: number }[];
  steelBalls: { x: number; y: number }[];
  bumpers: { x: number; y: number; r: number; flash: number }[];
  slings: { x: number; y: number; w: number; h: number; side: number; flash: number }[];
  lanes: { x: number; y: number; letter: string; lit: boolean; group: number }[];
  plungers: { x: number; y: number; charge: number }[];
  flipHeld: [boolean, boolean];
  ridingFlipper: number;
  flipRise: number;
  warden: { shield: number; targets: { x: number; y: number; lit: boolean }[]; relight: number } | null;
  /** R-30: flips, bumper pops, drop targets knocked down, best flipper rise
   * (tenths of a row), jackpots, the hidden bonus lane and the banks of
   * targets down out of all of them */
  flips: number;
  bumperPops: number;
  targetsDropped: number;
  flipBestRise: number;
  jackpots: number;
  bonusLaneFound: boolean;
  banksDown: number;
  banksTotal: number;
  /** R-31: the wind (-1 blows west, 0 calm, 1 blows east), the cooldown of
   * turning it (Y), the pinwheel glider (X), whether you ride an updraft and
   * where the Tempest Kite faces */
  wind: number;
  windCool: number;
  glider: boolean;
  onUpdraft: boolean;
  kiteDir: number;
  /** R-31: times the wind was turned, glider opens, updrafts ridden, rams
   * stopped by a headwind and times the Kite was grounded */
  windTurns: number;
  gliderOpens: number;
  updraftRides: number;
  ramStops: number;
  kiteDrops: number;
  /** R-32: the lamp (-1 left wing, 0 house lights, 1 right wing), the
   * cooldown of switching it and where the Grand Marionette faces */
  lamp: number;
  lampCool: number;
  puppetDir: number;
  /** R-32: lamps switched and times the Marionette's strings went slack */
  lampTurns: number;
  puppetSlumps: number;
  /** R-33: the cooldown of turning the gears and the way the Brass Colossus
   * walks; gear turns, jams and bonks on the Colossus */
  rotorCool: number;
  colossusDir: number;
  rotorTurns: number;
  rotorJams: number;
  colossusBonks: number;
  /** R-34: the cooldown between throws, where the Thunder Rhino faces, the
   * boomerang in flight, falling logs (flat [x, y, ...]) and logs that still
   * hang over the plain (flat [col, row, ...]) */
  boomCool: number;
  rhinoDir: number;
  boomerang: { x: number; y: number; back: boolean; t: number } | null;
  logs: number[];
  ropeLogs: number[];
  /** R-34: throws, totems lit, ropes cut, logs on the Rhino, orbs fetched */
  boomerangThrows: number;
  totemsLit: number;
  ropesCut: number;
  rhinoDrops: number;
  boomerangOrbs: number;
  /** R-35 Honeycomb Apiary */
  honeyCool: number;
  smokeCool: number;
  smokeTimer: number;
  honeyCling: boolean;
  hornetDir: number;
  /** Honey globs stuck to its wings, and whether its bees cover it (3.49) */
  hornetGum: number;
  hornetBees: boolean;
  honeyShots: number[];
  apiaryShots: number;
  apiaryPuffs: number;
  apiaryValves: number;
  hornetDrops: number;
  /** R-36 Coral Caldera */
  pressure: boolean;
  pressureCool: number;
  jetCool: number;
  jetTimer: number;
  /** Steam built up while the geysers are calm (90: full) and whether the jet is ready (3.49) */
  steam: number;
  jetReady: boolean;
  nautilusDir: number;
  calderaJets: number;
  calderaValves: number;
  coralsBroken: number;
  nautilusFlips: number;
  /** R-37 Prism Citadel */
  lens: number;
  lensCool: number;
  prismCool: number;
  gargoyleDir: number;
  gargoyleColor: number;
  /** Shield layers left, and whether its heart is about to change color */
  gargoyleLayers: number;
  gargoyleFlicker: boolean;
  prismRays: number[];
  lensShifts: number;
  prismShots: number;
  prismsLit: number;
  gargoyleDrops: number;
  /** R-38 Alchemist's Cellar */
  flaskCool: number;
  fizzUsed: boolean;
  fizzTimer: number;
  alembicDir: number;
  /** Flasks the Grand Alembic still takes before it foams over */
  alembicRoom: number;
  flasks: number[];
  flasksThrown: number;
  acidCured: number;
  cauldronsLit: number;
  fizzBoosts: number;
  alembicDrops: number;
  /** R-39 Yarnwick: the thread on its way (from, to), and King Tangle: where
   * it faces and the pulls it still takes */
  yarnCool: number;
  threadTimer: number;
  thread: number[];
  tangleDir: number;
  tanglePulls: number;
  /** R-40 Postmark Station: parcels as [center, floor, stamped 0/1]..., the
   * index of the critter with your stamp (-1: none) and stamps in the air */
  stampCool: number;
  swapCool: number;
  parcels: number[];
  stampedCritter: number;
  stampOn: boolean;
  stampShots: number[];
  /** R-41 Fossil Hollow: riding Nub, frames it stays in its egg, its charge,
   * and Old Bonehorn: where it faces and the rams it still takes */
  nubOn: boolean;
  nubCool: number;
  nubCharge: number;
  nubChargeCool: number;
  boneDir: number;
  boneRams: number;
  pebbles: number[];
  /** What was done in R-39 to R-41 (achievements) */
  stitches: number;
  scarves: number;
  unravels: number;
  knobsPulled: number;
  tangleFalls: number;
  stampsThrown: number;
  swaps: number;
  scalesTipped: number;
  frankerJams: number;
  nubRides: number;
  nubLeaps: number;
  bouldersSmashed: number;
  chimesRung: number;
  boneFalls: number;
  /** 3.41 Wonders (any realm): the wonder going on (kind 0 none, 1 Orb
   * Shower, 2 Moon Hop, 3 Guiding Wisp, 4 Lucky Hour, 5 Wishing Star), its
   * frames left and how long it lasts; the shower orbs, the wisp (with what
   * it leads you to) and the Wishing Star (null when there is none) */
  wonder: { kind: number; timer: number; total: number };
  wonderOrbs: { x: number; y: number; life: number }[];
  wisp: { x: number; y: number; tx: number; ty: number } | null;
  /** 3.51: the Block Magnet of R-1 while it is on: blocks smashed, the cell it
   *  flies to and how far around Rumbo it breaks; and the frames its button has
   *  been held (at 75 the realm is rebuilt) */
  smash: { count: number; col: number; row: number; radius: number; held: boolean } | null;
  wishStar: { x: number; y: number; landed: boolean; life: number } | null;
  /** 3.41: wonders seen, shower orbs caught and Wishing Stars caught */
  wondersSeen: number;
  showerOrbs: number;
  wishStars: number;
  /** 3.11: vetas y vetas de gemas rotas en este reino */
  veinsBroken: number;
  gemsBroken: number;
  cold: number;
  /** 3.6: enemigos arrollados con la Estrella Prisma y dorados derrotados */
  starKills: number;
  goldenKills: number;
  drillBreaks: number;
  /** Fotogramas restantes del cartel de entrada (sólo cliente) */
  introTimer: number;
  player: PlayerView;
  upgrades: UpgradesView;
  guardian: GuardianView | null;
  enemies: EnemyView[];
  projectiles: ProjectileView[];
  activeTrial: { idx: number; timer: number; mask: number } | null;
  activeBrawl: { idx: number; wave: number; timer: number; left: number; pause: number } | null;
  particles: Particle[];
  floatTexts: FloatText[];
  engineBackend: 'native' | 'js';
}

export interface RealmMeta {
  id: RealmId;
  code: string;
  name: string;
  tagline: string;
  guardianName: string;
  toolX: string;
  toolY: string;
  accent: string;
}

export const REALM_METAS: RealmMeta[] = [
  {
    id: 'roots',
    code: 'R-1',
    name: 'DEEP ROOTS',
    tagline: 'Village, giant tree, crystal caves, a maze and the Drill King Mole',
    guardianName: 'DRILL KING MOLE',
    toolX: 'DRILL',
    toolY: 'SEED',
    accent: '#65a30d',
  },
  {
    id: 'ink',
    code: 'R-2',
    name: 'INK ARCHIPELAGO',
    tagline: 'Harbor, sunken ship, sky islands and the Chromatic Kraken',
    guardianName: 'CHROMATIC KRAKEN',
    toolX: 'INK',
    toolY: 'COLOR',
    accent: '#db2777',
  },
  {
    id: 'magnet',
    code: 'R-3',
    name: 'MAGNETIC TRENCH',
    tagline: 'Docks, factory, sunken lab and the Leviathan Core',
    guardianName: 'LEVIATHAN CORE',
    toolX: 'PULSE',
    toolY: 'POLE',
    accent: '#2563eb',
  },
  {
    id: 'storm',
    code: 'R-4',
    name: 'THUNDER PEAKS',
    tagline: 'Islands in the clouds, lightning towers, a hanging garden and the Thunder Titan',
    guardianName: 'THUNDER TITAN',
    toolX: 'HOOK',
    toolY: 'GUST',
    accent: '#7c3aed',
  },
  {
    id: 'clock',
    code: 'R-5',
    name: 'ETERNAL CLOCKWORKS',
    tagline: 'Stop time, team up with your echo from the past and beat the Grand Clockmaker',
    guardianName: 'GRAND CLOCKMAKER',
    toolX: 'PAUSE',
    toolY: 'ECHO',
    accent: '#d97706',
  },
  {
    id: 'music',
    code: 'R-6',
    name: 'CELESTIAL SYMPHONY',
    tagline: 'Blocks change with every beat: drums, a giant piano and the Symphonic Maestro',
    guardianName: 'SYMPHONIC MAESTRO',
    toolX: 'NOTE',
    toolY: 'BEAT',
    accent: '#ec4899',
  },
  {
    id: 'ice',
    code: 'R-7',
    name: 'AURORA GLACIER',
    tagline: 'Slippery ice: freeze the water, melt walls with fire and face the Glacial Yeti',
    guardianName: 'GLACIAL YETI',
    toolX: 'ICE',
    toolY: 'FIRE',
    accent: '#0ea5e9',
  },
  {
    id: 'volcano',
    code: 'R-8',
    name: 'MAGMA FORGE',
    tagline: 'Rivers of lava: throw magma, take off with the Eruption and topple the Magma Colossus',
    guardianName: 'MAGMA COLOSSUS',
    toolX: 'MAGMA',
    toolY: 'ERUPTION',
    accent: '#ea580c',
  },
  {
    id: 'mirror',
    code: 'R-9',
    name: 'PALACE OF MIRRORS',
    tagline: 'Open portals on the quicksilver: go in through one mirror, come out of another and give the light back to the Harlequin',
    guardianName: 'GLASS HARLEQUIN',
    toolX: 'SUN',
    toolY: 'MOON',
    accent: '#8b5cf6',
  },
  {
    id: 'bubble',
    code: 'R-10',
    name: 'BUBBLE LAGOON',
    tagline: 'Trap enemies in bubbles, ride on top of them and stomp the back of the Foam Whale',
    guardianName: 'FOAM WHALE',
    toolX: 'BUBBLE',
    toolY: 'FLOAT',
    accent: '#ec4899',
  },
  {
    id: 'lantern',
    code: 'R-11',
    name: 'LANTERN WOODS',
    tagline: 'Throw lanterns: their light makes bridges appear and melts the shadow walls',
    guardianName: 'ECLIPSE OWL',
    toolX: 'LANTERN',
    toolY: 'FLASH',
    accent: '#f59e0b',
  },
  {
    id: 'garden',
    code: 'R-12',
    name: 'GIANT\'S GARDEN',
    tagline: 'Shrink to slip through mouse holes or grow giant to smash cookies',
    guardianName: 'ARMORED BEETLE',
    toolX: 'SHRINK',
    toolY: 'GIANT',
    accent: '#22c55e',
  },
  {
    id: 'observatory',
    code: 'R-13',
    name: 'UPSIDE-DOWN OBSERVATORY',
    tagline: 'Flip your gravity to walk on the ceiling and flip your enemies with shooting stars',
    guardianName: 'WANDERING COMET',
    toolX: 'GRAVITY',
    toolY: 'STAR',
    accent: '#818cf8',
  },
  {
    id: 'workshop',
    code: 'R-14',
    name: 'PAPER WORKSHOP',
    tagline: 'Cut sheets of paper with your scissors and glue them into walls, bridges and steps',
    guardianName: 'MONARCH CRANE',
    toolX: 'SCISSORS',
    toolY: 'GLUE',
    accent: '#f472b6',
  },
  {
    id: 'dunes',
    code: 'R-15',
    name: 'HOURGLASS DUNES',
    tagline: 'Dig loose sand with your shovel and pour it to build ramps, fill quicksand and bury bugs',
    guardianName: 'HOURGLASS SCORPION',
    toolX: 'SHOVEL',
    toolY: 'POUR',
    accent: '#f59e0b',
  },
  {
    id: 'dreams',
    code: 'R-16',
    name: 'VALLEY OF DREAMS',
    tagline: 'Sing lullabies to put bugs to sleep as clouds, wake them up to fly off and bounce on pillows',
    guardianName: 'THE INSOMNIAC',
    toolX: 'LULLABY',
    toolY: 'ALARM',
    accent: '#a78bfa',
  },
  {
    id: 'fireworks',
    code: 'R-17',
    name: 'FIREWORKS FAIR',
    tagline: 'Light fuses with your spark: fire runs, powder blows up and mortars launch you into the sky',
    guardianName: 'POWDER PHOENIX',
    toolX: 'SPARK',
    toolY: 'ROCKET',
    accent: '#fb923c',
  },
  {
    id: 'railway',
    code: 'R-18',
    name: 'EXPRESS RAILS',
    tagline: 'Hop on the mine cart and race along the rails: lay track over ravines and jump from switch to switch',
    guardianName: 'IRON EXPRESS',
    toolX: 'RAIL',
    toolY: 'CART',
    accent: '#38bdf8',
  },
  {
    id: 'tides',
    code: 'R-19',
    name: 'TIDE HARBOR',
    tagline: 'Blow the moon shell to raise and lower the tide: ride rafts up, walk the dry sea floor and swim through giant clams',
    guardianName: 'BELLSHELL KING',
    toolX: 'HIGH TIDE',
    toolY: 'LOW TIDE',
    accent: '#2dd4bf',
  },
  {
    id: 'seasons',
    code: 'R-20',
    name: 'SEASON GROVE',
    tagline: 'Turn the year at will: climb spring flowers, walk on summer treetops, bounce on autumn leaves and skate on winter ice',
    guardianName: 'ELDER STAG',
    toolX: 'NEXT SEASON',
    toolY: 'LAST SEASON',
    accent: '#f59e0b',
  },
  {
    id: 'globe',
    code: 'R-21',
    name: 'SNOW GLOBE VILLAGE',
    tagline: 'Tilt the whole snow globe: gift boxes slide downhill to fill pits, free doorways, weigh down scales and squash critters',
    guardianName: 'GINGERBREAD GOLEM',
    toolX: 'TILT LEFT',
    toolY: 'TILT RIGHT',
    accent: '#f472b6',
  },
  {
    id: 'bamboo',
    code: 'R-22',
    name: 'BAMBOO PEAKS',
    tagline: 'Water the bamboo to ride it up the misty terraces, and fell it with your sickle to bridge every chasm',
    guardianName: 'JADE MANTIS',
    toolX: 'WATER',
    toolY: 'SICKLE',
    accent: '#22c55e',
  },
  {
    id: 'manor',
    code: 'R-23',
    name: 'HAUNTED MANOR',
    tagline: 'Slip out of your body to drift through haunted walls, and possess suits of armor and bats to get past what no ghost can',
    guardianName: 'PHANTOM DUKE',
    toolX: 'GHOST',
    toolY: 'POSSESS',
    accent: '#a78bfa',
  },
  {
    id: 'temple',
    code: 'R-24',
    name: 'TEMPLE OF AGES',
    tagline: 'Rewind time to raise fallen stairs and mend rotten bridges, and age it to crumble walls and grow saplings into ancient trees',
    guardianName: 'EON SPHINX',
    toolX: 'REWIND',
    toolY: 'AGE',
    accent: '#fbbf24',
  },
  {
    id: 'reverie',
    code: 'R-25',
    name: 'PASTEL REVERIE',
    tagline: 'Blink between the dream and the waking world to climb stairs to nowhere, and plant a memory door to step back to it from anywhere',
    guardianName: 'THE DREAMING SET',
    toolX: 'BLINK',
    toolY: 'DOOR',
    accent: '#f9a8d4',
  },
  {
    id: 'halls',
    code: 'R-26',
    name: 'HUMMING HALLS',
    tagline: 'Switch the lights off to wake what sleeps in the light, and chalk doors onto the seams of an office that never ends',
    guardianName: 'OLD FLICKER',
    toolX: 'SWITCH',
    toolY: 'CHALK',
    accent: '#fde047',
  },
  {
    id: 'cartridge',
    code: 'R-27',
    name: 'CORRUPTED CARTRIDGE',
    tagline: 'Copy the data blocks of a broken game cartridge and paste them anywhere: bridge the static, bounce up the stairs and drop heavy bytes',
    guardianName: 'THE FRAGMENTED SPRITE',
    toolX: 'PASTE',
    toolY: 'COPY',
    accent: '#e879f9',
  },
  {
    id: 'plaza',
    code: 'R-28',
    name: 'DUSK PLAZA',
    tagline: 'An empty mall at sunset: flip every escalator and walkway at once and push your shopping cart onto the plates that raise the shutters',
    guardianName: 'THE MARBLE BUST',
    toolX: 'FLIP',
    toolY: 'CART',
    accent: '#f472b6',
  },
  {
    id: 'fair',
    code: 'R-29',
    name: 'BOUNCE FAIR',
    tagline: 'A funfair of inflatables at nightfall: pump air into blocks, domes, tubes and balloons, or let it out, to bounce, float and squeeze your way through',
    guardianName: 'GRAND PUFF, THE BOUNCE DRAGON',
    toolX: 'PUMP',
    toolY: 'VALVE',
    accent: '#facc15',
  },
  {
    id: 'flipper',
    code: 'R-30',
    name: 'FLIPPER HEIGHTS',
    tagline: 'A towering neon pinball cabinet at night: swing the flippers to be launched up its playfields, light the lanes, knock down the targets and flip steel balls at the Jackpot Warden',
    guardianName: 'THE JACKPOT WARDEN',
    toolX: 'LEFT FLIP',
    toolY: 'RIGHT FLIP',
    accent: '#22d3ee',
  },
  {
    id: 'highlands',
    code: 'R-31',
    name: 'WINDMILL HIGHLANDS',
    tagline: 'Turn the wind to lower the sail-bridges of the windmills, and open your pinwheel glider to ride it over the hills and up the warm air of the vents',
    guardianName: 'TEMPEST KITE',
    toolX: 'GLIDER',
    toolY: 'WIND',
    accent: '#7dd3fc',
  },
  {
    id: 'theater',
    code: 'R-32',
    name: 'SHADOW PLAYHOUSE',
    tagline: 'Light the lamps in the wings and the scenery casts solid shadows: stand on them, slip through darkened paper screens and climb the rigging',
    guardianName: 'GRAND MARIONETTE',
    toolX: 'LEFT LAMP',
    toolY: 'RIGHT LAMP',
    accent: '#a78bfa',
  },
  {
    id: 'foundry',
    code: 'R-33',
    name: 'GEARWORK FOUNDRY',
    tagline: 'Every gear turns at once: swing the iron arms into bridges, steps and gates, and stand in an arm\'s way to hold its gear while the others turn',
    guardianName: 'BRASS COLOSSUS',
    toolX: 'TURN LEFT',
    toolY: 'TURN RIGHT',
    accent: '#d4a017',
  },
  {
    id: 'savanna',
    code: 'R-34',
    name: 'BOOMERANG SAVANNA',
    tagline: 'Throw the boomerang forward or straight up: it lights sun totems, cuts the ropes of drawbridges and brings orbs back to your hand',
    guardianName: 'THUNDER RHINO',
    toolX: 'THROW',
    toolY: 'THROW UP',
    accent: '#f59e0b',
  },
  {
    id: 'apiary',
    code: 'R-35',
    name: 'HONEYCOMB APIARY',
    tagline: 'Coat smooth beeswax walls with honey to climb, fill hive dishes to unseal wax gates, and puff warm smoke to calm buzzing bee curtains',
    guardianName: 'ROYAL HORNET',
    toolX: 'HONEY',
    toolY: 'SMOKER',
    accent: '#f59e0b',
  },
  {
    id: 'caldera',
    code: 'R-36',
    name: 'CORAL CALDERA',
    tagline: 'Blast forward or up with a Thermal Jet to shatter brittle coral and spin shell turbines, and toggle geothermal pressure to ride rising geysers',
    guardianName: 'STEAM NAUTILUS',
    toolX: 'JET',
    toolY: 'GEYSERS',
    accent: '#06b6d4',
  },
  {
    id: 'citadel',
    code: 'R-37',
    name: 'PRISM CITADEL',
    tagline: 'Shift your Chromatic Lens between Ruby, Emerald and Sapphire stained glass and fire matching Prism Rays to unlock crystal gates',
    guardianName: 'PRISM GARGOYLE',
    toolX: 'LENS',
    toolY: 'PRISM RAY',
    accent: '#e11d48',
  },
  {
    id: 'alchemy',
    code: 'R-38',
    name: "ALCHEMIST'S CELLAR",
    tagline: 'Toss arcing Transmute Flasks to crystallize acid pools into solid salt and light bronze cauldrons, and sip a Fizz Boost to soar in mid-air',
    guardianName: 'GRAND ALEMBIC',
    toolX: 'FLASK',
    toolY: 'FIZZ',
    accent: '#10b981',
  },
  {
    id: 'yarn',
    code: 'R-39',
    name: 'YARNWICK',
    tagline: 'Knit bridges of wool over the dye pools, throw scarves up to the pegs to climb them, and pull threads until walls and kings come undone',
    guardianName: 'KING TANGLE',
    toolX: 'KNIT',
    toolY: 'THREAD',
    accent: '#e5484d',
  },
  {
    id: 'post',
    code: 'R-40',
    name: 'POSTMARK STATION',
    tagline: 'Stamp a parcel or a critter from afar and trade places with it: over the glue, through the mail slots and up five floors of lost letters',
    guardianName: 'GRAND FRANKER',
    toolX: 'STAMP',
    toolY: 'SWAP',
    accent: '#4f7fe0',
  },
  {
    id: 'fossil',
    code: 'R-41',
    name: 'FOSSIL HOLLOW',
    tagline: 'Ride Nub, a little horned dinosaur that wades through tar, smashes boulders and leaps sky-high, and go on foot where it does not fit',
    guardianName: 'OLD BONEHORN',
    toolX: 'PEBBLE',
    toolY: 'NUB',
    accent: '#9a5bc4',
  },
];

export const REALM_COUNT = REALM_METAS.length;

export interface RealmRecord {
  cleared: boolean;
  bestScore: number;
  bestTimeFrames: number | null;
  bestExploredPct: number;
  bestRelics: number;
  bestSecrets: number;
  /** Mejor medalla del reino: 0 ninguna, 1 bronce, 2 plata, 3 oro */
  medal: number;
  /** 3.16: trofeo de furia (ganaste la revancha del guardián) */
  fury?: boolean;
}

export interface PlayerStats {
  chests: number;
  blocks: number;
  buys: number;
  quests: number;
  bosses: number;
  rings: number;
  fish: number;
  goldenFish: number;
  stars: number;
  hooks: number;
  freezes: number;
  echoOpens: number;
  pianoNotes: number;
  frozen: number;
  eruptions: number;
  starKills: number;
  goldenKills: number;
  brawls: number;
  drills: number;
  /** 3.11: vetas y vetas de gemas rotas (opcionales en partidas viejas) */
  veins: number;
  gems: number;
  /** 3.12: espejos cruzados y rayos reflejados en R-9 */
  warps: number;
  reflects: number;
  /** 3.13: enemigos atrapados en pompas y viajes en pompa en R-10 */
  traps: number;
  rides: number;
  /** 3.14: faroles lanzados y sombríos derrotados en R-11 */
  faroles: number;
  shades: number;
  /** 3.15: galletas rotas y cosas aplastadas siendo gigante en R-12 */
  cookies: number;
  crushes: number;
  /** 3.17: enemigos volteados y rocas de meteorito rotas en R-13 */
  flipped: number;
  meteors: number;
  /** 3.18: hojas recortadas y origamis recortados en R-14 */
  papers: number;
  origami: number;
  /** 3.20: arena cavada y bichos enterrados en R-15 */
  sandDug: number;
  buried: number;
  /** 3.21: bichos dormidos y despegues en R-16 */
  sleeps: number;
  launches: number;
  /** 3.22: cajas de pólvora reventadas y vuelos en mortero en R-17 */
  powder: number;
  cannonLaunches: number;
  /** 3.23: carbón roto con la vagoneta y saltos de aguja en R-18 */
  coal: number;
  switches: number;
  /** 3.26: cambios de marea y filas subidas en balsa en R-19 */
  tides: number;
  rafts: number;
  /** 3.27: cambios de estación y rebotes en hojas en R-20 */
  seasons: number;
  leaves: number;
  /** 3.28: tilts of the globe and cells slid by gifts in R-21 */
  tilts: number;
  gifts: number;
  /** 3.29: waterings and stalks felled in R-22 */
  waters: number;
  cuts: number;
  /** 3.30: times you turned into a ghost and critters possessed in R-23 */
  ghosts: number;
  possessions: number;
  /** 3.31: things rewound and aged in R-24 */
  rewinds: number;
  ages: number;
  /** 3.34: blinks and trips through the memory door in R-25 */
  blinks: number;
  doorTrips: number;
  /** 3.35: light switches flipped and chalk strokes in R-26 */
  lightFlips: number;
  chalkStrokes: number;
  /** 3.36: blocks pasted and critters crushed by heavy bytes in R-27 */
  pastes: number;
  byteCrushes: number;
  /** 3.37: escalator flips and critters bowled over by your cart in R-28 */
  escFlips: number;
  cartKnocks: number;
  /** 3.38: pumps and Balloon Hounds popped in R-29 */
  fairPumps: number;
  houndPops: number;
  /** 3.39: flipper swings and bumper pops in R-30 */
  flips: number;
  bumperPops: number;
  /** 3.40: times you turned the wind and updrafts ridden in R-31 */
  winds: number;
  updrafts: number;
  /** 3.41: wonders seen, shower orbs caught and Wishing Stars caught */
  wonders: number;
  showerOrbs: number;
  wishStars: number;
  /** 3.42: lamps switched in R-32 */
  lamps: number;
  /** 3.43: gear turns and jams in R-33 */
  gearTurns: number;
  gearJams: number;
  /** 3.44: boomerang throws and orbs it fetched in R-34 */
  throws: number;
  fetched: number;
  /** 3.45: honey globs shot and smoker puffs in R-35 */
  honeyShots: number;
  smokePuffs: number;
  /** 3.46: thermal jets and brittle coral shattered in R-36 */
  thermalJets: number;
  coralsBroken: number;
  /** 3.47: lens shifts and prisms lit in R-37 */
  lensShifts: number;
  prismsLit: number;
  /** 3.48: acid pools crystallized and fizz boosts in R-38 */
  acidCured: number;
  fizzBoosts: number;
  /** 3.53: stitches knitted in R-39, places traded and scales tipped in R-40,
   * leaps off Nub and boulders smashed in R-41 */
  stitches: number;
  swaps: number;
  scalesTipped: number;
  nubLeaps: number;
  bouldersSmashed: number;
}

/** 3.19: ficha del Bestiario (la especie está descubierta si tiene ficha) */
export interface BestiaryEntry {
  kills: number;
  golden: number;
}

export interface SaveProgress {
  highScore: number;
  totalOrbs: number;
  lastRealmIndex: number;
  realms: Record<number, RealmRecord>;
  achievements: string[];
  stats: PlayerStats;
  /** 3.19: especies vistas y derrotadas (opcional en partidas viejas) */
  bestiary?: Record<string, BestiaryEntry>;
  /** 3.32: what's in the houses, as the engine saves it (`homea=…`, `homeb=…`
   *  for Root Village, 3.33: `home2=…` to `home24=…` for the house of each
   *  other realm, and `homeown=…`, the furniture bought, shared by all).
   *  Optional: older progress has none and gets the starter rooms. Kept here,
   *  not only in the realms' saves, because clearing a realm deletes its save. */
  home?: string;
  /** 3.49: things shown only once. Optional: older progress has none.
   *  `ending`: the closing scene; `firstSteps`: the coaching of the first game
   *  (the step it is at, or `done` once finished or skipped). */
  seen?: { ending?: boolean; firstSteps?: number | 'done' };
}

export interface GameSettings {
  soundEnabled: boolean;
  musicEnabled: boolean;
  /** Volume in percent, one of `VOLUME_STEPS` (heard only while it's enabled) */
  soundVolume: number;
  musicVolume: number;
  hapticsEnabled: boolean;
  controlScale: number;
  /** The D-pad on the right and the action buttons on the left */
  leftHanded: boolean;
  /** Easier hits and no orbs lost: goes to the engine with every step (bit 512) */
  assistMode: boolean;
  showCompass: boolean;
  /** Vestuario: id del traje elegido (si está bloqueado se usa el clásico) */
  outfit: string;
  /** Language of the texts: `en` or `es`. Older settings don't have it and get English. */
  language: 'en' | 'es';
}
