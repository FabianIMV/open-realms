// ============================================================================
// Art of R-41 Fossil Hollow, drawn in code (pixel-art): Nub (the little horned
// dinosaur you ride) and its egg, raptorling, pterling, ammonite, tar blob,
// Old Bonehorn, the pebble, the amber feather and the decoration.
// ============================================================================

import { hex, PixelCanvas, shade, type RGBA } from './pixels';
import type { ClockSprite } from './clockArt';
import { ball, DARK, dizzy, done, eye, limb, oval, WHITE } from './beyondArt';

const PLUM = hex('#9a5bc4');
const SHELL = hex('#fff3dc');
const HORN = hex('#ffe3a6');
const BONE = hex('#f1e7cf');
const BONE_D = hex('#c3b38f');
const TEAL = hex('#2fb6a6');
const ORANGE = hex('#f08a3c');
const AMBER = hex('#f2a52b');
const TAR = hex('#33283c');
const FERN = hex('#4fae5a');

/** Nub: 0/1 running, 2 charging (head down), 3 in the air */
function nub(f: number): PixelCanvas {
  const pc = new PixelCanvas(32, 26);
  const low = f === 2 ? 3 : 0;
  const leg = shade(PLUM, 0.72);
  // Far legs
  const swing = f === 0 ? 2 : f === 1 ? -2 : f === 3 ? 3 : 1;
  limb(pc, 9, 18, 9 - swing, 23, 3, leg);
  limb(pc, 18, 18, 18 + swing, 23, 3, leg);
  // Tail and body
  limb(pc, 6, 14, 1, 10 + (f === 1 ? 1 : 0), 3, PLUM);
  ball(pc, 12, 14, 9, 6.6, PLUM);
  oval(pc, 13, 18, 6, 2.6, hex('#e7c9f2'));
  // Spots along the back
  for (const [x, y] of [[6, 10], [10, 8], [15, 9]]) oval(pc, x, y, 1.2, 0.9, shade(PLUM, 0.72));
  // Near legs
  limb(pc, 8, 19, 8 + swing, 23, 3, PLUM);
  limb(pc, 17, 19, 17 - swing, 23, 3, PLUM);
  pc.rect(8 + swing, 24, 3, 1, SHELL);
  pc.rect(17 - swing, 24, 3, 1, SHELL);
  // Neck plate, head and horns
  oval(pc, 20, 8 + low, 4, 6, shade(HORN, 0.86));
  for (const y of [3, 7, 11]) pc.set(17, y + low, ORANGE);
  ball(pc, 23.5, 11 + low, 5, 4.4, PLUM);
  oval(pc, 27, 13 + low, 2.4, 2, hex('#e7c9f2'));
  limb(pc, 24, 7 + low, 27, 3 + low * 1.4, 2, HORN);
  limb(pc, 28, 9 + low, 30, 7 + low * 1.3, 2, HORN);
  eye(pc, 24, 9 + low);
  if (f === 2) pc.line(23, 8 + low, 26, 9 + low, DARK);
  pc.set(28, 14 + low, DARK);
  pc.set(27, 15 + low, DARK);
  // Its eggshell cap
  oval(pc, 21, 4 + low, 3.4, 1.8, SHELL);
  pc.set(18, 6 + low, SHELL);
  pc.set(20, 6 + low, SHELL);
  pc.set(22, 6 + low, SHELL);
  return done(pc);
}

/** Nub hiding in its egg: two eyes in the crack */
function nubEgg(f: number): PixelCanvas {
  const pc = new PixelCanvas(18, 21);
  const x = 8.5 + (f === 1 ? 0.6 : 0);
  ball(pc, x, 11, 6.6, 8, SHELL);
  for (const [a, b] of [[4, 7], [12, 6], [6, 16], [12, 15]]) oval(pc, a, b, 1.3, 1.1, PLUM);
  pc.rect(4, 10, 10, 3, DARK);
  pc.rect(6, 11, 2, 1, WHITE);
  pc.rect(10, 11, 2, 1, WHITE);
  for (const k of [4, 7, 10, 13]) {
    pc.set(k, 9, DARK);
    pc.set(k - 1, 13, DARK);
  }
  return done(pc);
}

/** Raptorling: a hatchling still wearing half its egg */
function raptorling(f: number): PixelCanvas {
  const pc = new PixelCanvas(19, 18);
  const s = f === 1 ? 2 : 0;
  limb(pc, 4, 9, 1, 6 + (f === 1 ? 1 : 0), 2, TEAL);
  limb(pc, 7, 13, 6 + s, 15, 2, ORANGE);
  limb(pc, 10, 13, 11 - s, 15, 2, ORANGE);
  ball(pc, 8, 10, 4.2, 3.6, TEAL);
  oval(pc, 8, 12, 4.4, 2, SHELL);
  for (const x of [5, 8, 11]) pc.set(x, 10, SHELL);
  ball(pc, 12, 5, 3.4, 2.8, TEAL);
  pc.rect(14, 5, 3, 2, TEAL);
  pc.rect(14, 7, 3, 1, WHITE);
  for (const [x, y] of [[9, 2], [10, 1], [11, 2]]) pc.set(x, y, ORANGE);
  eye(pc, 12, 4);
  pc.line(11, 9, 13, 10, shade(TEAL, 0.7));
  return done(pc);
}

/** Pterling, gliding */
function pterling(f: number): PixelCanvas {
  const pc = new PixelCanvas(24, 16);
  const c = hex('#e0705a');
  const skin = hex('#f5b48a');
  const y = f === 0 ? 2 : 12;
  for (let k = 0; k <= 8; k++) {
    const yy = 8 + ((y - 8) * k) / 8;
    pc.line(9 - k, Math.round(yy), 9 - k + 2, 9, skin);
    pc.line(12 + k, Math.round(yy), 12 + k - 2, 9, skin);
  }
  pc.line(10, 7, 1, y, c);
  pc.line(12, 7, 20, y, c);
  ball(pc, 11, 9, 3, 3.4, c);
  ball(pc, 14, 6, 2.6, 2.2, c);
  limb(pc, 16, 7, 21, 8, 2, HORN);
  limb(pc, 12, 5, 9, 2, 2, ORANGE);
  pc.set(15, 5, DARK);
  return done(pc);
}

/** Ammonite: it rolls inside its spiral shell */
function ammonite(f: number): PixelCanvas {
  const pc = new PixelCanvas(20, 18);
  const w = f === 1 ? 1 : 0;
  for (let k = 0; k < 4; k++) limb(pc, 13, 11 + k * 0.8, 17 - (k % 2), 9 + k * 2 + (k % 2 ? w : -w), 1, hex('#f5a3b7'));
  oval(pc, 13, 11, 2.6, 3, hex('#f5a3b7'));
  ball(pc, 8, 9, 6.6, 6.4, AMBER);
  for (let a = 0; a < 14; a += 0.08) {
    const r = 0.6 + a * 0.42;
    if (r > 5.8) break;
    pc.set(Math.round(8 + Math.cos(a + w) * r), Math.round(9 + Math.sin(a + w) * r), shade(AMBER, 0.58));
  }
  eye(pc, 13, 9);
  return done(pc);
}

/** Tar blob */
function tarBlob(f: number): PixelCanvas {
  const pc = new PixelCanvas(18, 15);
  const sq = f === 1 ? 1 : 0;
  ball(pc, 8.5, 8 + sq, 6.6 + sq * 0.6, 5.2 - sq, TAR);
  pc.rect(2, 11, 13, 2, TAR);
  oval(pc, 5.5, 5 + sq, 1.6, 1, hex('#8d7aa6'));
  oval(pc, 13, 3 + sq * 2, 1.4, 1.4, hex('#5a4a6c'));
  pc.rect(8, 7 + sq, 2, 3, hex('#fde68a'));
  pc.rect(12, 7 + sq, 2, 3, hex('#fde68a'));
  pc.set(9, 8 + sq, DARK);
  pc.set(13, 8 + sq, DARK);
  pc.outline(hex('#120c18'));
  return pc;
}

/** Old Bonehorn: 0/1 stalking, 2 head down, 3 in pieces, 4 hurt */
function bonehorn(f: number): PixelCanvas {
  const pc = new PixelCanvas(54, 36);
  const b = f === 4 ? hex('#ffc2b4') : BONE;
  const d = f === 4 ? hex('#e08a7a') : BONE_D;
  const skull = (x: number, y: number): void => {
    oval(pc, x - 6, y - 3, 6, 9, d);
    oval(pc, x - 5, y - 3, 5, 8, b);
    for (const k of [-10, -5, 0, 5]) pc.set(x - 12, y + k + 1, d);
    oval(pc, x - 6, y - 5, 1.6, 2.6, DARK);
    ball(pc, x + 1, y + 2, 6.4, 5, b);
    pc.rect(x + 4, y + 3, 6, 4, b);
    pc.rect(x + 9, y + 5, 3, 3, d);
    pc.line(x + 1, y + 7, x + 10, y + 7, DARK);
    limb(pc, x + 1, y - 3, x + 9, y - 9, 2, HORN);
    limb(pc, x + 4, y - 1, x + 12, y - 5, 2, HORN);
    limb(pc, x + 8, y + 2, x + 11, y, 2, HORN);
    oval(pc, x + 2, y + 1, 2.2, 2.2, DARK);
    if (f === 3) dizzy(pc, x + 1, y, WHITE);
    else pc.rect(x + 2, y + 1, 2, 2, f === 2 ? hex('#ff5a3c') : hex('#7ef0c0'));
  };
  if (f === 3) {
    // A heap of bones with the skull on top
    for (const [x0, y0, x1, y1] of [[3, 32, 18, 28], [12, 33, 30, 31], [26, 33, 46, 30], [8, 26, 22, 31], [34, 27, 48, 33], [20, 27, 36, 32]]) {
      limb(pc, x0, y0, x1, y1, 3, d);
      limb(pc, x0, y0 - 1, x1, y1 - 1, 2, b);
      oval(pc, x0, y0, 1.6, 1.8, b);
      oval(pc, x1, y1, 1.6, 1.8, b);
    }
    skull(27, 20);
    return done(pc);
  }
  const step = f === 1 ? 2 : 0;
  // Far legs
  limb(pc, 14, 20, 12 + step, 32, 2, d);
  limb(pc, 30, 20, 32 - step, 32, 2, d);
  // Tail and spine
  for (let k = 0; k < 7; k++) oval(pc, 1 + k * 1.6, 18 - k * 0.9, 1 + k * 0.12, 1 + k * 0.12, k % 2 ? d : b);
  for (let k = 0; k < 8; k++) {
    oval(pc, 11 + k * 3, 11 - Math.sin(k * 0.45) * 2.4, 1.8, 1.8, b);
    pc.set(11 + k * 3, Math.round(8 - Math.sin(k * 0.45) * 2.4), d);
  }
  // Ribs
  for (let k = 0; k < 5; k++) {
    const x = 14 + k * 4;
    pc.line(x, 12, x + 2, 17, b);
    pc.line(x + 2, 17, x + 1, 22 - Math.abs(k - 2), b);
    pc.line(x + 1, 12, x + 3, 17, d);
  }
  // Near legs, with big feet
  for (const [x, s] of [[12, -step], [31, step]]) {
    limb(pc, x, 18, x + 1, 25, 3, b);
    limb(pc, x + 1, 25, x + s, 32, 3, b);
    pc.rect(x + s - 2, 32, 6, 2, d);
  }
  skull(40, f === 2 ? 20 : 15);
  return done(pc);
}

function pebble(): PixelCanvas {
  const pc = new PixelCanvas(8, 8);
  ball(pc, 3.5, 3.5, 2.4, 2.2, hex('#a8a29e'));
  return done(pc);
}

/** Quest item: a feather in amber */
function amberFeather(): PixelCanvas {
  const pc = new PixelCanvas(14, 16);
  ball(pc, 6.5, 7.5, 5.2, 6.2, AMBER);
  pc.line(5, 12, 8, 4, SHELL);
  for (const [x0, y0, x1, y1] of [[6, 9, 4, 8], [7, 7, 5, 5], [6, 10, 8, 9], [7, 7, 9, 6]]) pc.line(x0, y0, x1, y1, TEAL);
  pc.set(4, 4, WHITE);
  pc.set(5, 3, WHITE);
  return done(pc);
}

function ribArch(): PixelCanvas {
  const pc = new PixelCanvas(48, 40);
  for (let k = 0; k < 4; k++) {
    const x = 5 + k * 11;
    for (let a = 0; a <= 1; a += 0.03) {
      const px = x + Math.sin(a * 2.4) * 6;
      const py = 38 - a * 34;
      const w = a < 0.15 ? 4 : a < 0.7 ? 3 : 2;
      pc.rect(Math.round(px), Math.round(py), w, 2, a > 0.5 ? BONE : shade(BONE, 0.92));
      pc.set(Math.round(px) + w - 1, Math.round(py), BONE_D);
    }
  }
  for (let k = 0; k < 10; k++) oval(pc, 7 + k * 4.2, 4 + Math.abs(k - 4.5) * 0.4, 2, 1.8, k % 2 ? BONE_D : BONE);
  return done(pc);
}

function fernTree(): PixelCanvas {
  const pc = new PixelCanvas(44, 50);
  const bark = hex('#8a5f3c');
  for (let y = 16; y < 48; y++) {
    const x = 21 + Math.round(Math.sin(y * 0.09) * 2);
    pc.rect(x - 2, y, 5, 1, y % 4 === 0 ? shade(bark, 0.66) : bark);
    pc.set(x - 2, y, shade(bark, 1.2));
  }
  // Fronds, drooping, with their leaflets
  for (const [dx, up, dark] of [[-19, 6, 1], [19, 6, 1], [-13, 12, 0], [13, 12, 0], [-20, -3, 0], [20, -3, 0], [-4, 14, 1], [5, 14, 1]] as const) {
    const c: RGBA = dark ? shade(FERN, 0.76) : FERN;
    for (let a = 0; a <= 1; a += 0.04) {
      const x = 21 + dx * a;
      const y = 16 - up * Math.sin(a * 2.2) * 1.1 + a * a * 8;
      pc.rect(Math.round(x), Math.round(y), 2, 2, c);
      const n = Math.round((1 - a) * 4) + 1;
      if (Math.round(a * 25) % 2 === 0) pc.line(Math.round(x), Math.round(y), Math.round(x + (dx > 0 ? -1 : 1)), Math.round(y) + n, c);
      pc.set(Math.round(x), Math.round(y), shade(c, 1.25));
    }
  }
  ball(pc, 19, 18, 2, 2, ORANGE);
  ball(pc, 24, 19, 2, 2, ORANGE);
  return done(pc);
}

function dinoEgg(): PixelCanvas {
  const pc = new PixelCanvas(26, 22);
  for (const [x, y] of [[4, 19], [8, 20], [13, 20], [18, 20], [22, 19]]) oval(pc, x, y, 3, 1.4, hex('#b98a4a'));
  ball(pc, 9, 12, 5, 6.6, hex('#e8d3a8'));
  ball(pc, 18, 14, 4, 5, hex('#fbdcc8'));
  for (const [x, y] of [[7, 9], [11, 13], [8, 15]]) oval(pc, x, y, 1.3, 1.1, hex('#a8703c'));
  for (const [x, y] of [[17, 12], [20, 15]]) oval(pc, x, y, 1.2, 1, ORANGE);
  pc.line(2, 18, 24, 18, hex('#d8ad68'));
  return done(pc);
}

export function buildFossilArt(): ClockSprite[] {
  const out: ClockSprite[] = [];
  for (let f = 0; f < 4; f++) out.push({ name: `o_nub${f}`, pc: nub(f), mirror: true });
  for (let f = 0; f < 2; f++) {
    out.push({ name: `o_nub_egg${f}`, pc: nubEgg(f), mirror: false });
    out.push({ name: `e_raptorling${f}`, pc: raptorling(f), mirror: true });
    out.push({ name: `e_pterling${f}`, pc: pterling(f), mirror: true });
    out.push({ name: `e_ammonite${f}`, pc: ammonite(f), mirror: true });
    out.push({ name: `e_tar_blob${f}`, pc: tarBlob(f), mirror: true });
  }
  for (let f = 0; f < 5; f++) out.push({ name: `b_bonehorn${f}`, pc: bonehorn(f), mirror: true });
  out.push({ name: 'o_pebble', pc: pebble(), mirror: false });
  out.push({ name: 'o_quest_amber', pc: amberFeather(), mirror: false });
  out.push({ name: 'd_rib_arch', pc: ribArch(), mirror: false });
  out.push({ name: 'd_fern_tree', pc: fernTree(), mirror: false });
  out.push({ name: 'd_dino_egg', pc: dinoEgg(), mirror: false });
  return out;
}
