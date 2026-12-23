// ============================================================================
// Shared drawing helpers for the art of BEYOND THE MAP (R-39 to R-41): soft
// round shapes with light from above and a clean outline.
// ============================================================================

import { hex, PixelCanvas, shade, type RGBA } from './pixels';
import { PAL } from './palette';

export const INK = PAL.k;
export const WHITE = hex('#ffffff');
export const DARK = hex('#1f1720');

/** Filled ellipse */
export function oval(pc: PixelCanvas, cx: number, cy: number, rx: number, ry: number, c: RGBA): void {
  for (let y = Math.floor(cy - ry); y <= Math.ceil(cy + ry); y++) {
    for (let x = Math.floor(cx - rx); x <= Math.ceil(cx + rx); x++) {
      if (((x - cx) / (rx + 0.35)) ** 2 + ((y - cy) / (ry + 0.35)) ** 2 <= 1) pc.set(x, y, c);
    }
  }
}

/** Ellipse with a lit side (up and to the left) and a shaded one */
export function ball(pc: PixelCanvas, cx: number, cy: number, rx: number, ry: number, c: RGBA): void {
  oval(pc, cx, cy, rx, ry, shade(c, 0.76));
  oval(pc, cx - rx * 0.08, cy - ry * 0.12, rx * 0.88, ry * 0.86, c);
  oval(pc, cx - rx * 0.36, cy - ry * 0.42, rx * 0.34, ry * 0.28, shade(c, 1.22));
}

/** Thick line */
export function limb(pc: PixelCanvas, x0: number, y0: number, x1: number, y1: number, w: number, c: RGBA): void {
  const n = Math.max(1, Math.ceil(Math.hypot(x1 - x0, y1 - y0) * 1.5));
  for (let i = 0; i <= n; i++) {
    const x = x0 + ((x1 - x0) * i) / n;
    const y = y0 + ((y1 - y0) * i) / n;
    pc.rect(Math.round(x - (w - 1) / 2), Math.round(y - (w - 1) / 2), w, w, c);
  }
}

/** Bright eye with its pupil looking right */
export function eye(pc: PixelCanvas, x: number, y: number): void {
  pc.rect(x, y, 2, 2, WHITE);
  pc.set(x + 1, y + 1, DARK);
  pc.set(x + 1, y, DARK);
}

/** Dizzy eye: a little cross */
export function dizzy(pc: PixelCanvas, x: number, y: number, c: RGBA = DARK): void {
  for (const [dx, dy] of [[0, 0], [2, 0], [1, 1], [0, 2], [2, 2]]) pc.set(x + dx, y + dy, c);
}

export function done(pc: PixelCanvas): PixelCanvas {
  pc.outline(INK);
  return pc;
}
