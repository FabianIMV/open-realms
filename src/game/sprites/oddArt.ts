// ============================================================================
// 3.54: the strange things of R-25 Pastel Reverie and R-26 the Humming Halls,
// drawn in code (pixel-art): eyes for the sky, fish that swim in the air, the
// phone in the empty field, windows that show what they shouldn't, a clock
// without hands, office furniture, the ones with no face and the Tenant.
// ============================================================================

import { hex, PixelCanvas, shade, type RGBA } from './pixels';
import type { ClockSprite } from './clockArt';
import { ball, DARK, done, limb, oval, WHITE } from './beyondArt';

/** A big eye with lashes: 0 closed, 1 half open, 2 wide open (no iris) */
function skyEye(f: number): PixelCanvas {
  const pc = new PixelCanvas(48, 30);
  const lash = hex('#5b3a7e');
  const ry = [0, 5, 10][f];
  if (f > 0) {
    oval(pc, 23.5, 15, 20, ry + 1.5, lash);
    oval(pc, 23.5, 15, 18.5, ry, hex('#fffaf5'));
    // Shade under the lid
    for (let x = 6; x < 42; x++) {
      const e = Math.round(15 - ry * Math.sqrt(Math.max(0, 1 - ((x - 23.5) / 18.8) ** 2)));
      pc.rect(x, e, 1, f === 2 ? 3 : 2, hex('#e6d3f0'));
    }
    pc.rect(6, 15, 3, 2, hex('#f9a8d4'));
  }
  for (let i = 0; i < 7; i++) {
    const x = 6 + i * 6;
    const k = (x - 23.5) / 18;
    const y = f === 0 ? 16 + Math.round((1 - k * k) * 4) : 15 - Math.round(ry * Math.sqrt(Math.max(0, 1 - k * k)));
    limb(pc, x, y, x + k * 4, f === 0 ? y + 4 : y - 4, 2, lash);
  }
  if (f === 0) for (let x = 4; x < 44; x++) pc.rect(x, 15 + Math.round((1 - ((x - 23.5) / 20) ** 2) * 4), 1, 2, lash);
  return pc;
}

function iris(c: RGBA): PixelCanvas {
  const pc = new PixelCanvas(16, 16);
  oval(pc, 7.5, 7.5, 7, 7, shade(c, 0.7));
  oval(pc, 7.5, 7.5, 5.6, 5.6, c);
  for (let i = 0; i < 12; i++) {
    const a = (i * Math.PI) / 6;
    pc.line(7.5 + Math.cos(a) * 3.4, 7.5 + Math.sin(a) * 3.4, 7.5 + Math.cos(a) * 5.4, 7.5 + Math.sin(a) * 5.4, shade(c, 1.2));
  }
  oval(pc, 7.5, 7.5, 3, 3, DARK);
  pc.rect(9, 4, 2, 2, WHITE);
  return pc;
}

/** A fish that swims in the sky, wearing a small hat for the occasion */
function skyFish(f: number, c: RGBA): PixelCanvas {
  const pc = new PixelCanvas(30, 20);
  const s = f === 0 ? -2 : 2;
  limb(pc, 8, 11, 3, 7 + s, 3, shade(c, 0.85));
  limb(pc, 8, 11, 3, 15 + s, 3, shade(c, 0.85));
  ball(pc, 16, 11, 9, 5.5, c);
  for (let i = 0; i < 3; i++) pc.line(12 + i * 3, 8, 11 + i * 3, 14, shade(c, 1.15));
  oval(pc, 21, 9.5, 2.2, 2.2, WHITE);
  pc.rect(21, 9, 2, 2, DARK);
  pc.rect(23, 13, 2, 1, shade(c, 0.6));
  limb(pc, 14, 16, 12, 18, 2, shade(c, 0.85));
  pc.rect(15, 3, 6, 3, hex('#4c3575'));
  pc.rect(13, 5, 10, 1, hex('#4c3575'));
  pc.rect(15, 4, 6, 1, hex('#f9a8d4'));
  return done(pc);
}

/** An old dial phone on a round little table; 1 = ringing */
function phone(f: number): PixelCanvas {
  const pc = new PixelCanvas(26, 32);
  const red = hex('#e0527a');
  // Table
  pc.rect(3, 17, 20, 2, hex('#f5e6fa'));
  pc.rect(3, 19, 20, 1, hex('#c4a3d6'));
  pc.rect(12, 20, 2, 9, hex('#c4a3d6'));
  pc.rect(8, 29, 10, 2, hex('#c4a3d6'));
  // Phone
  oval(pc, 12.5, 14, 7, 3, shade(red, 0.8));
  oval(pc, 12.5, 12, 5.5, 3.5, red);
  oval(pc, 12.5, 13, 2.6, 2.2, WHITE);
  pc.set(12, 13, red);
  const j = f === 1 ? -3 : 0;
  limb(pc, 6, 7 + j, 19, 7 + j, 3, shade(red, 1.08));
  pc.rect(4, 6 + j, 4, 4, red);
  pc.rect(17, 6 + j, 4, 4, red);
  return done(pc);
}

/** A window set in a wall. What it shows is never what should be outside */
function oddWindow(kind: 'meadow' | 'sea' | 'eye' | 'night' | 'room' | 'brick'): PixelCanvas {
  const pc = new PixelCanvas(22, 26);
  const frame = hex('#f4ecd2');
  pc.rect(1, 1, 20, 22, frame);
  pc.rect(0, 23, 22, 2, shade(frame, 0.86));
  const x0 = 3;
  const y0 = 3;
  const W = 16;
  const H = 18;
  if (kind === 'meadow') {
    pc.rect(x0, y0, W, 11, hex('#a8dcff'));
    pc.rect(x0 + 2, y0 + 3, 6, 2, WHITE);
    pc.rect(x0 + 4, y0 + 2, 3, 1, WHITE);
    for (let x = 0; x < W; x++) {
      const h = 7 + Math.round(Math.sin(x * 0.35) * 2);
      pc.rect(x0 + x, y0 + H - h, 1, h, hex('#7ed58b'));
      pc.set(x0 + x, y0 + H - h, hex('#a9efb0'));
    }
    pc.rect(x0 + 11, y0 + 7, 3, 4, hex('#b48bd8'));
  } else if (kind === 'sea') {
    pc.rect(x0, y0, W, H, hex('#1f5f8b'));
    for (let y = 0; y < H; y += 3) for (let x = (y % 2) * 3; x < W; x += 6) pc.rect(x0 + x, y0 + y, 3, 1, hex('#3f8fbf'));
    oval(pc, x0 + 9, y0 + 9, 4, 2, hex('#f5a742'));
    pc.rect(x0 + 3, y0 + 7, 2, 5, hex('#f5a742'));
    pc.set(x0 + 11, y0 + 8, DARK);
  } else if (kind === 'eye') {
    pc.rect(x0, y0, W, H, hex('#e8b9a0'));
    oval(pc, x0 + 7.5, y0 + 9, 7, 5.5, WHITE);
    oval(pc, x0 + 7.5, y0 + 9, 3.6, 3.6, hex('#6b8f3a'));
    oval(pc, x0 + 7.5, y0 + 9, 1.7, 1.7, DARK);
    pc.rect(x0 + 9, y0 + 7, 1, 1, WHITE);
    pc.rect(x0, y0 + 1, W, 2, hex('#c98f78'));
  } else if (kind === 'night') {
    pc.rect(x0, y0, W, H, hex('#141432'));
    for (const [x, y] of [[2, 3], [12, 2], [6, 7], [13, 9], [3, 13], [9, 14], [14, 15]]) pc.set(x0 + x, y0 + y, WHITE);
    oval(pc, x0 + 9, y0 + 5, 2.4, 2.4, hex('#fff1b8'));
  } else if (kind === 'room') {
    // The same room, with the same window
    pc.rect(x0, y0, W, H, hex('#d9c56a'));
    pc.rect(x0, y0 + 14, W, 4, hex('#a8905a'));
    pc.rect(x0 + 5, y0 + 4, 7, 8, frame);
    pc.rect(x0 + 6, y0 + 5, 5, 6, hex('#d9c56a'));
    pc.rect(x0 + 7, y0 + 6, 3, 3, frame);
    pc.set(x0 + 8, y0 + 7, hex('#6b5a24'));
  } else {
    pc.rect(x0, y0, W, H, hex('#a4553f'));
    for (let y = 0; y < H; y += 3) {
      pc.rect(x0, y0 + y, W, 1, hex('#cfa892'));
      for (let x = (y % 2) * 3; x < W; x += 6) pc.rect(x0 + x, y0 + y, 1, 3, hex('#cfa892'));
    }
  }
  if (kind !== 'eye') {
    pc.rect(10, 3, 1, 18, frame);
    pc.rect(3, 11, 16, 1, frame);
  }
  return done(pc);
}

/** A clock that gave up: no hands, and too many hours */
function clock(): PixelCanvas {
  const pc = new PixelCanvas(20, 20);
  oval(pc, 9.5, 9.5, 8.6, 8.6, hex('#5a4a3a'));
  oval(pc, 9.5, 9.5, 7.2, 7.2, hex('#fbf6e6'));
  for (let i = 0; i < 17; i++) {
    const a = (i * Math.PI * 2) / 17;
    pc.set(Math.round(9.5 + Math.cos(a) * 5.8), Math.round(9.5 + Math.sin(a) * 5.8), DARK);
  }
  pc.set(9, 9, hex('#c0392b'));
  return done(pc);
}

/** A framed picture of someone in an aviator cap, seen from behind */
function portrait(): PixelCanvas {
  const pc = new PixelCanvas(20, 24);
  pc.rect(1, 1, 18, 22, hex('#8a6428'));
  pc.rect(2, 2, 16, 20, hex('#c79a45'));
  pc.rect(4, 4, 12, 16, hex('#e8d98a'));
  pc.rect(4, 14, 12, 6, hex('#b59b4f'));
  oval(pc, 9.5, 11, 3.6, 3.6, hex('#1f8f8a'));
  pc.rect(6, 11, 8, 1, hex('#5a3a1e'));
  pc.rect(7, 14, 6, 4, hex('#f08a3c'));
  pc.rect(7, 18, 2, 2, hex('#2f4a7a'));
  pc.rect(11, 18, 2, 2, hex('#2f4a7a'));
  return done(pc);
}

/** A hole in the wallpaper, with two eyes minding their own business */
function peephole(): PixelCanvas {
  const pc = new PixelCanvas(20, 16);
  oval(pc, 9.5, 8, 8, 5.5, hex('#efe0a0'));
  oval(pc, 9.5, 8, 7, 4.5, hex('#15120a'));
  pc.rect(5, 6, 3, 3, hex('#fff7cf'));
  pc.rect(12, 6, 3, 3, hex('#fff7cf'));
  pc.set(6, 7, DARK);
  pc.set(13, 7, DARK);
  return pc;
}

/** Three stairs that start halfway up the wall and go nowhere */
function wallStairs(): PixelCanvas {
  const pc = new PixelCanvas(30, 22);
  const c = hex('#a98d58');
  for (let i = 0; i < 4; i++) {
    pc.rect(1 + i * 7, 16 - i * 5, 7, 5, c);
    pc.rect(1 + i * 7, 16 - i * 5, 7, 1, shade(c, 1.25));
  }
  return done(pc);
}

/** Office chair, facing right */
function chair(): PixelCanvas {
  const pc = new PixelCanvas(18, 26);
  const c = hex('#7a3f4a');
  limb(pc, 4, 3, 4, 13, 3, c);
  pc.rect(3, 13, 12, 3, shade(c, 1.12));
  pc.rect(3, 16, 12, 1, shade(c, 0.7));
  pc.rect(8, 17, 2, 5, hex('#8a8f98'));
  pc.rect(3, 22, 12, 1, hex('#5c616b'));
  pc.rect(3, 23, 2, 2, DARK);
  pc.rect(13, 23, 2, 2, DARK);
  return done(pc);
}

/** Desk with a computer that is waiting for something */
function desk(): PixelCanvas {
  const pc = new PixelCanvas(40, 30);
  const c = hex('#b08d57');
  pc.rect(2, 16, 36, 3, shade(c, 1.12));
  pc.rect(2, 19, 36, 1, shade(c, 0.7));
  pc.rect(4, 20, 3, 9, c);
  pc.rect(26, 20, 10, 9, c);
  pc.rect(28, 23, 6, 1, shade(c, 0.6));
  pc.rect(28, 26, 6, 1, shade(c, 0.6));
  pc.rect(10, 4, 14, 11, hex('#d8d3c4'));
  pc.rect(12, 6, 10, 7, hex('#123524'));
  pc.rect(13, 8, 5, 1, hex('#4ade80'));
  pc.rect(13, 10, 1, 1, hex('#4ade80'));
  pc.rect(14, 15, 6, 1, hex('#a9a493'));
  pc.rect(28, 13, 7, 3, WHITE);
  pc.rect(29, 12, 7, 1, hex('#e8e2d0'));
  return done(pc);
}

/** A cardboard cloud on two strings; 1 is a cardboard sun */
function cardboard(f: number): PixelCanvas {
  const pc = new PixelCanvas(34, 34);
  pc.rect(10, 0, 1, 18, hex('#8a7a5a'));
  pc.rect(23, 0, 1, 18, hex('#8a7a5a'));
  if (f === 0) {
    const w = hex('#fdfdf8');
    oval(pc, 10, 24, 7, 5, w);
    oval(pc, 18, 21, 8, 7, w);
    oval(pc, 25, 25, 6, 4, w);
    pc.rect(6, 27, 24, 2, hex('#d9d3c0'));
  } else {
    oval(pc, 16.5, 23, 9, 9, hex('#ffd75e'));
    oval(pc, 16.5, 23, 7, 7, hex('#ffe89a'));
    pc.rect(13, 21, 2, 2, DARK);
    pc.rect(19, 21, 2, 2, DARK);
    pc.rect(14, 26, 6, 1, hex('#b5651d'));
  }
  return done(pc);
}

/** One of the people of the break room, again: nobody drew their face */
function faceless(k: number): PixelCanvas {
  const pc = new PixelCanvas(20, 30);
  const coat = [hex('#4f7a4a'), hex('#b0673a'), hex('#4a6596')][k];
  const skin = hex('#e9d3bd');
  pc.rect(6, 25, 3, 4, shade(coat, 0.55));
  pc.rect(11, 25, 3, 4, shade(coat, 0.55));
  ball(pc, 9.5, 20, 5.5, 6.5, coat);
  limb(pc, 4, 17, 3, 24, 2, coat);
  limb(pc, 15, 17, 16, 24, 2, coat);
  oval(pc, 9.5, 9, 5.5, 6, skin);
  oval(pc, 9.5, 9.5, 4, 4.4, shade(skin, 1.06));
  pc.rect(4, 3, 11, 3, shade(coat, 0.8));
  pc.rect(6, 1, 7, 3, shade(coat, 0.95));
  return done(pc);
}

/** A moon with a sleeping face; 1 has just noticed you */
function moon(f: number): PixelCanvas {
  const pc = new PixelCanvas(46, 46);
  const c = f === 0 ? hex('#f6ecd0') : hex('#f3cfe0');
  ball(pc, 22.5, 22.5, 20, 20, c);
  for (const [x, y, r] of [[12, 12, 3], [33, 31, 4], [30, 9, 2], [11, 33, 2.5]]) oval(pc, x, y, r, r, shade(c, 0.88));
  if (f === 0) {
    pc.line(13, 21, 16, 23, DARK);
    pc.line(16, 23, 19, 21, DARK);
    pc.line(26, 21, 29, 23, DARK);
    pc.line(29, 23, 32, 21, DARK);
    pc.rect(20, 30, 5, 1, DARK);
  } else {
    for (const x of [16, 29]) {
      oval(pc, x, 21, 4, 5, WHITE);
      oval(pc, x, 22, 2, 2.6, DARK);
    }
    oval(pc, 22.5, 32, 2.5, 3.2, DARK);
  }
  return done(pc);
}

/** The Tenant: very tall, very thin, with a lampshade for a head */
function tenant(f: number): PixelCanvas {
  const pc = new PixelCanvas(34, 74);
  const suit = hex('#2c2638');
  const s = f === 0 ? 0 : 2;
  // Endless legs
  limb(pc, 14, 44, 12 - s, 71, 3, suit);
  limb(pc, 19, 44, 21 + s, 71, 3, suit);
  pc.rect(9 - s, 71, 6, 2, DARK);
  pc.rect(19 + s, 71, 6, 2, DARK);
  // Body and arms down to the knees
  for (let y = 20; y < 46; y++) {
    const w = y < 26 ? 11 : 9;
    pc.rect(Math.round(16.5 - w / 2), y, w, 1, suit);
  }
  limb(pc, 11, 22, 7, 40, 3, suit);
  limb(pc, 7, 40, 8 + s, 56, 2, suit);
  limb(pc, 22, 22, 26, 40, 3, suit);
  limb(pc, 26, 40, 25 - s, 56, 2, suit);
  pc.rect(7 + s, 56, 3, 4, hex('#d9c9b4'));
  pc.rect(24 - s, 56, 3, 4, hex('#d9c9b4'));
  pc.rect(16, 22, 2, 12, hex('#a63a50'));
  // Neck and lampshade
  pc.rect(16, 15, 2, 6, hex('#b8963c'));
  for (let y = 2; y < 16; y++) {
    const w = 10 + Math.round((y - 2) * 0.85);
    pc.rect(Math.round(17 - w / 2), y, w, 1, y % 14 === 2 || y === 15 ? hex('#b9824a') : hex('#f2d9a0'));
  }
  for (let x = 12; x < 23; x += 3) pc.rect(x, 4, 1, 11, hex('#e0bf80'));
  // Two holes where the light looks out
  pc.rect(12, 9, 3, 3, hex('#4a3010'));
  pc.rect(19, 9, 3, 3, hex('#4a3010'));
  return done(pc);
}

export function buildOddArt(): ClockSprite[] {
  const out: ClockSprite[] = [];
  const add = (name: string, pc: PixelCanvas, mirror = false) => out.push({ name, pc, mirror });
  for (let f = 0; f < 3; f++) add(`od_eye${f}`, skyEye(f));
  ['#7fb7e8', '#c98be0', '#e58fb0'].forEach((h, i) => add(`od_iris${i}`, iris(hex(h))));
  for (let f = 0; f < 2; f++) {
    add(`od_fish_a${f}`, skyFish(f, hex('#f7b267')), true);
    add(`od_fish_b${f}`, skyFish(f, hex('#7fd6c2')), true);
    add(`od_phone${f}`, phone(f));
    add(`od_card${f}`, cardboard(f));
    add(`od_moon${f}`, moon(f));
    add(`od_tenant${f}`, tenant(f), true);
  }
  for (const k of ['meadow', 'sea', 'eye', 'night', 'room', 'brick'] as const) add(`od_win_${k}`, oddWindow(k));
  add('od_clock', clock());
  add('od_portrait', portrait());
  add('od_peep', peephole());
  add('od_stairs', wallStairs());
  add('od_chair', chair(), true);
  add('od_desk', desk());
  for (let k = 0; k < 3; k++) add(`od_nobody${k}`, faceless(k));
  return out;
}
