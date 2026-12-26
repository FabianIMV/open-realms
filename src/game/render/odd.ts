// ============================================================================
// 3.54: how strange R-25 Pastel Reverie and R-26 the Humming Halls look. The
// engine (`sim/odd.rs`) only knows where things are; everything here is
// scenery: a sun that watches you, eyes in the sky, walls that change while
// the lights are off, a street hanging upside down, the Tenant...
// Nothing here is random: it all comes from the frame, the place and how many
// times you blinked or flipped the switch, so it never flickers.
// ============================================================================

import { BlendMode, PaintStyle, Skia, type SkCanvas, type SkColor, type SkPaint } from '@shopify/react-native-skia';
import { REALM_TILE as TS, isSolidTile, T, type RealmView } from '../types';
import type { RenderAssets, SpriteFrame } from './assets';

/** What this file needs of the renderer's sprite batch */
interface Sprites {
  add(f: SpriteFrame | undefined, x: number, y: number, scale?: number): void;
  foot(name: string, cx: number, footY: number, scale?: number): void;
  center(name: string, cx: number, cy: number, scale?: number): void;
  flush(c: SkCanvas): void;
}
type Write = (s: string, x: number, y: number, hex: string, scale: number) => void;

let fill: SkPaint;
let line: SkPaint;
let negative: SkPaint;
const colors = new Map<string, SkColor>();

function ready(): void {
  if (fill) return;
  fill = Skia.Paint();
  fill.setAntiAlias(true);
  line = Skia.Paint();
  line.setAntiAlias(true);
  line.setStyle(PaintStyle.Stroke);
  negative = Skia.Paint();
  negative.setBlendMode(BlendMode.Difference);
}

function paint(hex: string, alpha = 1): SkPaint {
  let k = colors.get(hex);
  if (!k) colors.set(hex, (k = Skia.Color(hex)));
  fill.setColor(k);
  fill.setAlphaf(alpha);
  return fill;
}

function pen(hex: string, width: number, alpha = 1): SkPaint {
  let k = colors.get(hex);
  if (!k) colors.set(hex, (k = Skia.Color(hex)));
  line.setColor(k);
  line.setAlphaf(alpha);
  line.setStrokeWidth(width);
  return line;
}

const box = (c: SkCanvas, x: number, y: number, w: number, h: number, hex: string, alpha = 1): void => {
  c.drawRect(Skia.XYWHRect(x, y, w, h), paint(hex, alpha));
};

/** 0..1, always the same for the same place */
function hash(a: number, b: number, k: number): number {
  const x = Math.sin(a * 127.1 + b * 311.7 + k * 74.7) * 43758.5453;
  return x - Math.floor(x);
}

const clamp = (x: number, a: number, b: number): number => Math.max(a, Math.min(b, x));
const mod = (x: number, n: number): number => ((x % n) + n) % n;

/** Draws `fn` upside down around the height `y` */
function overturned(c: SkCanvas, batch: Sprites, y: number, fn: () => void): void {
  batch.flush(c);
  c.save();
  c.translate(0, 2 * y);
  c.scale(1, -1);
  fn();
  batch.flush(c);
  c.restore();
}

/** Where something at (x, y) on the screen has to look to look at you */
function gaze(w: RealmView, x: number, y: number, reach: number): [number, number] {
  const dx = w.player.x + w.player.w / 2 - w.cameraX - x;
  const dy = w.player.y + w.player.h / 2 - w.cameraY - y;
  const d = Math.max(1, Math.hypot(dx, dy));
  const k = Math.min(1, d / 120) * reach;
  return [(dx / d) * k, (dy / d) * k];
}

// ---------------------------------------------------------------------------
// R-25: the sky
// ---------------------------------------------------------------------------

/** Blinks after which the sun never sleeps again, and after which it grins */
const SUN_WAKES = 12;
const SUN_GRINS = 30;

export function drawOddSun(c: SkCanvas, w: RealmView, viewW: number, parY: number): void {
  ready();
  const t = w.frame;
  const grins = w.blinks >= SUN_GRINS;
  const awake = w.eyesClosed || w.blinks >= SUN_WAKES;
  const x = viewW * 0.76;
  const y = 96 + parY * 0.2;
  const r = grins ? 52 : 42;
  c.drawCircle(x, y, r + 32, paint('#fff7d6', 0.22 + Math.sin(t * 0.03) * 0.05));
  c.drawCircle(x, y, r + 14, paint('#fff7d6', 0.35));
  c.drawCircle(x, y, r, paint('#fff3b0'));
  c.drawCircle(x, y, r - 5, paint('#fde68a'));
  c.drawCircle(x - r * 0.52, y + 10, 6, paint('#f9a8d4', 0.7));
  c.drawCircle(x + r * 0.52, y + 10, 6, paint('#f9a8d4', 0.7));
  // Two eyes; one more in the forehead once it has noticed you, and then more
  const eyes: Array<[number, number, number]> = [[-14, -5, 8], [14, -5, 8]];
  if (w.blinks >= SUN_WAKES) eyes.push([0, -24, 7]);
  if (grins) eyes.push([-30, -22, 5], [30, -22, 5], [-36, 0, 4], [36, 0, 4]);
  eyes.forEach(([ex, ey, er], i) => {
    // They never blink all at once
    const shut = !awake || (t + i * 71) % 330 < 7;
    if (shut) {
      c.drawLine(x + ex - er * 0.8, y + ey, x + ex, y + ey + 4, pen('#b45309', 2.5));
      c.drawLine(x + ex, y + ey + 4, x + ex + er * 0.8, y + ey, pen('#b45309', 2.5));
      return;
    }
    c.drawCircle(x + ex, y + ey, er + 1.5, paint('#b45309'));
    c.drawCircle(x + ex, y + ey, er, paint('#fffdf5'));
    const [gx, gy] = gaze(w, x + ex, y + ey, er * 0.45);
    c.drawCircle(x + ex + gx, y + ey + gy, er * 0.5, paint('#3b1d06'));
    c.drawCircle(x + ex + gx + er * 0.18, y + ey + gy - er * 0.18, er * 0.16, paint('#ffffff'));
  });
  if (grins) {
    // Far too many teeth
    c.drawRRect(Skia.RRectXY(Skia.XYWHRect(x - 21, y + 11, 42, 15), 7, 7), paint('#7c2d12'));
    for (let i = 0; i < 9; i++) {
      box(c, x - 18 + i * 4, y + 12, 3, 5, '#fffdf5');
      box(c, x - 18 + i * 4, y + 19, 3, 5, '#fffdf5');
    }
  } else if (awake) {
    c.drawCircle(x, y + 17, 4, paint('#92400e'));
  } else {
    c.drawLine(x - 6, y + 14, x - 2, y + 17, pen('#b45309', 2.5));
    c.drawLine(x - 2, y + 17, x + 6, y + 14, pen('#b45309', 2.5));
  }
  fill.setAlphaf(1);
}

/** Eyes in the sky: (part of the screen across, height, scale, iris) */
const EYES: Array<[number, number, number, number]> = [
  [0.13, 74, 2, 0],
  [0.41, 128, 1, 1],
  [0.58, 52, 1, 2],
  [0.3, 44, 1, 0],
  [0.93, 176, 2, 1],
  [0.05, 186, 1, 2],
  [0.7, 206, 1, 0],
];

function sprite(c: SkCanvas, a: RenderAssets, name: string, x: number, y: number, scale: number, alpha = 1): void {
  const f = a.frames.get(name);
  if (!f) return;
  const p = paint('#ffffff', alpha);
  c.drawImageRectOptions(a.atlas, f.src, Skia.XYWHRect(Math.round(x - (f.w * scale) / 2), Math.round(y - (f.h * scale) / 2), f.w * scale, f.h * scale), a.sampling.filter, a.sampling.mipmap, p);
  fill.setAlphaf(1);
}

export function drawOddSky(c: SkCanvas, a: RenderAssets, w: RealmView, viewW: number, viewH: number, parY: number): void {
  ready();
  const t = w.frame;
  // Up where the last meadow floats it is always night
  const high = clamp((34 * TS - (w.cameraY + viewH / 2)) / (12 * TS), 0, 1);
  if (high > 0) {
    box(c, 0, 0, viewW, viewH, '#1e1240', 0.86 * high);
    for (let i = 0; i < 40; i++) {
      const x = mod(hash(i, 1, 0) * viewW * 1.4 - w.cameraX * 0.03, viewW);
      box(c, x, hash(i, 2, 0) * viewH, 2, 2, '#ffffff', high * (0.4 + 0.4 * Math.sin(t * 0.04 + i)));
    }
    // Two moons: one sleeps, the other one has noticed
    sprite(c, a, 'od_moon0', viewW * 0.24 - (w.cameraX - 9900) * 0.05, 92 + Math.sin(t * 0.01) * 4, 2, high);
    sprite(c, a, 'od_moon1', viewW * 0.72 - (w.cameraX - 9900) * 0.07, 120 + Math.sin(t * 0.013 + 2) * 5, 3, high);
  }
  // Fish swim by, a little too close together to be clouds
  for (let i = 0; i < 6; i++) {
    const right = i % 2 === 0;
    const speed = 0.35 + (i % 3) * 0.2;
    const x = mod(hash(i, 5, 0) * 900 + (right ? 1 : -1) * t * speed - w.cameraX * 0.16, viewW + 160) - 80;
    const y = 70 + i * 31 + Math.sin(t * 0.025 + i * 2) * 12 + parY * 0.3;
    const name = `od_fish_${i % 3 === 0 ? 'b' : 'a'}${Math.floor(t / 12 + i) % 2}`;
    sprite(c, a, right ? name : `${name}_l`, x, y, i % 3 === 2 ? 1 : 2, 0.9);
  }
  // You close your eyes: the sky opens its own
  if (!w.eyesClosed) return;
  const open = w.deep > 0 ? 2 : w.blinkCool > 9 ? 0 : w.blinkCool > 4 ? 1 : 2;
  const n = w.deep > 0 ? EYES.length : 4;
  for (let i = 0; i < n; i++) {
    const [fx, fy, scale, ir] = EYES[i];
    const x = mod(fx * viewW - w.cameraX * 0.05, viewW + 120) - 60;
    const y = fy + Math.sin(t * 0.02 + i * 1.7) * 6 + parY * 0.25;
    const f = (t + i * 97) % 260 < 8 ? 0 : (t + i * 97) % 260 < 14 ? 1 : open;
    sprite(c, a, `od_eye${f}`, x, y, scale);
    if (f === 2) {
      const [gx, gy] = gaze(w, x, y, 9 * scale);
      sprite(c, a, `od_iris${ir}`, x + gx, y + gy * 0.25, scale);
    }
  }
}

/** Things the sky says, very quietly, and what it says while you dream */
export const SKY_WORDS = ['have we met?', 'you left the door open', 'it was always afternoon', 'nobody is home', 'please hold'];
export const DREAM_WORDS = ['you are still asleep', 'do not count the doors', 'look down', 'we kept your room', 'wake up?'];

export function drawSkyWords(w: RealmView, viewW: number, write: Write): void {
  if (w.cameraY > 70 * TS) return;
  const list = w.eyesClosed ? DREAM_WORDS : SKY_WORDS;
  const span = 700;
  const k = (w.frame % span) / span;
  if (k > 0.62) return;
  const i = Math.floor(w.frame / span) % list.length;
  const x = viewW * (0.16 + 0.42 * hash(i, 3, 0)) - k * 60;
  // Letters the colour of the sky: you're never sure you read them
  write(list[i], x, 74 + hash(i, 4, 0) * 90, w.eyesClosed || w.cameraY < 20 * TS ? '#ffffff' : k < 0.08 || k > 0.54 ? '#c3b3ee' : '#8f7fd0', 0.5);
}

// ---------------------------------------------------------------------------
// The walls
// ---------------------------------------------------------------------------

/** What a stretch of wallpaper may turn into while the lights are off */
const WALL_THINGS = ['od_win_meadow', 'od_clock', 'od_win_eye', 'od_portrait', 'od_win_room', 'od_peep', 'od_win_sea', 'od_stairs', 'od_win_brick', 'od_win_night'];

function hallsWalls(c: SkCanvas, a: RenderAssets, batch: Sprites, w: RealmView, viewW: number, viewH: number): void {
  const c0 = Math.floor(w.cameraX / TS) - 2;
  const c1 = Math.ceil((w.cameraX + viewW) / TS) + 2;
  const r0 = Math.max(4, Math.floor(w.cameraY / TS) - 3);
  const r1 = Math.min(88, Math.ceil((w.cameraY + viewH) / TS) + 5);
  const at = (cc: number, r: number) => (cc < 0 || r < 0 || cc >= w.cols || r >= w.rows ? T.BEDROCK : w.tiles[r * w.cols + cc]);
  // The indoor meadow: a sky painted on the wallpaper, peeling at the edges
  if (c1 > 82 && c0 < 123 && r1 > 45 && r0 < 52) {
    batch.flush(c);
    const bands = ['#9ad4f5', '#aedcf7', '#c3e5f8', '#d8eef6'];
    bands.forEach((h, i) => box(c, 82 * TS, (46 + i * 1.25) * TS, 41 * TS, 1.25 * TS, h));
    for (let i = 0; i < 41; i++) {
      const h = 22 + Math.sin(i * 0.5) * 12 + Math.sin(i * 1.3) * 6;
      box(c, (82 + i) * TS, 51 * TS - h, TS, h, '#8fd6a0');
      const peel = hash(i, 7, 0);
      if (peel > 0.6) box(c, (82 + i) * TS, 46 * TS, 10 + peel * 14, 6 + (peel - 0.6) * 40, '#d9c56a');
    }
  }
  // The break room, again: the same wallpaper after a very long time
  if (c1 > 4 && c0 < 30 && r1 > 78) {
    batch.flush(c);
    box(c, 5 * TS, 79 * TS, 24 * TS, 7 * TS, '#7a1f2b', 0.42);
    for (let i = 0; i < 9; i++) box(c, (6 + i * 2.6) * TS, 79 * TS, 5, 30 + hash(i, 1, 9) * 90, '#4a0f1c', 0.35);
  }
  for (let cc = c0; cc <= c1; cc++) {
    if (mod(cc, 6) !== 3) continue;
    for (let r = r0; r <= r1; r++) {
      if (at(cc, r) === T.AIR || !isSolidTile(at(cc, r))) continue;
      // Three rows of air over a floor: a wall worth hanging something on
      if (![1, 2, 3, 4].every((k) => at(cc, r - k) === T.AIR && at(cc - 1, r - k) === T.AIR && at(cc + 1, r - k) === T.AIR)) continue;
      // Not in the hallways that repeat (they'd give the trick away), nor in
      // the rooms that already have their own strangeness
      if ((r === 63 && cc < 176) || r === 31 || (r <= 51 && cc < 300) || r > 90) continue;
      const h = hash(cc, r, w.switchesFlipped);
      if (h > 0.5) continue;
      if (w.decor.some((d) => Math.abs(d.x - cc * TS) < 60 && Math.abs(d.y - r * TS) < 80 && d.kind !== 'house_a')) continue;
      const name = WALL_THINGS[Math.floor(h * 2 * WALL_THINGS.length)];
      const x = cc * TS + TS / 2;
      const y = (r - 2.6) * TS;
      if (hash(cc, r, w.switchesFlipped + 0.5) > 0.82) overturned(c, batch, y, () => batch.center(name, x, y));
      else batch.center(name, x, y);
    }
  }
}

/** The windowless block, but someone gave it windows; they repeat like the
 *  shaft inside does, so falling never shows a seam */
function reverieWalls(c: SkCanvas, a: RenderAssets, batch: Sprites, w: RealmView, viewW: number, viewH: number): void {
  const x0 = w.cameraX;
  const y0 = w.cameraY;
  const seen = (x: number, y: number, m: number) => x > x0 - m && x < x0 + viewW + m && y > y0 - m && y < y0 + viewH + m;
  if (!seen(239 * TS, y0 + viewH / 2, 14 * TS) || y0 > 53 * TS) return;
  const t = w.frame;
  const things = ['od_chair', 'od_phone0', 'od_clock', 'd_lone_door', 'od_fish_a0', 'od_portrait', 'od_desk', 'd_giant_flower'];
  for (let k = 0; k < 3; k++) {
    things.forEach((name, i) => {
      const y = (9 + k * 16 + i * 2) * TS + Math.sin(t * 0.03 + i * 2) * 8;
      if (y > 51 * TS || !seen(239 * TS, y, 80)) return;
      const x = (236.9 + hash(i, 3, 3) * 4.2) * TS;
      if (i % 2) overturned(c, batch, y, () => batch.center(name, x, y));
      else batch.center(name, x, y);
    });
  }
}

export function drawOddWalls(c: SkCanvas, a: RenderAssets, batch: Sprites, w: RealmView, viewW: number, viewH: number): void {
  ready();
  if (w.home && w.home.inside >= 0) return;
  if (w.realm === 'halls') hallsWalls(c, a, batch, w, viewW, viewH);
  else reverieWalls(c, a, batch, w, viewW, viewH);
}

// ---------------------------------------------------------------------------
// The places
// ---------------------------------------------------------------------------

export function drawOddPlaces(c: SkCanvas, a: RenderAssets, batch: Sprites, w: RealmView, viewW: number, viewH: number, write: Write): void {
  ready();
  if (w.home && w.home.inside >= 0) return;
  const t = w.frame;
  const x0 = w.cameraX;
  const y0 = w.cameraY;
  const px = w.player.x + w.player.w / 2;
  const foot = w.player.y + w.player.h;
  /** Is the room (columns, rows) on the screen? */
  const see = (ca: number, cb: number, ra: number, rb: number) =>
    (cb + 1) * TS > x0 - 60 && ca * TS < x0 + viewW + 60 && (rb + 1) * TS > y0 - 60 && ra * TS < y0 + viewH + 60;

  if (w.realm === 'reverie') {
    // The street that hangs: its houses grow downwards, lights on
    if (see(82, 126, 33, 41)) {
      const y = 36 * TS;
      const street: Array<[string, number]> = [
        ['d_house_a@reverie', 90], ['d_giant_flower', 94], ['d_house_b@reverie', 99], ['d_swing_set', 105], ['d_house_a@reverie', 111], ['d_giant_flower', 114], ['d_house_b@reverie', 118], ['d_lone_door', 123],
      ];
      overturned(c, batch, y, () => street.forEach(([n, cc]) => batch.foot(n, cc * TS + TS / 2, y + 2)));
      // Someone walks along it, the other way up, keeping your pace
      const nx = clamp(px, 84 * TS, 125 * TS);
      if (foot < 42 * TS) overturned(c, batch, y, () => batch.foot(`od_nobody${Math.floor(w.blinks / 2) % 3}`, nx, y + 2));
    }
    // The phone in the empty field. It rings until you come
    if (see(94, 100, 71, 74)) {
      const near = Math.abs(px - 97.5 * TS) < 60;
      const ring = !near && t % 90 < 45 && Math.floor(t / 3) % 2 === 0;
      batch.foot(`od_phone${ring ? 1 : 0}`, 97.5 * TS, 74 * TS + 2);
      if (!near && t % 90 < 45) {
        batch.flush(c);
        write('ring', 97.5 * TS + Math.sin(t) * 2, 74 * TS - 76, '#be185d', 0.42);
      }
    }
  } else {
    // The indoor meadow: cardboard weather, and rain from the sprinklers
    if (see(82, 122, 46, 51)) {
      for (let i = 0; i < 6; i++) {
        const sway = Math.sin(t * 0.02 + i) * 3;
        batch.foot(i === 3 ? 'od_card1' : 'od_card0', (87 + i * 6) * TS + sway, 46 * TS + 62 + (i % 2) * 6);
      }
      batch.flush(c);
      for (let i = 0; i < 46; i++) {
        const x = (83 + hash(i, 1, 4) * 39) * TS;
        const y = 46.5 * TS + mod(hash(i, 2, 4) * 180 + t * 4, 4.3 * TS);
        c.drawLine(x, y, x - 1, y + 8, pen('#5b9bd5', 1.5, 0.55));
      }
    }
    // The office on the ceiling: they all work up there
    if (see(188, 236, 46, 51)) {
      const y = 46 * TS;
      overturned(c, batch, y, () => {
        for (let i = 0; i < 6; i++) {
          const x = (195 + i * 7) * TS;
          batch.foot('od_desk', x, y + 1);
          batch.foot(px < x ? 'od_chair_l' : 'od_chair', x - 50, y + 1);
          if (i % 2) batch.foot(`od_nobody${i % 3}`, x - 52, y - 12);
          batch.foot(i % 2 ? 'd_office_plant' : 'd_water_cooler', x + 62, y + 1);
        }
      });
      batch.flush(c);
      // ...so the ceiling lights are on your floor
      for (let i = 0; i < 7; i++) {
        const x = (191 + i * 7) * TS;
        box(c, x - 26, 51 * TS - 4, 52, 4, '#fffbe6');
        const glow = Skia.PathBuilder.Make();
        glow.moveTo(x - 26, 51 * TS - 4);
        glow.lineTo(x + 26, 51 * TS - 4);
        glow.lineTo(x + 58, 47 * TS);
        glow.lineTo(x - 58, 47 * TS);
        glow.close();
        c.drawPath(glow.build(), paint('#fff7c9', 0.2));
      }
    }
    // The meeting: every chair turns to look at you
    if (see(262, 298, 40, 49)) {
      const y = 49 * TS;
      batch.flush(c);
      box(c, 275 * TS, 44.7 * TS, 10 * TS, 2.4 * TS, '#8a6428');
      box(c, 275 * TS + 5, 44.7 * TS + 5, 10 * TS - 10, 2.4 * TS - 10, '#fdfdf6');
      write('TODAY: YOU', 280 * TS, 45.85 * TS, '#c0392b', 0.8);
      write('(you are late)', 280 * TS, 46.6 * TS, '#64748b', 0.42);
      for (let i = 0; i < 9; i++) {
        const x = (269.5 + i * 3) * TS;
        batch.foot(px < x ? 'od_chair_l' : 'od_chair', x, y + 2, 2);
      }
    }
    // The even smaller room: the whole Break Room, for someone tiny
    if (see(50, 55, 62, 64)) {
      const y = 64 * TS + 1;
      batch.foot('d_house_a@halls', 51.2 * TS, y, 0.7);
      batch.foot('d_water_cooler', 52.4 * TS, y, 0.7);
      batch.foot('od_nobody0', 53.1 * TS, y, 0.7);
      batch.foot('d_office_plant', 53.7 * TS, y, 0.7);
      batch.foot('od_nobody1', 54.4 * TS, y, 0.7);
      batch.foot('od_nobody2', 55.1 * TS, y, 0.7);
    }
    // The break room, again: everybody where you left them, facing you
    if (see(5, 28, 79, 86)) {
      const y = 86 * TS + 2;
      batch.foot('d_house_a@halls', 10 * TS, y);
      batch.foot('d_water_cooler', 14.5 * TS, y);
      batch.foot('d_office_plant', 20 * TS, y);
      [13, 17, 22].forEach((cc, i) => {
        // They lean closer when you aren't looking at them
        const away = (w.player.facing > 0) === (cc * TS < px);
        batch.foot(`od_nobody${i}`, cc * TS + (away ? Math.sign(px - cc * TS) * 10 : 0), y);
      });
      batch.flush(c);
      write('you were just here', 17 * TS, 81 * TS, '#f5d0c5', 0.42);
    }
    // The shy hallway: its last door is always as far away as before
    if (see(84, 182, 26, 31) && foot <= 32 * TS && px < 141 * TS) {
      const y = 31 * TS;
      const x = px + 270 - Math.sin(t * 0.05) * 2;
      batch.flush(c);
      box(c, x - 40, 26 * TS, 400, 5 * TS, '#1b170b', 0.25);
      batch.foot('d_wall_door', x + 6, y + 2);
      batch.foot('d_exit_sign', x + 6, y - 78);
    }
  }
  batch.flush(c);
  fill.setAlphaf(1);
}

// ---------------------------------------------------------------------------
// The deep dream, slips, the Tenant and the sign of a door
// ---------------------------------------------------------------------------

/** R-25: down in the deep dream the world rocks and breathes */
export function oddLean(c: SkCanvas, w: RealmView, viewW: number, viewH: number): void {
  if (w.realm !== 'reverie' || w.deep <= 0) return;
  const k = Math.min(1, (600 - w.deep) / 40);
  c.translate(viewW / 2, viewH / 2);
  c.rotate(Math.sin(w.frame * 0.018) * 3.5 * k, 0, 0);
  const s = 1.06 + Math.sin(w.frame * 0.03) * 0.03 * k;
  c.scale(s, s);
  c.translate(-viewW / 2, -viewH / 2);
}

export function drawDeepDream(c: SkCanvas, w: RealmView, viewW: number, viewH: number): void {
  ready();
  // Holding X: the eyelids get heavier and heavier
  if (w.deepHold > 6) {
    const lid = viewH * 0.36 * Math.min(1, (w.deepHold - 6) / 24);
    box(c, 0, 0, viewW, lid, '#241536', 0.92);
    box(c, 0, viewH - lid, viewW, lid, '#241536', 0.92);
  }
  if (w.deep <= 0) return;
  // Everything turns into its own negative
  negative.setColor(Skia.Color('#f3e6ff'));
  c.drawRect(Skia.XYWHRect(0, 0, viewW, viewH), negative);
  // The last seconds: light comes in through the lids
  const left = w.deep;
  if (left < 180) {
    const k = 1 - left / 180;
    const beat = 0.5 + 0.5 * Math.sin(w.frame * (0.12 + k * 0.3));
    box(c, 0, viewH / 2 - 60 * k, viewW, 120 * k, '#ffffff', 0.1 + 0.2 * k * beat);
  }
  // You sank a moment ago: a flash of dark
  const since = 600 - left;
  if (since < 20) box(c, 0, 0, viewW, viewH, '#120a20', 1 - since / 20);
  fill.setAlphaf(1);
}

/** R-26: for a moment all you see is the inside of the wall */
export function drawSlip(c: SkCanvas, w: RealmView, viewW: number, viewH: number): void {
  if (w.slipTime <= 0) return;
  ready();
  const k = w.slipTime / 16;
  for (let i = 0; i < 12; i++) {
    const h = (viewH / 12) * (0.4 + hash(i, w.slipTime, 1) * 0.9) * k;
    const x = (hash(i, w.slipTime, 2) - 0.5) * 120;
    box(c, x - 60, (i * viewH) / 12, viewW + 120, h, i % 3 === 0 ? '#1b170b' : i % 3 === 1 ? '#d9c56a' : '#a98d3f', 0.85 * k);
  }
  fill.setAlphaf(1);
}

export function drawTenant(c: SkCanvas, a: RenderAssets, batch: Sprites, w: RealmView): void {
  if (!w.tenant) return;
  ready();
  const x = w.tenant.x - w.cameraX;
  const y = w.tenant.y - w.cameraY;
  const px = w.player.x + w.player.w / 2 - w.cameraX;
  const watched = w.player.facing > 0 === x > px;
  const f = watched ? 0 : Math.floor(w.frame / 14) % 2;
  // His own light, just enough to know that he is there
  c.drawCircle(x, y - 128, 46, paint('#ffdf9a', 0.1 + 0.03 * Math.sin(w.frame * 0.3)));
  c.drawCircle(x, y - 128, 26, paint('#ffdf9a', 0.16));
  fill.setAlphaf(1);
  batch.flush(c);
  batch.foot(x > px ? `od_tenant${f}_l` : `od_tenant${f}`, x, y + 2);
  batch.flush(c);
  // Two eyes that look at you from inside the shade
  const [gx] = gaze(w, x, y - 126, 2);
  box(c, x - 9 + gx, y - 129, 5, 5, '#fffbe0');
  box(c, x + 5 + gx, y - 129, 5, 5, '#fffbe0');
}

/** ▲ over the door you stand at */
export function drawOddDoorSign(c: SkCanvas, w: RealmView): void {
  ready();
  const x = Math.round(w.player.x + w.player.w / 2 - w.cameraX);
  const y = Math.round(w.player.y - w.cameraY - 30 + Math.sin(w.frame * 0.12) * 2);
  c.drawRRect(Skia.RRectXY(Skia.XYWHRect(x - 10, y - 10, 20, 18), 5, 5), paint('#0f172a', 0.92));
  const p = Skia.PathBuilder.Make();
  p.moveTo(x, y - 6);
  p.lineTo(x + 6, y + 4);
  p.lineTo(x - 6, y + 4);
  p.close();
  c.drawPath(p.build(), paint('#f0abfc'));
  fill.setAlphaf(1);
}

// ---------------------------------------------------------------------------
// What the villagers say while you dream, or in the dark
// ---------------------------------------------------------------------------

export const ODD_LINES: Record<'reverie' | 'halls', string[]> = {
  reverie: [
    'You closed your eyes. So did I. Then who is looking at us?',
    'My balloons are full of last Tuesday. Please don\'t pop them.',
    'I dreamed about you before you came. You were taller. And you had my face.',
    'The gems down here hum back. Yesterday they knew my name.',
  ],
  halls: [
    'Don\'t turn around too fast. The one with the lampshade is shy.',
    'I sell maps of this place. They are all blank. They are all correct.',
    'There is another break room under this one. There is another me in it.',
    'I dug down for a year and came out of the ceiling.',
  ],
};

/** Their other line, or '' when they talk as always */
export function oddLine(w: RealmView): string {
  if (w.realm === 'reverie' && w.eyesClosed) return ODD_LINES.reverie[w.talk] ?? '';
  if (w.realm === 'halls' && w.lightsOff) return ODD_LINES.halls[w.talk] ?? '';
  return '';
}
