// ============================================================================
// First steps: the short coaching of the very first game, in R-1. It shows one
// thing at a time and waits until the player does it, looking only at the input
// and at the world the client already receives. It never touches the controls.
// Who gets it is decided in `journey.ts` (`firstStepsDue`).
// ============================================================================

import type { InputState, RealmView } from './types';

export type FirstStepId = 'move' | 'jump' | 'dash' | 'slam' | 'tool' | 'shrine' | 'map';

/** A button of the touch controls, named as it is drawn there. The coaching
 *  shows the button, never where it is: the controls can be mirrored. */
export type CoachKey = 'left' | 'right' | 'up' | 'down' | 'a' | 'b' | 'x' | 'map';

export interface FirstStep {
  id: FirstStepId;
  keys: CoachKey[];
  text: string;
}

/** The saved step is an index of this list: add new ones at the end */
export const FIRST_STEPS: FirstStep[] = [
  { id: 'move', keys: ['left', 'right'], text: 'Walk with the arrows' },
  { id: 'jump', keys: ['a'], text: 'Jump. Hold it to jump higher' },
  { id: 'dash', keys: ['b'], text: 'Dash forward. It breaks blocks too' },
  { id: 'slam', keys: ['a', 'down'], text: 'Jump, then press down in the air to slam the ground' },
  { id: 'tool', keys: ['x'], text: 'Your drill digs. Every realm has its own tool here' },
  { id: 'shrine', keys: ['right'], text: 'Reach another shrine: it heals you, and you can travel back to it' },
  { id: 'map', keys: ['map'], text: 'Open the map to see the realm and travel between shrines' },
];

/** Every step stays on screen at least this long, so it can be read */
const MIN_FRAMES = 45;
/** How long "Well done!" stays */
const PRAISE_FRAMES = 50;
/** The realm's name fades out first */
const START_FRAMES = 150;
const WALK_PX = 70;

export class FirstSteps {
  index: number;
  /** Frames of "Well done!" left; the next step shows after them */
  praise = 0;
  private shown = 0;
  private wait = START_FRAMES;
  private walked = 0;
  private lastX: number | null = null;
  private hit = false;
  private mapOpened = false;

  constructor(index = 0) {
    this.index = Math.max(0, Math.min(FIRST_STEPS.length, Math.floor(index)));
  }

  get done(): boolean {
    return this.index >= FIRST_STEPS.length;
  }

  /** The step on screen, or null while there is nothing to show */
  get current(): FirstStep | null {
    return this.wait > 0 ? null : (FIRST_STEPS[this.index] ?? null);
  }

  /** The map screen stops the game: it says so itself */
  noteMapOpened(): void {
    this.mapOpened = true;
  }

  /** The coaching waits for its turn while the screen shows something else
   *  in its place: a villager's words, a wonder, a fight, a house... */
  static busy(w: RealmView): boolean {
    return w.cleared || w.talk >= 0 || w.wonder.kind > 0 || (w.home?.inside ?? -1) >= 0 || w.player.deathTimer > 0 || !!w.guardian?.active;
  }

  /** One frame of the game. Returns true when what is on screen changed. */
  update(input: InputState, w: RealmView): boolean {
    if (this.done) return false;
    if (this.wait > 0) return --this.wait === 0;
    if (this.praise > 0) {
      if (--this.praise > 0) return false;
      this.index++;
      this.shown = 0;
      this.walked = 0;
      this.lastX = null;
      this.hit = false;
      return true;
    }
    this.shown++;
    this.hit = this.hit || this.did(FIRST_STEPS[this.index].id, input, w);
    if (!this.hit || this.shown < MIN_FRAMES) return false;
    this.praise = PRAISE_FRAMES;
    return true;
  }

  private did(id: FirstStepId, input: InputState, w: RealmView): boolean {
    const p = w.player;
    switch (id) {
      case 'move': {
        if (this.lastX !== null && (input.left || input.right)) this.walked += Math.abs(p.x - this.lastX);
        this.lastX = p.x;
        return this.walked >= WALK_PX;
      }
      case 'jump':
        return input.jump && !p.onGround && p.vy < 0;
      case 'dash':
        return p.dashTimer > 0 || p.drillUp > 0;
      case 'slam':
        // Drilling upward (B + up) is the other way of breaking blocks with the body
        return p.slamming || p.drillUp > 0;
      case 'tool':
        return p.drilling > 0;
      case 'shrine':
        // The one of the starting village is already lit
        return w.shrines.filter((s) => s.active).length >= 2;
      case 'map':
        return this.mapOpened;
    }
  }
}
