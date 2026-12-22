// ============================================================================
// The journey: which realm the title screen recommends, when the first steps
// and the ending appear, and the totals of the ending. Pure functions, checked
// by `npm run verify`.
// ============================================================================

import { speciesSeen } from './bestiary';
import { REALM_COUNT, type SaveProgress } from './types';

/** First realm not beaten yet, or -1. A saved game says nothing about it:
 *  a beaten realm keeps its own too */
export function firstUnbeaten(progress: SaveProgress): number {
  for (let i = 0; i < REALM_COUNT; i++) if (!progress.realms[i]?.cleared) return i;
  return -1;
}

/** The one realm the title screen recommends: the last one played if it has a
 *  saved game, otherwise the first one not beaten yet, and with all of them
 *  beaten the last one played */
export function recommendedRealm(progress: SaveProgress, saves: boolean[]): number {
  const last = progress.lastRealmIndex;
  if (saves[last]) return last;
  const next = firstUnbeaten(progress);
  return next >= 0 ? next : last;
}

/** When the recommended realm is already beaten: the next one of the journey
 *  that is not (from there on, or from the start), or -1 */
export function nextOnJourney(progress: SaveProgress, saves: boolean[]): number {
  const rec = recommendedRealm(progress, saves);
  if (!progress.realms[rec]?.cleared) return -1;
  for (let i = rec + 1; i < REALM_COUNT; i++) if (!progress.realms[i]?.cleared) return i;
  return firstUnbeaten(progress);
}

/** What the button of a realm says: a beaten realm with a saved game shows both */
export function realmAction(progress: SaveProgress, saves: boolean[], idx: number): string {
  const beaten = !!progress.realms[idx]?.cleared;
  if (saves[idx]) return beaten ? '👑 CONTINUE' : '▶ CONTINUE';
  return beaten ? '👑 BEATEN' : '▶ PLAY';
}

export function realmsBeaten(progress: SaveProgress): number {
  let n = 0;
  for (let i = 0; i < REALM_COUNT; i++) if (progress.realms[i]?.cleared) n++;
  return n;
}

export function journeyComplete(progress: SaveProgress): boolean {
  return firstUnbeaten(progress) < 0;
}

/** The ending shows by itself only once; the title screen offers it again */
export function endingDue(progress: SaveProgress): boolean {
  return journeyComplete(progress) && !progress.seen?.ending;
}

/** Has this player done anything yet? */
export function hasPlayed(progress: SaveProgress, saves: boolean[]): boolean {
  return (
    saves.some(Boolean) ||
    progress.highScore > 0 ||
    progress.totalOrbs > 0 ||
    progress.achievements.length > 0 ||
    Object.values(progress.stats).some((n) => n > 0) ||
    Object.keys(progress.bestiary ?? {}).length > 0 ||
    Object.values(progress.realms).some((r) => r.cleared || r.medal > 0 || r.bestScore > 0 || r.bestExploredPct > 0)
  );
}

/** The first steps are for somebody who never played, and they go on where they
 *  were left until they are finished or skipped */
export function firstStepsDue(progress: SaveProgress, saves: boolean[]): boolean {
  const step = progress.seen?.firstSteps;
  if (step === 'done') return false;
  return typeof step === 'number' || !hasPlayed(progress, saves);
}

export interface JourneyTotals {
  beaten: number;
  gold: number;
  silver: number;
  bronze: number;
  fury: number;
  orbs: number;
  relics: number;
  secrets: number;
  species: number;
  achievements: number;
  highScore: number;
  /** Sum of the best time of each realm, in frames */
  bestTime: number;
}

export function journeyTotals(progress: SaveProgress): JourneyTotals {
  const t: JourneyTotals = {
    beaten: realmsBeaten(progress),
    gold: 0,
    silver: 0,
    bronze: 0,
    fury: 0,
    orbs: progress.totalOrbs,
    relics: 0,
    secrets: 0,
    species: speciesSeen(progress),
    achievements: progress.achievements.length,
    highScore: progress.highScore,
    bestTime: 0,
  };
  for (let i = 0; i < REALM_COUNT; i++) {
    const r = progress.realms[i];
    if (!r) continue;
    if (r.medal === 3) t.gold++;
    else if (r.medal === 2) t.silver++;
    else if (r.medal === 1) t.bronze++;
    if (r.fury) t.fury++;
    t.relics += r.bestRelics;
    t.secrets += r.bestSecrets;
    t.bestTime += r.bestTimeFrames ?? 0;
  }
  return t;
}

/** Frames as m:ss, or h:mm:ss from one hour on */
export function formatTime(frames: number | null): string {
  if (frames == null) return '--:--';
  const secs = Math.floor(frames / 60);
  const h = Math.floor(secs / 3600);
  const m = Math.floor(secs / 60) % 60;
  const two = (n: number): string => `${n < 10 ? '0' : ''}${n}`;
  return h > 0 ? `${h}:${two(m)}:${two(secs % 60)}` : `${m}:${two(secs % 60)}`;
}
