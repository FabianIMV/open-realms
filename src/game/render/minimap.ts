// ============================================================================
// Minimapa con niebla de guerra: imagen de 1 px por tile, regenerada sólo
// cuando cambian los tiles o lo explorado, unas pocas filas por cuadro.
// ============================================================================

import { AlphaType, ColorType, Skia, type SkImage } from '@shopify/react-native-skia';
import { EXPLORE_CELL, T, type RealmView } from '../types';

const TILE_RGB: Record<number, [number, number, number]> = {
  [T.DIRT]: [120, 78, 40],
  [T.GRASS]: [76, 196, 90],
  [T.STONE]: [110, 118, 132],
  [T.BEDROCK]: [40, 44, 58],
  [T.ORE]: [200, 160, 60],
  [T.CRYSTAL]: [168, 101, 240],
  [T.NIGHT_PLAT]: [200, 180, 80],
  [T.VINE]: [60, 160, 70],
  [T.CLOUD]: [230, 238, 248],
  [T.ROCK]: [110, 92, 140],
  [T.WATER]: [40, 120, 210],
  [T.MAGNET_RED]: [232, 67, 63],
  [T.MAGNET_BLUE]: [63, 123, 230],
  [T.SPIKES]: [200, 200, 210],
  [T.METAL]: [90, 104, 130],
  [T.PLANK]: [200, 140, 80],
  [T.CORAL]: [217, 70, 122],
  [T.INK_SEA]: [122, 31, 134],
  [T.ROOT]: [130, 80, 40],
  [T.MUSHROOM]: [232, 67, 63],
  [T.CRACKED]: [140, 148, 160],
  [T.LEAVES]: [50, 140, 60],
  [T.SAND]: [233, 196, 143],
  [T.BRICK]: [160, 88, 58],
  [T.GLASS]: [160, 230, 250],
  [T.PIPE]: [47, 143, 111],
  [T.KELP]: [40, 130, 120],
  [T.BUILT]: [242, 176, 74],
  [T.ANCHOR]: [255, 216, 77],
  [T.MARBLE]: [226, 222, 238],
  [T.CLOUD_SEA]: [190, 182, 226],
  [T.CRUMBLE]: [170, 162, 205],
  [T.BRASS]: [209, 154, 28],
  [T.PLATE]: [255, 216, 77],
  [T.GATE]: [120, 90, 60],
  [T.BELT_R]: [91, 101, 119],
  [T.BELT_L]: [91, 101, 119],
  [T.BEAT_RED]: [232, 67, 63],
  [T.BEAT_BLUE]: [63, 123, 230],
  [T.DRUM]: [232, 67, 63],
  [T.PIANO]: [247, 244, 236],
  [T.BELL]: [255, 216, 77],
  [T.ICE]: [127, 211, 242],
  [T.SNOW]: [238, 246, 255],
  [T.FROZEN]: [166, 228, 247],
  [T.ICE_WALL]: [59, 143, 208],
  [T.BRAZIER]: [251, 146, 60],
  [T.LAVA]: [255, 122, 18],
  [T.VEIN]: [196, 140, 92],
  [T.GEM_VEIN]: [80, 214, 186],
  [T.MIRROR]: [196, 210, 255],
  [T.SOAP]: [244, 170, 206],
  [T.VENT]: [124, 143, 176],
  [T.LUMEN]: [253, 211, 77],
  [T.LUMEN_OFF]: [120, 96, 52],
  [T.UMBRA]: [52, 36, 92],
  [T.RATONERA]: [161, 98, 7],
  [T.HOJA]: [74, 222, 128],
  [T.GALLETA]: [224, 164, 88],
  [T.ZARZA]: [63, 98, 18],
  [T.GRAV_PAD]: [167, 139, 250],
  [T.METEOR]: [120, 72, 52],
  [T.QUARTZ]: [165, 243, 252],
  [T.DOME]: [148, 163, 184],
  [T.PAPER]: [250, 250, 245],
  [T.CARDBOARD]: [200, 149, 92],
  [T.FOLD]: [253, 230, 138],
  [T.DUNE]: [251, 191, 36],
  [T.QUICKSAND]: [146, 98, 50],
  [T.SANDSTONE]: [194, 120, 70],
  [T.PILLOW]: [237, 233, 254],
  [T.NIGHTMARE]: [91, 33, 182],
  [T.DREAM_FLOWER]: [244, 114, 182],
  [T.DOZE]: [224, 231, 255],
  [T.FUSE]: [202, 138, 4],
  [T.FUSE_LIT]: [249, 115, 22],
  [T.POWDER]: [180, 83, 9],
  [T.MORTAR]: [71, 85, 105],
  [T.EMBER]: [251, 146, 60],
  [T.TENT]: [220, 38, 38],
  [T.RAIL]: [148, 163, 184],
  [T.SWITCH]: [34, 197, 94],
  [T.SWITCH_UP]: [239, 68, 68],
  [T.BUMPER]: [220, 38, 38],
  [T.COAL]: [39, 39, 42],
  [T.LAID_RAIL]: [226, 232, 240],
  [T.TRESTLE]: [124, 74, 30],
  [T.RAFT]: [180, 83, 9],
  [T.CLAM]: [167, 139, 250],
  [T.CLAM_OPEN]: [196, 181, 253],
  [T.HULL]: [68, 64, 60],
  [T.BUD]: [74, 160, 90],
  [T.BLOOM]: [244, 114, 182],
  [T.CANOPY]: [34, 140, 60],
  [T.BOUGH]: [120, 90, 60],
  [T.LEAF_PILE]: [234, 120, 30],
  [T.BARK]: [100, 70, 40],
  [T.GIFT]: [236, 72, 153],
  [T.GINGER]: [180, 100, 50],
  [T.BAMBOO]: [74, 160, 64],
  [T.SHOOT]: [134, 214, 96],
  [T.BRIDGE]: [190, 170, 90],
  [T.HAUNTED]: [110, 80, 160],
  [T.SPIRIT]: [134, 239, 172],
  [T.HEAVY_PLATE]: [150, 150, 160],
  [T.HEAVY_DOWN]: [110, 110, 120],
  [T.IRON_GATE]: [90, 96, 110],
  [T.GATE_UP]: [60, 60, 70],
  [T.RUIN]: [200, 160, 100],
  [T.RUBBLE]: [150, 120, 80],
  [T.PLANKS]: [176, 120, 64],
  [T.ROTTEN]: [96, 72, 48],
  [T.SAPLING]: [120, 200, 90],
  [T.TRUNK]: [120, 84, 50],
  [T.CROWN]: [74, 170, 70],
  [T.FOSSIL]: [170, 160, 140],
  [T.CHECKER]: [244, 190, 220],
  [T.DREAM_FAINT]: [120, 100, 150],
  [T.DREAM_SOLID]: [196, 181, 253],
  [T.WAKE_SOLID]: [134, 220, 170],
  [T.WAKE_FAINT]: [90, 130, 110],
  [T.CARPET]: [176, 160, 118],
  [T.HALL_WALL]: [214, 196, 110],
  [T.SEAM]: [200, 182, 100],
  [T.SEAM_OPEN]: [120, 110, 70],
  [T.CABINET]: [150, 156, 150],
  [T.POOL_TILE]: [226, 236, 240],
  [T.GLITCH_GROUND]: [124, 92, 196],
  [T.MISSING]: [217, 70, 239],
  [T.DATA_BRICK]: [56, 189, 248],
  [T.BOUNCE_BYTE]: [74, 222, 128],
  [T.HEAVY_BYTE]: [148, 163, 184],
  [T.PASTE_BRICK]: [125, 211, 252],
  [T.PASTE_BOUNCE]: [134, 239, 172],
  [T.PASTE_HEAVY]: [203, 213, 225],
  [T.STATIC]: [160, 160, 170],
  [T.BYTE_PLATE]: [250, 204, 21],
  [T.PLATE_DOWN]: [161, 98, 7],
  [T.GLITCH_GATE]: [236, 72, 153],
  [T.ALTAR]: [103, 232, 249],
  [T.PLAZA_FLOOR]: [226, 232, 240],
  [T.PLAZA_WALL]: [249, 168, 212],
  [T.ESC_UR]: [45, 212, 191],
  [T.ESC_UL]: [45, 212, 191],
  [T.ESC_DR]: [45, 212, 191],
  [T.ESC_DL]: [45, 212, 191],
  [T.WALK_R]: [94, 234, 212],
  [T.WALK_L]: [94, 234, 212],
  [T.SHUTTER]: [148, 163, 184],
  [T.CART_PLATE]: [250, 204, 21],
  [T.CART_PLATE_DOWN]: [161, 98, 7],
  [T.FAIR_FLOOR]: [192, 132, 87],
  [T.FAIR_WALL]: [239, 68, 68],
  [T.PUFF_FLAT]: [127, 29, 29],
  [T.PUFF_SOFT]: [239, 68, 68],
  [T.PUFF_TAUT]: [254, 202, 202],
  [T.DOME_FLAT]: [30, 58, 138],
  [T.DOME_SOFT]: [59, 130, 246],
  [T.DOME_TAUT]: [191, 219, 254],
  [T.TUBE_FLAT]: [20, 83, 45],
  [T.TUBE_SOFT]: [34, 197, 94],
  [T.TUBE_TAUT]: [187, 247, 208],
  [T.BALL_PIT]: [250, 204, 21],
  [T.FLIP_FLOOR]: [34, 211, 238],
  [T.FLIP_WALL]: [49, 46, 129],
  [T.FLIP_RAIL]: [203, 213, 225],
  [T.DROP_TARGET]: [244, 114, 182],
  [T.FLIP_GATE]: [250, 204, 21],
  [T.SAIL_WEST]: [236, 226, 200],
  [T.SAIL_EAST]: [236, 226, 200],
  [T.UPDRAFT]: [150, 160, 170],
  [T.STAGE_FLOOR]: [160, 105, 58],
  [T.STAGE_WALL]: [31, 27, 36],
  [T.PROP]: [216, 183, 125],
  [T.SHADOW]: [76, 61, 120],
  [T.SCREEN]: [255, 247, 214],
  [T.SCREEN_DARK]: [46, 37, 80],
  [T.FOUNDRY_FLOOR]: [107, 114, 128],
  [T.FOUNDRY_WALL]: [63, 42, 36],
  [T.HUB]: [212, 160, 23],
  [T.ARM]: [156, 163, 175],
  [T.SAVANNA_GRASS]: [234, 179, 8],
  [T.SAVANNA_DIRT]: [180, 83, 9],
  [T.TOTEM]: [124, 74, 38],
  [T.TOTEM_LIT]: [250, 204, 21],
  [T.REED_GATE]: [163, 163, 74],
  [T.DECK]: [160, 105, 58],
  [T.COMB_FLOOR]: [245, 158, 11],
  [T.WAX_WALL]: [245, 224, 160],
  [T.HONEY_WALL]: [217, 119, 6],
  [T.SWARM]: [250, 204, 21],
  [T.HIVE_VALVE]: [180, 83, 9],
  [T.HIVE_FULL]: [253, 224, 71],
  [T.WAX_GATE]: [180, 110, 20],
  [T.CORAL_ROCK]: [30, 58, 76],
  [T.REEF_SAND]: [56, 189, 218],
  [T.GEYSER_VENT]: [148, 163, 184],
  [T.GEYSER_PLUME]: [103, 232, 249],
  [T.BRITTLE_CORAL]: [251, 113, 133],
  [T.TURBINE]: [148, 163, 184],
  [T.TURBINE_ON]: [34, 211, 238],
  [T.REEF_GATE]: [225, 29, 72],
  [T.CITADEL_STONE]: [203, 213, 225],
  [T.RUBY_ON]: [244, 63, 94],
  [T.EMERALD_ON]: [16, 185, 129],
  [T.SAPPHIRE_ON]: [59, 130, 246],
  [T.PRISM_LOCK]: [168, 85, 247],
  [T.PRISM_LIT]: [250, 204, 21],
  [T.CRYSTAL_GATE]: [192, 132, 252],
  [T.CELLAR_STONE]: [51, 65, 85],
  [T.CELLAR_FLOOR]: [100, 116, 139],
  [T.ACID_POOL]: [52, 211, 153],
  [T.SALT_CRUST]: [254, 243, 199],
  [T.CAULDRON]: [180, 83, 9],
  [T.CAULDRON_LIT]: [251, 191, 36],
  [T.RUNE_GATE]: [139, 92, 246],
  [T.REALM_TOP]: [140, 190, 120],
  [T.REALM_WALL]: [176, 98, 90],
  [T.REALM_SEA]: [92, 72, 170],
  [T.LOCK]: [250, 204, 21],
  [T.LOCK_LIT]: [74, 222, 128],
  [T.LOCK_GATE]: [226, 232, 240],
  [T.KNIT]: [255, 138, 92],
  [T.SCARF]: [255, 93, 108],
  [T.PEG]: [201, 138, 74],
  [T.LOOSE]: [255, 224, 138],
  [T.SLOT]: [226, 176, 74],
  [T.BOULDER]: [122, 94, 76],
};

/** Con el Detector de Vetas (3.11) las vetas brillan aunque la zona no esté explorada. */
const SENSE_RGB: Record<number, [number, number, number]> = {
  [T.VEIN]: [255, 186, 84],
  [T.GEM_VEIN]: [120, 255, 226],
};

interface Cache {
  /** World the image is of, and its state when the painting started */
  world: RealmView;
  key: string;
  image: SkImage | null;
  pixels: Uint8Array;
  /** Next row to paint, and the state it is being painted with (-1: done) */
  row: number;
  painting: string;
}
let cache: Cache | null = null;
/** The map is painted again in about half a second, a few rows per frame:
 *  all at once, the game stuttered while the blocks were breaking */
const REPAINT_FRAMES = 30;

export function minimapPixels(w: RealmView, out?: Uint8Array, from = 0, to = w.mapRows): Uint8Array {
  // 3.32: only the realm's rows (R-1 keeps its houses' rooms under them)
  const px = out ?? new Uint8Array(w.cols * w.mapRows * 4);
  const sensing = w.upgrades.veinSense;
  for (let r = from; r < to; r++) {
    const er = Math.floor(r / EXPLORE_CELL);
    for (let c = 0; c < w.cols; c++) {
      const i = (r * w.cols + c) * 4;
      const seen = w.explored[er * w.exploredCols + Math.floor(c / EXPLORE_CELL)] > 0;
      const sense = sensing ? SENSE_RGB[w.tiles[r * w.cols + c]] : undefined;
      if (sense) {
        px[i] = sense[0];
        px[i + 1] = sense[1];
        px[i + 2] = sense[2];
        px[i + 3] = 255;
        continue;
      }
      if (!seen) {
        px[i] = 8;
        px[i + 1] = 10;
        px[i + 2] = 20;
        px[i + 3] = 235;
        continue;
      }
      const t = w.tiles[r * w.cols + c];
      const rgb = TILE_RGB[t];
      if (rgb) {
        px[i] = rgb[0];
        px[i + 1] = rgb[1];
        px[i + 2] = rgb[2];
        px[i + 3] = 255;
      } else {
        const under = r > w.surface[c];
        px[i] = under ? 46 : 30;
        px[i + 1] = under ? 32 : 52;
        px[i + 2] = under ? 22 : 90;
        px[i + 3] = 230;
      }
    }
  }
  return px;
}

function makeImage(w: RealmView, pixels: Uint8Array): SkImage | null {
  const data = Skia.Data.fromBytes(pixels);
  const image = Skia.Image.MakeImage({ width: w.cols, height: w.mapRows, colorType: ColorType.RGBA_8888, alphaType: AlphaType.Unpremul }, data, w.cols * 4);
  data.dispose();
  return image;
}

export function getMinimap(w: RealmView): SkImage | null {
  const key = `${w.tileVersion}:${w.exploredVersion}:${w.upgrades.veinSense ? 1 : 0}`;
  if (!cache || cache.world !== w) {
    cache?.image?.dispose();
    const pixels = minimapPixels(w);
    cache = { world: w, key, image: makeImage(w, pixels), pixels, row: -1, painting: '' };
    return cache.image;
  }
  if (cache.row < 0) {
    if (cache.key === key) return cache.image;
    cache.row = 0;
    cache.painting = key;
  }
  const to = Math.min(w.mapRows, cache.row + Math.ceil(w.mapRows / REPAINT_FRAMES));
  minimapPixels(w, cache.pixels, cache.row, to);
  cache.row = to;
  if (to >= w.mapRows) {
    // The pictures already drawn keep their own hold of the old image
    const old = cache.image;
    cache.image = makeImage(w, cache.pixels) ?? old;
    if (cache.image !== old) old?.dispose();
    cache.key = cache.painting;
    cache.row = -1;
  }
  return cache.image;
}
