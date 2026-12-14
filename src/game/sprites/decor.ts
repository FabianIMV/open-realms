// ============================================================================
// Decoración del mundo y sprites grandes dibujados por código (pixel-art).
// ============================================================================

import { hash2, hex, PixelCanvas, shade, type RGBA } from './pixels';
import { PAL } from './palette';
import { HOUSE_THEMES } from './houseThemes';

const K = PAL.k;

function box(pc: PixelCanvas, x: number, y: number, w: number, h: number, c: RGBA, light = 1.18, dark = 0.72): void {
  pc.rect(x, y, w, h, c);
  pc.rect(x, y, w, 1, shade(c, light));
  pc.rect(x, y + h - 1, w, 1, shade(c, dark));
}

function roof(pc: PixelCanvas, cx: number, top: number, half: number, rows: number, c: RGBA): void {
  for (let i = 0; i < rows; i++) {
    const w = Math.round((half * (i + 1)) / rows);
    const col = i % 3 === 0 ? shade(c, 1.15) : i % 3 === 2 ? shade(c, 0.85) : c;
    pc.rect(cx - w, top + i, w * 2, 1, col);
  }
}

function house(wall: RGBA, roofC: RGBA, door: RGBA, w = 44, h = 40, snow = false): PixelCanvas {
  const pc = new PixelCanvas(w, h);
  const cx = w / 2;
  const wallTop = 16;
  // Chimenea
  pc.rect(w - 14, 4, 5, 12, hex('#7a4a3a'));
  pc.rect(w - 15, 3, 7, 2, hex('#5a3a2a'));
  roof(pc, cx, 2, cx, 15, roofC);
  box(pc, 3, wallTop, w - 6, h - wallTop - 1, wall, 1.08, 0.8);
  // Vigas de madera
  pc.rect(3, wallTop, w - 6, 1, hex('#7a4a2a'));
  pc.rect(3, wallTop, 1, h - wallTop - 1, hex('#7a4a2a'));
  pc.rect(w - 4, wallTop, 1, h - wallTop - 1, hex('#7a4a2a'));
  // Puerta
  pc.rect(cx - 4, h - 13, 8, 12, door);
  pc.rect(cx - 4, h - 13, 8, 1, shade(door, 1.3));
  pc.set(cx + 2, h - 7, hex('#ffd84d'));
  // Ventanas con luz cálida
  for (const wx of [8, w - 15]) {
    pc.rect(wx, wallTop + 5, 7, 7, hex('#5a3a2a'));
    pc.rect(wx + 1, wallTop + 6, 5, 5, hex('#ffe9a0'));
    pc.rect(wx + 1, wallTop + 6, 2, 2, hex('#fff8d8'));
    pc.rect(wx + 3, wallTop + 6, 1, 5, hex('#5a3a2a'));
    pc.rect(wx + 1, wallTop + 8, 5, 1, hex('#5a3a2a'));
  }
  // Base de piedra
  pc.rect(2, h - 2, w - 4, 2, hex('#6b7280'));
  // 3.33: snow on the roof and the chimney (R-7, R-21)
  if (snow) {
    const white = hex('#f8fbff');
    const blue = hex('#cfe3f5');
    for (let i = 0; i < 4; i++) {
      const half = Math.round((cx * (i + 1)) / 15);
      pc.rect(cx - half, 2 + i, half * 2, 1, i === 3 ? blue : white);
    }
    for (const x of [6, 12, w - 18, w - 9]) pc.rect(x, 5 + ((x * 7) % 3), 3, 1, white);
    pc.rect(w - 15, 2, 7, 2, white);
    pc.rect(cx - 12, wallTop - 1, 24, 1, blue);
  }
  pc.outline(K);
  return pc;
}

export function buildDecorArt(): Array<{ name: string; pc: PixelCanvas }> {
  const out: Array<{ name: string; pc: PixelCanvas }> = [];
  const add = (name: string, pc: PixelCanvas) => out.push({ name, pc });

  add('d_house_a', house(hex('#f2e2c4'), hex('#d0463e'), hex('#8a4a22')));
  add('d_house_b', house(hex('#dfe8f2'), hex('#3f6fd0'), hex('#5a3a22'), 40, 38));
  // 3.33: each realm's houses in its own colors (house B a shade darker)
  for (const [realm, th] of Object.entries(HOUSE_THEMES)) {
    add(`d_house_a@${realm}`, house(hex(th.wall), hex(th.roof), hex(th.door), 44, 40, th.snow));
    add(`d_house_b@${realm}`, house(shade(hex(th.wall), 0.92), shade(hex(th.roof), 1.12), hex(th.door), 40, 38, th.snow));
  }

  // Tienda / puesto del mercader con toldo a rayas
  {
    const pc = new PixelCanvas(36, 30);
    for (let x = 0; x < 36; x++) {
      const c = Math.floor(x / 4) % 2 ? hex('#ffffff') : hex('#e8433f');
      for (let y = 2; y < 9; y++) pc.set(x, y, y === 8 ? shade(c, 0.8) : c);
      if (x % 4 === 1) pc.set(x, 9, c);
    }
    pc.rect(2, 9, 2, 20, hex('#7a4a2a'));
    pc.rect(32, 9, 2, 20, hex('#7a4a2a'));
    box(pc, 1, 20, 34, 9, hex('#b8742c'));
    pc.rect(5, 17, 4, 3, hex('#ffd84d'));
    pc.rect(12, 16, 3, 4, hex('#4cc45a'));
    pc.rect(25, 17, 5, 3, hex('#5ee0f2'));
    pc.outline(K);
    add('d_tent', pc);
  }
  // Farol
  {
    const pc = new PixelCanvas(10, 30);
    pc.rect(4, 8, 2, 21, hex('#3c4a63'));
    pc.rect(2, 28, 6, 2, hex('#2a3344'));
    pc.rect(2, 1, 6, 2, hex('#2a3344'));
    pc.rect(2, 3, 6, 5, hex('#ffe9a0'));
    pc.rect(3, 4, 2, 2, hex('#ffffff'));
    pc.rect(1, 8, 8, 1, hex('#2a3344'));
    pc.outline(K);
    add('d_lamp', pc);
  }
  // Cartel
  {
    const pc = new PixelCanvas(18, 18);
    pc.rect(8, 8, 2, 10, hex('#7a4a2a'));
    box(pc, 1, 1, 16, 9, hex('#c27a2c'));
    for (let x = 3; x < 15; x += 2) pc.set(x, 5, hex('#5e3417'));
    pc.outline(K);
    add('d_sign', pc);
  }
  // Valla
  {
    const pc = new PixelCanvas(26, 12);
    pc.rect(0, 4, 26, 2, hex('#c98a4a'));
    pc.rect(0, 8, 26, 2, hex('#c98a4a'));
    for (let x = 1; x < 26; x += 6) pc.rect(x, 1, 3, 11, hex('#e0a868'));
    pc.outline(K);
    add('d_fence', pc);
  }
  // Caja y barril
  {
    const pc = new PixelCanvas(14, 14);
    box(pc, 0, 0, 14, 14, hex('#c98a4a'));
    pc.line(1, 1, 12, 12, hex('#8a5426'));
    pc.line(12, 1, 1, 12, hex('#8a5426'));
    pc.rect(0, 0, 14, 1, hex('#f0b46a'));
    pc.outline(K);
    add('d_crate', pc);
    const b = new PixelCanvas(12, 15);
    for (let x = 0; x < 12; x++) {
      const t = Math.abs(x - 5.5) / 6;
      b.rect(x, 0, 1, 15, shade(hex('#a8642c'), 1.2 - t * 0.5));
    }
    b.rect(0, 2, 12, 1, hex('#5b6577'));
    b.rect(0, 11, 12, 1, hex('#5b6577'));
    b.outline(K);
    add('d_barrel', b);
  }
  // Arbusto, flores, roca
  {
    const pc = new PixelCanvas(26, 14);
    for (const [cx, cy, r] of [
      [6, 9, 5],
      [13, 7, 6],
      [20, 9, 5],
    ])
      pc.disc(cx, cy, r, hex('#3fa64a'));
    for (let i = 0; i < 18; i++) pc.set(Math.floor(hash2(i, 1, 5) * 24) + 1, Math.floor(hash2(i, 2, 5) * 8) + 3, hex('#8fe07a'));
    pc.rect(2, 12, 22, 2, hex('#22703a'));
    pc.outline(K);
    add('d_bush', pc);
    const f = new PixelCanvas(18, 9);
    for (let i = 0; i < 5; i++) {
      const x = 1 + i * 4;
      f.rect(x, 4, 1, 5, hex('#2f8f3e'));
      const c = [hex('#ff6f91'), hex('#ffd84d'), hex('#ffffff'), hex('#a865f0'), hex('#ff6f91')][i];
      f.set(x - 1, 3, c);
      f.set(x + 1, 3, c);
      f.set(x, 2, c);
      f.set(x, 4 - 1, hex('#ffd84d'));
    }
    add('d_flowers', f);
    const r = new PixelCanvas(20, 13);
    r.disc(9, 9, 7, hex('#7b8494'));
    r.disc(14, 10, 5, hex('#6a7282'));
    r.disc(7, 7, 3, hex('#9aa4b4'));
    for (let x = 0; x < 20; x++) for (let y = 11; y < 13; y++) r.clear(x, y);
    r.outline(K);
    add('d_rock', r);
  }
  // Árbol grande de fondo
  {
    const pc = new PixelCanvas(52, 68);
    pc.rect(22, 34, 9, 34, hex('#6b3a14'));
    pc.rect(24, 34, 3, 34, hex('#8a5426'));
    pc.line(26, 46, 14, 36, hex('#6b3a14'));
    pc.line(27, 44, 40, 34, hex('#6b3a14'));
    for (const [cx, cy, r] of [
      [26, 18, 16],
      [12, 28, 11],
      [40, 28, 11],
      [26, 32, 12],
      [18, 12, 9],
      [35, 12, 9],
    ])
      pc.disc(cx, cy, r, hex('#2f8f3e'));
    for (let i = 0; i < 80; i++) {
      const x = Math.floor(hash2(i, 3, 9) * 50);
      const y = Math.floor(hash2(i, 4, 9) * 40);
      if (pc.alpha(x, y) > 0) pc.set(x, y, hash2(i, 5, 9) > 0.5 ? hex('#4cc45a') : hex('#22703a'));
    }
    for (let i = 0; i < 6; i++) pc.set(10 + i * 6, 20 + (i % 3) * 5, hex('#e8433f'));
    pc.outline(K);
    add('d_big_tree', pc);
  }
  // Estatua y pilar en ruinas
  {
    const pc = new PixelCanvas(18, 32);
    box(pc, 1, 26, 16, 6, hex('#8a94a6'));
    pc.rect(5, 12, 8, 14, hex('#9aa4b4'));
    pc.disc(9, 8, 5, hex('#9aa4b4'));
    pc.rect(7, 7, 1, 1, hex('#4a5262'));
    pc.rect(11, 7, 1, 1, hex('#4a5262'));
    pc.rect(3, 14, 2, 8, hex('#8a94a6'));
    pc.rect(13, 12, 2, 8, hex('#8a94a6'));
    pc.rect(14, 2, 2, 12, hex('#c9a227'));
    pc.rect(5, 18, 8, 1, hex('#7b8494'));
    pc.outline(K);
    add('d_statue', pc);
    const p = new PixelCanvas(14, 36);
    box(p, 0, 0, 14, 4, hex('#b0a08a'));
    for (let x = 2; x < 12; x++) {
      const c = x % 3 === 0 ? hex('#8a7a66') : x < 5 ? hex('#d6c6ae') : hex('#b0a08a');
      p.rect(x, 4, 1, 28, c);
    }
    box(p, 0, 32, 14, 4, hex('#9a8a74'));
    for (let y = 10; y < 14; y++) p.clear(11 - (y - 10), y);
    p.outline(K);
    add('d_pillar', p);
  }
  // Grúa industrial
  {
    const pc = new PixelCanvas(48, 70);
    const Y = hex('#f2b04a');
    const YD = hex('#b8742c');
    for (let y = 10; y < 70; y++) {
      pc.set(6, y, Y);
      pc.set(12, y, Y);
      if (y % 6 === 0) pc.line(6, y, 12, y + 6, YD);
    }
    pc.rect(4, 6, 44, 4, Y);
    pc.rect(4, 9, 44, 1, YD);
    for (let x = 14; x < 46; x += 5) pc.line(x, 6, x + 3, 9, YD);
    pc.rect(2, 2, 14, 6, hex('#3c4a63'));
    pc.rect(4, 3, 4, 3, hex('#9fd3ff'));
    pc.rect(40, 10, 1, 28, hex('#5b6577'));
    pc.rect(37, 38, 7, 4, hex('#5b6577'));
    pc.rect(2, 66, 16, 4, hex('#5b6577'));
    pc.outline(K);
    add('d_crane', pc);
  }
  // Chimenea de fábrica
  {
    const pc = new PixelCanvas(16, 44);
    for (let x = 2; x < 14; x++) {
      const t = Math.abs(x - 7.5) / 6;
      pc.rect(x, 4, 1, 40, shade(hex('#a0583a'), 1.15 - t * 0.5));
    }
    for (let y = 8; y < 44; y += 9) pc.rect(2, y, 12, 1, hex('#6b3424'));
    pc.rect(0, 0, 16, 5, hex('#3c4a63'));
    pc.rect(0, 0, 16, 1, hex('#7a8aa3'));
    pc.outline(K);
    add('d_chimney', pc);
  }
  // Faro rayado
  {
    const pc = new PixelCanvas(28, 80);
    for (let y = 22; y < 80; y++) {
      const half = 6 + Math.floor((y - 22) / 9);
      const band = Math.floor((y - 22) / 10) % 2 === 0;
      for (let x = 14 - half; x < 14 + half; x++) {
        const t = (x - (14 - half)) / (half * 2);
        const base = band ? hex('#e8433f') : hex('#f4f4f4');
        pc.set(x, y, shade(base, t < 0.3 ? 1.1 : t > 0.75 ? 0.78 : 1));
      }
    }
    pc.rect(6, 18, 16, 4, hex('#3c4a63'));
    pc.rect(8, 8, 12, 10, hex('#ffe9a0'));
    pc.rect(9, 9, 4, 4, hex('#ffffff'));
    pc.rect(8, 8, 1, 10, hex('#3c4a63'));
    pc.rect(19, 8, 1, 10, hex('#3c4a63'));
    roof(pc, 14, 1, 8, 7, hex('#a3202a'));
    pc.rect(11, 60, 6, 10, hex('#5e3417'));
    pc.outline(K);
    add('d_lighthouse', pc);
  }
  // Mástil con vela
  {
    const pc = new PixelCanvas(40, 80);
    pc.rect(19, 4, 3, 76, hex('#7a4a2a'));
    pc.rect(20, 4, 1, 76, hex('#a8642c'));
    pc.rect(8, 14, 26, 2, hex('#7a4a2a'));
    for (let y = 16; y < 50; y++) {
      const bulge = Math.round(Math.sin(((y - 16) / 34) * Math.PI) * 5);
      for (let x = 9; x < 32 + bulge; x++) {
        const c = (y - 16) % 9 === 0 ? hex('#d9cbb0') : x > 26 + bulge ? hex('#e0d4bc') : hex('#f4ecd8');
        if (x !== 19 && x !== 20 && x !== 21) pc.set(x, y, c);
      }
    }
    pc.rect(26, 0, 10, 5, hex('#e8433f'));
    pc.rect(22, 0, 4, 1, hex('#7a4a2a'));
    pc.outline(K);
    add('d_mast', pc);
  }
  // Ancla y antena
  {
    const pc = new PixelCanvas(16, 20);
    const G = hex('#5b6577');
    pc.disc(8, 3, 2.5, G);
    pc.clear(8, 3);
    pc.rect(7, 5, 3, 12, G);
    pc.rect(3, 7, 11, 2, G);
    for (let x = 1; x < 16; x++) {
      const y = 16 - Math.round(Math.sqrt(Math.max(0, 49 - (x - 8) ** 2)) * 0.6);
      pc.set(x, y, G);
      pc.set(x, y + 1, shade(G, 0.8));
    }
    pc.outline(K);
    add('d_anchor', pc);
    const a = new PixelCanvas(16, 48);
    for (let y = 8; y < 48; y++) {
      const half = Math.floor((y - 8) / 8) + 1;
      a.set(8 - half, y, hex('#9aa6b8'));
      a.set(8 + half, y, hex('#9aa6b8'));
      if (y % 5 === 0) a.line(8 - half, y, 8 + half, y, hex('#5b6577'));
    }
    a.rect(7, 2, 2, 7, hex('#9aa6b8'));
    a.disc(8, 2, 2, hex('#e8433f'));
    a.outline(K);
    add('d_antenna', a);
  }

  // Leviatán magnético (32x32): esfera blindada con púas
  {
    const pc = new PixelCanvas(32, 32);
    for (let i = 0; i < 8; i++) {
      const a = (i / 8) * Math.PI * 2;
      pc.line(16, 16, Math.round(16 + Math.cos(a) * 15), Math.round(16 + Math.sin(a) * 15), hex('#5b6577'));
    }
    pc.disc(16, 16, 12, hex('#3c4a63'));
    pc.disc(16, 16, 11, hex('#4b5a73'));
    pc.disc(13, 12, 5, hex('#6a7a93'));
    pc.disc(16, 16, 6.5, hex('#1b2230'));
    for (let i = 0; i < 10; i++) {
      const a = (i / 10) * Math.PI * 2;
      pc.set(Math.round(16 + Math.cos(a) * 9.5), Math.round(16 + Math.sin(a) * 9.5), hex('#9aa6b8'));
    }
    pc.outline(K);
    add('leviathan0', pc);
  }
  return out;
}
