// ============================================================================
// Worlds: the realms grouped in regions of the world map, in the order of the
// journey (the portal of each realm leads to the next number).
//
// To add a realm: add ONE line to the last world (or to a new one). Its look
// on the map is the two ground tiles of that line, its themed house
// (`d_house_a@<realm>`) and its guardian (`GUARDIANS` in `bestiary.ts`).
// `npm run verify` fails if a realm is in no world, in two, or out of order.
// ============================================================================

import { REALM_METAS, type RealmId, type SaveProgress } from './types';

export interface WorldRealm {
  id: RealmId;
  /** Tiles of its island on the map: the surface and what is under it */
  top: string;
  soil: string;
}

export interface WorldDef {
  id: string;
  name: string;
  line: string;
  color: string;
  /** Sky of its map, from top to bottom */
  sky: [string, string];
  /** Background layer behind its islands */
  back: string;
  /** Scenery of its island on the world map, from left to right */
  decor: string[];
  realms: WorldRealm[];
}

export const WORLDS: WorldDef[] = [
  {
    id: 'dawn',
    name: 'DAWN ROAD',
    line: 'Where the journey begins: roots, ink, iron, thunder and clockwork',
    color: '#84cc16',
    sky: ['#2563a8', '#8ec9f0'],
    back: 'bg_roots_mid',
    decor: ['d_birdhouse', 'd_big_tree', 'd_house_a', 'd_sign'],
    realms: [
      { id: 'roots', top: 't_grass_0', soil: 't_dirt_0' },
      { id: 'ink', top: 't_sand', soil: 't_ink_0' },
      { id: 'magnet', top: 't_metal', soil: 't_metal' },
      { id: 'storm', top: 't_cloud_sea_top_0', soil: 't_cloud_sea_0' },
      { id: 'clock', top: 't_brass_0', soil: 't_brick_0' },
    ],
  },
  {
    id: 'elements',
    name: 'WILD ELEMENTS',
    line: 'Music, ice, lava, mirrors and foam, each with a mind of its own',
    color: '#38bdf8',
    sky: ['#12315c', '#5fb0d8'],
    back: 'bg_ice_far',
    decor: ['d_snow_pine', 'd_igloo', 'd_harp'],
    realms: [
      { id: 'music', top: 't_piano_0', soil: 't_drum' },
      { id: 'ice', top: 't_snow', soil: 't_ice_0' },
      { id: 'volcano', top: 't_lava_top_0', soil: 't_volcrock_0' },
      { id: 'mirror', top: 't_mirror_0', soil: 't_marble_0' },
      { id: 'bubble', top: 't_soap_0', soil: 't_coral' },
    ],
  },
  {
    id: 'bedtime',
    name: 'BEDTIME LANDS',
    line: 'Lanterns, giants, stars, paper, sand and dreams, as in an old tale',
    color: '#a78bfa',
    sky: ['#14123a', '#5b4a9e'],
    back: 'bg_dreams_far',
    decor: ['d_owl_totem', 'd_bed', 'd_telescope', 'd_giant_flower'],
    realms: [
      { id: 'lantern', top: 't_grass_moss_0', soil: 't_root' },
      { id: 'garden', top: 't_grass_0', soil: 't_galleta' },
      { id: 'observatory', top: 't_rock_0', soil: 't_meteor' },
      { id: 'workshop', top: 't_paper_0', soil: 't_cardboard' },
      { id: 'dunes', top: 't_dune_top', soil: 't_sandstone' },
      { id: 'dreams', top: 't_pillow_top', soil: 't_pillow_0' },
    ],
  },
  {
    id: 'festival',
    name: 'FESTIVAL LINE',
    line: 'Fireworks, rails, tides, seasons and presents: a party every day',
    color: '#fb7185',
    sky: ['#2a1240', '#c0567e'],
    back: 'bg_railway_hills',
    decor: ['d_rocket_rack', 'd_tent', 'd_signal_post', 'd_gift_stack'],
    realms: [
      { id: 'fireworks', top: 't_tent_0', soil: 't_powder' },
      { id: 'railway', top: 't_rail_bed', soil: 't_coal' },
      { id: 'tides', top: 't_sand', soil: 't_hull' },
      { id: 'seasons', top: 't_grass_autumn_0', soil: 't_leaf_pile' },
      { id: 'globe', top: 't_ginger', soil: 't_ginger_in' },
    ],
  },
  {
    id: 'mists',
    name: 'ELDER MISTS',
    line: 'Bamboo peaks, a haunted manor and a temple older than time',
    color: '#2dd4bf',
    sky: ['#0f2f33', '#6fae9f'],
    back: 'bg_bamboo_far',
    decor: ['d_stone_lantern', 'd_pagoda', 'd_gravestone'],
    realms: [
      { id: 'bamboo', top: 't_grass_moss_0', soil: 't_stone_0' },
      { id: 'manor', top: 't_manor_floor', soil: 't_manor_brick_0' },
      { id: 'temple', top: 't_temple_floor', soil: 't_temple_block_0' },
    ],
  },
  {
    id: 'between',
    name: 'THE IN-BETWEEN',
    line: 'Places you half remember: a dream, an office, a broken game, a mall',
    color: '#e879f9',
    sky: ['#3b1a5c', '#f0a8d0'],
    back: 'bg_reverie_far',
    decor: ['d_lone_door', 'd_swing_set', 'd_debug_terminal', 'd_potted_palm'],
    realms: [
      { id: 'reverie', top: 't_checker_top', soil: 't_checker' },
      { id: 'halls', top: 't_carpet_top_0', soil: 't_hallwall' },
      { id: 'cartridge', top: 't_glitch_top_0', soil: 't_glitch_0' },
      { id: 'plaza', top: 't_plaza_floor_top_0', soil: 't_plaza_floor_0' },
    ],
  },
  {
    id: 'whirling',
    name: 'WHIRLING HEIGHTS',
    line: 'Balloons, flippers, windmills, lamps and gears that never sit still',
    color: '#22d3ee',
    sky: ['#101a4a', '#4a8fd0'],
    back: 'bg_highlands_far',
    decor: ['d_candy_tent', 'd_ferris_wheel', 'd_windmill'],
    realms: [
      { id: 'fair', top: 't_fair_floor_top_0', soil: 't_fair_floor_0' },
      { id: 'flipper', top: 't_flip_floor_top_0', soil: 't_flip_floor_0' },
      { id: 'highlands', top: 't_grass_meadow_0', soil: 't_dirt_0' },
      { id: 'theater', top: 't_stage_floor_0', soil: 't_stage_wall' },
      { id: 'foundry', top: 't_foundry_floor_0', soil: 't_foundry_wall' },
    ],
  },
  {
    id: 'frontier',
    name: 'FAR FRONTIER',
    line: 'Savanna, honey, coral, crystal and potions at the edge of the map',
    color: '#f59e0b',
    sky: ['#4a1d3a', '#f0a050'],
    back: 'bg_savanna_far',
    decor: ['d_giant_hive', 'd_acacia', 'd_termite_mound', 'd_sea_fan'],
    realms: [
      { id: 'savanna', top: 't_savanna_grass_0', soil: 't_savanna_dirt' },
      { id: 'apiary', top: 't_comb_floor_0', soil: 't_wax_wall' },
      { id: 'caldera', top: 't_reef_sand_0', soil: 't_coral_rock' },
      { id: 'citadel', top: 't_citadel_stone_0', soil: 't_citadel_stone_0' },
      { id: 'alchemy', top: 't_cellar_floor_0', soil: 't_cellar_stone' },
    ],
  },
  {
    id: 'beyond',
    name: 'BEYOND THE MAP',
    line: 'Wool, lost letters and a little dinosaur, where the map had run out of paper',
    color: '#c084fc',
    sky: ['#3a2a78', '#f0a8b8'],
    back: 'bg_yarn_far',
    decor: ['d_spool_tower', 'd_mail_post', 'd_parcel_pile', 'd_fern_tree'],
    realms: [
      { id: 'yarn', top: 't_yarn_top_0', soil: 't_yarn_wall_0' },
      { id: 'post', top: 't_post_top_0', soil: 't_post_wall_0' },
      { id: 'fossil', top: 't_fossil_top_0', soil: 't_fossil_wall_0' },
    ],
  },
];

/** Realm indexes (0 = R-1) of a world */
export function worldRealms(world: WorldDef): number[] {
  return world.realms.map((r) => REALM_METAS.findIndex((m) => m.id === r.id));
}

/** Index in `WORLDS` of the world of a realm (the first one if it has none) */
export function worldOf(realmIndex: number): number {
  const id = REALM_METAS[realmIndex]?.id;
  return Math.max(0, WORLDS.findIndex((w) => w.realms.some((r) => r.id === id)));
}

export interface WorldProgress {
  beaten: number;
  total: number;
  /** Realms with a gold, silver and bronze medal */
  gold: number;
  silver: number;
  bronze: number;
}

export function worldProgress(world: WorldDef, progress: SaveProgress): WorldProgress {
  const out: WorldProgress = { beaten: 0, total: world.realms.length, gold: 0, silver: 0, bronze: 0 };
  for (const i of worldRealms(world)) {
    const r = progress.realms[i];
    if (r?.cleared) out.beaten++;
    if (r?.medal === 3) out.gold++;
    else if (r?.medal === 2) out.silver++;
    else if (r?.medal === 1) out.bronze++;
  }
  return out;
}
