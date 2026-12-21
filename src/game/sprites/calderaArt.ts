// ============================================================================
// Art of R-36 Coral Caldera, drawn in code (pixel-art): Puffer Orb, Reef
// Shrimp, Vent Crab, Anemone Jelly, the Steam Nautilus, the Pearl Compass
// quest item, and decoration (Sea Fan, Anchor Post, Coral Arch).
// ============================================================================

import { hex, PixelCanvas } from './pixels';
import { PAL } from './palette';
import type { ClockSprite } from './clockArt';

const K = PAL.k;
const WHITE = hex('#ffffff');
const TEAL = hex('#06b6d4');
const TEAL_L = hex('#67e8f9');
const TEAL_D = hex('#0e7490');
const CORAL = hex('#fb7185');
const CORAL_L = hex('#fda4af');
const CORAL_D = hex('#be123c');
const SHELL = hex('#fef3c7');
const SHELL_D = hex('#d6c295');
const ORANGE = hex('#f97316');
const MAGENTA = hex('#e879f9');
const SLATE = hex('#475569');
const SLATE_L = hex('#94a3b8');
const BLACK = hex('#1c1917');

/** Puffer Orb: 0 calm round reef fish, 1 puffed spiky */
function pufferOrb(frame: number): PixelCanvas {
  const pc = new PixelCanvas(16, 16);
  const r = frame === 1 ? 5 : 4;
  pc.disc(8, 8, r, frame === 1 ? CORAL : TEAL_L);
  pc.disc(8, 9, r - 1, SHELL);
  pc.set(10, 7, BLACK);
  pc.set(11, 7, WHITE);
  if (frame === 1) {
    for (const [sx, sy] of [[8, 1], [8, 14], [1, 8], [14, 8], [3, 3], [13, 3], [3, 13], [13, 13]]) {
      pc.set(sx, sy, CORAL_D);
    }
  }
  pc.outline(K);
  return pc;
}

/** Reef Shrimp: snappy coral shrimp */
function reefShrimp(frame: number): PixelCanvas {
  const pc = new PixelCanvas(14, 10);
  const hop = frame === 1 ? -1 : 0;
  pc.rect(2, 4 + hop, 9, 4, CORAL);
  pc.rect(3, 4 + hop, 7, 1, CORAL_L);
  pc.rect(1, 5 + hop, 2, 3, CORAL_D);
  pc.set(10, 5 + hop, BLACK);
  pc.line(11, 4 + hop, 13, 2 + hop, CORAL_L);
  pc.set(4, 8, CORAL_D);
  pc.set(8, 8, CORAL_D);
  pc.outline(K);
  return pc;
}

/** Vent Crab: geothermal dark-shell crab with glowing orange claws */
function ventCrab(frame: number): PixelCanvas {
  const pc = new PixelCanvas(16, 12);
  const step = frame === 1 ? 1 : 0;
  pc.rect(3, 4, 10, 6, SLATE);
  pc.rect(4, 4, 8, 2, ORANGE);
  pc.set(6, 6, WHITE);
  pc.set(10, 6, WHITE);
  pc.rect(1, 2 + step, 3, 4, ORANGE);
  pc.rect(12, 2 + (1 - step), 3, 4, ORANGE);
  pc.set(4 + step, 10, SLATE_L);
  pc.set(11 - step, 10, SLATE_L);
  pc.outline(K);
  return pc;
}

/** Anemone Jelly: pulsing magenta bell with trailing ribbons */
function anemoneJelly(frame: number): PixelCanvas {
  const pc = new PixelCanvas(13, 15);
  pc.disc(6, 5, 4, MAGENTA);
  pc.rect(3, 4, 7, 2, WHITE);
  for (const tx of [3, 6, 9]) {
    const wave = (tx + frame) % 2 === 0 ? 1 : -1;
    pc.line(tx, 9, tx + wave, 13, CORAL_L);
  }
  pc.outline(K);
  return pc;
}

/** Steam Nautilus: coiled crimson-and-ivory boss. 0/1 glide, 2 steam, 3 flipped upside-down, 4 hurt */
function steamNautilus(frame: number): PixelCanvas {
  const pc = new PixelCanvas(36, 26);
  const hurt = frame === 4;
  const flipped = frame === 3;
  const sh = hurt ? hex('#fca5a5') : SHELL;
  const stripe = hurt ? CORAL_D : CORAL;
  if (flipped) {
    // Upside-down shell resting on reef floor, soft belly exposed on top!
    pc.disc(18, 16, 9, sh);
    pc.disc(18, 17, 5, stripe);
    pc.disc(18, 17, 2, SHELL_D);
    pc.rect(11, 6, 14, 6, TEAL_L);
    pc.set(15, 8, BLACK);
    pc.set(21, 8, BLACK);
    for (let x = 12; x < 24; x += 3) pc.rect(x, 4, 2, 3, CORAL_L);
    pc.outline(K);
    return pc;
  }
  // Spiral shell
  pc.disc(15, 13, 10, sh);
  pc.disc(15, 13, 7, stripe);
  pc.disc(15, 13, 4, sh);
  pc.disc(15, 13, 2, CORAL_D);
  // Head & tentacles on the right
  pc.rect(23, 11, 8, 9, TEAL);
  pc.rect(25, 12, 4, 3, WHITE);
  pc.set(27, 13, BLACK);
  const wag = frame === 1 ? 1 : 0;
  for (let k = 0; k < 4; k++) {
    pc.line(30, 12 + k * 2, 34, 11 + k * 2 + (k % 2 === 0 ? wag : -wag), CORAL_L);
  }
  if (frame === 2) {
    pc.disc(15, 2, 2, WHITE);
    pc.disc(19, 3, 2, TEAL_L);
  }
  pc.outline(K);
  return pc;
}

/** Quest item: The Pearl Compass */
function pearlCompass(): PixelCanvas {
  const pc = new PixelCanvas(11, 11);
  pc.disc(5, 5, 4, TEAL);
  pc.disc(5, 5, 3, SHELL);
  pc.line(5, 3, 5, 7, CORAL_D);
  pc.set(5, 3, CORAL);
  pc.set(3, 3, WHITE);
  pc.outline(K);
  return pc;
}

/** Sea Fan decor */
function seaFan(): PixelCanvas {
  const pc = new PixelCanvas(22, 26);
  pc.rect(10, 18, 2, 8, CORAL_D);
  for (const [x1, y1] of [[3, 6], [7, 3], [11, 2], [15, 3], [19, 6]]) {
    pc.line(11, 18, x1, y1, CORAL);
    pc.set(x1, y1, CORAL_L);
  }
  pc.line(5, 11, 17, 11, CORAL_L);
  pc.line(7, 7, 15, 7, CORAL_L);
  pc.outline(K);
  return pc;
}

/** Anchor Post decor */
function anchorPost(): PixelCanvas {
  const pc = new PixelCanvas(18, 24);
  pc.rect(8, 3, 2, 18, SLATE);
  pc.rect(4, 6, 10, 2, SLATE_L);
  pc.line(3, 17, 9, 21, SLATE);
  pc.line(15, 17, 9, 21, SLATE);
  pc.disc(9, 3, 2, ORANGE);
  pc.outline(K);
  return pc;
}

/** Coral Arch decor */
function coralArch(): PixelCanvas {
  const pc = new PixelCanvas(34, 30);
  pc.rect(3, 10, 5, 20, CORAL_D);
  pc.rect(26, 10, 5, 20, CORAL_D);
  for (let x = 4; x <= 29; x++) {
    const dy = Math.round(Math.sin(((x - 4) / 25) * Math.PI) * 8);
    pc.rect(x, 11 - dy, 1, 5, x % 3 === 0 ? CORAL_L : CORAL);
  }
  pc.outline(K);
  return pc;
}

export function buildCalderaArt(): ClockSprite[] {
  const out: ClockSprite[] = [];
  for (let f = 0; f < 2; f++) out.push({ name: `e_puffer_orb${f}`, pc: pufferOrb(f), mirror: true });
  for (let f = 0; f < 2; f++) out.push({ name: `e_reef_shrimp${f}`, pc: reefShrimp(f), mirror: true });
  for (let f = 0; f < 2; f++) out.push({ name: `e_vent_crab${f}`, pc: ventCrab(f), mirror: true });
  for (let f = 0; f < 2; f++) out.push({ name: `e_anemone_jelly${f}`, pc: anemoneJelly(f), mirror: true });
  for (let f = 0; f < 5; f++) out.push({ name: `b_steam_nautilus${f}`, pc: steamNautilus(f), mirror: true });
  out.push({ name: 'o_quest_compass', pc: pearlCompass(), mirror: false });
  out.push({ name: 'd_sea_fan', pc: seaFan(), mirror: false });
  out.push({ name: 'd_anchor_post', pc: anchorPost(), mirror: false });
  out.push({ name: 'd_coral_arch', pc: coralArch(), mirror: false });
  return out;
}
