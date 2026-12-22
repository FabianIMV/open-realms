import { useCallback, useRef, useState } from 'react';
import { FirstSteps, type FirstStep } from '../game/firstSteps';
import type { InputState, RealmView } from '../game/types';

export interface CoachView {
  step: FirstStep;
  /** The player just did it */
  praise: boolean;
}

/** Runs the first steps next to the game loop: `tick` on every frame of the
 *  game, and `view` (what to draw) only changes when the screen does.
 *  `onStep` saves how far the player got. */
export function useFirstSteps(onStep: (step: number | 'done') => void) {
  const coach = useRef<FirstSteps | null>(null);
  const shown = useRef<CoachView | null>(null);
  const [view, setView] = useState<CoachView | null>(null);

  const show = useCallback((next: CoachView | null) => {
    if (shown.current?.step === next?.step && shown.current?.praise === next?.praise) return;
    shown.current = next;
    setView(next);
  }, []);

  /** Starts (or goes on) at a step; null when this game has no coaching */
  const begin = useCallback(
    (step: number | null) => {
      coach.current = step === null ? null : new FirstSteps(step);
      show(null);
    },
    [show]
  );

  const tick = useCallback(
    (input: InputState, world: RealmView, covered: boolean) => {
      const c = coach.current;
      if (!c) return;
      const before = c.index;
      c.update(input, world);
      if (c.index !== before) onStep(c.done ? 'done' : c.index);
      const step = c.current;
      show(step && !covered && !FirstSteps.busy(world) ? { step, praise: c.praise > 0 } : null);
      if (c.done) coach.current = null;
    },
    [onStep, show]
  );

  const noteMapOpened = useCallback(() => coach.current?.noteMapOpened(), []);

  const skip = useCallback(() => {
    coach.current = null;
    show(null);
    onStep('done');
  }, [onStep, show]);

  return { view, begin, tick, noteMapOpened, skip };
}
