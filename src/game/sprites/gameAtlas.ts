// ============================================================================
// Atlas completo del juego: personajes, enemigos, jefes, aldeanos, objetos,
// HUD, tiles y decoración. Se construye una sola vez al iniciar (~25 ms).
// ============================================================================

import { BOSSES, ENEMIES, HUD, NPCS, OBJECTS, PLAYER, TOOLS } from './art';
import { AtlasBuilder, fromAscii, type AtlasData } from './atlas';
import { PLAYER_PAL } from './palette';
import { buildClockArt } from './clockArt';
import { buildDecorArt } from './decor';
import { buildMusicArt } from './musicArt';
import { buildIceArt } from './iceArt';
import { buildVolcanoArt } from './volcanoArt';
import { buildMirrorArt } from './mirrorArt';
import { buildBubbleArt } from './bubbleArt';
import { buildLanternArt } from './lanternArt';
import { buildGardenArt } from './gardenArt';
import { buildObservatoryArt } from './observatoryArt';
import { buildWorkshopArt } from './workshopArt';
import { buildDunesArt } from './dunesArt';
import { buildDreamsArt } from './dreamsArt';
import { buildFireworksArt } from './fireworksArt';
import { buildRailwayArt } from './railwayArt';
import { buildTidesArt } from './tidesArt';
import { buildSeasonsArt } from './seasonsArt';
import { buildGlobeArt } from './globeArt';
import { buildBambooArt } from './bambooArt';
import { buildManorArt } from './manorArt';
import { buildTempleArt } from './templeArt';
import { buildReverieArt } from './reverieArt';
import { buildHallsArt } from './hallsArt';
import { buildCartridgeArt } from './cartridgeArt';
import { buildPlazaArt } from './plazaArt';
import { buildFairArt } from './fairArt';
import { buildFlipperArt } from './flipperArt';
import { buildHighlandsArt } from './highlandsArt';
import { buildTheaterArt } from './theaterArt';
import { buildFoundryArt } from './foundryArt';
import { buildSavannaArt } from './savannaArt';
import { buildApiaryArt } from './apiaryArt';
import { buildCalderaArt } from './calderaArt';
import { buildCitadelArt } from './citadelArt';
import { buildAlchemyArt } from './alchemyArt';
import { buildYarnArt } from './yarnArt';
import { buildPostArt } from './postArt';
import { buildOddArt } from './oddArt';
import { buildFossilArt } from './fossilArt';
import { buildRematchArt } from './rematchArt';
import { buildPowerArt } from './powerArt';
import { buildHomeArt } from './homeArt';
import { STORM_BOSSES, STORM_ENEMIES, STORM_NPCS, STORM_OBJECTS } from './stormArt';
import { buildTileArt } from './tiles';

let cached: AtlasData | null = null;

export function buildGameAtlas(): AtlasData {
  if (cached) return cached;
  const b = new AtlasBuilder();
  for (const [name, rows] of Object.entries(PLAYER)) b.addMirrored('p_' + name, fromAscii(rows, true, PLAYER_PAL));
  for (const [name, rows] of Object.entries(TOOLS)) b.addMirrored('tool_' + name, fromAscii(rows));
  for (const [name, rows] of Object.entries(ENEMIES)) b.addMirrored('e_' + name, fromAscii(rows));
  for (const [name, rows] of Object.entries(BOSSES)) b.addMirrored('b_' + name, fromAscii(rows));
  for (const [name, rows] of Object.entries(NPCS)) b.addMirrored('n_' + name, fromAscii(rows));
  for (const [name, rows] of Object.entries(OBJECTS)) {
    if (name.startsWith('fish')) b.addMirrored('o_' + name, fromAscii(rows));
    else b.add('o_' + name, fromAscii(rows));
  }
  for (const [name, rows] of Object.entries(STORM_ENEMIES)) b.addMirrored('e_' + name, fromAscii(rows));
  for (const [name, rows] of Object.entries(STORM_BOSSES)) b.addMirrored('b_' + name, fromAscii(rows));
  for (const [name, rows] of Object.entries(STORM_NPCS)) b.addMirrored('n_' + name, fromAscii(rows));
  for (const [name, rows] of Object.entries(STORM_OBJECTS)) b.add('o_' + name, fromAscii(rows));
  for (const sp of [...buildClockArt(), ...buildMusicArt(), ...buildIceArt(), ...buildVolcanoArt(), ...buildMirrorArt(), ...buildBubbleArt(), ...buildLanternArt(), ...buildGardenArt(), ...buildObservatoryArt(), ...buildWorkshopArt(), ...buildDunesArt(), ...buildDreamsArt(), ...buildFireworksArt(), ...buildRailwayArt(), ...buildTidesArt(), ...buildSeasonsArt(), ...buildGlobeArt(), ...buildBambooArt(), ...buildManorArt(), ...buildTempleArt(), ...buildReverieArt(), ...buildHallsArt(), ...buildCartridgeArt(), ...buildPlazaArt(), ...buildFairArt(), ...buildFlipperArt(), ...buildHighlandsArt(), ...buildTheaterArt(), ...buildFoundryArt(), ...buildSavannaArt(), ...buildApiaryArt(), ...buildCalderaArt(), ...buildCitadelArt(), ...buildAlchemyArt(), ...buildYarnArt(), ...buildPostArt(), ...buildFossilArt(), ...buildOddArt(), ...buildRematchArt(), ...buildPowerArt(), ...buildHomeArt()]) {
    if (sp.mirror) b.addMirrored(sp.name, sp.pc);
    else b.add(sp.name, sp.pc);
  }
  for (const [name, rows] of Object.entries(HUD)) b.add('h_' + name, fromAscii(rows));
  for (const t of buildTileArt()) b.add(t.name, t.pc);
  for (const d of buildDecorArt()) {
    if (d.name.startsWith('leviathan')) b.add('b_' + d.name, d.pc);
    else b.add(d.name, d.pc);
  }
  cached = b.build(512);
  return cached;
}
