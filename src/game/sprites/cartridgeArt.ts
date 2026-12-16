// ============================================================================
// Art of R-27 Corrupted Cartridge, drawn in code (pixel-art): the Pixel Mite,
// the Lag Ghost, the Checker Slime (whole and split), the Scanline Bat (lit
// and dark), the Fragmented Sprite and its shards, Little Patch's memory
// card and the decoration (garbled signs, floating tile fragments, a debug
// terminal, colour bars and a giant cursor).
// ============================================================================

import { hex, PixelCanvas, type RGBA } from './pixels';
import { PAL } from './palette';
import type { ClockSprite } from './clockArt';

const K = PAL.k;
const WHITE = hex('#ffffff');
const BLACK = hex('#0b0814');
const MAGENTA = hex('#e040fb');
const MAGENTA_D = hex('#a21caf');
const PINK = hex('#f5b8ff');
const CYAN = hex('#22d3ee');
const CYAN_L = hex('#a5f3fc');
const CYAN_D = hex('#0e7490');
const RED = hex('#ef4444');
const GREEN = hex('#4ade80');
const GREEN_D = hex('#15803d');
const BLUE = hex('#3b82f6');
const YELLOW = hex('#facc15');
const VIOLET = hex('#8b5cf6');
const VIOLET_D = hex('#4c1d95');
const GREY = hex('#94a3b8');
const GREY_D = hex('#475569');
const GREY_DD = hex('#1e293b');
const SKIN = hex('#fcd9b6');
const SKIN_D = hex('#d9a77a');

/**
 * Pixel Mite: a single loose pixel (a little square) on four twitchy legs.
 * 0/1 scuttle, 2 mid-hop (legs tucked). Faces right.
 */
function pixelMite(frame: number): PixelCanvas {
  const pc = new PixelCanvas(9, 8);
  const y0 = frame === 2 ? 0 : 1;
  // The pixel: a square with a bright corner, flickering between two colours
  pc.rect(1, y0, 7, 5, frame === 1 ? MAGENTA : CYAN);
  pc.rect(1, y0, 7, 1, frame === 1 ? PINK : CYAN_L);
  pc.rect(1, y0 + 4, 7, 1, frame === 1 ? MAGENTA_D : CYAN_D);
  // One eye, looking forward
  pc.set(6, y0 + 2, BLACK);
  pc.set(5, y0 + 2, WHITE);
  // Legs
  if (frame === 2) {
    pc.set(2, y0 + 5, BLACK);
    pc.set(6, y0 + 5, BLACK);
  } else {
    const a = frame === 0 ? 0 : 1;
    pc.set(1 + a, 6, BLACK);
    pc.set(3 - a, 7, BLACK);
    pc.set(5 + a, 6, BLACK);
    pc.set(7 - a, 7, BLACK);
  }
  pc.outline(K);
  return pc;
}

/**
 * Lag Ghost: a pale, see-through copy of a little figure with its colours
 * split (a red copy to one side, a cyan one to the other). 0 drifting,
 * 1 just snapped back (the copies split wide apart). Faces right.
 */
function lagGhost(frame: number): PixelCanvas {
  const pc = new PixelCanvas(15, 14);
  const split = frame === 1 ? 2 : 1;
  const body = (dx: number, c: RGBA) => {
    pc.rect(3 + dx, 1, 7, 2, c);
    pc.rect(2 + dx, 3, 9, 7, c);
    // A ragged hem
    for (let x = 0; x < 9; x++) if (x % 3 !== 1) pc.set(2 + dx + x, 10, c);
    for (let x = 0; x < 9; x++) if (x % 3 === 0) pc.set(2 + dx + x, 11, c);
  };
  body(-split + 1, hex('#ef4444', 110));
  body(split + 1, hex('#22d3ee', 110));
  body(1, hex('#e2e8f0', 200));
  // Two hollow eyes, and a mouth caught mid-word
  pc.rect(6, 4, 2, 2, GREY_DD);
  pc.rect(9, 4, 2, 2, GREY_DD);
  pc.rect(8, 7, 2, 1, GREY_D);
  // Scanlines through it
  for (let y = 2; y < 12; y += 3) for (let x = 0; x < 15; x++) if (pc.alpha(x, y) > 0) pc.set(x, y, hex('#ffffff', 90));
  return pc;
}

/**
 * Checker Slime: a wobbly blob of missing texture (magenta and black
 * checks). 0/1 whole (squash and stretch), 2/3 one of the two small blobs
 * it splits into. Faces right.
 */
function checkerSlime(frame: number): PixelCanvas {
  const small = frame >= 2;
  const squash = frame % 2 === 1;
  const W = small ? 11 : 16;
  const H = small ? 9 : 13;
  const pc = new PixelCanvas(W, H);
  const cx = (W - 1) / 2;
  const rx = (W - 1) / 2 + (squash ? 0 : -0.6);
  const ry = H - 1 - (squash ? 1 : 0);
  const cell = small ? 2 : 3;
  for (let y = 0; y < H; y++) {
    for (let x = 0; x < W; x++) {
      // A dome: a half ellipse standing on the bottom row
      const dx = (x - cx) / rx;
      const dy = (H - 1 - y) / ry;
      if (dx * dx + dy * dy > 1) continue;
      const check = (Math.floor(x / cell) + Math.floor(y / cell)) % 2 === 0;
      pc.set(x, y, check ? MAGENTA : BLACK);
    }
  }
  // A shine, and two eyes peeking through the checks
  const top = squash ? 2 : 1;
  pc.set(Math.floor(cx) - 2, top + 1, WHITE);
  const ey = small ? 4 : 6;
  const ex = small ? 6 : 9;
  pc.rect(ex, ey, 2, 2, WHITE);
  pc.rect(ex - (small ? 3 : 4), ey, 2, 2, WHITE);
  pc.set(ex + 1, ey + 1, BLACK);
  pc.set(ex - (small ? 3 : 4) + 1, ey + 1, BLACK);
  pc.outline(K);
  return pc;
}

/**
 * Scanline Bat: a bat made of one bright horizontal line of pixels. 0/1
 * lit and flapping, 2 its line switched off (only a dim outline). Faces right.
 */
function scanlineBat(frame: number): PixelCanvas {
  const pc = new PixelCanvas(17, 9);
  const dark = frame === 2;
  const body = dark ? hex('#334155') : hex('#e2e8f0');
  const wing = dark ? hex('#1e293b') : CYAN;
  const wingL = dark ? hex('#1e293b') : CYAN_L;
  // Body
  pc.rect(6, 3, 5, 4, body);
  pc.set(7, 2, body);
  pc.set(9, 2, body);
  // Wings: up or down
  const up = frame === 0;
  for (let i = 0; i < 6; i++) {
    const y = up ? 3 - Math.floor(i / 2) : 4 + Math.floor(i / 2);
    pc.set(5 - i, y, wing);
    pc.set(11 + i, y, wing);
    pc.set(5 - i, up ? y + 1 : y - 1, wingL);
    pc.set(11 + i, up ? y + 1 : y - 1, wingL);
  }
  // Eyes
  pc.set(9, 4, dark ? hex('#475569') : RED);
  pc.set(7, 4, dark ? hex('#475569') : RED);
  // The scanline it rides: a bright row straight through it
  if (!dark) for (let x = 0; x < 17; x++) if (pc.alpha(x, 5) > 0) pc.set(x, 5, WHITE);
  pc.outline(dark ? hex('#0f172a') : K);
  return pc;
}

/**
 * The Fragmented Sprite: a big character sprite that didn't load properly.
 * Its rows are sliced and shifted sideways, chunks of it are missing
 * texture, and three holes show where its shards broke off. 0/1 idle (the
 * slices slip), 2 chasing you (red eyes, slices wide apart), 3 hurt
 * (inverted colours). Faces right.
 */
function fragmentedSprite(frame: number): PixelCanvas {
  const base = new PixelCanvas(26, 28);
  const HAIR = hex('#7c3aed');
  const HAIR_L = hex('#a78bfa');
  const SUIT = hex('#2563eb');
  const SUIT_D = hex('#1e3a8a');
  // Hair and head
  base.rect(7, 0, 12, 4, HAIR);
  base.rect(8, 0, 8, 1, HAIR_L);
  base.rect(6, 3, 14, 9, SKIN);
  base.rect(6, 3, 14, 2, HAIR);
  base.rect(6, 11, 14, 1, SKIN_D);
  // Eyes and a crooked grin
  const eye = frame === 2 ? RED : BLACK;
  base.rect(10, 6, 2, 3, eye);
  base.rect(15, 6, 2, 3, eye);
  base.set(10, 6, WHITE);
  base.set(15, 6, WHITE);
  base.rect(11, 10, 6, 1, hex('#7f1d1d'));
  base.set(17, 9, hex('#7f1d1d'));
  // Body, arms and legs
  base.rect(7, 12, 12, 8, SUIT);
  base.rect(7, 12, 12, 1, BLUE);
  base.rect(12, 12, 2, 8, YELLOW);
  base.rect(3, 13, 4, 6, SUIT_D);
  base.rect(19, 13, 4, 6, SUIT_D);
  base.rect(3, 19, 3, 2, SKIN);
  base.rect(20, 19, 3, 2, SKIN);
  base.rect(8, 20, 4, 6, SUIT_D);
  base.rect(14, 20, 4, 6, SUIT_D);
  base.rect(7, 26, 5, 2, GREY_DD);
  base.rect(14, 26, 5, 2, GREY_DD);
  // Missing-texture patches
  for (let y = 15; y < 19; y++) for (let x = 15; x < 19; x++) base.set(x, y, (x >> 1) ^ (y >> 1) ? BLACK : MAGENTA);
  for (let y = 1; y < 4; y++) for (let x = 16; x < 19; x++) base.set(x, y, (x + y) % 2 ? BLACK : MAGENTA);
  // The three holes where its shards broke off
  for (const [hx, hy] of [[4, 15], [10, 22], [20, 14]]) {
    base.rect(hx, hy, 2, 2, BLACK);
    base.set(hx, hy, CYAN_D);
  }
  // Slice and shift the rows: a picture that slipped out of line
  const pc = new PixelCanvas(32, 28);
  const shifts = frame === 2 ? [3, -2, 4, -3, 2, -1, 3] : frame === 1 ? [1, 0, -2, 1, 0, 2, -1] : [0, 2, 0, -1, 1, 0, 1];
  for (let y = 0; y < 28; y++) {
    const dx = shifts[Math.floor(y / 4)] + 3;
    for (let x = 0; x < 26; x++) {
      const c = base.get(x, y);
      if (c[3] === 0) continue;
      pc.set(x + dx, y, frame === 3 ? [255 - c[0], 255 - c[1], 255 - c[2], 255] : c);
    }
  }
  // Stray pixels flying off
  const strays: Array<[number, number]> = frame === 2 ? [[0, 5], [31, 10], [1, 20], [30, 24]] : [[0, 9], [31, 18]];
  for (const [x, y] of strays) pc.set(x, y, frame === 3 ? WHITE : MAGENTA);
  pc.outline(K);
  return pc;
}

/** A shard of the Fragmented Sprite: a jagged chip of the sprite's colours */
function glitchShard(): PixelCanvas {
  const pc = new PixelCanvas(9, 9);
  const rows = ['....m....', '...mcm...', '..mcwcm..', '.mcwccbm.', 'mcccbbbbm', '.mbbbbm..', '..mbbm...', '...mm....', '....m....'];
  rows.forEach((row, y) => {
    for (let x = 0; x < 9; x++) {
      const ch = row[x];
      if (ch === 'm') pc.set(x, y, MAGENTA);
      else if (ch === 'c') pc.set(x, y, CYAN);
      else if (ch === 'w') pc.set(x, y, WHITE);
      else if (ch === 'b') pc.set(x, y, BLUE);
    }
  });
  pc.outline(K);
  return pc;
}

/** Little Patch's memory card: a small grey card with gold contacts */
function memoryCard(): PixelCanvas {
  const pc = new PixelCanvas(10, 12);
  pc.rect(0, 0, 10, 12, GREY);
  pc.rect(0, 0, 10, 1, hex('#cbd5e1'));
  pc.rect(9, 1, 1, 11, GREY_D);
  pc.rect(1, 2, 8, 5, hex('#f8fafc'));
  // A little label: a heart and a save icon
  pc.set(3, 3, RED);
  pc.set(5, 3, RED);
  pc.rect(3, 4, 3, 1, RED);
  pc.set(4, 5, RED);
  pc.rect(7, 3, 1, 3, BLUE);
  // Gold contacts
  for (let x = 1; x < 9; x += 2) pc.rect(x, 9, 1, 3, YELLOW);
  pc.outline(K);
  return pc;
}

/** A signpost whose text failed to load: scrambled glyphs on a board */
function garbledSign(): PixelCanvas {
  const pc = new PixelCanvas(18, 16);
  pc.rect(8, 8, 2, 8, hex('#6b4f2a'));
  pc.rect(0, 0, 18, 9, hex('#c4a46b'));
  pc.rect(0, 0, 18, 1, hex('#e2c68f'));
  pc.rect(0, 8, 18, 1, hex('#8b6b3e'));
  // Glyphs that aren't letters
  const glyphs = ['#.#.##..#.##', '.##.#.##.#.#', '##..#.#..##.'];
  glyphs.forEach((row, j) => {
    for (let i = 0; i < row.length; i++) if (row[i] === '#') pc.set(3 + i, 2 + j * 2, j === 1 ? MAGENTA_D : hex('#3b2a14'));
  });
  // A chunk of the board in missing texture
  for (let y = 1; y < 5; y++) for (let x = 13; x < 17; x++) pc.set(x, y, (x + y) % 2 ? BLACK : MAGENTA);
  pc.outline(K);
  return pc;
}

/** A loose fragment of a grass tile floating in the air, torn at one corner */
function tileFragment(): PixelCanvas {
  const pc = new PixelCanvas(16, 12);
  pc.rect(0, 3, 16, 9, hex('#8b5a2b'));
  pc.rect(0, 0, 16, 4, GREEN);
  pc.rect(0, 0, 16, 1, hex('#bbf7d0'));
  pc.rect(0, 3, 16, 1, GREEN_D);
  for (let x = 2; x < 16; x += 4) pc.set(x, 6 + (x % 3), hex('#6b4220'));
  // The torn corner, and a pixel or two that drifted away
  for (let y = 7; y < 12; y++) for (let x = 11 + (11 - y); x < 16; x++) pc.clear(x, y);
  for (let y = 8; y < 12; y++) if (y % 2) pc.set(10 + (11 - y), y, MAGENTA);
  pc.outline(K);
  return pc;
}

/** An old debug terminal on a little desk: a green-on-black screen */
function debugTerminal(): PixelCanvas {
  const pc = new PixelCanvas(20, 22);
  // Desk
  pc.rect(0, 15, 20, 2, hex('#78716c'));
  pc.rect(1, 17, 2, 5, hex('#57534e'));
  pc.rect(17, 17, 2, 5, hex('#57534e'));
  // Monitor
  pc.rect(2, 0, 16, 13, hex('#d6d3d1'));
  pc.rect(2, 0, 16, 1, hex('#f5f5f4'));
  pc.rect(4, 2, 12, 9, BLACK);
  const lines = ['##.#.###', '#.###', '###.##.#', '>_'];
  lines.forEach((row, j) => {
    for (let i = 0; i < row.length; i++) if (row[i] !== '.') pc.set(5 + i, 3 + j * 2, GREEN);
  });
  pc.rect(8, 13, 4, 2, hex('#a8a29e'));
  // Keyboard
  pc.rect(4, 14, 12, 1, hex('#e7e5e4'));
  pc.outline(K);
  return pc;
}

/** A test card of colour bars on a stand, one bar slipped out of place */
function colorBars(): PixelCanvas {
  const pc = new PixelCanvas(20, 22);
  pc.rect(9, 14, 2, 8, GREY_D);
  pc.rect(5, 20, 10, 2, GREY_D);
  pc.rect(0, 0, 20, 15, hex('#e5e7eb'));
  const bars = ['#f5f5f4', '#facc15', '#22d3ee', '#4ade80', '#e040fb', '#ef4444', '#3b82f6'];
  bars.forEach((b, i) => {
    const slip = i === 4 ? 3 : 0;
    const x0 = 1 + Math.floor((i * 18) / 7);
    const x1 = 1 + Math.floor(((i + 1) * 18) / 7);
    pc.rect(x0, 1 + slip, x1 - x0, 9 - slip, hex(b));
  });
  pc.rect(1, 10, 18, 4, hex('#111827'));
  pc.rect(3, 11, 3, 2, WHITE);
  pc.rect(9, 11, 3, 2, hex('#6b7280'));
  pc.outline(K);
  return pc;
}

/** A giant mouse cursor stuck in the world, pointing up and to the left */
function bigCursor(): PixelCanvas {
  const rows = [
    'k...........',
    'kk..........',
    'kwk.........',
    'kwwk........',
    'kwwwk.......',
    'kwwwwk......',
    'kwwwwwk.....',
    'kwwwwwwk....',
    'kwwwwwwwk...',
    'kwwwwwwwwk..',
    'kwwwwwkkkkk.',
    'kwwkwwk.....',
    'kwk.kwwk....',
    'kk..kwwk....',
    'k....kwwk...',
    '.....kwwk...',
    '......kk....',
  ];
  const pc = new PixelCanvas(12, 17);
  rows.forEach((row, y) => {
    for (let x = 0; x < 12; x++) {
      if (row[x] === 'k') pc.set(x, y, BLACK);
      else if (row[x] === 'w') pc.set(x, y, y > 8 && x < 3 ? hex('#e5e7eb') : WHITE);
    }
  });
  return pc;
}

export function buildCartridgeArt(): ClockSprite[] {
  const out: ClockSprite[] = [];
  for (let f = 0; f < 3; f++) out.push({ name: `e_pixel_mite${f}`, pc: pixelMite(f), mirror: true });
  for (let f = 0; f < 2; f++) out.push({ name: `e_lag_ghost${f}`, pc: lagGhost(f), mirror: true });
  for (let f = 0; f < 4; f++) out.push({ name: `e_checker_slime${f}`, pc: checkerSlime(f), mirror: true });
  for (let f = 0; f < 3; f++) out.push({ name: `e_scanline_bat${f}`, pc: scanlineBat(f), mirror: true });
  for (let f = 0; f < 4; f++) out.push({ name: `b_fragmented_sprite${f}`, pc: fragmentedSprite(f), mirror: true });
  out.push({ name: 'o_glitch_shard', pc: glitchShard(), mirror: false });
  out.push({ name: 'o_quest_memory_card', pc: memoryCard(), mirror: false });
  out.push({ name: 'd_garbled_sign', pc: garbledSign(), mirror: false });
  out.push({ name: 'd_tile_fragment', pc: tileFragment(), mirror: false });
  out.push({ name: 'd_debug_terminal', pc: debugTerminal(), mirror: false });
  out.push({ name: 'd_color_bars', pc: colorBars(), mirror: false });
  out.push({ name: 'd_big_cursor', pc: bigCursor(), mirror: false });
  return out;
}
