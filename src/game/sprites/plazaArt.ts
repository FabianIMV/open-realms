// ============================================================================
// Art of R-28 Dusk Plaza, drawn in code (pixel-art): the Runaway Cart (rolling
// and tipped over), the Floor Sweeper, the Mannequin (posed and shuffling),
// the Food Court Gull, the Marble Bust, your own shopping cart, Little
// Pretzel's arcade token and the decoration (potted palms, busts on plinths,
// neon signs, benches and dry fountains).
// ============================================================================

import { hex, PixelCanvas } from './pixels';
import { PAL } from './palette';
import type { ClockSprite } from './clockArt';

const K = PAL.k;
const WHITE = hex('#ffffff');
const PINK = hex('#f9a8d4');
const PINK_D = hex('#db2777');
const PINK_L = hex('#fce7f3');
const TEAL = hex('#2dd4bf');
const TEAL_D = hex('#0f766e');
const TEAL_L = hex('#99f6e4');
const STEEL = hex('#94a3b8');
const STEEL_L = hex('#cbd5e1');
const STEEL_D = hex('#475569');
const RUST = hex('#b45309');
const RUST_D = hex('#78350f');
const YELLOW = hex('#facc15');
const YELLOW_L = hex('#fef08a');
const ORANGE = hex('#fb923c');
const MARBLE = hex('#f1f5f9');
const MARBLE_S = hex('#cbd5e1');
const MARBLE_D = hex('#94a3b8');
const VEIN = hex('#a5b4fc');
const PURPLE = hex('#a78bfa');
const GREEN = hex('#4ade80');
const GREEN_D = hex('#15803d');
const BROWN = hex('#92400e');
const SKY = hex('#7dd3fc');

/**
 * A shopping cart: a wire basket on a frame with two wheels, the handle on
 * the left. `rusty` for a runaway one, pink for yours; `wheel` turns the
 * spokes. 15x12, faces right (handle at the back).
 */
function cartBody(rusty: boolean, wheel: number): PixelCanvas {
  const pc = new PixelCanvas(15, 12);
  const wire = rusty ? STEEL : STEEL_L;
  const wireD = rusty ? STEEL_D : STEEL;
  // Handle
  pc.rect(0, 1, 3, 1, rusty ? RUST : PINK_D);
  pc.rect(2, 1, 1, 3, wireD);
  // Basket: a grid of wire that leans in at the bottom
  for (let y = 2; y < 8; y++) {
    const x0 = 3 + (y > 5 ? 1 : 0);
    const x1 = 14 - (y > 5 ? 1 : 0);
    for (let x = x0; x <= x1; x++) {
      const edge = y === 2 || y === 7 || x === x0 || x === x1;
      if (edge || x % 2 === 0 || y % 2 === 1) pc.set(x, y, edge ? wire : wireD);
    }
  }
  pc.rect(3, 2, 12, 1, rusty ? STEEL_L : WHITE);
  if (rusty) {
    pc.set(8, 4, RUST);
    pc.set(11, 6, RUST);
    pc.set(5, 5, RUST_D);
  } else {
    // A pink tag on the front
    pc.rect(11, 3, 3, 2, PINK);
    pc.set(11, 3, PINK_L);
  }
  // Frame and wheels
  pc.rect(4, 8, 10, 1, wireD);
  for (const wx of [5, 12]) {
    pc.rect(wx - 1, 9, 3, 3, K);
    pc.set(wx, 10, wheel % 2 ? STEEL_L : STEEL_D);
    pc.set(wx + (wheel % 2 ? 1 : -1), 9 + (wheel % 2), STEEL);
  }
  return pc;
}

/** Runaway Cart: 0/1 rolling (the wheels turn), 2 tipped over on its side */
function runawayCart(frame: number): PixelCanvas {
  if (frame < 2) {
    const pc = cartBody(true, frame);
    pc.outline(K);
    return pc;
  }
  // On its side: the basket lies flat, the wheels in the air
  const pc = new PixelCanvas(15, 12);
  const src = cartBody(true, 0);
  for (let y = 0; y < src.h; y++)
    for (let x = 0; x < src.w; x++) {
      const a = src.alpha(x, y);
      if (!a) continue;
      // Rotate a quarter turn and squash into the bottom of the canvas
      const nx = Math.min(14, Math.floor((y * 15) / 12));
      const ny = 11 - Math.floor((x * 8) / 15);
      pc.set(nx, ny, src.get(x, y));
    }
  pc.set(7, 2, YELLOW);
  pc.set(9, 1, YELLOW);
  pc.outline(K);
  return pc;
}

/**
 * Floor Sweeper: a round little cleaning robot with a lamp on its lid and
 * two spinning brushes. 0/1 brushes spin. 16x10, faces right.
 */
function floorSweeper(frame: number): PixelCanvas {
  const pc = new PixelCanvas(16, 10);
  // Body
  pc.rect(2, 2, 12, 6, TEAL);
  pc.rect(3, 1, 10, 1, TEAL_L);
  pc.rect(2, 2, 12, 1, TEAL_L);
  pc.rect(2, 7, 12, 1, TEAL_D);
  // A bumper stripe and a blinking lamp
  pc.rect(2, 5, 12, 1, PINK);
  pc.rect(7, 0, 2, 1, frame ? YELLOW_L : ORANGE);
  // A little sensor eye at the front
  pc.set(12, 3, K);
  pc.set(11, 3, WHITE);
  // Brushes under it
  for (const bx of [3, 12]) {
    pc.rect(bx - 2, 8, 4, 2, STEEL_D);
    pc.set(bx - 2 + frame * 2, 9, STEEL_L);
    pc.set(bx - 1 + (1 - frame) * 2, 8, STEEL_L);
  }
  pc.outline(K);
  return pc;
}

/**
 * Mannequin: a faceless shop dummy in a pastel outfit. 0 posed (one arm up,
 * frozen), 1/2 shuffling after you. 10x21, faces right.
 */
function mannequin(frame: number): PixelCanvas {
  const pc = new PixelCanvas(10, 21);
  const SKINM = hex('#f5e1d0');
  const SKINM_D = hex('#d9bfa8');
  // Head (no face, only a seam)
  pc.rect(3, 0, 4, 4, SKINM);
  pc.set(6, 1, SKINM_D);
  pc.rect(4, 4, 2, 1, SKINM_D);
  // Pastel jacket
  pc.rect(2, 5, 6, 6, PURPLE);
  pc.rect(2, 5, 6, 1, hex('#c4b5fd'));
  pc.rect(4, 6, 2, 5, PINK);
  // Arms
  if (frame === 0) {
    pc.rect(8, 2, 1, 4, SKINM);
    pc.set(9, 1, SKINM);
    pc.rect(1, 6, 1, 4, SKINM);
  } else {
    const s = frame === 1 ? 0 : 1;
    pc.rect(1, 6 + s, 1, 4, SKINM);
    pc.rect(8, 6 + (1 - s), 1, 4, SKINM);
  }
  // Trousers and legs
  pc.rect(2, 11, 6, 3, TEAL_D);
  if (frame === 2) {
    pc.rect(2, 14, 2, 5, TEAL_D);
    pc.rect(6, 14, 2, 4, TEAL_D);
    pc.rect(6, 18, 2, 1, SKINM_D);
  } else {
    pc.rect(2, 14, 2, 5, TEAL_D);
    pc.rect(6, 14, 2, 5, TEAL_D);
  }
  // A stand pole and base when posed, shoes otherwise
  if (frame === 0) {
    pc.rect(4, 19, 2, 1, STEEL);
    pc.rect(2, 20, 6, 1, STEEL_D);
  } else {
    pc.rect(1, 19, 3, 1, K);
    pc.rect(6, 19, 3, 1, K);
  }
  pc.outline(K);
  return pc;
}

/**
 * Food Court Gull: a white gull with grey wings and a yellow beak. 0/1 flap,
 * 2 swooping (wings back), 3 flying off with an orb in its beak. 14x10.
 */
function courtGull(frame: number): PixelCanvas {
  const pc = new PixelCanvas(14, 10);
  const GREYW = hex('#9ca3af');
  // Body and head
  pc.rect(3, 4, 7, 3, WHITE);
  pc.rect(9, 3, 3, 3, WHITE);
  pc.set(11, 4, K);
  pc.rect(12, 5, 2, 1, YELLOW);
  pc.set(13, 5, ORANGE);
  pc.rect(1, 4, 2, 2, GREYW);
  // Wings
  if (frame === 0 || frame === 3) {
    pc.rect(4, 1, 4, 3, GREYW);
    pc.rect(5, 0, 2, 1, GREYW);
    pc.set(4, 1, hex('#374151'));
  } else if (frame === 1) {
    pc.rect(4, 6, 5, 3, GREYW);
    pc.set(4, 8, hex('#374151'));
  } else {
    pc.rect(2, 3, 6, 2, GREYW);
    pc.set(2, 3, hex('#374151'));
  }
  // Feet tucked
  pc.set(6, 7, ORANGE);
  if (frame === 3) {
    pc.rect(12, 6, 2, 2, PURPLE);
    pc.set(12, 6, hex('#e9d5ff'));
  }
  pc.outline(K);
  return pc;
}

/**
 * The Marble Bust: a big marble head and shoulders on a round marble ball
 * that it rolls on. 0/1 rolling (the veins of the ball turn), 2 tumbling
 * (tipped, eyes wide), 3 hurt (dripping wet). 28x28, faces right.
 */
function marbleBust(frame: number): PixelCanvas {
  const pc = new PixelCanvas(28, 28);
  const tilt = frame === 2 ? 2 : 0;
  // The ball it rolls on
  pc.disc(14, 21, 6.5, MARBLE_S);
  pc.disc(13, 20, 5, MARBLE);
  for (let k = 0; k < 3; k++) {
    const a = (k * 2.1 + frame * 1.2) % 6.28;
    pc.set(14 + Math.round(Math.cos(a) * 4), 21 + Math.round(Math.sin(a) * 4), VEIN);
    pc.set(14 + Math.round(Math.cos(a + 0.4) * 3), 21 + Math.round(Math.sin(a + 0.4) * 3), MARBLE_D);
  }
  // Shoulders and chest (a classical drape)
  pc.rect(5 + tilt, 12, 18, 4, MARBLE);
  pc.rect(4 + tilt, 13, 20, 2, MARBLE);
  pc.rect(5 + tilt, 15, 18, 1, MARBLE_S);
  pc.line(8 + tilt, 12, 14 + tilt, 15, MARBLE_S);
  pc.line(15 + tilt, 12, 20 + tilt, 14, MARBLE_S);
  // Neck
  pc.rect(12 + tilt, 9, 5, 3, MARBLE);
  pc.rect(12 + tilt, 11, 5, 1, MARBLE_S);
  // Head with curly hair
  pc.rect(9 + tilt, 1, 11, 9, MARBLE);
  pc.rect(10 + tilt, 0, 9, 1, MARBLE);
  for (let x = 9; x < 20; x += 2) pc.disc(x + tilt, 1, 1.2, MARBLE_S);
  pc.disc(9 + tilt, 4, 1.4, MARBLE_S);
  // A stern face looking ahead: brow, blank eye, straight nose
  pc.rect(15 + tilt, 4, 4, 1, MARBLE_D);
  const eyeOpen = frame === 2;
  pc.rect(16 + tilt, 5, 2, eyeOpen ? 2 : 1, eyeOpen ? K : MARBLE_D);
  pc.rect(19 + tilt, 5, 1, 3, MARBLE_S);
  pc.rect(16 + tilt, 8, 3, 1, MARBLE_D);
  // A vein down the cheek
  pc.line(12 + tilt, 3, 13 + tilt, 8, VEIN);
  if (frame === 3) {
    // Dripping wet from the fountain
    for (const [x, y] of [
      [8, 10],
      [14, 17],
      [21, 13],
      [11, 3],
      [19, 9],
    ])
      pc.rect(x + tilt, y, 1, 2, SKY);
    pc.set(7, 16, SKY);
    pc.set(22, 18, SKY);
  }
  pc.outline(K);
  return pc;
}

/** Little Pretzel's lost arcade token: a gold coin with a star */
function arcadeToken(): PixelCanvas {
  const pc = new PixelCanvas(9, 9);
  pc.disc(4, 4, 4, YELLOW);
  pc.disc(4, 4, 3, hex('#eab308'));
  pc.rect(4, 2, 1, 5, YELLOW_L);
  pc.rect(2, 4, 5, 1, YELLOW_L);
  pc.set(2, 2, WHITE);
  pc.outline(K);
  return pc;
}

/** A potted palm: a teal planter with a fan of fronds */
function pottedPalm(): PixelCanvas {
  const pc = new PixelCanvas(16, 28);
  // Planter
  pc.rect(4, 21, 8, 7, TEAL);
  pc.rect(3, 21, 10, 2, TEAL_L);
  pc.rect(4, 26, 8, 2, TEAL_D);
  // Trunk
  for (let y = 9; y < 21; y++) pc.rect(7 + (y % 3 === 0 ? 1 : 0), y, 2, 1, y % 2 ? BROWN : hex('#b45309'));
  // Fronds
  const fronds: [number, number][] = [
    [-7, 3],
    [-6, -2],
    [-2, -6],
    [3, -6],
    [7, -2],
    [7, 3],
  ];
  for (const [dx, dy] of fronds) {
    pc.line(8, 9, 8 + dx, 9 + dy, GREEN);
    pc.line(8, 10, 8 + dx, 10 + dy, GREEN_D);
  }
  pc.disc(8, 9, 1.5, GREEN);
  pc.outline(K);
  return pc;
}

/** A small marble bust on a pink plinth */
function plinthBust(): PixelCanvas {
  const pc = new PixelCanvas(12, 24);
  pc.rect(2, 12, 8, 12, PINK);
  pc.rect(1, 11, 10, 2, PINK_L);
  pc.rect(1, 22, 10, 2, PINK_D);
  pc.rect(3, 14, 1, 7, PINK_L);
  // The bust
  pc.rect(2, 8, 8, 3, MARBLE);
  pc.rect(5, 6, 2, 2, MARBLE);
  pc.rect(3, 0, 6, 6, MARBLE);
  for (let x = 3; x < 9; x += 2) pc.set(x, 0, MARBLE_S);
  pc.rect(6, 2, 2, 1, MARBLE_D);
  pc.rect(8, 3, 1, 2, MARBLE_S);
  pc.line(4, 1, 4, 5, VEIN);
  pc.outline(K);
  return pc;
}

/** A neon sign in a script-like shape: a pink tube palm and a teal wave */
function neonSign(): PixelCanvas {
  const pc = new PixelCanvas(26, 14);
  pc.rect(0, 0, 26, 14, hex('#1e1b4b'));
  pc.rect(0, 0, 26, 1, hex('#312e81'));
  // A pink sun cut by stripes
  pc.disc(7, 7, 4.5, PINK);
  for (const y of [7, 9, 11]) pc.rect(2, y, 11, 1, hex('#1e1b4b'));
  pc.set(6, 4, PINK_L);
  // A teal wave
  for (let x = 14; x < 24; x++) pc.set(x, 7 + Math.round(Math.sin(x * 0.9) * 2), TEAL_L);
  for (let x = 14; x < 24; x++) pc.set(x, 10 + Math.round(Math.sin(x * 0.9 + 1) * 1), TEAL);
  // Mounting screws
  pc.set(1, 1, STEEL);
  pc.set(24, 1, STEEL);
  pc.outline(K);
  return pc;
}

/** A mall bench: pink slats on steel legs */
function mallBench(): PixelCanvas {
  const pc = new PixelCanvas(22, 10);
  pc.rect(1, 0, 20, 2, PINK);
  pc.rect(1, 0, 20, 1, PINK_L);
  pc.rect(0, 4, 22, 2, PINK);
  pc.rect(0, 4, 22, 1, PINK_L);
  pc.rect(0, 6, 22, 1, PINK_D);
  pc.rect(3, 2, 1, 2, STEEL);
  pc.rect(18, 2, 1, 2, STEEL);
  pc.rect(3, 7, 1, 3, STEEL_D);
  pc.rect(18, 7, 1, 3, STEEL_D);
  pc.outline(K);
  return pc;
}

/** A dry fountain: a marble basin with a column and no water at all */
function dryFountain(): PixelCanvas {
  const pc = new PixelCanvas(26, 16);
  // Basin
  pc.rect(1, 10, 24, 6, MARBLE);
  pc.rect(0, 9, 26, 2, MARBLE);
  pc.rect(0, 9, 26, 1, WHITE);
  pc.rect(1, 15, 24, 1, MARBLE_S);
  pc.line(4, 11, 9, 14, VEIN);
  pc.line(17, 11, 21, 13, VEIN);
  // Column and the empty top bowl
  pc.rect(11, 3, 4, 6, MARBLE);
  pc.rect(12, 3, 1, 6, WHITE);
  pc.rect(7, 1, 12, 2, MARBLE);
  pc.rect(7, 1, 12, 1, WHITE);
  // A couple of old coins in the dry basin
  pc.set(6, 12, YELLOW);
  pc.set(19, 13, YELLOW);
  pc.outline(K);
  return pc;
}

export function buildPlazaArt(): ClockSprite[] {
  const out: ClockSprite[] = [];
  for (let f = 0; f < 3; f++) out.push({ name: `e_runaway_cart${f}`, pc: runawayCart(f), mirror: true });
  for (let f = 0; f < 2; f++) out.push({ name: `e_floor_sweeper${f}`, pc: floorSweeper(f), mirror: true });
  for (let f = 0; f < 3; f++) out.push({ name: `e_mannequin${f}`, pc: mannequin(f), mirror: true });
  for (let f = 0; f < 4; f++) out.push({ name: `e_court_gull${f}`, pc: courtGull(f), mirror: true });
  for (let f = 0; f < 4; f++) out.push({ name: `b_marble_bust${f}`, pc: marbleBust(f), mirror: true });
  for (let f = 0; f < 2; f++) {
    const pc = cartBody(false, f);
    pc.outline(K);
    out.push({ name: `o_trolley${f}`, pc, mirror: true });
  }
  out.push({ name: 'o_quest_token', pc: arcadeToken(), mirror: false });
  out.push({ name: 'd_potted_palm', pc: pottedPalm(), mirror: false });
  out.push({ name: 'd_plinth_bust', pc: plinthBust(), mirror: false });
  out.push({ name: 'd_neon_sign', pc: neonSign(), mirror: false });
  out.push({ name: 'd_mall_bench', pc: mallBench(), mirror: false });
  out.push({ name: 'd_dry_fountain', pc: dryFountain(), mirror: false });
  return out;
}
