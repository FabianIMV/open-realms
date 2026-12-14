// ============================================================================
// 3.32: art for the inside of the houses (Root Village; 3.33: every realm), drawn in code
// (pixel-art): 16 pieces of furniture, 6 wallpapers, 4 floors, the timber of
// the walls, the door out and the pattern book on its stand.
// ============================================================================

import { hash2, hex, mix, PixelCanvas, shade, type RGBA } from './pixels';
import { PAL } from './palette';
import type { ClockSprite } from './clockArt';
import { HOUSE_THEMES } from './houseThemes';

const K = PAL.k;
const WHITE = hex('#ffffff');
const WOOD = hex('#a0632f');
const WOOD_L = hex('#c98b4e');
const WOOD_D = hex('#6b3d1c');
const WOOD_DD = hex('#4a2812');
const OAK = hex('#d4a066');
const OAK_L = hex('#e8c08c');
const OAK_D = hex('#a87440');
const RED = hex('#dc4a4a');
const RED_L = hex('#f08a7a');
const RED_D = hex('#9b2c2c');
const BLUE = hex('#4a7fd6');
const BLUE_L = hex('#8ab4f0');
const BLUE_D = hex('#2c4f9b');
const GREEN = hex('#4caf50');
const GREEN_L = hex('#8bd48e');
const GREEN_D = hex('#2e7031');
const GOLD = hex('#f5c542');
const GOLD_L = hex('#fde68a');
const GOLD_D = hex('#b7861f');
const CREAM = hex('#fff4d6');
const CREAM_D = hex('#e9d6a8');
const CLAY = hex('#c8623a');
const CLAY_D = hex('#8a3d22');
const IRON = hex('#4b5563');
const IRON_L = hex('#9ca3af');
const IRON_D = hex('#1f2937');
const GLASS = hex('#bfe8ff', 200);
const WATER = hex('#5ab8f0', 220);
const PURPLE = hex('#8b5cf6');
const PURPLE_D = hex('#5b3aa8');
const PINK = hex('#f9a8d4');

/** Furniture ids (as the engine saves them) and their sprite names */
export const HOME_SPRITES: Record<number, string> = {
  1: 'hm_bed',
  2: 'hm_rug',
  3: 'hm_table',
  4: 'hm_chair',
  5: 'hm_plant',
  6: 'hm_bookshelf',
  7: 'hm_lamp',
  8: 'hm_armchair',
  9: 'hm_stove',
  10: 'hm_wardrobe',
  11: 'hm_fishbowl',
  12: 'hm_musicbox',
  13: 'hm_painting',
  14: 'hm_clock',
  15: 'hm_banner',
  16: 'hm_trophies',
};

export const WALLPAPER_COUNT = 6;
export const FLOOR_COUNT = 4;

function bed(): PixelCanvas {
  const pc = new PixelCanvas(32, 17);
  // Headboard on the left, footboard on the right
  pc.rect(0, 1, 4, 16, WOOD);
  pc.rect(1, 1, 2, 15, WOOD_L);
  pc.rect(0, 0, 4, 1, WOOD_D);
  pc.rect(28, 6, 4, 11, WOOD);
  pc.rect(29, 6, 2, 10, WOOD_L);
  // Mattress and quilt with a patchwork pattern
  pc.rect(4, 8, 24, 5, CREAM);
  for (let x = 9; x < 28; x++) {
    for (let y = 7; y < 13; y++) {
      const patch = (Math.floor((x - 9) / 4) + Math.floor((y - 7) / 3)) % 2 === 0;
      pc.set(x, y, patch ? BLUE : BLUE_L);
    }
  }
  pc.rect(9, 7, 19, 1, BLUE_L);
  pc.rect(9, 12, 19, 1, BLUE_D);
  // Pillow
  pc.rect(4, 5, 6, 4, WHITE);
  pc.rect(4, 8, 6, 1, CREAM_D);
  // Frame and legs
  pc.rect(4, 13, 24, 2, WOOD_D);
  pc.rect(4, 15, 2, 2, WOOD_DD);
  pc.rect(26, 15, 2, 2, WOOD_DD);
  pc.outline(K);
  return pc;
}

function rug(): PixelCanvas {
  const pc = new PixelCanvas(34, 4);
  for (let x = 2; x < 32; x++) {
    for (let y = 0; y < 3; y++) {
      const edge = x < 4 || x > 29 || y === 0 || y === 2;
      pc.set(x, y, edge ? RED_D : (x + y) % 4 < 2 ? RED : GOLD);
    }
  }
  // Fringe
  for (let y = 0; y < 3; y += 2) {
    pc.set(0, y, CREAM);
    pc.set(1, y, CREAM);
    pc.set(32, y, CREAM);
    pc.set(33, y, CREAM);
  }
  pc.rect(2, 3, 30, 1, shade(RED_D, 0.6));
  return pc;
}

function table(): PixelCanvas {
  const pc = new PixelCanvas(26, 15);
  // Tablecloth over the top, a cup and a small vase
  pc.rect(0, 5, 26, 3, OAK);
  pc.rect(0, 5, 26, 1, OAK_L);
  pc.rect(3, 4, 20, 4, CREAM);
  for (let x = 3; x < 23; x += 3) pc.set(x, 7, RED);
  pc.rect(2, 8, 3, 7, OAK_D);
  pc.rect(21, 8, 3, 7, OAK_D);
  pc.rect(5, 8, 16, 1, OAK_D);
  pc.rect(6, 1, 3, 3, WHITE);
  pc.set(9, 2, WHITE);
  pc.rect(16, 1, 3, 3, BLUE);
  pc.set(17, 0, PINK);
  pc.set(16, 0, GREEN);
  pc.outline(K);
  return pc;
}

function chair(): PixelCanvas {
  const pc = new PixelCanvas(13, 19);
  pc.rect(1, 0, 3, 19, WOOD);
  pc.rect(2, 0, 1, 18, WOOD_L);
  for (let y = 2; y < 9; y += 3) pc.rect(4, y, 6, 1, WOOD_D);
  pc.rect(1, 10, 11, 3, WOOD);
  pc.rect(1, 10, 11, 1, WOOD_L);
  pc.rect(2, 9, 9, 1, RED);
  pc.rect(9, 13, 2, 6, WOOD_D);
  pc.outline(K);
  return pc;
}

function plant(): PixelCanvas {
  const pc = new PixelCanvas(15, 24);
  // Clay pot
  pc.rect(3, 15, 9, 2, CLAY);
  pc.rect(4, 17, 7, 7, CLAY);
  pc.rect(4, 22, 7, 2, CLAY_D);
  pc.rect(3, 15, 9, 1, hex('#e08a5e'));
  // Leaves
  const leaf = (cx: number, cy: number, r: number) => pc.disc(cx, cy, r, GREEN);
  leaf(7, 9, 4);
  leaf(4, 11, 3);
  leaf(10, 11, 3);
  leaf(7, 4, 3);
  leaf(3, 6, 2);
  leaf(11, 6, 2);
  for (let i = 0; i < 18; i++) {
    const x = Math.floor(hash2(i, 3, 7) * 13) + 1;
    const y = Math.floor(hash2(i, 9, 7) * 13) + 1;
    if (pc.alpha(x, y) > 0) pc.set(x, y, hash2(i, 1, 2) > 0.5 ? GREEN_L : GREEN_D);
  }
  pc.line(7, 10, 7, 15, GREEN_D);
  pc.outline(K);
  return pc;
}

function bookshelf(): PixelCanvas {
  const pc = new PixelCanvas(24, 32);
  pc.rect(0, 0, 24, 32, WOOD);
  pc.rect(0, 0, 24, 2, WOOD_L);
  pc.rect(2, 2, 20, 29, WOOD_DD);
  const colors = [RED, BLUE, GREEN, GOLD, PURPLE, CREAM, RED_L, BLUE_L];
  for (let shelf = 0; shelf < 3; shelf++) {
    const y0 = 3 + shelf * 9;
    pc.rect(2, y0 + 8, 20, 1, WOOD);
    let x = 3;
    let k = shelf * 3;
    while (x < 21) {
      const bw = 2 + Math.floor(hash2(x, shelf, 4) * 2);
      const bh = 5 + Math.floor(hash2(x, shelf, 9) * 3);
      if (x + bw > 21) break;
      const c = colors[k % colors.length];
      pc.rect(x, y0 + 8 - bh, bw, bh, c);
      pc.set(x, y0 + 8 - bh + 1, shade(c, 1.3));
      x += bw + (hash2(x, shelf, 2) > 0.8 ? 1 : 0);
      k++;
    }
  }
  pc.rect(0, 30, 24, 2, WOOD_D);
  pc.outline(K);
  return pc;
}

function lamp(): PixelCanvas {
  const pc = new PixelCanvas(14, 34);
  // Lampshade, pole and base
  for (let y = 0; y < 9; y++) {
    const half = 3 + Math.floor(y / 2);
    pc.rect(7 - half, y, half * 2, 1, y < 2 ? GOLD_L : GOLD);
  }
  pc.rect(1, 8, 12, 1, GOLD_D);
  pc.rect(6, 9, 2, 22, IRON);
  pc.rect(6, 9, 1, 22, IRON_L);
  pc.rect(3, 31, 8, 3, IRON_D);
  pc.rect(4, 31, 6, 1, IRON);
  pc.outline(K);
  return pc;
}

function armchair(): PixelCanvas {
  const pc = new PixelCanvas(22, 19);
  // Big round back, arms and a cushion
  pc.rect(2, 0, 18, 12, GREEN);
  pc.rect(3, 1, 16, 2, GREEN_L);
  pc.rect(0, 7, 4, 9, GREEN_D);
  pc.rect(18, 7, 4, 9, GREEN_D);
  pc.rect(0, 7, 4, 1, GREEN);
  pc.rect(18, 7, 4, 1, GREEN);
  pc.rect(4, 11, 14, 4, GREEN_L);
  pc.rect(4, 14, 14, 2, GREEN);
  for (let x = 5; x < 18; x += 4) pc.set(x, 5, GREEN_D);
  pc.rect(1, 16, 2, 3, WOOD_D);
  pc.rect(19, 16, 2, 3, WOOD_D);
  pc.outline(K);
  return pc;
}

function stove(): PixelCanvas {
  const pc = new PixelCanvas(20, 30);
  // Pipe up to the ceiling's edge, cast-iron body with a fire window
  pc.rect(12, 0, 4, 10, IRON);
  pc.rect(12, 0, 1, 10, IRON_L);
  pc.rect(1, 10, 18, 3, IRON_D);
  pc.rect(2, 13, 16, 14, IRON);
  pc.rect(3, 13, 2, 14, IRON_L);
  pc.rect(6, 16, 8, 7, IRON_D);
  pc.rect(7, 17, 6, 5, hex('#f97316'));
  pc.rect(8, 18, 4, 3, hex('#fde047'));
  pc.set(9, 17, hex('#fde047'));
  pc.rect(2, 27, 3, 3, IRON_D);
  pc.rect(15, 27, 3, 3, IRON_D);
  // A kettle on top
  pc.rect(3, 7, 6, 3, BLUE);
  pc.rect(4, 6, 4, 1, BLUE_L);
  pc.set(9, 8, BLUE);
  pc.outline(K);
  return pc;
}

function wardrobe(): PixelCanvas {
  const pc = new PixelCanvas(22, 36);
  pc.rect(0, 2, 22, 32, WOOD);
  pc.rect(1, 0, 20, 3, WOOD_D);
  pc.rect(0, 2, 22, 1, WOOD_L);
  // Two doors with carved panels and knobs
  pc.rect(2, 4, 8, 28, WOOD_L);
  pc.rect(12, 4, 8, 28, WOOD_L);
  pc.rect(3, 6, 6, 10, WOOD);
  pc.rect(13, 6, 6, 10, WOOD);
  pc.rect(3, 19, 6, 11, WOOD);
  pc.rect(13, 19, 6, 11, WOOD);
  pc.rect(10, 4, 2, 28, WOOD_D);
  pc.set(9, 18, GOLD);
  pc.set(12, 18, GOLD);
  pc.rect(1, 34, 3, 2, WOOD_DD);
  pc.rect(18, 34, 3, 2, WOOD_DD);
  pc.outline(K);
  return pc;
}

function fishbowl(): PixelCanvas {
  const pc = new PixelCanvas(16, 24);
  // A round bowl on a little wooden stand, with a fish
  pc.disc(8, 7, 6.5, GLASS);
  for (let y = 4; y < 14; y++) for (let x = 1; x < 16; x++) if (pc.alpha(x, y) > 0) pc.set(x, y, WATER);
  pc.rect(5, 0, 7, 2, GLASS);
  pc.set(4, 3, WHITE);
  pc.set(5, 2, WHITE);
  pc.rect(7, 8, 3, 2, hex('#fb923c'));
  pc.set(10, 9, hex('#fb923c'));
  pc.set(6, 8, hex('#fdba74'));
  pc.set(8, 8, K);
  pc.set(11, 6, WHITE);
  pc.set(12, 4, WHITE);
  pc.rect(3, 14, 10, 2, WOOD);
  pc.rect(5, 16, 2, 8, WOOD_D);
  pc.rect(10, 16, 2, 8, WOOD_D);
  pc.rect(4, 20, 9, 1, WOOD);
  pc.outline(K);
  return pc;
}

function musicBox(): PixelCanvas {
  const pc = new PixelCanvas(18, 20);
  // A little stool with a music box: open lid, a tiny dancer and a crank
  pc.rect(2, 12, 14, 2, WOOD_L);
  pc.rect(3, 14, 2, 6, WOOD_D);
  pc.rect(13, 14, 2, 6, WOOD_D);
  pc.rect(4, 6, 10, 6, PURPLE);
  pc.rect(4, 6, 10, 1, hex('#a78bfa'));
  pc.rect(4, 10, 10, 1, GOLD);
  pc.rect(4, 1, 10, 2, PURPLE_D);
  pc.rect(4, 3, 1, 3, PURPLE_D);
  pc.rect(8, 2, 2, 4, PINK);
  pc.set(8, 1, CREAM);
  pc.set(9, 1, CREAM);
  pc.rect(14, 8, 3, 1, GOLD_D);
  pc.set(16, 7, GOLD_D);
  pc.outline(K);
  return pc;
}

function painting(): PixelCanvas {
  const pc = new PixelCanvas(22, 17);
  // A gilded frame around hills, a sun and the village tree
  pc.rect(0, 0, 22, 17, GOLD_D);
  pc.rect(1, 1, 20, 15, GOLD);
  pc.rect(2, 2, 18, 13, hex('#9ed8ff'));
  for (let x = 2; x < 20; x++) {
    const h = Math.round(4 + Math.sin(x * 0.5) * 2);
    pc.rect(x, 15 - h, 1, h, x % 5 === 0 ? GREEN_D : GREEN);
  }
  pc.disc(15, 5, 2, GOLD_L);
  pc.rect(6, 6, 1, 4, WOOD_D);
  pc.disc(6, 5, 2, GREEN_D);
  pc.outline(K);
  return pc;
}

function wallClock(): PixelCanvas {
  const pc = new PixelCanvas(14, 20);
  // A cuckoo clock: little roof, round face and a pendulum
  for (let y = 0; y < 4; y++) pc.rect(6 - y * 2, y, 2 + y * 4, 1, WOOD_D);
  pc.rect(1, 4, 12, 10, WOOD);
  pc.rect(1, 4, 12, 1, WOOD_L);
  pc.disc(7, 9, 3.6, CREAM);
  pc.line(7, 9, 7, 6, K);
  pc.line(7, 9, 9, 10, K);
  pc.rect(6, 14, 2, 4, GOLD_D);
  pc.disc(7, 18, 1.5, GOLD);
  pc.outline(K);
  return pc;
}

function banner(): PixelCanvas {
  const pc = new PixelCanvas(16, 26);
  // A rod and a pennant with a crown, cut in a swallowtail
  pc.rect(0, 0, 16, 2, WOOD_D);
  pc.set(0, 0, GOLD);
  pc.set(15, 0, GOLD);
  for (let y = 2; y < 26; y++) {
    for (let x = 2; x < 14; x++) {
      const notch = y > 20 && Math.abs(x - 7.5) < y - 20;
      if (!notch) pc.set(x, y, x < 4 ? RED_D : RED);
    }
  }
  pc.rect(4, 8, 8, 1, GOLD);
  pc.set(4, 6, GOLD);
  pc.set(7, 5, GOLD);
  pc.set(8, 5, GOLD);
  pc.set(11, 6, GOLD);
  pc.rect(5, 7, 6, 1, GOLD_L);
  pc.rect(2, 12, 12, 1, GOLD_D);
  pc.outline(K);
  return pc;
}

function trophies(): PixelCanvas {
  const pc = new PixelCanvas(26, 16);
  // A shelf with a cup, a medal and a little statue
  pc.rect(0, 12, 26, 2, WOOD);
  pc.rect(0, 12, 26, 1, WOOD_L);
  pc.rect(3, 14, 2, 2, WOOD_D);
  pc.rect(21, 14, 2, 2, WOOD_D);
  pc.rect(3, 2, 7, 5, GOLD);
  pc.rect(4, 2, 2, 4, GOLD_L);
  pc.set(2, 3, GOLD_D);
  pc.set(10, 3, GOLD_D);
  pc.rect(5, 7, 3, 3, GOLD_D);
  pc.rect(4, 10, 5, 2, GOLD);
  pc.disc(15, 8, 2.5, hex('#cbd5e1'));
  pc.set(14, 7, WHITE);
  pc.line(14, 3, 15, 5, BLUE);
  pc.line(16, 3, 15, 5, RED);
  pc.rect(20, 4, 3, 6, IRON_L);
  pc.disc(21, 3, 1.5, IRON_L);
  pc.rect(19, 10, 5, 2, IRON);
  pc.outline(K);
  return pc;
}

/** Wallpapers: one 16x16 tile each */
function wallpaper(i: number): PixelCanvas {
  const pc = new PixelCanvas(16, 16);
  const fill = (c: (x: number, y: number) => RGBA) => {
    for (let y = 0; y < 16; y++) for (let x = 0; x < 16; x++) pc.set(x, y, c(x, y));
  };
  switch (i) {
    case 0: {
      // Cream stripes
      const a = hex('#f6ead0');
      const b = hex('#ecd9b0');
      fill((x) => (x % 8 < 4 ? a : b));
      for (let y = 0; y < 16; y += 4) pc.set(5, y, hex('#d9b98a'));
      break;
    }
    case 1: {
      // Meadow leaves on soft green
      fill(() => hex('#d9efcf'));
      for (const [x, y] of [[3, 3], [11, 10]]) {
        pc.set(x, y, GREEN);
        pc.set(x + 1, y, GREEN);
        pc.set(x + 1, y - 1, GREEN_L);
        pc.set(x, y + 1, GREEN_D);
      }
      pc.set(12, 3, hex('#f9e27a'));
      pc.set(4, 11, PINK);
      break;
    }
    case 2: {
      // Sky dots
      fill(() => hex('#cfe7fb'));
      for (const [x, y] of [[3, 3], [11, 3], [7, 11], [15, 11]]) {
        pc.disc(x, y, 1.2, hex('#ffffff'));
      }
      break;
    }
    case 3: {
      // Rose damask
      fill(() => hex('#f4c7cf'));
      const d = hex('#e79aaa');
      for (let k = 0; k < 4; k++) {
        pc.set(8, 3 + k, d);
        pc.set(8 - k, 7, d);
        pc.set(8 + k, 7, d);
        pc.set(8, 11 - k, d);
      }
      pc.disc(8, 7, 1.3, hex('#d9707f'));
      pc.set(0, 0, d);
      pc.set(15, 15, d);
      break;
    }
    case 4: {
      // Starry night
      fill(() => hex('#24325f'));
      for (const [x, y] of [[2, 4], [9, 2], [13, 9], [5, 12]]) pc.set(x, y, hex('#fde68a'));
      pc.set(9, 1, hex('#fef3c7', 160));
      pc.set(9, 3, hex('#fef3c7', 160));
      pc.set(8, 2, hex('#fef3c7', 160));
      pc.set(10, 2, hex('#fef3c7', 160));
      pc.set(12, 13, hex('#94a3b8'));
      break;
    }
    default: {
      // Royal gold: deep red with golden lozenges
      fill(() => hex('#7f1d2d'));
      for (let y = 0; y < 16; y++) {
        for (let x = 0; x < 16; x++) {
          const d = Math.abs(x - 8) + Math.abs(y - 8);
          if (d === 6) pc.set(x, y, GOLD);
          else if (d === 2) pc.set(x, y, GOLD_D);
        }
      }
      pc.set(8, 8, GOLD_L);
      break;
    }
  }
  return pc;
}

/** Floors: one 16x16 tile each (the top rows are the floor you walk on) */
function flooring(i: number): PixelCanvas {
  const pc = new PixelCanvas(16, 16);
  for (let y = 0; y < 16; y++) {
    for (let x = 0; x < 16; x++) {
      let c: RGBA;
      switch (i) {
        case 0: {
          // Oak planks
          const plank = Math.floor(y / 4);
          const seam = (x + plank * 7) % 16 === 0;
          c = y % 4 === 3 || seam ? OAK_D : hash2(x, y, plank) > 0.85 ? OAK_L : OAK;
          break;
        }
        case 1:
          // Checker tiles
          c = (Math.floor(x / 8) + Math.floor(y / 8)) % 2 === 0 ? hex('#f1ece0') : hex('#3f4a5c');
          break;
        case 2:
          // Woven straw
          c = (Math.floor(x / 4) + Math.floor(y / 4)) % 2 === 0 ? (x % 4 === 0 ? hex('#c9a35a') : hex('#e5c681')) : y % 4 === 0 ? hex('#c9a35a') : hex('#dab86f');
          break;
        default:
          // Marble with soft veins
          c = mix(hex('#f4f2ee'), hex('#cfcac2'), Math.abs(Math.sin((x + y * 0.6) * 0.7)) * 0.6);
          if ((x * 3 + y * 5) % 17 === 0) c = hex('#b9b2a8');
          break;
      }
      pc.set(x, y, y < 1 ? shade(c, 1.12) : c);
    }
  }
  return pc;
}

/** Timber of the walls and the ceiling */
function beam(): PixelCanvas {
  const pc = new PixelCanvas(16, 16);
  for (let y = 0; y < 16; y++) {
    for (let x = 0; x < 16; x++) {
      const grain = hash2(x >> 1, y, 3) > 0.8;
      pc.set(x, y, y % 8 === 7 ? WOOD_DD : grain ? WOOD : WOOD_D);
    }
  }
  pc.set(3, 3, IRON_L);
  pc.set(12, 11, IRON_L);
  return pc;
}

/** The door out: a round-topped wooden door with a little window */
function door(): PixelCanvas {
  const pc = new PixelCanvas(20, 32);
  pc.rect(0, 4, 20, 28, WOOD_DD);
  pc.disc(10, 8, 8, WOOD_DD);
  pc.rect(2, 6, 16, 26, WOOD);
  pc.disc(10, 9, 7, WOOD);
  for (let x = 4; x < 17; x += 4) pc.rect(x, 4, 1, 28, WOOD_D);
  pc.disc(10, 9, 2.5, hex('#9ed8ff'));
  pc.set(9, 8, WHITE);
  pc.disc(15, 19, 1.2, GOLD);
  pc.rect(2, 30, 16, 2, WOOD_D);
  pc.outline(K);
  return pc;
}

/** The pattern book open on a reading stand */
function patternBook(): PixelCanvas {
  const pc = new PixelCanvas(18, 22);
  pc.rect(8, 8, 2, 12, WOOD_D);
  pc.rect(4, 20, 10, 2, WOOD_D);
  pc.rect(2, 5, 14, 3, WOOD);
  // Pages with swatches of wallpaper
  pc.rect(1, 1, 7, 5, CREAM);
  pc.rect(10, 1, 7, 5, CREAM);
  pc.rect(8, 2, 2, 4, CREAM_D);
  pc.rect(2, 2, 2, 2, PINK);
  pc.rect(5, 2, 2, 2, BLUE_L);
  pc.rect(11, 2, 2, 2, GREEN_L);
  pc.rect(14, 2, 2, 2, GOLD);
  pc.rect(2, 4, 5, 1, CREAM_D);
  pc.rect(11, 4, 5, 1, CREAM_D);
  pc.set(15, 0, RED);
  pc.set(15, 1, RED);
  pc.outline(K);
  return pc;
}

/** A window that shows the sky (the renderer tints it for the night);
 *  3.33: each realm's own sky and land */
function window(sky = hex('#a8dcff'), land = hex('#8fd48a')): PixelCanvas {
  const pc = new PixelCanvas(22, 20);
  pc.rect(0, 0, 22, 20, WOOD_D);
  pc.rect(2, 2, 18, 16, sky);
  pc.rect(2, 13, 18, 5, land);
  pc.disc(6, 6, 1.5, WHITE);
  pc.rect(10, 2, 2, 16, WOOD_D);
  pc.rect(2, 9, 18, 2, WOOD_D);
  pc.rect(0, 18, 22, 2, WOOD);
  pc.outline(K);
  return pc;
}

export function buildHomeArt(): ClockSprite[] {
  const out: ClockSprite[] = [
    { name: 'hm_bed', pc: bed(), mirror: false },
    { name: 'hm_rug', pc: rug(), mirror: false },
    { name: 'hm_table', pc: table(), mirror: false },
    { name: 'hm_chair', pc: chair(), mirror: false },
    { name: 'hm_plant', pc: plant(), mirror: false },
    { name: 'hm_bookshelf', pc: bookshelf(), mirror: false },
    { name: 'hm_lamp', pc: lamp(), mirror: false },
    { name: 'hm_armchair', pc: armchair(), mirror: false },
    { name: 'hm_stove', pc: stove(), mirror: false },
    { name: 'hm_wardrobe', pc: wardrobe(), mirror: false },
    { name: 'hm_fishbowl', pc: fishbowl(), mirror: false },
    { name: 'hm_musicbox', pc: musicBox(), mirror: false },
    { name: 'hm_painting', pc: painting(), mirror: false },
    { name: 'hm_clock', pc: wallClock(), mirror: false },
    { name: 'hm_banner', pc: banner(), mirror: false },
    { name: 'hm_trophies', pc: trophies(), mirror: false },
    { name: 'hm_beam', pc: beam(), mirror: false },
    { name: 'hm_door', pc: door(), mirror: false },
    { name: 'hm_book', pc: patternBook(), mirror: false },
    { name: 'hm_window', pc: window(), mirror: false },
  ];
  for (const [realm, th] of Object.entries(HOUSE_THEMES)) {
    out.push({ name: `hm_window@${realm}`, pc: window(hex(th.sky), hex(th.land)), mirror: false });
  }
  for (let i = 0; i < WALLPAPER_COUNT; i++) out.push({ name: `hw_${i}`, pc: wallpaper(i), mirror: false });
  for (let i = 0; i < FLOOR_COUNT; i++) out.push({ name: `hf_${i}`, pc: flooring(i), mirror: false });
  return out;
}
