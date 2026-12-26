// ============================================================================
// Capas de fondo parallax generadas por código (pixel-art en tiras repetibles).
// ============================================================================

import { hash2, hex, mix, PixelCanvas, shade, type RGBA } from './pixels';

export interface BgLayer {
  name: string;
  pc: PixelCanvas;
}

/** Silueta de montañas repetible: altura por columna con ruido suave. */
function ridge(w: number, h: number, seed: number, base: number, amp: number, freq: number): number[] {
  const out: number[] = [];
  for (let x = 0; x < w; x++) {
    const t = (x / w) * Math.PI * 2;
    let y = base;
    y += Math.sin(t * freq + seed) * amp;
    y += Math.sin(t * freq * 2.3 + seed * 1.7) * amp * 0.45;
    y += Math.sin(t * freq * 5.1 + seed * 0.3) * amp * 0.18;
    out.push(Math.round(y));
  }
  return out;
}

function fillRidge(pc: PixelCanvas, heights: number[], top: RGBA, body: RGBA, snow?: RGBA): void {
  for (let x = 0; x < pc.w; x++) {
    const hy = heights[x];
    for (let y = hy; y < pc.h; y++) {
      let c = y < hy + 2 ? top : body;
      if (snow && y < hy + 4 && hy < pc.h * 0.35) c = snow;
      if (((x + y) & 1) === 0 && y === hy + 6) c = mix(body, top, 0.5);
      pc.set(x, y, c);
    }
  }
}

function treeLine(pc: PixelCanvas, seed: number, base: number, c: RGBA, light: RGBA): void {
  for (let i = 0; i < 26; i++) {
    const x = Math.floor((i / 26) * pc.w + hash2(i, 1, seed) * 6);
    const hgt = 10 + Math.floor(hash2(i, 2, seed) * 14);
    const r = 4 + Math.floor(hash2(i, 3, seed) * 4);
    pc.rect(x, base - hgt + r, 2, hgt, c);
    for (let k = 0; k < 3; k++) pc.disc(x + 1, base - hgt + k * 3, r - k, c);
    pc.set(x, base - hgt, light);
  }
  pc.rect(0, base, pc.w, pc.h - base, c);
}

/** Like `ridge`, but its two ends meet, so the layer repeats without a step */
function ridgeLoop(w: number, seed: number, base: number, amp: number, freq: number): number[] {
  return Array.from({ length: w }, (_, x) => {
    const t = (x / w) * Math.PI * 2;
    return Math.round(base + Math.sin(t * freq + seed) * amp + Math.sin(t * (freq * 2 + 1) + seed * 1.7) * amp * 0.45 + Math.sin(t * freq * 5 + seed * 0.3) * amp * 0.18);
  });
}

function cloudStrip(w: number, h: number, seed: number, c: RGBA, shade: RGBA): PixelCanvas {
  const pc = new PixelCanvas(w, h);
  for (let i = 0; i < 7; i++) {
    const cx = (i / 7) * w + hash2(i, 1, seed) * 20;
    const cy = 10 + hash2(i, 2, seed) * (h - 24);
    const n = 3 + Math.floor(hash2(i, 3, seed) * 3);
    for (let k = 0; k < n; k++) {
      // (a cloud over the edge goes on at the other side: the strip repeats)
      for (const dx of [-w, 0, w]) pc.disc(cx + dx + k * 7 - n * 3, cy - (k % 2) * 3, 6 + (k % 2) * 2, c);
    }
    for (let k = 0; k < n * 7; k++) pc.set((Math.round(cx - n * 3 + k - 3) + w) % w, Math.round(cy + 6), shade);
  }
  return pc;
}

export function buildBackgrounds(): BgLayer[] {
  const out: BgLayer[] = [];
  const W = 256;

  // R-1: montañas lejanas, colinas con árboles y nubes
  {
    const far = new PixelCanvas(W, 90);
    fillRidge(far, ridge(W, 90, 1.3, 34, 16, 2), hex('#9cc4f0'), hex('#7aa6d8'), hex('#ffffff'));
    out.push({ name: 'bg_roots_far', pc: far });
    const mid = new PixelCanvas(W, 80);
    fillRidge(mid, ridge(W, 80, 4.1, 40, 9, 3), hex('#6fcf6a'), hex('#4caf5a'));
    treeLine(mid, 7, 52, hex('#2f8f4a'), hex('#6fcf6a'));
    out.push({ name: 'bg_roots_mid', pc: mid });
    out.push({ name: 'bg_roots_clouds', pc: cloudStrip(W, 60, 3, hex('#ffffff', 235), hex('#d6e2f0', 235)) });
  }
  // R-2: islas lejanas al atardecer y nubes rosadas
  {
    const far = new PixelCanvas(W, 70);
    for (let i = 0; i < 6; i++) {
      const cx = (i / 6) * W + 20;
      const top = 22 + Math.floor(hash2(i, 1, 21) * 20);
      const half = 14 + Math.floor(hash2(i, 2, 21) * 14);
      for (let y = top; y < 70; y++) {
        const w = Math.max(0, half - Math.floor(((y - top) * (y - top)) / 30));
        far.rect(Math.round(cx - w), y, w * 2, 1, y < top + 2 ? hex('#c85a9c') : hex('#9a3a7c'));
      }
    }
    out.push({ name: 'bg_ink_far', pc: far });
    out.push({ name: 'bg_ink_clouds', pc: cloudStrip(W, 64, 9, hex('#ffc8e8', 210), hex('#f08cc8', 210)) });
    const waves = new PixelCanvas(W, 24);
    for (let x = 0; x < W; x++) {
      const y = 6 + Math.round(Math.sin((x / W) * Math.PI * 12) * 2);
      for (let yy = y; yy < 24; yy++) waves.set(x, yy, yy === y ? hex('#f0a8f8') : hex('#7a1f86'));
    }
    out.push({ name: 'bg_ink_sea', pc: waves });
  }
  // R-3: siluetas industriales y océano profundo
  {
    const far = new PixelCanvas(W, 90);
    const c = hex('#2a3550');
    const lit = hex('#ffd84d');
    for (let i = 0; i < 9; i++) {
      const x = Math.floor((i / 9) * W);
      const bw = 14 + Math.floor(hash2(i, 1, 31) * 16);
      const bh = 20 + Math.floor(hash2(i, 2, 31) * 40);
      far.rect(x, 90 - bh, bw, bh, c);
      if (i % 3 === 0) far.rect(x + 3, 90 - bh - 18, 4, 18, c);
      for (let k = 0; k < 6; k++) {
        if (hash2(i, k, 33) > 0.5) far.rect(x + 3 + (k % 3) * 4, 90 - bh + 5 + Math.floor(k / 3) * 7, 2, 2, lit);
      }
    }
    for (let x = 0; x < W; x += 64) {
      far.rect(x + 40, 30, 2, 60, c);
      far.rect(x + 22, 30, 30, 2, c);
    }
    out.push({ name: 'bg_magnet_far', pc: far });
    const rays = new PixelCanvas(W, 120);
    for (let i = 0; i < 5; i++) {
      const x0 = i * 52 + 10;
      for (let y = 0; y < 120; y++) {
        const w = 4 + Math.floor(y / 10);
        for (let x = x0 + Math.floor(y * 0.35); x < x0 + Math.floor(y * 0.35) + w; x++) rays.set(x % W, y, hex('#9fe8ff', Math.max(0, 40 - y / 3)));
      }
    }
    out.push({ name: 'bg_rays', pc: rays });
  }
  // R-4: agujas de roca entre nubes y nubarrones oscuros
  {
    const far = new PixelCanvas(W, 100);
    const c = hex('#4b4370');
    const lit = hex('#6e64a0');
    for (let i = 0; i < 7; i++) {
      const cx = Math.floor((i / 7) * W + hash2(i, 1, 51) * 18);
      const top = 12 + Math.floor(hash2(i, 2, 51) * 40);
      const half = 5 + Math.floor(hash2(i, 3, 51) * 6);
      for (let y = top; y < 100; y++) {
        const w = Math.min(half, 1 + Math.floor((y - top) / 3));
        far.rect(cx - w, y, w * 2, 1, c);
        far.set(cx - w, y, lit);
      }
      // Pararrayos en la punta
      far.rect(cx, top - 8, 1, 8, hex('#9aa6b8'));
      far.set(cx, top - 9, hex('#ffd84d'));
    }
    for (let x = 0; x < W; x++) {
      const y = 84 + Math.round(Math.sin((x / W) * Math.PI * 8) * 3);
      for (let yy = y; yy < 100; yy++) far.set(x, yy, yy < y + 2 ? hex('#cfc8ee') : hex('#9d95c8'));
    }
    out.push({ name: 'bg_storm_far', pc: far });
    out.push({ name: 'bg_storm_clouds', pc: cloudStrip(W, 64, 17, hex('#59507e', 220), hex('#3a3358', 220)) });
    out.push({ name: 'bg_storm_mist', pc: cloudStrip(W, 48, 23, hex('#e6e2fa', 200), hex('#c9c3e6', 200)) });
  }
  // R-5: torres de reloj al atardecer y engranajes de latón
  {
    const far = new PixelCanvas(W, 110);
    const body = hex('#6b3a50');
    const lit = hex('#8a4e62');
    for (let i = 0; i < 5; i++) {
      const cx = Math.floor((i / 5) * W + 18 + hash2(i, 1, 61) * 20);
      const top = 18 + Math.floor(hash2(i, 2, 61) * 36);
      const half = 7 + Math.floor(hash2(i, 3, 61) * 5);
      // Aguja del techo
      for (let y = 0; y < 12; y++) far.rect(cx - Math.floor((y * half) / 12), top - 12 + y, Math.max(1, Math.floor((y * half * 2) / 12)), 1, hex('#4a2638'));
      far.rect(cx - half, top, half * 2, 110 - top, body);
      far.rect(cx - half, top, 2, 110 - top, lit);
      // Esfera iluminada
      far.disc(cx, top + 10, half - 2, hex('#f2b04a'));
      far.disc(cx, top + 10, half - 3, hex('#ffe9b0'));
      far.line(cx, top + 10, cx, top + 5, hex('#6b3a14'));
      far.line(cx, top + 10, cx + 3, top + 11, hex('#6b3a14'));
      // Ventanitas
      for (let y = top + 22; y < 96; y += 9) far.rect(cx - 2, y, 3, 4, hash2(i, y, 62) > 0.4 ? hex('#ffd84d') : hex('#3a1f2c'));
    }
    for (let x = 0; x < W; x++) {
      const y = 96 + Math.round(Math.sin((x / W) * Math.PI * 6) * 2);
      for (let yy = y; yy < 110; yy++) far.set(x, yy, yy < y + 2 ? hex('#a0607a') : hex('#7a4660'));
    }
    out.push({ name: 'bg_clock_far', pc: far });
    out.push({ name: 'bg_clock_clouds', pc: cloudStrip(W, 56, 29, hex('#ffb59a', 170), hex('#e9877a', 170)) });
  }
  // R-6: teatro de la ópera con cúpulas y columnas, entre colinas lilas
  {
    const far = new PixelCanvas(W, 110);
    const body = hex('#5a3a78');
    const lit = hex('#7a52a0');
    const win = hex('#ffd98a');
    for (let i = 0; i < 3; i++) {
      const cx = Math.floor((i / 3) * W + 40 + hash2(i, 1, 71) * 30);
      const half = 22 + Math.floor(hash2(i, 2, 71) * 10);
      const top = 50 + Math.floor(hash2(i, 3, 71) * 14);
      // Cúpula
      far.disc(cx, top, half * 0.6, lit);
      far.rect(cx, top - Math.floor(half * 0.6) - 6, 1, 6, hex('#ffd98a'));
      // Frontón y fachada
      for (let y = 0; y < 8; y++) far.rect(cx - Math.floor((y / 8) * half), top + y, Math.max(1, Math.floor((y / 8) * half * 2)), 1, body);
      far.rect(cx - half, top + 8, half * 2, 110 - top - 8, body);
      far.rect(cx - half, top + 8, half * 2, 2, lit);
      // Columnas y ventanas encendidas
      for (let k = -half + 4; k < half - 2; k += 6) {
        far.rect(cx + k, top + 12, 2, 24, lit);
        far.rect(cx + k + 3, top + 16, 2, 4, win);
      }
    }
    for (let x = 0; x < W; x++) {
      const y = 92 + Math.round(Math.sin((x / W) * Math.PI * 4 + 1) * 4);
      for (let yy = y; yy < 110; yy++) far.set(x, yy, yy < y + 2 ? hex('#c49ad8') : hex('#8e64ac'));
    }
    out.push({ name: 'bg_music_far', pc: far });
    out.push({ name: 'bg_music_clouds', pc: cloudStrip(W, 56, 37, hex('#ffc6e4', 170), hex('#e99acb', 170)) });
  }
  // R-7: cordillera nevada con picos dentados y pinos al pie
  {
    const far = new PixelCanvas(W, 110);
    const rock = hex('#3b4d78');
    const rockL = hex('#536a9c');
    const snow = hex('#e6f2ff');
    for (let x = 0; x < W; x++) {
      const p1 = Math.abs(((x * 0.9 + 40) % 160) - 80) / 80;
      const p2 = Math.abs(((x * 1.7 + 13) % 96) - 48) / 48;
      const top = Math.round(18 + p1 * 46 + p2 * 12 + hash2(x >> 2, 1, 81) * 3);
      for (let y = top; y < 110; y++) {
        const shaded = (x + y) % 7 === 0 || ((x * 0.9 + 40) % 160) > 80;
        let c = shaded ? rock : rockL;
        if (y < top + 6 + Math.round(hash2(x >> 1, 2, 81) * 5)) c = snow;
        far.set(x, y, c);
      }
    }
    for (let i = 0; i < 26; i++) {
      const cx = Math.floor(hash2(i, 5, 82) * W);
      const h = 10 + Math.floor(hash2(i, 6, 82) * 10);
      for (let y = 0; y < h; y++) {
        const half = Math.floor((y / h) * 5) + 1;
        far.rect(cx - half, 100 - h + y, half * 2, 1, y < 2 ? snow : hex('#1e3a5a'));
      }
    }
    for (let x = 0; x < W; x++) {
      const y = 98 + Math.round(Math.sin((x / W) * Math.PI * 5) * 2);
      for (let yy = y; yy < 110; yy++) far.set(x, yy, yy < y + 2 ? hex('#ffffff') : hex('#c7dbf2'));
    }
    out.push({ name: 'bg_ice_far', pc: far });
    out.push({ name: 'bg_ice_clouds', pc: cloudStrip(W, 56, 53, hex('#dbe9ff', 150), hex('#a9c2e6', 150)) });
  }
  // R-8: volcanes lejanos con ríos de lava que bajan por las laderas
  {
    const far = new PixelCanvas(W, 110);
    const rock = hex('#2a1720');
    const rockL = hex('#3d2028');
    const cones: Array<[number, number, number]> = [
      [50, 20, 70],
      [150, 40, 54],
      [218, 30, 62],
    ];
    for (let x = 0; x < W; x++) {
      let top = 96;
      for (const [cx, peak, half] of cones) {
        for (const ox of [-W, 0, W]) {
          const d = Math.abs(x - (cx + ox));
          if (d < half) top = Math.min(top, peak + Math.round((d / half) * (96 - peak)) + (d < 5 ? 3 : 0));
        }
      }
      top += Math.round(hash2(x >> 2, 1, 91) * 2);
      for (let y = top; y < 110; y++) far.set(x, y, (x + y) % 9 === 0 || y > 100 ? rock : rockL);
    }
    // Lava que baja desde cada cráter
    for (const [cx, peak] of cones) {
      let x = cx;
      for (let y = peak + 3; y < 100; y++) {
        far.set(x, y, hex(y % 4 === 0 ? '#ffb020' : '#e2470f'));
        far.set(x + 1, y, hex('#a8230a'));
        if (y % 3 === 0) x += hash2(y, cx, 92) > 0.5 ? 1 : -1;
      }
      far.rect(cx - 3, peak + 1, 7, 2, hex('#ff8a1f'));
      far.rect(cx - 1, peak, 3, 1, hex('#ffd34d'));
    }
    for (let x = 0; x < W; x++) {
      const y = 100 + Math.round(Math.sin((x / W) * Math.PI * 6) * 2);
      for (let yy = y; yy < 110; yy++) far.set(x, yy, yy < y + 1 ? hex('#ff7a12') : hex('#4a1a14'));
    }
    out.push({ name: 'bg_volcano_far', pc: far });
    out.push({ name: 'bg_volcano_smoke', pc: cloudStrip(W, 56, 61, hex('#3a2a30', 190), hex('#241a1e', 190)) });
  }
  // R-9: el palacio de cristal a lo lejos, reflejado de cabeza en el lago
  {
    const far = new PixelCanvas(W, 110);
    const wall = hex('#3b2a6b');
    const wallL = hex('#4c3a86');
    const gold = hex('#f6c453');
    const lit = hex('#a5f3fc');
    const H = 78; // línea del lago
    // Torres: [centro, ancho, altura]
    const towers: Array<[number, number, number]> = [
      [24, 14, 40],
      [62, 10, 30],
      [100, 22, 56],
      [128, 12, 64],
      [156, 22, 56],
      [196, 10, 34],
      [232, 16, 44],
    ];
    for (const [cx, w, h] of towers) {
      const top = H - h;
      for (let y = top; y < H; y++) {
        for (let x = cx - (w >> 1); x < cx + (w >> 1); x++) far.set(x, y, x < cx ? wallL : wall);
      }
      // Aguja con punta dorada
      const sh = Math.round(w * 0.9);
      for (let k = 0; k < sh; k++) {
        const half = Math.max(0, Math.round(((sh - k) / sh) * (w >> 1)));
        far.rect(cx - half, top - k, half * 2, 1, k % 5 === 0 ? gold : wall);
      }
      far.set(cx, top - sh, gold);
      far.set(cx, top - sh - 1, hex('#fff4c0'));
      // Ventanas encendidas en hileras
      for (let y = top + 4; y < H - 4; y += 7) {
        for (let x = cx - (w >> 1) + 2; x < cx + (w >> 1) - 2; x += 4) {
          if (hash2(x, y, 97) > 0.35) far.rect(x, y, 2, 3, hash2(x, y, 98) > 0.5 ? lit : gold);
        }
      }
    }
    // Muralla que une las torres
    for (let x = 0; x < W; x++) {
      for (let y = H - 10; y < H; y++) if (far.alpha(x, y) === 0) far.set(x, y, wall);
      if (x % 6 < 3) far.set(x, H - 11, wall);
    }
    // El reflejo en el lago: la misma silueta de cabeza, apagada y con ondas
    for (let y = H; y < 110; y++) {
      const src = H - 1 - (y - H) * 2;
      const wob = Math.round(Math.sin(y * 1.3) * 1.5);
      for (let x = 0; x < W; x++) {
        const c = far.get(((x + wob) % W + W) % W, Math.max(0, src));
        const water = hex(y % 3 === 0 ? '#5a4a9e' : '#4a3c88');
        far.set(x, y, c[3] > 0 ? mix(water, c, 0.45) : water);
      }
    }
    out.push({ name: 'bg_mirror_far', pc: far });
    out.push({ name: 'bg_mirror_clouds', pc: cloudStrip(W, 56, 71, hex('#e9d5ff', 150), hex('#c4b5fd', 150)) });
  }
  // R-10: islotes redondos de coral con palmeras jabonosas sobre la laguna,
  // pompas gigantes que flotan y la laguna turquesa con destellos
  {
    const far = new PixelCanvas(W, 110);
    const H = 80; // línea de la laguna
    const isle = hex('#f0a6c8');
    const isleL = hex('#ffc9df');
    const isleD = hex('#c77aa3');
    const palm = hex('#3fae9a');
    const palmD = hex('#2a7f72');
    const trunk = hex('#a56a8a');
    // Islotes: [centro, radio]
    const isles: Array<[number, number]> = [
      [30, 22],
      [92, 14],
      [150, 30],
      [214, 18],
    ];
    for (const [cx, r] of isles) {
      for (let y = H - r; y < H; y++) {
        for (let x = cx - r - 4; x <= cx + r + 4; x++) {
          const dx = (x - cx) / (r + 4);
          const dy = (y - H) / r;
          if (dx * dx + dy * dy > 1) continue;
          const xx = ((x % W) + W) % W;
          far.set(xx, y, dx < -0.3 && dy < -0.4 ? isleL : dx > 0.45 ? isleD : isle);
        }
      }
      // Palmera: tronco curvo y cuatro hojas
      const top = H - r;
      const px = cx + (r > 20 ? -6 : 3);
      for (let k = 0; k < 14; k++) far.set(((px + Math.round(Math.sin(k * 0.18) * 3)) % W + W) % W, top - k, trunk);
      const hx = px + Math.round(Math.sin(13 * 0.18) * 3);
      const hy = top - 14;
      for (const dir of [-1, 1]) {
        for (let k = 0; k < 9; k++) {
          const y = hy + Math.round((k * k) / 18);
          far.set(((hx + dir * k) % W + W) % W, y, k > 6 ? palmD : palm);
          far.set(((hx + dir * k) % W + W) % W, y + 1, palmD);
        }
        for (let k = 0; k < 5; k++) far.set(((hx + dir * (k + 1)) % W + W) % W, hy - 2 + Math.round(k * 0.6), palm);
      }
      far.disc(hx, hy + 1, 1.6, hex('#f6d36a'));
    }
    // Pompas gigantes que flotan sobre los islotes
    for (let i = 0; i < 6; i++) {
      const cx = Math.floor(hash2(i, 1, 131) * W);
      const cy = 12 + Math.floor(hash2(i, 2, 131) * 46);
      const r = 4 + Math.floor(hash2(i, 3, 131) * 7);
      for (let y = cy - r - 1; y <= cy + r + 1; y++) {
        for (let x = cx - r - 1; x <= cx + r + 1; x++) {
          const d = Math.hypot(x - cx, y - cy);
          const xx = ((x % W) + W) % W;
          if (d <= r + 0.5 && d > r - 0.7) far.set(xx, y, hex(x < cx ? '#f5d0fe' : '#a5f3fc', 210));
          else if (d <= r - 0.7 && far.alpha(xx, y) === 0) far.set(xx, y, hex('#ffffff', 28));
        }
      }
      far.set(((cx - Math.round(r * 0.45)) % W + W) % W, cy - Math.round(r * 0.45), hex('#ffffff'));
    }
    // La laguna: bandas turquesa con reflejo rosado de los islotes y destellos
    for (let y = H; y < 110; y++) {
      for (let x = 0; x < W; x++) {
        let c = hex(y < H + 3 ? '#8be3e8' : y % 4 === 0 ? '#4fc4d4' : '#5fd0dd');
        const src = H - 1 - (y - H) * 2;
        const wob = Math.round(Math.sin(y * 1.1) * 1.5);
        const above = far.get(((x + wob) % W + W) % W, Math.max(0, src));
        if (src > 40 && above[3] > 200) c = mix(c, above, 0.3);
        if (hash2(x, y, 141) > 0.985) c = hex('#ffffff');
        far.set(x, y, c);
      }
    }
    out.push({ name: 'bg_bubble_far', pc: far });
    out.push({ name: 'bg_bubble_clouds', pc: cloudStrip(W, 56, 83, hex('#fff1f8', 170), hex('#fbcfe8', 170)) });
  }
  // R-11: bosque nocturno en capas, con faroles colgados entre los árboles y
  // una franja de niebla al pie
  {
    const far = new PixelCanvas(W, 110);
    // Lomas lejanas azul pizarra
    fillRidge(far, ridge(W, 110, 2.7, 46, 10, 2), hex('#3b4a7a'), hex('#2c3862'));
    // Pinos y árboles redondos, de lejos (más claros) a cerca (más oscuros)
    const rows: Array<[number, number, string, string, number]> = [
      // [semilla, base, color, borde, cantidad]
      [161, 74, '#24305a', '#34427a', 22],
      [167, 92, '#18213f', '#273566', 16],
    ];
    for (const [seed, base, cHex, lHex, n] of rows) {
      const cc = hex(cHex);
      const lc = hex(lHex);
      for (let i = 0; i < n; i++) {
        const x = Math.floor((i / n) * W + hash2(i, 1, seed) * 8);
        const hgt = 18 + Math.floor(hash2(i, 2, seed) * 22);
        const pine = hash2(i, 4, seed) > 0.45;
        for (let k = 0; k < hgt; k++) {
          const y = base - k;
          const half = pine ? Math.max(0, Math.round(((hgt - k) / hgt) * 7 - (k % 4 === 0 ? 1 : 0))) : 0;
          for (let dx = -half; dx <= half; dx++) far.set(((x + dx) % W + W) % W, y, cc);
          if (pine && half > 0) far.set(((x - half) % W + W) % W, y, lc);
        }
        if (!pine) {
          const r = 6 + Math.floor(hash2(i, 3, seed) * 4);
          far.disc(x, base - hgt + r, r, cc);
          far.disc(x - 2, base - hgt + r - 2, r - 3, lc);
          far.disc(x - 1, base - hgt + r - 1, r - 3, cc);
          for (let k = 0; k < hgt - r; k++) far.set(((x) % W + W) % W, base - k, cc);
        }
      }
      far.rect(0, base, W, 110 - base, cc);
    }
    // Faroles colgados: puntitos cálidos con un halo tenue
    for (let i = 0; i < 9; i++) {
      const x = Math.floor(hash2(i, 1, 173) * W);
      const y = 58 + Math.floor(hash2(i, 2, 173) * 28);
      for (let dy = -3; dy <= 3; dy++) {
        for (let dx = -3; dx <= 3; dx++) {
          const d = Math.hypot(dx, dy);
          const xx = ((x + dx) % W + W) % W;
          if (d <= 3.2 && d > 1.4) far.set(xx, y + dy, mix(far.get(xx, y + dy), hex('#f59e0b'), 0.35));
        }
      }
      far.set(x, y, hex('#fde68a'));
      far.set(x, y + 1, hex('#f59e0b'));
      far.set(x, y - 2, hex('#1a1630'));
      far.set(x, y - 3, hex('#1a1630'));
    }
    // Niebla baja
    for (let y = 92; y < 110; y++) {
      for (let x = 0; x < W; x++) {
        const k = Math.sin(x * 0.07 + y * 0.4) * 0.5 + 0.5;
        if (k > 0.55 && hash2(x, y, 181) > 0.35) far.set(x, y, mix(far.get(x, y), hex('#8b96c9'), 0.35));
      }
    }
    out.push({ name: 'bg_lantern_far', pc: far });
    out.push({ name: 'bg_lantern_mist', pc: cloudStrip(W, 56, 97, hex('#c7d2fe', 90), hex('#a5b4fc', 90)) });
  }
  // R-12: jardín visto desde abajo: hojas de pasto gigantes, tallos con flores
  // enormes (margaritas, tulipanes y girasoles) y una cerca de madera al fondo
  {
    const far = new PixelCanvas(W, 120);
    // Cerca de madera lejana
    const fence = hex('#d9c2a0');
    const fenceD = hex('#b89b74');
    for (let x = 0; x < W; x++) {
      const post = x % 24 < 6;
      const top = post ? 34 - (x % 24 === 2 || x % 24 === 3 ? 2 : 0) : 40;
      for (let y = top; y < 120; y++) far.set(x, y, post && x % 24 === 5 ? fenceD : fence);
      if (!post) far.set(x, 52, fenceD);
    }
    // Tallos y flores gigantes
    const flowers: Array<[number, number, string, string]> = [
      [11, 18, '#fde047', '#f59e0b'],
      [47, 30, '#ffffff', '#facc15'],
      [83, 12, '#f472b6', '#be185d'],
      [131, 24, '#fde047', '#92400e'],
      [167, 34, '#c4b5fd', '#7c3aed'],
      [203, 16, '#ffffff', '#facc15'],
      [239, 28, '#fb7185', '#be123c'],
    ];
    for (const [fx, fy, petal, core] of flowers) {
      const x = Math.floor((fx / 256) * W);
      for (let y = fy + 6; y < 120; y++) {
        far.set(x, y, hex('#4d9e4f'));
        far.set(x + 1, y, hex('#3f8a44'));
      }
      // Hoja del tallo
      for (let k = 0; k < 7; k++) far.set(x + 2 + k, fy + 40 - Math.round(k * 0.6), hex('#5cb860'));
      const pc = hex(petal);
      for (let a = 0; a < 10; a++) {
        const px = Math.round(x + Math.cos((a * Math.PI) / 5) * 6);
        const py = Math.round(fy + Math.sin((a * Math.PI) / 5) * 6);
        far.disc(px, py, 2, pc);
      }
      far.disc(x, fy, 3, hex(core));
      far.set(x - 1, fy - 1, mix(hex(core), hex('#ffffff'), 0.5));
    }
    // Hojas de pasto gigantes, con un borde más claro
    for (let i = 0; i < 46; i++) {
      const x0 = Math.floor((i / 46) * W + hash2(i, 1, 191) * 6);
      const hgt = 30 + Math.floor(hash2(i, 2, 191) * 44);
      const lean = (hash2(i, 3, 191) - 0.5) * 0.5;
      const cc = i % 3 === 0 ? hex('#4ea84f') : hex('#62bd5e');
      for (let k = 0; k < hgt; k++) {
        const y = 119 - k;
        const half = Math.max(0, Math.round(2.5 * (1 - k / hgt)));
        const x = Math.round(x0 + lean * k);
        for (let dx = -half; dx <= half; dx++) far.set(((x + dx) % W + W) % W, y, cc);
        far.set(((x - half) % W + W) % W, y, hex('#8fd88a'));
      }
    }
    far.rect(0, 112, W, 8, hex('#4ea84f'));
    out.push({ name: 'bg_garden_far', pc: far });
    out.push({ name: 'bg_garden_clouds', pc: cloudStrip(W, 56, 197, hex('#ffffff', 200), hex('#e0f2fe', 200)) });
  }
  // R-13: colinas lunares de noche con cúpulas de observatorio, telescopios
  // que apuntan al cielo y luces en las ventanas
  {
    const far = new PixelCanvas(W, 120);
    const hill = hex('#272a52');
    const hillL = hex('#363a6b');
    const dome = hex('#4b4f86');
    const domeL = hex('#7c80c2');
    const win = hex('#fde68a');
    for (let x = 0; x < W; x++) {
      const h = 70 + Math.round(Math.sin(x * 0.021) * 10 + Math.sin(x * 0.057 + 1.3) * 5);
      for (let y = h; y < 120; y++) far.set(x, y, y === h ? hillL : hill);
    }
    const domes: Array<[number, number, number]> = [[18, 9, -1], [70, 12, 1], [128, 8, 1], [176, 11, -1], [226, 9, 1]];
    for (const [fx, r, lean] of domes) {
      const x = Math.floor((fx / 256) * W);
      const base = 70 + Math.round(Math.sin(x * 0.021) * 10 + Math.sin(x * 0.057 + 1.3) * 5);
      // Torre
      far.rect(x - r + 2, base - 10, (r - 2) * 2, 10, hex('#30345f'));
      far.rect(x - 2, base - 7, 2, 3, win);
      // Cúpula con su ranura y el telescopio asomado
      for (let dy = 0; dy <= r; dy++) {
        const half = Math.round(Math.sqrt(r * r - dy * dy));
        for (let dx = -half; dx <= half; dx++) far.set(x + dx, base - 10 - dy, dx < -half / 2 ? domeL : dome);
      }
      far.rect(x - 1, base - 10 - r, 2, r, hex('#1a1c3a'));
      for (let k = 0; k < 9; k++) {
        const tx = x + Math.round(lean * k * 0.8);
        const ty = base - 10 - r - k;
        far.set(tx, ty, hex('#a5a9d9'));
        far.set(tx + 1, ty, hex('#6e72a8'));
      }
    }
    far.rect(0, 112, W, 8, hill);
    out.push({ name: 'bg_observatory_far', pc: far });
    out.push({ name: 'bg_observatory_nebula', pc: cloudStrip(W, 56, 313, hex('#a78bfa', 70), hex('#f0abfc', 60)) });
  }
  // R-14: colinas de cartulina recortada en capas (con su sombra de papel),
  // casitas dobladas, lápices gigantes clavados como árboles y un molino de
  // papel
  {
    const far = new PixelCanvas(W, 120);
    const layers: Array<[number, number, number, string, string]> = [
      [62, 9, 0.018, '#f9a8d4', '#fbcfe8'],
      [76, 7, 0.031, '#c4b5fd', '#ddd6fe'],
      [90, 6, 0.045, '#86efac', '#bbf7d0'],
    ];
    for (const [base, amp, fq, body, top] of layers) {
      const bodyC = hex(body);
      const topC = hex(top);
      const shade = mix(bodyC, hex('#000000'), 0.18);
      for (let x = 0; x < W; x++) {
        const h = base + Math.round(Math.sin(x * fq) * amp + Math.sin(x * fq * 2.7 + 1.1) * amp * 0.35);
        // Sombra de papel: el recorte proyecta un borde oscuro hacia abajo
        for (let y = h; y < 120; y++) far.set(x, y, y < h + 2 ? topC : y === h + 2 ? shade : bodyC);
      }
    }
    // Lápices clavados como árboles
    for (let i = 0; i < 9; i++) {
      const x = Math.floor(((i * 29 + 11) / 256) * W);
      const base = 92 + Math.round(Math.sin(x * 0.045) * 6);
      const hgt = 18 + Math.floor(hash2(i, 4, 77) * 12);
      const colr = [hex('#ef4444'), hex('#3b82f6'), hex('#facc15'), hex('#22c55e')][i % 4];
      far.rect(x - 1, base - hgt, 3, hgt, colr);
      far.rect(x - 1, base - hgt, 1, hgt, mix(colr, hex('#ffffff'), 0.35));
      far.set(x, base - hgt - 1, hex('#f5d0a9'));
      far.set(x - 1, base - hgt, hex('#f5d0a9'));
      far.set(x + 1, base - hgt, hex('#f5d0a9'));
      far.set(x, base - hgt - 2, hex('#334155'));
    }
    // Casitas dobladas de papel
    for (const fx of [40, 150, 214]) {
      const x = Math.floor((fx / 256) * W);
      const base = 78 + Math.round(Math.sin(x * 0.031) * 7);
      far.rect(x - 5, base - 7, 10, 7, hex('#fff7ed'));
      for (let k = 0; k <= 6; k++) far.rect(x - 6 + k, base - 7 - k, 13 - k * 2, 1, hex('#fb7185'));
      far.rect(x - 1, base - 4, 2, 4, hex('#a16207'));
      far.line(x, base - 13, x, base - 7, hex('#e11d48'));
    }
    // Molino de papel
    {
      const x = Math.floor((100 / 256) * W);
      const base = 64 + Math.round(Math.sin(x * 0.018) * 9);
      far.rect(x - 1, base - 16, 3, 16, hex('#fef3c7'));
      const blades = [hex('#f472b6'), hex('#60a5fa'), hex('#facc15'), hex('#34d399')];
      for (let k = 0; k < 4; k++) {
        const ang = (k * Math.PI) / 2 + 0.4;
        for (let d = 1; d < 7; d++) {
          far.set(x + Math.round(Math.cos(ang) * d), base - 17 + Math.round(Math.sin(ang) * d), blades[k]);
          far.set(x + Math.round(Math.cos(ang + 0.35) * d * 0.7), base - 17 + Math.round(Math.sin(ang + 0.35) * d * 0.7), blades[k]);
        }
      }
    }
    far.rect(0, 112, W, 8, hex('#86efac'));
    out.push({ name: 'bg_workshop_far', pc: far });
    out.push({ name: 'bg_workshop_clouds', pc: cloudStrip(W, 56, 414, hex('#ffffff', 235), hex('#fbcfe8', 220)) });
  }
  // R-15: dunas onduladas en capas, mesetas de arenisca, una caravana de
  // camellos en fila sobre la cresta y un reloj de arena gigante a lo lejos
  {
    const far = new PixelCanvas(W, 120);
    // Mesetas de arenisca al fondo
    for (const [cx, wd, ht] of [[30, 26, 30], [120, 18, 22], [196, 34, 36]]) {
      const x0 = Math.floor((cx / 256) * W);
      const ww = Math.floor((wd / 256) * W);
      for (let x = x0; x < x0 + ww; x++) {
        const edge = Math.min(x - x0, x0 + ww - 1 - x);
        const top = 70 - ht + (edge < 3 ? 3 - edge : 0);
        for (let y = top; y < 90; y++) far.set(x, y, y < top + 2 ? hex('#f0b47c') : (y - top) % 7 === 3 ? hex('#b86c3a') : hex('#d08a52'));
      }
    }
    // Reloj de arena gigante semienterrado
    {
      const x = Math.floor((84 / 256) * W);
      const base = 78;
      far.rect(x - 7, base - 34, 15, 2, hex('#92400e'));
      far.rect(x - 7, base - 2, 15, 2, hex('#92400e'));
      far.rect(x - 7, base - 34, 1, 34, hex('#b45309'));
      far.rect(x + 7, base - 34, 1, 34, hex('#b45309'));
      for (let y = base - 32; y < base - 2; y++) {
        const mid = base - 17;
        const half = Math.max(1, Math.round(Math.abs(y - mid) * 0.38));
        far.rect(x - half, y, half * 2 + 1, 1, hex('#e0f2fe', 200));
      }
      for (let y = base - 24; y < base - 18; y++) far.rect(x - Math.round(Math.abs(y - (base - 17)) * 0.38) + 1, y, Math.max(1, Math.round(Math.abs(y - (base - 17)) * 0.76) - 1), 1, hex('#fbbf24'));
      far.rect(x, base - 17, 1, 12, hex('#fbbf24'));
      for (let y = base - 7; y < base - 2; y++) far.rect(x - (y - (base - 8)), y, (y - (base - 8)) * 2 + 1, 1, hex('#fbbf24'));
    }
    const layers: Array<[number, number, number, string, string]> = [
      [74, 8, 0.022, '#f2b866', '#fcd9a0'],
      [88, 7, 0.034, '#e9a24e', '#f7c97f'],
      [100, 6, 0.05, '#d98b3a', '#f0b462'],
    ];
    let li = 0;
    for (const [base, amp, fq, body, top] of layers) {
      const bodyC = hex(body);
      const topC = hex(top);
      const shadeC = mix(bodyC, hex('#7c2d12'), 0.25);
      for (let x = 0; x < W; x++) {
        const h = base + Math.round(Math.sin(x * fq + li) * amp + Math.sin(x * fq * 2.3 + 0.7) * amp * 0.4);
        const slope = Math.cos(x * fq + li);
        // La cara que no da al sol queda en sombra
        for (let y = h; y < 120; y++) far.set(x, y, y < h + 1 ? topC : slope < -0.3 && y < h + 6 ? shadeC : bodyC);
      }
      li++;
    }
    // Caravana de camellos sobre la cresta del medio
    for (let i = 0; i < 4; i++) {
      const x = Math.floor((150 / 256) * W) + i * 11;
      const ground = 88 + Math.round(Math.sin(x * 0.034 + 1) * 7 + Math.sin(x * 0.034 * 2.3 + 0.7) * 2.8);
      const camel = hex('#7c3f12');
      far.rect(x, ground - 6, 7, 3, camel);
      far.rect(x + 1, ground - 8, 2, 2, camel);
      far.rect(x + 4, ground - 7, 2, 1, camel);
      far.rect(x + 7, ground - 9, 1, 4, camel);
      far.rect(x + 7, ground - 9, 2, 1, camel);
      for (const lx of [x + 1, x + 5]) far.rect(lx, ground - 3, 1, 3, camel);
      if (i === 0) far.rect(x + 2, ground - 10, 1, 2, hex('#38bdf8'));
    }
    far.rect(0, 112, W, 8, hex('#d98b3a'));
    out.push({ name: 'bg_dunes_far', pc: far });
    out.push({ name: 'bg_dunes_clouds', pc: cloudStrip(W, 56, 515, hex('#fff7ed', 220), hex('#fed7aa', 200)) });
  }
  // R-16: colinas de almohadas en capas, un castillo de almohadas con
  // ventanas encendidas, ovejas dormidas en las lomas y una escalera de nubes
  {
    const far = new PixelCanvas(W, 120);
    // Castillo de almohadas al fondo
    {
      const x0 = Math.floor((168 / 256) * W);
      const wall = hex('#8b7fd0');
      const wallL = hex('#b4a9ec');
      for (const [dx, wd, ht] of [[0, 14, 34], [14, 22, 26], [36, 12, 40]]) {
        far.rect(x0 + dx, 78 - ht, wd, ht + 12, wall);
        far.rect(x0 + dx, 78 - ht, wd, 2, wallL);
        // Almenas redondas (almohadas apiladas)
        for (let k = 0; k < wd; k += 4) far.rect(x0 + dx + k, 76 - ht, 3, 2, wallL);
      }
      for (const [wx, wy] of [[5, 54], [21, 60], [29, 60], [41, 46], [41, 56]]) {
        far.rect(x0 + wx, wy, 3, 4, hex('#fde68a'));
        far.rect(x0 + wx + 1, wy, 1, 4, hex('#fbbf24'));
      }
      // Banderín con una luna
      far.rect(x0 + 42, 30, 1, 8, hex('#e0e7ff'));
      far.rect(x0 + 43, 30, 5, 3, hex('#f472b6'));
    }
    // Escalera de nubes que sube al cielo
    for (let i = 0; i < 6; i++) {
      const x = Math.floor((40 / 256) * W) + i * 9;
      const y = 72 - i * 7;
      far.rect(x, y, 8, 2, hex('#e0e7ff', 210));
      far.rect(x + 1, y - 1, 6, 1, hex('#ffffff', 210));
    }
    const layers: Array<[number, number, number, string, string]> = [
      [78, 7, 0.028, '#6d5fb8', '#9c8fe0'],
      [92, 6, 0.04, '#5a4ca6', '#8677d1'],
      [104, 5, 0.055, '#4c3f86', '#7466b8'],
    ];
    let li = 0;
    for (const [base, amp, fq, body, top] of layers) {
      const bodyC = hex(body);
      const topC = hex(top);
      for (let x = 0; x < W; x++) {
        // Lomas redondas como almohadas, con costuras
        const h = base + Math.round(-Math.abs(Math.sin(x * fq + li * 1.7)) * amp * 1.4 + amp * 0.5);
        for (let y = h; y < 120; y++) {
          const seam = (x + y * 2 + li * 5) % 23 === 0 && y > h + 3;
          far.set(x, y, y < h + 1 ? topC : seam ? mix(bodyC, hex('#1e1b4b'), 0.3) : bodyC);
        }
      }
      li++;
    }
    // Ovejas dormidas sobre la loma del medio
    for (const sx of [70, 120, 220]) {
      const x = Math.floor((sx / 256) * W);
      const ground = 92 + Math.round(-Math.abs(Math.sin(x * 0.04 + 1.7)) * 6 * 1.4 + 3);
      for (const [dx, dy] of [[0, 0], [3, -1], [6, 0], [2, 1], [5, 1]]) far.rect(x + dx, ground - 4 + dy, 3, 3, hex('#ede9fe'));
      far.rect(x + 8, ground - 3, 2, 2, hex('#4c1d95'));
    }
    far.rect(0, 112, W, 8, hex('#4c3f86'));
    out.push({ name: 'bg_dreams_far', pc: far });
    out.push({ name: 'bg_dreams_clouds', pc: cloudStrip(W, 56, 616, hex('#e0e7ff', 170), hex('#c4b5fd', 150)) });
  }
  // R-17: la feria de noche a lo lejos: colinas oscuras, carpas a rayas con su
  // banderín, una noria iluminada, una montaña rusa y guirnaldas de bombillas
  {
    const far = new PixelCanvas(W, 120);
    const hill = hex('#1e1b4b');
    const hillL = hex('#312e81');
    for (let x = 0; x < W; x++) {
      const h = 84 + Math.round(Math.sin(x * 0.021) * 6 + Math.sin(x * 0.057 + 0.7) * 3);
      for (let y = h; y < 120; y++) far.set(x, y, y < h + 1 ? hillL : hill);
    }
    // Montaña rusa: una curva de rieles con sus pilares
    {
      const x0 = Math.floor((150 / 256) * W);
      const rail = hex('#4c1d95');
      for (let x = 0; x < 70; x++) {
        const y = 66 + Math.round(Math.sin(x * 0.09) * 12);
        far.set(x0 + x, y, hex('#a78bfa'));
        far.set(x0 + x, y + 1, rail);
        if (x % 8 === 0) far.line(x0 + x, y + 2, x0 + x, 90, rail);
      }
    }
    // Noria iluminada con sus góndolas
    {
      const cx = Math.floor((70 / 256) * W);
      const cy = 52;
      const R = 22;
      const spoke = hex('#64748b');
      for (let k = 0; k < 12; k++) {
        const ang = (k * Math.PI) / 6;
        far.line(cx, cy, cx + Math.round(Math.cos(ang) * R), cy + Math.round(Math.sin(ang) * R), spoke);
      }
      for (let a = 0; a < 120; a++) {
        const ang = (a * Math.PI * 2) / 120;
        far.set(cx + Math.round(Math.cos(ang) * R), cy + Math.round(Math.sin(ang) * R), a % 4 === 0 ? hex('#fde047') : hex('#94a3b8'));
      }
      const gond = [hex('#f472b6'), hex('#38bdf8'), hex('#facc15'), hex('#4ade80')];
      for (let k = 0; k < 8; k++) {
        const ang = (k * Math.PI) / 4 + 0.2;
        const gx = cx + Math.round(Math.cos(ang) * R);
        const gy = cy + Math.round(Math.sin(ang) * R);
        far.rect(gx - 2, gy + 1, 4, 3, gond[k % 4]);
      }
      far.line(cx, cy, cx - 10, 92, spoke);
      far.line(cx, cy, cx + 10, 92, spoke);
    }
    // Carpas a rayas con banderín
    for (const [fx, wdt, a, b] of [[20, 26, '#dc2626', '#fef3c7'], [118, 34, '#7c3aed', '#fde68a'], [215, 24, '#0891b2', '#f0f9ff']] as Array<[number, number, string, string]>) {
      const x = Math.floor((fx / 256) * W);
      const base = 88 + Math.round(Math.sin(x * 0.021) * 4);
      const hgt = Math.floor(wdt * 0.8);
      for (let y = 0; y < hgt; y++) {
        const half = Math.round((y / hgt) * (wdt / 2));
        for (let xx = x - half; xx <= x + half; xx++) far.set(xx, base - hgt + y, Math.floor((xx - x + 40) / 3) % 2 ? hex(a) : hex(b));
      }
      far.line(x, base - hgt - 6, x, base - hgt, hex('#94a3b8'));
      far.rect(x + 1, base - hgt - 6, 4, 2, hex('#facc15'));
    }
    // Guirnaldas de bombillas de colores
    const bulbs = [hex('#fde047'), hex('#f472b6'), hex('#38bdf8'), hex('#4ade80')];
    for (let seg = 0; seg < 6; seg++) {
      const xa = Math.floor((seg / 6) * W);
      const xb = Math.floor(((seg + 1) / 6) * W);
      for (let x = xa; x < xb; x++) {
        const k = (x - xa) / (xb - xa);
        const y = 78 + Math.round(Math.sin(k * Math.PI) * 6);
        far.set(x, y, hex('#334155'));
        if ((x - xa) % 6 === 3) far.set(x, y + 1, bulbs[((x / 6) | 0) % 4]);
      }
    }
    far.rect(0, 112, W, 8, hex('#14532d'));
    out.push({ name: 'bg_fireworks_far', pc: far });
    out.push({ name: 'bg_fireworks_smoke', pc: cloudStrip(W, 56, 517, hex('#64748b', 90), hex('#94a3b8', 70)) });
  }
  // R-18 Rieles del Expreso: picos nevados lejanos y, más cerca, lomas
  // verdes con un viaducto de piedra, pinos y un túnel en la ladera
  {
    const peaks = new PixelCanvas(W, 120);
    fillRidge(peaks, ridge(W, 120, 18.3, 46, 22, 3), hex('#94a3b8'), hex('#64748b'), hex('#f8fafc'));
    // Nieve en las cumbres más altas
    for (let x = 0; x < W; x++) {
      let top = 0;
      while (top < 120 && peaks.alpha(x, top) === 0) top++;
      for (let y = top; y < Math.min(120, top + 3 + Math.round(hash2(x, 3, 181) * 3)); y++) if (top < 46) peaks.set(x, y, hex('#f1f5f9'));
    }
    out.push({ name: 'bg_railway_peaks', pc: peaks });
    const hills = new PixelCanvas(W, 120);
    fillRidge(hills, ridge(W, 120, 7.7, 74, 10, 2), hex('#65a30d'), hex('#3f6212'));
    // Viaducto de piedra con arcos
    {
      const x0 = Math.floor((96 / 256) * W);
      const len = 78;
      const y0 = 64;
      const stone = hex('#8b97a6');
      const stoneD = hex('#6b7686');
      hills.rect(x0, y0, len, 5, stone);
      hills.rect(x0, y0, len, 1, hex('#b9c3cf'));
      hills.rect(x0, y0 - 1, len, 1, hex('#475569'));
      for (let k = 0; k < 6; k++) {
        const ax = x0 + 2 + k * 13;
        hills.rect(ax, y0 + 5, 3, 40, stoneD);
        hills.rect(ax + 10, y0 + 5, 3, 40, stoneD);
        for (let x = ax + 3; x < ax + 10; x++) {
          const yy = y0 + 5 + Math.round(Math.sin(((x - ax - 3) / 7) * Math.PI) * -3 + 3);
          for (let y = y0 + 5; y < yy; y++) hills.set(x, y, stone);
        }
      }
    }
    // Túnel en la ladera
    {
      const tx = Math.floor((210 / 256) * W);
      hills.disc(tx, 80, 8, hex('#57534e'));
      hills.disc(tx, 81, 6, hex('#1c1917'));
      hills.rect(tx - 6, 81, 13, 8, hex('#1c1917'));
    }
    // Pinos en la falda
    for (let i = 0; i < 30; i++) {
      const x = Math.floor((i / 30) * W + hash2(i, 1, 183) * 8);
      if (x > 92 && x < 178) continue;
      const base = 92 + Math.round(hash2(i, 2, 183) * 10);
      const hgt = 9 + Math.floor(hash2(i, 3, 183) * 8);
      for (let y = 0; y < hgt; y++) {
        const half = Math.floor((y / hgt) * 4);
        hills.rect(x - half, base - hgt + y, half * 2 + 1, 1, y % 3 === 0 ? hex('#166534') : hex('#14532d'));
      }
      hills.rect(x, base, 1, 3, hex('#422006'));
    }
    hills.rect(0, 108, W, 12, hex('#3f6212'));
    out.push({ name: 'bg_railway_hills', pc: hills });
    out.push({ name: 'bg_railway_clouds', pc: cloudStrip(W, 56, 619, hex('#ffffff', 220), hex('#cbd5e1', 200)) });
  }
  // R-19 Puerto de Mareas: el mar abierto al fondo, islotes y un faro en
  // una roca lejana (su luz gira en el renderer)
  {
    const far = new PixelCanvas(W, 120);
    const HZ = 72;
    // Islotes en el horizonte
    const isles = ridge(W, 120, 31.7, 64, 10, 2);
    for (let x = 0; x < W; x++) {
      const bump = Math.sin((x / W) * Math.PI * 6 + 1.3);
      if (bump < 0.35) continue;
      const top = Math.max(isles[x], HZ - Math.round((bump - 0.35) * 18));
      for (let y = top; y < HZ; y++) far.set(x, y, y < top + 2 ? hex('#4c5a7a') : hex('#3b4664'));
    }
    // La roca del faro y el faro (a rayas)
    const lx = Math.floor((180 / 256) * W);
    far.disc(lx, HZ + 2, 9, hex('#334155'));
    for (let y = 34; y < HZ - 4; y++) {
      const half = 2 + Math.floor((y - 34) / 14);
      far.rect(lx - half, y, half * 2 + 1, 1, Math.floor((y - 34) / 5) % 2 ? hex('#f8fafc') : hex('#dc2626'));
    }
    far.rect(lx - 3, 30, 7, 4, hex('#1e293b'));
    far.rect(lx - 2, 31, 5, 2, hex('#fde68a'));
    far.rect(lx - 2, 28, 5, 2, hex('#7f1d1d'));
    // El mar: franjas que se oscurecen hacia abajo y brillos de olas
    for (let y = HZ; y < 120; y++) {
      const k = (y - HZ) / (120 - HZ);
      const base = mix(hex('#3b5b8c'), hex('#1e3a5f'), k);
      for (let x = 0; x < W; x++) {
        const h = hash2(x >> 2, y, 401);
        far.set(x, y, h > 0.93 ? mix(base, hex('#c7d2fe'), 0.5) : base);
      }
    }
    far.rect(0, HZ, W, 1, hex('#a5b4fc'));
    out.push({ name: 'bg_tides_far', pc: far });
    out.push({ name: 'bg_tides_clouds', pc: cloudStrip(W, 56, 727, hex('#c4b5fd', 150), hex('#818cf8', 120)) });
  }
  // R-20 Bosque de las Estaciones: colinas con un bosque redondo y un molino
  // lejano. Hay una capa por estación (los árboles florecen, se ponen verdes,
  // se doran y se pelan bajo la nieve)
  {
    const SEASONS: { hill: string; hillD: string; crown: string; crownL: string; bare: boolean; snow: boolean }[] = [
      { hill: '#86c46a', hillD: '#5f9e4b', crown: '#f9a8d4', crownL: '#fce7f3', bare: false, snow: false },
      { hill: '#4d9a3c', hillD: '#3a7a2e', crown: '#2f7d32', crownL: '#55a84a', bare: false, snow: false },
      { hill: '#b5a256', hillD: '#93803c', crown: '#ea7a1c', crownL: '#fbbf24', bare: false, snow: false },
      { hill: '#e8eef6', hillD: '#c3cfdf', crown: '#5b4636', crownL: '#f8fafc', bare: true, snow: true },
    ];
    const back = ridge(W, 120, 5.3, 58, 9, 2);
    const front = ridge(W, 120, 12.9, 84, 6, 3);
    SEASONS.forEach((s, k) => {
      const far = new PixelCanvas(W, 120);
      // Colina de atrás, más pálida
      fillRidge(far, back, mix(hex(s.hill), hex('#dbeafe'), 0.45), mix(hex(s.hillD), hex('#dbeafe'), 0.45));
      // Molino de viento sobre la colina de atrás
      {
        const mx = Math.floor((70 / 256) * W);
        const my = back[mx] - 1;
        far.rect(mx - 3, my - 16, 7, 16, hex('#e7e5e4'));
        far.rect(mx - 3, my - 18, 7, 2, hex('#9a3412'));
        far.rect(mx - 1, my - 6, 3, 5, hex('#57534e'));
        for (let i = -9; i <= 9; i++) {
          far.set(mx + i, my - 14 + i, hex('#78716c'));
          far.set(mx + i, my - 14 - i, hex('#78716c'));
        }
      }
      // Árboles redondos en la colina de delante
      for (let i = 0; i < 18; i++) {
        const x = Math.floor((i / 18) * W + hash2(i, 1, 511) * 8);
        const base = front[Math.min(W - 1, x)] + 2;
        const hgt = 10 + Math.floor(hash2(i, 2, 511) * 8);
        const r = 5 + Math.floor(hash2(i, 3, 511) * 3);
        far.rect(x, base - hgt, 2, hgt, hex('#5b4636'));
        if (s.bare) {
          // Ramas peladas con nieve encima
          for (let b = 0; b < 3; b++) {
            const by = base - hgt + 2 + b * 3;
            const dir = b % 2 ? 1 : -1;
            for (let j = 1; j <= r - b; j++) far.set(x + (dir > 0 ? 1 + j : -j), by - (j >> 1), hex(s.crown));
            far.set(x + (dir > 0 ? 2 : -1), by - 1, hex(s.crownL));
          }
          far.set(x, base - hgt - 1, hex(s.crownL));
          far.set(x + 1, base - hgt - 1, hex(s.crownL));
        } else {
          far.disc(x + 1, base - hgt, r, hex(s.crown));
          far.disc(x - 1, base - hgt - 2, r - 2, hex(s.crownL));
          far.disc(x + 1, base - hgt, r - 3, hex(s.crown));
        }
      }
      fillRidge(far, front, hex(s.hill), hex(s.hillD), s.snow ? hex('#ffffff') : undefined);
      // Senderos y cercas en la ladera
      for (let x = 0; x < W; x += 9) {
        const y = front[x] + 5;
        far.rect(x, y, 1, 3, hex('#78350f'));
        if (x + 9 < W) far.rect(x, y + 1, 9, 1, hex('#a16207'));
      }
      out.push({ name: `bg_seasons_far_${k}`, pc: far });
    });
    out.push({ name: 'bg_seasons_clouds', pc: cloudStrip(W, 56, 811, hex('#ffffff', 220), hex('#e2e8f0', 190)) });
  }
  // R-21 Snow Globe Village: snowy hills with a row of little houses with lit
  // windows, a clock tower and snowy pines, all under the glass of the globe
  {
    const far = new PixelCanvas(W, 120);
    const back = ridge(W, 120, 2.1, 52, 8, 2);
    const front = ridge(W, 120, 7.7, 82, 4, 3);
    fillRidge(far, back, hex('#f1f5f9'), hex('#c7d2fe'));
    // Clock tower on the far hill
    {
      const tx = Math.floor((150 / 256) * W);
      const ty = back[tx];
      far.rect(tx - 4, ty - 26, 9, 26, hex('#a5b4fc'));
      far.rect(tx - 5, ty - 28, 11, 2, hex('#f8fafc'));
      for (let k = 0; k < 6; k++) far.rect(tx - 4 + Math.floor(k * 0.8), ty - 34 + k, 9 - Math.floor(k * 1.6), 1, hex('#818cf8'));
      far.set(tx, ty - 36, hex('#f8fafc'));
      far.disc(tx, ty - 20, 2.4, hex('#fef9c3'));
      far.set(tx, ty - 21, hex('#64748b'));
    }
    // Snowy pines between the houses
    for (let i = 0; i < 14; i++) {
      const x = Math.floor((i / 14) * W + hash2(i, 1, 913) * 10);
      const base = front[Math.min(W - 1, x)] + 1;
      const hgt = 9 + Math.floor(hash2(i, 2, 913) * 7);
      for (let k = 0; k < hgt; k++) {
        const half = Math.floor((k / hgt) * 4) + 1;
        for (let dx = -half; dx <= half; dx++) far.set(x + dx, base - hgt + k, k % 3 === 0 && Math.abs(dx) < half ? hex('#f8fafc') : hex('#3f6f6a'));
      }
    }
    // Little houses with pointed snowy roofs and warm windows
    const houseCols = ['#f472b6', '#fb923c', '#60a5fa', '#a78bfa', '#34d399'];
    for (let i = 0; i < 9; i++) {
      const x = Math.floor((i / 9) * W + 8 + hash2(i, 3, 917) * 8);
      const base = front[Math.min(W - 1, x + 4)] + 3;
      const hw = 9 + Math.floor(hash2(i, 4, 917) * 4);
      const hh = 7 + Math.floor(hash2(i, 5, 917) * 4);
      const body = hex(houseCols[i % houseCols.length]);
      far.rect(x, base - hh, hw, hh, mix(body, hex('#e0e7ff'), 0.25));
      for (let k = 0; k <= Math.ceil(hw / 2); k++) {
        far.rect(x - 1 + k, base - hh - k, hw + 2 - k * 2, 1, hex('#ffffff'));
      }
      far.rect(x + 2, base - hh + 2, 2, 2, hex('#fde68a'));
      if (hw > 10) far.rect(x + hw - 4, base - hh + 2, 2, 2, hex('#fde68a'));
      far.rect(x + Math.floor(hw / 2) - 1, base - 3, 2, 3, hex('#7c2d12'));
    }
    fillRidge(far, front, hex('#ffffff'), hex('#e0e7ff'));
    out.push({ name: 'bg_globe_far', pc: far });
    out.push({ name: 'bg_globe_clouds', pc: cloudStrip(W, 56, 929, hex('#fdf2f8', 200), hex('#e9d5ff', 170)) });
  }
  // R-22 Bamboo Peaks: tall misty peaks with a pagoda on a far summit, and a
  // nearer strip of bamboo stalks swaying out of the mist
  {
    const far = new PixelCanvas(W, 120);
    const peaks = ridge(W, 120, 3.3, 40, 26, 4);
    const hills = ridge(W, 120, 8.1, 84, 7, 3);
    fillRidge(far, peaks, hex('#a7c4b5'), hex('#bcd3c6'));
    // Pagoda on the tallest peak
    {
      let tx = 0;
      for (let x = 0; x < W; x++) if (peaks[x] < peaks[tx]) tx = x;
      const ty = peaks[tx];
      for (let k = 0; k < 3; k++) {
        const y = ty - 6 - k * 6;
        const half = 7 - k * 2;
        far.rect(tx - half + 2, y + 1, (half - 2) * 2, 5, hex('#7f9c8d'));
        far.rect(tx - half, y, half * 2, 1, hex('#5b7a6b'));
        far.set(tx - half - 1, y - 1, hex('#5b7a6b'));
        far.set(tx + half, y - 1, hex('#5b7a6b'));
      }
      far.rect(tx, ty - 26, 1, 4, hex('#5b7a6b'));
    }
    // A band of mist between the peaks and the hills
    for (let x = 0; x < W; x++) {
      for (let y = 60; y < 76; y++) {
        const a = 1 - Math.abs(y - 68) / 8;
        if (hash2(x >> 2, y, 961) < a * 0.9) far.set(x, y, hex('#e8f1ec', Math.round(150 * a)));
      }
    }
    fillRidge(far, hills, hex('#6f9a7e'), hex('#86ad92'));
    // Bamboo stalks rising from the hills
    for (let i = 0; i < 26; i++) {
      const x = Math.floor((i / 26) * W + hash2(i, 1, 967) * 8);
      const base = hills[Math.min(W - 1, x)] + 2;
      const hgt = 26 + Math.floor(hash2(i, 2, 967) * 26);
      const c0 = i % 3 === 0 ? hex('#4d7c5f') : hex('#5e8f6b');
      for (let k = 0; k < hgt; k++) {
        const sway = Math.round(Math.sin(k * 0.06 + i) * 1.2);
        far.set(x + sway, base - k, k % 9 === 0 ? hex('#3b6249') : c0);
        if (k % 9 === 4 && hash2(i, k, 971) > 0.5) {
          far.set(x + sway + 1, base - k, hex('#7fb08a'));
          far.set(x + sway + 2, base - k - 1, hex('#7fb08a'));
        }
      }
      far.set(x - 1, base - hgt + 1, hex('#7fb08a'));
      far.set(x + 1, base - hgt, hex('#7fb08a'));
    }
    out.push({ name: 'bg_bamboo_far', pc: far });
    out.push({ name: 'bg_bamboo_mist', pc: cloudStrip(W, 56, 977, hex('#f0f7f3', 200), hex('#d5e6dc', 170)) });
  }
  // R-23 Haunted Manor: dark rolling hills with bare crooked trees, a far
  // hilltop with a lone spire and rows of graves, and wisps of fog
  {
    const far = new PixelCanvas(W, 120);
    const hillsFar = ridge(W, 120, 2.7, 58, 16, 3);
    const hills = ridge(W, 120, 6.3, 86, 8, 3);
    fillRidge(far, hillsFar, hex('#2e2a4a'), hex('#38335a'));
    // A lone church spire on the highest far hill
    {
      let tx = 0;
      for (let x = 0; x < W; x++) if (hillsFar[x] < hillsFar[tx]) tx = x;
      const ty = hillsFar[tx];
      far.rect(tx - 3, ty - 12, 7, 12, hex('#25213d'));
      for (let k = 0; k < 10; k++) far.rect(tx - Math.max(0, 3 - Math.floor(k / 3)), ty - 12 - k, Math.max(1, 7 - Math.floor(k / 3) * 2), 1, hex('#25213d'));
      far.rect(tx, ty - 26, 1, 4, hex('#25213d'));
      far.rect(tx - 1, ty - 25, 3, 1, hex('#25213d'));
      far.set(tx, ty - 8, hex('#fde68a'));
    }
    // Fog between the hills
    for (let x = 0; x < W; x++) {
      for (let y = 70; y < 86; y++) {
        const a = 1 - Math.abs(y - 78) / 8;
        if (hash2(x >> 2, y, 981) < a * 0.8) far.set(x, y, hex('#a5b4fc', Math.round(70 * a)));
      }
    }
    fillRidge(far, hills, hex('#1c1a30'), hex('#25223d'));
    // Gravestones along the near hills
    for (let i = 0; i < 18; i++) {
      const x = Math.floor((i / 18) * W + hash2(i, 3, 983) * 10);
      const base = hills[Math.min(W - 1, x)];
      if (i % 3 === 0) {
        far.rect(x, base - 5, 1, 5, hex('#3b3760'));
        far.rect(x - 1, base - 4, 3, 1, hex('#3b3760'));
      } else {
        far.rect(x - 1, base - 3, 3, 3, hex('#3b3760'));
        far.set(x, base - 4, hex('#3b3760'));
      }
    }
    // Bare crooked trees
    for (let i = 0; i < 7; i++) {
      const x = Math.floor((i / 7) * W + 14 + hash2(i, 5, 987) * 20);
      const base = hills[Math.min(W - 1, x)] + 1;
      const hgt = 18 + Math.floor(hash2(i, 6, 987) * 14);
      let tx = x;
      for (let k = 0; k < hgt; k++) {
        if (k % 6 === 5) tx += hash2(i, k, 989) > 0.5 ? 1 : -1;
        far.set(tx, base - k, hex('#14121f'));
        if (k < 4) far.set(tx + 1, base - k, hex('#14121f'));
        if (k > 8 && k % 5 === 0) {
          const d = (k / 5) % 2 === 0 ? 1 : -1;
          for (let j = 1; j < 6; j++) far.set(tx + d * j, base - k - Math.floor(j / 2), hex('#14121f'));
        }
      }
    }
    out.push({ name: 'bg_manor_far', pc: far });
    out.push({ name: 'bg_manor_fog', pc: cloudStrip(W, 56, 991, hex('#c7d2fe', 110), hex('#818cf8', 80)) });
  }
  // R-24 Temple of Ages: golden dunes under a sunset, far pyramids, a line
  // of palms around an oasis and a pale heat haze
  {
    const far = new PixelCanvas(W, 120);
    const dunesFar = ridge(W, 120, 3.1, 64, 10, 2);
    const dunes = ridge(W, 120, 5.9, 90, 7, 3);
    fillRidge(far, dunesFar, hex('#e8a964'), hex('#d68f4f'));
    // Three pyramids on the far dunes, lit from the left by the low sun
    for (const [px, size] of [
      [40, 30],
      [78, 20],
      [170, 36],
    ] as Array<[number, number]>) {
      const base = dunesFar[px] + 2;
      for (let k = 0; k < size; k++) {
        const y = base - k;
        const half = size - k;
        far.rect(px - half, y, half, 1, hex('#f3c27e'));
        far.rect(px, y, half, 1, hex('#c47a3e'));
      }
      far.set(px, base - size, hex('#fde68a'));
    }
    // A far temple with columns
    {
      const tx = 122;
      const base = dunesFar[tx] + 1;
      far.rect(tx - 12, base - 14, 25, 2, hex('#d4935a'));
      far.rect(tx - 10, base - 16, 21, 2, hex('#c47a3e'));
      for (let k = -10; k <= 10; k += 4) far.rect(tx + k, base - 12, 2, 12, hex('#e2a96c'));
    }
    fillRidge(far, dunes, hex('#f0c27f'), hex('#dca361'));
    // Ripples on the near dunes
    for (let x = 0; x < W; x += 3) {
      const y = dunes[x] + 4 + Math.floor(hash2(x, 1, 1011) * 8);
      if (y < 120) far.rect(x, y, 2, 1, hex('#c98b4e'));
    }
    // Palms around a little oasis
    for (let i = 0; i < 6; i++) {
      const x = Math.floor((i / 6) * W + 20 + hash2(i, 7, 1013) * 18);
      const base = dunes[Math.min(W - 1, x)] + 1;
      const hgt = 14 + Math.floor(hash2(i, 8, 1013) * 8);
      for (let k = 0; k < hgt; k++) far.set(x + Math.floor(k / 7), base - k, hex('#6b4423'));
      const topX = x + Math.floor(hgt / 7);
      const topY = base - hgt;
      for (let j = 1; j < 7; j++) {
        far.set(topX - j, topY + Math.floor(j / 2), hex('#2f7d4a'));
        far.set(topX + j, topY + Math.floor(j / 2), hex('#2f7d4a'));
        far.set(topX - Math.floor(j / 2), topY - Math.floor(j / 3), hex('#3f9b5c'));
        far.set(topX + Math.floor(j / 2), topY - Math.floor(j / 3), hex('#3f9b5c'));
      }
    }
    out.push({ name: 'bg_temple_far', pc: far });
    out.push({ name: 'bg_temple_haze', pc: cloudStrip(W, 56, 1017, hex('#fff1d6', 120), hex('#fcd9a8', 90)) });
  }
  // R-25 Pastel Reverie: soft mint hills under a pink and lilac afternoon,
  // with things left standing in the fields: a lone door, a staircase that
  // stops in the air, a little arch, and giant daisies. Puffy clouds drift
  // above (a separate strip)
  {
    const far = new PixelCanvas(W, 120);
    const hillsFar = ridge(W, 120, 7.3, 70, 9, 2);
    const hills = ridge(W, 120, 2.7, 92, 6, 3);
    fillRidge(far, hillsFar, hex('#d8f3e6'), hex('#c3e9d6'));
    // A lone door standing in the far field, a little ajar, with sky behind
    {
      const dx = 46;
      const base = hillsFar[dx] + 1;
      far.rect(dx - 5, base - 18, 11, 18, hex('#c4b5fd'));
      far.rect(dx - 4, base - 17, 9, 17, hex('#fbcfe8'));
      far.rect(dx - 4, base - 17, 3, 17, hex('#e9d5ff'));
      far.set(dx + 2, base - 9, hex('#f9a8d4'));
    }
    // A staircase that climbs to nowhere
    {
      const sx = 120;
      const base = hillsFar[sx] + 1;
      for (let k = 0; k < 7; k++) far.rect(sx + k * 3, base - (k + 1) * 3, 3 * (7 - k), 3, k % 2 ? hex('#fde2f3') : hex('#f5d0fe'));
    }
    // A little pastel arch with nothing behind it
    {
      const ax = 196;
      const base = hillsFar[ax] + 1;
      far.rect(ax - 9, base - 14, 3, 14, hex('#bae6fd'));
      far.rect(ax + 7, base - 14, 3, 14, hex('#bae6fd'));
      for (let k = -9; k <= 9; k++) far.set(ax + k, base - 14 - Math.round(Math.sqrt(Math.max(0, 81 - k * k)) / 2), hex('#bae6fd'));
    }
    fillRidge(far, hills, hex('#bbf7d0'), hex('#a7ecc0'));
    // Giant daisies dotted on the near hills
    for (let i = 0; i < 7; i++) {
      const x = Math.floor((i / 7) * W + 12 + hash2(i, 3, 1031) * 20);
      const base = hills[Math.min(W - 1, x)] + 1;
      const hgt = 8 + Math.floor(hash2(i, 4, 1031) * 8);
      far.rect(x, base - hgt, 1, hgt, hex('#4ade80'));
      const petal = i % 3 === 0 ? hex('#ffffff') : i % 3 === 1 ? hex('#fbcfe8') : hex('#ddd6fe');
      far.rect(x - 2, base - hgt - 1, 5, 3, petal);
      far.rect(x - 1, base - hgt - 2, 3, 5, petal);
      far.set(x, base - hgt, hex('#fde047'));
    }
    // Checkerboard patches lie in the grass like picnic blankets
    for (let i = 0; i < 3; i++) {
      const x = 30 + i * 84;
      const y = hills[Math.min(W - 1, x)] + 6;
      for (let yy = 0; yy < 4; yy++) for (let xx = 0; xx < 12; xx++) if (y + yy < 120) far.set(x + xx, y + yy, (Math.floor(xx / 2) + Math.floor(yy / 2)) % 2 ? hex('#fbcfe8') : hex('#ffffff'));
    }
    out.push({ name: 'bg_reverie_far', pc: far });
    out.push({ name: 'bg_reverie_clouds', pc: cloudStrip(W, 56, 1037, hex('#ffffff', 230), hex('#fbe4f3', 210)) });
  }
  // R-34 Boomerang Savanna: far flat-topped mesas, a line of acacias and
  // a herd of giraffes against the golden grass
  {
    const far = new PixelCanvas(W, 120);
    const mesas = ridge(W, 120, 3.1, 50, 16, 2);
    for (let x = 0; x < W; x++) {
      const top = Math.round(mesas[x] / 8) * 8;
      for (let y = top; y < 120; y++) far.set(x, y, y < top + 2 ? hex('#e0a060') : hex('#c98a4b'));
    }
    const grass = ridge(W, 120, 6.3, 86, 4, 3);
    fillRidge(far, grass, hex('#e7b545'), hex('#d29b2e'));
    for (const ax of [28, 92, 150, 214]) {
      const base = grass[ax];
      far.rect(ax, base - 12, 1, 12, hex('#5b3416'));
      far.rect(ax - 7, base - 15, 15, 3, hex('#4d7c0f'));
      far.rect(ax - 5, base - 16, 11, 1, hex('#65a30d'));
    }
    for (const gx of [60, 70, 180]) {
      const base = grass[gx];
      far.rect(gx, base - 8, 5, 3, hex('#c2410c'));
      far.rect(gx + 4, base - 14, 1, 7, hex('#c2410c'));
      far.rect(gx + 4, base - 15, 2, 1, hex('#9a3412'));
      far.rect(gx, base - 5, 1, 5, hex('#9a3412'));
      far.rect(gx + 4, base - 5, 1, 5, hex('#9a3412'));
    }
    out.push({ name: 'bg_savanna_far', pc: far });
  }
  // R-35 Honeycomb Apiary: sunlit amber hills with distant giant hives and clover fields
  {
    const far = new PixelCanvas(W, 120);
    const hillsFar = ridge(W, 120, 3.7, 52, 12, 2);
    const hills = ridge(W, 120, 6.9, 82, 8, 3);
    fillRidge(far, hillsFar, hex('#f6c453'), hex('#e2a534'));
    for (const hx of [38, 124, 208]) {
      const base = hillsFar[hx] + 2;
      for (let r = 0; r < 4; r++) {
        const half = r === 0 ? 4 : r === 3 ? 6 : 7;
        far.rect(hx - half, base - 16 + r * 4, half * 2, 4, r % 2 === 0 ? hex('#d97706') : hex('#b45309'));
      }
      far.rect(hx - 2, base - 5, 4, 4, hex('#451a03'));
    }
    fillRidge(far, hills, hex('#a3c948'), hex('#65a30d'));
    for (let x = 8; x < W; x += 14) {
      const y = hills[x] + 4 + (x % 9);
      if (y < 118) far.set(x, y, x % 28 === 0 ? hex('#f472b6') : hex('#fef08a'));
    }
    out.push({ name: 'bg_apiary_far', pc: far });
  }
  // R-36 Coral Caldera: turquoise underwater arches, coral spires and rising bubble trails
  {
    const far = new PixelCanvas(W, 120);
    const reefFar = ridge(W, 120, 2.9, 58, 16, 2);
    const reef = ridge(W, 120, 5.4, 86, 10, 3);
    fillRidge(far, reefFar, hex('#0e7490'), hex('#155e75'));
    for (const cx of [32, 98, 168, 224]) {
      const base = reefFar[cx];
      far.rect(cx - 2, base - 14, 4, 14, hex('#e11d48'));
      far.rect(cx - 5, base - 10, 3, 2, hex('#fb7185'));
      far.rect(cx + 2, base - 12, 3, 2, hex('#fb7185'));
      for (let by = base - 18; by > 12; by -= 12) {
        far.set(cx + (by % 24 === 0 ? 1 : -1), by, hex('#a5f3fc', 180));
      }
    }
    fillRidge(far, reef, hex('#164e63'), hex('#083344'));
    out.push({ name: 'bg_caldera_far', pc: far });
  }
  // R-37 Prism Citadel: twilight gothic spires and glowing stained-glass lancets
  {
    const far = new PixelCanvas(W, 120);
    const roof = ridge(W, 120, 2.5, 68, 8, 2);
    fillRidge(far, roof, hex('#312e81'), hex('#1e1b4b'));
    const colors = [hex('#f43f5e'), hex('#10b981'), hex('#3b82f6')];
    for (let i = 0; i < 6; i++) {
      const sx = 20 + i * 42;
      const base = roof[Math.min(W - 1, sx)];
      far.rect(sx - 8, base - 34, 16, 36, hex('#1e1b4b'));
      far.line(sx - 8, base - 34, sx, base - 48, hex('#312e81'));
      far.line(sx + 7, base - 34, sx, base - 48, hex('#312e81'));
      far.rect(sx - 3, base - 26, 6, 16, colors[i % 3]);
      far.rect(sx - 1, base - 24, 2, 12, hex('#fef3c7', 160));
    }
    out.push({ name: 'bg_citadel_far', pc: far });
  }
  // R-38 Alchemist's Cellar: vaulted stone arches, glowing potion shelves and copper pipes
  {
    const far = new PixelCanvas(W, 120);
    for (let y = 0; y < 120; y++) {
      for (let x = 0; x < W; x++) {
        const mortar = y % 8 === 7 || ((x + (Math.floor(y / 8) % 2) * 8) % 16 === 0);
        far.set(x, y, mortar ? hex('#0f172a') : hash2(x, y, 1087) > 0.9 ? hex('#243047') : hex('#1b2436'));
      }
    }
    for (let x = 16; x < W; x += 48) {
      far.rect(x, 38, 24, 62, hex('#0b1120'));
      far.rect(x + 2, 42, 20, 2, hex('#78350f'));
      far.rect(x + 2, 62, 20, 2, hex('#78350f'));
      far.rect(x + 2, 82, 20, 2, hex('#78350f'));
      far.rect(x + 5, 48, 4, 12, hex('#34d399', 200));
      far.rect(x + 13, 50, 5, 10, hex('#a855f7', 200));
      far.rect(x + 6, 68, 5, 12, hex('#fbbf24', 190));
      far.rect(x + 14, 70, 4, 10, hex('#10b981', 200));
    }
    far.rect(0, 22, W, 3, hex('#b45309'));
    far.rect(0, 22, W, 1, hex('#fbbf24'));
    out.push({ name: 'bg_alchemy_far', pc: far });
  }
  // R-39 Yarnwick: hills of knitting, each with its own stripes, balls of wool
  // resting on them and giant needles stuck in the wool
  {
    const far = new PixelCanvas(W, 120);
    const back = ridgeLoop(W, 1.7, 56, 12, 2);
    const mid = ridgeLoop(W, 4.4, 80, 9, 3);
    const near = ridgeLoop(W, 2.2, 101, 5, 2);
    const knitHill = (h: number[], a: string, b: string): void => {
      for (let x = 0; x < W; x++) {
        for (let y = h[x]; y < 120; y++) {
          const d = y - h[x];
          const c = hex(Math.floor(d / 9) % 2 ? b : a);
          const k = x % 4;
          const v = (d + (k < 2 ? 4 - k : k + 1)) % 4;
          far.set(x, y, d < 2 ? mix(c, hex('#ffffff'), 0.4) : v === 0 ? shade(c, 0.88) : c);
        }
      }
    };
    knitHill(back, '#c9b6ea', '#bba4e2');
    for (const [x, len] of [[48, 34], [58, 28], [186, 32], [206, 28]] as Array<[number, number]>) {
      const y = back[x];
      for (let k = 0; k < len; k++) far.rect(x + Math.floor(k / 5) * (x % 4 === 0 ? 1 : -1), y - k, 2, 1, hex('#e6cfa8'));
      far.disc(x + Math.floor(len / 5) * (x % 4 === 0 ? 1 : -1), y - len, 3, hex('#d9688a'));
    }
    knitHill(mid, '#f5b8b0', '#f0a49e');
    for (const [x, r, c] of [[24, 13, '#e5686d'], [118, 17, '#4fb8ac'], [214, 12, '#f0c04a']] as Array<[number, number, string]>) {
      const y = mid[x] - r + 5;
      far.disc(x, y, r, shade(hex(c), 0.86));
      far.disc(x - 1, y - 1, r - 1, hex(c));
      for (let a = -r + 3; a < r - 1; a += 4) {
        for (let k = -r; k <= r; k++) {
          const yy = a + Math.round((k * k) / (r * 2.4));
          if (k * k + yy * yy < (r - 1) * (r - 1)) far.set(x + k, y + yy, shade(hex(c), 0.78));
        }
      }
    }
    knitHill(near, '#8fd6a0', '#7cc890');
    out.push({ name: 'bg_yarn_far', pc: far });
    out.push({ name: 'bg_yarn_clouds', pc: cloudStrip(W, 56, 2039, hex('#fffaf2', 235), hex('#f3d9e6', 210)) });
  }
  // R-40 Postmark Station: the rooftops of a town at dusk, windows lit, a
  // clock tower, and pigeons on their way
  {
    const far = new PixelCanvas(W, 120);
    for (let row = 0; row < 2; row++) {
      const wall = hex(row ? '#4a3a66' : '#7a5a86');
      const roof = hex(row ? '#382a52' : '#684a78');
      let x = row ? -6 : -14;
      for (let i = 0; x < W; i++) {
        const w = 16 + Math.floor(hash2(i, row, 2043) * 16);
        const h = (row ? 26 : 50) + Math.floor(hash2(i, row, 2047) * 22);
        const y = 120 - h;
        far.rect(x, y, w, h, wall);
        const pitch = 5 + (i % 3) * 2;
        for (let k = 0; k < pitch; k++) far.rect(x - 1 + Math.floor((k * w) / (pitch * 2)), y - k, w + 2 - Math.floor((k * w) / pitch), 1, roof);
        if (i % 2) far.rect(x + w - 6, y - pitch - 3, 3, pitch + 2, roof);
        for (let wy = y + 5; wy < 116; wy += 8) {
          for (let wx = x + 3; wx < x + w - 4; wx += 6) {
            const n = hash2(wx + 50, wy, 2053 + row);
            far.rect(wx, wy, 3, 4, n > 0.55 ? hex(n > 0.8 ? '#ffe08a' : '#ffbe6b') : roof);
          }
        }
        x += w + (i % 4 === 3 ? 3 : 0);
      }
      if (row === 0) {
        far.rect(120, 24, 18, 96, hex('#6a4c7c'));
        for (let k = 0; k < 14; k++) far.rect(119 + Math.floor(k * 0.7), 23 - k, 20 - Math.floor(k * 1.4), 1, hex('#4c3560'));
        far.disc(129, 36, 7, hex('#ffe9b8'));
        far.line(129, 36, 129, 31, hex('#4c3560'));
        far.line(129, 36, 132, 38, hex('#4c3560'));
      }
    }
    for (const [x, y] of [[30, 16], [42, 11], [54, 20], [176, 12], [190, 18], [214, 9]]) {
      far.line(x - 3, y - 2, x, y, hex('#fff3df'));
      far.line(x, y, x + 3, y - 2, hex('#fff3df'));
    }
    out.push({ name: 'bg_post_far', pc: far });
    out.push({ name: 'bg_post_clouds', pc: cloudStrip(W, 56, 2057, hex('#ffd9b8', 210), hex('#e79aa0', 190)) });
  }
  // R-41 Fossil Hollow: striped mesas, a smoking volcano, a great skeleton
  // half buried in the sand and ferns in front
  {
    const far = new PixelCanvas(W, 120);
    const strata = ['#f0b878', '#e8a566', '#dd9358', '#e8a566'];
    for (let x = 0; x < W; x++) {
      const d = Math.abs(x - 62);
      const y = d < 7 ? 26 : 26 + Math.round((d - 7) * 1.15);
      for (let k = y; k < 120; k++) far.set(x, k, hex(d < 7 && k < 30 ? '#ff8a4c' : k < y + 3 ? '#a8708a' : '#95607c'));
    }
    for (const [x, y, r] of [[62, 18, 5], [67, 11, 6], [74, 5, 5]]) far.disc(x, y, r, hex('#d9b8c4', 200));
    const mesas = ridgeLoop(W, 5.1, 58, 18, 2);
    for (let x = 0; x < W; x++) {
      // (in front of the volcano they always reach its slopes)
      const top = Math.min(Math.abs(x - 62) < 46 ? 72 : 120, Math.round(mesas[x] / 12) * 12);
      for (let y = top; y < 120; y++) far.set(x, y, y < top + 2 ? hex('#ffd9a0') : hex(strata[Math.floor(y / 5) % 4]));
    }
    // The skeleton: spine, ribs, neck and head
    const bone = hex('#fff6e2');
    const dim = hex('#d9c49c');
    for (let k = 0; k <= 60; k++) far.rect(130 + k, 82 - Math.round(Math.sin((k / 60) * Math.PI) * 13), 1, 3, k % 5 === 4 ? dim : bone);
    for (let k = 0; k < 7; k++) {
      const x = 140 + k * 6;
      const y = 84 - Math.round(Math.sin((x - 130) / 60 * Math.PI) * 13);
      for (let j = 0; j < 20; j++) far.rect(x + Math.round(Math.sin(j / 7) * 3), y + j, 2, 1, j % 6 === 5 ? dim : bone);
    }
    for (let k = 0; k < 26; k++) far.rect(190 + Math.floor(k / 2), 81 - k, 3, 1, k % 5 === 4 ? dim : bone);
    far.disc(206, 54, 6, bone);
    far.rect(208, 53, 12, 5, bone);
    far.rect(208, 57, 11, 1, dim);
    far.disc(206, 53, 1, hex('#95607c'));
    const sand = ridgeLoop(W, 3.3, 96, 5, 3);
    fillRidge(far, sand, hex('#f7cf8c'), hex('#e9b56c'));
    for (let i = 0; i < 9; i++) {
      const x = Math.floor((i / 9) * W + 8 + hash2(i, 5, 2063) * 14);
      const y = sand[Math.min(W - 1, x)] + 1;
      for (const [dx, h] of [[-7, 3], [-5, 7], [-2, 10], [2, 10], [5, 7], [7, 3]]) far.line(x, y, x + dx, y - h, hex(dx < 0 ? '#5fa860' : '#4a9152'));
    }
    out.push({ name: 'bg_fossil_far', pc: far });
    out.push({ name: 'bg_fossil_clouds', pc: cloudStrip(W, 56, 2069, hex('#fff3df', 225), hex('#f5cfa4', 200)) });
  }
  // R-33 Gearwork Foundry: a long brick hall with furnace mouths glowing
  // orange, pipes along the walls and chains hanging from the girders
  {
    const far = new PixelCanvas(W, 120);
    for (let y = 0; y < 120; y++) {
      for (let x = 0; x < W; x++) {
        const brick = (y % 6 === 5) || ((x + (Math.floor(y / 6) % 2) * 6) % 12 === 0);
        far.set(x, y, brick ? hex('#22140f') : hash2(x, y, 1041) > 0.92 ? hex('#3a241b') : hex('#2e1d16'));
      }
    }
    // Furnace mouths
    for (let x = 20; x < W; x += 64) {
      far.rect(x, 70, 22, 30, hex('#1a0e0a'));
      for (let y = 74; y < 100; y++) far.rect(x + 3, y, 16, 1, y < 82 ? hex('#fb923c') : y < 90 ? hex('#f97316') : hex('#c2410c'));
      far.rect(x + 2, 68, 18, 2, hex('#57534e'));
    }
    // Pipes and chains
    far.rect(0, 30, W, 3, hex('#7c3a14'));
    far.rect(0, 30, W, 1, hex('#c2662d'));
    for (let x = 50; x < W; x += 64) for (let y = 0; y < 60; y += 3) far.set(x + (y % 6 === 0 ? 0 : 1), y, hex('#6b7280'));
    out.push({ name: 'bg_foundry_far', pc: far });
  }
  // R-32 Shadow Playhouse: the auditorium in the dark, two tiers of gilded
  // balconies with little lamps, and rows of red seats in front
  {
    const far = new PixelCanvas(W, 120);
    // Balcony fronts with gold rails and boxes
    for (const [y0, hgt] of [
      [18, 10],
      [48, 10],
    ]) {
      for (let x = 0; x < W; x++) {
        for (let y = y0; y < y0 + hgt; y++) {
          const rail = y === y0 || y === y0 + hgt - 1;
          far.set(x, y, rail ? hex('#d4a017') : (x + y) % 9 === 0 ? hex('#7f1d1d') : hex('#5f1220'));
        }
        if (x % 32 === 0) far.rect(x, y0 - 6, 2, hgt + 6, hex('#b45309'));
      }
      for (let x = 8; x < W; x += 32) {
        far.rect(x, y0 - 4, 3, 3, hex('#fde68a'));
        far.set(x + 1, y0 - 5, hex('#fff7d6'));
      }
    }
    // Rows of seats, backs catching a little light
    for (let row = 0; row < 5; row++) {
      const y = 78 + row * 8;
      for (let x = (row % 2) * 4; x < W; x += 8) {
        far.rect(x, y, 6, 5, hex('#991b1b'));
        far.rect(x, y, 6, 1, hex('#dc2626'));
        far.rect(x + 1, y + 5, 4, 2, hex('#3f0a12'));
      }
    }
    out.push({ name: 'bg_theater_far', pc: far });
  }
  // R-31 Windmill Highlands: rolling green hills patched with fields, a line
  // of far windmills, hedgerows and a flock of sheep, and soft white clouds
  {
    const far = new PixelCanvas(W, 120);
    const hillsFar = ridge(W, 120, 4.3, 60, 12, 2);
    const hills = ridge(W, 120, 7.7, 88, 8, 3);
    fillRidge(far, hillsFar, hex('#8cc9a0'), hex('#74b48a'));
    // Far windmills on the hilltops: a tower and four sails
    for (const mx of [34, 118, 196]) {
      const base = hillsFar[mx] + 1;
      far.rect(mx - 2, base - 14, 5, 14, hex('#e7e5e4'));
      far.rect(mx + 2, base - 14, 1, 14, hex('#a8a29e'));
      far.rect(mx - 3, base - 16, 7, 2, hex('#b45309'));
      const hy = base - 15;
      for (let k = 1; k < 9; k++) {
        far.set(mx + k, hy - k, hex('#f5f5f4'));
        far.set(mx - k, hy + k, hex('#f5f5f4'));
        far.set(mx - k, hy - k, hex('#d6d3d1'));
        far.set(mx + k, hy + k, hex('#d6d3d1'));
      }
    }
    fillRidge(far, hills, hex('#6fbf5a'), hex('#4f9e45'));
    // Patchwork fields and hedgerows on the near hills
    for (let x = 0; x < W; x++) {
      const top = hills[x];
      for (let y = top + 3; y < 120; y++) {
        const band = Math.floor((y - top) / 6) + Math.floor((x + Math.floor(hash2(Math.floor(x / 40), 3, 1021) * 30)) / 40);
        if (band % 3 === 0) far.set(x, y, hex('#86c95e'));
        else if (band % 3 === 1 && (y - top) % 6 === 0) far.set(x, y, hex('#3f7f3a'));
      }
    }
    // A little flock of sheep
    for (let i = 0; i < 7; i++) {
      const x = Math.floor(60 + i * 9 + hash2(i, 5, 1023) * 6);
      const y = hills[Math.min(W - 1, x)] + 4 + Math.floor(hash2(i, 6, 1023) * 6);
      far.rect(x, y, 3, 2, hex('#f8fafc'));
      far.set(x + 3, y, hex('#3f3f46'));
    }
    out.push({ name: 'bg_highlands_far', pc: far });
    out.push({ name: 'bg_highlands_clouds', pc: cloudStrip(W, 56, 1027, hex('#ffffff', 220), hex('#dbeafe', 190)) });
  }
  // Estrellas (para cielos nocturnos)
  {
    const stars = new PixelCanvas(W, 128);
    for (let i = 0; i < 70; i++) {
      const x = Math.floor(hash2(i, 1, 41) * W);
      const y = Math.floor(hash2(i, 2, 41) * 128);
      const b = hash2(i, 3, 41);
      stars.set(x, y, b > 0.8 ? hex('#ffffff') : hex('#c8d8ff', 200));
      if (b > 0.93) {
        stars.set(x + 1, y, hex('#ffffff', 140));
        stars.set(x - 1, y, hex('#ffffff', 140));
        stars.set(x, y + 1, hex('#ffffff', 140));
        stars.set(x, y - 1, hex('#ffffff', 140));
      }
    }
    out.push({ name: 'bg_stars', pc: stars });
  }
  return out;
}
