// Captura fotogramas reales del juego (motor Rust JS + renderer Skia) a PNG.
// Uso: npm run preview:frames  -> preview/frame_*.png
import { writeFileSync } from 'node:fs';
import { jsEngine } from '../../src/engine/jsEngine';
import * as Engine from '../../src/engine/generated/reinosEngine';
import { createRealmSession, stepRealmSession, teleportRealmSession } from '../../src/game/realmBridge';
import { drawRealm, drawToast, type Toast } from '../../src/game/render/renderer';
let toastFor: Toast | null = null;
import { REALM_METAS, type InputState, type RealmView } from '../../src/game/types';
import { BEASTS, GUARDIANS, beastInfo, beastSprite } from '../../src/game/bestiary';
import { getRenderAssets, outfitImage, setPlayerOutfit } from '../../src/game/render/assets';
import { OUTFITS, outfitById } from '../../src/game/outfits';
import { Skia } from '@shopify/react-native-skia';
import { isLang, setLang } from '../../src/i18n';

const VW = 780;
const VH = 360;
const fontData = (globalThis as { __FONT__?: Uint8Array }).__FONT__;

function blank(p: Partial<InputState> = {}): InputState {
  return { left: false, right: false, up: false, down: false, jump: false, run: false, fire: false, spin: false, build: false, smash: false, ...p };
}

function shot(name: string, w: RealmView, scale = 1.5): void {
  const surface = Skia.Surface.MakeOffscreen(Math.round(VW * scale), Math.round(VH * scale))!;
  const canvas = surface.getCanvas();
  canvas.scale(scale, scale);
  const tf = fontData ? Skia.Typeface.MakeFreeTypeFaceFromData(Skia.Data.fromBytes(fontData)) : null;
  const font = tf ? Skia.Font(tf, 16) : null;
  drawRealm(canvas, w, VW, VH, font, { hud: true, showCompass: true });
  if (toastFor) drawToast(canvas, font, VW, toastFor);
  surface.flush();
  const img = surface.makeImageSnapshot();
  writeFileSync(`preview/${name}.png`, Buffer.from(img.encodeToBytes()));
  console.log('preview/' + name + '.png');
}

type Step = [Partial<InputState>, number];
const buildRight: Step[] = [];
for (let k = 0; k < 6; k++) buildRight.push([{ build: true }, 1], [{}, 1], [{ build: true }, 1], [{}, 1], [{ right: true }, 20]);
const pillar: Step[] = [];
for (let k = 0; k < 4; k++) pillar.push([{ jump: true }, 6], [{ build: true }, 1], [{}, 14]);

const plan: Array<{
  /** 3.40 (R-31): the wind after placing the player (pe_debug 26: 0 west, 1 calm, 2 east) */
  wind?: number;
  /** 3.41: a wonder to start after placing the player (pe_debug 27) and the frames to wait */
  wonder?: number;
  /** 3.42 (R-32): the lamp after placing the player (pe_debug 28: 0 left, 1 house lights, 2 right) */
  lamp?: number;
  /** 3.43 (R-33): the gears after placing the player (pe_debug 29) */
  gears?: number;
  /** 3.44 (R-34): throw the boomerang after placing the player (pe_debug 30: 0 forward, 1 up) */
  throwB?: number;
  realm: number;
  name: string;
  shrine?: number;
  frames: number;
  input?: Partial<InputState>;
  night?: boolean;
  boss?: boolean;
  diamond?: boolean;
  vine?: boolean;
  /** 3.11: mejoras del taladro (bits de pe_debug 9) */
  sense?: number;
  walk?: number;
  pos?: [number, number];
  actions?: Step[];
  intro?: boolean;
  companion?: boolean;
  toast?: boolean;
  fish?: boolean;
  hook?: boolean;
  /** 3.15 (R-12): encogerse o crecer antes de colocarse */
  tiny?: boolean;
  giant?: boolean;
  /** 3.15: avanza hasta que se cumpla (máx. 900 fotogramas) antes de los `frames` */
  until?: (w: RealmView) => boolean;
  /** 3.16: vence al guardián (pe_debug 10) y se para junto al gong de la revancha */
  gong?: boolean;
  /** 3.19: se para a unas casillas de un enemigo de esta especie y muestra su aviso del Bestiario */
  beast?: string;
  /** Vestuario: traje puesto (y, con outfitToast, el aviso de traje nuevo) */
  outfit?: string;
  outfitToast?: boolean;
  /** 3.18 (R-14): hojas de papel que llevas (pe_debug 11) */
  paper?: number;
  /** R-15: puñados de arena que llevas (pe_debug 12), antes de las acciones */
  sand?: number;
  /** 3.26 (R-19): nivel de la marea al instante (pe_debug 13), antes de colocarse */
  tide?: number;
  /** 3.27 (R-20): estación al instante (pe_debug 14), antes de colocarse */
  season?: number;
  /** 3.28 (R-21): tilt of the globe (pe_debug 15: 0 left, 1 level, 2 right), after placing the player */
  tilt?: number;
  /** 3.29 (R-22): columns whose bamboo grows to full height (pe_debug 16), after placing the player */
  grow?: number[];
  /** 3.29 (R-22): while `until` runs, grows the shoot in one of these columns when the Mantis walks over it */
  growUnder?: number[];
  /** 3.30 (R-23): your form before placing the player (pe_debug 17: 0 body, 1 ghost) */
  form?: number;
  /** 3.30 (R-23): after placing the player, possess the nearest armor or bat (pe_debug 17, 2) */
  possess?: boolean;
  /** 3.30 (R-23): during `until` the ghost follows the Duke; afterwards it steps aside and turns back */
  chaseDuke?: boolean;
  /** 3.31 (R-24): cells to rewind (0) or age (1) with the hourglass before placing the player (pe_debug 18) */
  cells?: Array<[number, number, number]>;
  /** 3.31 (R-24): during `until`, rot the plank bridge while the Sphinx prowls over it */
  rotUnder?: boolean;
  /** 3.34 (R-25): close (1) or open (0) your eyes at once (pe_debug 20), before placing the player */
  eyes?: number;
  /** 3.35 (R-26): switch the lights off (1) or on (0) at once (pe_debug 21), after placing the player */
  lights?: number;
  /** 3.36 (R-27): what to put on the clipboard (pe_debug 22: 1 brick, 2 bounce, 3 heavy), after placing the player */
  clip?: number;
  /** 3.37 (R-28): the escalators and walkways (pe_debug 23: 0 their own way, 1 flipped), after placing the player */
  esc?: number;
  /** 3.38 (R-29): inflatables to set (pe_debug 24: [col, row, stage 0 flat, 1 puffy, 2 taut]), after placing the player */
  inflate?: Array<[number, number, number]>;
  /** 3.39 (R-30): swing the flippers (pe_debug 25: 1 left, 2 right, 3 both) just before the last `frames` */
  swing?: number;
  /** 3.32: furniture to place (pe_debug 19: [slot, id]; slot 7 wallpaper, 8 floor), then walk into `house` and stand at spot `at` (cells from the left wall) */
  home?: { house: number; place: Array<[number, number]>; at: number; night?: boolean };
  /** 3.18: entrada para cada fotograma de `until` */
  auto?: (w: RealmView) => Partial<InputState>;
}> = [
  // 3.51: the Block Magnet of R-1
  { realm: 0, name: 'frame_smash_start', frames: 1, pos: [84, 38], actions: [[{ smash: true }, 3], [{}, 70]] },
  { realm: 0, name: 'frame_smash_held', frames: 1, pos: [84, 38], actions: [[{ smash: true }, 150]] },
  { realm: 0, name: 'frame_smash_streak', frames: 1, pos: [84, 38], actions: [[{ smash: true }, 3], [{}, 1500]] },
  // 3.50: the first five realms
  { realm: 0, name: 'frame_early_tree', frames: 200, pos: [128, 37] },
  { realm: 0, name: 'frame_early_branch', frames: 30, pos: [120, 30] },
  { realm: 0, name: 'frame_early_tunnel', frames: 30, pos: [117, 56] },
  { realm: 0, name: 'frame_early_mole_under', frames: 1, boss: true, until: (w) => w.guardian?.state === 4 && w.guardian.stun <= 0 },
  { realm: 0, name: 'frame_early_mole_stuck', frames: 8, boss: true, until: (w) => w.guardian?.state === 7 },
  { realm: 1, name: 'frame_early_boats', frames: 60, pos: [59, 87] },
  { realm: 1, name: 'frame_early_bottle', frames: 30, pos: [119, 74] },
  { realm: 1, name: 'frame_early_kraken', frames: 60, boss: true, until: (w) => w.guardian?.state === 2 },
  { realm: 2, name: 'frame_early_trolley', frames: 60, pos: [54, 41] },
  { realm: 2, name: 'frame_early_submarine', frames: 30, pos: [186, 82] },
  { realm: 2, name: 'frame_early_leviathan', frames: 70, boss: true, until: (w) => w.guardian?.state === 2 },
  { realm: 3, name: 'frame_early_highroad', frames: 60, pos: [84, 49] },
  { realm: 3, name: 'frame_early_hollow', frames: 60, pos: [154, 88] },
  { realm: 3, name: 'frame_early_broken', frames: 60, pos: [221, 69] },
  { realm: 4, name: 'frame_early_dial', frames: 60, pos: [147, 66] },
  { realm: 4, name: 'frame_early_roofs', frames: 60, pos: [200, 50] },
  { realm: 4, name: 'frame_early_mainspring', frames: 40, pos: [139, 96] },
  { realm: 4, name: 'frame_early_clockmaker', frames: 20, boss: true, until: (w) => w.guardian?.state === 2 },
  {
    realm: 0,
    name: 'frame_home_cozy',
    frames: 40,
    home: { house: 0, at: 13, place: [[0, 1], [1, 2], [2, 3], [3, 7], [4, 13], [5, 14], [6, 16], [7, 1], [8, 0]] },
  },
  {
    realm: 0,
    name: 'frame_home_cottage',
    frames: 40,
    home: { house: 1, at: 18, place: [[0, 6], [1, 8], [2, 11], [3, 12], [4, 15], [5, 13], [6, 14], [7, 4], [8, 1]] },
  },
  { realm: 0, name: 'frame_outfit_minero', frames: 30, outfit: 'minero', outfitToast: true, walk: 150, input: { right: true } },
  { realm: 6, name: 'frame_outfit_glaciar', frames: 30, outfit: 'glaciar', walk: 50, input: { right: true, run: true } },
  { realm: 7, name: 'frame_outfit_magma', frames: 30, outfit: 'magma', walk: 40, input: { right: true } },
  { realm: 12, name: 'frame_outfit_astronomo', frames: 30, outfit: 'astronomo', walk: 30, input: { right: true } },
  { realm: 0, name: 'frame_bestiary_mole', frames: 50, beast: 'mole' },
  { realm: 6, name: 'frame_bestiary_penguin', frames: 50, beast: 'penguin' },
  { realm: 7, name: 'frame_rematch_gong', frames: 30, gong: true },
  { realm: 7, name: 'frame_rematch_fury', frames: 1, gong: true, actions: [[{ up: true }, 1], [{}, 50]] },
  { realm: 0, name: 'frame_rematch_fury_roots', frames: 1, gong: true, actions: [[{ up: true }, 1], [{}, 150]] },
  { realm: 6, name: 'frame_rematch_fury_ice', frames: 1, gong: true, actions: [[{ up: true }, 1], [{}, 50]] },
  { realm: 11, name: 'frame_rematch_fury_garden', frames: 1, gong: true, actions: [[{ up: true }, 1], [{}, 150]] },
  { realm: 6, name: 'frame_ice_village', frames: 60, input: { right: true } },
  { realm: 6, name: 'frame_ice_lake', frames: 6, pos: [73, 79], actions: [[{ right: true }, 1], [{ fire: true }, 1], [{}, 40], [{ fire: true, up: true }, 1], [{}, 30]] },
  { realm: 6, name: 'frame_ice_cave', shrine: 3, frames: 40, input: { right: true } },
  { realm: 6, name: 'frame_ice_flame', frames: 2, pos: [53, 79], actions: [[{ right: true }, 1], [{}, 30], [{ spin: true }, 1], [{}, 3]] },
  { realm: 6, name: 'frame_ice_slide', shrine: 4, frames: 26, input: { right: true } },
  { realm: 6, name: 'frame_ice_peaks', shrine: 5, frames: 40 },
  { realm: 6, name: 'frame_ice_boss', frames: 150, boss: true },
  { realm: 7, name: 'frame_volcano_village', frames: 60, input: { right: true } },
  { realm: 7, name: 'frame_volcano_bridge', frames: 30, pos: [71, 80] },
  { realm: 7, name: 'frame_volcano_eruption', frames: 1, pos: [100, 80], actions: [[{}, 20], [{ spin: true }, 1], [{}, 6]] },
  { realm: 7, name: 'frame_volcano_magma', frames: 1, pos: [108, 80], actions: [[{ right: true }, 1], [{}, 20], [{ fire: true }, 1], [{}, 3]] },
  { realm: 7, name: 'frame_volcano_gallery', shrine: 3, frames: 40, input: { right: true } },
  { realm: 7, name: 'frame_volcano_crater', shrine: 4, frames: 40 },
  { realm: 7, name: 'frame_volcano_peak', shrine: 5, frames: 40 },
  { realm: 7, name: 'frame_volcano_salamander', frames: 165, pos: [283, 80] },
  { realm: 7, name: 'frame_volcano_boss', frames: 150, boss: true },
  { realm: 7, name: 'frame_volcano_boss_ground', frames: 95, boss: true },
  { realm: 8, name: 'frame_mirror_plaza', frames: 60, input: { right: true } },
  { realm: 8, name: 'frame_mirror_portals', frames: 1, pos: [42, 80], actions: [[{ up: true, right: true }, 1], [{ up: true, right: true, fire: true }, 1], [{}, 12], [{ left: true, spin: true }, 1], [{}, 8], [{ up: true, right: true }, 2]] },
  { realm: 8, name: 'frame_mirror_warp', frames: 1, pos: [42, 80], actions: [[{ up: true, right: true }, 1], [{ up: true, right: true, fire: true }, 1], [{}, 12], [{ left: true, spin: true }, 1], [{}, 8], [{ left: true }, 26], [{}, 8]] },
  { realm: 8, name: 'frame_mirror_lake', shrine: 2, frames: 40 },
  { realm: 8, name: 'frame_mirror_chasm', shrine: 3, frames: 40 },
  { realm: 8, name: 'frame_mirror_tower', shrine: 4, frames: 40 },
  { realm: 8, name: 'frame_mirror_gallery', frames: 30, pos: [266, 95] },
  { realm: 8, name: 'frame_mirror_prism', frames: 160, pos: [166, 80] },
  { realm: 8, name: 'frame_mirror_boss', frames: 380, boss: true, pos: [330, 80] },
  { realm: 9, name: 'frame_bubble_village', frames: 60, input: { right: true } },
  { realm: 9, name: 'frame_bubble_vent', frames: 1, pos: [46, 80], actions: [[{}, 175]] },
  { realm: 9, name: 'frame_bubble_trap', frames: 1, pos: [150, 80], actions: [[{ right: true }, 1], [{}, 6], [{ fire: true }, 1], [{}, 26]] },
  { realm: 9, name: 'frame_bubble_float', frames: 1, pos: [226, 80], actions: [[{}, 10], [{ jump: true }, 8], [{}, 4], [{ spin: true }, 1], [{ right: true }, 24]] },
  { realm: 9, name: 'frame_bubble_lagoon', shrine: 2, frames: 40 },
  { realm: 9, name: 'frame_bubble_canyon', shrine: 3, frames: 40 },
  { realm: 9, name: 'frame_bubble_tower', frames: 1, pos: [178, 80], actions: [[{}, 200]] },
  { realm: 9, name: 'frame_bubble_factory', frames: 60, pos: [262, 95] },
  { realm: 9, name: 'frame_bubble_boss', frames: 300, boss: true, pos: [318, 80] },
  { realm: 9, name: 'frame_bubble_dive', frames: 575, boss: true, pos: [318, 80] },
  { realm: 10, name: 'frame_lantern_village', frames: 60, input: { right: true } },
  { realm: 10, name: 'frame_lantern_bridge', frames: 1, pos: [47, 80], actions: [[{ right: true }, 1], [{}, 10], [{ fire: true }, 1], [{}, 40], [{ right: true }, 20], [{}, 4], [{ fire: true }, 1], [{}, 40], [{ right: true }, 14], [{}, 6]] },
  { realm: 10, name: 'frame_lantern_tree', frames: 1, pos: [87, 80], actions: [[{ right: true }, 1], [{}, 60], [{ fire: true }, 1], [{}, 50], [{ right: true }, 22]] },
  { realm: 10, name: 'frame_lantern_flash', frames: 1, pos: [130, 91], actions: [[{ right: true }, 1], [{}, 30], [{ spin: true }, 1], [{}, 8]] },
  { realm: 10, name: 'frame_lantern_cave', frames: 1, pos: [130, 91], actions: [[{ right: true }, 1], [{}, 30], [{ fire: true }, 1], [{}, 50], [{ right: true }, 30], [{}, 4]] },
  { realm: 10, name: 'frame_lantern_lighthouse', frames: 1, pos: [168, 80], actions: [[{ right: true }, 1], [{}, 20], [{ fire: true, up: true }, 1], [{}, 50]] },
  { realm: 10, name: 'frame_lantern_lake', frames: 1, pos: [182, 80], actions: [[{ right: true }, 1], [{}, 20], [{ fire: true }, 1], [{}, 50]] },
  { realm: 10, name: 'frame_lantern_nest', frames: 1, pos: [258, 80], actions: [[{ right: true }, 1], [{}, 20], [{ fire: true }, 1], [{}, 60]] },
  { realm: 10, name: 'frame_lantern_boss', frames: 220, boss: true, pos: [318, 80] },
  { realm: 10, name: 'frame_lantern_dazzle', frames: 1, boss: true, pos: [318, 80], actions: [[{ fire: true, down: true }, 1], [{}, 285]] },
  { realm: 11, name: 'frame_garden_village', frames: 60, input: { right: true } },
  { realm: 11, name: 'frame_garden_meadow', frames: 40, tiny: true, pos: [55, 76], actions: [[{ right: true }, 1]] },
  { realm: 11, name: 'frame_garden_trample', frames: 1, pos: [44, 80], actions: [[{ spin: true }, 1], [{}, 14], [{ right: true }, 210]] },
  { realm: 11, name: 'frame_garden_cookies', frames: 1, pos: [88, 80], actions: [[{ spin: true }, 1], [{}, 14], [{ right: true }, 62]] },
  { realm: 11, name: 'frame_garden_anthill', frames: 1, tiny: true, pos: [139, 92], actions: [[{ right: true }, 24]] },
  { realm: 11, name: 'frame_garden_picnic', frames: 20, pos: [180, 68] },
  { realm: 11, name: 'frame_garden_pot', frames: 40, tiny: true, pos: [215, 58] },
  { realm: 11, name: 'frame_garden_pond', frames: 40, tiny: true, pos: [255, 79] },
  { realm: 11, name: 'frame_garden_boss', frames: 220, boss: true, pos: [312, 80] },
  { realm: 11, name: 'frame_garden_flip', frames: 30, boss: true, pos: [316, 80], actions: [[{ spin: true }, 1]], until: (w) => (w.guardian?.stun ?? 0) > 0 },
  { realm: 12, name: 'frame_observatory_village', frames: 60, input: { right: true } },
  { realm: 12, name: 'frame_observatory_gallery', frames: 1, pos: [71, 80], actions: [[{ fire: true }, 1], [{}, 50], [{ right: true }, 22]] },
  { realm: 12, name: 'frame_observatory_meteor', frames: 1, pos: [66, 80], actions: [[{ fire: true }, 1], [{}, 21]] },
  { realm: 12, name: 'frame_observatory_vault', frames: 1, pos: [66, 80], actions: [[{ fire: true }, 1], [{}, 60], [{ right: true }, 8]] },
  { realm: 12, name: 'frame_observatory_tower', frames: 1, pos: [112, 80], actions: [[{ fire: true }, 1], [{}, 70]] },
  { realm: 12, name: 'frame_observatory_crater', frames: 1, pos: [153, 88], actions: [[{ fire: true }, 1], [{}, 50], [{ spin: true }, 1], [{}, 6]] },
  { realm: 12, name: 'frame_observatory_dome', frames: 1, pos: [196, 80], actions: [[{ right: true }, 40]] },
  { realm: 12, name: 'frame_observatory_pond', frames: 30, pos: [236, 80] },
  { realm: 12, name: 'frame_observatory_boss', frames: 160, boss: true, pos: [312, 80] },
  { realm: 12, name: 'frame_observatory_fall', frames: 1, boss: true, pos: [316, 80], actions: [[{ right: true }, 1], ...Array.from({ length: 24 }, (_, i): Step => (i % 2 === 0 ? [{ spin: true, up: true }, 1] : [{}, 31]))], until: (w) => (w.guardian?.state ?? 0) === 5 },
  { realm: 13, name: 'frame_workshop_village', frames: 60, input: { right: true } },
  { realm: 13, name: 'frame_workshop_wall', frames: 1, pos: [57, 80], actions: [[{ left: true }, 1], [{}, 12], [{ fire: true }, 1], [{}, 14], [{ fire: true }, 1], [{}, 14], [{ fire: true }, 1], [{}, 14], [{ right: true }, 1], [{}, 12], [{ spin: true, down: true }, 1], [{}, 12]] },
  { realm: 13, name: 'frame_workshop_fold', frames: 1, pos: [72, 80], actions: [[{}, 33]] },
  { realm: 13, name: 'frame_workshop_basement', frames: 30, pos: [92, 88] },
  { realm: 13, name: 'frame_workshop_tower', frames: 1, paper: 1, pos: [104, 76], actions: [[{}, 10], [{ fire: true, up: true }, 1], [{}, 14], [{ jump: true }, 12], [{ spin: true, down: true }, 1], [{}, 30]] },
  { realm: 13, name: 'frame_workshop_forest', frames: 40, pos: [145, 73] },
  { realm: 13, name: 'frame_workshop_pond', frames: 30, pos: [192, 80] },
  { realm: 13, name: 'frame_workshop_library', frames: 34, pos: [244, 70] },
  { realm: 13, name: 'frame_workshop_boss', frames: 160, boss: true, pos: [312, 80] },
  {
    realm: 13,
    name: 'frame_workshop_crash',
    frames: 1,
    boss: true,
    paper: 3,
    pos: [314, 80],
    auto: (w) => {
      const g = w.guardian;
      if (!g) return {};
      const right = g.x + g.w / 2 > w.player.x + w.player.w / 2;
      if (g.state === 1 && (w.player.facing > 0) !== right) return right ? { right: true } : { left: true };
      if (g.state === 2 && w.paperCarry === 3) return { spin: true };
      return {};
    },
    until: (w) => (w.guardian?.state ?? 0) === 5,
  },
  { realm: 14, name: 'frame_dunes_village', frames: 60, input: { right: true } },
  { realm: 14, name: 'frame_dunes_dig', frames: 1, pos: [54, 80], actions: [[{ right: true }, 1], [{}, 12], [{ fire: true }, 1], [{}, 12], [{ fire: true }, 1], [{}, 12], [{ fire: true }, 1], [{}, 6]] },
  { realm: 14, name: 'frame_dunes_quicksand', frames: 1, sand: 5, pos: [69, 80], actions: [[{ right: true }, 1], [{}, 12], [{ spin: true }, 1], [{}, 10], [{ spin: true }, 1], [{}, 10], [{ spin: true }, 1], [{}, 4]] },
  { realm: 14, name: 'frame_dunes_tomb', frames: 30, pos: [91, 86] },
  { realm: 14, name: 'frame_dunes_canyon', frames: 40, pos: [112, 80] },
  { realm: 14, name: 'frame_dunes_temple', frames: 30, pos: [160, 75] },
  { realm: 14, name: 'frame_dunes_oasis', frames: 30, pos: [190, 80] },
  { realm: 14, name: 'frame_dunes_ruins', frames: 30, pos: [232, 80] },
  { realm: 14, name: 'frame_dunes_boss', frames: 70, boss: true, pos: [310, 80] },
  { realm: 14, name: 'frame_dunes_mound', frames: 1, boss: true, pos: [312, 80], until: (w) => (w.guardian?.state ?? 0) === 2 && w.frame % 40 === 0 },
  {
    realm: 14,
    name: 'frame_dunes_stuck',
    frames: 24,
    boss: true,
    sand: 5,
    pos: [314, 80],
    auto: (w) => {
      const g = w.guardian;
      if (!g) return {};
      const right = g.x + g.w / 2 > w.player.x + w.player.w / 2;
      if (g.state === 1 && (w.player.facing > 0) !== right) return right ? { right: true } : { left: true };
      if (g.state === 2 && w.frame % 10 === 0) return { spin: true };
      return {};
    },
    until: (w) => (w.guardian?.stun ?? 0) > 0,
  },
  { realm: 15, name: 'frame_dreams_village', frames: 60, input: { right: true } },
  { realm: 15, name: 'frame_dreams_thorns', frames: 1, pos: [109, 80], actions: [[{ right: true }, 1], [{}, 12], [{ fire: true }, 1], [{}, 9]] },
  {
    realm: 15,
    name: 'frame_dreams_sleep',
    frames: 30,
    pos: [51, 80],
    actions: [[{ right: true }, 1], [{}, 12]],
    auto: (w) => (w.sleepers.length === 0 && w.frame % 26 === 0 ? { fire: true } : {}),
    until: (w) => w.sleepers.length > 0,
  },
  { realm: 15, name: 'frame_dreams_meadow', frames: 30, pos: [64, 80], actions: [[{ jump: true }, 10], [{ jump: true }, 40]] },
  { realm: 15, name: 'frame_dreams_grotto', frames: 30, pos: [124, 87] },
  { realm: 15, name: 'frame_dreams_castle', frames: 30, pos: [170, 75] },
  { realm: 15, name: 'frame_dreams_lake', frames: 30, pos: [204, 80] },
  { realm: 15, name: 'frame_dreams_garden', frames: 30, pos: [246, 80] },
  { realm: 15, name: 'frame_dreams_boss', frames: 70, boss: true, pos: [310, 80] },
  { realm: 15, name: 'frame_dreams_yawn', frames: 1, boss: true, pos: [312, 80], until: (w) => (w.guardian?.state ?? 0) === 2 && w.frame % 30 === 0 },
  {
    realm: 15,
    name: 'frame_dreams_asleep',
    frames: 40,
    boss: true,
    pos: [312, 80],
    auto: (w) => {
      const g = w.guardian;
      if (!g || g.state !== 2) return {};
      const right = g.x + g.w / 2 > w.player.x + w.player.w / 2;
      if ((w.player.facing > 0) !== right) return right ? { right: true } : { left: true };
      return w.frame % 4 === 0 ? { fire: true } : {};
    },
    until: (w) => (w.guardian?.state ?? 0) === 4,
  },
  { realm: 16, name: 'frame_fireworks_village', frames: 60, input: { right: true } },
  { realm: 16, name: 'frame_fireworks_fuse', frames: 1, pos: [71, 80], actions: [[{ right: true }, 1], [{}, 12], [{ fire: true }, 1], [{}, 44]] },
  { realm: 16, name: 'frame_fireworks_cannon', frames: 1, pos: [84, 79], actions: [[{ left: true }, 1], [{ fire: true, down: true }, 1], [{}, 40]] },
  { realm: 16, name: 'frame_fireworks_powder', frames: 1, pos: [98, 80], actions: [[{ right: true }, 1], [{}, 12], [{ fire: true }, 1], [{}, 12]] },
  { realm: 16, name: 'frame_fireworks_rocket', frames: 1, pos: [141, 80], actions: [[{}, 4], [{ spin: true }, 1], [{}, 26], [{ jump: true }, 22], [{}, 10]] },
  { realm: 16, name: 'frame_fireworks_noria', frames: 30, pos: [153, 74] },
  { realm: 16, name: 'frame_fireworks_tent', frames: 30, pos: [204, 79] },
  { realm: 16, name: 'frame_fireworks_boss', frames: 200, boss: true, pos: [316, 80] },
  { realm: 18, name: 'frame_tides_village', frames: 60, input: { right: true } },
  { realm: 18, name: 'frame_tides_high', frames: 30, tide: 2, pos: [61, 78] },
  { realm: 18, name: 'frame_tides_wreck', frames: 30, tide: 0, pos: [96, 89] },
  { realm: 18, name: 'frame_tides_raft', frames: 1, tide: 0, pos: [131, 89], actions: [[{ fire: true }, 1], [{}, 30], [{ fire: true }, 1], [{}, 50]] },
  { realm: 18, name: 'frame_tides_clam', frames: 30, tide: 2, pos: [119, 89] },
  { realm: 18, name: 'frame_tides_pier', frames: 40, pos: [212, 77], input: { right: true } },
  { realm: 18, name: 'frame_tides_boss', frames: 90, boss: true, pos: [280, 90] },
  { realm: 18, name: 'frame_tides_stranded', frames: 20, boss: true, pos: [281, 90], actions: [[{}, 60], [{ spin: true }, 1]], until: (w) => (w.guardian?.state ?? 0) === 1 },
  { realm: 19, name: 'frame_seasons_village', frames: 60, input: { right: true } },
  { realm: 19, name: 'frame_seasons_terraces', frames: 30, pos: [62, 66] },
  { realm: 19, name: 'frame_seasons_summer', frames: 30, season: 1, pos: [131, 66] },
  { realm: 19, name: 'frame_seasons_autumn', frames: 30, season: 2, pos: [180, 90] },
  { realm: 19, name: 'frame_seasons_winter', frames: 30, season: 3, pos: [218, 79], input: { right: true } },
  { realm: 19, name: 'frame_seasons_boss', frames: 120, boss: true, pos: [278, 70] },
  { realm: 20, name: 'frame_globe_plaza', frames: 60, input: { right: true } },
  { realm: 20, name: 'frame_globe_hill', frames: 1, pos: [92, 66], tilt: 0, actions: [[{}, 40]] },
  { realm: 20, name: 'frame_globe_icegate', frames: 1, pos: [124, 78], tilt: 2, actions: [[{}, 70]] },
  { realm: 20, name: 'frame_globe_factory', frames: 30, pos: [143, 78] },
  { realm: 20, name: 'frame_globe_pond', frames: 1, pos: [178, 70], tilt: 2, actions: [[{}, 30]] },
  { realm: 20, name: 'frame_globe_boss', frames: 90, boss: true, pos: [276, 70] },
  { realm: 20, name: 'frame_globe_knock', frames: 30, boss: true, pos: [281, 66], tilt: 0, until: (w) => (w.guardian?.state ?? 0) === 3 },
  { realm: 21, name: 'frame_bamboo_village', frames: 60, input: { right: true } },
  { realm: 21, name: 'frame_bamboo_ride', frames: 1, pos: [46, 78], actions: [[{ right: true }, 1], [{}, 40], [{ fire: true }, 1], [{}, 16]] },
  { realm: 21, name: 'frame_bamboo_bridge', frames: 1, pos: [70, 71], grow: [72], actions: [[{ right: true }, 1], [{}, 6], [{ spin: true }, 1], [{}, 24], [{ jump: true, right: true }, 10], [{ right: true }, 50]] },
  { realm: 21, name: 'frame_bamboo_grove', frames: 40, pos: [93, 71] },
  { realm: 21, name: 'frame_bamboo_kite', shrine: 3, frames: 40, input: { right: true } },
  { realm: 21, name: 'frame_bamboo_teahouse', shrine: 4, frames: 40 },
  { realm: 21, name: 'frame_bamboo_boss', frames: 120, boss: true, pos: [276, 57] },
  { realm: 21, name: 'frame_bamboo_flip', frames: 70, boss: true, pos: [286, 57], growUnder: [282, 290], until: (w) => (w.guardian?.state ?? 0) === 3 },
  { realm: 22, name: 'frame_manor_village', frames: 60, input: { right: true } },
  { realm: 22, name: 'frame_manor_door', frames: 1, pos: [41, 72], form: 1, actions: [[{ right: true }, 36]] },
  { realm: 22, name: 'frame_manor_hall', frames: 20, form: 1, pos: [65, 60] },
  { realm: 22, name: 'frame_manor_armory', frames: 1, pos: [146, 72], form: 1, possess: true, actions: [[{ right: true }, 420], [{}, 20]] },
  { realm: 22, name: 'frame_manor_belfry', frames: 1, pos: [200, 67], form: 1, possess: true, actions: [[{ jump: true }, 70]] },
  { realm: 22, name: 'frame_manor_library', frames: 30, form: 1, pos: [227, 57] },
  { realm: 22, name: 'frame_manor_boss', frames: 100, boss: true, pos: [256, 72] },
  { realm: 23, name: 'frame_temple_village', frames: 60, input: { right: true } },
  { realm: 23, name: 'frame_temple_stairs', frames: 1, pos: [50, 74], actions: [[{ right: true }, 1], [{}, 6], [{ fire: true }, 1], [{}, 12]] },
  { realm: 23, name: 'frame_temple_hall', frames: 30, pos: [96, 66], cells: [[78, 65, 1]] },
  { realm: 23, name: 'frame_temple_bridge', frames: 1, pos: [107, 66], actions: [[{ right: true }, 1], [{}, 6], [{ fire: true }, 1], [{}, 10], [{ right: true }, 40]] },
  { realm: 23, name: 'frame_temple_court', frames: 30, pos: [143, 57], cells: [[136, 65, 1], [136, 65, 1], [145, 56, 1], [164, 65, 1], [164, 65, 1]] },
  { realm: 23, name: 'frame_temple_archive', frames: 40, pos: [197, 74], cells: [[190, 66, 1], [191, 73, 1]] },
  { realm: 23, name: 'frame_temple_boss', frames: 100, boss: true, pos: [246, 66] },
  { realm: 23, name: 'frame_temple_crash', frames: 30, boss: true, pos: [233, 66], rotUnder: true, until: (w) => (w.guardian?.state ?? 0) === 3 },
  { realm: 24, name: 'frame_reverie_village', frames: 60, input: { right: true } },
  { realm: 24, name: 'frame_reverie_stairs', frames: 30, pos: [62, 74], eyes: 1 },
  { realm: 24, name: 'frame_reverie_awake', frames: 30, pos: [62, 74] },
  { realm: 24, name: 'frame_reverie_playground', frames: 40, pos: [124, 74] },
  { realm: 24, name: 'frame_reverie_nap', frames: 40, pos: [214, 86] },
  { realm: 24, name: 'frame_reverie_door', frames: 1, pos: [172, 74], actions: [[{ right: true }, 1], [{}, 10], [{ spin: true }, 1], [{}, 30], [{ left: true }, 40], [{}, 10]] },
  { realm: 24, name: 'frame_reverie_bridge', frames: 30, pos: [254, 74], eyes: 1 },
  { realm: 24, name: 'frame_reverie_boss', frames: 100, boss: true, pos: [318, 74] },
  { realm: 24, name: 'frame_reverie_drop', frames: 2, boss: true, pos: [324, 64], eyes: 1, until: (w) => Math.abs((w.guardian?.x ?? 0) + (w.guardian?.w ?? 0) / 2 - (w.player.x + w.player.w / 2)) < 20 },
  // 3.54: the strange places of R-25 and R-26
  { realm: 24, name: 'frame_odd_deep', frames: 60, pos: [96, 74], eyes: 2 },
  { realm: 24, name: 'frame_odd_dream', frames: 40, pos: [90, 74], eyes: 1 },
  { realm: 24, name: 'frame_odd_sun', frames: 30, pos: [104, 74], actions: Array.from({ length: 31 }, (): [Partial<InputState>, number][] => [[{ fire: true }, 1], [{}, 16]]).flat() },
  { realm: 24, name: 'frame_odd_street', frames: 30, pos: [100, 41] },
  { realm: 24, name: 'frame_odd_hole', frames: 1, pos: [230, 8], actions: [[{ right: true }, 90], [{}, 60]] },
  { realm: 24, name: 'frame_odd_block', frames: 20, pos: [230, 8] },
  { realm: 24, name: 'frame_odd_pool', frames: 60, pos: [198, 40] },
  { realm: 24, name: 'frame_odd_moons', frames: 40, pos: [312, 22] },
  { realm: 25, name: 'frame_odd_meadow', frames: 40, pos: [104, 51] },
  { realm: 25, name: 'frame_odd_office', frames: 40, pos: [212, 51] },
  { realm: 25, name: 'frame_odd_meeting', frames: 40, pos: [280, 49] },
  { realm: 25, name: 'frame_odd_shy', frames: 40, pos: [104, 31] },
  { realm: 25, name: 'frame_odd_small', frames: 40, pos: [52, 64] },
  { realm: 25, name: 'frame_odd_again', frames: 40, pos: [16, 86] },
  { realm: 25, name: 'frame_odd_tenant', frames: 60, pos: [24, 74], lights: 2 },
  { realm: 25, name: 'frame_odd_walls', frames: 1, pos: [336, 74], actions: [[{ fire: true }, 1], [{}, 24], [{ fire: true }, 1], [{}, 24]] },
  { realm: 25, name: 'frame_halls_village', frames: 60, input: { right: true } },
  { realm: 25, name: 'frame_halls_dark', frames: 40, pos: [30, 74], lights: 1 },
  { realm: 25, name: 'frame_halls_stairs', frames: 1, pos: [62, 70], actions: [[{ spin: true }, 1], [{}, 30]] },
  { realm: 25, name: 'frame_halls_loop', frames: 40, pos: [120, 63] },
  { realm: 25, name: 'frame_halls_pools', frames: 40, pos: [200, 74] },
  { realm: 25, name: 'frame_halls_garage', frames: 40, pos: [290, 74], lights: 1 },
  { realm: 25, name: 'frame_halls_boss', frames: 100, boss: true, pos: [322, 74] },
  { realm: 25, name: 'frame_halls_fall', frames: 2, boss: true, pos: [322, 74], lights: 1, until: (w) => (w.guardian?.state ?? 0) === 3 },
  { realm: 26, name: 'frame_cartridge_village', frames: 60, input: { right: true } },
  { realm: 26, name: 'frame_cartridge_static', frames: 1, pos: [60, 74], clip: 1, actions: [[{ fire: true }, 1], [{}, 16], [{ right: true }, 14], [{ fire: true }, 1], [{}, 20]] },
  { realm: 26, name: 'frame_cartridge_swamp', frames: 40, pos: [150, 74] },
  { realm: 26, name: 'frame_cartridge_stairs', frames: 1, pos: [201, 74], clip: 2, actions: [[{ fire: true }, 1], [{}, 30]] },
  { realm: 26, name: 'frame_cartridge_debug', frames: 40, pos: [47, 67] },
  { realm: 26, name: 'frame_cartridge_cave', frames: 40, pos: [262, 74], clip: 3 },
  { realm: 26, name: 'frame_cartridge_boss', frames: 100, boss: true, pos: [316, 74] },
  { realm: 27, name: 'frame_plaza_village', frames: 60, input: { right: true } },
  { realm: 27, name: 'frame_plaza_atrium', frames: 50, pos: [66, 72] },
  { realm: 27, name: 'frame_plaza_flipped', frames: 30, pos: [92, 64], esc: 1 },
  { realm: 27, name: 'frame_plaza_cart', frames: 1, pos: [37, 74], esc: 1, actions: [[{ right: true }, 1], [{}, 10], [{ spin: true }, 1], [{}, 60]] },
  { realm: 27, name: 'frame_plaza_roof', frames: 40, pos: [160, 41] },
  { realm: 27, name: 'frame_plaza_corridors', frames: 40, pos: [262, 74] },
  { realm: 27, name: 'frame_plaza_boss', frames: 100, boss: true, pos: [322, 64] },
  { realm: 28, name: 'frame_fair_village', frames: 60, input: { right: true } },
  { realm: 28, name: 'frame_fair_dome', frames: 1, pos: [75, 74], inflate: [[78, 73, 2]], actions: [[{ right: true }, 4], [{ right: true, jump: true }, 12], [{ right: true }, 4], [{}, 26]] },
  { realm: 28, name: 'frame_fair_balloon', frames: 1, pos: [133, 73], actions: [[{}, 20], [{ fire: true }, 1], [{}, 12], [{ fire: true }, 1], [{}, 220]] },
  { realm: 28, name: 'frame_fair_ballpit', frames: 70, pos: [188, 74] },
  { realm: 28, name: 'frame_fair_arches', frames: 30, pos: [168, 34], inflate: [[172, 34, 1], [186, 33, 2]] },
  { realm: 28, name: 'frame_fair_works', frames: 30, pos: [66, 85], inflate: [[70, 85, 1]] },
  { realm: 28, name: 'frame_fair_boss', frames: 110, boss: true, pos: [316, 74] },
  { realm: 30, name: 'frame_highlands_village', frames: 60, input: { right: true } },
  { realm: 30, name: 'frame_highlands_bridge', frames: 30, pos: [64, 66], wind: 2, input: { right: true } },
  { realm: 30, name: 'frame_highlands_updraft', frames: 1, pos: [44, 74], actions: [[{ fire: true }, 1], [{}, 70]] },
  { realm: 30, name: 'frame_highlands_boss', frames: 100, boss: true, pos: [250, 66] },
  { realm: 31, name: 'frame_theater_foyer', frames: 60, input: { right: true } },
  { realm: 31, name: 'frame_theater_pit', frames: 40, pos: [62, 72], lamp: 0, input: { right: true } },
  { realm: 31, name: 'frame_theater_screen', frames: 30, pos: [80, 74], lamp: 2 },
  { realm: 31, name: 'frame_theater_loft', frames: 30, pos: [121, 59], lamp: 0 },
  { realm: 31, name: 'frame_theater_catwalk', frames: 30, pos: [164, 39], lamp: 0 },
  { realm: 31, name: 'frame_theater_boss', frames: 100, boss: true, pos: [250, 74], lamp: 2 },
  { realm: 32, name: 'frame_foundry_row', frames: 60, input: { right: true } },
  { realm: 32, name: 'frame_foundry_gap', frames: 20, pos: [63, 74], gears: 3 },
  { realm: 32, name: 'frame_foundry_stairs', frames: 20, pos: [110, 74], gears: 1 },
  { realm: 32, name: 'frame_foundry_boss', frames: 100, boss: true, pos: [266, 74] },
  { realm: 33, name: 'frame_savanna_camp', frames: 60, input: { right: true } },
  { realm: 33, name: 'frame_savanna_totem', frames: 12, pos: [83, 74], throwB: 1 },
  { realm: 33, name: 'frame_savanna_kopje', frames: 30, pos: [92, 62] },
  { realm: 33, name: 'frame_savanna_gorge', frames: 40, pos: [157, 74], throwB: 0 },
  { realm: 33, name: 'frame_savanna_mesas', frames: 30, pos: [187, 70] },
  { realm: 33, name: 'frame_savanna_riverbed', frames: 30, pos: [214, 92] },
  { realm: 33, name: 'frame_savanna_nest', frames: 30, pos: [228, 83] },
  { realm: 33, name: 'frame_savanna_ridge', frames: 30, pos: [309, 65] },
  { realm: 33, name: 'frame_savanna_boss', frames: 100, boss: true, pos: [36, 74] },
  { realm: 34, name: 'frame_apiary_village', frames: 60, input: { right: true } },
  { realm: 34, name: 'frame_apiary_wax', frames: 16, pos: [98, 110], actions: [[{ right: true, fire: true }, 1], [{}, 20]] },
  { realm: 34, name: 'frame_apiary_door', frames: 30, pos: [134, 110] },
  { realm: 34, name: 'frame_apiary_shaft', frames: 30, pos: [129, 97] },
  { realm: 34, name: 'frame_apiary_swarm', frames: 14, pos: [151, 88], actions: [[{ spin: true }, 1], [{}, 14]] },
  { realm: 34, name: 'frame_apiary_terrace', frames: 30, pos: [170, 88] },
  { realm: 34, name: 'frame_apiary_middle', frames: 30, pos: [174, 62] },
  { realm: 34, name: 'frame_apiary_towers', frames: 30, pos: [255, 74] },
  { realm: 34, name: 'frame_apiary_crown', frames: 30, pos: [196, 38] },
  { realm: 34, name: 'frame_apiary_boss', frames: 100, boss: true, pos: [150, 38] },
  { realm: 34, name: 'frame_apiary_bees', frames: 60, gong: true, actions: [[{ up: true }, 1], [{}, 140]] },
  { realm: 35, name: 'frame_caldera_village', frames: 60, input: { right: true } },
  { realm: 35, name: 'frame_caldera_lip', frames: 16, pos: [60, 40], actions: [[{ right: true, fire: true }, 1], [{}, 12]] },
  { realm: 35, name: 'frame_caldera_arch', frames: 20, pos: [72, 50], actions: [[{ spin: true }, 1], [{}, 12]] },
  { realm: 35, name: 'frame_caldera_well', frames: 20, pos: [80, 64], actions: [[{ spin: true }, 1], [{}, 12]] },
  { realm: 35, name: 'frame_caldera_turbine', frames: 20, pos: [121, 80] },
  { realm: 35, name: 'frame_caldera_islands', frames: 20, pos: [161, 66], actions: [[{ spin: true }, 1], [{}, 12]] },
  { realm: 35, name: 'frame_caldera_boiling', frames: 20, pos: [192, 118], actions: [[{ spin: true }, 1], [{}, 12]] },
  { realm: 35, name: 'frame_caldera_chimney', frames: 20, pos: [235, 94], actions: [[{ spin: true }, 1], [{}, 12]] },
  { realm: 35, name: 'frame_caldera_walkway', frames: 20, pos: [243, 76] },
  { realm: 35, name: 'frame_caldera_top', frames: 20, pos: [274, 53], actions: [[{ spin: true }, 1], [{}, 12]] },
  { realm: 35, name: 'frame_caldera_boss', frames: 130, boss: true, pos: [172, 108] },
  { realm: 36, name: 'frame_citadel_village', frames: 60, input: { right: true } },
  { realm: 36, name: 'frame_citadel_lens', frames: 20, pos: [66, 71], actions: [[{ left: true, jump: true }, 14], [{ left: true, jump: true, fire: true }, 1], [{ left: true }, 5]] },
  { realm: 36, name: 'frame_citadel_ray', frames: 14, pos: [160, 26], actions: [[{ right: true }, 6], [{}, 8], [{ fire: true }, 1], [{}, 16], [{ fire: true }, 1], [{}, 16], [{ up: true, spin: true }, 1], [{}, 12]] },
  { realm: 36, name: 'frame_citadel_boss', frames: 150, boss: true, pos: [210, 58] },
  { realm: 37, name: 'frame_alchemy_village', frames: 60, input: { right: true } },
  { realm: 37, name: 'frame_alchemy_acid', frames: 24, pos: [98, 32], actions: [[{ right: true, fire: true }, 1], [{}, 30]] },
  { realm: 37, name: 'frame_alchemy_fizz', frames: 14, pos: [71, 47], actions: [[{ jump: true }, 8], [{ spin: true }, 1], [{}, 10]] },
  { realm: 37, name: 'frame_alchemy_boss', frames: 130, boss: true, pos: [258, 78] },
  { realm: 38, name: 'frame_yarn_village', frames: 60, input: { right: true } },
  { realm: 38, name: 'frame_yarn_bridge', frames: 1, pos: [83, 50], actions: [[{}, 20], [{ right: true }, 2], [{ fire: true }, 1], [{ right: true }, 26], [{ up: true, spin: true }, 1], [{}, 3]] },
  { realm: 38, name: 'frame_yarn_scarf', frames: 1, pos: [106, 50], actions: [[{}, 20], [{ up: true, fire: true }, 1], [{ up: true }, 40]] },
  { realm: 38, name: 'frame_yarn_tower', frames: 30, pos: [168, 40] },
  { realm: 38, name: 'frame_yarn_boss', frames: 170, boss: true, pos: [245, 53] },
  { realm: 39, name: 'frame_post_yard', frames: 60, input: { right: true } },
  { realm: 39, name: 'frame_post_vat', frames: 1, pos: [91, 84], actions: [[{}, 20], [{ right: true }, 1], [{ fire: true }, 1], [{}, 60]] },
  { realm: 39, name: 'frame_post_pigeons', frames: 30, pos: [124, 52] },
  { realm: 39, name: 'frame_post_boss', frames: 118, boss: true, pos: [140, 20] },
  { realm: 40, name: 'frame_fossil_camp', frames: 60, input: { right: true } },
  { realm: 40, name: 'frame_fossil_nub', frames: 1, pos: [80, 40], actions: [[{}, 20], [{ spin: true }, 1], [{}, 10], [{ right: true }, 40]] },
  { realm: 40, name: 'frame_fossil_charge', frames: 1, pos: [109, 40], actions: [[{}, 20], [{ spin: true }, 1], [{}, 10], [{ right: true }, 2], [{ right: true, fire: true }, 1], [{ right: true }, 6]] },
  { realm: 40, name: 'frame_fossil_caves', frames: 30, pos: [156, 58] },
  { realm: 40, name: 'frame_fossil_boss', frames: 150, boss: true, pos: [245, 43] },
  { realm: 0, name: 'frame_wonder_shower', frames: 150, pos: [60, 38], wonder: 1 },
  { realm: 0, name: 'frame_wonder_moon', frames: 1, pos: [60, 38], wonder: 2, actions: [[{ jump: true }, 40]] },
  { realm: 0, name: 'frame_wonder_wisp', frames: 70, pos: [60, 38], wonder: 3 },
  { realm: 0, name: 'frame_wonder_star', frames: 45, pos: [60, 38], wonder: 5 },
  { realm: 29, name: 'frame_flipper_village', frames: 60, input: { right: true } },
  { realm: 29, name: 'frame_flipper_launch', frames: 1, pos: [55, 96], actions: [[{}, 20], [{ fire: true }, 1], [{}, 16]] },
  { realm: 29, name: 'frame_flipper_garden', frames: 3, pos: [84, 96], swing: 3 },
  { realm: 29, name: 'frame_flipper_ramps', frames: 40, pos: [152, 48] },
  { realm: 29, name: 'frame_flipper_gallery', frames: 40, pos: [188, 40] },
  { realm: 29, name: 'frame_flipper_mechanism', frames: 40, pos: [80, 107] },
  { realm: 29, name: 'frame_flipper_spire', frames: 30, pos: [222, 22] },
  { realm: 29, name: 'frame_flipper_boss', frames: 100, boss: true, pos: [264, 22] },
  { realm: 22, name: 'frame_manor_spook', frames: 30, boss: true, pos: [245, 72], form: 1, chaseDuke: true, until: (w) => (w.guardian?.state ?? 0) === 3 },
  { realm: 19, name: 'frame_seasons_slip', frames: 12, boss: true, season: 3, pos: [270, 70], until: (w) => (w.guardian?.state ?? 0) === 3 },
  { realm: 17, name: 'frame_railway_village', frames: 60, input: { right: true } },
  { realm: 17, name: 'frame_railway_cart', frames: 1, pos: [38, 80], actions: [[{ right: true }, 1], [{}, 10], [{ spin: true }, 1], [{}, 16]] },
  { realm: 17, name: 'frame_railway_viaduct', frames: 1, pos: [125, 74], actions: [[{ left: true }, 1], [{}, 14], [{ fire: true }, 1], [{}, 24]] },
  { realm: 17, name: 'frame_railway_mine', frames: 1, pos: [156, 80], actions: [[{ right: true }, 1], [{}, 8], [{ spin: true }, 1], [{}, 30]] },
  { realm: 17, name: 'frame_railway_rack', frames: 1, pos: [200, 80], actions: [[{ right: true }, 1], [{}, 8], [{ spin: true }, 1], [{}, 70]] },
  { realm: 17, name: 'frame_railway_boss', frames: 120, boss: true, pos: [312, 76] },
  { realm: 17, name: 'frame_railway_derail', frames: 20, boss: true, pos: [325, 80], actions: [[{ left: true }, 1], [{}, 8], [{ fire: true }, 1], [{ left: true }, 30]], until: (w) => (w.guardian?.state ?? 0) === 4 },
  { realm: 0, name: 'frame_star_pickup', shrine: 2, frames: 20 },
  { realm: 0, name: 'frame_star_power', shrine: 2, frames: 2, actions: [[{ jump: true }, 14], [{}, 20], [{ right: true, run: true }, 40]] },
  { realm: 0, name: 'frame_golden', frames: 4, pos: [107, 39] },
  { realm: 6, name: 'frame_star_ice', shrine: 4, frames: 2, actions: [[{ jump: true }, 14], [{}, 10], [{ right: true }, 30]] },
  { realm: 0, name: 'frame_brawl_totem', frames: 4, pos: [328, 27] },
  { realm: 0, name: 'frame_drill_up', frames: 1, pos: [96, 55], actions: [[{}, 20], [{ jump: true }, 8], [{ up: true, run: true }, 1], [{}, 9]] },
  { realm: 0, name: 'frame_drill_up_after', frames: 1, pos: [96, 55], actions: [[{}, 20], [{ jump: true }, 8], [{ up: true, run: true }, 1], [{}, 80]] },
  { realm: 0, name: 'frame_drill_side', frames: 1, pos: [94, 56], actions: [[{ left: true }, 1], [{}, 20], [{ left: true, run: true }, 1], [{ left: true }, 6]] },
  { realm: 0, name: 'frame_drill_diamond_up', frames: 1, diamond: true, pos: [195, 92], actions: [[{}, 20], [{ up: true, run: true }, 1], [{}, 10]] },
  { realm: 0, name: 'frame_drill_diamond_side', frames: 1, diamond: true, pos: [194, 92], actions: [[{ left: true }, 1], [{}, 20], [{ left: true, run: true }, 1], [{ left: true }, 7]] },
  { realm: 0, name: 'frame_vine_burst', frames: 1, vine: true, pos: [40, 38], actions: [[{}, 10], [{ spin: true }, 1], [{}, 7]] },
  { realm: 0, name: 'frame_vine_tree', frames: 30, pos: [123, 14] },
  { realm: 0, name: 'frame_vein_miner', frames: 30, pos: [55, 38] },
  { realm: 6, name: 'frame_vein_ice', frames: 20, sense: 2, pos: [32, 80] },
  { realm: 7, name: 'frame_vein_stomp', frames: 1, sense: 3, pos: [150, 80], actions: [[{ jump: true }, 8], [{}, 9], [{ down: true }, 1], [{}, 5]] },
  { realm: 7, name: 'frame_vein_cave', frames: 1, sense: 7, pos: [150, 80], actions: [[{ jump: true }, 8], [{}, 9], [{ down: true }, 1], [{}, 60], [{ right: true }, 1], [{ right: true, run: true }, 1], [{ right: true }, 4]] },
  { realm: 2, name: 'frame_drill_magnet', frames: 1, shrine: 1, actions: [[{}, 20], [{ up: true, run: true }, 1], [{}, 5]] },
  { realm: 0, name: 'frame_brawl_fight', frames: 2, pos: [330, 27], actions: [[{}, 4], [{ up: true }, 1], [{}, 70]] },
  { realm: 3, name: 'frame_brawl_storm', frames: 2, pos: [186, 88], actions: [[{}, 4], [{ up: true }, 1], [{}, 90]] },
  { realm: 6, name: 'frame_brawl_ice', frames: 2, pos: [180, 80], actions: [[{}, 4], [{ up: true }, 1], [{}, 60]] },
  { realm: 5, name: 'frame_music_plaza', frames: 60, input: { right: true } },
  { realm: 5, name: 'frame_music_piano', shrine: 2, frames: 40, input: { right: true } },
  { realm: 5, name: 'frame_music_drums', frames: 10, pos: [126, 79], actions: [[{}, 8], [{ right: true }, 14]] },
  { realm: 5, name: 'frame_music_bridge', shrine: 4, frames: 40 },
  { realm: 5, name: 'frame_music_bridge_flip', shrine: 4, frames: 4, actions: [[{}, 30], [{ spin: true }, 1], [{}, 4]] },
  { realm: 5, name: 'frame_music_organ', shrine: 5, frames: 40 },
  { realm: 5, name: 'frame_music_notes', frames: 4, pos: [40, 80], actions: [[{ fire: true }, 1], [{}, 6], [{ fire: true, up: true }, 1], [{}, 8]] },
  { realm: 5, name: 'frame_music_boss', frames: 150, boss: true },
  { realm: 5, name: 'frame_music_arena', frames: 6, boss: true, pos: [314, 74], actions: [[{}, 60], [{ fire: true, up: true }, 1], [{}, 5]] },
  { realm: 4, name: 'frame_clock_plaza', frames: 60, input: { right: true } },
  { realm: 4, name: 'frame_clock_taller', shrine: 5, frames: 40 },
  { realm: 4, name: 'frame_clock_freeze', frames: 10, pos: [101, 80], actions: [[{ fire: true }, 1], [{}, 30]] },
  { realm: 4, name: 'frame_clock_tower', shrine: 2, frames: 40 },
  { realm: 4, name: 'frame_clock_echo', frames: 10, pos: [186, 96], actions: [[{ right: true }, 50], [{ spin: true }, 1], [{}, 6]] },
  { realm: 4, name: 'frame_clock_garden', shrine: 4, frames: 40 },
  { realm: 4, name: 'frame_clock_boss', frames: 150, boss: true },
  { realm: 4, name: 'frame_clock_boss_frozen', frames: 150, boss: true, actions: [[{ fire: true }, 1], [{}, 20]] },
  { realm: 3, name: 'frame_storm_port', frames: 60, input: { right: true } },
  { realm: 3, name: 'frame_storm_mirador', shrine: 2, frames: 40 },
  { realm: 3, name: 'frame_storm_tower', shrine: 3, frames: 60 },
  { realm: 3, name: 'frame_storm_nest', shrine: 4, frames: 40 },
  { realm: 3, name: 'frame_storm_garden', shrine: 5, frames: 40 },
  { realm: 3, name: 'frame_storm_boss', frames: 150, boss: true },
  { realm: 3, name: 'frame_storm_hook', frames: 0, hook: true },
  { realm: 3, name: 'frame_storm_fish', frames: 50, fish: true },
  { realm: 0, name: 'frame_roots_fish', frames: 50, fish: true },
  { realm: 1, name: 'frame_ink_fish', frames: 50, fish: true },
  { realm: 0, name: 'frame_intro', frames: 0, intro: true },
  { realm: 0, name: 'frame_companion', frames: 30, pos: [128, 78], companion: true, toast: true },
  { realm: 1, name: 'frame_ink_bridge', frames: 4, pos: [64, 60], actions: buildRight },
  { realm: 2, name: 'frame_magnet_ocean', frames: 30, pos: [52, 100] },
  { realm: 2, name: 'frame_magnet_build', frames: 4, pos: [240, 76], actions: pillar },
  { realm: 0, name: 'frame_roots_quest', frames: 20, pos: [64, 38] },
  { realm: 0, name: 'frame_roots_talk', frames: 30, walk: 44 },
  { realm: 0, name: 'frame_roots_boss', frames: 90, boss: true },
  { realm: 1, name: 'frame_ink_boss', frames: 120, boss: true },
  { realm: 2, name: 'frame_magnet_boss', frames: 120, boss: true },
  { realm: 0, name: 'frame_roots_village', frames: 90, input: { right: true } },
  { realm: 0, name: 'frame_roots_tree', shrine: 2, frames: 40 },
  { realm: 0, name: 'frame_roots_crystal', shrine: 4, frames: 50, input: { right: true } },
  { realm: 0, name: 'frame_roots_altar', shrine: 1, frames: 40 },
  { realm: 0, name: 'frame_roots_night', shrine: 6, frames: 40, night: true },
  { realm: 1, name: 'frame_ink_port', frames: 60, input: { right: true } },
  { realm: 1, name: 'frame_ink_ship', shrine: 3, frames: 40 },
  { realm: 2, name: 'frame_magnet_dock', frames: 60, input: { right: true } },
  { realm: 2, name: 'frame_magnet_lab', shrine: 5, frames: 40 },
  { realm: 2, name: 'frame_magnet_factory', shrine: 2, frames: 40 },
];

// PREVIEW_LANG=es renders the frames with the Spanish texts.
const previewLang = process.env.PREVIEW_LANG;
if (previewLang && isLang(previewLang)) setLang(previewLang);

const only = process.argv[3];
for (const p of plan) {
  if (only && !p.name.includes(only)) continue;
  setPlayerOutfit(p.outfit ?? 'clasico');
  const s = createRealmSession(p.realm, jsEngine);
  Engine.pe_debug(s.handle, 1, 0);
  if (p.night) Engine.pe_debug(s.handle, 2, 4000);
  for (let f = 0; f < 10; f++) stepRealmSession(s, blank(), VW, VH);
  if (p.shrine != null && !teleportRealmSession(s, p.shrine)) console.warn('no se pudo viajar a', p.shrine);
  if (p.boss) Engine.pe_debug(s.handle, 3, 0);
  if (p.diamond) Engine.pe_debug(s.handle, 7, 1);
  if (p.vine) Engine.pe_debug(s.handle, 8, 1);
  if (p.sense) Engine.pe_debug(s.handle, 9, p.sense);
  if (p.tiny || p.giant) {
    stepRealmSession(s, blank(p.tiny ? { fire: true } : { spin: true }), VW, VH);
    for (let f = 0; f < 12; f++) stepRealmSession(s, blank(), VW, VH);
  }
  if (p.walk) for (let f = 0; f < p.walk; f++) stepRealmSession(s, blank({ right: true }), VW, VH);
  if (p.tide != null) Engine.pe_debug(s.handle, 13, p.tide);
  if (p.season != null) Engine.pe_debug(s.handle, 14, p.season);
  if (p.form != null) Engine.pe_debug(s.handle, 17, p.form);
  if (p.eyes != null) Engine.pe_debug(s.handle, 20, p.eyes);
  if (p.pos) {
    Engine.pe_debug(s.handle, 5, (p.pos[0] << 16) | p.pos[1]);
    for (let f = 0; f < 20; f++) stepRealmSession(s, blank(), VW, VH);
  }
  if (p.wind != null) Engine.pe_debug(s.handle, 26, p.wind);
  if (p.wonder != null) Engine.pe_debug(s.handle, 27, p.wonder);
  if (p.lamp != null) Engine.pe_debug(s.handle, 28, p.lamp);
  if (p.gears != null) Engine.pe_debug(s.handle, 29, p.gears);
  if (p.throwB != null) Engine.pe_debug(s.handle, 30, p.throwB);
  if (p.lights != null) Engine.pe_debug(s.handle, 21, p.lights);
  if (p.clip != null) Engine.pe_debug(s.handle, 22, p.clip);
  if (p.esc != null) Engine.pe_debug(s.handle, 23, p.esc);
  for (const [c, r, st] of p.inflate ?? []) Engine.pe_debug(s.handle, 24, (c << 16) | (r << 2) | st);
  if (p.possess) {
    if (p.pos) Engine.pe_debug(s.handle, 5, (p.pos[0] << 16) | p.pos[1]);
    Engine.pe_debug(s.handle, 17, 2);
  }
  if (p.tilt != null) Engine.pe_debug(s.handle, 15, p.tilt);
  for (const c of p.grow ?? []) Engine.pe_debug(s.handle, 16, c);
  for (const [c, r, older] of p.cells ?? []) Engine.pe_debug(s.handle, 18, (c << 16) | (r << 1) | older);
  if (p.cells) stepRealmSession(s, blank(), VW, VH);
  if (p.beast) {
    Engine.pe_debug(s.handle, 5, (1 << 16) | 1);
    stepRealmSession(s, blank(), 24000, 8000);
    const e = s.world.enemies.find((x) => x.kind === p.beast);
    if (e) {
      Engine.pe_debug(s.handle, 5, ((Math.floor(e.x / 32) - 4) << 16) | Math.round((e.y + e.h) / 32));
      for (let f = 0; f < 20; f++) stepRealmSession(s, blank(), VW, VH);
    }
    const info = beastInfo(p.beast);
    toastFor = { tag: 'BESTIARY: ', title: info?.name ?? p.beast, desc: 'New species. See its page on the title screen', t: 150, sprite: beastSprite(p.beast) };
  }
  if (p.gong) {
    Engine.pe_debug(s.handle, 10, 0);
    Engine.pe_debug(s.handle, 5, (Math.floor(s.world.gongX / 32) << 16) | Math.round(s.world.gongY / 32));
    for (let f = 0; f < 20; f++) stepRealmSession(s, blank(), VW, VH);
  }
  if (p.sand != null) Engine.pe_debug(s.handle, 12, p.sand);
  for (const [inp, n] of p.actions ?? []) for (let f = 0; f < n; f++) stepRealmSession(s, blank(inp), VW, VH);
  if (p.paper != null) Engine.pe_debug(s.handle, 11, p.paper);
  if (p.until) for (let f = 0; f < 900 && !p.until(s.world); f++) {
    s.world.player.invuln = 99;
    const g = s.world.guardian;
    if (p.chaseDuke && g) Engine.pe_debug(s.handle, 5, (Math.floor((g.x + g.w / 2) / 32) << 16) | Math.min(72, Math.round((g.y + g.h * 0.75) / 32)));
    if (p.rotUnder && g && g.state === 0 && f > 30) {
      const gx = (g.x + g.w / 2) / 32;
      if (gx > 238.6 && gx < 243.4) Engine.pe_debug(s.handle, 18, (240 << 16) | (66 << 1) | 1);
    }
    if (p.growUnder && g && g.state === 0 && f > 30) {
      const c = p.growUnder.find((col) => (col + 0.5) * 32 > g.x + 8 && (col + 0.5) * 32 < g.x + g.w - 8);
      if (c !== undefined) Engine.pe_debug(s.handle, 16, c);
    }
    stepRealmSession(s, blank(p.auto ? p.auto(s.world) : {}), VW, VH);
  }
  if (p.chaseDuke) {
    const g = s.world.guardian!;
    let side = Math.floor((g.x + g.w / 2) / 32) - 4;
    if ([248, 249, 260, 261].includes(side)) side -= 2;
    Engine.pe_debug(s.handle, 5, (side << 16) | 72);
    for (let f = 0; f < 4; f++) stepRealmSession(s, blank(), VW, VH);
    stepRealmSession(s, blank({ fire: true }), VW, VH);
  }
  if (p.fish) {
    const spot = s.world.fishingSpots[0];
    Engine.pe_debug(s.handle, 5, (Math.floor(spot.x / 32) << 16) | Math.round(spot.y / 32));
    for (let f = 0; f < 10; f++) stepRealmSession(s, blank(), VW, VH);
    stepRealmSession(s, blank({ fire: true }), VW, VH);
  }
  if (p.hook) {
    const w = s.world;
    const at = (c: number, r: number) => w.tiles[r * w.cols + c];
    let done = false;
    for (let i = 0; i < w.tiles.length && !done; i++) {
      if (w.tiles[i] !== 29) continue;
      const c = i % w.cols;
      const r = Math.floor(i / w.cols);
      for (let g = r + 2; g <= r + 5 && !done; g++) {
        if (at(c - 2, g) === 0 || at(c - 2, g - 1) !== 0 || at(c - 2, g - 2) !== 0) continue;
        Engine.pe_debug(s.handle, 5, ((c - 2) << 16) | g);
        for (let f = 0; f < 10; f++) stepRealmSession(s, blank(), VW, VH);
        stepRealmSession(s, blank({ fire: true }), VW, VH);
        done = w.player.hooked;
      }
    }
    for (let f = 0; f < 22 && w.player.hooked; f++) stepRealmSession(s, blank({ right: true }), VW, VH);
    w.player.invuln = 0;
  }
  if (p.home) {
    const hm = p.home;
    for (const [slot, id] of hm.place) Engine.pe_debug(s.handle, 19, hm.house | (slot << 8) | ((id + 1) << 16));
    Engine.pe_debug(s.handle, 19, hm.house);
    for (let f = 0; f < 4; f++) stepRealmSession(s, blank(), VW, VH);
    const g = s.world.home?.rooms[hm.house];
    if (g) Engine.pe_debug(s.handle, 5, ((Math.floor(g.x / 32) + 1 + hm.at) << 16) | Math.round(g.floorY / 32));
    for (let f = 0; f < 50; f++) stepRealmSession(s, blank(), VW, VH);
  }
  if (p.companion) Engine.pe_debug(s.handle, 6, 0);
  s.world.introTimer = p.intro ? 150 : 0;
  if (p.companion) for (let f = 0; f < 40; f++) {
    stepRealmSession(s, blank({ right: f > 20 }), VW, VH);
    s.world.introTimer = 0;
  }
  if (p.outfitToast) toastFor = { tag: 'WARDROBE: ', title: outfitById(p.outfit).name, desc: 'New outfit. Put it on in the Wardrobe on the title screen', t: 150, outfit: p.outfit };
  else if (!p.beast) toastFor = p.toast ? { title: 'Under the Stars', desc: 'Explore Deep Roots at night', t: 90 } : null;
  if (p.swing) Engine.pe_debug(s.handle, 25, p.swing);
  for (let f = 0; f < p.frames; f++) stepRealmSession(s, blank(f < p.frames - 10 ? p.input : {}), VW, VH);
  shot(p.name, s.world);
}

// 3.19: lámina con todas las especies del Bestiario y los guardianes
function bestiarySheet(): void {
  const W = 780;
  const H = 360;
  const scale = 1.5;
  const surface = Skia.Surface.MakeOffscreen(Math.round(W * scale), Math.round(H * scale))!;
  const c = surface.getCanvas();
  c.scale(scale, scale);
  const tf = fontData ? Skia.Typeface.MakeFreeTypeFaceFromData(Skia.Data.fromBytes(fontData)) : null;
  const font = tf ? Skia.Font(tf, 16) : null;
  const paint = Skia.Paint();
  const label = (txt: string, x: number, y: number, hex: string, size: number) => {
    if (!font) return;
    c.save();
    c.translate(x, y);
    c.scale(size, size);
    paint.setColor(Skia.Color(hex));
    c.drawText(txt, 0, 0, paint, font);
    c.restore();
  };
  const box = (x: number, y: number, w: number, h: number, fill: string, border: string) => {
    paint.setColor(Skia.Color(fill));
    c.drawRRect(Skia.RRectXY(Skia.XYWHRect(x, y, w, h), 5, 5), paint);
    const st = Skia.Paint();
    st.setStyle(1);
    st.setStrokeWidth(1);
    st.setColor(Skia.Color(border));
    c.drawRRect(Skia.RRectXY(Skia.XYWHRect(x, y, w, h), 5, 5), st);
  };
  const a = getRenderAssets();
  const sprite = (name: string, cx: number, cy: number, maxH: number, maxW = maxH * 2) => {
    const f = a.frames.get(name);
    if (!f) return;
    const k = Math.min(2, maxW / f.w, maxH / f.h);
    c.drawImageRectOptions(a.atlas, f.src, Skia.XYWHRect(cx - (f.w * k) / 2, cy - (f.h * k) / 2, f.w * k, f.h * k), a.sampling.filter, a.sampling.mipmap, a.spritePaint);
  };
  paint.setColor(Skia.Color('#0f172a'));
  c.drawRect(Skia.XYWHRect(0, 0, W, H), paint);
  label('BESTIARY', 14, 24, '#86efac', 0.9);
  label(`${BEASTS.length} SPECIES AND ${GUARDIANS.length} GUARDIANS`, 180, 22, '#94a3b8', 0.42);
  const cols = Math.ceil(BEASTS.length / 4);
  const cw = Math.floor((W - 28 - (cols - 1) * 2) / cols);
  const ch = 56;
  BEASTS.forEach((b, i) => {
    const x = 14 + (i % cols) * (cw + 2);
    const y = 34 + Math.floor(i / cols) * (ch + 3);
    box(x, y, cw, ch, 'rgba(20, 83, 45, 0.5)', '#4ade80');
    sprite(beastSprite(b.kind), x + cw / 2, y + 20, 30);
    // Nombre en una o dos líneas
    // Corta el nombre en líneas que quepan en la tarjeta (cada letra mide
    // unos 22 px por unidad de tamaño); si no cabe en dos, achica la letra
    const wrap = (size: number) => {
      const max = Math.floor((cw - 8) / (22 * size));
      const out: string[] = [''];
      for (const wd of b.name.split(' ')) {
        const cur = out[out.length - 1];
        if (cur && (cur + ' ' + wd).length > max) out.push(wd);
        else out[out.length - 1] = cur ? cur + ' ' + wd : wd;
      }
      return out;
    };
    let size = 0.31;
    let lines = wrap(size);
    if (lines.length > 2) {
      size = 0.26;
      lines = wrap(size);
    }
    lines.slice(0, 2).forEach((ln, k) => label(ln, x + 4, y + (lines.length > 1 ? 44 : 51) + k * 8, '#f0fdf4', Math.min(size, (cw - 8) / (ln.length * 22))));
    label(REALM_METAS[b.realms[0]].code, x + cw - (REALM_METAS[b.realms[0]].code.length > 3 ? 23 : 18), y + 9, '#64748b', 0.24);
  });
  const gy = 34 + 4 * (ch + 3) + 4;
  const gw = (W - 28 - (GUARDIANS.length - 1) * 2) / GUARDIANS.length;
  GUARDIANS.forEach((g, i) => {
    const x = 14 + i * (gw + 2);
    box(x, gy, gw, 80, 'rgba(113, 63, 18, 0.55)', '#facc15');
    sprite(g.sprite, x + gw / 2, gy + 34, 58, gw - 6);
    label(REALM_METAS[g.realm].code, x + 4, gy + 75, '#fde68a', 0.28);
  });
  surface.flush();
  writeFileSync('preview/bestiary_sheet.png', Buffer.from(surface.makeImageSnapshot().encodeToBytes()));
  console.log('preview/bestiary_sheet.png');
}
if (!only || 'bestiary_sheet'.includes(only)) bestiarySheet();
setPlayerOutfit('clasico');

// Wardrobe: every outfit, in rows of 9 (the last row centered)
function wardrobeSheet(): void {
  const W = 780;
  const H = 360;
  const scale = 1.5;
  const surface = Skia.Surface.MakeOffscreen(Math.round(W * scale), Math.round(H * scale))!;
  const c = surface.getCanvas();
  c.scale(scale, scale);
  const tf = fontData ? Skia.Typeface.MakeFreeTypeFaceFromData(Skia.Data.fromBytes(fontData)) : null;
  const font = tf ? Skia.Font(tf, 16) : null;
  const paint = Skia.Paint();
  const label = (txt: string, x: number, y: number, hex: string, size: number) => {
    if (!font) return;
    c.save();
    c.translate(x, y);
    c.scale(size, size);
    paint.setColor(Skia.Color(hex));
    c.drawText(txt, 0, 0, paint, font);
    c.restore();
  };
  const a = getRenderAssets();
  paint.setColor(Skia.Color('#0f172a'));
  c.drawRect(Skia.XYWHRect(0, 0, W, H), paint);
  label('WARDROBE', 14, 26, '#f9a8d4', 0.9);
  label(`${OUTFITS.length} OUTFITS: ONE PER REALM AND 4 SPECIALS`, 196, 24, '#94a3b8', 0.42);
  const cols = 9;
  const rows = Math.ceil(OUTFITS.length / cols);
  const cw = Math.floor((W - 28 - (cols - 1) * 3) / cols);
  const ch = Math.floor((H - 46 - (rows - 1) * 6) / rows);
  OUTFITS.forEach((o, i) => {
    const row = Math.floor(i / cols);
    const inRow = Math.min(cols, OUTFITS.length - row * cols);
    const x = 14 + (i % cols) * (cw + 3) + Math.floor(((cols - inRow) * (cw + 3)) / 2);
    const y = 40 + row * (ch + 6);
    const st = Skia.Paint();
    paint.setColor(Skia.Color(o.realm >= 0 || o.id === 'clasico' ? 'rgba(30, 41, 59, 0.9)' : 'rgba(131, 24, 67, 0.55)'));
    c.drawRRect(Skia.RRectXY(Skia.XYWHRect(x, y, cw, ch), 6, 6), paint);
    st.setStyle(1);
    st.setStrokeWidth(1);
    st.setColor(Skia.Color(o.realm >= 0 ? REALM_METAS[o.realm].accent : '#f472b6'));
    c.drawRRect(Skia.RRectXY(Skia.XYWHRect(x, y, cw, ch), 6, 6), st);
    const img = outfitImage(o.id);
    const k = Math.min(4, Math.floor((ch - 46) / img.h));
    c.drawImageRectOptions(img.image, Skia.XYWHRect(0, 0, img.w, img.h), Skia.XYWHRect(x + (cw - img.w * k) / 2, y + 6, img.w * k, img.h * k), a.sampling.filter, a.sampling.mipmap, a.spritePaint);
    const ty = y + 10 + img.h * k;
    const words = o.name.split(' ');
    const lines: string[] = [''];
    for (const wd of words) {
      const cur = lines[lines.length - 1];
      if (cur && (cur + ' ' + wd).length > 11) lines.push(wd);
      else lines[lines.length - 1] = cur ? cur + ' ' + wd : wd;
    }
    lines.slice(0, 2).forEach((ln, j) => label(ln, x + 4, ty + j * 9, '#fdf2f8', Math.min(0.32, (cw - 8) / (ln.length * 16))));
    label(o.realm >= 0 ? REALM_METAS[o.realm].code : o.id === 'clasico' ? 'STARTER' : 'SPECIAL', x + 4, y + ch - 7, o.realm >= 0 ? '#94a3b8' : '#f9a8d4', 0.28);
  });
  surface.flush();
  writeFileSync('preview/wardrobe_sheet.png', Buffer.from(surface.makeImageSnapshot().encodeToBytes()));
  console.log('preview/wardrobe_sheet.png');
}
if (!only || 'wardrobe_sheet'.includes(only)) wardrobeSheet();
