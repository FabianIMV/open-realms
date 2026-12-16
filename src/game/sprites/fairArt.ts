// ============================================================================
// Art of R-29 Bounce Fair, drawn in code (pixel-art): the Balloon Hound (full
// size and popped small), the Jack-in-the-Crate (shut and sprung), the
// Streamer Snake, the Bouncing Ball, Grand Puff the Bounce Dragon (an
// inflatable dragon: resting, hopping, bounding, dazed, bursting a seam and
// patched up), Little Toss's ring-toss hoop and the fair decoration (bunting
// poles, candy-striped tents, balloon bunches, a kiddie Ferris wheel and
// prize stands).
// ============================================================================

import { hex, mix, PixelCanvas, type RGBA } from './pixels';
import { PAL } from './palette';
import type { ClockSprite } from './clockArt';

const K = PAL.k;
const WHITE = hex('#ffffff');
const CREAM = hex('#fff7ed');
const RED = hex('#ef4444');
const RED_D = hex('#991b1b');
const RED_L = hex('#fecaca');
const YEL = hex('#facc15');
const YEL_D = hex('#a16207');
const YEL_L = hex('#fef08a');
const BLUE = hex('#3b82f6');
const BLUE_D = hex('#1e3a8a');
const BLUE_L = hex('#bfdbfe');
const GREEN = hex('#22c55e');
const GREEN_D = hex('#15803d');
const GREEN_L = hex('#bbf7d0');
const PINK = hex('#f472b6');
const PINK_D = hex('#be185d');
const PINK_L = hex('#fbcfe8');
const PURPLE = hex('#a855f7');
const PURPLE_D = hex('#6b21a8');
const WOOD = hex('#c08457');
const WOOD_D = hex('#8a5a36');
const WOOD_L = hex('#e0a878');
const STEEL = hex('#94a3b8');
const STEEL_D = hex('#475569');

/** A shiny vinyl blob: an ellipse with a dark rim, a light top left and a
 * white glint */
function blob(pc: PixelCanvas, cx: number, cy: number, rx: number, ry: number, base: RGBA, dark: RGBA, light: RGBA): void {
  for (let y = Math.floor(cy - ry); y <= Math.ceil(cy + ry); y++) {
    for (let x = Math.floor(cx - rx); x <= Math.ceil(cx + rx); x++) {
      const d = ((x - cx) / rx) ** 2 + ((y - cy) / ry) ** 2;
      if (d > 1) continue;
      let c = base;
      if (d > 0.72 && (x > cx || y > cy)) c = mix(base, dark, 0.55);
      else if ((x - cx) / rx + (y - cy) / ry < -0.7 && d > 0.25) c = mix(base, light, 0.6);
      pc.set(x, y, c);
    }
  }
  if (rx >= 2 && ry >= 2) pc.set(Math.round(cx - rx * 0.45), Math.round(cy - ry * 0.45), WHITE);
}

/**
 * Balloon Hound: a dog twisted out of long pink balloons. 0/1 hopping at
 * full size (15x12), 2/3 popped small and scampering (10x8). Faces right.
 */
function balloonHound(frame: number): PixelCanvas {
  const small = frame >= 2;
  const s = small ? 0.66 : 1;
  const W = small ? 10 : 15;
  const H = small ? 8 : 12;
  const pc = new PixelCanvas(W, H);
  const base = small ? PINK_L : PINK;
  const dark = small ? PINK : PINK_D;
  const step = frame % 2;
  const X = (v: number) => v * s;
  const Y = (v: number) => v * s;
  // Legs: four little sausages, spread or tucked
  const legY = Y(9.5);
  for (const [lx, side] of [
    [3, 0],
    [5.5, 1],
    [9.5, 0],
    [12, 1],
  ] as const) {
    const dx = step ? (side ? 0.7 : -0.7) : 0;
    blob(pc, X(lx + dx), legY, Math.max(0.9, X(1.1)), Y(2.1), base, dark, WHITE);
  }
  // Tail sticking up at the back, body, neck
  blob(pc, X(1.5), Y(3.5 - step * 0.5), Math.max(0.9, X(1)), Y(2), base, dark, WHITE);
  blob(pc, X(7.5), Y(6.5), X(5.2), Y(2.2), base, dark, WHITE);
  blob(pc, X(11.5), Y(4.2), Math.max(1, X(1.3)), Y(2), base, dark, WHITE);
  // Head and snout
  blob(pc, X(12), Y(2.4), X(2), Y(1.8), base, dark, WHITE);
  blob(pc, X(13.9), Y(3), Math.max(0.9, X(1.2)), Math.max(0.9, Y(1)), base, dark, WHITE);
  // Ears
  blob(pc, X(10.8), Y(0.9), Math.max(0.8, X(0.9)), Math.max(0.8, Y(1.2)), dark, PINK_D, base);
  // Eye and the twist knots between segments
  pc.set(Math.round(X(12.6)), Math.round(Y(2)), K);
  if (!small) {
    pc.set(10, 6, PINK_D);
    pc.set(4, 6, PINK_D);
  } else {
    // Wrinkles: some air is gone
    pc.set(4, 4, PINK);
    pc.set(6, 5, PINK);
  }
  pc.outline(K);
  return pc;
}

/**
 * Jack-in-the-Crate: a striped wooden crate with a "?" on it (0 shut, 1 its
 * lid rattling), or sprung open with a round party-hatted head on a spring
 * (2/3 bobbing). 13x13 shut, 13x25 sprung. Faces right.
 */
function crateBox(pc: PixelCanvas, y0: number, lidUp: number): void {
  // Box
  pc.rect(0, y0 + 2, 13, 11, WOOD);
  for (let x = 0; x < 13; x++) if (x % 4 === 0) pc.rect(x, y0 + 2, 1, 11, WOOD_D);
  pc.rect(0, y0 + 12, 13, 1, WOOD_D);
  pc.rect(1, y0 + 3, 11, 1, WOOD_L);
  // A "?" painted on the side
  pc.rect(5, y0 + 5, 3, 1, YEL);
  pc.set(7, y0 + 6, YEL);
  pc.set(6, y0 + 7, YEL);
  pc.set(6, y0 + 9, YEL);
  // Striped lid
  for (let x = 0; x < 13; x++) pc.rect(x, y0 - lidUp, 1, 2, (x >> 1) % 2 ? CREAM : RED);
}

function jackCrate(frame: number): PixelCanvas {
  if (frame < 2) {
    const pc = new PixelCanvas(13, 13);
    crateBox(pc, 0, frame);
    pc.outline(K);
    return pc;
  }
  const pc = new PixelCanvas(13, 25);
  const bob = frame === 3 ? 1 : 0;
  crateBox(pc, 12, 0);
  // Spring
  for (let y = 9 + bob; y < 12; y++) pc.set(6 + (y % 2 ? 1 : -1), y, STEEL);
  for (let y = 9 + bob; y < 12; y += 1) pc.set(6, y, STEEL_D);
  // Head: a round yellow face with a big grin
  pc.disc(6, 5 + bob, 4.2, YEL);
  pc.disc(5, 4 + bob, 2, YEL_L);
  pc.set(5, 4 + bob, K);
  pc.set(8, 4 + bob, K);
  pc.rect(4, 7 + bob, 5, 1, RED_D);
  pc.set(4, 6 + bob, RED_D);
  pc.set(8, 6 + bob, RED_D);
  // Rosy cheeks and a striped party hat
  pc.set(3, 6 + bob, PINK);
  pc.set(9, 6 + bob, PINK);
  pc.rect(5, 0 + bob, 3, 1, BLUE);
  pc.rect(4, 1 + bob, 5, 1, WHITE);
  pc.set(6, 0 + bob, YEL);
  // Little arms waving out of the crate
  pc.set(1, 11 - bob, RED);
  pc.set(0, 10 - bob, WHITE);
  pc.set(11, 11 - bob, RED);
  pc.set(12, 10 - bob, WHITE);
  pc.outline(K);
  return pc;
}

/**
 * Streamer Snake: a long party streamer, pink and yellow, wriggling up and
 * down a wall (0/1) or lashing out its tongue (2, mouth open; the tongue
 * itself is drawn by the renderer). 8x14, faces right (away from its wall).
 */
function streamerSnake(frame: number): PixelCanvas {
  const pc = new PixelCanvas(8, 14);
  for (let y = 3; y < 14; y++) {
    const off = Math.round(Math.sin(y * 0.9 + frame * 2) * 1.2);
    const c = Math.floor(y / 2) % 2 ? YEL : PINK;
    pc.rect(2 + off, y, 3, 1, c);
    pc.set(2 + off, y, mix(c, PINK_D, 0.4));
  }
  // Curled tail tip
  pc.set(1, 13, PINK);
  // Head
  pc.disc(4, 2, 2.4, PINK);
  pc.set(3, 1, PINK_L);
  pc.set(5, 1, K);
  if (frame === 2) {
    pc.rect(6, 2, 2, 2, RED_D);
    pc.set(7, 2, PINK_L);
  } else {
    pc.set(6, 3, PINK_D);
  }
  pc.outline(K);
  return pc;
}

/**
 * Bouncing Ball: a big ball of coloured stripes with two cross little eyes;
 * the stripes turn as it rolls (0..3). 14x14.
 */
function bouncyBall(frame: number): PixelCanvas {
  const pc = new PixelCanvas(14, 14);
  const cols = [RED, YEL, BLUE, GREEN, RED, YEL];
  const cx = 6.5;
  const cy = 6.5;
  for (let y = 0; y < 14; y++) {
    for (let x = 0; x < 14; x++) {
      const dx = x - cx;
      const dy = y - cy;
      const d = Math.sqrt(dx * dx + dy * dy);
      if (d > 6.6) continue;
      const ang = Math.atan2(dy, dx) + frame * (Math.PI / 6);
      const seg = Math.floor(((ang + Math.PI * 4) % (Math.PI * 2)) / (Math.PI / 3));
      let c = cols[seg % cols.length];
      if (d > 5.4 && dx + dy > 0) c = mix(c, K, 0.35);
      if (d < 1.4) c = WHITE;
      pc.set(x, y, c);
    }
  }
  // Shine and the eyes (they don't turn)
  pc.rect(3, 2, 2, 1, WHITE);
  pc.set(2, 3, WHITE);
  pc.rect(8, 5, 1, 2, K);
  pc.rect(10, 5, 1, 2, K);
  pc.set(7, 4, K);
  pc.set(11, 4, K);
  pc.outline(K);
  return pc;
}

/**
 * Grand Puff, the Bounce Dragon: a huge inflatable dragon of green vinyl
 * with a yellow belly, red puffy spikes and stubby blue wings; the valve on
 * the tip of its tail (back, low) is where you pump. 0 resting, 1 hopping
 * (stretched), 2 a big bound (round, roaring), 3 dazed after landing
 * (squashed, eyes spinning), 4 a seam bursting (air rushing out), 5
 * patched up and furious. 40x40, faces right.
 */
function grandPuff(frame: number): PixelCanvas {
  const pc = new PixelCanvas(40, 40);
  const squash = frame === 3 || frame === 4;
  const big = frame === 2;
  const stretch = frame === 1;
  const bodyCx = 19;
  const bodyCy = squash ? 29 : stretch ? 23 : 25;
  const brx = squash ? 14 : big ? 14 : stretch ? 11 : 13;
  const bry = squash ? 8 : big ? 11 : stretch ? 12 : 10;
  const hx = squash ? 31 : 30;
  const hy = squash ? 22 : stretch ? 9 : big ? 11 : 13;
  // Tail curling back to the valve at its tip (bottom left)
  blob(pc, 9, bodyCy + 4, 5, 3.2, GREEN, GREEN_D, GREEN_L);
  blob(pc, 5, 30, 2.6, 2.4, GREEN, GREEN_D, GREEN_L);
  pc.disc(4, 30, 1.8, RED);
  pc.set(4, 29, RED_L);
  pc.set(3, 31, RED_D);
  // Feet
  if (!stretch && !big) {
    blob(pc, 14, 37, 3.2, 2, GREEN_D, K, GREEN);
    blob(pc, 25, 37, 3.2, 2, GREEN_D, K, GREEN);
  } else {
    blob(pc, 15, bodyCy + bry - 1, 2.6, 2, GREEN_D, K, GREEN);
    blob(pc, 24, bodyCy + bry - 1, 2.6, 2, GREEN_D, K, GREEN);
  }
  // Spikes along its back: puffy red cones
  for (let k = 0; k < 4; k++) {
    const sx = bodyCx - brx * 0.6 + k * (brx * 0.42);
    const sy = bodyCy - bry * (0.86 - Math.abs(k - 1.5) * 0.07);
    blob(pc, sx, sy - 1.5, 1.9, 2.6, RED, RED_D, RED_L);
  }
  // Body and belly
  blob(pc, bodyCx, bodyCy, brx, bry, GREEN, GREEN_D, GREEN_L);
  blob(pc, bodyCx + 3, bodyCy + bry * 0.25, brx * 0.55, bry * 0.6, YEL, YEL_D, YEL_L);
  for (let k = -1; k <= 1; k++) pc.rect(Math.round(bodyCx + 3 - brx * 0.4), Math.round(bodyCy + bry * 0.25 + k * 2.5), Math.round(brx * 0.8), 1, mix(YEL, YEL_D, 0.5));
  // Wing
  const wy = bodyCy - bry * 0.5 - (big ? 3 : 0);
  blob(pc, bodyCx - 3, wy, 4.5, big ? 4 : 3, BLUE, BLUE_D, BLUE_L);
  pc.line(bodyCx - 6, wy, bodyCx, wy - (big ? 2 : 1), BLUE_D);
  // Neck and head
  blob(pc, (bodyCx + hx) / 2 + 2, (bodyCy + hy) / 2, 4, 5, GREEN, GREEN_D, GREEN_L);
  blob(pc, hx, hy, 7, 6, GREEN, GREEN_D, GREEN_L);
  blob(pc, hx + 6, hy + 2, 3.5, 3, GREEN, GREEN_D, GREEN_L);
  // Horns
  blob(pc, hx - 3, hy - 6, 1.4, 2.2, YEL, YEL_D, YEL_L);
  blob(pc, hx + 1, hy - 6.5, 1.4, 2.2, YEL, YEL_D, YEL_L);
  // Nostrils
  pc.set(hx + 8, hy + 1, GREEN_D);
  // Eyes
  const ex = hx + 1;
  const ey = hy - 2;
  if (frame === 3) {
    // Spinning: little spirals
    pc.disc(ex, ey, 2, WHITE);
    pc.set(ex, ey, K);
    pc.set(ex + 1, ey - 1, K);
    pc.set(ex - 1, ey + 1, K);
  } else if (frame === 4) {
    // Squeezed shut
    pc.rect(ex - 2, ey, 4, 1, K);
    pc.set(ex - 2, ey - 1, K);
  } else {
    pc.disc(ex, ey, 2, WHITE);
    pc.rect(ex, ey - 1, 2, 2, K);
    if (frame === 5 || big) pc.line(ex - 2, ey - 4, ex + 2, ey - 2, K);
  }
  // Mouth: a grin, open to roar on a big bound
  if (big || frame === 5) {
    pc.rect(hx + 3, hy + 3, 6, 2, RED_D);
    pc.set(hx + 4, hy + 3, WHITE);
    pc.set(hx + 7, hy + 3, WHITE);
  } else if (frame === 3) {
    pc.rect(hx + 3, hy + 4, 5, 1, K);
    pc.rect(hx + 6, hy + 5, 2, 2, PINK);
  } else {
    pc.line(hx + 3, hy + 4, hx + 8, hy + 3, GREEN_D);
  }
  // Seams where the vinyl panels are welded
  pc.line(bodyCx - brx + 3, bodyCy, bodyCx - 4, bodyCy - bry + 2, GREEN_D);
  if (frame === 4) {
    // A seam splits: air rushes out in white puffs
    pc.rect(bodyCx - 8, bodyCy - 1, 6, 2, K);
    pc.rect(bodyCx - 7, bodyCy - 1, 4, 1, WHITE);
    for (const [px, py] of [
      [bodyCx - 11, bodyCy - 4],
      [bodyCx - 13, bodyCy - 7],
      [bodyCx - 9, bodyCy - 8],
    ])
      pc.disc(px, py, 1.4, WHITE);
  }
  if (frame === 5) {
    // Patches over the burst seams
    pc.rect(bodyCx - 8, bodyCy - 2, 5, 4, CREAM);
    pc.line(bodyCx - 8, bodyCy - 2, bodyCx - 4, bodyCy + 1, RED);
    pc.line(bodyCx - 4, bodyCy - 2, bodyCx - 8, bodyCy + 1, RED);
  }
  pc.outline(K);
  return pc;
}

/** Little Toss's ring-toss hoop: a red and white striped ring */
function ringHoop(): PixelCanvas {
  const pc = new PixelCanvas(11, 11);
  for (let y = 0; y < 11; y++)
    for (let x = 0; x < 11; x++) {
      const d = Math.sqrt((x - 5) ** 2 + (y - 5) ** 2);
      if (d > 5.2 || d < 3) continue;
      const a = Math.atan2(y - 5, x - 5);
      pc.set(x, y, Math.floor((a + Math.PI) / (Math.PI / 4)) % 2 ? RED : CREAM);
    }
  pc.set(3, 2, WHITE);
  pc.outline(K);
  return pc;
}

/** A bunting pole: a striped pole with strings of little flags both ways */
function buntingPole(): PixelCanvas {
  const pc = new PixelCanvas(44, 32);
  const flags = [RED, YEL, BLUE, GREEN, PINK];
  // The strings sag from the top of the pole
  for (let x = 0; x < 44; x++) {
    const d = Math.abs(x - 22);
    const y = 3 + Math.round(d * 0.12);
    pc.set(x, y, STEEL_D);
    if (x % 5 === 2 && d > 2) {
      const c = flags[Math.floor(x / 5) % flags.length];
      for (let k = 0; k < 3; k++) pc.rect(x - 1 + Math.floor(k / 2), y + 1 + k, 3 - k, 1, c);
    }
  }
  // The pole with a ball on top
  for (let y = 3; y < 32; y++) pc.rect(21, y, 2, 1, Math.floor(y / 3) % 2 ? RED : CREAM);
  pc.disc(22, 2, 1.6, YEL);
  pc.rect(19, 30, 6, 2, WOOD_D);
  pc.outline(K);
  return pc;
}

/** A candy-striped tent with a scalloped edge and a pennant on top */
function candyTent(): PixelCanvas {
  const pc = new PixelCanvas(32, 28);
  // Roof: a cone of stripes
  for (let y = 4; y < 14; y++) {
    const half = Math.round(2 + (y - 4) * 1.4);
    for (let x = 16 - half; x <= 16 + half; x++) pc.set(x, y, Math.floor((x - 16) / 3 + 10) % 2 ? RED : CREAM);
  }
  // Scalloped edge
  for (let x = 2; x < 31; x++) {
    pc.set(x, 14, Math.floor(x / 4) % 2 ? RED : CREAM);
    if (x % 4 !== 0) pc.set(x, 15, Math.floor(x / 4) % 2 ? RED : CREAM);
  }
  // Walls and the open flap
  for (let y = 15; y < 28; y++) for (let x = 4; x < 28; x++) pc.set(x, y, Math.floor(x / 3) % 2 ? RED_L : CREAM);
  pc.rect(13, 18, 6, 10, hex('#1e1b4b'));
  pc.line(13, 18, 11, 27, RED);
  pc.line(18, 18, 20, 27, RED);
  // Pennant
  pc.rect(16, 0, 1, 4, STEEL_D);
  pc.rect(17, 0, 3, 1, YEL);
  pc.rect(17, 1, 2, 1, YEL);
  pc.outline(K);
  return pc;
}

/** A bunch of balloons tied to a little sandbag */
function balloonBunch(): PixelCanvas {
  const pc = new PixelCanvas(18, 32);
  const balls: [number, number, RGBA, RGBA][] = [
    [5, 5, RED, RED_D],
    [12, 4, BLUE, BLUE_D],
    [9, 9, YEL, YEL_D],
    [4, 12, GREEN, GREEN_D],
    [14, 11, PINK, PINK_D],
  ];
  for (const [bx, by] of balls) pc.line(bx, by + 3, 9, 27, STEEL);
  for (const [bx, by, c, d] of balls) blob(pc, bx, by, 3.2, 3.8, c, d, WHITE);
  pc.rect(7, 27, 5, 4, WOOD);
  pc.rect(7, 27, 5, 1, WOOD_L);
  pc.rect(7, 30, 5, 1, WOOD_D);
  pc.outline(K);
  return pc;
}

/** A kiddie Ferris wheel: a small wheel of coloured cars on an A-frame */
function ferrisWheel(): PixelCanvas {
  const pc = new PixelCanvas(48, 48);
  const cx = 24;
  const cy = 20;
  const r = 16;
  // Frame legs
  pc.line(cx, cy, cx - 12, 47, STEEL_D);
  pc.line(cx + 1, cy, cx - 11, 47, STEEL_D);
  pc.line(cx, cy, cx + 12, 47, STEEL_D);
  pc.line(cx + 1, cy, cx + 13, 47, STEEL_D);
  pc.rect(cx - 15, 46, 31, 2, WOOD_D);
  // Rim and spokes
  for (let k = 0; k < 64; k++) {
    const a = (k / 64) * Math.PI * 2;
    pc.set(Math.round(cx + Math.cos(a) * r), Math.round(cy + Math.sin(a) * r), k % 8 < 4 ? RED : CREAM);
  }
  for (let k = 0; k < 8; k++) {
    const a = (k / 8) * Math.PI * 2;
    pc.line(cx, cy, Math.round(cx + Math.cos(a) * r), Math.round(cy + Math.sin(a) * r), STEEL);
  }
  pc.disc(cx, cy, 2.2, YEL);
  // Cars hanging off the rim
  const cars = [RED, YEL, BLUE, GREEN, PINK, PURPLE, RED, BLUE];
  for (let k = 0; k < 8; k++) {
    const a = (k / 8) * Math.PI * 2 + 0.2;
    const x = Math.round(cx + Math.cos(a) * r);
    const y = Math.round(cy + Math.sin(a) * r);
    pc.rect(x - 2, y + 1, 5, 3, cars[k]);
    pc.rect(x - 2, y + 1, 5, 1, WHITE);
  }
  pc.outline(K);
  return pc;
}

/** A prize stand: a striped awning over a counter with teddies and a cup */
function prizeStand(): PixelCanvas {
  const pc = new PixelCanvas(32, 26);
  // Posts and back wall
  pc.rect(2, 6, 28, 20, hex('#312e81'));
  pc.rect(1, 6, 2, 20, WOOD_D);
  pc.rect(29, 6, 2, 20, WOOD_D);
  // Awning with a scalloped edge
  for (let x = 0; x < 32; x++) {
    const c = Math.floor(x / 4) % 2 ? YEL : RED;
    pc.rect(x, 1, 1, 5, c);
    if (x % 4 !== 3) pc.set(x, 6, c);
  }
  pc.rect(0, 0, 32, 1, RED_D);
  // Prizes on the shelf: two teddies (blobs) and a golden cup
  pc.rect(4, 13, 24, 1, WOOD);
  blob(pc, 8, 10, 2.4, 2.4, PINK, PINK_D, PINK_L);
  pc.disc(6.5, 8, 1, PINK);
  pc.disc(9.5, 8, 1, PINK);
  blob(pc, 23, 10, 2.4, 2.4, BLUE, BLUE_D, BLUE_L);
  pc.disc(21.5, 8, 1, BLUE);
  pc.disc(24.5, 8, 1, BLUE);
  pc.rect(14, 8, 4, 3, YEL);
  pc.rect(15, 11, 2, 1, YEL_D);
  pc.rect(14, 12, 4, 1, YEL);
  pc.set(13, 9, YEL);
  pc.set(18, 9, YEL);
  // Counter
  pc.rect(1, 18, 30, 8, RED);
  for (let x = 1; x < 31; x += 4) pc.rect(x, 18, 2, 8, CREAM);
  pc.rect(1, 18, 30, 1, WOOD_L);
  pc.outline(K);
  return pc;
}

export function buildFairArt(): ClockSprite[] {
  const out: ClockSprite[] = [];
  for (let f = 0; f < 4; f++) out.push({ name: `e_balloon_hound${f}`, pc: balloonHound(f), mirror: true });
  for (let f = 0; f < 4; f++) out.push({ name: `e_jack_crate${f}`, pc: jackCrate(f), mirror: true });
  for (let f = 0; f < 3; f++) out.push({ name: `e_streamer_snake${f}`, pc: streamerSnake(f), mirror: true });
  for (let f = 0; f < 4; f++) out.push({ name: `e_bouncy_ball${f}`, pc: bouncyBall(f), mirror: true });
  for (let f = 0; f < 6; f++) out.push({ name: `b_grand_puff${f}`, pc: grandPuff(f), mirror: true });
  out.push({ name: 'o_quest_hoop', pc: ringHoop(), mirror: false });
  out.push({ name: 'd_bunting_pole', pc: buntingPole(), mirror: false });
  out.push({ name: 'd_candy_tent', pc: candyTent(), mirror: false });
  out.push({ name: 'd_balloon_bunch', pc: balloonBunch(), mirror: false });
  out.push({ name: 'd_ferris_wheel', pc: ferrisWheel(), mirror: false });
  out.push({ name: 'd_prize_stand', pc: prizeStand(), mirror: false });
  return out;
}
