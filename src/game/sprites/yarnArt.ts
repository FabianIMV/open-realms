// ============================================================================
// Art of R-39 Yarnwick, drawn in code (pixel-art): pin hog, button bug, wool
// moth, sock snake, King Tangle, the lost mitten and the decoration (giant
// spool, knitted tree, button flower).
// ============================================================================

import { hex, PixelCanvas, shade, type RGBA } from './pixels';
import type { ClockSprite } from './clockArt';
import { ball, DARK, dizzy, done, limb, oval, WHITE } from './beyondArt';

const WOOL = hex('#e5484d');
const PINK = hex('#f48fb1');
const CREAM = hex('#fff1dc');
const TEAL = hex('#2bb3a3');
const GOLD = hex('#f5c542');
const WOOD = hex('#b9824f');
const PLUM = hex('#8e5bb5');
const SKY = hex('#7cc4f0');

/** Pin hog: a pincushion with a snout. 0/1 trotting */
function pinHog(f: number): PixelCanvas {
  const pc = new PixelCanvas(20, 16);
  // Pins
  const heads = [GOLD, SKY, WHITE, PINK, GOLD, SKY];
  for (let i = 0; i < 6; i++) {
    const a = Math.PI * (0.98 - i * 0.15);
    const x = 9 + Math.cos(a) * 9;
    const y = 10 - Math.sin(a) * 9;
    pc.line(9, 10, Math.round(x), Math.round(y), hex('#cbd5e1'));
    pc.rect(Math.round(x) - (x < 9 ? 0 : 1), Math.round(y), 2, 2, heads[i]);
  }
  ball(pc, 9, 10, 6.5, 4.5, WOOL);
  // Seams of the cushion
  pc.line(9, 6, 9, 13, shade(WOOL, 0.62));
  pc.line(5, 7, 4, 12, shade(WOOL, 0.62));
  // Face
  oval(pc, 15, 11, 2.6, 2.4, CREAM);
  pc.set(18, 11, DARK);
  pc.set(15, 10, DARK);
  const s = f === 1 ? 1 : 0;
  pc.rect(5 + s, 14, 2, 1, CREAM);
  pc.rect(12 - s, 14, 2, 1, CREAM);
  return done(pc);
}

/** Button bug: a coat button with legs. 1 in the air */
function buttonBug(f: number): PixelCanvas {
  const pc = new PixelCanvas(17, 14);
  const legs = f === 1 ? 12 : 11;
  for (const x of [4, 7, 10]) pc.line(x, 9, x - (f === 1 ? 1 : 0), legs, DARK);
  oval(pc, 13, 8, 2, 2, hex('#3b2a4a'));
  pc.set(14, 7, WHITE);
  pc.line(14, 5, 15, 3, hex('#3b2a4a'));
  ball(pc, 7, 6, 5.4, 4.6, TEAL);
  oval(pc, 7, 6, 3.6, 2.9, shade(TEAL, 0.86));
  for (const [x, y] of [[5, 5], [8, 5], [5, 7], [8, 7]]) pc.set(x, y, hex('#0f4f49'));
  pc.line(5, 5, 8, 7, CREAM);
  return done(pc);
}

/** Wool moth, with a thread in its mouth */
function woolMoth(f: number): PixelCanvas {
  const pc = new PixelCanvas(20, 16);
  const up = f === 0;
  for (const side of [-1, 1]) {
    const x = 9 + side * 5;
    ball(pc, x, up ? 5 : 9, 3.8, up ? 4 : 3, hex('#f3d9b0'));
    oval(pc, x, up ? 5 : 9, 1.6, 1.4, PLUM);
    pc.set(x, up ? 5 : 9, GOLD);
  }
  ball(pc, 9, 8, 2.4, 4.4, PINK);
  pc.set(8, 6, DARK);
  pc.set(11, 6, DARK);
  pc.line(8, 3, 6, 1, DARK);
  pc.line(10, 3, 12, 1, DARK);
  pc.line(11, 9, 14, 13, WOOL);
  pc.set(15, 13, WOOL);
  return done(pc);
}

/** Sock snake: a lost striped sock */
function sockSnake(f: number): PixelCanvas {
  const pc = new PixelCanvas(20, 14);
  const stripe = (i: number): RGBA => (Math.floor(i / 2) % 2 ? CREAM : PLUM);
  for (let i = 0; i <= 12; i++) {
    const y = 10 + Math.round(Math.sin(i * 0.75 + (f === 1 ? 2.2 : 0)) * 1.6);
    pc.rect(1 + i, y - 1, 1, 4, stripe(i));
    pc.set(1 + i, y + 2, shade(stripe(i), 0.75));
  }
  // Head up, with a button for an eye
  limb(pc, 13, 9, 14, 6, 3, PLUM);
  ball(pc, 15, 5, 3, 2.8, PLUM);
  oval(pc, 17, 6, 1, 1.4, CREAM);
  oval(pc, 14.5, 4.5, 1, 1, GOLD);
  pc.set(14, 4, DARK);
  pc.line(18, 7, 19, 8, WOOL);
  return done(pc);
}

/** King Tangle: 0/1 rolling, 2 loose end out, 3 fallen apart, 4 hurt */
function kingTangle(f: number): PixelCanvas {
  const pc = new PixelCanvas(38, 38);
  const base = f === 4 ? hex('#ffb4a8') : WOOL;
  const down = f === 3;
  const cx = 19;
  const cy = down ? 29 : 21;
  const rx = down ? 17 : 15;
  const ry = down ? 7 : 15;
  ball(pc, cx, cy, rx, ry, base);
  // Strands wound in three directions; they turn while it rolls
  const lit = shade(base, 1.2);
  const dim = shade(base, 0.68);
  const turn = f === 1 ? 0.55 : 0;
  for (let k = 0; k < 9; k++) {
    const a0 = turn + (k % 3) * 1.05;
    const off = ((k % 3) - 1) * 4.6 + Math.floor(k / 3) * 1.4 - 1;
    for (let u = -1; u <= 1; u += 0.03) {
      const bend = (1 - u * u) * 3.4 * (k % 2 ? 1 : -1);
      const X = u * 14.5;
      const Y = off * 1.7 + bend;
      const x = X * Math.cos(a0) - Y * Math.sin(a0);
      const y = X * Math.sin(a0) + Y * Math.cos(a0);
      if (x * x + y * y > 13.6 * 13.6) continue;
      pc.set(Math.round(cx + (x * rx) / 15), Math.round(cy + (y * ry) / 15), k % 2 ? dim : lit);
    }
  }
  if (down) {
    // Loose loops all round, the crown on one side
    for (const [x, y] of [[5, 26], [31, 25], [12, 22], [26, 22]]) {
      oval(pc, x, y, 3.4, 2.6, base);
      oval(pc, x, y, 1.6, 1, shade(base, 0.55));
    }
    pc.line(1, 35, 12, 36, base);
    pc.line(24, 36, 36, 34, base);
    dizzy(pc, 13, 26, WHITE);
    dizzy(pc, 21, 26, WHITE);
    limb(pc, 27, 17, 33, 19, 3, GOLD);
    pc.set(28, 14, GOLD);
    pc.set(31, 15, GOLD);
    pc.set(34, 16, GOLD);
    return done(pc);
  }
  // Crown of knitting needles
  pc.rect(11, 5, 16, 3, GOLD);
  for (const x of [11, 15, 19, 23]) {
    pc.rect(x, 2, 3, 3, GOLD);
    pc.set(x + 1, 1, GOLD);
  }
  pc.rect(18, 5, 2, 2, SKY);
  // Button eyes and a stitched scowl
  for (const x of [12, 22]) {
    ball(pc, x + 1.5, 18, 3, 3, CREAM);
    pc.rect(x + 2, 17, 2, 3, DARK);
    pc.line(x - 1, f === 2 ? 13 : 14, x + 4, x === 12 ? 15 : 13, DARK);
  }
  pc.line(13, 27, 24, 27, DARK);
  for (const x of [14, 17, 20, 23]) pc.line(x, 26, x, 28, DARK);
  if (f === 2) {
    // Out of breath
    oval(pc, 18.5, 27, 3, 2, DARK);
    pc.rect(17, 27, 3, 2, PINK);
  }
  return done(pc);
}

/** Quest item: a red mitten */
function mitten(): PixelCanvas {
  const pc = new PixelCanvas(13, 14);
  ball(pc, 6, 5, 3.6, 4, WOOL);
  limb(pc, 9, 7, 11, 5, 2, WOOL);
  pc.rect(3, 8, 7, 2, WOOL);
  pc.rect(2, 10, 9, 3, CREAM);
  pc.line(4, 10, 4, 12, hex('#e8cfae'));
  pc.line(8, 10, 8, 12, hex('#e8cfae'));
  pc.set(6, 5, WHITE);
  pc.set(5, 6, WHITE);
  pc.set(7, 6, WHITE);
  pc.set(6, 7, WHITE);
  return done(pc);
}

function spoolTower(): PixelCanvas {
  const pc = new PixelCanvas(28, 40);
  const spool = (y: number, w: number, h: number, c: RGBA): void => {
    const x = 14 - w / 2;
    pc.rect(x - 2, y, w + 4, 2, shade(WOOD, 1.15));
    pc.rect(x - 2, y + h - 2, w + 4, 2, shade(WOOD, 0.8));
    pc.rect(x, y + 2, w, h - 4, c);
    pc.rect(x, y + 2, 2, h - 4, shade(c, 1.2));
    pc.rect(x + w - 3, y + 2, 3, h - 4, shade(c, 0.75));
    for (let k = y + 3; k < y + h - 2; k += 2) pc.line(x, k, x + w - 1, k, shade(c, 0.84));
  };
  spool(24, 18, 15, TEAL);
  spool(12, 14, 12, PINK);
  spool(2, 10, 10, GOLD);
  pc.line(20, 8, 24, 14, GOLD);
  pc.line(24, 14, 23, 20, GOLD);
  return done(pc);
}

function knitTree(): PixelCanvas {
  const pc = new PixelCanvas(36, 44);
  limb(pc, 18, 26, 18, 42, 5, WOOD);
  pc.line(17, 28, 17, 42, shade(WOOD, 1.2));
  for (let y = 29; y < 42; y += 3) pc.line(16, y, 20, y + 1, shade(WOOD, 0.75));
  const c = hex('#6cc070');
  for (const [x, y, r] of [[10, 20, 8], [26, 20, 8], [18, 11, 10], [18, 22, 8]] as const) ball(pc, x, y, r, r * 0.92, c);
  // Knit stitches: little Vs
  for (let y = 4; y < 28; y += 4) {
    for (let x = 4 + (y % 8 ? 2 : 0); x < 33; x += 5) {
      if (pc.alpha(x, y) && pc.alpha(x + 2, y) && pc.alpha(x + 1, y + 1)) {
        pc.set(x, y, shade(c, 0.66));
        pc.set(x + 1, y + 1, shade(c, 0.66));
        pc.set(x + 2, y, shade(c, 0.66));
      }
    }
  }
  for (const [x, y, k] of [[9, 17, WOOL], [24, 11, GOLD], [27, 23, PINK], [14, 24, WHITE]] as Array<[number, number, RGBA]>) {
    oval(pc, x, y, 1.6, 1.6, k);
    pc.set(x, y, shade(k, 0.6));
  }
  return done(pc);
}

function buttonFlower(): PixelCanvas {
  const pc = new PixelCanvas(20, 24);
  pc.line(6, 10, 7, 22, hex('#3f9b57'));
  pc.line(14, 14, 12, 22, hex('#3f9b57'));
  oval(pc, 9, 19, 2.4, 1.2, hex('#58b86c'));
  const flower = (x: number, y: number, r: number, c: RGBA): void => {
    for (let k = 0; k < 6; k++) oval(pc, x + Math.cos(k * 1.047) * r, y + Math.sin(k * 1.047) * r, r * 0.55, r * 0.55, c);
    ball(pc, x, y, r * 0.8, r * 0.8, GOLD);
    pc.set(Math.round(x) - 1, Math.round(y), DARK);
    pc.set(Math.round(x) + 1, Math.round(y), DARK);
  };
  flower(6, 6, 3.6, PINK);
  flower(14, 11, 2.8, SKY);
  return done(pc);
}

export function buildYarnArt(): ClockSprite[] {
  const out: ClockSprite[] = [];
  for (let f = 0; f < 2; f++) {
    out.push({ name: `e_pin_hog${f}`, pc: pinHog(f), mirror: true });
    out.push({ name: `e_button_bug${f}`, pc: buttonBug(f), mirror: true });
    out.push({ name: `e_wool_moth${f}`, pc: woolMoth(f), mirror: true });
    out.push({ name: `e_sock_snake${f}`, pc: sockSnake(f), mirror: true });
  }
  for (let f = 0; f < 5; f++) out.push({ name: `b_king_tangle${f}`, pc: kingTangle(f), mirror: true });
  out.push({ name: 'o_quest_mitten', pc: mitten(), mirror: false });
  out.push({ name: 'd_spool_tower', pc: spoolTower(), mirror: false });
  out.push({ name: 'd_knit_tree', pc: knitTree(), mirror: false });
  out.push({ name: 'd_button_flower', pc: buttonFlower(), mirror: false });
  return out;
}
