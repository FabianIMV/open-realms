// ============================================================================
// Partículas y textos flotantes del lado cliente (puramente visuales).
// Rust emite eventos de efecto; aquí se animan sin cruzar el puente cada frame.
// ============================================================================

import { FX_COLORS, FX_KIND, type RealmView } from './types';

const MAX_PARTICLES = 340;
/** With the Block Magnet on: each one is a call to Skia on every frame */
const MAX_SMASH_PARTICLES = 150;
let seed = 0x2f6b1d;
function rnd(): number {
  seed = (seed * 1664525 + 1013904223) >>> 0;
  return seed / 4294967296;
}

export function spawnFx(w: RealmView, kind: number, x: number, y: number, colorIdx: number, n: number): void {
  const color = FX_COLORS[colorIdx] ?? '#ffffff';
  const room = Math.max(0, (w.smash ? MAX_SMASH_PARTICLES : MAX_PARTICLES) - w.particles.length);
  const count = Math.min(n, room);
  if (kind === FX_KIND.RING) {
    if (room > 0) {
      w.particles.push({ x, y, vx: 0, vy: 0, life: 22, maxLife: 22, color, size: 4 + n * 0.6, gravity: 0, shape: 2 });
    }
    return;
  }
  for (let i = 0; i < count; i++) {
    const a = (i / Math.max(1, count)) * Math.PI * 2 + rnd() * 0.6;
    switch (kind) {
      case FX_KIND.SPARKLE: {
        const s = 0.6 + rnd() * 1.6;
        w.particles.push({
          x: x + (rnd() - 0.5) * 18,
          y: y + (rnd() - 0.5) * 18,
          vx: Math.cos(a) * s,
          vy: Math.sin(a) * s - 0.8,
          life: 28 + Math.floor(rnd() * 20),
          maxLife: 48,
          color,
          size: 2 + Math.floor(rnd() * 2),
          gravity: -0.01,
          shape: 1,
        });
        break;
      }
      case FX_KIND.DUST: {
        const dir = i % 2 === 0 ? 1 : -1;
        w.particles.push({
          x: x + (rnd() - 0.5) * 10,
          y: y - 2,
          vx: dir * (0.6 + rnd() * 1.4),
          vy: -0.3 - rnd() * 0.8,
          life: 16 + Math.floor(rnd() * 10),
          maxLife: 26,
          color,
          size: 2 + Math.floor(rnd() * 3),
          gravity: -0.02,
          shape: 0,
        });
        break;
      }
      case FX_KIND.SPLASH: {
        w.particles.push({
          x: x + (rnd() - 0.5) * 16,
          y,
          vx: (rnd() - 0.5) * 3,
          vy: -2.5 - rnd() * 3.5,
          life: 26,
          maxLife: 26,
          color,
          size: 2 + Math.floor(rnd() * 2),
          gravity: 0.25,
          shape: 0,
        });
        break;
      }
      case FX_KIND.DEBRIS: {
        w.particles.push({
          x: x + (rnd() - 0.5) * 12,
          y: y + (rnd() - 0.5) * 12,
          vx: (rnd() - 0.5) * 4.5,
          vy: -2 - rnd() * 3,
          life: 30,
          maxLife: 30,
          color,
          size: 3 + Math.floor(rnd() * 2),
          gravity: 0.32,
          shape: 0,
        });
        break;
      }
      default: {
        const s = 1.5 + rnd() * 3;
        w.particles.push({
          x,
          y,
          vx: Math.cos(a) * s,
          vy: Math.sin(a) * s - 1,
          life: 22 + Math.floor(rnd() * 14),
          maxLife: 36,
          color,
          size: 2 + Math.floor(rnd() * 2),
          gravity: 0.14,
          shape: 0,
        });
      }
    }
  }
}

export function spawnText(w: RealmView, x: number, y: number, colorIdx: number, text: string): void {
  w.floatTexts.push({ x, y, text, color: FX_COLORS[colorIdx] ?? '#ffffff', life: 64 });
  if (w.floatTexts.length > 14) w.floatTexts.shift();
}

export function stepFx(w: RealmView): void {
  const ps = w.particles;
  let j = 0;
  for (let i = 0; i < ps.length; i++) {
    const p = ps[i];
    p.vy += p.gravity;
    p.x += p.vx;
    p.y += p.vy;
    p.vx *= 0.97;
    p.life -= 1;
    if (p.life > 0) ps[j++] = p;
  }
  ps.length = j;
  const ts = w.floatTexts;
  j = 0;
  for (let i = 0; i < ts.length; i++) {
    const t = ts[i];
    t.y -= t.life > 40 ? 0.9 : 0.3;
    t.life -= 1;
    if (t.life > 0) ts[j++] = t;
  }
  ts.length = j;
}
