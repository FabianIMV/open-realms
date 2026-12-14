// ============================================================================
// Art of R-25 Pastel Reverie, drawn in code (pixel-art): the Floatie Telly,
// the Pool Ducky, the Daydream Moth and the Doorling, the Dreaming Set,
// Little Pom's bunny nightlight and the decoration (a lone door standing in
// the field, a giant daisy and an empty swing set).
// ============================================================================

import { hex, PixelCanvas } from './pixels';
import { PAL } from './palette';
import type { ClockSprite } from './clockArt';

const K = PAL.k;
const WHITE = hex('#ffffff');
const PINK = hex('#f9a8d4');
const PINK_L = hex('#fbcfe8');
const PINK_D = hex('#ec4899');
const LILAC = hex('#c4b5fd');
const LILAC_L = hex('#ede9fe');
const LILAC_D = hex('#8b5cf6');
const SKY = hex('#bae6fd');
const SKY_L = hex('#e0f2fe');
const SKY_D = hex('#7dd3fc');
const MINT = hex('#86efac');
const MINT_L = hex('#bbf7d0');
const MINT_D = hex('#22c55e');
const BUTTER = hex('#fde68a');
const BUTTER_L = hex('#fef9c3');
const BUTTER_D = hex('#f59e0b');
const PEACH = hex('#fdba74');
const CREAM = hex('#fdf4ff');
const PLUM = hex('#6d28d9');
const WOOD = hex('#e9d5ff');
const WOOD_D = hex('#a78bfa');

/** An ellipse filled with `c(x, y)` */
function oval(pc: PixelCanvas, cx: number, cy: number, rx: number, ry: number, c: (x: number, y: number) => [number, number, number, number]): void {
  for (let y = Math.floor(cy - ry); y <= Math.ceil(cy + ry); y++) {
    for (let x = Math.floor(cx - rx); x <= Math.ceil(cx + rx); x++) {
      const dx = (x - cx) / rx;
      const dy = (y - cy) / ry;
      if (dx * dx + dy * dy <= 1) pc.set(x, y, c(x, y));
    }
  }
}

/** Soft pastel static on a screen (a different pattern for each `seed`) */
function staticNoise(pc: PixelCanvas, x0: number, y0: number, w: number, h: number, seed: number): void {
  const cols = [WHITE, SKY_L, PINK_L, LILAC_L, MINT_L];
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      const n = ((x * 31 + y * 17 + seed * 13) * 2654435761) >>> 0;
      pc.set(x0 + x, y0 + y, cols[(n >>> 7) % cols.length]);
    }
  }
}

/**
 * Floatie Telly: an old television with rabbit-ear antennae that bobs in
 * the air. 0/1 bob with soft static, 2 the screen fills with bright static
 * before it spits a spark. Faces right (the knobs are on its right side).
 */
function floatieTelly(frame: number): PixelCanvas {
  const pc = new PixelCanvas(15, 15);
  // Antennae
  pc.line(5, 4, 3, 0, LILAC_D);
  pc.line(9, 4, 11, 0, LILAC_D);
  pc.set(3, 0, PINK);
  pc.set(11, 0, PINK);
  // Cabinet
  pc.rect(1, 4, 13, 10, LILAC);
  pc.rect(1, 4, 13, 1, LILAC_L);
  pc.rect(1, 13, 13, 1, LILAC_D);
  // Screen
  if (frame === 2) {
    staticNoise(pc, 2, 6, 8, 6, 7);
    pc.set(4, 8, PINK_D);
    pc.set(7, 9, PINK_D);
  } else {
    pc.rect(2, 6, 8, 6, SKY_L);
    staticNoise(pc, 3, 7 + frame, 6, 2, frame);
    // A sleepy little face on the screen
    pc.set(4, 8 + (frame ? 0 : 1), PLUM);
    pc.set(7, 8 + (frame ? 0 : 1), PLUM);
  }
  // Knobs
  pc.set(12, 7, PINK_D);
  pc.set(12, 10, PINK_D);
  // Tiny feet that dangle
  pc.set(3, 14, LILAC_D);
  pc.set(11, 14, LILAC_D);
  pc.outline(K);
  return pc;
}

/**
 * Pool Ducky: a rubber duck. 0/1 waddle, 2 hops with its wings up.
 * Faces right.
 */
function poolDucky(frame: number): PixelCanvas {
  const pc = new PixelCanvas(15, 13);
  const up = frame === 2 ? 1 : 0;
  // Body
  oval(pc, 6.5, 8.5 - up, 5.5, 3.6, (_x, y) => (y < 7 - up ? BUTTER_L : y > 10 - up ? BUTTER_D : BUTTER));
  // Tail
  pc.set(1, 6 - up, BUTTER);
  pc.set(0, 5 - up, BUTTER);
  // Head
  pc.disc(10.5, 4 - up, 3, BUTTER);
  pc.set(10, 2 - up, BUTTER_L);
  pc.set(11, 3 - up, K);
  // Beak
  pc.rect(13, 4 - up, 2, 2, PEACH);
  // Wing
  if (up) {
    pc.line(5, 6, 3, 3, BUTTER_D);
    pc.line(6, 6, 4, 3, BUTTER);
  } else {
    pc.rect(4, 8, 4, 2, BUTTER_D);
  }
  // Little feet
  const step = frame === 1 ? 1 : 0;
  if (!up) {
    pc.set(5 + step, 12, PEACH);
    pc.set(8 - step, 12, PEACH);
  }
  pc.outline(K);
  return pc;
}

/**
 * Daydream Moth: a soft fuzzy moth with spotted pastel wings. 0/1 flap.
 * Faces right.
 */
function daydreamMoth(frame: number): PixelCanvas {
  const pc = new PixelCanvas(16, 12);
  const open = frame === 0;
  // Wings
  if (open) {
    oval(pc, 4.5, 4, 4, 3.5, (x) => (x < 3 ? LILAC_L : LILAC));
    oval(pc, 5, 8.5, 3, 2.5, () => PINK_L);
    oval(pc, 11.5, 4, 4, 3.5, (x) => (x > 13 ? LILAC_L : LILAC));
    oval(pc, 11, 8.5, 3, 2.5, () => PINK_L);
    pc.disc(4, 4, 1.2, PINK);
    pc.disc(12, 4, 1.2, PINK);
  } else {
    oval(pc, 6, 4, 3, 3.5, () => LILAC);
    oval(pc, 10, 4, 3, 3.5, () => LILAC_L);
    oval(pc, 8, 9, 3, 2, () => PINK_L);
  }
  // Fuzzy body
  pc.rect(7, 3, 2, 7, CREAM);
  pc.set(7, 10, LILAC);
  // Head and feathery antennae
  pc.rect(8, 2, 2, 2, CREAM);
  pc.line(9, 1, 11, 0, LILAC_D);
  pc.line(8, 1, 6, 0, LILAC_D);
  pc.set(9, 2, K);
  pc.outline(K);
  return pc;
}

/**
 * Doorling: a little pastel door on two stubby legs, with a round knob.
 * 0/1 toddle, 2 creaks open (you see the dream behind it), 3 charges with
 * the door ajar. Faces right.
 */
function doorling(frame: number): PixelCanvas {
  const pc = new PixelCanvas(12, 17);
  const step = frame === 1 ? 1 : 0;
  // Frame
  pc.rect(1, 0, 10, 15, SKY_D);
  // Door leaf
  if (frame >= 2) {
    // Open: behind the door, a starry dream
    pc.rect(2, 1, 8, 13, LILAC_D);
    pc.set(4, 4, BUTTER_L);
    pc.set(7, 8, WHITE);
    pc.set(5, 11, BUTTER_L);
    pc.rect(2, 1, frame === 2 ? 3 : 2, 13, SKY_L);
  } else {
    pc.rect(2, 1, 8, 13, SKY);
    pc.rect(3, 2, 6, 4, SKY_L);
    pc.rect(3, 8, 6, 4, SKY_L);
    // Two little eyes peek from the top panel
    pc.set(4, 4, PLUM);
    pc.set(7, 4, PLUM);
    pc.set(8, 7, PINK_D);
  }
  // Legs
  pc.rect(3 + step, 15, 2, 2, PINK);
  pc.rect(7 - step, 15, 2, 2, PINK);
  pc.outline(K);
  return pc;
}

/**
 * The Dreaming Set: a big old television that drifts on two puffy clouds,
 * with a sleepy face drawn in pastel static. 0/1 drift (the static rolls),
 * 2 dashes away dizzy after a drop, 3 hurt (the screen flashes).
 * Faces right (its knobs are on the right).
 */
function dreamingSet(frame: number): PixelCanvas {
  const pc = new PixelCanvas(44, 36);
  // Rabbit-ear antennae with little stars on the tips
  pc.line(16, 7, 10, 0, LILAC_D);
  pc.line(24, 7, 30, 0, LILAC_D);
  pc.disc(10, 1, 1.4, BUTTER);
  pc.disc(30, 1, 1.4, BUTTER);
  // Cabinet: lilac with a pink trim
  pc.rect(3, 7, 38, 22, LILAC);
  pc.rect(3, 7, 38, 2, LILAC_L);
  pc.rect(3, 27, 38, 2, LILAC_D);
  pc.rect(2, 8, 1, 20, LILAC_D);
  pc.rect(41, 8, 1, 20, LILAC_D);
  // Screen
  pc.rect(6, 10, 26, 16, PINK_L);
  if (frame === 3) {
    pc.rect(7, 11, 24, 14, WHITE);
  } else {
    staticNoise(pc, 7, 11, 24, 14, frame);
    // Its face, drawn in the static
    if (frame === 2) {
      // Dizzy: spiral eyes and a wobbly mouth
      for (const ex of [13, 24]) {
        pc.set(ex, 15, PLUM);
        pc.set(ex + 1, 15, PLUM);
        pc.set(ex + 1, 16, PLUM);
        pc.set(ex, 17, PLUM);
        pc.set(ex - 1, 16, PLUM);
      }
      for (let x = 15; x <= 23; x++) pc.set(x, 21 + (x % 2), PLUM);
    } else {
      // Sleepy closed eyes and a soft smile
      pc.line(11, 16, 13, 17, PLUM);
      pc.line(13, 17, 15, 16, PLUM);
      pc.line(22, 16, 24, 17, PLUM);
      pc.line(24, 17, 26, 16, PLUM);
      pc.set(10, 19, PINK);
      pc.set(27, 19, PINK);
      pc.line(16, 21, 18, 22, PLUM);
      pc.line(18, 22, 20, 22, PLUM);
      pc.line(20, 22, 22, 21, PLUM);
    }
  }
  // Knobs and a speaker grille
  pc.disc(36.5, 13, 2, PINK);
  pc.set(36, 12, PINK_L);
  pc.disc(36.5, 19, 2, SKY);
  pc.set(36, 18, SKY_L);
  for (let y = 23; y < 26; y++) pc.rect(34, y, 5, 1, y % 2 ? LILAC_D : LILAC);
  // Two puffy clouds it floats on
  const puff = frame === 1 ? 1 : 0;
  for (const cx of [9, 33]) {
    oval(pc, cx, 32 - puff, 7, 3.4, (_x, y) => (y < 31 - puff ? WHITE : SKY_L));
    pc.disc(cx - 3, 30 - puff, 2.4, WHITE);
    pc.disc(cx + 2, 29 - puff, 2.8, WHITE);
  }
  pc.outline(K);
  return pc;
}

/** Little Pom's bunny nightlight: a round lamp shaped like a sleepy bunny */
function bunnyNightlight(): PixelCanvas {
  const pc = new PixelCanvas(10, 12);
  // Ears
  pc.rect(2, 0, 2, 4, PINK_L);
  pc.rect(6, 0, 2, 4, PINK_L);
  pc.set(3, 1, PINK);
  pc.set(6, 1, PINK);
  // Glowing head
  oval(pc, 4.5, 6.5, 4, 3.5, (_x, y) => (y < 5 ? BUTTER_L : BUTTER));
  pc.set(3, 6, PLUM);
  pc.set(6, 6, PLUM);
  pc.set(4, 8, PINK);
  pc.set(5, 8, PINK);
  // Base
  pc.rect(1, 10, 8, 2, LILAC);
  pc.outline(K);
  return pc;
}

/** A lone door standing in the field, a little ajar, with nothing behind it */
function loneDoor(): PixelCanvas {
  const pc = new PixelCanvas(16, 30);
  // Frame
  pc.rect(1, 0, 14, 29, WOOD_D);
  pc.rect(2, 1, 12, 28, WOOD);
  // Through the gap: a sliver of starry night sky
  pc.rect(3, 2, 3, 27, hex('#4c1d95'));
  pc.set(4, 6, BUTTER_L);
  pc.set(4, 17, WHITE);
  pc.set(3, 23, BUTTER_L);
  // The door leaf, swung a little open
  pc.rect(6, 2, 7, 27, PINK_L);
  pc.rect(7, 4, 5, 9, PINK);
  pc.rect(7, 16, 5, 10, PINK);
  pc.rect(8, 5, 3, 7, PINK_L);
  pc.rect(8, 17, 3, 8, PINK_L);
  pc.set(7, 15, BUTTER_D);
  // A step in front
  pc.rect(0, 29, 16, 1, WOOD_D);
  pc.outline(K);
  return pc;
}

/** A giant daisy, taller than you, nodding over the grass */
function giantFlower(): PixelCanvas {
  const pc = new PixelCanvas(20, 32);
  // Stem with two leaves
  pc.rect(9, 13, 2, 19, MINT_D);
  oval(pc, 5, 22, 4, 1.8, () => MINT);
  oval(pc, 15, 26, 4, 1.8, () => MINT);
  pc.set(6, 21, MINT_L);
  pc.set(14, 25, MINT_L);
  // Petals
  for (let k = 0; k < 10; k++) {
    const a = (k / 10) * Math.PI * 2;
    oval(pc, 10 + Math.cos(a) * 5.5, 8 + Math.sin(a) * 5.5, 2.6, 2.6, () => (k % 2 ? WHITE : PINK_L));
  }
  // The heart, with a gentle sleeping face
  pc.disc(10, 8, 3.4, BUTTER);
  pc.set(8, 8, BUTTER_D);
  pc.set(9, 9, BUTTER_D);
  pc.set(12, 8, BUTTER_D);
  pc.set(11, 9, BUTTER_D);
  pc.set(10, 10, PINK_D);
  pc.outline(K);
  return pc;
}

/** An empty swing set in pastel colors, one swing still rocking a little */
function swingSet(): PixelCanvas {
  const pc = new PixelCanvas(30, 26);
  // A-frame legs
  pc.line(2, 25, 6, 1, SKY_D);
  pc.line(10, 25, 6, 1, SKY_D);
  pc.line(19, 25, 23, 1, SKY_D);
  pc.line(27, 25, 23, 1, SKY_D);
  // Top bar
  pc.rect(5, 0, 20, 2, PINK);
  pc.rect(5, 0, 20, 1, PINK_L);
  // Two swings
  pc.line(11, 2, 11, 17, LILAC_D);
  pc.line(15, 2, 15, 17, LILAC_D);
  pc.rect(10, 17, 7, 2, BUTTER);
  pc.line(18, 2, 19, 15, LILAC_D);
  pc.line(21, 2, 22, 15, LILAC_D);
  pc.rect(18, 15, 6, 2, MINT);
  pc.outline(K);
  return pc;
}

export function buildReverieArt(): ClockSprite[] {
  const out: ClockSprite[] = [];
  for (let f = 0; f < 3; f++) out.push({ name: `e_floatie_telly${f}`, pc: floatieTelly(f), mirror: true });
  for (let f = 0; f < 3; f++) out.push({ name: `e_pool_ducky${f}`, pc: poolDucky(f), mirror: true });
  for (let f = 0; f < 2; f++) out.push({ name: `e_daydream_moth${f}`, pc: daydreamMoth(f), mirror: true });
  for (let f = 0; f < 4; f++) out.push({ name: `e_doorling${f}`, pc: doorling(f), mirror: true });
  for (let f = 0; f < 4; f++) out.push({ name: `b_dreaming_set${f}`, pc: dreamingSet(f), mirror: true });
  out.push({ name: 'o_quest_nightlight', pc: bunnyNightlight(), mirror: false });
  out.push({ name: 'd_lone_door', pc: loneDoor(), mirror: false });
  out.push({ name: 'd_giant_flower', pc: giantFlower(), mirror: false });
  out.push({ name: 'd_swing_set', pc: swingSet(), mirror: false });
  return out;
}
