// ============================================================================
// Where the touch controls are and what each finger presses. No React here, so
// `npm run verify` can check every size, both hands and the notch.
// ============================================================================

import type { InputState } from '../game/types';

export interface Spot {
  x: number;
  y: number;
  /** Radius (the D-pad: half its size) */
  r: number;
}

export interface ControlLayout {
  width: number;
  scale: number;
  leftHanded: boolean;
  dpad: Spot;
  jump: Spot;
  run: Spot;
  fire: Spot;
  spin: Spot;
  build: Spot;
  /** 3.51: the Block Magnet, only shown in R-1 */
  smash: Spot;
}

/** PAUSE and MAP, in the top left corner, on top of the controls */
export const CORNER_BUTTONS = {
  pause: { top: 6, left: 8, width: 52, height: 42 },
  map: { top: 54, left: 8, width: 52, height: 40 },
} as const;

export interface LayoutOptions {
  width: number;
  height: number;
  insets: { left: number; right: number; bottom: number };
  scale: number;
  leftHanded: boolean;
}

export function controlLayout({ width, height, insets, scale, leftHanded }: LayoutOptions): ControlLayout {
  // Left-handed: everything is worked out as always with the notch on the
  // other side, and then mirrored. The arrows keep pointing where they did.
  const inL = leftHanded ? insets.right : insets.left;
  const inR = leftHanded ? insets.left : insets.right;
  const leftMargin = Math.max(inL - 16, 12);
  const rightMargin = Math.max(inR - 14, 12);
  const bottomMargin = Math.max(insets.bottom - 10, 6);

  // Cruceta grande: más fácil de acertar arriba/abajo (enredaderas, cadenas)
  const dpadSize = Math.round(150 * scale);
  const dpad: Spot = { x: leftMargin + dpadSize * 0.5, y: height - bottomMargin - dpadSize * 0.5, r: dpadSize * 0.5 };

  const btnRadius = Math.round(29 * scale);
  const jump: Spot = {
    x: width - rightMargin - btnRadius - 2,
    y: height - bottomMargin - btnRadius - 26 * scale,
    r: btnRadius,
  };
  const run: Spot = { x: jump.x - 60 * scale, y: height - bottomMargin - btnRadius - 2, r: btnRadius };

  const auxRadius = Math.round(23 * scale);
  // Y (semilla, enredadera, eco…): bien separado arriba a la izquierda de B,
  // para no pulsarlo sin querer al hacer B + ▲ (Super Taladro) o el dash
  const spin: Spot = { x: run.x - 60 * scale, y: run.y - 88 * scale, r: auxRadius };
  const fire: Spot = { x: jump.x - 22 * scale, y: jump.y - 66 * scale, r: auxRadius };
  // Botón 🧱 construir: a la izquierda de B, con aire entre ambos
  const build: Spot = { x: run.x - 74 * scale, y: run.y + 4 * scale, r: auxRadius };

  // Block Magnet: above X and Y, away from every other thumb movement
  const smash: Spot = { x: jump.x - 71 * scale, y: fire.y - 40 * scale, r: auxRadius };

  const side = (s: Spot): Spot => (leftHanded ? { ...s, x: width - s.x } : s);
  return {
    width,
    scale,
    leftHanded,
    dpad: side(dpad),
    jump: side(jump),
    run: side(run),
    fire: side(fire),
    spin: side(spin),
    build: side(build),
    smash: side(smash),
  };
}

export const NO_BUTTONS: InputState = {
  left: false,
  right: false,
  up: false,
  down: false,
  run: false,
  jump: false,
  fire: false,
  spin: false,
  build: false,
  smash: false,
};

/** Buttons under the fingers. `prev`: what was pressed until now. `smash`: is
 *  the Block Magnet button on the screen? */
export function readTouches(l: ControlLayout, touches: ReadonlyArray<{ x: number; y: number }>, prev: InputState, smash = false): InputState {
  const next: InputState = { ...NO_BUTTONS };
  const dpadHalo = l.dpad.r * 2 * 0.92;
  const actionHalo = l.jump.r * 1.34;
  const auxHalo = l.fire.r * 1.38;

  for (const { x: tx, y: ty } of touches) {
    // Distance to the edge the D-pad is on
    if ((l.leftHanded ? l.width - tx : tx) < l.width * 0.45) {
      const dx = tx - l.dpad.x;
      const dy = ty - l.dpad.y;
      const dist = Math.hypot(dx, dy);
      if (dist <= dpadHalo && dist > 12 * l.scale) {
        // Ángulo respecto de la horizontal (0° = lados, 90° = arriba/abajo).
        // Las direcciones puras tienen sectores anchos y las diagonales uno
        // estrecho; además hay histéresis: si ya vas sólo hacia arriba, el
        // dedo puede desviarse bastante sin que se cuele izquierda/derecha.
        const a = (Math.atan2(Math.abs(dy), Math.abs(dx)) * 180) / Math.PI;
        const wasVertical = (prev.up || prev.down) && !prev.left && !prev.right;
        const wasHorizontal = (prev.left || prev.right) && !prev.up && !prev.down;
        const horizTo = wasHorizontal ? 50 : wasVertical ? 22 : 30;
        const vertFrom = wasVertical ? 36 : wasHorizontal ? 66 : 58;
        if (a < vertFrom) {
          if (dx < 0) next.left = true;
          else next.right = true;
        }
        if (a > horizTo) {
          if (dy < 0) next.up = true;
          else next.down = true;
        }
      }
      continue;
    }

    // Cada dedo pulsa un solo botón: el más cercano (relativo a su tamaño).
    // Sólo A + B se pueden pulsar juntos con un dedo entre ambos (correr y
    // saltar a la vez); X, Y y 🧱 nunca se cuelan al pulsar otro botón.
    const reach = (s: Spot, halo: number): number => Math.hypot(tx - s.x, ty - s.y) / halo;
    const jumpD = reach(l.jump, actionHalo);
    const runD = reach(l.run, actionHalo);
    const cands: Array<[keyof InputState, number]> = [
      ['jump', jumpD],
      ['run', runD],
      ['fire', reach(l.fire, auxHalo)],
      ['spin', reach(l.spin, auxHalo)],
      ['build', reach(l.build, auxHalo)],
    ];
    // Held to smash, the thumb drifts with the shaking: it takes more to let go
    if (smash) cands.push(['smash', reach(l.smash, auxHalo * (prev.smash ? 1.3 : 1))]);
    let best: keyof InputState | null = null;
    let bestD = 1;
    for (const [k, d] of cands) {
      if (d <= bestD) {
        best = k;
        bestD = d;
      }
    }
    if (best) next[best] = true;
    if ((best === 'jump' || best === 'run') && jumpD <= 1 && runD <= 1) {
      next.jump = true;
      next.run = true;
    }
  }
  return next;
}
