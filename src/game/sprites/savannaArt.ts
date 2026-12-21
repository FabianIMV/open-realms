// ============================================================================
// Art of R-34 Boomerang Savanna, drawn in code (pixel-art): the Meerkat, the
// Hornbill, the Warthog, the Termite Soldier, the Thunder Rhino, the
// boomerang, the hanging log, the carved bead and the decoration (an acacia,
// a termite mound and a talking drum).
// ============================================================================

import { hex, PixelCanvas } from './pixels';
import { PAL } from './palette';
import type { ClockSprite } from './clockArt';

const K = PAL.k;
const WHITE = hex('#ffffff');
const SAND = hex('#d6a35c');
const SAND_L = hex('#ecc98b');
const SAND_D = hex('#9c6a2e');
const BROWN = hex('#7c4a26');
const BROWN_D = hex('#4a2a12');
const GREY = hex('#8a8580');
const GREY_L = hex('#b5afa8');
const GREY_D = hex('#57534e');
const BLACK = hex('#1c1917');
const YELLOW = hex('#facc15');
const RED = hex('#dc2626');
const IVORY = hex('#f5f0e1');
const PINK = hex('#f9a8d4');
const GREEN = hex('#65a30d');
const GREEN_D = hex('#3f6212');
const OCHRE = hex('#c2410c');

/** Meerkat: a sandy meerkat with a dark mask. 0/1 scamper, 2 stands up to look */
function meerkat(frame: number): PixelCanvas {
  const pc = new PixelCanvas(9, 13);
  if (frame === 2) {
    pc.rect(3, 2, 4, 9, SAND);
    pc.rect(4, 4, 2, 6, SAND_L);
    pc.rect(3, 0, 4, 3, SAND);
    pc.set(4, 1, BLACK);
    pc.set(6, 1, BLACK);
    pc.set(7, 1, BLACK);
    pc.rect(3, 11, 1, 2, SAND_D);
    pc.rect(6, 11, 1, 2, SAND_D);
    pc.line(2, 10, 0, 12, SAND_D);
    pc.rect(2, 5, 1, 2, SAND_D);
    pc.rect(7, 5, 1, 2, SAND_D);
    pc.outline(K);
    return pc;
  }
  pc.rect(1, 7, 6, 3, SAND);
  pc.rect(2, 7, 4, 1, SAND_L);
  pc.rect(5, 5, 3, 3, SAND);
  pc.set(6, 6, BLACK);
  pc.set(8, 6, BLACK);
  pc.line(0, 6, 1, 8, SAND_D);
  pc.set(frame === 0 ? 2 : 3, 10, SAND_D);
  pc.set(frame === 0 ? 5 : 6, 10, SAND_D);
  pc.outline(K);
  return pc;
}

/** Hornbill: a black-and-white bird with a big yellow casque. 0 glides, 1 flaps */
function hornbill(frame: number): PixelCanvas {
  const pc = new PixelCanvas(17, 11);
  pc.rect(4, 4, 7, 4, BLACK);
  pc.rect(5, 6, 5, 2, IVORY);
  pc.rect(10, 3, 3, 3, BLACK);
  pc.set(11, 4, WHITE);
  pc.rect(13, 3, 4, 2, YELLOW);
  pc.rect(13, 2, 2, 1, RED);
  pc.set(16, 4, hex('#b45309'));
  if (frame === 0) {
    pc.line(1, 4, 9, 4, BLACK);
    pc.line(1, 5, 8, 5, IVORY);
  } else {
    pc.line(3, 0, 8, 4, BLACK);
    pc.line(4, 0, 9, 4, IVORY);
  }
  pc.rect(0, 5, 4, 2, BLACK);
  pc.rect(0, 6, 2, 1, IVORY);
  pc.outline(K);
  return pc;
}

/** Warthog: a grey warthog with tusks and a bristly mane. 0/1 trot, 2 charges */
function warthog(frame: number): PixelCanvas {
  const pc = new PixelCanvas(16, 12);
  const low = frame === 2 ? 1 : 0;
  pc.rect(2, 3 + low, 10, 6, GREY);
  pc.rect(3, 3 + low, 8, 1, GREY_L);
  for (let x = 3; x < 10; x += 2) pc.set(x, 2 + low, BROWN_D);
  pc.rect(11, 4 + low * 2, 4, 4, GREY);
  pc.set(12, 5 + low * 2, BLACK);
  pc.set(15, 6 + low * 2, PINK);
  pc.line(14, 8 + low * 2, 15, 6 + low * 2, IVORY);
  pc.set(13, 8 + low * 2, IVORY);
  pc.line(0, 3, 2, 4, GREY_D);
  const step = frame === 1 ? 1 : 0;
  pc.rect(3 + step, 9 + low, 1, 3 - low, GREY_D);
  pc.rect(9 - step, 9 + low, 1, 3 - low, GREY_D);
  pc.outline(K);
  return pc;
}

/** Termite Soldier: a big-headed termite with pincer jaws. 0/1 march */
function termite(frame: number): PixelCanvas {
  const pc = new PixelCanvas(14, 9);
  pc.rect(1, 3, 6, 4, hex('#fde68a'));
  pc.rect(2, 3, 4, 1, hex('#fef3c7'));
  pc.rect(7, 2, 4, 5, OCHRE);
  pc.set(9, 3, BLACK);
  pc.line(11, 3, 13, frame === 0 ? 1 : 2, BROWN_D);
  pc.line(11, 6, 13, frame === 0 ? 7 : 6, BROWN_D);
  for (let k = 0; k < 3; k++) pc.set(2 + k * 2 + (frame === 0 ? 0 : 1), 8, BROWN_D);
  pc.outline(K);
  return pc;
}

/**
 * The Thunder Rhino: a huge grey rhino with storm-blue stripes and a horn
 * that crackles. 0/1 trot, 2 paws the ground, 3 dizzy under a log, 4 hurt.
 * Faces right.
 */
function rhino(frame: number): PixelCanvas {
  const pc = new PixelCanvas(40, 28);
  const hurt = frame === 4;
  const body = hurt ? hex('#fca5a5') : GREY;
  const down = frame === 3 ? 2 : 0;
  // Body with storm stripes
  pc.rect(4, 6 + down, 26, 14, body);
  pc.rect(5, 6 + down, 24, 2, GREY_L);
  for (let x = 8; x < 28; x += 6) pc.line(x, 9 + down, x + 2, 15 + down, hex('#60a5fa'));
  // Head and horns
  pc.rect(28, 9 + down, 9, 9, body);
  pc.rect(36, 13 + down, 4, 4, body);
  pc.line(37, 12 + down, 39, 6 + down, IVORY);
  pc.line(38, 12 + down, 39, 7 + down, IVORY);
  pc.line(33, 9 + down, 34, 6 + down, IVORY);
  if (frame !== 3) pc.set(39, 5, YELLOW);
  pc.set(31, 11 + down, frame === 3 ? YELLOW : BLACK);
  pc.rect(29, 7 + down, 2, 3, GREY_D);
  // Tail
  pc.line(0, 8 + down, 4, 10 + down, GREY_D);
  // Legs
  const paw = frame === 2;
  const step = frame === 1 ? 1 : 0;
  pc.rect(7 + step, 20 + down, 4, 7 - down, GREY_D);
  pc.rect(14 - step, 20 + down, 4, 7 - down, GREY_D);
  pc.rect(21 + step, 20 + down, 4, 7 - down, GREY_D);
  pc.rect(27 - step, paw ? 18 : 20 + down, 4, paw ? 7 : 7 - down, GREY_D);
  pc.outline(K);
  return pc;
}

/** The boomerang: a carved wooden V, four turns */
function boomerang(frame: number): PixelCanvas {
  const pc = new PixelCanvas(13, 13);
  const a0 = (frame * Math.PI) / 2;
  for (const da of [0, Math.PI / 2]) {
    const a = a0 + da;
    for (let k = 0; k < 6; k++) {
      const x = Math.round(6 + Math.cos(a) * k);
      const y = Math.round(6 + Math.sin(a) * k);
      pc.set(x, y, k === 5 ? SAND_D : SAND);
      pc.set(x + 1, y, BROWN);
    }
  }
  pc.set(6, 6, RED);
  pc.outline(K);
  return pc;
}

/** A log hanging on its rope */
function log(): PixelCanvas {
  const pc = new PixelCanvas(22, 9);
  pc.rect(1, 1, 20, 7, BROWN);
  pc.rect(1, 1, 20, 1, hex('#a0693a'));
  for (let x = 4; x < 20; x += 5) pc.set(x, 4, BROWN_D);
  pc.disc(20, 4, 3, SAND_L);
  pc.disc(20, 4, 1, SAND_D);
  pc.outline(K);
  return pc;
}

/** The carved bead */
function bead(): PixelCanvas {
  const pc = new PixelCanvas(10, 10);
  pc.disc(5, 5, 4, OCHRE);
  pc.disc(5, 5, 2, YELLOW);
  pc.set(5, 5, BROWN_D);
  pc.set(3, 3, WHITE);
  pc.outline(K);
  return pc;
}

/** An acacia: a thin trunk and a flat, wide crown */
function acacia(): PixelCanvas {
  const pc = new PixelCanvas(44, 40);
  pc.rect(20, 14, 3, 26, BROWN);
  pc.line(21, 18, 12, 10, BROWN);
  pc.line(22, 16, 32, 9, BROWN);
  for (let x = 2; x < 42; x++) {
    const top = 4 + Math.round(Math.abs(x - 22) / 6);
    const bot = 11 - Math.round(Math.abs(x - 22) / 8);
    for (let y = top; y <= bot; y++) pc.set(x, y, (x + y) % 5 === 0 ? GREEN_D : GREEN);
  }
  pc.outline(K);
  return pc;
}

/** A termite mound: a tall lumpy tower of red earth */
function termiteMound(): PixelCanvas {
  const pc = new PixelCanvas(20, 30);
  for (let y = 0; y < 30; y++) {
    const half = Math.round(2 + (y / 30) * 7 + Math.sin(y * 0.8) * 1.2);
    pc.rect(10 - half, y, half * 2, 1, y % 4 === 0 ? hex('#9a3412') : OCHRE);
  }
  pc.set(9, 12, BROWN_D);
  pc.set(12, 20, BROWN_D);
  pc.outline(K);
  return pc;
}

/** A talking drum with laced cords */
function talkingDrum(): PixelCanvas {
  const pc = new PixelCanvas(14, 18);
  for (let y = 0; y < 18; y++) {
    const half = y < 3 || y > 14 ? 6 : 4;
    pc.rect(7 - half, y, half * 2, 1, y < 2 ? IVORY : y > 15 ? IVORY : BROWN);
  }
  for (let y = 3; y < 15; y += 2) {
    pc.set(4, y, SAND_L);
    pc.set(9, y + 1, SAND_L);
  }
  pc.outline(K);
  return pc;
}

export function buildSavannaArt(): ClockSprite[] {
  const out: ClockSprite[] = [];
  for (let f = 0; f < 3; f++) out.push({ name: `e_meerkat${f}`, pc: meerkat(f), mirror: true });
  for (let f = 0; f < 2; f++) out.push({ name: `e_hornbill${f}`, pc: hornbill(f), mirror: true });
  for (let f = 0; f < 3; f++) out.push({ name: `e_warthog${f}`, pc: warthog(f), mirror: true });
  for (let f = 0; f < 2; f++) out.push({ name: `e_termite_soldier${f}`, pc: termite(f), mirror: true });
  for (let f = 0; f < 5; f++) out.push({ name: `b_thunder_rhino${f}`, pc: rhino(f), mirror: true });
  for (let f = 0; f < 4; f++) out.push({ name: `o_boomerang${f}`, pc: boomerang(f), mirror: false });
  out.push({ name: 'o_hanging_log', pc: log(), mirror: false });
  out.push({ name: 'o_quest_bead', pc: bead(), mirror: false });
  out.push({ name: 'd_acacia', pc: acacia(), mirror: false });
  out.push({ name: 'd_termite_mound', pc: termiteMound(), mirror: false });
  out.push({ name: 'd_talking_drum', pc: talkingDrum(), mirror: false });
  return out;
}
