// ============================================================================
// Art of R-32 Shadow Playhouse, drawn in code (pixel-art): the Shadow Hound,
// the Stage Rat, the Marionette, the Spotlight Moth, the Grand Marionette,
// the prompter's script and the decoration (a velvet curtain, a row of
// footlights, a costume rack and the prompter's box).
// ============================================================================

import { hex, PixelCanvas } from './pixels';
import { PAL } from './palette';
import type { ClockSprite } from './clockArt';

const K = PAL.k;
const WHITE = hex('#ffffff');
const INK = hex('#1e1b2e');
const INK_L = hex('#3b3552');
const INK_E = hex('#a78bfa');
const RAT = hex('#9ca3af');
const RAT_D = hex('#6b7280');
const PINK = hex('#f9a8d4');
const WOOD = hex('#c08457');
const WOOD_L = hex('#e2b07a');
const WOOD_D = hex('#7c4a26');
const RED = hex('#b91c1c');
const RED_L = hex('#ef4444');
const RED_D = hex('#7f1d1d');
const GOLD = hex('#fbbf24');
const GOLD_L = hex('#fde68a');
const GOLD_D = hex('#b45309');
const CREAM = hex('#fef3c7');
const PAPER = hex('#fffbeb');
const PAPER_D = hex('#e7dcc0');
const MOTH = hex('#e9d5ff');
const MOTH_D = hex('#c4b5fd');
const BLUE = hex('#1d4ed8');
const BLUE_L = hex('#60a5fa');
const VELVET = hex('#9f1239');
const VELVET_L = hex('#e11d48');
const VELVET_D = hex('#4c0519');
const BRASS = hex('#d4a017');
const STRING = hex('#e5e7eb');

/**
 * Shadow Hound: a dog made of hand-shadow, with two glowing violet eyes.
 * 0/1 run, 2 leaps. Faces right.
 */
function shadowHound(frame: number): PixelCanvas {
  const pc = new PixelCanvas(16, 12);
  const up = frame === 2 ? -1 : 0;
  // Body and the pointy ears of a hand shadow
  pc.rect(3, 4 + up, 9, 4, INK);
  pc.rect(10, 2 + up, 5, 4, INK);
  pc.set(11, 0 + up, INK);
  pc.set(11, 1 + up, INK);
  pc.set(13, 1 + up, INK);
  pc.rect(14, 4 + up, 2, 1, INK);
  pc.set(12, 3 + up, INK_E);
  pc.set(13, 3 + up, WHITE);
  // Tail up
  pc.line(0, 2 + up, 3, 5 + up, INK);
  // Legs
  if (frame === 0) {
    pc.rect(4, 8, 1, 3, INK);
    pc.rect(10, 8, 1, 3, INK);
  } else if (frame === 1) {
    pc.rect(5, 8, 1, 3, INK);
    pc.rect(9, 8, 1, 3, INK);
  } else {
    pc.line(3, 7, 1, 9, INK);
    pc.line(11, 7, 14, 8, INK);
  }
  // A soft violet rim, as if lit from behind
  pc.rect(4, 4 + up, 7, 1, INK_L);
  pc.outline(hex('#0b0914'));
  return pc;
}

/** Stage Rat: a grey rat with a pink tail and a crumpled ticket. 0/1 scurry. */
function stageRat(frame: number): PixelCanvas {
  const pc = new PixelCanvas(13, 9);
  pc.rect(3, 3, 7, 4, RAT);
  pc.rect(4, 3, 5, 1, hex('#d1d5db'));
  pc.rect(9, 4, 3, 2, RAT);
  pc.set(12, 5, PINK);
  pc.set(10, 4, K);
  pc.set(8, 2, PINK);
  pc.set(9, 2, RAT_D);
  pc.line(0, frame === 0 ? 3 : 5, 3, 5, PINK);
  pc.rect(4, 7, 1, 1, RAT_D);
  pc.rect(8, 7, 1, 1, RAT_D);
  if (frame === 1) {
    pc.set(5, 7, RAT_D);
    pc.set(9, 7, RAT_D);
  }
  pc.outline(K);
  return pc;
}

/**
 * Marionette: a little wooden puppet in a red coat (its string is drawn by
 * the renderer). 0/1 dangle (arms up and down), 2 clatters on the boards.
 */
function marionette(frame: number): PixelCanvas {
  const pc = new PixelCanvas(12, 16);
  if (frame === 2) {
    // A heap of limbs on the floor
    pc.rect(2, 11, 8, 3, RED);
    pc.rect(4, 8, 4, 3, WOOD_L);
    pc.set(5, 9, K);
    pc.set(7, 9, K);
    pc.line(0, 14, 3, 12, WOOD);
    pc.line(8, 12, 11, 14, WOOD);
    pc.rect(2, 14, 8, 1, WOOD_D);
    pc.outline(K);
    return pc;
  }
  // Head with painted cheeks, coat, arms and legs on pegs
  pc.rect(4, 0, 4, 4, WOOD_L);
  pc.set(5, 1, K);
  pc.set(7, 1, K);
  pc.set(4, 3, PINK);
  pc.set(7, 3, PINK);
  pc.rect(3, 4, 6, 6, RED);
  pc.rect(5, 4, 2, 6, RED_L);
  pc.set(6, 6, GOLD);
  pc.set(6, 8, GOLD);
  const up = frame === 0;
  pc.line(2, up ? 2 : 5, 2, up ? 5 : 9, WOOD);
  pc.line(9, up ? 5 : 2, 9, up ? 9 : 5, WOOD);
  pc.rect(4, 10, 1, 5, WOOD);
  pc.rect(7, 10, 1, 5, WOOD);
  pc.rect(3, 15, 2, 1, WOOD_D);
  pc.rect(7, 15, 2, 1, WOOD_D);
  pc.outline(K);
  return pc;
}

/** Spotlight Moth: a pale moth with dusty wings. 0/1 flap. */
function spotlightMoth(frame: number): PixelCanvas {
  const pc = new PixelCanvas(13, 11);
  const up = frame === 0;
  if (up) {
    pc.rect(1, 0, 5, 4, MOTH);
    pc.rect(7, 0, 5, 4, MOTH);
    pc.set(3, 1, MOTH_D);
    pc.set(9, 1, MOTH_D);
  } else {
    pc.rect(0, 4, 5, 4, MOTH);
    pc.rect(8, 4, 5, 4, MOTH);
    pc.set(2, 5, MOTH_D);
    pc.set(10, 5, MOTH_D);
  }
  pc.rect(5, 3, 3, 6, hex('#a78bfa'));
  pc.rect(6, 2, 1, 1, CREAM);
  pc.set(4, 1, CREAM);
  pc.set(8, 1, CREAM);
  pc.rect(6, 9, 1, 2, hex('#7c3aed'));
  pc.outline(K);
  return pc;
}

/**
 * The Grand Marionette: a huge harlequin puppet in red and gold with a
 * painted porcelain face; its strings are drawn by the renderer. 0/1 dance,
 * 2 hoisted with its arms up (before it stamps), 3 slumped with its strings
 * slack, 4 hurt. Faces right.
 */
function grandMarionette(frame: number): PixelCanvas {
  const pc = new PixelCanvas(34, 44);
  const cx = 17;
  if (frame === 3) {
    // Slumped on the boards: head lolling, limbs in a heap
    pc.rect(cx - 9, 30, 18, 10, RED);
    for (let y = 30; y < 40; y += 3) pc.rect(cx - 9, y, 18, 1, GOLD_D);
    pc.rect(cx - 5, 24, 10, 8, CREAM);
    pc.set(cx - 2, 27, K);
    pc.set(cx + 2, 27, K);
    pc.line(cx - 2, 30, cx + 2, 30, RED_D);
    pc.rect(cx - 6, 21, 12, 3, BLUE);
    pc.line(2, 42, 9, 36, WOOD);
    pc.line(25, 36, 32, 42, WOOD);
    pc.rect(cx - 12, 40, 24, 3, WOOD_D);
    pc.line(cx - 8, 22, cx - 14, 30, GOLD);
    pc.outline(K);
    return pc;
  }
  const hurt = frame === 4;
  const lift = frame === 2 ? -2 : frame === 1 ? -1 : 0;
  // Jester hat with bells
  pc.rect(cx - 7, 2 + lift, 14, 4, BLUE);
  pc.line(cx - 7, 2 + lift, cx - 12, 0 + lift, BLUE_L);
  pc.line(cx + 6, 2 + lift, cx + 11, 0 + lift, BLUE_L);
  pc.disc(cx - 12, 1 + lift, 1, GOLD);
  pc.disc(cx + 11, 1 + lift, 1, GOLD);
  // Porcelain face, painted eyes and a red smile
  pc.rect(cx - 5, 6 + lift, 10, 9, hurt ? hex('#fecaca') : CREAM);
  pc.rect(cx - 3, 9 + lift, 2, 2, K);
  pc.rect(cx + 2, 9 + lift, 2, 2, K);
  pc.set(cx - 3, 12 + lift, PINK);
  pc.set(cx + 3, 12 + lift, PINK);
  pc.line(cx - 2, 13 + lift, cx + 2, 13 + lift, RED);
  pc.set(cx + 4, 8 + lift, hex('#60a5fa'));
  // Ruff collar
  for (let x = cx - 8; x <= cx + 8; x++) pc.set(x, 15 + lift, (x & 1) === 0 ? WHITE : hex('#e5e7eb'));
  // Diamond-patterned coat
  for (let y = 16; y < 30; y++) {
    for (let x = cx - 7; x <= cx + 7; x++) {
      const d = (Math.abs(x - cx) + y) % 6 < 3;
      pc.set(x, y + lift, d ? RED : GOLD);
    }
  }
  pc.rect(cx - 1, 17 + lift, 2, 12, RED_D);
  // Arms on pegs: down while dancing, raised when hoisted
  const armsUp = frame === 2;
  const swing = frame === 1 ? 2 : 0;
  pc.line(cx - 8, 17 + lift, armsUp ? cx - 14 : cx - 13, armsUp ? 6 + lift : 26 - swing, WOOD);
  pc.line(cx + 8, 17 + lift, armsUp ? cx + 14 : cx + 13, armsUp ? 6 + lift : 24 + swing, WOOD);
  pc.disc(armsUp ? cx - 14 : cx - 13, armsUp ? 5 + lift : 27 - swing, 1, WHITE);
  pc.disc(armsUp ? cx + 14 : cx + 13, armsUp ? 5 + lift : 25 + swing, 1, WHITE);
  // Puffy breeches and wooden legs with pointed shoes
  pc.rect(cx - 7, 30 + lift, 14, 4, BLUE);
  pc.rect(cx - 5, 34 + lift, 2, 7 - (frame === 1 ? 2 : 0), WOOD);
  pc.rect(cx + 3, 34 + lift, 2, 7 - (frame === 0 ? 2 : 0), WOOD);
  pc.rect(cx - 7, 41 + lift - (frame === 1 ? 2 : 0), 5, 2, RED_D);
  pc.rect(cx + 3, 41 + lift - (frame === 0 ? 2 : 0), 5, 2, RED_D);
  pc.outline(K);
  return pc;
}

/** The prompter's script: a stack of pages bound with a red ribbon */
function script(): PixelCanvas {
  const pc = new PixelCanvas(11, 12);
  pc.rect(1, 1, 9, 10, PAPER);
  pc.rect(2, 2, 8, 10, PAPER_D);
  pc.rect(1, 1, 8, 10, PAPER);
  for (let y = 3; y < 10; y += 2) pc.rect(2, y, 5, 1, hex('#94a3b8'));
  pc.rect(1, 5, 8, 1, RED_L);
  pc.set(9, 5, RED);
  pc.set(9, 6, RED);
  pc.outline(K);
  return pc;
}

/** A velvet curtain tied back with a gold rope */
function curtain(): PixelCanvas {
  const pc = new PixelCanvas(18, 44);
  pc.rect(0, 0, 18, 3, GOLD_D);
  pc.rect(0, 0, 18, 1, GOLD);
  for (let y = 3; y < 44; y++) {
    const pinch = y > 22 && y < 28 ? 6 : 0;
    const w = 18 - pinch - Math.max(0, Math.floor((y - 28) / 6));
    for (let x = 0; x < w; x++) {
      const fold = (x + Math.floor(y / 14)) % 4;
      pc.set(x, y, fold === 0 ? VELVET_L : fold === 3 ? VELVET_D : VELVET);
    }
  }
  pc.rect(10, 24, 4, 3, GOLD);
  pc.line(13, 26, 15, 32, GOLD);
  pc.disc(15, 33, 1, GOLD_L);
  pc.outline(K);
  return pc;
}

/** A row of footlights: brass hoods with warm bulbs */
function footlights(): PixelCanvas {
  const pc = new PixelCanvas(30, 8);
  pc.rect(0, 5, 30, 3, WOOD_D);
  pc.rect(0, 5, 30, 1, WOOD);
  for (let k = 0; k < 4; k++) {
    const x = 2 + k * 7;
    pc.rect(x, 2, 5, 3, BRASS);
    pc.rect(x + 1, 1, 3, 1, GOLD_L);
    pc.set(x + 2, 0, WHITE);
  }
  pc.outline(K);
  return pc;
}

/** A costume rack: a brass rail with a gown, a cape and a hat */
function costumeRack(): PixelCanvas {
  const pc = new PixelCanvas(20, 24);
  pc.rect(1, 2, 18, 1, BRASS);
  pc.rect(1, 2, 1, 21, BRASS);
  pc.rect(18, 2, 1, 21, BRASS);
  pc.rect(0, 22, 4, 2, WOOD_D);
  pc.rect(16, 22, 4, 2, WOOD_D);
  // A gown
  pc.rect(4, 3, 5, 3, hex('#7c3aed'));
  for (let y = 6; y < 18; y++) pc.rect(4 - Math.floor((y - 6) / 4), y, 5 + Math.floor((y - 6) / 2), 1, y % 3 === 0 ? hex('#a78bfa') : hex('#7c3aed'));
  // A cape
  pc.rect(11, 3, 5, 14, VELVET);
  pc.rect(11, 3, 5, 1, GOLD);
  pc.rect(12, 4, 1, 12, VELVET_L);
  // A feathered hat on top
  pc.rect(9, 0, 5, 2, INK_L);
  pc.set(14, 0, GOLD);
  pc.outline(K);
  return pc;
}

/** The prompter's box: a little shell-shaped hood at the edge of the stage */
function promptBox(): PixelCanvas {
  const pc = new PixelCanvas(18, 12);
  for (let y = 0; y < 8; y++) {
    const half = Math.floor(Math.sqrt(Math.max(0, 64 - (8 - y) * (8 - y))) * 1.1);
    pc.rect(9 - half, y, half * 2, 1, y % 2 === 0 ? GOLD : GOLD_D);
  }
  pc.rect(3, 8, 12, 4, WOOD_D);
  pc.rect(6, 6, 6, 4, hex('#111827'));
  pc.set(8, 8, CREAM);
  pc.set(10, 8, CREAM);
  pc.outline(K);
  return pc;
}

export function buildTheaterArt(): ClockSprite[] {
  const out: ClockSprite[] = [];
  for (let f = 0; f < 3; f++) out.push({ name: `e_shadow_hound${f}`, pc: shadowHound(f), mirror: true });
  for (let f = 0; f < 2; f++) out.push({ name: `e_stage_rat${f}`, pc: stageRat(f), mirror: true });
  for (let f = 0; f < 3; f++) out.push({ name: `e_marionette${f}`, pc: marionette(f), mirror: true });
  for (let f = 0; f < 2; f++) out.push({ name: `e_spotlight_moth${f}`, pc: spotlightMoth(f), mirror: true });
  for (let f = 0; f < 5; f++) out.push({ name: `b_grand_marionette${f}`, pc: grandMarionette(f), mirror: true });
  out.push({ name: 'o_quest_script', pc: script(), mirror: false });
  out.push({ name: 'd_curtain', pc: curtain(), mirror: false });
  out.push({ name: 'd_footlights', pc: footlights(), mirror: false });
  out.push({ name: 'd_costume_rack', pc: costumeRack(), mirror: false });
  out.push({ name: 'd_prompt_box', pc: promptBox(), mirror: false });
  return out;
}
