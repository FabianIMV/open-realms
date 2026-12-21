// ============================================================================
// Art of R-35 Honeycomb Apiary, drawn in code (pixel-art): Drone Bee, Wax
// Grub, Pollen Mite, Wasp Guard, the Royal Hornet, Honey Glob, the Royal
// Jelly quest jar, and decoration (Giant Hive, Clover Patch, Honey Pot).
// ============================================================================

import { hex, PixelCanvas } from './pixels';
import { PAL } from './palette';
import type { ClockSprite } from './clockArt';

const K = PAL.k;
const WHITE = hex('#ffffff');
const GOLD = hex('#f59e0b');
const GOLD_L = hex('#fde047');
const GOLD_D = hex('#b45309');
const AMBER = hex('#d97706');
const WAX = hex('#fef3c7');
const WAX_D = hex('#e7d39c');
const BLACK = hex('#1c1917');
const WING = hex('#e0f2fe');
const GREEN = hex('#4ade80');
const GREEN_D = hex('#15803d');
const PINK = hex('#f472b6');

/** Drone Bee: plump golden bee with flapping translucent wings */
function droneBee(frame: number): PixelCanvas {
  const pc = new PixelCanvas(14, 11);
  // Wings
  const wy = frame === 0 ? 1 : 2;
  pc.rect(4, wy, 4, 3, WING);
  pc.rect(7, wy, 3, 2, WHITE);
  // Striped body
  pc.rect(2, 4, 9, 5, GOLD_L);
  pc.rect(4, 4, 2, 5, BLACK);
  pc.rect(8, 4, 2, 5, BLACK);
  pc.set(10, 5, WHITE);
  pc.set(11, 6, BLACK);
  // Stinger
  pc.set(1, 6, BLACK);
  pc.outline(K);
  return pc;
}

/** Wax Grub: pale creamy inchworm that ripples along the comb */
function waxGrub(frame: number): PixelCanvas {
  const pc = new PixelCanvas(14, 9);
  const bump = frame === 1 ? -1 : 0;
  pc.rect(2, 4, 3, 4, WAX);
  pc.rect(5, 3 + bump, 4, 5 - bump, WAX);
  pc.rect(9, 4, 4, 4, WAX);
  pc.rect(5, 3 + bump, 4, 1, WHITE);
  pc.set(4, 6, WAX_D);
  pc.set(8, 6, WAX_D);
  pc.set(11, 5, BLACK);
  pc.outline(K);
  return pc;
}

/** Pollen Mite: fuzzy golden hopper */
function pollenMite(frame: number): PixelCanvas {
  const pc = new PixelCanvas(11, 10);
  const lift = frame === 1 ? -1 : 0;
  pc.disc(5, 5 + lift, 3, GOLD_L);
  pc.set(4, 3 + lift, WHITE);
  pc.set(7, 4 + lift, BLACK);
  pc.set(3, 8, GOLD_D);
  pc.set(7, 8, GOLD_D);
  pc.outline(K);
  return pc;
}

/** Wasp Guard: sleek striped sentry. 0/1 hover, 2 darts forward */
function waspGuard(frame: number): PixelCanvas {
  const pc = new PixelCanvas(16, 12);
  const wy = frame === 0 ? 1 : 3;
  pc.rect(5, wy, 5, 3, WING);
  pc.rect(2, 5, 11, 4, GOLD);
  pc.rect(4, 5, 2, 4, BLACK);
  pc.rect(8, 5, 2, 4, BLACK);
  pc.rect(12, 4, 3, 4, BLACK);
  pc.set(13, 5, hex('#ef4444'));
  pc.line(0, 7, 2, 7, BLACK);
  if (frame === 2) pc.set(15, 6, GOLD_L);
  pc.outline(K);
  return pc;
}

/** Royal Hornet: crowned boss hornet. 0/1 buzz, 2 swoop, 3 gummed dizzy, 4 hurt */
function royalHornet(frame: number): PixelCanvas {
  const pc = new PixelCanvas(36, 26);
  const hurt = frame === 4;
  const dizzy = frame === 3;
  const body = hurt ? hex('#fca5a5') : GOLD;
  const down = dizzy ? 3 : 0;
  // Wings (sticky amber blobs if dizzy)
  const wy = frame === 1 ? 2 : 5;
  if (dizzy) {
    pc.rect(10, 9, 12, 5, AMBER);
    pc.rect(12, 10, 8, 3, GOLD_L);
  } else {
    pc.rect(8, wy, 12, 6, WING);
    pc.rect(14, wy + 1, 9, 4, WHITE);
  }
  // Striped abdomen + thorax
  pc.rect(4, 9 + down, 22, 11, body);
  pc.rect(6, 9 + down, 18, 2, GOLD_L);
  for (let x = 7; x < 23; x += 5) pc.rect(x, 10 + down, 2, 10, BLACK);
  // Stinger
  pc.line(0, 15 + down, 4, 14 + down, BLACK);
  pc.line(1, 16 + down, 4, 16 + down, BLACK);
  // Head + crown
  pc.rect(24, 9 + down, 9, 10, BLACK);
  pc.rect(26, 5 + down, 6, 4, GOLD_L);
  pc.set(27, 4 + down, GOLD_L);
  pc.set(29, 4 + down, GOLD_L);
  pc.set(31, 4 + down, GOLD_L);
  pc.set(29, 7 + down, hex('#ef4444'));
  // Eye
  pc.rect(29, 11 + down, 3, 3, dizzy ? GOLD_L : hex('#ef4444'));
  pc.set(30, 12 + down, dizzy ? BLACK : WHITE);
  pc.outline(K);
  return pc;
}

/** Flying Honey Glob */
function honeyGlob(): PixelCanvas {
  const pc = new PixelCanvas(10, 10);
  pc.disc(5, 5, 4, GOLD);
  pc.disc(4, 4, 2, GOLD_L);
  pc.set(3, 3, WHITE);
  pc.outline(K);
  return pc;
}

/** Quest item: The Royal Jelly jar */
function royalJelly(): PixelCanvas {
  const pc = new PixelCanvas(11, 12);
  pc.rect(3, 1, 5, 2, GOLD_D);
  pc.rect(2, 3, 7, 8, GOLD_L);
  pc.rect(3, 4, 5, 6, GOLD);
  pc.rect(3, 4, 2, 3, WHITE);
  pc.set(5, 6, PINK);
  pc.outline(K);
  return pc;
}

/** Giant Hive decor */
function giantHive(): PixelCanvas {
  const pc = new PixelCanvas(28, 34);
  for (let row = 0; row < 5; row++) {
    const y = 3 + row * 6;
    const half = row === 0 ? 7 : row === 4 ? 9 : 11 + (row % 2);
    pc.rect(14 - half, y, half * 2, 6, row % 2 === 0 ? GOLD : AMBER);
    pc.rect(14 - half + 1, y, half * 2 - 2, 1, GOLD_L);
  }
  pc.disc(14, 24, 4, BLACK);
  pc.outline(K);
  return pc;
}

/** Clover Patch decor */
function cloverPatch(): PixelCanvas {
  const pc = new PixelCanvas(22, 12);
  for (const [cx, cy] of [[5, 7], [11, 6], [17, 7]]) {
    pc.disc(cx - 1, cy - 1, 2, GREEN);
    pc.disc(cx + 1, cy - 1, 2, GREEN);
    pc.rect(cx, cy + 1, 1, 4, GREEN_D);
  }
  pc.set(11, 3, PINK);
  pc.set(10, 4, WHITE);
  pc.set(12, 4, WHITE);
  pc.outline(K);
  return pc;
}

/** Honey Pot decor */
function honeyPot(): PixelCanvas {
  const pc = new PixelCanvas(16, 16);
  pc.rect(4, 2, 8, 3, GOLD_D);
  pc.rect(2, 5, 12, 10, AMBER);
  pc.rect(3, 5, 10, 3, GOLD_L);
  pc.rect(5, 8, 2, 4, GOLD_L);
  pc.rect(10, 8, 1, 3, GOLD_L);
  pc.outline(K);
  return pc;
}

export function buildApiaryArt(): ClockSprite[] {
  const out: ClockSprite[] = [];
  for (let f = 0; f < 2; f++) out.push({ name: `e_drone_bee${f}`, pc: droneBee(f), mirror: true });
  for (let f = 0; f < 2; f++) out.push({ name: `e_wax_grub${f}`, pc: waxGrub(f), mirror: true });
  for (let f = 0; f < 2; f++) out.push({ name: `e_pollen_mite${f}`, pc: pollenMite(f), mirror: true });
  for (let f = 0; f < 3; f++) out.push({ name: `e_wasp_guard${f}`, pc: waspGuard(f), mirror: true });
  for (let f = 0; f < 5; f++) out.push({ name: `b_royal_hornet${f}`, pc: royalHornet(f), mirror: true });
  out.push({ name: 'o_honey_glob', pc: honeyGlob(), mirror: false });
  out.push({ name: 'o_quest_jelly', pc: royalJelly(), mirror: false });
  out.push({ name: 'd_giant_hive', pc: giantHive(), mirror: false });
  out.push({ name: 'd_clover_patch', pc: cloverPatch(), mirror: false });
  out.push({ name: 'd_honey_pot', pc: honeyPot(), mirror: false });
  return out;
}
