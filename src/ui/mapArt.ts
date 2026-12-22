// ============================================================================
// The floating islands of the world map, drawn with the game's own sprites.
// Each screen paints all its islands in a single picture: nothing here is a
// component, so a map costs one canvas however many realms it has.
// ============================================================================

import { BlendMode, Skia, type SkCanvas, type SkPaint } from '@shopify/react-native-skia';
import type { RenderAssets } from '../game/render/assets';

export interface Point {
  x: number;
  y: number;
}

/** Sprite pixels are drawn as thirds of a point, so they stay sharp on the phone */
export function snapScale(k: number): number {
  return Math.max(1 / 3, Math.floor(k * 3) / 3);
}

let shade: SkPaint | null = null;
/** A guardian still to be met: only its shadow */
function shadePaint(): SkPaint {
  if (!shade) {
    shade = Skia.Paint();
    shade.setColorFilter(Skia.ColorFilter.MakeBlend(Skia.Color('#0b1026'), BlendMode.SrcIn));
    shade.setAlphaf(0.8);
  }
  return shade;
}

let fill: SkPaint | null = null;
function rect(c: SkCanvas, x: number, y: number, w: number, h: number, color: string): void {
  if (!fill) {
    fill = Skia.Paint();
    fill.setAntiAlias(false);
  }
  fill.setColor(Skia.Color(color));
  c.drawRect(Skia.XYWHRect(x, y, w, h), fill);
}

export function drawSprite(c: SkCanvas, a: RenderAssets, name: string, x: number, y: number, k: number, shadow = false): void {
  const f = a.frames.get(name);
  if (!f) return;
  c.drawImageRectOptions(a.atlas, f.src, Skia.XYWHRect(x, y, f.w * k, f.h * k), a.sampling.filter, a.sampling.mipmap, shadow ? shadePaint() : a.spritePaint);
}

/** An island: `tiles` blocks of surface at `ground` and an upside-down hill under it */
export function drawIsland(c: SkCanvas, a: RenderAssets, cx: number, ground: number, k: number, tiles: number, top: string, soil: string): void {
  const s = 16 * k;
  for (let row = 0, n = tiles; n > 0; row++, n -= 2) {
    const x0 = cx - (n * s) / 2;
    for (let i = 0; i < n; i++) drawSprite(c, a, row === 0 ? top : soil, x0 + i * s, ground + row * s, k);
  }
}

/** Height of the rock under the surface of an island */
export function islandDepth(tiles: number, k: number): number {
  return Math.ceil(tiles / 2) * 16 * k;
}

/** Scenery side by side on the surface, spread over `width` */
export function drawScenery(c: SkCanvas, a: RenderAssets, cx: number, ground: number, k: number, width: number, names: string[]): void {
  const frames = names.map((n) => a.frames.get(n));
  const total = frames.reduce((sum, f) => sum + (f ? f.w * k : 0), 0);
  const gap = frames.length > 1 ? (width - total) / (frames.length - 1) : 0;
  let x = frames.length > 1 ? cx - width / 2 : cx - total / 2;
  frames.forEach((f, i) => {
    if (!f) return;
    drawSprite(c, a, names[i], x, ground - f.h * k, k);
    x += f.w * k + gap;
  });
}

/** A dotted trail between two islands, bent by `sag`: bright once the first one is done */
export function drawTrail(c: SkCanvas, from: Point, to: Point, sag: number, done: boolean): void {
  const steps = Math.max(2, Math.round(Math.hypot(to.x - from.x, to.y - from.y) / 11));
  for (let i = 1; i < steps; i++) {
    const t = i / steps;
    const x = Math.round(from.x + (to.x - from.x) * t);
    const y = Math.round(from.y + (to.y - from.y) * t + Math.sin(t * Math.PI) * sag);
    rect(c, x - 3, y - 3, 6, 6, 'rgba(2, 6, 23, 0.7)');
    rect(c, x - 2, y - 2, 4, 4, done ? '#fde047' : '#94a3b8');
  }
}

/** Sky in flat bands (as the game's skies) and a row of the world's background */
export function drawSky(c: SkCanvas, a: RenderAssets, w: number, h: number, sky: [string, string], back: string): void {
  const [r0, g0, b0] = rgb(sky[0]);
  const [r1, g1, b1] = rgb(sky[1]);
  const bands = 8;
  for (let i = 0; i < bands; i++) {
    const t = i / (bands - 1);
    const mix = (p: number, q: number): number => Math.round(p + (q - p) * t);
    rect(c, 0, Math.floor((i * h) / bands), w, Math.ceil(h / bands) + 1, `rgb(${mix(r0, r1)}, ${mix(g0, g1)}, ${mix(b0, b1)})`);
  }
  const layer = a.bg.get(back);
  if (!layer) return;
  const k = 1;
  const paint = Skia.Paint();
  paint.setAlphaf(0.45);
  for (let x = 0; x < w; x += layer.w * k) {
    c.drawImageRectOptions(layer.image, Skia.XYWHRect(0, 0, layer.w, layer.h), Skia.XYWHRect(x, h - layer.h * k, layer.w * k, layer.h * k), a.sampling.filter, a.sampling.mipmap, paint);
  }
}

function rgb(hex: string): [number, number, number] {
  const n = parseInt(hex.slice(1), 16);
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
}

/** Where the surface of each island goes: two rows that wind like a road */
export function windingRows(n: number, w: number, h: number, rowGround: number): Point[] {
  const cols = Math.ceil(n / 2);
  const cell = w / cols;
  return Array.from({ length: n }, (_, i) => {
    const row = i < cols ? 0 : 1;
    const col = row === 0 ? i : cols - 1 - (i - cols);
    return { x: cell * (col + 0.5), y: (h / 2) * row + rowGround + (col % 2 ? 5 : 0) };
  });
}

/** One row that goes up and down */
export function wavyRow(n: number, w: number, low: number, high: number): Point[] {
  const cell = w / n;
  return Array.from({ length: n }, (_, i) => ({ x: cell * (i + 0.5), y: i % 2 ? high : low }));
}
