// ============================================================================
// Art of R-40 Postmark Station, drawn in code (pixel-art): box hopper, letter
// owl, stamp roller, tube mouse, the Grand Franker, parcels, your stamp, the
// lost postcard and the decoration (letter box, pile of parcels, perch).
// ============================================================================

import { hex, PixelCanvas, shade, type RGBA } from './pixels';
import type { ClockSprite } from './clockArt';
import { ball, DARK, dizzy, done, limb, oval, WHITE } from './beyondArt';

const CARD = hex('#d3a066');
const TAPE = hex('#f3dfb6');
const RED = hex('#d6404a');
const NAVY = hex('#34508c');
const BRASS = hex('#e2b04a');
const CREAM = hex('#fdf3df');
const INKY = hex('#4a3a8c');
const FUR = hex('#a99aa8');

/** A cardboard box, drawn from (x, y) */
function box(pc: PixelCanvas, x: number, y: number, w: number, h: number, c: RGBA): void {
  pc.rect(x, y, w, h, c);
  pc.rect(x, y, w, 2, shade(c, 1.14));
  pc.rect(x + w - 2, y + 2, 2, h - 2, shade(c, 0.8));
  pc.rect(x, y + h - 1, w, 1, shade(c, 0.72));
}

/** Box hopper: an undelivered box with two eyes in the dark. 1 in the air */
function boxHopper(f: number): PixelCanvas {
  const pc = new PixelCanvas(18, 18);
  const y = f === 1 ? 4 : 5;
  box(pc, 3, y, 12, 10, CARD);
  pc.rect(8, y, 2, 10, TAPE);
  pc.rect(4, y + 3, 10, 4, DARK);
  pc.rect(6, y + 4, 2, 2, hex('#fde047'));
  pc.rect(11, y + 4, 2, 2, hex('#fde047'));
  // Flaps
  if (f === 1) {
    pc.line(3, y, 1, y - 3, shade(CARD, 1.1));
    pc.line(14, y, 16, y - 3, shade(CARD, 1.1));
  }
  pc.rect(5, y + 10, 2, f === 1 ? 3 : 1, shade(CARD, 0.6));
  pc.rect(11, y + 10, 2, f === 1 ? 3 : 1, shade(CARD, 0.6));
  return done(pc);
}

/** Letter owl, with the night mail in its claws */
function letterOwl(f: number): PixelCanvas {
  const pc = new PixelCanvas(22, 18);
  const c = hex('#8a6d9e');
  const wing = shade(c, 0.8);
  if (f === 0) {
    limb(pc, 7, 7, 2, 2, 3, wing);
    limb(pc, 14, 7, 19, 2, 3, wing);
  } else {
    limb(pc, 7, 7, 2, 11, 3, wing);
    limb(pc, 14, 7, 19, 11, 3, wing);
  }
  ball(pc, 10.5, 8, 4.6, 5, c);
  oval(pc, 10.5, 10, 2.6, 2.6, hex('#e9d8ee'));
  pc.set(7, 3, c);
  pc.set(14, 3, c);
  oval(pc, 8.5, 6, 1.6, 1.6, CREAM);
  oval(pc, 12.5, 6, 1.6, 1.6, CREAM);
  pc.set(9, 6, DARK);
  pc.set(13, 6, DARK);
  pc.rect(10, 8, 2, 1, BRASS);
  // The letter
  pc.rect(6, 13, 9, 4, WHITE);
  pc.line(6, 13, 10, 15, hex('#b9c2d0'));
  pc.line(14, 13, 10, 15, hex('#b9c2d0'));
  pc.set(10, 15, RED);
  return done(pc);
}

/** Stamp roller: a heavy ink roller on its own two feet */
function stampRoller(f: number): PixelCanvas {
  const pc = new PixelCanvas(20, 19);
  const s = f === 1 ? 1 : 0;
  limb(pc, 5, 7, 2, 1, 2, hex('#8a5a34'));
  ball(pc, 10, 9, 7.4, 6, INKY);
  // The pattern it prints, turning
  for (let k = 0; k < 3; k++) {
    const x = 5 + ((k * 5 + (f === 1 ? 2 : 0)) % 12);
    pc.rect(x, 5, 1, 9, shade(INKY, 1.45));
  }
  pc.rect(9, 7, 7, 4, CREAM);
  pc.rect(10, 8, 2, 2, DARK);
  pc.rect(14, 8, 2, 2, DARK);
  pc.line(9, 6, 11, 7, DARK);
  pc.rect(5 + s, 15, 3, 2, BRASS);
  pc.rect(12 - s, 15, 3, 2, BRASS);
  return done(pc);
}

/** Tube mouse: 0/1 running, 2 standing up to look */
function tubeMouse(f: number): PixelCanvas {
  const pc = new PixelCanvas(18, 17);
  if (f === 2) {
    pc.line(4, 14, 1, 11, hex('#e6a4b4'));
    ball(pc, 7, 11, 3.2, 4, FUR);
    ball(pc, 9, 5, 3, 2.8, FUR);
    oval(pc, 6, 3, 1.6, 1.6, hex('#e6a4b4'));
    pc.set(10, 4, DARK);
    pc.set(12, 6, hex('#e6a4b4'));
    pc.rect(9, 9, 6, 4, WHITE);
    pc.line(9, 9, 14, 9, hex('#b9c2d0'));
    pc.set(12, 11, RED);
    return done(pc);
  }
  pc.line(3, 11, 0, 8 + f, hex('#e6a4b4'));
  ball(pc, 7, 11, 4.4, 3, FUR);
  ball(pc, 12, 9, 2.8, 2.6, FUR);
  oval(pc, 10, 7, 1.6, 1.6, hex('#e6a4b4'));
  pc.set(13, 8, DARK);
  pc.set(15, 10, hex('#e6a4b4'));
  pc.rect(4 + f, 14, 2, 1, shade(FUR, 0.7));
  pc.rect(10 - f, 14, 2, 1, shade(FUR, 0.7));
  pc.rect(12, 11, 5, 3, WHITE);
  return done(pc);
}

/** The Grand Franker: 0/1 hovering, 2 pressing, 3 jammed, 4 hurt */
function grandFranker(f: number): PixelCanvas {
  const pc = new PixelCanvas(46, 40);
  const body = f === 4 ? hex('#ffb4a8') : RED;
  const jam = f === 3;
  // Paper wings
  const wy = f === 1 ? 14 : 4;
  if (!jam) {
    for (const side of [-1, 1]) {
      const x = side < 0 ? 10 : 35;
      limb(pc, x, 14, x + side * 7, wy, 3, CREAM);
      limb(pc, x, 17, x + side * 8, wy + 4, 2, hex('#d9cdb2'));
    }
  } else {
    limb(pc, 9, 18, 3, 26, 3, CREAM);
    limb(pc, 36, 18, 42, 26, 3, CREAM);
  }
  // Handle on top
  pc.rect(20, 2, 6, 4, BRASS);
  oval(pc, 22.5, 2.5, 5, 2, hex('#7a4a2a'));
  // Body
  pc.rect(10, 6, 26, 18, body);
  pc.rect(10, 6, 26, 3, shade(body, 1.22));
  pc.rect(33, 9, 3, 15, shade(body, 0.76));
  pc.rect(10, 22, 26, 2, BRASS);
  for (const x of [12, 33]) {
    pc.set(x, 8, BRASS);
    pc.set(x, 20, BRASS);
  }
  // Postage meters for eyes
  for (const x of [13, 24]) {
    pc.rect(x, 11, 9, 7, BRASS);
    pc.rect(x + 1, 12, 7, 5, CREAM);
    if (jam) dizzy(pc, x + 3, 13);
    else {
      pc.rect(x + 4, 13, 2, 3, DARK);
      pc.line(x, x === 13 ? 9 : 11, x + 8, x === 13 ? 11 : 9, DARK);
    }
  }
  // The column and the plate that comes down
  const plate = f === 2 ? 33 : 30;
  pc.rect(17, 24, 12, plate - 24, hex('#9aa5b5'));
  pc.rect(17, 24, 3, plate - 24, hex('#d7dee8'));
  pc.rect(6, plate, 34, 4, hex('#6b7686'));
  pc.rect(6, plate, 34, 1, hex('#aeb9c9'));
  pc.rect(8, plate + 4, 30, 2, INKY);
  if (jam) {
    // A crushed parcel stuck under it, papers flying
    pc.rect(12, 34, 22, 4, CARD);
    pc.rect(21, 34, 3, 4, TAPE);
    for (const [x, y] of [[4, 33], [39, 31], [8, 28], [37, 36]]) pc.rect(x, y, 3, 2, WHITE);
  }
  return done(pc);
}

/** A parcel; stamped or not */
function parcel(stamped: boolean): PixelCanvas {
  const pc = new PixelCanvas(16, 16);
  box(pc, 1, 1, 14, 14, CARD);
  pc.rect(7, 1, 2, 14, RED);
  pc.rect(1, 8, 14, 2, RED);
  oval(pc, 5.5, 6.5, 1.6, 1, RED);
  oval(pc, 9.5, 6.5, 1.6, 1, RED);
  if (stamped) {
    pc.rect(9, 1, 6, 6, WHITE);
    pc.rect(10, 2, 4, 4, NAVY);
    pc.set(11, 3, hex('#fde047'));
    pc.set(12, 4, hex('#fde047'));
  }
  pc.outline(hex('#5a3a1e'));
  return pc;
}

/** Your stamp, in the air */
function stamp(): PixelCanvas {
  const pc = new PixelCanvas(12, 12);
  pc.rect(1, 1, 10, 10, WHITE);
  for (let k = 1; k < 11; k += 2) {
    pc.clear(k, 1);
    pc.clear(k, 10);
    pc.clear(1, k);
    pc.clear(10, k);
  }
  pc.rect(3, 3, 6, 6, NAVY);
  pc.rect(3, 6, 6, 3, hex('#58b86c'));
  pc.rect(6, 4, 2, 2, hex('#fde047'));
  return done(pc);
}

/** Quest item: a postcard with a palm tree */
function postcard(): PixelCanvas {
  const pc = new PixelCanvas(17, 13);
  pc.rect(1, 1, 15, 11, CREAM);
  pc.rect(2, 2, 13, 5, hex('#8fd3f4'));
  pc.rect(2, 7, 13, 4, hex('#f2cf7e'));
  pc.disc(12, 4, 1, hex('#fde047'));
  pc.line(6, 9, 7, 4, hex('#8a5a34'));
  for (const [x, y] of [[4, 4], [5, 3], [7, 2], [9, 3], [10, 4]]) pc.set(x, y, hex('#3f9b57'));
  return done(pc);
}

function mailPost(): PixelCanvas {
  const pc = new PixelCanvas(18, 32);
  pc.rect(4, 6, 10, 22, RED);
  oval(pc, 8.5, 6, 6, 3.6, RED);
  pc.rect(4, 6, 2, 22, shade(RED, 1.25));
  pc.rect(12, 6, 2, 22, shade(RED, 0.74));
  pc.rect(3, 9, 12, 1, shade(RED, 0.74));
  pc.rect(6, 11, 6, 2, DARK);
  pc.rect(6, 15, 6, 5, CREAM);
  pc.rect(7, 16, 4, 1, NAVY);
  pc.rect(7, 18, 3, 1, NAVY);
  pc.rect(3, 27, 12, 4, hex('#3a2a34'));
  return done(pc);
}

function parcelPile(): PixelCanvas {
  const pc = new PixelCanvas(36, 32);
  box(pc, 2, 17, 17, 14, CARD);
  pc.rect(9, 17, 3, 14, TAPE);
  box(pc, 20, 20, 14, 11, hex('#b98b62'));
  pc.rect(20, 25, 14, 1, NAVY);
  pc.rect(26, 20, 1, 11, NAVY);
  box(pc, 8, 6, 14, 11, hex('#e2c08a'));
  pc.rect(8, 11, 14, 1, RED);
  pc.rect(14, 6, 1, 11, RED);
  box(pc, 23, 13, 9, 7, hex('#8fb2d9'));
  pc.rect(17, 2, 9, 4, WHITE);
  pc.line(17, 2, 21, 4, hex('#b9c2d0'));
  pc.line(25, 2, 21, 4, hex('#b9c2d0'));
  return done(pc);
}

function pigeonPerch(): PixelCanvas {
  const pc = new PixelCanvas(26, 40);
  pc.rect(12, 12, 3, 27, hex('#8a5a34'));
  pc.rect(12, 12, 1, 27, hex('#b9824f'));
  pc.rect(4, 14, 19, 2, hex('#8a5a34'));
  pc.rect(8, 37, 11, 2, hex('#6e4526'));
  // Two pigeons, one with a satchel
  const pigeon = (x: number, y: number, c: RGBA): void => {
    ball(pc, x, y, 4, 3.4, c);
    ball(pc, x + 3, y - 4, 2, 2, shade(c, 0.85));
    pc.set(x + 4, y - 5, WHITE);
    pc.set(x + 6, y - 4, BRASS);
    pc.line(x - 4, y, x - 5, y + 2, shade(c, 0.6));
  };
  pigeon(7, 10, hex('#b8c4d6'));
  pigeon(17, 10, hex('#e9eef5'));
  pc.rect(15, 10, 4, 3, RED);
  return done(pc);
}

export function buildPostArt(): ClockSprite[] {
  const out: ClockSprite[] = [];
  for (let f = 0; f < 2; f++) {
    out.push({ name: `e_box_hopper${f}`, pc: boxHopper(f), mirror: true });
    out.push({ name: `e_letter_owl${f}`, pc: letterOwl(f), mirror: true });
    out.push({ name: `e_stamp_roller${f}`, pc: stampRoller(f), mirror: true });
  }
  for (let f = 0; f < 3; f++) out.push({ name: `e_tube_mouse${f}`, pc: tubeMouse(f), mirror: true });
  for (let f = 0; f < 5; f++) out.push({ name: `b_grand_franker${f}`, pc: grandFranker(f), mirror: false });
  out.push({ name: 'o_parcel0', pc: parcel(false), mirror: false });
  out.push({ name: 'o_parcel1', pc: parcel(true), mirror: false });
  out.push({ name: 'o_stamp', pc: stamp(), mirror: false });
  out.push({ name: 'o_quest_postcard', pc: postcard(), mirror: false });
  out.push({ name: 'd_mail_post', pc: mailPost(), mirror: false });
  out.push({ name: 'd_parcel_pile', pc: parcelPile(), mirror: false });
  out.push({ name: 'd_pigeon_perch', pc: pigeonPerch(), mirror: false });
  return out;
}
