// ============================================================================
// Art of R-26 Humming Halls, drawn in code (pixel-art): the Flicker Tube, the
// Swivel Chair, the Caution Hopper and the Buzzfly, Old Flicker, Little
// Tack's glow yo-yo and the decoration (exit signs that tell the truth and
// exit signs that don't, a door set into a solid wall, a water cooler and a
// dusty office plant).
// ============================================================================

import { hex, PixelCanvas } from './pixels';
import { PAL } from './palette';
import type { ClockSprite } from './clockArt';

const K = PAL.k;
const WHITE = hex('#ffffff');
const TUBE = hex('#f7fbe8');
const TUBE_GLOW = hex('#fefce8');
const TUBE_DIM = hex('#b9b8a4');
const METAL = hex('#c8c9c2');
const METAL_L = hex('#e4e5de');
const METAL_D = hex('#8d8f86');
const METAL_DD = hex('#5d5f58');
const YELLOW = hex('#fde047');
const YELLOW_L = hex('#fef9c3');
const YELLOW_D = hex('#ca8a04');
const BEIGE = hex('#d9cba0');
const BEIGE_D = hex('#a89a6c');
const BROWN = hex('#6b5638');
const FABRIC = hex('#5b6b8c');
const FABRIC_L = hex('#7d8db0');
const FABRIC_D = hex('#3c4863');
const BLACK = hex('#22211c');
const GREEN = hex('#22c55e');
const GREEN_L = hex('#bbf7d0');
const GREEN_D = hex('#166534');
const LEAF = hex('#4d7c3a');
const LEAF_L = hex('#7aa35e');
const LEAF_D = hex('#2f4f25');
const WATER = hex('#bfe3f5');
const WATER_D = hex('#7cc4e4');
const ORANGE = hex('#fb923c');
const RED = hex('#ef4444');
const MOTH = hex('#e7dcc0');
const MOTH_D = hex('#b8a983');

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

/**
 * Flicker Tube: a fluorescent tube in a little metal housing that creeps
 * along the ceiling. 0/1 buzz (one end flickers), 2 fallen and dazed in the
 * dark (dim, with a crack of light in one end). Faces right.
 */
function flickerTube(frame: number): PixelCanvas {
  const pc = new PixelCanvas(17, 8);
  if (frame === 2) {
    // Lying on the floor: dim tube, housing on its side, two worried eyes
    pc.rect(1, 3, 15, 3, TUBE_DIM);
    pc.rect(0, 2, 2, 5, METAL_D);
    pc.rect(15, 2, 2, 5, METAL_D);
    pc.rect(2, 6, 13, 1, METAL_DD);
    pc.set(6, 4, BLACK);
    pc.set(10, 4, BLACK);
    pc.set(13, 3, YELLOW_L);
    pc.outline(K);
    return pc;
  }
  // Housing
  pc.rect(0, 0, 17, 3, METAL);
  pc.rect(0, 0, 17, 1, METAL_L);
  pc.rect(0, 2, 17, 1, METAL_D);
  // Tube with metal caps
  pc.rect(1, 3, 15, 3, frame === 1 ? TUBE : TUBE_GLOW);
  pc.rect(1, 3, 15, 1, WHITE);
  pc.rect(0, 3, 1, 3, METAL_D);
  pc.rect(16, 3, 1, 3, METAL_D);
  // One end flickers
  if (frame === 1) pc.rect(12, 4, 3, 2, TUBE_DIM);
  // A sleepy little face on the glass
  pc.set(6, 4, METAL_DD);
  pc.set(10, 4, METAL_DD);
  pc.set(8, 5, YELLOW_D);
  // Tiny clinging hooks
  pc.set(3, 6, METAL_D);
  pc.set(13, 6, METAL_D);
  pc.outline(K);
  return pc;
}

/**
 * Swivel Chair: a blue office chair on five little wheels. 0 still, 1/2
 * rolling (the wheels turn and the seat leans). Faces right.
 */
function swivelChair(frame: number): PixelCanvas {
  const pc = new PixelCanvas(14, 16);
  const lean = frame === 0 ? 0 : 1;
  // Backrest (on its left: it rolls forward with the seat first)
  pc.rect(1 - lean + 1, 0, 4, 8, FABRIC);
  pc.rect(2 - lean + 1, 1, 2, 6, FABRIC_L);
  pc.rect(2, 8, 2, 2, METAL_D);
  // Seat
  pc.rect(2, 8, 10, 3, FABRIC);
  pc.rect(2, 8, 10, 1, FABRIC_L);
  pc.rect(2, 10, 10, 1, FABRIC_D);
  // Armrest
  pc.rect(9, 6, 3, 1, BLACK);
  pc.rect(10, 7, 1, 1, BLACK);
  // Two eyes peeking over the seat edge
  pc.set(9, 9, WHITE);
  pc.set(11, 9, WHITE);
  // Column and star base
  pc.rect(6, 11, 2, 2, METAL);
  pc.rect(2, 13, 10, 1, METAL_D);
  // Wheels
  const spin = frame === 2 ? 1 : 0;
  for (const x of [2, 6, 10]) {
    pc.rect(x, 14, 2, 2, BLACK);
    pc.set(x + spin, 14, METAL_D);
  }
  pc.outline(K);
  return pc;
}

/**
 * Caution Hopper: a yellow wet-floor sign with a little figure slipping on
 * it. 0/1 stand (it wobbles), 2 hops with its legs apart. Faces right.
 */
function cautionHopper(frame: number): PixelCanvas {
  const pc = new PixelCanvas(13, 16);
  const spread = frame === 2 ? 1 : 0;
  const tip = frame === 1 ? 1 : 0;
  // The A-frame
  for (let y = 0; y < 15; y++) {
    const half = 1 + Math.floor(y / 3) + (y > 12 ? spread : 0);
    pc.rect(6 - half + tip * (y < 3 ? 1 : 0), y, half * 2 + 1, 1, YELLOW);
  }
  pc.rect(5 + tip, 0, 3, 1, YELLOW_L);
  // Black band and the slipping stick figure
  pc.rect(3, 4, 7, 1, BLACK);
  pc.set(6, 6, BLACK);
  pc.line(6, 7, 6, 9, BLACK);
  pc.line(6, 8, 8, 7, BLACK);
  pc.line(6, 9, 4, 11, BLACK);
  pc.line(6, 9, 8, 10, BLACK);
  // A puddle at its foot
  pc.rect(2, 12, 3, 1, WATER_D);
  // Feet
  pc.rect(1 - spread, 15, 2, 1, YELLOW_D);
  pc.rect(10 + spread, 15, 2, 1, YELLOW_D);
  pc.outline(K);
  return pc;
}

/** Buzzfly: a dusty beige moth with a glowing belly. 0/1 flap. Faces right. */
function buzzfly(frame: number): PixelCanvas {
  const pc = new PixelCanvas(14, 11);
  if (frame === 0) {
    oval(pc, 3.5, 3.5, 3.5, 3, (x) => (x < 2 ? MOTH : MOTH_D));
    oval(pc, 10.5, 3.5, 3.5, 3, (x) => (x > 11 ? MOTH : MOTH_D));
    pc.set(3, 3, BROWN);
    pc.set(10, 3, BROWN);
  } else {
    oval(pc, 5, 6.5, 2.5, 3, () => MOTH_D);
    oval(pc, 9, 6.5, 2.5, 3, () => MOTH);
  }
  // Fuzzy body with a glowing belly
  pc.rect(6, 3, 2, 6, MOTH);
  pc.rect(6, 7, 2, 2, YELLOW_L);
  pc.rect(7, 2, 2, 2, MOTH);
  pc.set(8, 2, BLACK);
  pc.line(8, 1, 10, 0, MOTH_D);
  pc.line(7, 1, 5, 0, MOTH_D);
  pc.outline(K);
  return pc;
}

/**
 * Old Flicker: a giant ceiling light fixture, three long tubes behind a
 * cracked diffuser, with a stern face made of dead tubes.
 * 0/1 lit (a tube flickers), 2 on its backup battery (dark, one red light),
 * 3 dazed on the floor (dark, its diffuser askew), 4 hurt (flashes white).
 * Faces right.
 */
function oldFlicker(frame: number): PixelCanvas {
  const pc = new PixelCanvas(50, 22);
  const dark = frame === 2 || frame === 3;
  // Cords to the rail
  if (frame !== 3) {
    pc.line(8, 0, 8, 3, METAL_DD);
    pc.line(41, 0, 41, 3, METAL_DD);
  }
  // Housing
  pc.rect(1, 3, 48, 4, METAL);
  pc.rect(1, 3, 48, 1, METAL_L);
  pc.rect(1, 6, 48, 1, METAL_D);
  // Diffuser with three tubes
  const glow = frame === 4 ? WHITE : dark ? TUBE_DIM : TUBE_GLOW;
  pc.rect(2, 7, 46, 12, METAL_D);
  for (let i = 0; i < 3; i++) {
    const y = 8 + i * 4;
    let col = glow;
    if (frame === 1 && i === 1) col = TUBE_DIM;
    pc.rect(3, y, 44, 3, col);
    if (!dark) pc.rect(3, y, 44, 1, WHITE);
  }
  // A grid over the diffuser
  for (let x = 3; x < 47; x += 6) pc.rect(x, 7, 1, 12, METAL);
  // The face, in burnt-out tube segments
  const eye = dark ? (frame === 3 ? YELLOW_D : RED) : BLACK;
  if (frame === 3) {
    // Dizzy: X eyes
    for (const ex of [16, 31]) {
      pc.line(ex - 2, 9, ex + 2, 13, eye);
      pc.line(ex - 2, 13, ex + 2, 9, eye);
    }
    for (let x = 20; x <= 29; x++) pc.set(x, 16 + (x % 2), BLACK);
  } else {
    // Stern brows and eyes
    pc.rect(12, 9, 7, 1, BLACK);
    pc.rect(29, 9, 7, 1, BLACK);
    pc.rect(14, 11, 3, 2, eye);
    pc.rect(31, 11, 3, 2, eye);
    pc.rect(20, 16, 10, 1, BLACK);
  }
  // Bottom trim
  pc.rect(1, 19, 48, 2, METAL);
  pc.rect(1, 20, 48, 1, METAL_D);
  // The battery light on its right end
  pc.rect(44, 4, 2, 2, frame === 2 ? RED : frame === 3 ? METAL_DD : GREEN);
  // A crack in the diffuser
  pc.line(37, 7, 40, 12, METAL_DD);
  pc.line(40, 12, 38, 16, METAL_DD);
  if (frame === 3) {
    // Knocked askew: a corner bent down
    pc.rect(0, 19, 6, 3, METAL_D);
  }
  pc.outline(K);
  return pc;
}

/** Little Tack's glow yo-yo, with its string */
function glowYoyo(): PixelCanvas {
  const pc = new PixelCanvas(10, 14);
  pc.line(5, 0, 5, 4, BEIGE);
  pc.disc(5, 9, 4, ORANGE);
  pc.disc(5, 9, 2.6, YELLOW);
  pc.disc(5, 9, 1.2, YELLOW_L);
  pc.set(3, 7, WHITE);
  pc.outline(K);
  return pc;
}

/** An exit sign on a little bracket: green, with an arrow */
function exitSign(lying: boolean): PixelCanvas {
  const pc = new PixelCanvas(18, 12);
  // Bracket
  pc.rect(8, 0, 2, 2, METAL_D);
  pc.rect(0, 2, 18, 9, GREEN_D);
  pc.rect(1, 3, 16, 7, GREEN);
  // A little running figure
  pc.set(3, 4, WHITE);
  pc.line(3, 5, 3, 7, WHITE);
  pc.line(3, 6, 5, 5, WHITE);
  pc.line(3, 7, 2, 9, WHITE);
  pc.line(3, 7, 5, 9, WHITE);
  // The arrow: the honest one points the way, the lying one points at the
  // floor (watch which ones glow in the dark)
  if (lying) {
    pc.line(11, 4, 11, 8, GREEN_L);
    pc.line(9, 6, 11, 8, GREEN_L);
    pc.line(13, 6, 11, 8, GREEN_L);
  } else {
    pc.line(8, 6, 14, 6, GREEN_L);
    pc.line(12, 4, 14, 6, GREEN_L);
    pc.line(12, 8, 14, 6, GREEN_L);
  }
  pc.outline(K);
  return pc;
}

/** A plain office door set into a solid wall: it opens onto more wall */
function wallDoor(): PixelCanvas {
  const pc = new PixelCanvas(16, 30);
  pc.rect(0, 0, 16, 30, BEIGE_D);
  pc.rect(1, 1, 14, 29, BEIGE);
  // Panels
  pc.rect(3, 3, 10, 10, hex('#e8dcb2'));
  pc.rect(3, 16, 10, 11, hex('#e8dcb2'));
  // A little window with wallpaper behind it
  pc.rect(5, 5, 6, 6, YELLOW_D);
  pc.rect(6, 6, 4, 4, hex('#e9d97f'));
  // Knob
  pc.set(12, 15, METAL_D);
  pc.set(12, 16, METAL_L);
  pc.outline(K);
  return pc;
}

/** A water cooler with a big blue bottle */
function waterCooler(): PixelCanvas {
  const pc = new PixelCanvas(12, 26);
  // Bottle
  oval(pc, 5.5, 5, 5, 5, (x) => (x < 4 ? WATER : WATER_D));
  pc.rect(4, 9, 4, 2, WATER_D);
  pc.set(3, 3, WHITE);
  // Body
  pc.rect(1, 11, 10, 15, hex('#f1efe6'));
  pc.rect(1, 11, 10, 1, WHITE);
  pc.rect(10, 12, 1, 14, METAL);
  // Taps
  pc.rect(3, 14, 2, 2, hex('#60a5fa'));
  pc.rect(7, 14, 2, 2, RED);
  // Drip tray
  pc.rect(2, 18, 8, 1, METAL_D);
  pc.outline(K);
  return pc;
}

/** A dusty office plant in a beige pot */
function officePlant(): PixelCanvas {
  const pc = new PixelCanvas(14, 26);
  // Leaves
  const leaves: [number, number, number, number][] = [
    [7, 13, 2, 0],
    [7, 13, 11, 2],
    [7, 14, 0, 5],
    [7, 14, 13, 7],
    [7, 15, 3, 10],
    [7, 15, 12, 11],
  ];
  for (const [x0, y0, x1, y1] of leaves) {
    pc.line(x0, y0, x1, y1, LEAF);
    pc.line(x0, y0 - 1, x1, y1 - 1 + (y1 < 4 ? 1 : 0), LEAF_L);
  }
  pc.line(7, 16, 7, 2, LEAF_D);
  pc.set(5, 6, BEIGE);
  pc.set(10, 9, BEIGE);
  // Pot
  pc.rect(3, 17, 8, 9, BEIGE_D);
  pc.rect(2, 17, 10, 2, BEIGE);
  pc.rect(4, 20, 6, 1, BROWN);
  pc.outline(K);
  return pc;
}

export function buildHallsArt(): ClockSprite[] {
  const out: ClockSprite[] = [];
  for (let f = 0; f < 3; f++) out.push({ name: `e_flicker_tube${f}`, pc: flickerTube(f), mirror: true });
  for (let f = 0; f < 3; f++) out.push({ name: `e_swivel_chair${f}`, pc: swivelChair(f), mirror: true });
  for (let f = 0; f < 3; f++) out.push({ name: `e_caution_hopper${f}`, pc: cautionHopper(f), mirror: true });
  for (let f = 0; f < 2; f++) out.push({ name: `e_buzzfly${f}`, pc: buzzfly(f), mirror: true });
  for (let f = 0; f < 5; f++) out.push({ name: `b_old_flicker${f}`, pc: oldFlicker(f), mirror: true });
  out.push({ name: 'o_quest_yoyo', pc: glowYoyo(), mirror: false });
  out.push({ name: 'd_exit_sign', pc: exitSign(false), mirror: false });
  out.push({ name: 'd_false_exit', pc: exitSign(true), mirror: false });
  out.push({ name: 'd_wall_door', pc: wallDoor(), mirror: false });
  out.push({ name: 'd_water_cooler', pc: waterCooler(), mirror: false });
  out.push({ name: 'd_office_plant', pc: officePlant(), mirror: false });
  return out;
}
