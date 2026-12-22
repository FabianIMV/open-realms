// ============================================================================
// Medallas de reino (3.7): metas para completar cada reino al 100%.
//  🥉 Bronce: derrota al guardián.
//  🥈 Plata:  bronce + todas las reliquias + todos los cofres.
//  🥇 Oro:    plata + todos los secretos + la misión del aldeano + el
//             Desafío de Combate.
// ============================================================================

import { tr, trf } from '../i18n';
import type { RealmView } from './types';

export const MEDAL_ICON = ['·', '🥉', '🥈', '🥇'];
export const MEDAL_NAME = ['NO MEDAL', 'BRONZE', 'SILVER', 'GOLD'];

export interface MedalCheck {
  tier: 1 | 2 | 3;
  label: string;
  done: boolean;
}

export function medalChecks(w: RealmView): MedalCheck[] {
  const chests = w.chests.length;
  const secrets = w.secrets.length;
  const brawlDone = w.brawls.length === 0 || w.brawls.every((b) => b.won);
  return [
    { tier: 1, label: tr('Defeat the guardian'), done: w.cleared || w.guardian?.defeated === true },
    { tier: 2, label: trf('Relics {0}/{1}', Math.min(w.relics, w.relicsTotal), w.relicsTotal), done: w.relics >= w.relicsTotal },
    { tier: 2, label: trf('Chests {0}/{1}', Math.min(w.chestsOpened, chests), chests), done: w.chestsOpened >= chests },
    { tier: 3, label: trf('Secrets {0}/{1}', Math.min(w.secretsFound, secrets), secrets), done: w.secretsFound >= secrets },
    { tier: 3, label: tr("Villager's quest"), done: !w.quest || w.questState === 3 },
    { tier: 3, label: tr('Combat Challenge'), done: brawlDone },
  ];
}

/** Medalla actual del reino: 0 (ninguna) a 3 (oro). */
export function realmMedal(w: RealmView): number {
  const checks = medalChecks(w);
  let medal = 0;
  for (const tier of [1, 2, 3] as const) {
    if (checks.filter((c) => c.tier === tier).every((c) => c.done)) medal = tier;
    else break;
  }
  return medal;
}

/** 3.49: the medal after the one you have and what it still needs (null: you have the gold one). */
export function nextMedal(w: RealmView): { tier: number; missing: string[] } | null {
  const tier = realmMedal(w) + 1;
  if (tier > 3) return null;
  return { tier, missing: medalChecks(w).filter((c) => c.tier === tier && !c.done).map((c) => c.label) };
}
