// ============================================================================
// Verificación del juego usando el MISMO motor Rust que corre en Expo Go
// (compilado a JS con wasm2js). Ejecutar: npm run verify
// ============================================================================

import { readFileSync, readdirSync, statSync } from 'node:fs';
import { join } from 'node:path';
import * as Engine from '../src/engine/generated/reinosEngine';
import { jsEngine } from '../src/engine/jsEngine';
import { ACHIEVEMENTS, AchievementTracker } from '../src/game/achievements';
import { BEASTS, GUARDIANS, beastInfo, beastSprite, sanitizeBestiary, speciesSeen } from '../src/game/bestiary';
import { buildGameAtlas } from '../src/game/sprites/gameAtlas';
import { buildBackgrounds } from '../src/game/sprites/backgrounds';
import { FirstSteps } from '../src/game/firstSteps';
import { endingDue, firstStepsDue, journeyComplete, journeyTotals, nextOnJourney, realmAction, recommendedRealm } from '../src/game/journey';
import { medalChecks, nextMedal, realmMedal } from '../src/game/medals';
import { WORLDS, worldOf, worldProgress, worldRealms, type WorldDef } from '../src/game/worlds';
import {
  DEFAULT_OUTFIT,
  NATURALIST_SPECIES,
  OUTFITS,
  OUTFIT_PARTS,
  outfitById,
  outfitSprite,
  outfitUnlocked,
  paintOutfit,
  resolveOutfit,
  unlockedOutfits,
} from '../src/game/outfits';
import { PLAYER } from '../src/game/sprites/art';
import { SongSynth, WavEncoder, encodeWav, renderSong } from '../src/audio/chiptune';
import { getSong } from '../src/audio/songs';
import {
  applyHomeData,
  createRealmSession,
  destroyRealmSession,
  homeProgress,
  fragmentsCollected,
  saveRealmSession,
  packInputBits,
  stepRealmSession,
  teleportRealmSession,
} from '../src/game/realmBridge';
import { DEFAULT_PROGRESS, DEFAULT_SETTINGS, decodeBackup, encodeBackup, mergeProgress, recordRealmClear, sanitizeProgress, updateHome } from '../src/storage/saveStorage';
import { MUSIC_TRACKS } from '../src/audio/trackList';
import { MEDAL_NAME } from '../src/game/medals';
import { CORNER_BUTTONS, NO_BUTTONS, controlLayout, readTouches } from '../src/controls/layout';
import { changeVolume, sanitizeSettings, settingsFromText, volumeOf } from '../src/game/settings';
import { getLang, hasTranslation, langFromLocales, setLang, tr, trf } from '../src/i18n';
import { ALL_BGM, ALL_SFX, REALM_COUNT, REALM_METAS, REALM_TILE, T, type GameEvent, type GameSettings, type InputState, type RealmRecord, type SaveProgress } from '../src/game/types';

let failures = 0;
function check(cond: boolean, msg: string): void {
  if (!cond) {
    failures++;
    console.error('  ✗ ' + msg);
  } else {
    console.log('  ✓ ' + msg);
  }
}

function input(p: Partial<InputState> = {}): InputState {
  return { left: false, right: false, up: false, down: false, jump: false, run: false, fire: false, spin: false, build: false, smash: false, ...p };
}

/**
 * Plays a guardian's fight with the buttons a player has. `bot` gets the frames
 * since the last jump and says what to press. The same buttons every time, so
 * the result never changes.
 */
function fightGuardian(s: ReturnType<typeof createRealmSession>, bot: (air: number) => Partial<InputState>, maxSecs = 240): { won: boolean; secs: number; hits: number; deaths: number; text: string } {
  const w = s.world;
  let [air, hits, deaths, hp] = [0, 0, 0, w.player.hp];
  let f = 0;
  for (; f < maxSecs * 60 && w.guardian && !w.guardian.defeated; f++) {
    const p = input(bot(air));
    air = w.player.onGround && !p.jump ? 0 : air + 1;
    stepRealmSession(s, p, 760, 360);
    if (w.player.hp < hp) hits++;
    if (w.player.hp <= 0 && hp > 0) deaths++;
    hp = w.player.hp;
  }
  const won = w.guardian?.defeated === true;
  return { won, secs: f / 60, hits, deaths, text: `${won ? 'won' : 'lost'} in ${(f / 60).toFixed(1)} s, ${hits} hits taken, ${deaths} deaths` };
}

const SFX = new Set<string>(ALL_SFX);
const BGM = new Set<string>(ALL_BGM);

console.log(`=== VERIFICACIÓN REINOS ABIERTOS 3.53 (${jsEngine.version()}) ===`);

check(jsEngine.version().startsWith('reinos-abiertos-rust '), `el motor se llama reinos-abiertos-rust (${jsEngine.version()})`);

check(REALM_COUNT === 41, '41 reinos');
for (let i = 0; i < REALM_COUNT; i++) {
  const s = createRealmSession(i, jsEngine);
  const w = s.world;
  console.log(`\n[${w.code}] ${w.name} — ${w.cols}x${w.rows} tiles`);
  check(w.cols * w.rows === w.tiles.length, 'tiles completos');
  check(w.cols >= 350, 'mundo amplio (>= 350 columnas)');
  check(
    w.fragments.length + w.beacons.length + w.rods.filter((r) => !r.arena).length === w.fragmentsNeeded,
    `${w.fragmentsNeeded} objetivos`
  );
  check(w.fishingSpots.length >= 2, `lugares de pesca (${w.fishingSpots.length})`);
  check(w.shrines.length >= 6, `>= 6 santuarios (${w.shrines.length})`);
  check(w.npcs.length >= 3 && w.npcs.some((n) => n.shop.length > 0), 'aldeanos y tienda');
  check(!/plomer/i.test(w.name + JSON.stringify(w.npcs)), 'los aldeanos hablan con Rumbo (nadie dice «plomero»)');
  check(w.chests.length >= 8, `>= 8 cofres (${w.chests.length})`);
  check(w.trials.length === 2, '2 desafíos de anillos');
  check(w.secrets.length >= 3, `>= 3 secretos (${w.secrets.length})`);
  check(w.relicsTotal >= 5, `>= 5 reliquias (${w.relicsTotal})`);
  check(w.decor.length >= 12, 'decoración del mundo');
  check(w.pickups.filter((p) => p.kind === 'super_star').length === 2, '2 Estrellas Prisma');

  const events: GameEvent[] = [];
  for (let f = 0; f < 60; f++) events.push(...stepRealmSession(s, input(), 700, 360));
  check(w.player.onGround, 'aterriza al nacer');
  check(BGM.has(w.music), `música de zona válida (${w.music})`);

  for (let f = 0; f < 240; f++) {
    const p = f % 120 < 60 ? input({ right: true, run: f % 30 === 0, jump: f % 25 < 8 }) : input({ left: true, fire: f % 9 === 0 });
    events.push(...stepRealmSession(s, p, 700, 360));
  }
  const unknown = events.filter((e) => e.type === 'sfx' && !SFX.has(e.id));
  check(unknown.length === 0, `todos los SFX existen ${unknown.map((e) => (e as { id: string }).id).join(',')}`);
  check(w.explored.some((v) => v > 0), 'niebla de guerra se despeja');

  w.shrines.forEach((sh) => (sh.active = sh.active || false));
  check(!teleportRealmSession(s, 3), 'no viaja a santuario inactivo');
  destroyRealmSession(s);
}

// Partida guiada en R-1: cofre del hongo, comprar en la tienda, hablar
{
  const s = createRealmSession(0, jsEngine);
  const w = s.world;
  for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 700, 360);
  const startX = w.player.x;
  for (let f = 0; f < 90; f++) stepRealmSession(s, input({ right: true }), 700, 360);
  check(w.player.x > startX + 150, 'R-1: el jugador camina por la aldea');
  check(w.talk >= 0 || w.npcs.some((n) => Math.abs(n.x - w.player.x) < 400), 'R-1: aldeanos cerca del inicio');
  destroyRealmSession(s);
}

// Pintura en R-2: disparar al primer faro azul
{
  const s = createRealmSession(1, jsEngine);
  const w = s.world;
  for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 700, 360);
  const before = fragmentsCollected(w);
  // Camina hacia el muelle y dispara tinta azul
  let lit = false;
  for (let f = 0; f < 900 && !lit; f++) {
    const near = Math.abs(w.beacons[0].x - w.player.x) < 120;
    stepRealmSession(s, input({ right: !near, fire: near && f % 12 === 0, jump: f % 50 === 0 && !near }), 700, 360);
    lit = w.beacons[0].lit;
  }
  check(lit && fragmentsCollected(w) === before + 1, 'R-2: la tinta azul enciende el faro del muelle');
  destroyRealmSession(s);
}

// Polaridad en R-3
{
  const s = createRealmSession(2, jsEngine);
  const w = s.world;
  for (let f = 0; f < 20; f++) stepRealmSession(s, input(), 700, 360);
  const pol = w.player.polarity;
  stepRealmSession(s, input({ spin: true }), 700, 360);
  check(w.player.polarity === -pol, 'R-3: Y invierte la polaridad');
  check(w.waterRow > 0 && w.waterRow * REALM_TILE < w.rows * REALM_TILE, 'R-3: mar abisal definido');
  destroyRealmSession(s);
}

// Construcción y misiones (nuevas en 3.1)
for (let i = 0; i < REALM_COUNT; i++) {
  const s = createRealmSession(i, jsEngine);
  const w = s.world;
  check(w.quest !== null && w.pickups.some((p) => p.kind === 'quest_item'), `${w.code}: misión de aldeano con objeto perdido`);
  if (i > 0) {
    check(w.pickups.some((p) => p.kind === 'block_crate'), `${w.code}: cajas de bloques para recoger`);
    for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 700, 360);
    // Salta y construye en el aire: el bloque aparece bajo los pies
    for (let f = 0; f < 12; f++) stepRealmSession(s, input({ jump: true }), 700, 360);
    const before = w.player.blocks;
    const evs = stepRealmSession(s, input({ build: true }), 700, 360);
    check(w.player.blocks === before - 1 && evs.some((e) => e.type === 'sfx' && e.id === 'build'), `${w.code}: construir un bloque en el aire`);
  }
  destroyRealmSession(s);
}

// R-4 Cumbres del Trueno: gancho, ráfaga, pararrayos, Titán y estrellas
{
  const s = createRealmSession(3, jsEngine);
  const w = s.world;
  check(w.realm === 'storm' && w.name === 'THUNDER PEAKS', 'R-4: Cumbres del Trueno');
  check(w.rods.filter((r) => !r.arena).length === 6 && w.rods.some((r) => r.arena), 'R-4: 6 pararrayos + 2 de la arena');
  check(w.zones.some((z) => z.kind === 'storm'), 'R-4: zonas de tormenta');
  check(w.tiles.some((t) => t === 29) && w.tiles.some((t) => t === 32), 'R-4: anillos de gancho y nubes frágiles');
  for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 700, 360);
  check(w.guardian?.kind === 'storm_titan', 'R-4: guardián Titán del Trueno');
  // Ráfaga en el aire
  for (let f = 0; f < 6; f++) stepRealmSession(s, input({ jump: true }), 700, 360);
  const evs = stepRealmSession(s, input({ spin: true }), 700, 360);
  check(evs.some((e) => e.type === 'sfx' && e.id === 'gust') && w.player.gusts === 0, 'R-4: Y lanza una ráfaga en el aire');
  // Gancho: ponte bajo un anillo (sobre suelo firme) y pulsa X
  let hooked = false;
  for (let i = 0; i < w.tiles.length && !hooked; i++) {
    if (w.tiles[i] !== 29) continue;
    const c = i % w.cols;
    const r = Math.floor(i / w.cols);
    for (const dc of [-2, 2]) {
      for (let g = r + 2; g <= r + 5 && !hooked; g++) {
        const at = (cc: number, rr: number) => w.tiles[rr * w.cols + cc];
        if (at(c + dc, g) === 0 || at(c + dc, g - 1) !== 0 || at(c + dc, g - 2) !== 0) continue;
        Engine.pe_debug(s.handle, 5, ((c + dc) << 16) | g);
        for (let f = 0; f < 10; f++) stepRealmSession(s, input(), 700, 360);
        stepRealmSession(s, input({ fire: true }), 700, 360);
        hooked = w.player.hooked;
        stepRealmSession(s, input(), 700, 360);
      }
    }
  }
  check(hooked, 'R-4: X engancha un anillo y te columpias');
  check(w.hooksUsed >= 1, 'R-4: cuenta los ganchos usados');
  destroyRealmSession(s);
}

// R-5 Relojería Eterna: detener el tiempo, eco del pasado, placas y compuertas
{
  const s = createRealmSession(4, jsEngine);
  const w = s.world;
  check(w.realm === 'clock' && w.name === 'ETERNAL CLOCKWORKS', 'R-5: Relojería Eterna');
  check(w.tiles.some((t) => t === 34) && w.tiles.some((t) => t === 35), 'R-5: placas de presión y compuertas');
  check(w.tiles.some((t) => t === 37) && w.tiles.some((t) => t === 38), 'R-5: cintas transportadoras');
  // Vista enorme para que el motor envíe todos los enemigos del reino
  for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 12000, 4000);
  check(w.guardian?.kind === 'clock_master', 'R-5: guardián Gran Relojero');
  check(
    w.enemies.some((e) => e.kind === 'pendulum') && w.enemies.some((e) => e.kind === 'cuckoo') && w.enemies.some((e) => e.kind === 'windup'),
    'R-5: péndulos, cucús y soldaditos de cuerda'
  );
  // X detiene el tiempo: los péndulos se quedan quietos
  const pend = w.enemies.find((e) => e.kind === 'pendulum')!;
  let evs = stepRealmSession(s, input({ fire: true }), 12000, 4000);
  check(evs.some((e) => e.type === 'sfx' && e.id === 'time_stop') && w.timeFreeze > 0, 'R-5: X detiene el tiempo');
  const px0 = pend.x;
  for (let f = 0; f < 40; f++) stepRealmSession(s, input(), 12000, 4000);
  const p2 = w.enemies.find((e) => e.idx === pend.idx)!;
  check(Math.abs(p2.x - px0) < 0.01, 'R-5: el péndulo se congela');
  check(w.freezesUsed === 1, 'R-5: cuenta las pausas');
  // Y: eco (vuelves 2 s atrás y tu eco queda donde estabas)
  for (let f = 0; f < 200; f++) stepRealmSession(s, input(), 700, 360);
  for (let f = 0; f < 70; f++) stepRealmSession(s, input({ right: true }), 700, 360);
  const xNow = w.player.x;
  evs = stepRealmSession(s, input({ spin: true }), 700, 360);
  check(evs.some((e) => e.type === 'sfx' && e.id === 'echo') && w.echo !== null && w.player.x < xNow - 40, 'R-5: Y crea un eco y te devuelve atrás');
  // Placa del tutorial: abre la compuerta de la columna 63
  Engine.pe_debug(s.handle, 5, (60 << 16) | 80);
  let opened = false;
  for (let f = 0; f < 6 && !opened; f++) {
    evs = stepRealmSession(s, input(), 700, 360);
    opened = evs.some((e) => e.type === 'sfx' && e.id === 'gate_open');
  }
  const gateOpen = [77, 78, 79].some((r) => w.tiles[r * w.cols + 63] === 36);
  check(opened && gateOpen && w.platesDown.length >= 2, 'R-5: pisar la placa abre la compuerta');
  destroyRealmSession(s);
}

// R-6 Sinfonía Celeste: bloques del compás, notas, tambores, piano y campanas
{
  const s = createRealmSession(5, jsEngine);
  const w = s.world;
  check(w.realm === 'music' && w.name === 'CELESTIAL SYMPHONY', 'R-6: Sinfonía Celeste');
  check(w.tiles.some((t) => t === 39) && w.tiles.some((t) => t === 42), 'R-6: bloques rojos y azules del compás');
  check(w.tiles.some((t) => t === 43) && w.tiles.some((t) => t === 45), 'R-6: tambores y teclado gigante');
  check(w.tiles.some((t) => t === 46) && (w.bellsTotal ?? 0) >= 4, `R-6: campanas del reino (${w.bellsTotal})`);
  for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 12000, 4000);
  check(w.guardian?.kind === 'maestro', 'R-6: guardián Maestro Sinfónico');
  check(w.enemies.some((e) => e.kind === 'note_hopper') && w.enemies.some((e) => e.kind === 'cymbal'), 'R-6: corcheas saltarinas y platillos');
  // Y: el metrónomo cambia el compás
  const phase0 = w.beatPhase;
  let evs = stepRealmSession(s, input({ spin: true }), 700, 360);
  check(evs.some((e) => e.type === 'sfx' && e.id === 'metronome') && w.beatPhase !== phase0, 'R-6: Y (metrónomo) cambia el compás');
  check(w.metroUsed === 1, 'R-6: cuenta los metrónomos');
  // El compás cambia solo cada 2 segundos
  const phase1 = w.beatPhase;
  let flipped = false;
  for (let f = 0; f < 130 && !flipped; f++) {
    stepRealmSession(s, input(), 700, 360);
    flipped = w.beatPhase !== phase1;
  }
  check(flipped, 'R-6: el compás cambia solo cada 2 s');
  // X: lanza una nota
  for (let f = 0; f < 20; f++) stepRealmSession(s, input(), 700, 360);
  evs = stepRealmSession(s, input({ fire: true }), 700, 360);
  check(evs.some((e) => e.type === 'sfx' && e.id === 'note') && w.projectiles.some((p) => p.kind === 'note'), 'R-6: X lanza una nota');
  // Tambor de la plaza: rebote altísimo
  Engine.pe_debug(s.handle, 5, (34 << 16) | 79);
  let drum = false;
  for (let f = 0; f < 40 && !drum; f++) {
    evs = stepRealmSession(s, input(), 700, 360);
    drum = evs.some((e) => e.type === 'sfx' && e.id === 'drum');
  }
  check(drum && w.player.vy < -10, 'R-6: el tambor te lanza por los aires');
  // Teclado gigante: cada tecla suena
  Engine.pe_debug(s.handle, 5, (64 << 16) | 79);
  const notes: string[] = [];
  for (let f = 0; f < 80; f++) {
    w.player.invuln = 99;
    evs = stepRealmSession(s, input({ right: true }), 700, 360);
    for (const e of evs) if (e.type === 'sfx' && e.id.startsWith('piano_')) notes.push(e.id);
  }
  check(new Set(notes).size >= 3 && (w.pianoNotes ?? 0) >= 3, `R-6: el piano gigante toca notas (${notes.length})`);
  destroyRealmSession(s);
}

// R-7 Glaciar Aurora: hielo que resbala, congelar el agua, fuego y braseros
{
  const s = createRealmSession(6, jsEngine);
  const w = s.world;
  check(w.realm === 'ice' && w.name === 'AURORA GLACIER', 'R-7: Glaciar Aurora');
  check(w.tiles.some((t) => t === 47) && w.tiles.some((t) => t === 48), 'R-7: hielo y nieve');
  check(w.tiles.some((t) => t === 50) && w.tiles.some((t) => t === 51), 'R-7: muros de hielo y braseros');
  check((w.bellsTotal ?? 0) >= 6, `R-7: braseros del glaciar (${w.bellsTotal})`);
  for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 12000, 4000);
  check(w.guardian?.kind === 'yeti', 'R-7: guardián Yeti Glacial');
  check(
    w.enemies.some((e) => e.kind === 'penguin') && w.enemies.some((e) => e.kind === 'snowman') && w.enemies.some((e) => e.kind === 'icicle'),
    'R-7: pingüinos, muñecos de nieve y carámbanos'
  );
  // X: esquirla de hielo que congela el lago (desde la punta del primer témpano)
  Engine.pe_debug(s.handle, 5, (73 << 16) | 79);
  for (let f = 0; f < 10; f++) stepRealmSession(s, input(), 700, 360);
  stepRealmSession(s, input({ right: true }), 700, 360);
  let evs = stepRealmSession(s, input({ fire: true }), 700, 360);
  check(evs.some((e) => e.type === 'sfx' && e.id === 'ice_shot'), 'R-7: X lanza una esquirla de hielo');
  let froze = false;
  for (let f = 0; f < 80 && !froze; f++) {
    w.player.invuln = 99;
    froze = stepRealmSession(s, input(), 700, 360).some((e) => e.type === 'sfx' && e.id === 'freeze');
  }
  const frozenCells = Array.from({ length: 14 }, (_, k) => w.tiles[80 * w.cols + 74 + k]).filter((t) => t === 49).length;
  check(froze && frozenCells >= 5 && (w.frozenMade ?? 0) >= 5, `R-7: el agua se congela en un puente (${frozenCells})`);
  // Y: llamarada que derrite la cascada congelada de la aldea
  Engine.pe_debug(s.handle, 5, (53 << 16) | 79);
  for (let f = 0; f < 10; f++) stepRealmSession(s, input(), 700, 360);
  stepRealmSession(s, input({ right: true }), 700, 360);
  for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 700, 360);
  evs = stepRealmSession(s, input({ spin: true }), 700, 360);
  check(evs.some((e) => e.type === 'sfx' && e.id === 'flame') && w.tiles[79 * w.cols + 55] === 0, 'R-7: Y lanza fuego y derrite el muro de hielo');
  // Brasero de la aldea
  Engine.pe_debug(s.handle, 5, (23 << 16) | 79);
  for (let f = 0; f < 10; f++) stepRealmSession(s, input(), 700, 360);
  stepRealmSession(s, input({ right: true }), 700, 360);
  for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 700, 360);
  evs = stepRealmSession(s, input({ spin: true }), 700, 360);
  check(evs.some((e) => e.type === 'sfx' && e.id === 'brazier') && w.bellsRung === 1, 'R-7: el fuego enciende el brasero');
  destroyRealmSession(s);
}

// R-8 Forja de Magma: Lanza de Magma (X) y Erupción (Y)
{
  const s = createRealmSession(7, jsEngine);
  const w = s.world;
  check(w.realm === 'volcano' && w.name === 'MAGMA FORGE', 'R-8: Forja de Magma');
  for (let f = 0; f < 20; f++) stepRealmSession(s, input(), 700, 360);
  const y0 = w.player.y;
  let evs = stepRealmSession(s, input({ spin: true }), 700, 360);
  check(evs.some((e) => e.type === 'sfx' && e.id === 'flame') && w.player.vy < -8, 'R-8: Y desata la Erupción hacia arriba');
  for (let f = 0; f < 10; f++) stepRealmSession(s, input(), 700, 360);
  check(w.player.y < y0 - 20, 'R-8: la Erupción eleva al jugador');
  evs = stepRealmSession(s, input({ fire: true }), 700, 360);
  check(evs.some((e) => e.type === 'sfx' && e.id === 'flame'), 'R-8: X lanza Magma');
  destroyRealmSession(s);
}

// R-8 Forja de Magma (3.10): lava, salamandras, el Coloso de Magma y su música
{
  const s = createRealmSession(7, jsEngine);
  const w = s.world;
  const lava = w.tiles.filter((t) => t === T.LAVA).length;
  check(lava >= 30, `R-8: ríos y pozos de lava (${lava} casillas)`);
  for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 12000, 4000);
  check(w.guardian?.kind === 'magma_colossus' && w.guardian.name === 'MAGMA COLOSSUS', 'R-8: guardián Coloso de Magma');
  check(w.enemies.filter((e) => e.kind === 'salamander').length >= 4, 'R-8: salamandras');
  check(w.music === 'forge', `R-8: suena "Yunque de Magma" (${w.music})`);
  // La lava quema y te devuelve al suelo seguro
  const hp0 = w.player.hp;
  Engine.pe_debug(s.handle, 5, (77 << 16) | 84);
  for (let f = 0; f < 3; f++) stepRealmSession(s, input(), 700, 360);
  check(w.player.hp < hp0 && w.player.y + w.player.h <= 80 * REALM_TILE + 1, 'R-8: la lava quema y te devuelve al suelo seguro');
  // La salamandra escupe magma
  Engine.pe_debug(s.handle, 5, (284 << 16) | 80);
  let spat = false;
  for (let f = 0; f < 260 && !spat; f++) {
    stepRealmSession(s, input(), 700, 360);
    spat = w.projectiles.some((p) => p.kind === 'magma');
  }
  check(spat, 'R-8: la salamandra escupe bolas de magma');
  // El Coloso sólo cae si lo golpeas con una Erupción mientras salta
  Engine.pe_debug(s.handle, 3, 0);
  for (let f = 0; f < 5; f++) stepRealmSession(s, input(), 700, 360);
  check(!!w.guardian?.active, 'R-8: el Coloso despierta');
  let knocked = false;
  for (let f = 0; f < 900 && !knocked; f++) {
    const g = w.guardian!;
    if (g.state === 1 && g.stun === 0) {
      Engine.pe_debug(s.handle, 5, (Math.floor((g.x + g.w / 2) / REALM_TILE) << 16) | 80);
      stepRealmSession(s, input(), 700, 360);
      stepRealmSession(s, input({ spin: true }), 700, 360);
      knocked = (w.guardian?.stun ?? 0) > 0;
      for (let k = 0; k < 4; k++) stepRealmSession(s, input(), 700, 360);
    } else {
      stepRealmSession(s, input(), 700, 360);
    }
  }
  check(knocked && w.knockdowns >= 1 && w.eruptions >= 1, `R-8: la Erupción derriba al Coloso en el aire (${w.knockdowns})`);
  const tracker = new AchievementTracker();
  const prog = {
    highScore: 0,
    totalOrbs: 0,
    lastRealmIndex: 7,
    realms: {},
    achievements: [] as string[],
    stats: { chests: 0, blocks: 0, buys: 0, quests: 0, bosses: 0, rings: 0, fish: 0, goldenFish: 0, stars: 0, hooks: 0, freezes: 0, echoOpens: 0, pianoNotes: 0, frozen: 0, eruptions: 0, starKills: 0, goldenKills: 0, brawls: 0, drills: 0, veins: 0, gems: 0, warps: 0, reflects: 0 },
  };
  const { unlocked } = tracker.update(w, prog);
  check(unlocked.some((a) => a.id === 'derribo'), 'R-8: logro "Derribo de altura"');
  destroyRealmSession(s);
}

// R-9 Palacio de los Espejos (3.12): portales Sol y Luna sobre el azogue
{
  const s = createRealmSession(8, jsEngine);
  const w = s.world;
  check(w.realm === 'mirror' && w.name === 'PALACE OF MIRRORS', 'R-9: Palacio de los Espejos');
  const panes = w.tiles.filter((t) => t === T.MIRROR).length;
  check(panes >= 60, `R-9: paneles de azogue (${panes} casillas)`);
  for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 12000, 4000);
  check(w.guardian?.kind === 'glass_harlequin' && w.guardian.name === 'GLASS HARLEQUIN', 'R-9: guardián Arlequín de Cristal');
  check(w.enemies.filter((e) => e.kind === 'mimic').length >= 4, 'R-9: mímicos');
  check(w.enemies.filter((e) => e.kind === 'prism').length >= 4, 'R-9: prismas');
  check(w.music === 'mirror' && BGM.has('mirror'), `R-9: suena "Reflejos de Azogue" (${w.music})`);
  const tracker = new AchievementTracker();
  tracker.begin(w);
  // Tutorial de la plaza: Sol en diagonal a la columna, Luna en el espejo de la plaza
  Engine.pe_debug(s.handle, 5, (42 << 16) | 80);
  for (let f = 0; f < 4; f++) stepRealmSession(s, input(), 700, 360);
  stepRealmSession(s, input({ up: true, right: true }), 700, 360);
  check(w.mirrorGuide != null, 'R-9: la mira marca el panel de azogue');
  let evs = stepRealmSession(s, input({ up: true, right: true, fire: true }), 700, 360);
  check(evs.some((e) => e.type === 'sfx' && e.id === 'mirror') && !!w.mirrors[0] && w.mirrors[0][0] === 55 && w.mirrors[0][2] === -1, 'R-9: X abre el espejo Sol en la columna');
  Engine.pe_debug(s.handle, 5, (42 << 16) | 80);
  for (let f = 0; f < 4; f++) stepRealmSession(s, input(), 700, 360);
  stepRealmSession(s, input({ left: true, spin: true }), 700, 360);
  const luna = w.mirrors[1];
  check(!!luna && luna[0] === 39 && luna[1] === 79 && luna[2] === 1, 'R-9: Y abre el espejo Luna en la plaza');
  let warped = false;
  for (let f = 0; f < 40; f++) {
    evs = stepRealmSession(s, input({ left: true }), 700, 360);
    warped = warped || evs.some((e) => e.type === 'sfx' && e.id === 'warp');
  }
  for (let f = 0; f < 40; f++) stepRealmSession(s, input(), 700, 360);
  check(warped && w.warps >= 1, 'R-9: cruzas el espejo');
  check(w.player.onGround && w.player.y + w.player.h <= 75 * REALM_TILE + 1, 'R-9: sales sobre la Torre del Primer Reflejo');
  const prog = {
    highScore: 0,
    totalOrbs: 0,
    lastRealmIndex: 8,
    realms: {},
    achievements: [] as string[],
    stats: { chests: 0, blocks: 0, buys: 0, quests: 0, bosses: 0, rings: 0, fish: 0, goldenFish: 0, stars: 0, hooks: 0, freezes: 0, echoOpens: 0, pianoNotes: 0, frozen: 0, eruptions: 0, starKills: 0, goldenKills: 0, brawls: 0, drills: 0, veins: 0, gems: 0, warps: 0, reflects: 0 },
  };
  const { unlocked } = tracker.update(w, prog);
  check(unlocked.some((a) => a.id === 'otro_lado'), 'R-9: logro "Al otro lado"');
  // Los prismas disparan luz hostil (color 0 en la vista)
  Engine.pe_debug(s.handle, 5, (168 << 16) | 80);
  let lit = false;
  for (let f = 0; f < 420 && !lit; f++) {
    w.player.invuln = 99;
    stepRealmSession(s, input(), 700, 360);
    lit = w.projectiles.some((p) => p.kind === 'light' && p.color === 0);
  }
  check(lit, 'R-9: los prismas disparan rayos de luz');
  // El Arlequín no recibe daño si no está aturdido por su propia luz
  Engine.pe_debug(s.handle, 3, 0);
  for (let f = 0; f < 5; f++) stepRealmSession(s, input(), 700, 360);
  check(!!w.guardian?.active, 'R-9: el Arlequín despierta');
  let beam = false;
  for (let f = 0; f < 600 && !beam; f++) {
    w.player.invuln = 99;
    stepRealmSession(s, input(), 700, 360);
    beam = w.projectiles.some((p) => p.kind === 'light' && p.color === 0);
  }
  check(beam, 'R-9: el Arlequín dispara su rayo');
  destroyRealmSession(s);
}

// R-10 Laguna de Pompas (3.13): pompas, burbujeros, burbuja y la Ballena de Espuma
{
  const s = createRealmSession(9, jsEngine);
  const w = s.world;
  check(w.realm === 'bubble' && w.name === 'BUBBLE LAGOON' && w.code === 'R-10', 'R-10: Laguna de Pompas');
  const soap = w.tiles.filter((t) => t === T.SOAP).length;
  const vents = w.tiles.filter((t) => t === T.VENT).length;
  check(soap >= 20, `R-10: pisos de jabón (${soap} casillas)`);
  check(vents >= 8, `R-10: burbujeros (${vents})`);
  for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 12000, 4000);
  check(w.guardian?.kind === 'foam_whale' && w.guardian.name === 'FOAM WHALE', 'R-10: guardiana Ballena de Espuma');
  check(w.enemies.filter((e) => e.kind === 'urchin').length >= 4, 'R-10: erizos de espuma');
  check(w.enemies.filter((e) => e.kind === 'bubble_fish').length >= 4, 'R-10: peces pomperos');
  check(w.music === 'bubble' && BGM.has('bubble'), `R-10: suena "Pompas al Sol" (${w.music})`);
  const tracker = new AchievementTracker();
  tracker.begin(w);
  // El burbujero del Mirador te sube en su pompa hasta la repisa
  Engine.pe_debug(s.handle, 5, (46 << 16) | 80);
  for (let f = 0; f < 4; f++) stepRealmSession(s, input(), 700, 360);
  const foot0 = (w.player.y + w.player.h) / REALM_TILE;
  let rode = false;
  let best = foot0;
  let vented = false;
  for (let f = 0; f < 420; f++) {
    const evs = stepRealmSession(s, input(), 700, 360);
    vented = vented || evs.some((e) => e.type === 'sfx' && e.id === 'vent');
    rode = rode || w.riding >= 0;
    best = Math.min(best, (w.player.y + w.player.h) / REALM_TILE);
  }
  check(vented && w.pompas.some((p) => p[1] === 2), 'R-10: el burbujero suelta pompas');
  check(rode && w.rides >= 1, 'R-10: vas montado en la pompa del burbujero');
  check(foot0 - best > 6, `R-10: la pompa te sube (${(foot0 - best).toFixed(1)} casillas)`);
  const prog = {
    highScore: 0,
    totalOrbs: 0,
    lastRealmIndex: 9,
    realms: {},
    achievements: [] as string[],
    stats: { chests: 0, blocks: 0, buys: 0, quests: 0, bosses: 0, rings: 0, fish: 0, goldenFish: 0, stars: 0, hooks: 0, freezes: 0, echoOpens: 0, pianoNotes: 0, frozen: 0, eruptions: 0, starKills: 0, goldenKills: 0, brawls: 0, drills: 0, veins: 0, gems: 0, warps: 0, reflects: 0, traps: 0, rides: 0 },
  };
  const { unlocked } = tracker.update(w, prog);
  check(unlocked.some((a) => a.id === 'en_pompa'), 'R-10: logro "Pasajero de espuma"');
  // X sopla una pompa que sale volando hacia adelante
  Engine.pe_debug(s.handle, 5, (226 << 16) | 80);
  for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 700, 360);
  stepRealmSession(s, input({ right: true }), 700, 360);
  for (let f = 0; f < 20; f++) stepRealmSession(s, input(), 700, 360);
  let evs = stepRealmSession(s, input({ fire: true }), 700, 360);
  const shot = w.pompas.find((p) => p[1] === 0);
  check(evs.some((e) => e.type === 'sfx' && e.id === 'bubble_blow') && !!shot && shot[2] > w.player.x, 'R-10: X sopla una pompa');
  // Y en el aire: la burbuja te envuelve y te eleva; solo una por salto
  for (let f = 0; f < 60; f++) stepRealmSession(s, input(), 700, 360);
  stepRealmSession(s, input({ jump: true }), 700, 360);
  for (let f = 0; f < 6; f++) stepRealmSession(s, input({ jump: true }), 700, 360);
  evs = stepRealmSession(s, input({ spin: true }), 700, 360);
  check(evs.some((e) => e.type === 'sfx' && e.id === 'float') && w.floatTimer > 0 && !w.floatForced, 'R-10: Y te envuelve en tu burbuja');
  const fy = w.player.y;
  for (let f = 0; f < 30; f++) stepRealmSession(s, input({ spin: f === 0 }), 700, 360);
  check(w.player.y < fy, 'R-10: la burbuja te eleva');
  for (let f = 0; f < 120 && w.floatTimer > 0; f++) stepRealmSession(s, input(), 700, 360);
  check(w.floatSpent && !w.player.onGround, 'R-10: una burbuja por salto');
  for (let f = 0; f < 120; f++) stepRealmSession(s, input(), 700, 360);
  check(w.player.onGround && !w.floatSpent, 'R-10: al tocar el suelo se recarga');
  // La Ballena de Espuma nada en lo alto y suelta gotas de espuma
  Engine.pe_debug(s.handle, 3, 0);
  for (let f = 0; f < 5; f++) stepRealmSession(s, input(), 700, 360);
  check(!!w.guardian?.active, 'R-10: la Ballena despierta');
  let foam = false;
  let dove = false;
  const gy0 = w.guardian?.y ?? 0;
  for (let f = 0; f < 900 && !(foam && dove); f++) {
    stepRealmSession(s, input(), 700, 360);
    foam = foam || w.projectiles.some((p) => p.kind === 'foam');
    dove = dove || (w.guardian?.state === 2 && (w.guardian?.y ?? 0) > gy0 + REALM_TILE * 3);
  }
  check(foam, 'R-10: la Ballena suelta espuma');
  check(dove, 'R-10: la Ballena pica y su lomo queda a tu alcance');
  destroyRealmSession(s);
}

// R-11 Bosque de Faroles (3.14): faroles, puentes de luz, muros de sombra,
// destello y el Búho Eclipse
{
  const s = createRealmSession(10, jsEngine);
  const w = s.world;
  check(w.realm === 'lantern' && w.name === 'LANTERN WOODS' && w.code === 'R-11', 'R-11: Bosque de Faroles');
  const lumenOff = w.tiles.filter((t) => t === T.LUMEN_OFF).length;
  const umbra = w.tiles.filter((t) => t === T.UMBRA).length;
  check(lumenOff >= 40, `R-11: bloques de luz apagados (${lumenOff})`);
  check(umbra >= 20, `R-11: muros de sombra (${umbra})`);
  check(!w.tiles.some((t) => t === T.LUMEN || t === T.UMBRA_OFF), 'R-11: sin faroles el bosque empieza a oscuras');
  for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 12000, 4000);
  check(w.guardian?.kind === 'eclipse_owl' && w.guardian.name === 'ECLIPSE OWL', 'R-11: guardián Búho Eclipse');
  check(w.enemies.filter((e) => e.kind === 'moth').length >= 5, 'R-11: polillas');
  check(w.enemies.filter((e) => e.kind === 'shadeling').length >= 6, 'R-11: sombríos');
  check(w.music === 'lantern' && BGM.has('lantern'), `R-11: suena "Faroles en la Niebla" (${w.music})`);
  const settle = () => {
    for (let f = 0; f < 200 && w.faroles.some((fa) => fa[3] === 0); f++) stepRealmSession(s, input(), 700, 360);
  };
  const tracker = new AchievementTracker();
  tracker.begin(w);
  // X lanza un farol en arco que se queda encendido en el suelo
  Engine.pe_debug(s.handle, 5, (30 << 16) | 80);
  for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 700, 360);
  stepRealmSession(s, input({ right: true }), 700, 360);
  for (let f = 0; f < 20; f++) stepRealmSession(s, input(), 700, 360);
  let evs = stepRealmSession(s, input({ fire: true }), 700, 360);
  check(evs.some((e) => e.type === 'sfx' && e.id === 'farol_throw') && w.faroles.length === 1 && w.farolesThrown === 1, 'R-11: X lanza un farol');
  settle();
  const fa = w.faroles[0];
  check(!!fa && fa[3] === 1 && fa[1] > w.player.x + 3 * REALM_TILE, 'R-11: el farol cae encendido unas casillas adelante');
  // Con dos faroles en juego, el tercero reemplaza al más antiguo
  for (let k = 0; k < 2; k++) {
    for (let f = 0; f < 20; f++) stepRealmSession(s, input(), 700, 360);
    stepRealmSession(s, input({ fire: true }), 700, 360);
  }
  check(w.faroles.length === 2 && w.farolesThrown === 3, 'R-11: hasta dos faroles a la vez');
  // El Puente de Luz: un farol enciende los bloques y puedes caminar sobre ellos
  let c0 = -1;
  for (let c = 0; c < w.cols && c0 < 0; c++) if (w.tiles[80 * w.cols + c] === T.LUMEN_OFF) c0 = c;
  Engine.pe_debug(s.handle, 5, ((c0 - 2) << 16) | 80);
  for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 700, 360);
  stepRealmSession(s, input({ right: true }), 700, 360);
  for (let f = 0; f < 10; f++) stepRealmSession(s, input(), 700, 360);
  let lit = false;
  evs = stepRealmSession(s, input({ fire: true }), 700, 360);
  for (let f = 0; f < 120; f++) {
    evs.push(...stepRealmSession(s, input(), 700, 360));
    lit = lit || evs.some((e) => e.type === 'sfx' && e.id === 'lumen');
  }
  const litNow = w.tiles.filter((t) => t === T.LUMEN).length;
  check(lit && litNow >= 4, `R-11: el farol enciende el puente de luz (${litNow} bloques)`);
  for (let f = 0; f < 40 && !(w.player.onGround && (w.player.x + w.player.w / 2) / REALM_TILE > c0 + 1); f++) {
    stepRealmSession(s, input({ right: true }), 700, 360);
  }
  for (let f = 0; f < 6; f++) stepRealmSession(s, input(), 700, 360);
  check(w.player.onGround && (w.player.y + w.player.h) / REALM_TILE <= 80.05, 'R-11: caminas sobre la luz');
  const prog = {
    highScore: 0,
    totalOrbs: 0,
    lastRealmIndex: 10,
    realms: {},
    achievements: [] as string[],
    stats: { chests: 0, blocks: 0, buys: 0, quests: 0, bosses: 0, rings: 0, fish: 0, goldenFish: 0, stars: 0, hooks: 0, freezes: 0, echoOpens: 0, pianoNotes: 0, frozen: 0, eruptions: 0, starKills: 0, goldenKills: 0, brawls: 0, drills: 0, veins: 0, gems: 0, warps: 0, reflects: 0, traps: 0, rides: 0, faroles: 0, shades: 0, cookies: 0, crushes: 0, flipped: 0, meteors: 0, papers: 0, origami: 0, powder: 0, launches: 0 },
  };
  const { unlocked } = tracker.update(w, prog);
  check(unlocked.some((a) => a.id === 'puente_luz'), 'R-11: logro "Camino de luz"');
  // Y: destello que alumbra a tu alrededor (con enfriamiento)
  Engine.pe_debug(s.handle, 5, (8 << 16) | 80);
  for (let f = 0; f < 200; f++) stepRealmSession(s, input(), 700, 360);
  evs = stepRealmSession(s, input({ spin: true }), 700, 360);
  check(evs.some((e) => e.type === 'sfx' && e.id === 'flash') && w.flashTimer > 0 && w.flashCool > 0, 'R-11: Y lanza un destello');
  // Muro de sombra del Gran Árbol: sólido a oscuras, se disuelve con la luz
  let uc = -1;
  for (let c = 0; c < w.cols && uc < 0; c++) if (w.tiles[79 * w.cols + c] === T.UMBRA) uc = c;
  Engine.pe_debug(s.handle, 5, ((uc - 3) << 16) | 80);
  // (espera a que se apague el destello, que también disuelve sombras)
  for (let f = 0; f < 60; f++) stepRealmSession(s, input(), 700, 360);
  for (let f = 0; f < 40; f++) stepRealmSession(s, input({ right: true }), 700, 360);
  check((w.player.x + w.player.w / 2) / REALM_TILE < uc, 'R-11: la sombra es un muro');
  stepRealmSession(s, input({ fire: true }), 700, 360);
  settle();
  for (let f = 0; f < 4; f++) stepRealmSession(s, input(), 700, 360);
  check(w.tiles[79 * w.cols + uc] === T.UMBRA_OFF, 'R-11: la luz disuelve el muro de sombra');
  // El Búho Eclipse planea, suelta plumas y queda encandilado con un farol
  Engine.pe_debug(s.handle, 3, 0);
  const g0 = w.guardian!;
  const gc = Math.floor((g0.x + g0.w / 2) / REALM_TILE);
  Engine.pe_debug(s.handle, 5, ((gc - 4) << 16) | 80);
  for (let f = 0; f < 5; f++) stepRealmSession(s, input(), 700, 360);
  check(!!w.guardian?.active && (80 * REALM_TILE - (w.guardian.y + w.guardian.h)) / REALM_TILE >= 5, 'R-11: el Búho despierta y vuela fuera de tu alcance');
  // Un farol a tus pies (▼ + X): cuando el Búho baja en picada, la luz lo encandila
  let dazzled = false;
  let hooted = false;
  for (let f = 0; f < 900 && !dazzled; f++) {
    const near = w.faroles.some((fr) => Math.abs(fr[1] - (w.player.x + w.player.w / 2)) < 4 * REALM_TILE);
    evs = stepRealmSession(s, input({ fire: !near, down: !near }), 700, 360);
    hooted = hooted || evs.some((e) => e.type === 'sfx' && e.id === 'owl_dazzle');
    dazzled = hooted && (w.guardian?.stun ?? 0) > 0;
    if (w.player.hp <= 0) break;
  }
  check(dazzled, 'R-11: un farol encandila al Búho');
  for (let f = 0; f < 60; f++) stepRealmSession(s, input(), 700, 360);
  const gg = w.guardian!;
  check(Math.abs((gg.y + gg.h) / REALM_TILE - 80) < 0.2, 'R-11: encandilado cae al suelo');
  destroyRealmSession(s);
}

// R-12 Jardín del Gigante (3.15): encogerse y crecer, ratoneras, hojas,
// galletas gigantes, zarzas y el Escarabajo Acorazado
{
  const s = createRealmSession(11, jsEngine);
  const w = s.world;
  check(w.realm === 'garden' && w.name === "GIANT'S GARDEN" && w.code === 'R-12', 'R-12: Jardín del Gigante');
  const count = (t: number) => w.tiles.filter((v) => v === t).length;
  check(count(T.RATONERA) >= 6, `R-12: ratoneras (${count(T.RATONERA)})`);
  check(count(T.HOJA) >= 25, `R-12: hojas (${count(T.HOJA)})`);
  check(count(T.GALLETA) >= 60, `R-12: galletas gigantes (${count(T.GALLETA)})`);
  check(count(T.ZARZA) >= 50, `R-12: zarzas (${count(T.ZARZA)})`);
  for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 12000, 4000);
  check(w.guardian?.kind === 'armored_beetle' && w.guardian.name === 'ARMORED BEETLE', 'R-12: guardián Escarabajo Acorazado');
  check(w.enemies.filter((e) => e.kind === 'ant').length >= 6, 'R-12: hormigas');
  check(w.enemies.filter((e) => e.kind === 'ladybug').length >= 4, 'R-12: mariquitas');
  check(w.enemies.filter((e) => e.kind === 'snail').length >= 3, 'R-12: caracoles');
  check(w.music === 'garden' && BGM.has('garden'), `R-12: suena el jardín (${w.music})`);
  const feet = () => (w.player.y + w.player.h) / REALM_TILE;
  const put = (c: number, r: number) => {
    Engine.pe_debug(s.handle, 5, (c << 16) | r);
    w.player.invuln = 9999;
  };
  const idle = (n: number) => {
    const evs: GameEvent[] = [];
    for (let f = 0; f < n; f++) evs.push(...stepRealmSession(s, input(), 700, 360));
    return evs;
  };
  // X (encoger) o Y (gigante): se pulsa y se suelta
  const tap = (giant: boolean) => {
    const evs = stepRealmSession(s, input(giant ? { spin: true } : { fire: true }), 700, 360);
    evs.push(...idle(12));
    return evs;
  };
  const tracker = new AchievementTracker();
  tracker.begin(w);
  // X te encoge sin mover los pies; otra X te devuelve a tu tamaño
  put(40, 80);
  idle(20);
  let evs = tap(false);
  check(w.sizeState === -1 && w.player.w === 10 && Math.abs(feet() - 80) < 0.05, 'R-12: X te encoge');
  check(evs.some((e) => e.type === 'sfx' && e.id === 'shrink'), 'R-12: suena al encogerte');
  tap(false);
  check(w.sizeState === 0 && w.player.w === 20, 'R-12: X otra vez te devuelve a tu tamaño');
  // Ratonera del sótano de la aldea: aguanta al normal, el diminuto pasa
  put(15, 80);
  idle(20);
  check(w.player.onGround && Math.abs(feet() - 80) < 0.05, 'R-12: la ratonera aguanta a tu tamaño normal');
  stepRealmSession(s, input({ fire: true }), 700, 360);
  const prog = {
    highScore: 0,
    totalOrbs: 0,
    lastRealmIndex: 11,
    realms: {},
    achievements: [] as string[],
    stats: { chests: 0, blocks: 0, buys: 0, quests: 0, bosses: 0, rings: 0, fish: 0, goldenFish: 0, stars: 0, hooks: 0, freezes: 0, echoOpens: 0, pianoNotes: 0, frozen: 0, eruptions: 0, starKills: 0, goldenKills: 0, brawls: 0, drills: 0, veins: 0, gems: 0, warps: 0, reflects: 0, traps: 0, rides: 0, faroles: 0, shades: 0, cookies: 0, crushes: 0, flipped: 0, meteors: 0, papers: 0, origami: 0, powder: 0, launches: 0 },
  };
  let mouse = false;
  for (let f = 0; f < 40; f++) {
    stepRealmSession(s, input(), 700, 360);
    mouse = mouse || tracker.update(w, prog).unlocked.some((a) => a.id === 'ratonera');
  }
  check(feet() > 82.5, `R-12: diminuto, cruzas la ratonera (${feet().toFixed(1)})`);
  check(mouse, 'R-12: logro "Del tamaño de un ratón"');
  tap(false);
  // Hojas: se doblan con tu peso normal, pero aguantan al diminuto
  put(47, 78);
  idle(25);
  check(Math.abs(feet() - 80) < 0.05, 'R-12: a tu tamaño, la hoja se dobla');
  tap(false);
  put(47, 78);
  idle(25);
  check(w.sizeState === -1 && Math.abs(feet() - 78) < 0.05, 'R-12: diminuto, te paras en la hoja');
  tap(false);
  // Muro de Galletas: frena al normal; el gigante lo hace migas
  put(89, 80);
  idle(10);
  for (let f = 0; f < 60; f++) stepRealmSession(s, input({ right: true }), 700, 360);
  check(w.player.x + w.player.w <= 94 * REALM_TILE + 0.5, 'R-12: el Muro de Galletas te frena');
  evs = tap(true);
  check(w.sizeState === 1 && w.player.w === 40 && w.giantTimer > 0, 'R-12: Y te hace gigante');
  check(evs.some((e) => e.type === 'sfx' && e.id === 'grow'), 'R-12: suena al crecer');
  let crunch = false;
  for (let f = 0; f < 150; f++) {
    const e2 = stepRealmSession(s, input({ right: true }), 700, 360);
    crunch = crunch || e2.some((e) => e.type === 'sfx' && e.id === 'crunch');
  }
  check(crunch && w.cookiesBroken >= 5 && (w.player.x + w.player.w / 2) / REALM_TILE > 99, `R-12: el gigante atraviesa el muro (${w.cookiesBroken} galletas)`);
  // Volver a tu tamaño antes de tiempo deja a Y recuperándose
  tap(true);
  check(w.sizeState === 0 && w.giantCool > 0, 'R-12: el gigante necesita recuperarse');
  // Pradera de Zarzas: el gigante las aplasta
  for (let f = 0; f < 700 && w.giantCool > 0; f++) stepRealmSession(s, input(), 700, 360);
  put(45, 80);
  idle(10);
  tap(true);
  let trample = false;
  for (let f = 0; f < 90; f++) {
    const e2 = stepRealmSession(s, input({ right: true }), 700, 360);
    trample = trample || e2.some((e) => e.type === 'sfx' && e.id === 'trample');
  }
  check(trample && w.tiles[79 * w.cols + 52] === T.AIR && w.giantCrushes > 0, `R-12: el gigante aplasta las zarzas (${w.giantCrushes})`);
  // El Escarabajo Acorazado embiste; el gigante plantado lo voltea
  tap(true);
  for (let f = 0; f < 700 && w.giantCool > 0; f++) stepRealmSession(s, input(), 700, 360);
  Engine.pe_debug(s.handle, 3, 0);
  const g0 = w.guardian!;
  const gc = Math.floor((g0.x + g0.w / 2) / REALM_TILE);
  put(gc - 6, 80);
  idle(2);
  tap(true);
  let flipped = false;
  for (let f = 0; f < 600 && !flipped; f++) {
    w.player.invuln = 9999;
    const e2 = stepRealmSession(s, input(), 700, 360);
    flipped = e2.some((e) => e.type === 'sfx' && e.id === 'beetle_flip') || (w.guardian?.stun ?? 0) > 0;
    if (!flipped && w.sizeState === 0 && w.giantCool === 0) tap(true);
  }
  check(flipped, 'R-12: el gigante frena la embestida y voltea al Escarabajo');
  destroyRealmSession(s);
}

// R-13 Observatorio Invertido (3.17): gravedad invertida, placas de gravedad,
// cuarzo, rocas de meteorito, estrellas fugaces y el Cometa Errante
{
  const s = createRealmSession(12, jsEngine);
  const w = s.world;
  check(w.realm === 'observatory' && w.name === 'UPSIDE-DOWN OBSERVATORY' && w.code === 'R-13', 'R-13: Observatorio Invertido');
  const count = (t: number) => w.tiles.filter((v) => v === t).length;
  check(count(T.GRAV_PAD) >= 8, `R-13: placas de gravedad (${count(T.GRAV_PAD)})`);
  check(count(T.METEOR) >= 10, `R-13: rocas de meteorito (${count(T.METEOR)})`);
  check(count(T.QUARTZ) >= 20, `R-13: cuarzo estelar (${count(T.QUARTZ)})`);
  check(count(T.DOME) >= 40, `R-13: cúpulas de vidrio (${count(T.DOME)})`);
  for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 12000, 4000);
  check(w.guardian?.kind === 'wandering_comet' && w.guardian.name === 'WANDERING COMET', 'R-13: guardián Cometa Errante');
  check(w.enemies.filter((e) => e.kind === 'selenite').length >= 4, 'R-13: selenitas');
  check(w.enemies.filter((e) => e.kind === 'orbiter').length >= 4, 'R-13: orbitones');
  check(w.enemies.filter((e) => e.kind === 'meteorin').length >= 4, 'R-13: meteorines');
  check(w.music === 'observatory' && BGM.has('observatory'), `R-13: suena el observatorio (${w.music})`);
  const feet = () => (w.player.y + w.player.h) / REALM_TILE;
  const head = () => w.player.y / REALM_TILE;
  const put = (c: number, r: number) => Engine.pe_debug(s.handle, 5, (c << 16) | r);
  const idle = (n: number) => {
    const evs: GameEvent[] = [];
    for (let f = 0; f < n; f++) evs.push(...stepRealmSession(s, input(), 700, 360));
    return evs;
  };
  // X (gravedad) o Y (estrella): se pulsa y se suelta
  const tap = (star: boolean, extra: Partial<InputState> = {}) => {
    const evs = stepRealmSession(s, input(star ? { spin: true, ...extra } : { fire: true, ...extra }), 700, 360);
    evs.push(...idle(2));
    return evs;
  };
  const sfx = (evs: GameEvent[], id: string) => evs.some((e) => e.type === 'sfx' && e.id === id);
  const tracker = new AchievementTracker();
  tracker.begin(w);
  const prog = {
    highScore: 0,
    totalOrbs: 0,
    lastRealmIndex: 12,
    realms: {},
    achievements: [] as string[],
    stats: { chests: 0, blocks: 0, buys: 0, quests: 0, bosses: 0, rings: 0, fish: 0, goldenFish: 0, stars: 0, hooks: 0, freezes: 0, echoOpens: 0, pianoNotes: 0, frozen: 0, eruptions: 0, starKills: 0, goldenKills: 0, brawls: 0, drills: 0, veins: 0, gems: 0, warps: 0, reflects: 0, traps: 0, rides: 0, faroles: 0, shades: 0, cookies: 0, crushes: 0, flipped: 0, meteors: 0, papers: 0, origami: 0, powder: 0, launches: 0 },
  };
  // X invierte la gravedad: caes hacia el techo de la Galería de Cuarzo
  put(62, 80);
  idle(20);
  let evs = tap(false);
  check(w.gravInv && !w.gravReady, 'R-13: X invierte la gravedad (un uso por apoyo)');
  check(sfx(evs, 'grav_flip'), 'R-13: suena al invertir la gravedad');
  idle(50);
  check(w.player.onGround && Math.abs(head() - 70) < 0.05 && w.gravReady, `R-13: te paras en el techo y X se recarga (${head().toFixed(2)})`);
  let upside = false;
  for (let f = 0; f < 15; f++) {
    stepRealmSession(s, input({ right: true }), 700, 360);
    upside = upside || tracker.update(w, prog).unlocked.some((a) => a.id === 'al_reves');
  }
  check(upside, 'R-13: logro "El mundo al revés"');
  tap(false);
  idle(80);
  check(!w.gravInv && w.player.onGround && Math.abs(feet() - 80) < 0.05, 'R-13: X otra vez te devuelve al suelo');
  // Placa de gravedad del suelo: te da vuelta al pisarla
  put(49, 80);
  evs = idle(10);
  check(w.gravInv && sfx(evs, 'grav_pad'), 'R-13: la placa de gravedad te da vuelta');
  // Por el techo hasta la placa del final de la galería, que te devuelve al suelo
  let back = false;
  for (let f = 0; f < 700 && !back; f++) {
    stepRealmSession(s, input({ right: true }), 700, 360);
    back = !w.gravInv;
  }
  check(back && w.player.x > 86 * REALM_TILE, `R-13: cruzas la galería por el techo (${(w.player.x / REALM_TILE).toFixed(1)})`);
  idle(80);
  // Una caída larga hacia arriba rompe el techo de meteorito y abre la bóveda
  put(66, 80);
  idle(10);
  tap(false);
  evs = idle(70);
  const t69 = w.tiles[69 * w.cols + 66];
  check(t69 === T.AIR && w.meteorsBroken >= 5 && sfx(evs, 'meteor_break'), `R-13: la caída rompe la roca de meteorito (${w.meteorsBroken})`);
  check(w.player.onGround && Math.abs(head() - 65) < 0.05, `R-13: entras a la bóveda escondida (${head().toFixed(2)})`);
  tap(false);
  idle(80);
  // Estrella fugaz (Y)
  put(40, 80);
  idle(10);
  evs = tap(true);
  check(sfx(evs, 'astro_throw') && w.astroStars.length === 1 && w.starsThrown === 1, 'R-13: Y lanza una estrella fugaz');
  idle(60);
  check(w.astroStars.length === 0, 'R-13: la estrella se apaga');
  // El Cometa Errante: arde hasta que una estrella lo derriba y ahí se lo pisa
  Engine.pe_debug(s.handle, 3, 0);
  const g0 = w.guardian!;
  const gc = Math.floor((g0.x + g0.w / 2) / REALM_TILE);
  put(gc - 5, 80);
  idle(20);
  let fell = false;
  for (let f = 0; f < 600 && !fell; f++) {
    const g = w.guardian!;
    const gx = g.x + g.w / 2;
    const px = w.player.x + w.player.w / 2;
    const dir = gx > px ? { right: true } : { left: true };
    const up = g.y + g.h < w.player.y - 8;
    const e2 = stepRealmSession(s, input({ ...dir, spin: f % 2 === 0, up }), 700, 360);
    fell = sfx(e2, 'comet_fall') || w.guardian!.stun > 0;
  }
  check(fell, 'R-13: una estrella derriba al Cometa');
  for (let f = 0; f < 80 && w.guardian!.state !== 5; f++) stepRealmSession(s, input(), 700, 360);
  const gd = w.guardian!;
  check(gd.state === 5 && Math.abs((gd.y + gd.h) / REALM_TILE - 80) < 0.1, 'R-13: el Cometa cae al suelo aturdido');
  const hp0 = gd.hp;
  put(Math.floor((gd.x + gd.w / 2) / REALM_TILE), 78);
  idle(20);
  check(w.guardian!.hp < hp0, `R-13: pisas al Cometa aturdido (${w.guardian!.hp}/${hp0})`);
  destroyRealmSession(s);
}

// R-14 Taller de Papel (3.18): tijeras que recortan papel, pegamento que lo
// pega, pliegues que se doblan, resmas que se reponen y la Grulla Monarca
{
  const s = createRealmSession(13, jsEngine);
  const w = s.world;
  check(w.realm === 'workshop' && w.name === 'PAPER WORKSHOP' && w.code === 'R-14', 'R-14: Taller de Papel');
  const count = (t: number) => w.tiles.filter((v) => v === t).length;
  check(count(T.PAPER) >= 60, `R-14: hojas de papel (${count(T.PAPER)})`);
  check(count(T.CARDBOARD) >= 100, `R-14: cartón (${count(T.CARDBOARD)})`);
  check(count(T.FOLD) >= 12, `R-14: pliegues (${count(T.FOLD)})`);
  for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 12000, 4000);
  check(w.guardian?.kind === 'paper_monarch' && w.guardian.name === 'MONARCH CRANE', 'R-14: guardiana Grulla Monarca');
  check(w.enemies.filter((e) => e.kind === 'paper_crane').length >= 4, 'R-14: grullas de papel');
  check(w.enemies.filter((e) => e.kind === 'paper_frog').length >= 4, 'R-14: ranas de papel');
  check(w.enemies.filter((e) => e.kind === 'paper_plane').length >= 4, 'R-14: aviones de papel');
  check(w.music === 'workshop' && BGM.has('workshop'), `R-14: suena el taller (${w.music})`);
  const tileAt = (c: number, r: number) => w.tiles[r * w.cols + c];
  const feet = () => (w.player.y + w.player.h) / REALM_TILE;
  const put = (c: number, r: number) => Engine.pe_debug(s.handle, 5, (c << 16) | r);
  const idle = (n: number) => {
    const evs: GameEvent[] = [];
    for (let f = 0; f < n; f++) evs.push(...stepRealmSession(s, input(), 700, 360));
    return evs;
  };
  // X (tijeras) o Y (pegamento): se pulsa, se suelta y se espera el enfriamiento
  const tap = (glue: boolean, extra: Partial<InputState> = {}) => {
    const evs = stepRealmSession(s, input(glue ? { spin: true, ...extra } : { fire: true, ...extra }), 700, 360);
    evs.push(...idle(14));
    return evs;
  };
  const face = (right: boolean) => {
    stepRealmSession(s, input(right ? { right: true } : { left: true }), 700, 360);
    idle(12);
  };
  const sfx = (evs: GameEvent[], id: string) => evs.some((e) => e.type === 'sfx' && e.id === id);
  const tracker = new AchievementTracker();
  tracker.begin(w);
  const prog = {
    highScore: 0,
    totalOrbs: 0,
    lastRealmIndex: 13,
    realms: {},
    achievements: [] as string[],
    stats: { chests: 0, blocks: 0, buys: 0, quests: 0, bosses: 0, rings: 0, fish: 0, goldenFish: 0, stars: 0, hooks: 0, freezes: 0, echoOpens: 0, pianoNotes: 0, frozen: 0, eruptions: 0, starKills: 0, goldenKills: 0, brawls: 0, drills: 0, veins: 0, gems: 0, warps: 0, reflects: 0, traps: 0, rides: 0, faroles: 0, shades: 0, cookies: 0, crushes: 0, flipped: 0, meteors: 0, papers: 0, origami: 0, powder: 0, launches: 0 },
  };
  // Muro de Papel: las tijeras recortan la fila de abajo (hasta 3 hojas)
  put(53, 80);
  face(true);
  put(53, 80);
  idle(4);
  let evs = tap(false);
  check(sfx(evs, 'paper_snip') && tileAt(54, 79) === T.AIR && w.paperCarry === 1, 'R-14: X recorta la hoja de delante y te la llevas');
  tap(false);
  tap(false);
  check(w.paperCarry === 3 && tileAt(55, 79) === T.AIR && tileAt(56, 79) === T.AIR && w.papersCut === 3, `R-14: el muro queda abierto y llevas 3 hojas (${w.paperCarry})`);
  check(tracker.update(w, prog).unlocked.some((a) => a.id === 'bolsillos'), 'R-14: logro "Bolsillos de papel"');
  // El cartón no se corta
  const cardTop = tileAt(53, 71);
  tap(false, { up: true });
  check(cardTop === T.CARDBOARD && tileAt(53, 71) === T.CARDBOARD && w.paperCarry === 3, 'R-14: el cartón no se corta');
  // Pegamento: un puente de papel sobre el foso de púas
  put(57, 80);
  idle(4);
  evs = tap(true, { down: true });
  check(sfx(evs, 'paper_paste') && tileAt(58, 80) === T.PAPER && w.paperCarry === 2 && w.papersPasted === 1, 'R-14: Y con ▼ pega un puente en el hueco de delante');
  put(58, 80);
  idle(4);
  tap(true, { down: true });
  put(59, 80);
  idle(4);
  tap(true, { down: true });
  check(tileAt(59, 80) === T.PAPER && tileAt(60, 80) === T.PAPER && w.paperCarry === 0, 'R-14: tres hojas, tres casillas de puente');
  evs = tap(true);
  check(sfx(evs, 'goal_locked') && w.paperCarry === 0, 'R-14: sin papel no hay nada que pegar');
  // Con ▲ las tijeras abren el techo de papel de la torre
  put(100, 80);
  idle(10);
  tap(false, { up: true });
  check(tileAt(100, 76) === T.AIR && w.paperCarry === 1, 'R-14: ▲ + X recorta el techo de papel');
  // Escalón: salta y pega la hoja bajo tus pies; desde ahí, subes al piso
  stepRealmSession(s, input({ jump: true }), 700, 360);
  let stepped = false;
  for (let f = 0; f < 40 && !stepped; f++) {
    stepRealmSession(s, input({ jump: true }), 700, 360);
    if (w.player.vy >= -0.5) {
      stepRealmSession(s, input({ spin: true, down: true }), 700, 360);
      stepped = true;
    }
  }
  idle(30);
  check(stepped && w.paperCarry === 0 && w.player.onGround && feet() <= 77.01, `R-14: el escalón de papel aguanta (${feet().toFixed(2)})`);
  // Barranco del Pliegue: parado sobre un pliegue, se dobla y caes
  put(69, 80);
  evs = idle(40);
  check(tileAt(69, 80) === T.FOLD_BENT && sfx(evs, 'paper_fold') && feet() > 80.5, `R-14: el pliegue se dobla y caes (${feet().toFixed(2)})`);
  idle(200);
  check(tileAt(69, 80) === T.FOLD, 'R-14: el pliegue se vuelve a estirar');
  // Resma del bosque: se repone sola
  put(134, 80);
  face(true);
  put(134, 80);
  idle(4);
  tap(false);
  check(tileAt(136, 79) === T.AIR && w.paperCarry === 1, 'R-14: recortas una hoja de la resma');
  idle(250);
  check(tileAt(136, 79) === T.PAPER, 'R-14: la resma se repone sola');
  // La Grulla Monarca: choca contra una hoja pegada en su camino y se arruga
  Engine.pe_debug(s.handle, 3, 0);
  const g0 = w.guardian!;
  const gc = Math.floor((g0.x + g0.w / 2) / REALM_TILE);
  // Recarga en las resmas del suelo del nido (▼ + X)
  put(300, 80);
  idle(4);
  tap(false, { down: true });
  put(301, 80);
  idle(4);
  tap(false, { down: true });
  check(w.paperCarry >= 2, `R-14: recortas hojas de las resmas del nido (${w.paperCarry})`);
  put(gc - 8, 80);
  idle(4);
  let crashed = false;
  let faced = false;
  for (let f = 0; f < 1500 && !crashed; f++) {
    const g = w.guardian!;
    const right = g.x + g.w / 2 > w.player.x + w.player.w / 2;
    let inp = input();
    if (g.state === 1 && !faced) {
      // Toma vuelo: te pones de frente
      inp = input(right ? { right: true } : { left: true });
      faced = true;
    } else if (g.state === 2 && faced) {
      // Vuelo rasante: pegas una hoja delante
      inp = input({ spin: true });
      faced = false;
    }
    const e2 = stepRealmSession(s, inp, 700, 360);
    crashed = sfx(e2, 'monarch_crash') || w.guardian!.stun > 0;
  }
  check(crashed && w.monarchCrashes >= 1, `R-14: la Grulla Monarca choca contra tu papel (${w.monarchCrashes})`);
  for (let f = 0; f < 90 && w.guardian!.state !== 5; f++) stepRealmSession(s, input(), 700, 360);
  const gd = w.guardian!;
  check(gd.state === 5 && Math.abs((gd.y + gd.h) / REALM_TILE - 80) < 0.1, 'R-14: la Grulla cae arrugada al suelo');
  const hp0 = gd.hp;
  put(Math.floor((gd.x + gd.w / 2) / REALM_TILE), 77);
  idle(20);
  check(w.guardian!.hp < hp0, `R-14: pisas a la Grulla arrugada (${w.guardian!.hp}/${hp0})`);
  destroyRealmSession(s);
}

// R-15 Dunas del Reloj de Arena (3.20): pala que cava arena suelta, arena que
// se vierte, cae y se desliza, arenas movedizas y el Escorpión del Reloj
{
  const s = createRealmSession(14, jsEngine);
  const w = s.world;
  check(w.realm === 'dunes' && w.name === 'HOURGLASS DUNES' && w.code === 'R-15', 'R-15: Dunas del Reloj de Arena');
  const count = (t: number) => w.tiles.filter((v) => v === t).length;
  check(count(T.DUNE) >= 100, `R-15: arena suelta (${count(T.DUNE)})`);
  check(count(T.QUICKSAND) >= 10, `R-15: arenas movedizas (${count(T.QUICKSAND)})`);
  check(count(T.SANDSTONE) >= 40, `R-15: arenisca (${count(T.SANDSTONE)})`);
  for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 12000, 4000);
  check(w.guardian?.kind === 'hourglass_scorpion' && w.guardian.name === 'HOURGLASS SCORPION', 'R-15: guardián Escorpión del Reloj');
  check(w.enemies.filter((e) => e.kind === 'sand_fish').length >= 4, 'R-15: peces de arena');
  check(w.enemies.filter((e) => e.kind === 'roller_beetle').length >= 4, 'R-15: escarabajos rodadores');
  check(w.enemies.filter((e) => e.kind === 'vulture').length >= 4, 'R-15: buitres de las dunas');
  check(w.music === 'dunes' && BGM.has('dunes'), `R-15: suena la caravana (${w.music})`);
  const tileAt = (c: number, r: number) => w.tiles[r * w.cols + c];
  const put = (c: number, r: number) => Engine.pe_debug(s.handle, 5, (c << 16) | r);
  const idle = (n: number) => {
    const evs: GameEvent[] = [];
    for (let f = 0; f < n; f++) evs.push(...stepRealmSession(s, input(), 700, 360));
    return evs;
  };
  // X (pala) o Y (verter): se pulsa, se suelta y se espera el enfriamiento
  const tap = (pour: boolean, extra: Partial<InputState> = {}) => {
    const evs = stepRealmSession(s, input(pour ? { spin: true, ...extra } : { fire: true, ...extra }), 700, 360);
    evs.push(...idle(12));
    return evs;
  };
  const face = (right: boolean) => {
    stepRealmSession(s, input(right ? { right: true } : { left: true }), 700, 360);
    idle(12);
  };
  const sfx = (evs: GameEvent[], id: string) => evs.some((e) => e.type === 'sfx' && e.id === id);
  const tracker = new AchievementTracker();
  tracker.begin(w);
  const prog = {
    highScore: 0,
    totalOrbs: 0,
    lastRealmIndex: 14,
    realms: {},
    achievements: [] as string[],
    stats: { chests: 0, blocks: 0, buys: 0, quests: 0, bosses: 0, rings: 0, fish: 0, goldenFish: 0, stars: 0, hooks: 0, freezes: 0, echoOpens: 0, pianoNotes: 0, frozen: 0, eruptions: 0, starKills: 0, goldenKills: 0, brawls: 0, drills: 0, veins: 0, gems: 0, warps: 0, reflects: 0, traps: 0, rides: 0, faroles: 0, shades: 0, cookies: 0, crushes: 0, flipped: 0, meteors: 0, papers: 0, origami: 0, sandDug: 0, buried: 0 },
  };
  // Mar de Dunas: la pala cava la arena suelta de delante y te la llevas
  put(54, 80);
  face(true);
  put(54, 80);
  idle(4);
  const before = tileAt(55, 79);
  let evs = tap(false);
  check(before === T.DUNE && sfx(evs, 'sand_dig') && w.sandCarry === 1 && w.sandDug === 1, 'R-15: X cava un puñado de arena suelta');
  // La arena firme no se cava
  evs = tap(false, { down: true });
  check(tileAt(54, 80) === T.SAND && w.sandCarry === 1 && sfx(evs, 'bump'), 'R-15: la arena firme no se cava');
  // Saco lleno (5 puñados) y verter delante
  Engine.pe_debug(s.handle, 12, 5);
  idle(2);
  check(w.sandCarry === 5 && tracker.update(w, prog).unlocked.some((a) => a.id === 'saco_lleno'), 'R-15: logro "Saco lleno"');
  put(48, 80);
  face(true);
  put(48, 80);
  idle(4);
  evs = tap(true);
  check(sfx(evs, 'sand_pour') && tileAt(49, 79) === T.DUNE && w.sandCarry === 4 && w.sandPoured === 1, 'R-15: Y vierte un puñado delante');
  evs = tap(true);
  check(tileAt(49, 78) === T.DUNE || tileAt(50, 79) === T.DUNE, 'R-15: la arena se apila y se desliza');
  // Arena que cae dentro de las arenas movedizas: las rellena
  put(70, 80);
  face(true);
  put(70, 80);
  idle(4);
  evs = tap(true);
  evs.push(...idle(30));
  check(tileAt(71, 81) === T.DUNE && sfx(evs, 'quicksand'), 'R-15: la arena rellena las arenas movedizas');
  // Las arenas movedizas te tragan si te quedas quieto
  const hp0 = w.player.hp;
  put(75, 82);
  idle(110);
  const pc = Math.floor((w.player.x + w.player.w / 2) / REALM_TILE);
  check(w.player.hp < hp0 && (pc < 71 || pc > 78), `R-15: las arenas movedizas te tragan y vuelves a tierra firme (${w.player.hp}/${hp0}, col ${pc})`);
  // El Escorpión del Reloj: échale arena al montículo y se atasca
  Engine.pe_debug(s.handle, 3, 0);
  const g0 = w.guardian!;
  const gc = Math.floor((g0.x + g0.w / 2) / REALM_TILE);
  put(gc - 8, 80);
  idle(4);
  let stuck = false;
  let faced = false;
  for (let f = 0; f < 2000 && !stuck; f++) {
    const g = w.guardian!;
    const right = g.x + g.w / 2 > w.player.x + w.player.w / 2;
    w.player.invuln = 99;
    if (w.sandCarry < 3) Engine.pe_debug(s.handle, 12, 5);
    let inp = input();
    if (g.state === 1 && !faced) {
      // Se entierra: te pones de frente
      inp = input(right ? { right: true } : { left: true });
      faced = true;
    } else if (g.state === 2 && f % 10 === 0) {
      // Avanza bajo la arena: le viertes arena delante
      inp = input({ spin: true });
    } else if (g.state === 0) {
      faced = false;
    }
    const e2 = stepRealmSession(s, inp, 700, 360);
    stuck = sfx(e2, 'scorpion_stuck') || w.guardian!.stun > 0;
  }
  check(stuck && w.scorpionStucks >= 1, `R-15: el Escorpión se atasca bajo tu arena (${w.scorpionStucks})`);
  for (let f = 0; f < 60 && w.guardian!.state !== 4; f++) stepRealmSession(s, input(), 700, 360);
  idle(30);
  const gd = w.guardian!;
  check(gd.state === 4 && gd.stun > 0 && Math.abs((gd.y + gd.h) / REALM_TILE - 80) < 0.1, 'R-15: el Escorpión sale aturdido sobre la arena');
  const ghp = gd.hp;
  put(Math.floor((gd.x + gd.w / 2) / REALM_TILE), 77);
  idle(20);
  check(w.guardian!.hp < ghp, `R-15: pisas al Escorpión aturdido (${w.guardian!.hp}/${ghp})`);
  destroyRealmSession(s);
}

// R-16 Valle de los Sueños (3.21): canción de cuna que duerme bichos sobre
// nubes y calma espinas, despertador que te lanza por los aires, almohadas que
// rebotan y El Insomne
{
  const s = createRealmSession(15, jsEngine);
  const w = s.world;
  check(w.realm === 'dreams' && w.name === 'VALLEY OF DREAMS' && w.code === 'R-16', 'R-16: Valle de los Sueños');
  const count = (t: number) => w.tiles.filter((v) => v === t).length;
  check(count(T.PILLOW) >= 40, `R-16: almohadas (${count(T.PILLOW)})`);
  check(count(T.NIGHTMARE) >= 30, `R-16: espinas de pesadilla (${count(T.NIGHTMARE)})`);
  check(count(T.DOZE) === 0, 'R-16: nadie duerme al empezar');
  for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 12000, 4000);
  check(w.guardian?.kind === 'insomniac' && w.guardian.name === 'THE INSOMNIAC', 'R-16: guardián El Insomne');
  check(w.enemies.filter((e) => e.kind === 'dream_sheep').length >= 4, 'R-16: ovejas soñadoras');
  check(w.enemies.filter((e) => e.kind === 'nightmare').length >= 4, 'R-16: pesadillos');
  check(w.enemies.filter((e) => e.kind === 'alarm_clock').length >= 4, 'R-16: despertadores andantes');
  check(w.music === 'dreams' && BGM.has('dreams'), `R-16: suena la canción de cuna (${w.music})`);
  const tileAt = (c: number, r: number) => w.tiles[r * w.cols + c];
  const put = (c: number, r: number) => Engine.pe_debug(s.handle, 5, (c << 16) | r);
  const idle = (n: number) => {
    const evs: GameEvent[] = [];
    for (let f = 0; f < n; f++) evs.push(...stepRealmSession(s, input(), 700, 360));
    return evs;
  };
  const tap = (alarm: boolean, extra: Partial<InputState> = {}) => {
    const evs = stepRealmSession(s, input(alarm ? { spin: true, ...extra } : { fire: true, ...extra }), 700, 360);
    evs.push(...idle(24));
    return evs;
  };
  const face = (right: boolean) => {
    stepRealmSession(s, input(right ? { right: true } : { left: true }), 700, 360);
    idle(12);
  };
  const sfx = (evs: GameEvent[], id: string) => evs.some((e) => e.type === 'sfx' && e.id === id);
  // Bosque de Pesadillas: la canción vuelve flores el muro de espinas
  put(109, 80);
  face(true);
  put(109, 80);
  idle(4);
  let evs = tap(false);
  check(sfx(evs, 'lullaby') && sfx(evs, 'bloom') && tileAt(112, 76) === T.DREAM_FLOWER && w.dreamFlowers >= 14, `R-16: la canción vuelve flores las espinas (${w.dreamFlowers})`);
  for (let f = 0; f < 50; f++) stepRealmSession(s, input({ right: true }), 700, 360);
  check(w.player.x > 114 * REALM_TILE, 'R-16: las flores de sueño se cruzan');
  // Prado de las Ovejas: la almohada te devuelve la caída
  put(67, 76);
  evs = idle(40);
  check(sfx(evs, 'pillow') && w.pillowBounces >= 1, `R-16: rebotas en la almohada (${w.pillowBounces})`);
  // Una oveja dormida sobre su nube; el despertador te lanza desde ella
  let slept = -1;
  for (let k = 0; k < 12 && slept < 0; k++) {
    const sheep = w.enemies.find((e) => e.kind === 'dream_sheep' && e.x > 40 * REALM_TILE && e.x < 100 * REALM_TILE);
    if (!sheep) break;
    const sc = Math.floor((sheep.x + sheep.w / 2) / REALM_TILE);
    put(sc - 4, 80);
    face(true);
    put(sc - 4, 80);
    idle(2);
    evs = tap(false);
    if (w.sleepers.length > 0) slept = w.sleepers[0][0];
  }
  const sl = w.sleepers[0];
  check(slept >= 0 && !!sl && sl[1] > 0 && tileAt(sl[1], sl[2]) === T.DOZE && w.dreamSleeps >= 1, 'R-16: la canción duerme a una oveja sobre una nube');
  if (sl) {
    put(sl[1], sl[2]);
    idle(6);
    const y0 = w.player.y;
    evs = stepRealmSession(s, input({ spin: true }), 700, 360);
    let top = y0;
    for (let f = 0; f < 40; f++) {
      evs.push(...stepRealmSession(s, input(), 700, 360));
      top = Math.min(top, w.player.y);
    }
    check(sfx(evs, 'alarm') && sfx(evs, 'launch') && w.dreamLaunches === 1 && y0 - top > 4 * REALM_TILE, `R-16: el despertador te lanza desde la oveja (${Math.round(y0 - top)} px)`);
    check(tileAt(sl[1], sl[2]) !== T.DOZE, 'R-16: al despertar, la nube desaparece');
  }
  // El Insomne: sólo se duerme si le cantas mientras bosteza
  Engine.pe_debug(s.handle, 3, 0);
  const g0 = w.guardian!;
  put(Math.floor((g0.x + g0.w / 2) / REALM_TILE) - 6, 80);
  idle(4);
  let asleep = false;
  let sung = false;
  let lastState = -1;
  for (let f = 0; f < 2500 && !asleep; f++) {
    const g = w.guardian!;
    w.player.invuln = 99;
    let inp = input();
    if (g.state === 1 && lastState !== 1) {
      // Baja a bostezar: te apartas y lo miras
      const gc = Math.floor((g.x + g.w / 2) / REALM_TILE);
      put(gc + (gc > 320 ? -4 : 4), 80);
    } else if (g.state === 2 && w.lullabyCool === 0 && w.lullabies.length === 0) {
      const right = g.x + g.w / 2 > w.player.x + w.player.w / 2;
      inp = input(sung ? { fire: true } : right ? { right: true } : { left: true });
      sung = !sung;
    }
    lastState = g.state;
    stepRealmSession(s, inp, 700, 360);
    asleep = w.guardian!.state === 4;
  }
  check(asleep, 'R-16: El Insomne se duerme con la canción de cuna');
  idle(50);
  const gd = w.guardian!;
  check(gd.state === 4 && Math.abs((gd.y + gd.h) / REALM_TILE - 80) < 0.1, 'R-16: dormido cae al suelo');
  const ghp = gd.hp;
  put(Math.floor((gd.x + gd.w / 2) / REALM_TILE), 76);
  idle(20);
  check(w.guardian!.hp < ghp, `R-16: pisas al Insomne dormido (${w.guardian!.hp}/${ghp})`);
  destroyRealmSession(s);
}

// R-17 Feria de Fuegos (3.22): chispas que encienden mechas, fuego que corre,
// pólvora que estalla en cadena, morteros que te lanzan, cohetes que dejan
// brasas para subir y el Fénix de Pólvora
{
  const FIREWORKS = 16;
  const s = createRealmSession(FIREWORKS, jsEngine);
  const w = s.world;
  check(w.realm === 'fireworks' && w.name === 'FIREWORKS FAIR' && w.code === 'R-17', 'R-17: Feria de Fuegos');
  const count = (t: number) => w.tiles.filter((v) => v === t).length;
  check(count(T.FUSE) >= 60, `R-17: mechas (${count(T.FUSE)})`);
  check(count(T.POWDER) >= 20, `R-17: cajas de pólvora (${count(T.POWDER)})`);
  check(count(T.MORTAR) >= 6, `R-17: morteros (${count(T.MORTAR)})`);
  check(count(T.TENT) >= 80, `R-17: lona de carpa (${count(T.TENT)})`);
  for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 12000, 4000);
  check(w.guardian?.kind === 'powder_phoenix' && w.guardian.name === 'POWDER PHOENIX', 'R-17: guardián Fénix de Pólvora');
  check(w.enemies.filter((e) => e.kind === 'firecracker').length >= 4, 'R-17: petarditos');
  check(w.enemies.filter((e) => e.kind === 'spark_sprite').length >= 4, 'R-17: chispas bailarinas');
  check(w.enemies.filter((e) => e.kind === 'pinwheel').length >= 4, 'R-17: molinetes');
  check(w.music === 'fireworks' && BGM.has('fireworks'), `R-17: suena la feria (${w.music})`);
  const tileAt = (c: number, r: number) => w.tiles[r * w.cols + c];
  const feet = () => (w.player.y + w.player.h) / REALM_TILE;
  const put = (c: number, r: number) => Engine.pe_debug(s.handle, 5, (c << 16) | r);
  const idle = (n: number) => {
    const evs: GameEvent[] = [];
    for (let f = 0; f < n; f++) evs.push(...stepRealmSession(s, input(), 700, 360));
    return evs;
  };
  const tap = (rocket: boolean, extra: Partial<InputState> = {}) => {
    const evs = stepRealmSession(s, input(rocket ? { spin: true, ...extra } : { fire: true, ...extra }), 700, 360);
    evs.push(...idle(rocket ? 36 : 18));
    return evs;
  };
  const face = (right: boolean) => {
    stepRealmSession(s, input(right ? { right: true } : { left: true }), 700, 360);
    idle(12);
  };
  const sfx = (evs: GameEvent[], id: string) => evs.some((e) => e.type === 'sfx' && e.id === id);
  // Una chispa (X) enciende la mecha del Cañón Humano y el fuego corre por ella
  put(71, 80);
  face(true);
  put(71, 80);
  idle(4);
  let evs = tap(false);
  check(sfx(evs, 'fw_spark') && sfx(evs, 'fuse_hiss') && w.fusesLit >= 1, 'R-17: X lanza una chispa que enciende la mecha');
  evs = idle(120);
  check(sfx(evs, 'mortar_boom'), 'R-17: el fuego llega al mortero y dispara');
  check([74, 78, 83].every((c) => tileAt(c, 79) !== T.FUSE), 'R-17: la mecha se consume');
  idle(360);
  check([74, 78, 83].every((c) => tileAt(c, 79) === T.FUSE), 'R-17: la mecha se repone sola');
  // Bala de cañón humana: parado sobre el mortero cuando le llega el fuego
  put(72, 80);
  face(true);
  put(72, 80);
  idle(4);
  tap(false);
  put(84, 79);
  let top = 99;
  for (let f = 0; f < 200; f++) {
    stepRealmSession(s, input(), 700, 360);
    top = Math.min(top, feet());
  }
  check(w.mortarLaunches === 1 && top < 70, `R-17: el mortero te lanza por los aires (${top.toFixed(1)})`);
  // Pólvora: una chispa revienta una caja y sus vecinas estallan en cadena
  put(98, 80);
  face(true);
  put(98, 80);
  idle(4);
  evs = tap(false);
  evs.push(...idle(40));
  check(sfx(evs, 'crate_boom') && [77, 78, 79].every((r) => tileAt(100, r) === T.AIR) && w.powderBlown >= 3, `R-17: la pólvora estalla en cadena (${w.powderBlown})`);
  // Cohete (Y): la palmera deja brasas que se pisan
  put(141, 80);
  idle(4);
  evs = tap(true);
  check(sfx(evs, 'rocket_launch') && sfx(evs, 'rocket_bloom') && w.rocketsFired === 1, 'R-17: Y lanza un cohete que se abre en palmera');
  check(tileAt(141, 77) === T.EMBER, 'R-17: la palmera deja brasas a 3 casillas de tus pies');
  for (let f = 0; f < 24; f++) stepRealmSession(s, input({ jump: true }), 700, 360);
  idle(30);
  check(w.player.onGround && Math.abs(feet() - 77) < 0.05, `R-17: te paras sobre las brasas (${feet().toFixed(2)})`);
  idle(320);
  check(count(T.EMBER) === 0 && feet() > 79.5, 'R-17: las brasas se apagan y caes');
  // El Fénix de Pólvora: sólo lo derriba el disparo del mortero donde se posa
  Engine.pe_debug(s.handle, 3, 0);
  put(300, 80);
  const perches = [306, 322, 338];
  let fell = false;
  for (let tries = 0; tries < 12 && !fell; tries++) {
    for (let f = 0; f < 200 && w.guardian!.state !== 0; f++) stepRealmSession(s, input(), 700, 360);
    const pc = perches[w.phoenixPerch];
    put(pc + 7, 80);
    face(false);
    put(pc + 7, 80);
    idle(2);
    const e2 = tap(false);
    for (let f = 0; f < 130 && !fell; f++) {
      e2.push(...stepRealmSession(s, input(), 700, 360));
      fell = sfx(e2, 'phoenix_fall') || w.guardian!.stun > 0;
    }
  }
  check(fell && w.phoenixFalls >= 1, `R-17: el mortero derriba al Fénix (${w.phoenixFalls})`);
  for (let f = 0; f < 90 && w.guardian!.state !== 4; f++) stepRealmSession(s, input(), 700, 360);
  const gd = w.guardian!;
  check(gd.state === 4 && Math.abs((gd.y + gd.h) / REALM_TILE - 80) < 0.1, 'R-17: el Fénix cae aturdido al suelo');
  const hp0 = gd.hp;
  put(Math.floor((gd.x + gd.w / 2) / REALM_TILE), 77);
  idle(20);
  check(w.guardian!.hp < hp0, `R-17: pisas al Fénix derribado (${w.guardian!.hp}/${hp0})`);
  destroyRealmSession(s);
}

// R-18 Rieles del Expreso (3.23): la vagoneta corre sola por los rieles, X
// tiende vías y cambia agujas, la aguja en subida lanza la vagoneta, el carbón
// se rompe a toda velocidad y el Expreso de Hierro descarrila en la aguja
{
  const RAILWAY = 17;
  const s = createRealmSession(RAILWAY, jsEngine);
  const w = s.world;
  check(w.realm === 'railway' && w.name === 'EXPRESS RAILS' && w.code === 'R-18', 'R-18: Rieles del Expreso');
  const count = (t: number) => w.tiles.filter((v) => v === t).length;
  check(count(T.RAIL) >= 200, `R-18: rieles (${count(T.RAIL)})`);
  check(count(T.SWITCH) + count(T.SWITCH_UP) >= 4, `R-18: agujas (${count(T.SWITCH) + count(T.SWITCH_UP)})`);
  check(count(T.BUMPER) >= 4, `R-18: topes (${count(T.BUMPER)})`);
  check(count(T.COAL) >= 10, `R-18: carbón (${count(T.COAL)})`);
  check(count(T.TRESTLE) >= 20, `R-18: caballetes (${count(T.TRESTLE)})`);
  for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 12000, 4000);
  check(w.guardian?.kind === 'iron_express' && w.guardian.name === 'IRON EXPRESS', 'R-18: guardián Expreso de Hierro');
  check(w.enemies.filter((e) => e.kind === 'rail_runner').length >= 4, 'R-18: correvías');
  check(w.enemies.filter((e) => e.kind === 'coal_imp').length >= 4, 'R-18: carbonillas');
  check(w.enemies.filter((e) => e.kind === 'smoke_puff').length >= 4, 'R-18: humitos');
  check(w.music === 'railway' && BGM.has('railway'), `R-18: suena el tren (${w.music})`);
  const tileAt = (c: number, r: number) => w.tiles[r * w.cols + c];
  const feet = () => (w.player.y + w.player.h) / REALM_TILE;
  const put = (c: number, r: number) => Engine.pe_debug(s.handle, 5, (c << 16) | r);
  const idle = (n: number) => {
    const evs: GameEvent[] = [];
    for (let f = 0; f < n; f++) evs.push(...stepRealmSession(s, input(), 700, 360));
    return evs;
  };
  const press = (cart: boolean) => {
    const evs = stepRealmSession(s, input(cart ? { spin: true } : { fire: true }), 700, 360);
    evs.push(...idle(2));
    return evs;
  };
  const face = (right: boolean) => {
    stepRealmSession(s, input(right ? { right: true } : { left: true }), 700, 360);
    idle(12);
  };
  const sfx = (evs: GameEvent[], id: string) => evs.some((e) => e.type === 'sfx' && e.id === id);
  // Y en el pasto no sube a nada: hace falta una vía
  put(12, 80);
  idle(4);
  press(true);
  check(!w.cartOn, 'R-18: sin vía no hay vagoneta');
  // Y sobre la vía de la estación: la vagoneta corre sola y rebota en el tope
  put(40, 80);
  face(true);
  put(40, 80);
  idle(4);
  let evs = press(true);
  check(!!w.cartOn && sfx(evs, 'cart_board') && w.cartRides === 1, 'R-18: Y sube a la vagoneta');
  const x0 = w.player.x;
  evs = idle(80);
  check(w.player.x !== x0 && sfx(evs, 'cart_bump') && w.cartDir < 0, 'R-18: la vagoneta corre sola y rebota en el tope');
  evs = press(true);
  check(!w.cartOn && sfx(evs, 'cart_exit'), 'R-18: otra Y te baja');
  // X junto a la aguja la pone en subida; la vagoneta sale lanzada a la vía alta
  put(69, 80);
  face(true);
  put(69, 80);
  idle(16);
  evs = press(false);
  check(tileAt(70, 80) === T.SWITCH_UP && sfx(evs, 'switch_flip'), 'R-18: X cambia la aguja');
  put(60, 80);
  face(true);
  put(60, 80);
  idle(4);
  press(true);
  let top = 99;
  evs = [];
  for (let f = 0; f < 90; f++) {
    evs.push(...stepRealmSession(s, input(), 700, 360));
    top = Math.min(top, feet());
  }
  check(sfx(evs, 'switch_launch') && w.switchJumps >= 1 && top < 72.5, `R-18: la aguja en subida lanza la vagoneta (${top.toFixed(1)})`);
  check(!!w.cartOn && w.player.onGround && Math.abs(feet() - 72) < 0.1, `R-18: aterriza en la vía alta (${feet().toFixed(2)})`);
  press(true);
  // X sobre el final de la vía del viaducto tiende 3 tramos sobre el barranco
  put(108, 74);
  face(true);
  put(108, 74);
  idle(16);
  evs = press(false);
  check(sfx(evs, 'rail_lay') && [111, 112, 113].every((c) => tileAt(c, 74) === T.LAID_RAIL) && w.railsOut === 3, 'R-18: X tiende rieles desde el final de la vía');
  // La vagoneta rompe el carbón de la mina
  const coal0 = count(T.COAL);
  put(156, 80);
  face(true);
  put(156, 80);
  idle(4);
  press(true);
  evs = idle(120);
  check(sfx(evs, 'coal_smash') && count(T.COAL) < coal0 && w.coalSmashed >= 1, `R-18: la vagoneta rompe el carbón (${w.coalSmashed})`);
  if (w.cartOn) press(true);
  // El Expreso de Hierro: sólo descarrila si pasa por la aguja en subida
  Engine.pe_debug(s.handle, 3, 0);
  put(325, 80);
  face(false);
  put(325, 80);
  idle(8);
  evs = press(false);
  check(tileAt(324, 80) === T.SWITCH_UP, 'R-18: la aguja de la cochera, en subida');
  let derailed = false;
  for (let f = 0; f < 900 && !derailed; f++) {
    if (f % 30 === 0) put(312, 76);
    evs = stepRealmSession(s, input(), 700, 360);
    derailed = w.guardian!.state === 4;
  }
  check(derailed && w.expressDerails >= 1 && tileAt(324, 80) === T.SWITCH, `R-18: el Expreso descarrila en la aguja (${w.expressDerails})`);
  const gd = w.guardian!;
  check(gd.stun > 0 && Math.abs((gd.y + gd.h) / REALM_TILE - 80) < 0.1, 'R-18: el Expreso queda volcado');
  const hp0 = gd.hp;
  put(Math.floor((gd.x + gd.w / 2) / REALM_TILE), 76);
  idle(20);
  check(w.guardian!.hp < hp0, `R-18: le pisas la caldera al Expreso (${w.guardian!.hp}/${hp0})`);
  destroyRealmSession(s);
}

// R-19 Puerto de Mareas (3.26): la caracola sube (X) y baja (Y) la marea fila
// a fila, las balsas te suben con ella, las almejas sólo se abren bajo el agua
// y el Rey Campanacha queda varado si lo dejas en seco
{
  const TIDES = 18;
  const s = createRealmSession(TIDES, jsEngine);
  const w = s.world;
  check(w.realm === 'tides' && w.name === 'TIDE HARBOR' && w.code === 'R-19', 'R-19: Puerto de Mareas');
  const count = (t: number) => w.tiles.filter((v) => v === t).length;
  check(count(T.RAFT) >= 10, `R-19: balsas (${count(T.RAFT)})`);
  check(count(T.CLAM) + count(T.CLAM_OPEN) >= 4, `R-19: almejas (${count(T.CLAM) + count(T.CLAM_OPEN)})`);
  check(count(T.HULL) >= 30, `R-19: casco del barco y muelle (${count(T.HULL)})`);
  check(count(T.WATER) >= 700, `R-19: el mar del puerto (${count(T.WATER)})`);
  for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 12000, 4000);
  check(w.guardian?.kind === 'bellshell_king' && w.guardian.name === 'BELLSHELL KING', 'R-19: guardián Rey Campanacha');
  check(w.enemies.filter((e) => e.kind === 'mudskipper').length >= 4, 'R-19: saltarines del fango');
  check(w.enemies.filter((e) => e.kind === 'tidestar').length >= 4, 'R-19: estrellas de marea');
  check(w.enemies.filter((e) => e.kind === 'sawfish').length >= 4, 'R-19: peces sierra');
  check(w.music === 'tides' && BGM.has('tides'), `R-19: suena la saloma (${w.music})`);
  const tileAt = (c: number, r: number) => w.tiles[r * w.cols + c];
  const feet = () => (w.player.y + w.player.h) / REALM_TILE;
  const put = (c: number, r: number) => Engine.pe_debug(s.handle, 5, (c << 16) | r);
  const idle = (n: number) => {
    const evs: GameEvent[] = [];
    for (let f = 0; f < n; f++) {
      w.player.invuln = 99;
      evs.push(...stepRealmSession(s, input(), 700, 360));
    }
    return evs;
  };
  const press = (up: boolean) => {
    const evs = stepRealmSession(s, input(up ? { fire: true } : { spin: true }), 700, 360);
    evs.push(...idle(2));
    return evs;
  };
  const sfx = (evs: GameEvent[], id: string) => evs.some((e) => e.type === 'sfx' && e.id === id);
  // X sube la marea: el agua crece fila a fila hasta la marea alta
  put(30, 75);
  idle(4);
  check(w.tideLevel === 1 && w.tideRow === 85, `R-19: empieza con marea media (${w.tideLevel}, fila ${w.tideRow})`);
  let evs = press(true);
  check(sfx(evs, 'tide_rise') && w.tideLevel === 2 && w.tideShifts === 1, 'R-19: X sopla la caracola y sube la marea');
  const mid = w.tideRow;
  check(mid > 79, `R-19: el agua sube de a poco (${mid})`);
  idle(60);
  check(w.tideRow === 79 && tileAt(55, 79) === T.WATER, `R-19: marea alta (fila ${w.tideRow})`);
  check(tileAt(120, 88) === T.CLAM_OPEN, 'R-19: bajo el agua la almeja se abre');
  // Y dos veces: marea baja, el fondo del mar queda en seco y la almeja se cierra
  evs = press(false);
  idle(24);
  evs.push(...press(false));
  check(sfx(evs, 'tide_fall') && w.tideLevel === 0, 'R-19: Y baja la marea');
  idle(90);
  check(w.tideRow === 91 && tileAt(51, 89) === T.AIR && tileAt(100, 86) === T.AIR, `R-19: con marea baja se camina por el fondo (fila ${w.tideRow})`);
  check(tileAt(120, 88) === T.CLAM, 'R-19: en seco la almeja se cierra');
  // La balsa del pozo te sube con la marea
  put(130, 89);
  idle(20);
  const f0 = feet();
  check(tileAt(130, 89) === T.RAFT && Math.abs(f0 - 89) < 0.1, `R-19: de pie en la balsa con marea baja (${f0.toFixed(2)})`);
  press(true);
  idle(30);
  press(true);
  idle(90);
  check(feet() < 79.1 && w.raftLifts >= 8, `R-19: la balsa te sube con la marea (${feet().toFixed(2)}, ${w.raftLifts} filas)`);
  // El Rey Campanacha: en el agua no se le hace nada; con marea baja queda varado
  Engine.pe_debug(s.handle, 3, 0);
  put(300, 75);
  idle(60);
  const gd = w.guardian!;
  check(gd.active && gd.state === 0, 'R-19: el Rey nada en su laguna');
  Engine.pe_debug(s.handle, 13, 0);
  let stranded = false;
  evs = [];
  for (let f = 0; f < 200 && !stranded; f++) {
    evs.push(...idle(1));
    stranded = w.guardian!.state === 1;
  }
  check(stranded && w.kingStrands >= 1 && sfx(evs, 'king_stranded'), `R-19: con marea baja el Rey queda varado (${w.kingStrands})`);
  idle(30);
  const g2 = w.guardian!;
  const hp0 = g2.hp;
  check(g2.stun > 0, 'R-19: el Rey queda patas arriba');
  put(Math.floor((g2.x + g2.w / 2) / REALM_TILE), 84);
  idle(30);
  check(w.guardian!.hp < hp0, `R-19: le pisas la panza al Rey (${w.guardian!.hp}/${hp0})`);
  destroyRealmSession(s);
}

// R-20 Bosque de las Estaciones (3.27): X adelanta la estación y Y la
// atrasa; cada estación cambia el bosque (flores en primavera, copas en
// verano, hojarasca en otoño, nieve y hielo en invierno), los bichos
// cambian con ella y el Ciervo Anciano resbala si la charca está helada
{
  const SEASONS = 19;
  const s = createRealmSession(SEASONS, jsEngine);
  const w = s.world;
  check(w.realm === 'seasons' && w.name === 'SEASON GROVE' && w.code === 'R-20', 'R-20: Bosque de las Estaciones');
  const count = (t: number) => w.tiles.filter((v) => v === t).length;
  check(w.season === 0, `R-20: empieza en primavera (${w.season})`);
  check(count(T.BLOOM) >= 12, `R-20: flores abiertas (${count(T.BLOOM)})`);
  check(count(T.BOUGH) >= 40 && count(T.CANOPY) === 0, `R-20: ramas peladas fuera del verano (${count(T.BOUGH)})`);
  check(count(T.BARK) >= 20, `R-20: troncos de los robles (${count(T.BARK)})`);
  check(count(T.LEAF_PILE) === 0, 'R-20: sin hojarasca en primavera');
  for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 12000, 4000);
  check(w.guardian?.kind === 'elder_stag' && w.guardian.name === 'ELDER STAG', 'R-20: guardián Ciervo Anciano');
  check(w.enemies.filter((e) => e.kind === 'bumblebee').length >= 4, 'R-20: abejorros');
  check(w.enemies.filter((e) => e.kind === 'hedgehog').length >= 4, 'R-20: erizos');
  check(w.enemies.filter((e) => e.kind === 'frostling').length >= 4, 'R-20: escarchines');
  check(w.music === 'seasons' && BGM.has('seasons'), `R-20: suena la rueda del año (${w.music})`);
  const tileAt = (c: number, r: number) => w.tiles[r * w.cols + c];
  const feet = () => (w.player.y + w.player.h) / REALM_TILE;
  const put = (c: number, r: number) => Engine.pe_debug(s.handle, 5, (c << 16) | r);
  const idle = (n: number) => {
    const evs: GameEvent[] = [];
    for (let f = 0; f < n; f++) {
      w.player.invuln = 99;
      evs.push(...stepRealmSession(s, input(), 700, 360));
    }
    return evs;
  };
  const press = (next: boolean) => {
    const evs = stepRealmSession(s, input(next ? { fire: true } : { spin: true }), 700, 360);
    evs.push(...idle(2));
    return evs;
  };
  const sfx = (evs: GameEvent[], id: string) => evs.some((e) => e.type === 'sfx' && e.id === id);
  // X gira el año: verano, otoño, invierno
  put(8, 78);
  idle(4);
  check(tileAt(50, 75) === T.BLOOM, 'R-20: la flor de la terraza está abierta');
  let evs = press(true);
  check(sfx(evs, 'season_summer') && w.season === 1 && w.seasonShifts === 1, 'R-20: X trae el verano');
  check(tileAt(113, 72) === T.CANOPY && tileAt(50, 75) === T.BUD, 'R-20: en verano las copas se pisan y la flor se cierra');
  evs = press(true);
  check(w.season === 1, 'R-20: la rueda necesita enfriarse');
  idle(26);
  evs = press(true);
  check(sfx(evs, 'season_autumn') && w.season === 2, 'R-20: X trae el otoño');
  check(tileAt(173, 89) === T.LEAF_PILE && tileAt(113, 72) === T.BOUGH, 'R-20: en otoño cae la hojarasca y se pelan las copas');
  idle(26);
  evs = press(true);
  check(sfx(evs, 'season_winter') && w.season === 3, 'R-20: X trae el invierno');
  check(tileAt(251, 75) === T.SNOW && tileAt(215, 79) === T.FROZEN && tileAt(173, 89) === T.AIR, 'R-20: en invierno nieva y el lago se congela');
  idle(26);
  evs = press(false);
  check(sfx(evs, 'season_autumn') && w.season === 2 && w.seasonShifts === 4, 'R-20: Y vuelve al otoño');
  // La hojarasca te lanza muy alto
  put(173, 86);
  let top = feet();
  const bounces0 = w.leafBounces;
  for (let f = 0; f < 70; f++) {
    idle(1);
    top = Math.min(top, feet());
  }
  check(w.leafBounces > bounces0 && top < 84, `R-20: rebotas en la hojarasca (${w.leafBounces}, hasta la fila ${top.toFixed(1)})`);
  // Patinar sobre el lago helado
  Engine.pe_debug(s.handle, 14, 3);
  idle(2);
  check(w.season === 3 && tileAt(215, 79) === T.FROZEN, 'R-20: debug 14 pone el invierno');
  put(212, 79);
  idle(4);
  for (let f = 0; f < 90; f++) {
    w.player.invuln = 99;
    stepRealmSession(s, input({ right: true }), 700, 360);
  }
  check(w.iceSteps >= 2, `R-20: patinas sobre el lago (${w.iceSteps})`);
  // El Ciervo Anciano: salta el agua en primavera y resbala en el hielo
  Engine.pe_debug(s.handle, 14, 0);
  Engine.pe_debug(s.handle, 3, 0);
  const calm = (n: number) => {
    const out: GameEvent[] = [];
    for (let f = 0; f < n; f++) {
      put(268, 70);
      out.push(...idle(1));
    }
    return out;
  };
  let leapt = false;
  for (let f = 0; f < 400 && !leapt; f++) {
    calm(1);
    leapt = w.guardian!.state === 5;
  }
  check(leapt && w.stagSlips === 0, 'R-20: con la charca de agua el Ciervo la salta');
  calm(120);
  Engine.pe_debug(s.handle, 14, 3);
  evs = [];
  let down = false;
  for (let f = 0; f < 600 && !down; f++) {
    evs.push(...calm(1));
    down = w.guardian!.state === 3;
  }
  check(down && w.stagSlips >= 1 && sfx(evs, 'stag_slip'), `R-20: en invierno el Ciervo resbala en el hielo (${w.stagSlips})`);
  const g = w.guardian!;
  const hp0 = g.hp;
  check(g.stun > 0, 'R-20: el Ciervo queda caído');
  put(Math.floor((g.x + g.w / 2) / REALM_TILE), 66);
  idle(30);
  check(w.guardian!.hp < hp0, `R-20: le pisas el lomo al Ciervo (${w.guardian!.hp}/${hp0})`);
  destroyRealmSession(s);
}

// R-21 Snow Globe Village (3.28): X tilts the globe left and Y tilts it
// right, one step at a time. Loose presents slide downhill (they fill the
// icicle pit and free the snow burrow), the critters follow the tilt and
// only a sliding present knocks the Gingerbread Golem flat
{
  const GLOBE = 20;
  const s = createRealmSession(GLOBE, jsEngine);
  const w = s.world;
  check(w.realm === 'globe' && w.name === 'SNOW GLOBE VILLAGE' && w.code === 'R-21', 'R-21: Snow Globe Village');
  const count = (t: number) => w.tiles.filter((v) => v === t).length;
  check(w.tilt === 0, `R-21: the globe starts level (${w.tilt})`);
  check(count(T.GIFT) >= 18, `R-21: loose presents (${count(T.GIFT)})`);
  check(count(T.GINGER) >= 30, `R-21: gingerbread kerbs and walls (${count(T.GINGER)})`);
  for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 12000, 4000);
  check(w.guardian?.kind === 'gingerbread_golem' && w.guardian.name === 'GINGERBREAD GOLEM', 'R-21: guardian Gingerbread Golem');
  check(w.enemies.filter((e) => e.kind === 'sled_hare').length >= 4, 'R-21: sled hares');
  check(w.enemies.filter((e) => e.kind === 'gumdrop').length >= 4, 'R-21: gumdrops');
  check(w.enemies.filter((e) => e.kind === 'snow_sprite').length >= 4, 'R-21: snow sprites');
  check(w.music === 'globe' && BGM.has('globe'), `R-21: the Snow Globe Waltz plays (${w.music})`);
  const tileAt = (c: number, r: number) => w.tiles[r * w.cols + c];
  const put = (c: number, r: number) => Engine.pe_debug(s.handle, 5, (c << 16) | r);
  const idle = (n: number) => {
    const evs: GameEvent[] = [];
    for (let f = 0; f < n; f++) evs.push(...stepRealmSession(s, input(), 700, 360));
    return evs;
  };
  const press = (left: boolean) => {
    const evs = stepRealmSession(s, input(left ? { fire: true } : { spin: true }), 700, 360);
    evs.push(...idle(2));
    return evs;
  };
  const sfx = (evs: GameEvent[], id: string) => evs.some((e) => e.type === 'sfx' && e.id === id);
  check(tileAt(80, 65) === T.GIFT, 'R-21: a present blocks the burrow tunnel');
  // X tilts left, Y tilts right (one step at a time, with a cooldown)
  put(8, 78);
  idle(4);
  let evs = press(true);
  check(sfx(evs, 'globe_tilt') && w.tilt === -1 && w.tiltShifts === 1, 'R-21: X tilts the globe left');
  evs = press(false);
  check(w.tilt === -1, 'R-21: the globe needs a moment between tilts');
  idle(20);
  evs = press(false);
  check(sfx(evs, 'globe_level') && w.tilt === 0, 'R-21: Y brings it back level');
  idle(20);
  evs = press(false);
  check(w.tilt === 1 && w.tiltShifts === 3, 'R-21: Y tilts it right');
  Engine.pe_debug(s.handle, 15, 1);
  idle(2);
  check(w.tilt === 0, 'R-21: debug 15 sets the tilt');
  // Tilted left, the present in the snow burrow slides out of its tunnel
  put(93, 66);
  idle(4);
  Engine.pe_debug(s.handle, 15, 0);
  idle(150);
  check(tileAt(80, 65) !== T.GIFT && w.giftSlides >= 5, `R-21: the burrow present slides out (${w.giftSlides} slides)`);
  // Tilted right, eight presents fill the icicle pit of the Ice Gate
  Engine.pe_debug(s.handle, 15, 1);
  put(99, 72);
  idle(4);
  Engine.pe_debug(s.handle, 15, 2);
  idle(360);
  let pit = 0;
  for (let c = 114; c <= 121; c++) if (tileAt(c, 78) === T.GIFT) pit++;
  check(pit === 8, `R-21: the presents fill the icicle pit (${pit}/8)`);
  // The Golem shrugs off stomps on its icing, but a sliding present knocks it flat
  Engine.pe_debug(s.handle, 15, 1);
  Engine.pe_debug(s.handle, 3, 0);
  idle(2);
  const hover = (n: number) => {
    const out: GameEvent[] = [];
    for (let f = 0; f < n; f++) {
      put(269, 66);
      out.push(...idle(1));
    }
    return out;
  };
  hover(30);
  Engine.pe_debug(s.handle, 15, 0);
  evs = [];
  let flat = false;
  for (let f = 0; f < 600 && !flat; f++) {
    evs.push(...hover(1));
    flat = w.guardian!.state === 3;
  }
  check(flat && w.golemKnocks >= 1 && sfx(evs, 'golem_fall'), `R-21: a sliding present knocks the Golem flat (${w.golemKnocks})`);
  const g = w.guardian!;
  const hp0 = g.hp;
  check(g.stun > 0, 'R-21: the Golem lies flat for a while');
  put(Math.floor((g.x + g.w / 2) / REALM_TILE), Math.floor(g.y / REALM_TILE) - 2);
  idle(30);
  check(w.guardian!.hp < hp0, `R-21: you stomp the flat Golem (${w.guardian!.hp}/${hp0})`);
  destroyRealmSession(s);
}

// R-22 Bamboo Peaks (3.29): X waters the bamboo (a shoot grows into a stalk
// that lifts you up) and Y swings the sickle (a felled stalk falls the way
// you face and lies down as a bridge). Only a growing bamboo flips the Jade
// Mantis on its back
{
  const BAMBOO = 21;
  const s = createRealmSession(BAMBOO, jsEngine);
  const w = s.world;
  check(w.realm === 'bamboo' && w.name === 'BAMBOO PEAKS' && w.code === 'R-22', 'R-22: Bamboo Peaks');
  const count = (t: number) => w.tiles.filter((v) => v === t).length;
  check(count(T.SHOOT) >= 12, `R-22: bamboo shoots (${count(T.SHOOT)})`);
  check(count(T.BAMBOO) >= 20, `R-22: grown bamboo stalks (${count(T.BAMBOO)})`);
  check(count(T.BRIDGE) === 0, 'R-22: no bamboo bridges yet');
  for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 12000, 4000);
  check(w.guardian?.kind === 'jade_mantis' && w.guardian.name === 'JADE MANTIS', 'R-22: guardian Jade Mantis');
  check(w.enemies.filter((e) => e.kind === 'mist_frog').length >= 6, 'R-22: mist frogs');
  check(w.enemies.filter((e) => e.kind === 'kite_sparrow').length >= 5, 'R-22: kite sparrows');
  check(w.enemies.filter((e) => e.kind === 'nut_monkey').length >= 4, 'R-22: nut monkeys');
  check(w.music === 'bamboo' && BGM.has('bamboo'), `R-22: Mist on the Terraces plays (${w.music})`);
  const tileAt = (c: number, r: number) => w.tiles[r * w.cols + c];
  const put = (c: number, r: number) => Engine.pe_debug(s.handle, 5, (c << 16) | r);
  const idle = (n: number) => {
    const evs: GameEvent[] = [];
    for (let f = 0; f < n; f++) evs.push(...stepRealmSession(s, input(), 700, 360));
    return evs;
  };
  const press = (p: Partial<InputState>) => {
    const evs = stepRealmSession(s, input(p), 700, 360);
    evs.push(...idle(2));
    return evs;
  };
  const face = (right: boolean) => stepRealmSession(s, input(right ? { right: true } : { left: true }), 700, 360);
  const footRow = () => Math.round((w.player.y + w.player.h) / REALM_TILE);
  const sfx = (evs: GameEvent[], id: string) => evs.some((e) => e.type === 'sfx' && e.id === id);
  // Standing on the shoot at the foot of the cliff, X grows it and you ride it up
  put(46, 78);
  idle(4);
  let evs = press({ fire: true });
  evs.push(...idle(40));
  check(sfx(evs, 'bamboo_water') && sfx(evs, 'bamboo_grow'), 'R-22: X waters the shoot and it grows');
  check(tileAt(46, 73) === T.BAMBOO && footRow() === 73, `R-22: the stalk lifts you up (foot row ${footRow()})`);
  check(w.bambooWaters === 1 && w.bambooRides >= 5, `R-22: waters and rides are counted (${w.bambooWaters}, ${w.bambooRides})`);
  // A full stalk felled toward the ravine lies down as a bridge over the spikes
  Engine.pe_debug(s.handle, 16, 72);
  idle(2);
  check(tileAt(72, 56) === T.BAMBOO, 'R-22: debug 16 grows a stalk to its full height');
  put(70, 71);
  face(true);
  put(70, 71);
  idle(2);
  evs = press({ spin: true });
  evs.push(...idle(10));
  let bridge = 0;
  for (let c = 73; c <= 87; c++) if (tileAt(c, 70) === T.BRIDGE) bridge++;
  check(sfx(evs, 'bamboo_cut') && bridge === 15 && tileAt(72, 70) === T.SHOOT, `R-22: Y fells it into a bridge (${bridge}/15)`);
  check(w.bambooCuts === 1, 'R-22: the cut is counted');
  put(73, 70);
  for (let f = 0; f < 160; f++) stepRealmSession(s, input({ right: true }), 700, 360);
  check(w.player.x > 86 * REALM_TILE, `R-22: you cross the ravine on the bridge (col ${Math.floor(w.player.x / REALM_TILE)})`);
  // Felling the grove stalk opens the hollow behind it
  put(102, 71);
  face(true);
  put(102, 71);
  idle(30);
  press({ spin: true });
  idle(4);
  check(tileAt(104, 68) === T.AIR && tileAt(104, 70) === T.SHOOT, 'R-22: the grove stalk falls and opens the hollow');
  // The Mantis shrugs off stomps, but a bamboo growing under it flips it over
  Engine.pe_debug(s.handle, 3, 0);
  put(268, 57);
  idle(4);
  let flipped = false;
  for (let f = 0; f < 900 && !flipped; f++) {
    put(268, 57);
    idle(1);
    const g = w.guardian!;
    if (g.state === 0 && f > 20) {
      const c = [282, 290, 298].find((col) => (col + 0.5) * REALM_TILE > g.x + 8 && (col + 0.5) * REALM_TILE < g.x + g.w - 8);
      if (c !== undefined) {
        Engine.pe_debug(s.handle, 16, c);
        idle(1);
      }
    }
    flipped = w.guardian!.state === 3;
  }
  check(flipped && w.mantisFlips >= 1, `R-22: a growing bamboo flips the Mantis on its back (${w.mantisFlips})`);
  const g = w.guardian!;
  const hp0 = g.hp;
  check(g.stun > 0, 'R-22: the Mantis lies on its back for a while');
  idle(40);
  put(Math.floor((w.guardian!.x + w.guardian!.w / 2) / REALM_TILE), Math.floor(w.guardian!.y / REALM_TILE) - 2);
  idle(30);
  check(w.guardian!.hp < hp0, `R-22: you stomp the Mantis belly (${w.guardian!.hp}/${hp0})`);
  destroyRealmSession(s);
}

// R-23 Haunted Manor (3.30): X turns you into a ghost that drifts through
// haunted walls; Y, as a ghost, possesses a rattle armor (heavy enough for
// the iron plates that raise the gates) or a belfry bat (it flies while you
// hold A). A ghost's touch frightens the Phantom Duke solid; then you stomp him
{
  const MANOR = 22;
  const s = createRealmSession(MANOR, jsEngine);
  const w = s.world;
  check(w.realm === 'manor' && w.name === 'HAUNTED MANOR' && w.code === 'R-23', 'R-23: Haunted Manor');
  const count = (t: number) => w.tiles.filter((v) => v === t).length;
  check(count(T.HAUNTED) >= 40, `R-23: haunted walls (${count(T.HAUNTED)})`);
  check(count(T.SPIRIT) >= 10, `R-23: ectoplasm ledges (${count(T.SPIRIT)})`);
  check(count(T.HEAVY_PLATE) === 2 && count(T.IRON_GATE) === 20, `R-23: two heavy plates and their gates (${count(T.HEAVY_PLATE)}, ${count(T.IRON_GATE)})`);
  for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 12000, 4000);
  check(w.guardian?.kind === 'phantom_duke' && w.guardian.name === 'PHANTOM DUKE', 'R-23: guardian Phantom Duke');
  check(w.enemies.filter((e) => e.kind === 'rattle_armor').length >= 4, 'R-23: rattle armors');
  check(w.enemies.filter((e) => e.kind === 'belfry_bat').length >= 5, 'R-23: belfry bats');
  check(w.enemies.filter((e) => e.kind === 'sheet_specter').length >= 4, 'R-23: sheet specters');
  check(w.music === 'manor' && BGM.has('manor'), `R-23: the Midnight Waltz plays (${w.music})`);
  const tileAt = (c: number, r: number) => w.tiles[r * w.cols + c];
  const put = (c: number, r: number) => Engine.pe_debug(s.handle, 5, (c << 16) | r);
  const idle = (n: number) => {
    const evs: GameEvent[] = [];
    for (let f = 0; f < n; f++) evs.push(...stepRealmSession(s, input(), 700, 360));
    return evs;
  };
  const press = (p: Partial<InputState>) => {
    const evs = stepRealmSession(s, input(p), 700, 360);
    evs.push(...idle(2));
    return evs;
  };
  const walk = (right: boolean, n: number) => {
    for (let f = 0; f < n; f++) stepRealmSession(s, input(right ? { right: true } : { left: true }), 700, 360);
  };
  const col = () => Math.floor((w.player.x + w.player.w / 2) / REALM_TILE);
  const sfx = (evs: GameEvent[], id: string) => evs.some((e) => e.type === 'sfx' && e.id === id);
  const nearest = (kind: string, c: number) => {
    let best: (typeof w.enemies)[number] | undefined;
    for (const e of w.enemies) if (e.kind === kind && (!best || Math.abs(e.x / REALM_TILE - c) < Math.abs(best.x / REALM_TILE - c))) best = e;
    return best!;
  };
  // Your body bumps into the haunted front door; a ghost drifts right through
  put(41, 72);
  idle(4);
  walk(true, 90);
  check(col() < 45, `R-23: your body can't pass the haunted door (col ${col()})`);
  put(41, 72);
  idle(2);
  let evs = press({ fire: true });
  check(sfx(evs, 'ghost_on') && w.ghostTimer > 0 && w.ghostShifts === 1, `R-23: X turns you into a ghost (${w.ghostTimer})`);
  walk(true, 90);
  check(col() >= 48, `R-23: the ghost drifts through the haunted door (col ${col()})`);
  evs = press({ fire: true });
  check(sfx(evs, 'ghost_off') && w.ghostTimer === 0, 'R-23: X turns you back');
  // Y, as a ghost, possesses a rattle armor; the armor presses the heavy plate
  let a = nearest('rattle_armor', 64);
  put(Math.floor((a.x + a.w / 2) / REALM_TILE), Math.round((a.y + a.h) / REALM_TILE));
  Engine.pe_debug(s.handle, 17, 1);
  a = nearest('rattle_armor', 64);
  put(Math.floor((a.x + a.w / 2) / REALM_TILE), Math.round((a.y + a.h) / REALM_TILE));
  evs = press({ spin: true });
  check(sfx(evs, 'possess') && w.possess === 1 && w.possessions === 1 && w.ghostTimer === 0, `R-23: Y possesses the armor (${w.possess})`);
  put(171, 72);
  evs = idle(30);
  check(tileAt(171, 72) === T.HEAVY_DOWN && sfx(evs, 'plate_clunk') && sfx(evs, 'gate_raise'), 'R-23: the armor presses the heavy plate');
  let up = 0;
  for (let r = 62; r <= 71; r++) if (tileAt(174, r) === T.GATE_UP) up++;
  check(up === 10 && w.platesPressed === 1, `R-23: the iron gate rises (${up}/10)`);
  evs = press({ spin: true });
  check(sfx(evs, 'unpossess') && w.possess === 0, 'R-23: Y leaves the armor');
  // Your body is too light for the other plate
  put(181, 72);
  idle(60);
  check(tileAt(181, 72) === T.HEAVY_PLATE && tileAt(186, 70) === T.IRON_GATE, 'R-23: your body is too light for a heavy plate');
  // A possessed bat flies up while you hold A
  const b = nearest('belfry_bat', 201);
  put(Math.floor((b.x + b.w / 2) / REALM_TILE), Math.floor((b.y + b.h) / REALM_TILE) + 1);
  Engine.pe_debug(s.handle, 17, 2);
  idle(1);
  check(w.possess === 2, 'R-23: you possess a belfry bat');
  const y0 = w.player.y;
  for (let f = 0; f < 90; f++) stepRealmSession(s, input({ jump: true }), 700, 360);
  check(w.player.y < y0 - 5 * REALM_TILE, `R-23: the bat flies up while you hold A (${Math.round((y0 - w.player.y) / REALM_TILE)} rows)`);
  Engine.pe_debug(s.handle, 17, 0);
  idle(1);
  check(w.possess === 0 && w.ghostTimer === 0, 'R-23: debug 17 brings you back to your body');
  // A ghost's touch makes a sheet specter vanish
  put(70, 72);
  idle(3);
  Engine.pe_debug(s.handle, 17, 1);
  let spooked = false;
  for (let f = 0; f < 200 && !spooked; f++) {
    const sp = nearest('sheet_specter', 76);
    if (!sp) break;
    put(Math.floor((sp.x + sp.w / 2) / REALM_TILE), Math.round((sp.y + sp.h) / REALM_TILE));
    evs = idle(1);
    spooked = w.specterSpooks >= 1;
  }
  check(spooked && sfx(evs, 'specter_poof'), `R-23: a ghost spooks a sheet specter away (${w.specterSpooks})`);
  Engine.pe_debug(s.handle, 17, 0);
  // The Phantom Duke: a ghost's touch frightens him solid, then you stomp him
  Engine.pe_debug(s.handle, 3, 0);
  put(244, 72);
  idle(4);
  Engine.pe_debug(s.handle, 17, 1);
  let frightened = false;
  for (let f = 0; f < 400 && !frightened; f++) {
    const g = w.guardian!;
    put(Math.floor((g.x + g.w / 2) / REALM_TILE), Math.min(72, Math.round((g.y + g.h * 0.75) / REALM_TILE)));
    evs = idle(1);
    frightened = w.guardian!.state === 3;
  }
  check(frightened && w.dukeSpooks >= 1 && sfx(evs, 'duke_spooked'), `R-23: a ghost spooks the Duke solid (${w.dukeSpooks})`);
  const hp0 = w.guardian!.hp;
  put(243, 72);
  idle(2);
  press({ fire: true });
  check(w.ghostTimer === 0, 'R-23: back in your body to stomp him');
  idle(40);
  const g = w.guardian!;
  put(Math.floor((g.x + g.w / 2) / REALM_TILE), Math.floor(g.y / REALM_TILE) - 2);
  idle(30);
  check(w.guardian!.hp < hp0, `R-23: you stomp the frightened Duke (${w.guardian!.hp}/${hp0})`);
  destroyRealmSession(s);
}

// R-24 Temple of Ages (3.31): the hourglass rewinds (X) or ages (Y) the thing
// right in front of you. Rubble stands back up as a wall and walls crumble,
// rotten planks are mended and rot again, saplings grow into trees and then
// ancient trees, and critters turn young (harmless) or old. Time can't touch
// the Eon Sphinx, but aging the plank bridge under it drops it into the pit
{
  const TEMPLE = 23;
  const s = createRealmSession(TEMPLE, jsEngine);
  const w = s.world;
  check(w.realm === 'temple' && w.name === 'TEMPLE OF AGES' && w.code === 'R-24', 'R-24: Temple of Ages');
  const count = (t: number) => w.tiles.filter((v) => v === t).length;
  check(count(T.RUIN) >= 20 && count(T.RUBBLE) >= 40, `R-24: ancient walls and rubble (${count(T.RUIN)}, ${count(T.RUBBLE)})`);
  check(count(T.ROTTEN) >= 18 && count(T.PLANKS) === 6, `R-24: rotten bridges and the Sphinx's plank bridge (${count(T.ROTTEN)}, ${count(T.PLANKS)})`);
  check(count(T.SAPLING) >= 7, `R-24: saplings (${count(T.SAPLING)})`);
  for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 12000, 4000);
  check(w.guardian?.kind === 'eon_sphinx' && w.guardian.name === 'EON SPHINX', 'R-24: guardian Eon Sphinx');
  check(w.enemies.filter((e) => e.kind === 'sun_scarab').length >= 6, 'R-24: sun scarabs');
  check(w.enemies.filter((e) => e.kind === 'dust_mummy').length >= 5, 'R-24: dust mummies');
  check(w.enemies.filter((e) => e.kind === 'glyph_hawk').length >= 5, 'R-24: glyph hawks');
  check(w.music === 'temple' && BGM.has('temple'), `R-24: Sands of the Ages plays (${w.music})`);
  const tileAt = (c: number, r: number) => w.tiles[r * w.cols + c];
  const put = (c: number, r: number) => Engine.pe_debug(s.handle, 5, (c << 16) | r);
  /** Rewinds or ages one cell (debug 18); the view catches up a frame later */
  const cell = (c: number, r: number, older: boolean) => {
    const ok = Engine.pe_debug(s.handle, 18, (c << 16) | (r << 1) | (older ? 1 : 0));
    stepRealmSession(s, input(), 700, 360);
    return ok;
  };
  const idle = (n: number) => {
    const evs: GameEvent[] = [];
    for (let f = 0; f < n; f++) evs.push(...stepRealmSession(s, input(), 700, 360));
    return evs;
  };
  const press = (p: Partial<InputState>) => {
    const evs = stepRealmSession(s, input(p), 700, 360);
    evs.push(...idle(2));
    return evs;
  };
  const walk = (right: boolean, n: number) => {
    for (let f = 0; f < n; f++) stepRealmSession(s, input(right ? { right: true } : { left: true }), 700, 360);
  };
  /** Stands at (c, foot) looking right (or left), with the hourglass ready */
  const stand = (c: number, r: number, right = true) => {
    put(c, r);
    idle(20);
    stepRealmSession(s, input(right ? { right: true } : { left: true }), 700, 360);
    put(c, r);
    idle(2);
  };
  const col = () => Math.floor((w.player.x + w.player.w / 2) / REALM_TILE);
  const foot = () => Math.round((w.player.y + w.player.h) / REALM_TILE);
  const sfx = (evs: GameEvent[], id: string) => evs.some((e) => e.type === 'sfx' && e.id === id);
  // X rewinds the fallen stairs up the cliff: they stand up as one piece
  stand(50, 74);
  let evs = press({ fire: true });
  check(sfx(evs, 'time_rewind') && sfx(evs, 'ruin_rise') && w.timeRewinds === 1, `R-24: X rewinds the rubble (${w.timeRewinds})`);
  check(tileAt(51, 72) === T.RUIN && tileAt(55, 68) === T.RUIN, 'R-24: the whole staircase stands up again');
  // Y ages the sealed temple door into rubble you walk through
  stand(76, 66);
  evs = press({ spin: true });
  check(sfx(evs, 'time_age') && sfx(evs, 'ruin_crumble') && w.timeAges === 1, `R-24: Y crumbles the sealed door (${w.timeAges})`);
  check(tileAt(78, 63) === T.RUBBLE && tileAt(79, 65) === T.RUBBLE, 'R-24: the door is rubble now');
  walk(true, 60);
  check(col() > 81, `R-24: into the temple (col ${col()})`);
  // X mends the rotten bridge; you walk across, and Y rots it again
  stand(108, 66);
  evs = press({ fire: true });
  check(sfx(evs, 'bridge_mend') && tileAt(110, 66) === T.PLANKS && tileAt(120, 66) === T.PLANKS, 'R-24: X mends the rotten bridge');
  walk(true, 150);
  check(col() > 121 && foot() === 66, `R-24: across the mended bridge (col ${col()}, row ${foot()})`);
  check(cell(115, 66, true) === 1 && tileAt(115, 66) === T.ROTTEN, 'R-24: aging the bridge rots it');
  // Y grows the plateau sapling into a tree; again, an ancient tree
  stand(68, 66);
  evs = press({ spin: true });
  check(sfx(evs, 'tree_grow') && tileAt(68, 63) === T.CROWN && tileAt(67, 63) === T.CROWN, 'R-24: Y grows the sapling into a palm');
  check(cell(68, 65, true) === 1 && tileAt(68, 60) === T.CROWN && tileAt(68, 63) === T.TRUNK, 'R-24: aged again, an ancient tree');
  check(w.ancientTrees === 1, `R-24: ancient trees counted (${w.ancientTrees})`);
  check(cell(68, 65, false) === 1 && cell(68, 65, false) === 1 && tileAt(68, 65) === T.SAPLING && tileAt(68, 63) === T.AIR, 'R-24: rewound twice, a sapling again');
  // The old floor past the Root Court gives way: down into the Sunken Archive
  check(cell(190, 66, true) === 1 && tileAt(190, 66) === T.RUBBLE && tileAt(193, 67) === T.RUBBLE, 'R-24: the old floor crumbles');
  stand(188, 66);
  walk(true, 30);
  idle(40);
  check(foot() === 74, `R-24: you drop into the Sunken Archive (row ${foot()})`);
  // Critters: rewound, a scarab is an egg; aged twice, a fossil; a mummy turns to dust
  // (the view only lists the critters near the camera)
  const nearest = (kind: string, c: number) => {
    let best: (typeof w.enemies)[number] | undefined;
    for (const e of w.enemies) if (e.kind === kind && (!best || Math.abs(e.x / REALM_TILE - c) < Math.abs(best.x / REALM_TILE - c))) best = e;
    return best!;
  };
  put(168, 66);
  idle(10);
  let sc = nearest('sun_scarab', 172);
  stand(Math.floor((sc.x + sc.w / 2) / REALM_TILE) - 2, Math.round((sc.y + sc.h) / REALM_TILE));
  evs = press({ fire: true });
  sc = w.enemies.find((e) => e.idx === sc.idx)!;
  check(sfx(evs, 'critter_young') && sc.state === 8, `R-24: a rewound scarab is an egg (${sc.state})`);
  put(272, 66);
  idle(10);
  const mu = nearest('dust_mummy', 275);
  // (from 4 columns away, so it doesn't lunge at you first)
  const mc = Math.floor((mu.x + mu.w / 2) / REALM_TILE);
  stand(mc + 4, Math.round((mu.y + mu.h) / REALM_TILE), false);
  const aged0 = w.crittersAged;
  evs = press({ spin: true });
  check(sfx(evs, 'mummy_dust') && w.crittersAged > aged0, `R-24: an aged mummy crumbles to dust (${w.crittersAged})`);
  // The Eon Sphinx: rot the plank bridge while it prowls across, then stomp it
  Engine.pe_debug(s.handle, 3, 0);
  put(224, 66);
  idle(4);
  let crashed = false;
  for (let f = 0; f < 3000 && !crashed; f++) {
    const g = w.guardian!;
    const gx = (g.x + g.w / 2) / REALM_TILE;
    if (f % 30 === 0) put(gx > 241 ? 223 : 259, 66);
    evs = idle(1);
    if (w.guardian!.state === 0 && gx > 238.6 && gx < 243.4 && tileAt(240, 66) === T.PLANKS) {
      cell(240, 66, true);
      evs = idle(3);
    }
    crashed = w.guardian!.state === 3;
  }
  check(crashed && w.sphinxFalls === 1, `R-24: the rotten bridge drops the Sphinx into the pit (${w.sphinxFalls})`);
  const hp0 = w.guardian!.hp;
  idle(20);
  const g = w.guardian!;
  put(Math.floor((g.x + g.w / 2) / REALM_TILE), Math.floor(g.y / REALM_TILE) - 2);
  idle(30);
  check(w.guardian!.hp < hp0, `R-24: you stomp the Sphinx in the pit (${w.guardian!.hp}/${hp0})`);
  destroyRealmSession(s);
}

// R-25 Pastel Reverie (3.34): X blinks. With your eyes open the waking layer
// (hedges, balconies, tellies and duckies) is solid and the dream layer
// (stairs to nowhere, moths and doorlings) is a faint picture; with your eyes
// closed it's the other way round. Y plants the memory door, takes you back to
// it from anywhere, or folds it up. The Dreaming Set only exists in the waking
// world: close your eyes, climb the walkway of dreams over it and open them.
{
  const REVERIE = 24;
  const s = createRealmSession(REVERIE, jsEngine);
  const w = s.world;
  check(w.realm === 'reverie' && w.name === 'PASTEL REVERIE' && w.code === 'R-25', 'R-25: Pastel Reverie');
  const count = (t: number) => w.tiles.filter((v) => v === t).length;
  const dream0 = count(T.DREAM_FAINT);
  const wake0 = count(T.WAKE_SOLID);
  check(dream0 >= 40 && wake0 >= 20 && count(T.CHECKER) >= 100, `R-25: dream tiles, waking tiles and checkerboards (${dream0}, ${wake0}, ${count(T.CHECKER)})`);
  check(count(T.DREAM_SOLID) === 0 && count(T.WAKE_FAINT) === 0 && !w.eyesClosed, 'R-25: you arrive with your eyes open');
  for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 12000, 4000);
  check(w.guardian?.kind === 'dreaming_set' && w.guardian.name === 'THE DREAMING SET', 'R-25: guardian The Dreaming Set');
  check(w.enemies.filter((e) => e.kind === 'pool_ducky').length >= 5, 'R-25: pool duckies');
  check(w.enemies.filter((e) => e.kind === 'floatie_telly').length >= 5, 'R-25: floatie tellies');
  check(w.enemies.filter((e) => e.kind === 'daydream_moth').length >= 4, 'R-25: daydream moths');
  check(w.enemies.filter((e) => e.kind === 'doorling').length >= 4, 'R-25: doorlings');
  check(w.music === 'reverie' && BGM.has('reverie'), `R-25: Afternoon Nap plays (${w.music})`);
  const tileAt = (c: number, r: number) => w.tiles[r * w.cols + c];
  const put = (c: number, r: number) => Engine.pe_debug(s.handle, 5, (c << 16) | r);
  const idle = (n: number) => {
    const evs: GameEvent[] = [];
    for (let f = 0; f < n; f++) evs.push(...stepRealmSession(s, input(), 700, 360));
    return evs;
  };
  const press = (p: Partial<InputState>) => {
    const evs = stepRealmSession(s, input(p), 700, 360);
    evs.push(...idle(2));
    return evs;
  };
  const walk = (right: boolean, n: number) => {
    for (let f = 0; f < n; f++) stepRealmSession(s, input(right ? { right: true } : { left: true }), 700, 360);
  };
  const stand = (c: number, r: number) => {
    put(c, r);
    idle(20);
  };
  /** Opens (false) or closes (true) your eyes at once (debug 20) */
  const eyes = (closed: boolean) => {
    Engine.pe_debug(s.handle, 20, closed ? 1 : 0);
    idle(1);
  };
  const col = () => Math.floor((w.player.x + w.player.w / 2) / REALM_TILE);
  const foot = () => Math.round((w.player.y + w.player.h) / REALM_TILE);
  const sfx = (evs: GameEvent[], id: string) => evs.some((e) => e.type === 'sfx' && e.id === id);
  // X blinks: the two layers swap
  stand(30, 74);
  let evs = press({ fire: true });
  check(sfx(evs, 'blink_close') && w.eyesClosed && w.blinks === 1, `R-25: X closes your eyes (${w.blinks})`);
  check(count(T.DREAM_SOLID) === dream0 && count(T.WAKE_FAINT) === wake0, 'R-25: the dream turns solid and the waking world faint');
  idle(16);
  evs = press({ fire: true });
  check(sfx(evs, 'blink_open') && !w.eyesClosed && count(T.DREAM_FAINT) === dream0 && count(T.WAKE_SOLID) === wake0, 'R-25: X again opens them');
  // The hedge past the Stairway Field is only there while you're awake
  stand(97, 74);
  walk(true, 50);
  check(col() < 100, `R-25: the waking hedge stops you (col ${col()})`);
  eyes(true);
  walk(true, 50);
  check(col() > 102, `R-25: with your eyes closed you walk through it (col ${col()})`);
  // The stairway to nowhere holds you only in the dream
  eyes(false);
  stand(62, 72);
  idle(30);
  check(foot() === 74, `R-25: awake, you fall through the dream steps (row ${foot()})`);
  eyes(true);
  stand(62, 72);
  idle(30);
  check(foot() === 72, `R-25: dreaming, you stand on them (row ${foot()})`);
  stand(76, 60);
  check(foot() === 60, `R-25: up on the ledge of the lone door (row ${foot()})`);
  // A layer never shuts you in: open your eyes inside the hedge, step out and it's back
  stand(100, 74);
  eyes(false);
  check(tileAt(100, 73) === T.WAKE_FAINT, 'R-25: the hedge waits for you to step out');
  walk(false, 30);
  idle(2);
  check(tileAt(100, 73) === T.WAKE_SOLID, 'R-25: ...and then it is a hedge again');
  // Y plants the memory door; Y far away takes you back; Y next to it folds it
  stand(30, 74);
  evs = press({ spin: true });
  check(sfx(evs, 'door_plant') && w.doorC === 30 && w.doorR === 74, `R-25: Y plants the memory door (${w.doorC}, ${w.doorR})`);
  stand(150, 74);
  idle(30);
  evs = press({ spin: true });
  check(sfx(evs, 'door_through') && col() === 30 && foot() === 74 && w.doorTrips === 1, `R-25: Y takes you back through it (col ${col()}, ${w.doorTrips})`);
  idle(30);
  evs = press({ spin: true });
  check(sfx(evs, 'door_fold') && w.doorC === -1, 'R-25: Y next to it folds it up');
  // The Blinking Bridge: jump off a waking slab and blink in mid-air onto a dream slab
  stand(248, 74);
  stepRealmSession(s, input({ right: true, jump: true }), 700, 360);
  for (let f = 0; f < 60; f++) {
    stepRealmSession(s, input(f === 10 ? { right: true, fire: true } : f < 4 ? { right: true, jump: true } : { right: true }), 700, 360);
    if (f > 12 && w.player.onGround) break;
  }
  idle(2);
  check(w.eyesClosed && foot() === 74 && col() >= 251 && col() <= 256, `R-25: across the gap onto a dream slab (col ${col()}, row ${foot()})`);
  // Critters live in one layer: a telly spits static while you're awake
  eyes(false);
  const nearest = (kind: string, c: number) => {
    let best: (typeof w.enemies)[number] | undefined;
    for (const e of w.enemies) if (e.kind === kind && (!best || Math.abs(e.x / REALM_TILE - c) < Math.abs(best.x / REALM_TILE - c))) best = e;
    return best!;
  };
  put(88, 74);
  idle(10);
  const tv = nearest('floatie_telly', 92);
  let spark = false;
  for (let f = 0; f < 200 && !spark; f++) {
    put(Math.floor((tv.x + tv.w / 2) / REALM_TILE) + 3, 70);
    evs = idle(1);
    spark = sfx(evs, 'telly_static') || w.projectiles.some((p) => p.kind === 'static_spark');
  }
  check(spark, 'R-25: a floatie telly spits static');
  // 3.54: hold X to dream deeper, wake up with a jolt; lone doors lead elsewhere
  eyes(false);
  put(40, 74);
  idle(20);
  let deepEv: GameEvent[] = [];
  for (let f = 0; f < 40; f++) deepEv.push(...stepRealmSession(s, input({ fire: true }), 700, 360));
  check(w.deep > 0 && w.eyesClosed && deepEv.some((e) => e.type === 'sfx' && e.id === 'deep_in'), `R-25: hold X and you sink into the deep dream (${w.deep})`);
  idle(120);
  check(count(T.DREAM_FAINT) === 0 && count(T.WAKE_FAINT) === 0 && w.music === 'liminal' && BGM.has('liminal'), `R-25: both layers are solid down there, and You Have Been Here Before plays (${w.music})`);
  deepEv = press({ fire: true });
  check(w.deep === 0 && !w.eyesClosed && w.player.vy < -5 && deepEv.some((e) => e.type === 'sfx' && e.id === 'deep_out'), `R-25: the jolt wakes you up and throws you high (${w.player.vy})`);
  put(50, 74);
  idle(20);
  check(w.oddDoor, 'R-25: the lone door shows its sign');
  const doorEv = press({ up: true });
  idle(20);
  check(foot() === 41 && doorEv.some((e) => e.type === 'sfx' && e.id === 'wrong_door'), `R-25: it leads to the street that hangs (row ${foot()})`);
  check((w.oddSeen & 0b111) === 0b111, `R-25: three oddities found (${w.oddSeen.toString(2)})`);
  eyes(false);
  // The Dreaming Set: a dream can't touch it; drop on it from the walkway of dreams
  Engine.pe_debug(s.handle, 3, 0);
  put(318, 74);
  idle(10);
  const hp0 = w.guardian!.hp;
  eyes(true);
  let g = w.guardian!;
  put(Math.floor((g.x + g.w / 2) / REALM_TILE), 64);
  idle(3);
  check(foot() === 64, `R-25: dreaming, you stand on the walkway over the Set (row ${foot()})`);
  g = w.guardian!;
  put(Math.floor((g.x + g.w / 2) / REALM_TILE), 64);
  idle(1);
  eyes(false);
  idle(20);
  check(w.guardian!.hp < hp0 && w.setDrops === 1, `R-25: you open your eyes and drop onto the Set (${w.guardian!.hp}/${hp0}, ${w.setDrops})`);
  check(w.guardian!.state === 1, 'R-25: after a drop it dashes away');
  destroyRealmSession(s);
}

// R-26 Humming Halls (3.35): X is the light switch. In the dark the filing
// cabinets shuffle towards you, the flicker tubes fall, the swivel chairs
// roll and the caution hoppers freeze. Y is the chalk: next to a seam it
// draws a door that opens it, anywhere else it leaves a mark (a mark in the
// Looping Hallway stops it from looping). Old Flicker rides its ceiling
// rail: switch the lights off, wait for its battery to run out and stomp it
// while it lies on the floor.
{
  const HALLS = 25;
  const s = createRealmSession(HALLS, jsEngine);
  const w = s.world;
  check(w.realm === 'halls' && w.name === 'HUMMING HALLS' && w.code === 'R-26', 'R-26: Humming Halls');
  const count = (t: number) => w.tiles.filter((v) => v === t).length;
  check(count(T.CARPET) >= 300 && count(T.HALL_WALL) >= 1000 && count(T.POOL_TILE) >= 60, `R-26: carpet, wallpaper and pool tiles (${count(T.CARPET)}, ${count(T.HALL_WALL)}, ${count(T.POOL_TILE)})`);
  check(count(T.SEAM) >= 20 && count(T.SEAM_OPEN) === 0 && count(T.CABINET) >= 5 && !w.lightsOff, 'R-26: closed seams, filing cabinets, and the lights are on');
  for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 12000, 4000);
  check(w.guardian?.kind === 'old_flicker' && w.guardian.name === 'OLD FLICKER', 'R-26: guardian Old Flicker');
  for (const [k, n] of [['flicker_tube', 5], ['swivel_chair', 5], ['caution_hopper', 4], ['buzzfly', 5]] as const) {
    check(w.enemies.filter((e) => e.kind === k).length >= n, `R-26: ${k}`);
  }
  check(w.music === 'halls' && BGM.has('halls'), `R-26: Fluorescent Hum plays (${w.music})`);
  check(w.decor.some((d) => d.kind === 'exit_sign') && w.decor.some((d) => d.kind === 'false_exit') && w.decor.some((d) => d.kind === 'wall_door'), 'R-26: exit signs, lying exit signs and doors into walls');
  const tileAt = (c: number, r: number) => w.tiles[r * w.cols + c];
  const put = (c: number, r: number) => Engine.pe_debug(s.handle, 5, (c << 16) | r);
  const idle = (n: number) => {
    const evs: GameEvent[] = [];
    for (let f = 0; f < n; f++) {
      w.player.invuln = 99;
      evs.push(...stepRealmSession(s, input(), 700, 360));
    }
    return evs;
  };
  const press = (p: Partial<InputState>) => {
    const evs = stepRealmSession(s, input(p), 700, 360);
    evs.push(...idle(2));
    return evs;
  };
  const walk = (right: boolean, n: number) => {
    for (let f = 0; f < n; f++) stepRealmSession(s, input(right ? { right: true } : { left: true }), 700, 360);
  };
  const stand = (c: number, r: number) => {
    put(c, r);
    idle(20);
  };
  /** Switches the lights off (true) or on (false) at once (debug 21) */
  const lights = (off: boolean) => {
    Engine.pe_debug(s.handle, 21, off ? 1 : 0);
    idle(1);
  };
  const col = () => Math.floor((w.player.x + w.player.w / 2) / REALM_TILE);
  const foot = () => Math.round((w.player.y + w.player.h) / REALM_TILE);
  const sfx = (evs: GameEvent[], id: string) => evs.some((e) => e.type === 'sfx' && e.id === id);
  // X flips the switch, and again after its cooldown
  stand(10, 74);
  let evs = press({ fire: true });
  check(sfx(evs, 'lights_off') && w.lightsOff && w.switchesFlipped === 1, `R-26: X switches the lights off (${w.switchesFlipped})`);
  idle(24);
  evs = press({ fire: true });
  check(sfx(evs, 'lights_on') && !w.lightsOff && w.switchesFlipped === 2, 'R-26: X again switches them back on');
  // The filing cabinet of the Break Room only moves in the dark, towards you
  stand(41, 74);
  idle(120);
  check(tileAt(37, 73) === T.CABINET, 'R-26: with the lights on the cabinet sits still');
  lights(true);
  idle(160);
  check(tileAt(37, 73) === T.AIR && tileAt(40, 73) === T.CABINET, 'R-26: in the dark it shuffles over and stops next to you');
  lights(false);
  // Chalk on the stairs opens the stairwell into the ceiling
  stand(62, 70);
  evs = press({ spin: true });
  check(sfx(evs, 'seam_open') && tileAt(62, 68) === T.SEAM_OPEN && tileAt(77, 59) === T.SEAM_OPEN && w.seamsOpened === 1, `R-26: Y draws a door on the seam and the stairwell opens (${w.seamsOpened})`);
  // Away from seams, Y leaves a chalk mark
  stand(30, 74);
  idle(20);
  evs = press({ spin: true });
  check(sfx(evs, 'chalk_draw') && w.chalkMarks.length === 1 && w.chalkDrawn === 1, `R-26: Y leaves a chalk mark (${w.chalkMarks.length})`);
  // The Looping Hallway puts you back at its start until you mark it
  stand(125, 63);
  walk(true, 700);
  check(col() >= 99 && col() <= 141 && foot() === 63 && !w.loopBroken, `R-26: the hallway loops (col ${col()})`);
  idle(20);
  evs = press({ spin: true });
  check(sfx(evs, 'loop_break') && w.loopBroken, 'R-26: a chalk mark breaks the loop');
  walk(true, 400);
  check(col() > 160, `R-26: ...and the hallway lets you through (col ${col()})`);
  // Critters change with the lights: a chair still in the light, rolling in the dark
  const nearest = (kind: string, c: number) => {
    let best: (typeof w.enemies)[number] | undefined;
    for (const e of w.enemies) if (e.kind === kind && (!best || Math.abs(e.x / REALM_TILE - c) < Math.abs(best.x / REALM_TILE - c))) best = e;
    return best!;
  };
  stand(196, 74);
  const chair = nearest('swivel_chair', 200);
  const cx0 = chair.x;
  idle(40);
  check(Math.abs(chair.x - cx0) < 1, 'R-26: a swivel chair sits still in the light');
  lights(true);
  idle(30);
  check(Math.abs(chair.x - cx0) > 20, `R-26: in the dark it rolls after you (${Math.round(chair.x - cx0)})`);
  lights(false);
  // 3.54: slip through a ceiling, take a wrong door, and the Tenant walks
  // only while you look away
  stand(110, 63);
  stepRealmSession(s, input({ up: true }), 700, 360);
  evs = press({ up: true, spin: true });
  idle(20);
  check(sfx(evs, 'slip') && foot() === 51 && (w.oddSeen & 0b11) === 0b11, `R-26: ▲ + Y slips through the ceiling into the indoor meadow (row ${foot()}, ${w.oddSeen.toString(2)})`);
  stand(85, 51);
  check(w.oddDoor, 'R-26: its door shows the sign');
  evs = press({ up: true });
  idle(20);
  check(sfx(evs, 'wrong_door') && foot() === 74 && Math.abs(col() - 252) <= 1, `R-26: and it leads to the Stockroom (${col()}, ${foot()})`);
  stand(24, 74);
  Engine.pe_debug(s.handle, 21, 2);
  walk(true, 4);
  for (let f = 0; f < 60 && !w.tenant; f++) idle(1);
  const tx0 = w.tenant?.x ?? 0;
  idle(40);
  const tx1 = w.tenant?.x ?? 0;
  check(tx0 > 0 && tx1 > tx0 + 20, `R-26: in the dark the Tenant walks up behind you (${tx0} -> ${tx1})`);
  walk(false, 2);
  const tx2 = w.tenant?.x ?? 0;
  idle(40);
  check(w.tenant != null && Math.abs(w.tenant.x - tx2) < 3, `R-26: look at him and he stands still (${tx2} -> ${w.tenant?.x})`);
  lights(false);
  // Old Flicker: nothing reaches it on its rail; in the dark it falls
  Engine.pe_debug(s.handle, 3, 0);
  const mid = 327;
  put(mid, 74);
  idle(10);
  const hp0 = w.guardian!.hp;
  check(w.guardian!.state === 0 && w.guardian!.y < 52 * REALM_TILE, 'R-26: Old Flicker rides its ceiling rail');
  /** Lights off and wait until it lies dazed on the floor, staying out from under it */
  const dropIt = () => {
    lights(true);
    for (let f = 0; f < 240 && w.guardian!.state !== 3; f++) {
      const g = w.guardian!;
      put(g.x + g.w / 2 > mid * REALM_TILE ? 313 : 341, 74);
      idle(1);
    }
    return w.guardian!.state === 3;
  };
  const stompIt = () => {
    const g = w.guardian!;
    put(Math.floor((g.x + g.w / 2) / REALM_TILE), 71);
    return idle(24);
  };
  check(dropIt() && w.flickerFalls === 1, `R-26: with the lights off it runs out of battery and crashes down (${w.flickerFalls})`);
  stompIt();
  check(w.guardian!.hp < hp0 && !w.lightsOff, `R-26: a stomp hurts it, and it switches the lights back on (${w.guardian!.hp}/${hp0})`);
  idle(200);
  check(w.guardian!.state === 0, 'R-26: it climbs back onto its rail');
  for (let round = 0; round < 10 && !w.guardian!.defeated; round++) {
    dropIt();
    stompIt();
    idle(200);
  }
  check(w.guardian!.defeated, `R-26: Old Flicker is beaten (${w.flickerFalls} falls)`);
  // The rematch: its fury is beaten the same way
  const gc = Math.floor(w.gongX / REALM_TILE);
  const gr = Math.round(w.gongY / REALM_TILE);
  lights(false);
  put(gc, gr);
  idle(6);
  stepRealmSession(s, input({ up: true }), 700, 360);
  idle(2);
  check(w.fury && w.guardian!.phase === 2 && w.guardian!.state === 0, 'R-26: the gong wakes Old Flicker\'s fury');
  let most = 0;
  for (let f = 0; f < 240; f++) {
    put(mid, 74);
    idle(1);
    most = Math.max(most, w.projectiles.filter((p) => p.kind === 'buzz_spark').length);
  }
  check(most >= 3, `R-26: in its fury it drops three sparks at a time (${most})`);
  for (let round = 0; round < 14 && w.fury; round++) {
    dropIt();
    stompIt();
    idle(200);
  }
  check(!w.fury && w.furyWins === 1, `R-26: its fury is tamed (${w.furyWins})`);
  destroyRealmSession(s);
}

// R-27 Corrupted Cartridge (3.36): Y copies the data block next to you onto
// the clipboard (it stays where it is) and X pastes a copy in front of you;
// only three copies exist at once. Pasted bricks bridge the static pits,
// bounce bytes spring you up the Overflow Stairs and into the hidden debug
// menu, and heavy bytes press the byte plates that open the corrupted gates.
// The Fragmented Sprite can't be stomped: copy one of its shards and paste
// it into the Checksum Altar.
{
  const CART = 26;
  const s = createRealmSession(CART, jsEngine);
  const w = s.world;
  check(w.realm === 'cartridge' && w.name === 'CORRUPTED CARTRIDGE' && w.code === 'R-27', 'R-27: Corrupted Cartridge');
  const count = (t: number) => w.tiles.filter((v) => v === t).length;
  check(count(T.GLITCH_GROUND) > 250 && count(T.STATIC) >= 120 && count(T.MISSING) > 200, `R-27: glitched ground, static pits and missing textures (${count(T.GLITCH_GROUND)}, ${count(T.STATIC)}, ${count(T.MISSING)})`);
  const tileAt = (c: number, r: number) => w.tiles[r * w.cols + c];
  check(tileAt(29, 73) === T.DATA_BRICK && tileAt(31, 73) === T.BOUNCE_BYTE && tileAt(33, 73) === T.HEAVY_BYTE, 'R-27: the sample shelf of data blocks in the Debug Room');
  check(count(T.BYTE_PLATE) === 2 && count(T.GLITCH_GATE) === 20 && count(T.ALTAR) === 1 && w.clipboard === 0 && w.pasted.length === 0, 'R-27: two byte plates, two corrupted gates, the altar and an empty clipboard');
  for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 12000, 4000);
  check(w.guardian?.kind === 'fragmented_sprite' && w.guardian.name === 'THE FRAGMENTED SPRITE', 'R-27: guardian the Fragmented Sprite');
  for (const k of ['pixel_mite', 'lag_ghost', 'checker_slime', 'scanline_bat'] as const) {
    check(w.enemies.filter((e) => e.kind === k).length >= 4, `R-27: ${k}`);
  }
  check(w.music === 'cartridge' && BGM.has('cartridge'), `R-27: Bitrot Waltz plays (${w.music})`);
  check(['garbled_sign', 'tile_fragment', 'debug_terminal', 'color_bars', 'big_cursor'].every((k) => w.decor.some((d) => d.kind === k)), 'R-27: garbled signs, tile fragments, terminals, colour bars and a giant cursor');
  const put = (c: number, r: number) => Engine.pe_debug(s.handle, 5, (c << 16) | r);
  const idle = (n: number) => {
    const evs: GameEvent[] = [];
    for (let f = 0; f < n; f++) evs.push(...stepRealmSession(s, input(), 700, 360));
    return evs;
  };
  const press = (p: Partial<InputState>) => {
    const evs = stepRealmSession(s, input(p), 700, 360);
    evs.push(...idle(2));
    return evs;
  };
  const stand = (c: number, r: number, n = 20) => {
    put(c, r);
    idle(n);
  };
  /** Puts a block on the clipboard and clears both cooldowns (debug 22) */
  const clip = (k: number) => Engine.pe_debug(s.handle, 22, k);
  const pcx = () => (w.player.x + w.player.w / 2) / REALM_TILE;
  const foot = () => (w.player.y + w.player.h) / REALM_TILE;
  const sfx = (evs: GameEvent[], id: string) => evs.some((e) => e.type === 'sfx' && e.id === id);
  /** Hops onto the block in column `bc` (just ahead), lets it spring you and holds right */
  const hopUp = (bc: number) => {
    let sprung = false;
    for (let i = 0; i < 260; i++) {
      const over = pcx() >= bc + 0.5 - 3 / REALM_TILE;
      stepRealmSession(s, input({ right: sprung || !over, jump: i < 12 }), 700, 360);
      sprung = sprung || w.player.vy < -13;
      if (sprung && w.player.onGround && w.player.vy === 0) break;
    }
    return sprung;
  };
  // Y copies the bounce byte of the shelf; the block stays where it is
  stand(30, 74);
  let evs = press({ spin: true });
  check(sfx(evs, 'copy') && w.clipboard === 2 && tileAt(31, 73) === T.BOUNCE_BYTE && w.blocksCopied === 1, `R-27: Y copies a bounce byte and the block stays (${w.clipboard})`);
  // X pastes a copy in front of you: a bounce byte up to the hidden debug menu
  stand(41, 74);
  evs = press({ fire: true });
  check(sfx(evs, 'paste') && tileAt(42, 73) === T.PASTE_BOUNCE && w.pasted.length === 1 && w.blocksPasted === 1, 'R-27: X pastes a copy of it in front of you');
  check(hopUp(42) && w.byteBounces >= 1, 'R-27: the pasted bounce byte springs you up high');
  idle(2);
  check(w.debugMenuFound && Math.round(foot()) === 67, `R-27: ...right into the hidden debug menu (foot ${foot().toFixed(2)})`);
  // A rolling bridge of pasted bricks over the first static pit (stopping
  // short of the far side, where the pixel mites wait)
  clip(1);
  stand(61, 74);
  for (let i = 0; i < 20 && pcx() < 69.6; i++) {
    clip(1);
    press({ fire: true });
    const last = w.pasted[w.pasted.length - 1];
    if (!last) break;
    for (let f = 0; f < 40 && pcx() < last[0] + 0.6; f++) stepRealmSession(s, input({ right: true }), 700, 360);
    idle(4);
  }
  idle(10);
  check(pcx() > 69 && Math.abs(foot() - 74) < 0.05 && w.pasted.length === 3 && tileAt(62, 74) === T.STATIC && w.blocksPasted >= 9, `R-27: pasted bricks bridge the static (col ${pcx().toFixed(1)}, ${w.blocksPasted} pasted, the oldest dissolve)`);
  // Bounce bytes up the Overflow Stairs
  clip(2);
  stand(210, 68, 4);
  press({ fire: true });
  check(tileAt(211, 67) === T.PASTE_BOUNCE && hopUp(211) && Math.abs(foot() - 62) < 0.05, `R-27: a bounce byte climbs the first ledge (foot ${foot().toFixed(2)})`);
  clip(2);
  stand(220, 62, 4);
  press({ fire: true });
  check(hopUp(221) && Math.abs(foot() - 56) < 0.05, `R-27: ...and the second, up to the plateau (foot ${foot().toFixed(2)})`);
  // The heavy byte at the top, pasted on the byte plates, opens the gates
  stand(235, 56);
  clip(0);
  press({ spin: true });
  check(w.clipboard === 3, 'R-27: Y copies the heavy byte on the plateau');
  stand(263, 74, 4);
  evs = press({ fire: true });
  let open = true;
  for (let r = 64; r < 74; r++) open = open && tileAt(268, r) === T.AIR;
  check(sfx(evs, 'glitch_gate') && tileAt(264, 73) === T.PASTE_HEAVY && tileAt(264, 74) === T.PLATE_DOWN && open, 'R-27: a heavy byte on the plate opens its corrupted gate');
  clip(3);
  stand(296, 74, 4);
  press({ fire: true });
  check(tileAt(297, 74) === T.PLATE_DOWN && tileAt(301, 70) === T.AIR, 'R-27: ...and the second plate opens the vault');
  // The Fragmented Sprite: a stomp does nothing; a shard pasted in the altar hurts it
  Engine.pe_debug(s.handle, 3, 0);
  stand(316, 74, 10);
  check(w.guardian!.active && w.shards.length === 3, 'R-27: the Fragmented Sprite wakes with three shards');
  const hp0 = w.guardian!.hp;
  /** Copies a loose shard, standing right under it */
  const grab = () => {
    for (let f = 0; f < 400; f++) {
      const sh = w.shards.find((x) => x[2] === 0);
      if (!sh) {
        idle(1);
        continue;
      }
      clip(0);
      put(Math.floor(sh[0] / REALM_TILE), Math.round((sh[1] + 14) / REALM_TILE));
      press({ spin: true });
      if (w.clipboard === 4) return true;
    }
    return false;
  };
  const restore = () => {
    if (!grab()) return [] as GameEvent[];
    put(305, 74);
    return press({ fire: true });
  };
  check(grab() && w.clipboard === 4, 'R-27: Y copies one of its shards');
  put(305, 74);
  evs = press({ fire: true });
  check(sfx(evs, 'shard_restore') && w.guardian!.hp < hp0 && w.shardsRestored === 1 && w.clipboard === 0, `R-27: pasted in the Checksum Altar it hurts the sprite (${w.guardian!.hp}/${hp0})`);
  for (let round = 0; round < 8 && !w.guardian!.defeated; round++) restore();
  check(w.guardian!.defeated && w.shardsRestored >= 3, `R-27: the Fragmented Sprite is beaten (${w.shardsRestored} shards restored)`);
  // The rematch: its fury is beaten the same way
  const gc = Math.floor(w.gongX / REALM_TILE);
  const gr = Math.round(w.gongY / REALM_TILE);
  put(gc, gr);
  idle(6);
  stepRealmSession(s, input({ up: true }), 700, 360);
  idle(2);
  check(w.fury && w.shards.length === 3, 'R-27: the gong wakes the Fragmented Sprite\'s fury');
  for (let round = 0; round < 14 && w.fury; round++) restore();
  check(!w.fury && w.furyWins === 1, `R-27: its fury is tamed (${w.furyWins})`);
  destroyRealmSession(s);
}

// R-28 Dusk Plaza (3.37): X flips every escalator and moving walkway in the
// realm at once (the direction is never saved), Y drops your shopping cart
// (Y again calls it back). Escalators carry you up or down, a cart that
// rolls fast onto a cart plate raises its shutter, and the Marble Bust can't
// be stomped: flip the decks at the right moment so they carry it into the
// fountain.
{
  const PLAZA = 27;
  const s = createRealmSession(PLAZA, jsEngine);
  const w = s.world;
  check(w.realm === 'plaza' && w.name === 'DUSK PLAZA' && w.code === 'R-28', 'R-28: Dusk Plaza');
  const count = (t: number) => w.tiles.filter((v) => v === t).length;
  const esc = count(T.ESC_UR) + count(T.ESC_UL) + count(T.ESC_DR) + count(T.ESC_DL);
  check(count(T.PLAZA_FLOOR) > 300 && esc >= 60 && count(T.WALK_R) + count(T.WALK_L) >= 40, `R-28: marble floors, escalators and walkways (${count(T.PLAZA_FLOOR)}, ${esc})`);
  check(count(T.SHUTTER) >= 12 && count(T.CART_PLATE) >= 10 && !w.escalatorsFlipped && w.cart === null, 'R-28: shutters, cart plates, escalators their own way and no cart out');
  const tileAt = (c: number, r: number) => w.tiles[r * w.cols + c];
  for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 12000, 4000);
  check(w.guardian?.kind === 'marble_bust' && w.guardian.name === 'THE MARBLE BUST', 'R-28: guardian the Marble Bust');
  for (const k of ['runaway_cart', 'floor_sweeper', 'mannequin', 'court_gull'] as const) {
    check(w.enemies.filter((e) => e.kind === k).length >= 4, `R-28: ${k}`);
  }
  check(w.music === 'plaza' && BGM.has('plaza'), `R-28: Plaza at Dusk plays (${w.music})`);
  check(['potted_palm', 'plinth_bust', 'neon_sign', 'mall_bench', 'dry_fountain'].every((k) => w.decor.some((d) => d.kind === k)), 'R-28: palms, busts, neon signs, benches and dry fountains');
  const put = (c: number, r: number) => Engine.pe_debug(s.handle, 5, (c << 16) | r);
  const idle = (n: number) => {
    const evs: GameEvent[] = [];
    for (let f = 0; f < n; f++) evs.push(...stepRealmSession(s, input(), 700, 360));
    return evs;
  };
  const press = (p: Partial<InputState>) => {
    const evs = stepRealmSession(s, input(p), 700, 360);
    evs.push(...idle(2));
    return evs;
  };
  /** Sets the escalators at once, with no cooldown (debug 23) */
  const setEsc = (flipped: boolean) => Engine.pe_debug(s.handle, 23, flipped ? 1 : 0);
  const pcx = () => (w.player.x + w.player.w / 2) / REALM_TILE;
  const foot = () => (w.player.y + w.player.h) / REALM_TILE;
  const sfx = (evs: GameEvent[], id: string) => evs.some((e) => e.type === 'sfx' && e.id === id);
  const faceRight = () => {
    stepRealmSession(s, input({ right: true }), 700, 360);
    idle(12);
  };
  // An up escalator carries you to the mezzanine
  check(tileAt(66, 72) === T.ESC_UR, 'R-28: escalator A starts in the Atrium');
  put(66, 72);
  idle(3);
  let top = false;
  for (let f = 0; f < 400 && !top; f++) {
    idle(1);
    top = foot() <= 65.05;
  }
  check(top && pcx() > 72, `R-28: the escalator carries you up to the mezzanine (foot ${foot().toFixed(2)}, col ${pcx().toFixed(1)})`);
  // X flips every escalator and walkway, with a short cooldown
  idle(40);
  let evs = press({ fire: true });
  check(sfx(evs, 'esc_flip') && w.escalatorsFlipped && w.plazaFlips === 1 && w.flipCool > 0, 'R-28: X flips the escalators');
  evs = press({ fire: true });
  check(w.escalatorsFlipped && w.plazaFlips === 1, 'R-28: ...not again until the cooldown is over');
  check(setEsc(false) === 1, 'R-28: debug 23 sets the escalators');
  idle(1);
  check(!w.escalatorsFlipped, 'R-28: ...back to their own way');
  // Flipped, the same escalator runs down: walking and jumping up it gets
  // you nowhere, and it carries you down to the floor
  setEsc(true);
  put(71, 67);
  idle(3);
  const start = foot();
  let climbed = false;
  for (let f = 0; f < 200; f++) {
    stepRealmSession(s, input({ right: true, jump: f % 10 < 5 }), 700, 360);
    climbed = climbed || foot() < start - 0.5;
  }
  idle(200);
  check(!climbed && foot() > 73.95, `R-28: a down escalator can't be climbed and carries you down (foot ${foot().toFixed(2)})`);
  setEsc(false);
  // Y drops your cart in front of you; Y again calls it back
  put(20, 74);
  faceRight();
  evs = press({ spin: true });
  check(sfx(evs, 'cart_drop') && w.cart !== null && w.cart[0] > w.player.x && w.cartDrops === 1, 'R-28: Y drops a shopping cart in front of you');
  for (let f = 0; f < 40; f++) stepRealmSession(s, input({ left: true }), 700, 360);
  idle(30);
  faceRight();
  press({ spin: true });
  check(w.cart !== null && Math.abs(w.cart[0] - (w.player.x + w.player.w + 4)) < 3 && w.cartDrops === 1, 'R-28: ...Y again calls it back in front of you');
  // The tutorial walkway runs away from the kiosk's cart plate: flip it and
  // send the cart down it onto the plate, which raises the kiosk's shutter
  check(tileAt(46, 74) === T.CART_PLATE && tileAt(49, 72) === T.SHUTTER, 'R-28: the kiosk is shut, its cart plate up');
  setEsc(true);
  put(37, 74);
  faceRight();
  put(37, 74);
  idle(2);
  evs = press({ spin: true });
  for (let f = 0; f < 240 && tileAt(46, 74) !== T.CART_PLATE_DOWN; f++) evs.push(...idle(1));
  idle(30);
  check(tileAt(46, 74) === T.CART_PLATE_DOWN && tileAt(49, 72) === T.AIR, 'R-28: the flipped walkway carries the cart onto the plate and the shutter goes up');
  setEsc(false);
  // The Marble Bust: a stomp does nothing; flipped into the fountain three times it falls
  Engine.pe_debug(s.handle, 3, 0);
  put(340, 74);
  idle(10);
  check(w.guardian!.active && w.guardian!.state === 0, 'R-28: the Marble Bust rolls on its deck');
  const HOLE = 324 * REALM_TILE;
  const knockIn = (): boolean => {
    const hp = w.guardian!.hp;
    for (let f = 0; f < 4000; f++) {
      const g = w.guardian!;
      if (g.hp < hp || g.defeated) return true;
      const near = HOLE - (g.x + g.w) <= 5 * REALM_TILE - 20;
      if (w.flipCool === 0 && g.state === 0 && !w.escalatorsFlipped && (g.vx ?? 0) > 0 && near && g.x + g.w / 2 < HOLE) press({ fire: true });
      else if (w.flipCool === 0 && g.state === 0 && w.escalatorsFlipped && g.polarity === 1) press({ fire: true });
      else idle(1);
    }
    return false;
  };
  const hp0 = w.guardian!.hp;
  check(knockIn() && w.guardian!.hp === hp0 - 1 && w.bustSplashes === 1, `R-28: flipped at the right moment, the decks carry it into the fountain (${w.guardian!.hp}/${hp0})`);
  for (let round = 0; round < 6 && !w.guardian!.defeated; round++) knockIn();
  check(w.guardian!.defeated && w.bustSplashes >= 3 && w.portal.open, `R-28: three splashes beat the Marble Bust (${w.bustSplashes})`);
  destroyRealmSession(s);
}

// R-29 Bounce Fair (3.38): X pumps air into the inflatable in front of you
// (or under your feet), Y lets it out: flat (a skin you walk through), puffy
// (solid) and taut (bouncy). The air is never saved. Balloon platforms rise
// when taut and sink when flat, tubes bridge pits, the ball pit is a slow
// swim, and Grand Puff can't be stomped: pump its tail valve three times
// while it sits dazed after a big bound.
{
  const FAIR = 28;
  const s = createRealmSession(FAIR, jsEngine);
  const w = s.world;
  check(w.realm === 'fair' && w.name === 'BOUNCE FAIR' && w.code === 'R-29', 'R-29: Bounce Fair');
  const count = (t: number) => w.tiles.filter((v) => v === t).length;
  const tileAt = (c: number, r: number) => w.tiles[r * w.cols + c];
  check(count(T.FAIR_FLOOR) > 300 && count(T.BALL_PIT) >= 300, `R-29: a boardwalk and the ball pit (${count(T.FAIR_FLOOR)}, ${count(T.BALL_PIT)})`);
  check(count(T.PUFF_SOFT) + count(T.PUFF_FLAT) >= 10 && count(T.DOME_FLAT) >= 6 && count(T.TUBE_FLAT) + count(T.TUBE_SOFT) >= 20, 'R-29: puffy blocks, bounce domes and tubes');
  check(w.balloons.length === 2 && w.ridingBalloon === -1, 'R-29: two balloon platforms');
  for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 12000, 4000);
  check(w.guardian?.kind === 'grand_puff' && w.guardian.name === 'GRAND PUFF, THE BOUNCE DRAGON', 'R-29: guardian Grand Puff');
  for (const k of ['balloon_hound', 'jack_crate', 'streamer_snake', 'bouncy_ball'] as const) {
    check(w.enemies.filter((e) => e.kind === k).length >= 3, `R-29: ${k}`);
  }
  check(w.music === 'fair' && BGM.has('fair'), `R-29: Air Pump Polka plays (${w.music})`);
  check(['bunting_pole', 'candy_tent', 'balloon_bunch', 'ferris_wheel', 'prize_stand'].every((k) => w.decor.some((d) => d.kind === k)), 'R-29: bunting, tents, balloons, a Ferris wheel and prize stands');
  const put = (c: number, r: number) => Engine.pe_debug(s.handle, 5, (c << 16) | r);
  const idle = (n: number) => {
    const evs: GameEvent[] = [];
    for (let f = 0; f < n; f++) evs.push(...stepRealmSession(s, input(), 700, 360));
    return evs;
  };
  const press = (p: Partial<InputState>) => {
    const evs = stepRealmSession(s, input(p), 700, 360);
    evs.push(...idle(2));
    return evs;
  };
  /** X or Y, after the pump's cooldown */
  const pump = () => {
    idle(12);
    return press({ fire: true });
  };
  const valve = () => {
    idle(12);
    return press({ spin: true });
  };
  /** Sets the air of the inflatable at a cell (debug 24) */
  const inflate = (c: number, r: number, stage: number) => Engine.pe_debug(s.handle, 24, (c << 16) | (r << 2) | stage);
  const pcx = () => (w.player.x + w.player.w / 2) / REALM_TILE;
  const foot = () => (w.player.y + w.player.h) / REALM_TILE;
  const sfx = (evs: GameEvent[], id: string) => evs.some((e) => e.type === 'sfx' && e.id === id);
  const faceRight = () => {
    stepRealmSession(s, input({ right: true }), 700, 360);
    idle(2);
  };
  // Y lets the air out of the puffy wall across Bunting Lane; X puffs it up
  // again, then taut; one pump too many makes it wobble back to puffy
  check(tileAt(47, 72) === T.PUFF_SOFT && tileAt(48, 70) === T.PUFF_SOFT, 'R-29: a puffy wall across Bunting Lane');
  put(45, 74);
  faceRight();
  put(45, 74);
  idle(3);
  check(w.pumpTarget[0] === 1 && w.pumpTarget[1] === 1, `R-29: the HUD shows the puffy block in front of you (${w.pumpTarget.join(',')})`);
  let evs = valve();
  check(sfx(evs, 'valve_hiss') && tileAt(47, 72) === T.PUFF_FLAT && tileAt(48, 70) === T.PUFF_FLAT && w.fairValves === 1, 'R-29: Y lets the whole wall go flat');
  evs = pump();
  check(sfx(evs, 'pump') && tileAt(47, 72) === T.PUFF_SOFT, 'R-29: X puffs it back up');
  evs = pump();
  check(sfx(evs, 'pump_taut') && tileAt(47, 72) === T.PUFF_TAUT, 'R-29: ...and taut');
  evs = pump();
  check(sfx(evs, 'inflate_wobble') && w.wobble.length > 2 && tileAt(47, 72) === T.PUFF_TAUT, 'R-29: one pump too many: it wobbles');
  idle(50);
  check(tileAt(47, 72) === T.PUFF_SOFT && w.wobble.length === 0 && w.fairPumps === 3, 'R-29: ...and sighs back to puffy');
  // A taut bounce dome throws you more than nine tiles up
  const set24 = inflate(78, 73, 2);
  idle(1);
  check(set24 === 1 && tileAt(80, 73) === T.DOME_TAUT, 'R-29: debug 24 sets the air of an inflatable');
  check(inflate(10, 70, 1) === 0, 'R-29: ...only where there is one');
  put(79, 73);
  let top = foot();
  evs = [];
  for (let f = 0; f < 80; f++) {
    evs.push(...idle(1));
    top = Math.min(top, foot());
  }
  check(sfx(evs, 'boing_big') && 73 - top > 8, `R-29: a taut dome throws you high (${(73 - top).toFixed(1)} tiles)`);
  inflate(78, 73, 0);
  // The balloon lift: pumped taut it carries you up to the top of the slide tower
  const b0 = w.balloons[0];
  put(133, 73);
  idle(20);
  check(w.ridingBalloon === 0, `R-29: you stand on the balloon's board (${w.ridingBalloon})`);
  evs = pump();
  pump();
  check(w.balloons[0].stage === 2 && sfx(evs, 'pump'), 'R-29: X pumps the balloon up to taut');
  idle(700);
  check(Math.abs(w.balloons[0].y - 44 * REALM_TILE) < 1 && Math.abs(foot() - 44) < 0.05, `R-29: the balloon rises with you to the tower top (foot ${foot().toFixed(2)})`);
  valve();
  valve();
  check(w.balloons[0].stage === 0, 'R-29: Y lets it go limp');
  idle(700);
  check(Math.abs(w.balloons[0].y - b0.y) < 300 && w.balloons[0].y > 70 * REALM_TILE, 'R-29: ...and it sinks back down');
  // A tube in a pit of the pump works: pumped, it bridges the pit
  check(tileAt(70, 85) === T.TUBE_FLAT && tileAt(70, 87) === T.SPIKES, 'R-29: a flat tube over a spike pit in the works');
  put(68, 85);
  faceRight();
  put(68, 85);
  idle(3);
  pump();
  check(tileAt(70, 85) === T.TUBE_SOFT && tileAt(78, 85) === T.TUBE_SOFT, 'R-29: X puffs the tube across the pit');
  put(74, 85);
  idle(30);
  check(Math.abs(foot() - 85) < 0.05, `R-29: ...and you can stand on it (foot ${foot().toFixed(2)})`);
  // The hidden prize booth behind the cracked wall
  check(tileAt(147, 82) === T.CRACKED && !w.prizeBoothFound, 'R-29: a cracked wall in the works');
  put(151, 85);
  idle(5);
  check(w.prizeBoothFound, 'R-29: the hidden prize booth is found');
  // The ball pit: a slow sink, no shortage of air
  put(190, 74);
  idle(30);
  const air = w.player.oxygen;
  let maxVy = 0;
  for (let f = 0; f < 120; f++) {
    idle(1);
    maxVy = Math.max(maxVy, w.player.vy);
  }
  check(w.player.swimming && maxVy <= 1.85 && w.player.oxygen >= air, `R-29: you sink slowly through the ball pit and never run short of air (${maxVy.toFixed(2)})`);
  // Grand Puff: a stomp only bounces you; pump its tail valve three times
  // while it sits dazed after a big bound, three times over
  Engine.pe_debug(s.handle, 3, 0);
  put(312, 74);
  idle(10);
  check(w.guardian!.active && w.guardian!.hp === 3, 'R-29: Grand Puff wakes up');
  const burst = (): boolean => {
    const hp = w.guardian!.hp;
    for (let f = 0; f < 3000; f++) {
      const g = w.guardian!;
      if (g.hp < hp || g.defeated) return true;
      if (g.state === 3) {
        const target = w.puffFace > 0 ? g.x - 10 : g.x + g.w + 10;
        put(Math.round((target - 16) / REALM_TILE), 74);
        idle(1);
        pump();
      } else idle(1);
    }
    return false;
  };
  check(burst() && w.guardian!.hp === 2 && w.puffBursts === 1, `R-29: three pumps in its tail valve burst a seam (${w.guardian!.hp})`);
  for (let round = 0; round < 6 && !w.guardian!.defeated; round++) burst();
  check(w.guardian!.defeated && w.puffBursts >= 3 && w.portal.open, `R-29: three seams beat Grand Puff (${w.puffBursts})`);
  destroyRealmSession(s);
}

// R-30 Flipper Heights (3.39): X swings every left flipper, Y every right
// one. Stand on a flipper and flip to be launched (higher from the tip);
// pop bumpers and slingshots knock you about, rollover lanes light their
// letters and open gates, drop targets fall to stomps and steel balls,
// plungers shoot you up, and the Jackpot Warden only takes steel balls in
// its three chest targets. Flippers, balls and plungers are never saved.
{
  const FLIP = 29;
  const s = createRealmSession(FLIP, jsEngine);
  const w = s.world;
  check(w.realm === 'flipper' && w.name === 'FLIPPER HEIGHTS' && w.code === 'R-30', 'R-30: Flipper Heights');
  const count = (t: number) => w.tiles.filter((v) => v === t).length;
  const tileAt = (c: number, r: number) => w.tiles[r * w.cols + c];
  check(count(T.FLIP_FLOOR) > 300 && count(T.FLIP_WALL) > 300 && count(T.FLIP_RAIL) >= 40, `R-30: a cabinet floor, walls and chrome rails (${count(T.FLIP_FLOOR)}, ${count(T.FLIP_WALL)}, ${count(T.FLIP_RAIL)})`);
  check(count(T.DROP_TARGET) === 9 && count(T.FLIP_GATE) >= 30, `R-30: three banks of drop targets and the lit gates (${count(T.DROP_TARGET)}, ${count(T.FLIP_GATE)})`);
  for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 12000, 4000);
  check(w.flippers.length === 13 && w.flippers.filter((f) => f.side < 0).length === 9, `R-30: thirteen flippers (${w.flippers.length})`);
  check(w.steelBalls.length === 3, `R-30: three steel balls in play, two more for the multiball (${w.steelBalls.length})`);
  check(w.bumpers.length === 7 && w.slings.length === 2 && w.plungers.length === 2, 'R-30: pop bumpers, slingshots and plungers');
  check(w.lanes.map((l) => l.letter).join('') === 'TOPBWIN' && w.lanes.every((l) => !l.lit), `R-30: the T-O-P and W-I-N lanes and the hidden bonus lane (${w.lanes.map((l) => l.letter).join('')})`);
  check(w.guardian?.kind === 'jackpot_warden' && w.guardian.name === 'THE JACKPOT WARDEN', 'R-30: guardian the Jackpot Warden');
  check(!!w.warden && w.warden.targets.length === 3 && w.warden.targets.every((t) => t.lit), 'R-30: the Warden shows three lit targets');
  for (const k of ['tilt_gremlin', 'pop_bug', 'rail_roller', 'score_sprite'] as const) {
    check(w.enemies.filter((e) => e.kind === k).length >= 2, `R-30: ${k} (${w.enemies.filter((e) => e.kind === k).length})`);
  }
  check(w.music === 'flipper' && BGM.has('flipper'), `R-30: Extra Ball plays (${w.music})`);
  check(['neon_arrow', 'scoreboard', 'gear_spring', 'arcade_stool'].every((k) => w.decor.some((d) => d.kind === k)), 'R-30: neon arrows, scoreboards, gears and arcade stools');
  check(w.fishingSpots.length >= 2, `R-30: two fishing spots (${w.fishingSpots.length})`);
  const put = (c: number, r: number) => Engine.pe_debug(s.handle, 5, (c << 16) | r);
  const idle = (n: number) => {
    const evs: GameEvent[] = [];
    for (let f = 0; f < n; f++) evs.push(...stepRealmSession(s, input(), 700, 360));
    return evs;
  };
  const press = (p: Partial<InputState>) => {
    const evs = stepRealmSession(s, input(p), 700, 360);
    evs.push(...idle(2));
    return evs;
  };
  const sfx = (evs: GameEvent[], id: string) => evs.some((e) => e.type === 'sfx' && e.id === id);
  const foot = () => (w.player.y + w.player.h) / REALM_TILE;
  const REST_DEG = (0.42 * 180) / Math.PI;
  // Debug 25 swings the flippers: 1 the left ones, 2 the right ones
  check(Engine.pe_debug(s.handle, 25, 1) === 1 && Engine.pe_debug(s.handle, 25, 7) === 0, 'R-30: debug 25 swings the flippers');
  idle(2);
  check(
    w.flippers.filter((f) => f.side < 0).every((f) => f.angle < REST_DEG - 10) && w.flippers.filter((f) => f.side > 0).every((f) => Math.abs(f.angle - REST_DEG) < 0.5),
    `R-30: ...the left ones swing up, the right ones rest (${w.flippers[0].angle.toFixed(1)})`
  );
  idle(30);
  check(w.flippers.every((f) => Math.abs(f.angle - REST_DEG) < 0.5), 'R-30: ...and fall back');
  // X swings the left flippers (and counts a flip)
  const flips0 = w.flips;
  let evs = stepRealmSession(s, input({ fire: true }), 700, 360);
  check(w.flipHeld[0] && !w.flipHeld[1] && sfx(evs, 'flipper_clack') && w.flips === flips0 + 1, 'R-30: X swings the left flippers');
  idle(30);
  // The practice flipper by the Coin Slot: stand near its tip and flip
  put(55, 96);
  idle(25);
  check(w.ridingFlipper >= 0, `R-30: you stand on the practice flipper (${w.ridingFlipper})`);
  evs = press({ fire: true });
  let top = foot();
  let rose = false;
  for (let f = 0; f < 60; f++) {
    evs.push(...idle(1));
    top = Math.min(top, foot());
    if (w.flipRise > 0) rose = true;
  }
  check(sfx(evs, 'flipper_launch') && 96 - top >= 6 && rose && w.flipBestRise >= 60, `R-30: a flip throws you high (${(96 - top).toFixed(1)} rows, best ${w.flipBestRise})`);
  idle(60);
  // A pop bumper pops you away (and counts): drop onto the top one
  const pops0 = w.bumperPops;
  put(79, 87);
  evs = idle(20);
  check(sfx(evs, 'bumper_pop') && w.bumperPops > pops0, `R-30: a pop bumper pops you away (${w.bumperPops})`);
  // The T-O-P lanes light as you pass; all three open the garden gate
  check(tileAt(120, 93) === T.FLIP_GATE, 'R-30: the garden gate is shut');
  evs = [];
  for (const c of [99, 103, 107]) {
    put(c, 89);
    evs.push(...idle(6));
  }
  check(sfx(evs, 'rollover') && w.lanes.filter((l) => l.group === 0).every((l) => l.lit), 'R-30: T-O-P lit');
  idle(10);
  check(tileAt(120, 93) !== T.FLIP_GATE, 'R-30: ...and the garden gate opens for good');
  // Drop targets in the Tilt Mechanism: solid, knocked down by stomps; the
  // whole bank opens its gate
  check(tileAt(86, 106) === T.DROP_TARGET && tileAt(94, 105) === T.FLIP_GATE, 'R-30: a bank of drop targets and its gate in the Tilt Mechanism');
  const dropped0 = w.targetsDropped;
  evs = [];
  for (const c of [86, 88, 90]) {
    put(c, 103);
    evs.push(...idle(30));
  }
  check(sfx(evs, 'target_drop') && [86, 88, 90].every((c) => tileAt(c, 106) === T.DROP_DOWN) && w.targetsDropped >= dropped0 + 3, `R-30: stomps knock the targets down (${w.targetsDropped})`);
  check(tileAt(94, 105) !== T.FLIP_GATE && w.banksDown >= 1 && w.banksTotal === 3, `R-30: ...and the bank opens its gate (${w.banksDown}/${w.banksTotal})`);
  // The plunger in the Tilt Mechanism shoots you back up into the garden
  put(117, 107);
  idle(5);
  const pl = w.plungers.findIndex((p) => p.y === 107 * REALM_TILE);
  for (let f = 0; f < 70; f++) stepRealmSession(s, input({ down: true }), 700, 360);
  check(pl >= 0 && w.plungers[pl].charge === 60, `R-30: hold down to pull the plunger (${pl >= 0 ? w.plungers[pl].charge : -1})`);
  evs = idle(1);
  top = foot();
  for (let f = 0; f < 60; f++) {
    evs.push(...idle(1));
    top = Math.min(top, foot());
  }
  check(sfx(evs, 'plunger') && top < 96, `R-30: ...let go and it shoots you up the shaft (${top.toFixed(1)})`);
  // The Jackpot Warden: a stomp only clangs off; steel balls flipped at its
  // three targets (clear of the sliding shield) win jackpots
  Engine.pe_debug(s.handle, 3, 0);
  put(290, 22);
  idle(10);
  const g = w.guardian!;
  check(g.active && g.hp === 3, 'R-30: the Jackpot Warden wakes up');
  put(268, 13);
  evs = idle(40);
  check(sfx(evs, 'shield_clang') && w.guardian!.hp === 3, 'R-30: a stomp only clangs off the Warden');
  put(290, 22);
  idle(30);
  const C = 268.5 * REALM_TILE;
  const tipOff = 161 - 128 * Math.cos(0.42) + 5;
  const DX = [-50, 0, 50];
  const sway = (f: number) => Math.sin(f * 0.012) * 48;
  const prev: Record<number, number> = {};
  let won = false;
  for (let f = 0; f < 8000 && !won; f++) {
    const gw = w.guardian!;
    if (gw.defeated) {
      won = true;
      break;
    }
    let fire = 0;
    const wd = w.warden;
    if (wd && wd.relight === 0) {
      for (const side of [-1, 1]) {
        const tip = C + side * tipOff;
        const ready = w.steelBalls.some((b, i) => Math.abs(b.x - tip) < 2 && prev[i] !== undefined && Math.abs(prev[i] - b.x) < 0.01 && b.y > 22 * REALM_TILE - 42);
        if (!ready) continue;
        const line = C + side * 26;
        const shift = sway(w.frame + 5) - sway(w.frame);
        const gcx = gw.x + gw.w / 2;
        const shield = gcx + shift + Math.sin((w.frame + 5) * 0.03) * 62;
        wd.targets.forEach((tg, k) => {
          if (!tg.lit) return;
          const tx = gcx + DX[k] + shift;
          if (Math.abs(tx - line) < 10 && Math.abs(shield - tx) > 30) fire = side;
        });
      }
    }
    w.steelBalls.forEach((b, i) => (prev[i] = b.x));
    if (fire < 0) stepRealmSession(s, input({ fire: true }), 700, 360);
    else if (fire > 0) stepRealmSession(s, input({ spin: true }), 700, 360);
    else stepRealmSession(s, input(), 700, 360);
  }
  check(won && w.jackpots >= 3 && w.portal.open, `R-30: three jackpots beat the Jackpot Warden (${w.jackpots})`);
  destroyRealmSession(s);
}

// R-31 Windmill Highlands (3.40): Y turns the global wind (west, calm,
// east) and the windmills lower the sail-bridges of that wind. X opens the
// pinwheel glider: you fall slowly, drift with the wind and rise over warm
// vents. The Tempest Kite only flies while the wind blows: calm it and the
// Kite comes down to be stomped
{
  const HIGHLANDS = 30;
  const s = createRealmSession(HIGHLANDS, jsEngine);
  const w = s.world;
  check(w.realm === 'highlands' && w.name === 'WINDMILL HIGHLANDS' && w.code === 'R-31', 'R-31: Windmill Highlands');
  const count = (t: number) => w.tiles.filter((v) => v === t).length;
  check(count(T.UPDRAFT) >= 12, `R-31: warm vents (${count(T.UPDRAFT)})`);
  check(count(T.SAIL_EAST_UP) >= 26 && count(T.SAIL_WEST_UP) >= 26 && count(T.SAIL_EAST) + count(T.SAIL_WEST) === 0, 'R-31: the sail-bridges start folded');
  for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 12000, 4000);
  check(w.wind === 0, 'R-31: the air starts calm');
  check(w.guardian?.kind === 'tempest_kite' && w.guardian.name === 'TEMPEST KITE', 'R-31: guardian Tempest Kite');
  check(w.enemies.filter((e) => e.kind === 'tumbleweed').length >= 5, 'R-31: tumbleweeds');
  check(w.enemies.filter((e) => e.kind === 'kestrel').length >= 5, 'R-31: kestrels');
  check(w.enemies.filter((e) => e.kind === 'woolly_ram').length >= 4, 'R-31: woolly rams');
  check(w.music === 'highlands' && BGM.has('highlands'), `R-31: Over the Windmill Hills plays (${w.music})`);
  const tileAt = (c: number, r: number) => w.tiles[r * w.cols + c];
  const put = (c: number, r: number) => Engine.pe_debug(s.handle, 5, (c << 16) | r);
  const idle = (n: number) => {
    const evs: GameEvent[] = [];
    for (let f = 0; f < n; f++) evs.push(...stepRealmSession(s, input(), 700, 360));
    return evs;
  };
  const press = (p: Partial<InputState>) => {
    const evs = stepRealmSession(s, input(p), 700, 360);
    evs.push(...idle(2));
    return evs;
  };
  const walk = (right: boolean, n: number) => {
    for (let f = 0; f < n; f++) stepRealmSession(s, input(right ? { right: true } : { left: true }), 700, 360);
  };
  /** Stands at (c, foot) looking right (or left) */
  const stand = (c: number, r: number, right = true) => {
    put(c, r);
    idle(20);
    stepRealmSession(s, input(right ? { right: true } : { left: true }), 700, 360);
    put(c, r);
    idle(2);
  };
  /** Sets the wind at once (debug 26: 0 west, 1 calm, 2 east) */
  const setWind = (to: number) => {
    Engine.pe_debug(s.handle, 26, to + 1);
    idle(1);
  };
  const col = () => Math.floor((w.player.x + w.player.w / 2) / REALM_TILE);
  const foot = () => Math.round((w.player.y + w.player.h) / REALM_TILE);
  const sfx = (evs: GameEvent[], id: string) => evs.some((e) => e.type === 'sfx' && e.id === id);
  const span = (c0: number, c1: number, t: number) => {
    for (let c = c0; c <= c1; c++) if (tileAt(c, 66) !== t) return false;
    return true;
  };
  // Y in a calm makes the wind blow the way you face; the east sails come down
  stand(65, 66);
  let evs = press({ spin: true });
  check(sfx(evs, 'wind_turn') && w.wind === 1 && w.windTurns === 1, `R-31: Y makes the wind blow east (${w.wind}, ${w.windTurns})`);
  check(w.windCool > 0, `R-31: turning the wind has a cooldown (${w.windCool})`);
  evs = press({ spin: true });
  check(w.wind === 1, 'R-31: a second press right away does nothing');
  idle(40);
  check(span(70, 83, T.SAIL_EAST) && span(96, 108, T.SAIL_WEST_UP), 'R-31: the east sails came down, the west sails stay folded');
  // Across the lowered sail-bridge of the Millrace Gap
  stand(66, 66);
  walk(true, 220);
  check(col() > 85 && foot() === 66, `R-31: across the sail-bridge (col ${col()}, row ${foot()})`);
  // Y again calms it and the sails fold up
  stand(88, 66);
  evs = press({ spin: true });
  check(sfx(evs, 'wind_calm') && w.wind === 0, 'R-31: Y calms the wind');
  idle(40);
  check(span(70, 83, T.SAIL_EAST_UP), 'R-31: the sails fold up in the calm');
  // Debug 19 sets the wind and the sails at once
  setWind(-1);
  check(w.wind === -1 && span(96, 108, T.SAIL_WEST) && span(216, 229, T.SAIL_WEST) && span(115, 127, T.SAIL_EAST_UP), 'R-31: debug 26 turns the wind west and sets the sails');
  setWind(0);
  check(w.wind === 0 && span(96, 108, T.SAIL_WEST_UP), 'R-31: debug 26 calms the wind');
  // The glider: on the village vent the warm air lifts you up to the loft
  stand(44, 74);
  check(tileAt(44, 74) === T.UPDRAFT, 'R-31: a vent by the village pond');
  evs = press({ fire: true });
  check(sfx(evs, 'glider_open') && w.glider && w.gliderOpens === 1, 'R-31: X opens the pinwheel glider');
  idle(150);
  check(w.updraftRides === 1 && foot() < 65, `R-31: the updraft lifts you (row ${foot()}, rides ${w.updraftRides})`);
  walk(true, 50);
  idle(30);
  check(foot() === 65 && w.player.onGround, `R-31: onto the hayloft (row ${foot()})`);
  evs = press({ fire: true });
  check(sfx(evs, 'glider_close') && !w.glider, 'R-31: X folds the glider');
  // The Tempest Kite: it takes off with the wind; calm it and the Kite falls
  Engine.pe_debug(s.handle, 3, 0);
  put(250, 66);
  idle(120);
  check(w.wind !== 0, `R-31: the Kite whips up the wind (${w.wind})`);
  let grounded = false;
  for (let f = 0; f < 600 && !grounded; f++) {
    if (f % 60 === 0) {
      put(250, 66);
      if (w.wind !== 0) setWind(0);
    }
    idle(1);
    grounded = w.guardian!.state === 3;
  }
  check(grounded && w.kiteDrops >= 1, `R-31: no wind, no flight: the Kite is grounded (${w.kiteDrops})`);
  const hp0 = w.guardian!.hp;
  const g = w.guardian!;
  put(Math.floor((g.x + g.w / 2) / REALM_TILE), Math.floor(g.y / REALM_TILE) - 2);
  idle(30);
  check(w.guardian!.hp < hp0, `R-31: you stomp the grounded Kite (${w.guardian!.hp}/${hp0})`);
  destroyRealmSession(s);
}

// R-32 Shadow Playhouse (3.42): X lights the left lamp, Y the right one (the
// same again brings the house lights up). Every cardboard prop casts its
// shadow away from the lamp: you stand on its top edge, and a paper screen
// in shadow lets you through. The Grand Marionette only takes stomps once a
// shadow makes its strings go slack
{
  const THEATER = 31;
  const s = createRealmSession(THEATER, jsEngine);
  const w = s.world;
  check(w.realm === 'theater' && w.name === 'SHADOW PLAYHOUSE' && w.code === 'R-32', 'R-32: Shadow Playhouse');
  const count = (t: number) => w.tiles.filter((v) => v === t).length;
  check(count(T.PROP) >= 30 && count(T.SCREEN) >= 20, `R-32: props and paper screens (${count(T.PROP)}, ${count(T.SCREEN)})`);
  check(count(T.SHADOW) + count(T.SHADOW_FILL) + count(T.SCREEN_DARK) === 0, 'R-32: no shadows under the house lights');
  for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 12000, 4000);
  check(w.lamp === 0, 'R-32: the house lights are up at the start');
  check(w.guardian?.kind === 'grand_marionette' && w.guardian.name === 'GRAND MARIONETTE', 'R-32: guardian Grand Marionette');
  for (const k of ['shadow_hound', 'stage_rat', 'marionette', 'spotlight_moth'] as const) check(w.enemies.some((e) => e.kind === k), `R-32: ${k}`);
  check(w.music === 'theater' && BGM.has('theater'), `R-32: Waltz of the Strings plays (${w.music})`);
  for (const id of ['lamp_click', 'house_lights', 'shadow_stretch', 'puppet_drop', 'puppet_windup', 'puppet_stamp', 'puppet_rise', 'puppet_slump']) check(SFX.has(id), `R-32: sound ${id}`);
  const tileAt = (c: number, r: number) => w.tiles[r * w.cols + c];
  const put = (c: number, r: number) => Engine.pe_debug(s.handle, 5, (c << 16) | r);
  const idle = (n: number) => {
    const evs: GameEvent[] = [];
    for (let f = 0; f < n; f++) evs.push(...stepRealmSession(s, input(), 700, 360));
    return evs;
  };
  const press = (p: Partial<InputState>) => {
    const evs = stepRealmSession(s, input(p), 700, 360);
    evs.push(...idle(2));
    return evs;
  };
  const walk = (right: boolean, n: number) => {
    for (let f = 0; f < n; f++) stepRealmSession(s, input(right ? { right: true } : { left: true }), 700, 360);
  };
  const col = () => Math.floor((w.player.x + w.player.w / 2) / REALM_TILE);
  const foot = () => Math.round((w.player.y + w.player.h) / REALM_TILE);
  const sfx = (evs: GameEvent[], id: string) => evs.some((e) => e.type === 'sfx' && e.id === id);
  // X lights the left lamp: the wave's shadow bridges the orchestra pit
  put(60, 74);
  idle(20);
  let evs = press({ fire: true });
  check(sfx(evs, 'lamp_click') && w.lamp === -1 && w.lampTurns === 1, `R-32: X lights the left lamp (${w.lamp})`);
  check(w.lampCool > 0, 'R-32: switching lamps has a cooldown');
  idle(40);
  check(tileAt(64, 72) === T.SHADOW && tileAt(75, 72) === T.SHADOW && tileAt(70, 73) === T.SHADOW_FILL, 'R-32: the shadow bridges the pit');
  put(63, 72);
  idle(5);
  walk(true, 150);
  check(col() > 75 && foot() === 74 && w.player.hp === w.player.maxHp, `R-32: across the pit on the shadow (col ${col()}, row ${foot()})`);
  // The paper screen is a wall until the right lamp darkens it
  put(82, 74);
  idle(10);
  walk(true, 40);
  check(col() < 84, `R-32: the lit screen is a wall (col ${col()})`);
  evs = press({ spin: true });
  check(sfx(evs, 'lamp_click') && w.lamp === 1, 'R-32: Y lights the right lamp');
  idle(50);
  check(tileAt(84, 73) === T.SCREEN_DARK && tileAt(84, 70) === T.SCREEN, 'R-32: the screen darkens in shadow');
  check(tileAt(70, 72) === T.AIR, 'R-32: the pit bridge is gone');
  walk(true, 40);
  check(col() > 84, `R-32: through the dark screen (col ${col()})`);
  // The same lamp again: house lights, no shadows
  idle(20);
  evs = press({ spin: true });
  check(sfx(evs, 'house_lights') && w.lamp === 0, 'R-32: Y again brings the house lights up');
  idle(60);
  check(count(T.SHADOW) + count(T.SHADOW_FILL) === 0, 'R-32: no shadows under the house lights');
  // Debug 28 sets the lamp and every shadow at once
  Engine.pe_debug(s.handle, 28, 0);
  idle(1);
  check(w.lamp === -1 && tileAt(75, 72) === T.SHADOW, 'R-32: debug 28 lights the left lamp');
  Engine.pe_debug(s.handle, 28, 1);
  idle(1);
  check(w.lamp === 0 && count(T.SHADOW) === 0, 'R-32: debug 28 brings the house lights up');
  // The Grand Marionette: lit, stomps bounce off; in a shadow it slumps
  Engine.pe_debug(s.handle, 3, 0);
  put(250, 74);
  idle(60);
  let slumped = false;
  for (let f = 0; f < 900 && !slumped; f++) {
    if (f % 30 === 0) {
      put(243, 74);
      if (w.lamp !== -1) Engine.pe_debug(s.handle, 28, 0);
    }
    idle(1);
    slumped = w.guardian!.state === 3;
  }
  check(slumped && w.puppetSlumps >= 1, `R-32: in the shadow its strings go slack (${w.puppetSlumps})`);
  idle(20);
  const hp0 = w.guardian!.hp;
  const g = w.guardian!;
  put(Math.floor((g.x + g.w / 2) / REALM_TILE), Math.floor(g.y / REALM_TILE) - 2);
  idle(30);
  check(w.guardian!.hp < hp0, `R-32: you stomp the slumped Marionette (${w.guardian!.hp}/${hp0})`);
  destroyRealmSession(s);
}

// R-33 Gearwork Foundry (3.43): X turns every gear a quarter turn left, Y
// right. Arms are solid; one that can't swing (you, the floor, a wall in
// its way) jams while the others turn. The great arm over the forge bonks
// the Brass Colossus, and only then does it take stomps
{
  const FOUNDRY = 32;
  const s = createRealmSession(FOUNDRY, jsEngine);
  const w = s.world;
  check(w.realm === 'foundry' && w.name === 'GEARWORK FOUNDRY' && w.code === 'R-33', 'R-33: Gearwork Foundry');
  const count = (t: number) => w.tiles.filter((v) => v === t).length;
  check(count(T.HUB) >= 10 && count(T.ARM) >= 40, `R-33: gear hubs and arms (${count(T.HUB)}, ${count(T.ARM)})`);
  for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 12000, 4000);
  check(w.guardian?.kind === 'brass_colossus' && w.guardian.name === 'BRASS COLOSSUS', 'R-33: guardian Brass Colossus');
  for (const k of ['spark_mite', 'cog_crab', 'steam_imp', 'rivet_bat'] as const) check(w.enemies.some((e) => e.kind === k), `R-33: ${k}`);
  check(w.music === 'foundry' && BGM.has('foundry'), `R-33: Anvil Shuffle plays (${w.music})`);
  for (const id of ['gear_turn', 'gear_jam', 'colossus_step', 'colossus_vent', 'colossus_bonk', 'colossus_wake']) check(SFX.has(id), `R-33: sound ${id}`);
  const tileAt = (c: number, r: number) => w.tiles[r * w.cols + c];
  const put = (c: number, r: number) => Engine.pe_debug(s.handle, 5, (c << 16) | r);
  const idle = (n: number) => {
    const evs: GameEvent[] = [];
    for (let f = 0; f < n; f++) evs.push(...stepRealmSession(s, input(), 700, 360));
    return evs;
  };
  const press = (p: Partial<InputState>) => {
    const evs = stepRealmSession(s, input(p), 700, 360);
    evs.push(...idle(16));
    return evs;
  };
  const col = () => Math.floor((w.player.x + w.player.w / 2) / REALM_TILE);
  const sfx = (evs: GameEvent[], id: string) => evs.some((e) => e.type === 'sfx' && e.id === id);
  // The gear gate at the end of Smelter's Row swings open
  put(50, 74);
  idle(20);
  check(tileAt(56, 72) === T.ARM, 'R-33: the gear gate is shut');
  let evs = press({ spin: true });
  check(sfx(evs, 'gear_turn') && w.rotorTurns === 1 && tileAt(56, 72) === T.AIR && tileAt(55, 70) === T.ARM, 'R-33: Y swings the gate west');
  // The Molten Gap: hold the west hub and turn left twice
  put(65, 73);
  idle(10);
  const jams = w.rotorJams;
  evs = press({ fire: true });
  check(sfx(evs, 'gear_jam') && w.rotorJams > jams, 'R-33: standing on a hub jams its arm');
  press({ fire: true });
  let bridge = true;
  for (let c = 66; c <= 77; c++) if (tileAt(c, 73) !== T.ARM) bridge = false;
  check(bridge, 'R-33: the Molten Gap is bridged');
  for (let f = 0; f < 150; f++) stepRealmSession(s, input({ right: true }), 700, 360);
  check(col() > 78 && w.player.hp === w.player.maxHp, `R-33: across the Molten Gap (col ${col()})`);
  // Debug 29 points every gear east at once
  Engine.pe_debug(s.handle, 29, 3);
  idle(1);
  check(tileAt(115, 71) === T.ARM && tileAt(66, 73) === T.ARM, 'R-33: debug 29 points every gear east');
  // The great arm bonks the Colossus; then a stomp lands
  Engine.pe_debug(s.handle, 3, 0);
  put(262, 74);
  idle(10);
  let bonked = false;
  for (let f = 0; f < 1500 && !bonked; f++) {
    idle(1);
    const g = w.guardian!;
    if (Math.abs(g.x + g.w / 2 - 279.5 * REALM_TILE) < 10) {
      Engine.pe_debug(s.handle, 29, 3);
      press({ spin: true });
      bonked = w.guardian!.state === 3;
    }
  }
  check(bonked && w.colossusBonks >= 1, `R-33: the great arm bonks the Colossus (${w.colossusBonks})`);
  const hp0 = w.guardian!.hp;
  const g = w.guardian!;
  put(Math.floor((g.x + g.w / 2) / REALM_TILE), Math.floor(g.y / REALM_TILE) - 2);
  idle(30);
  check(w.guardian!.hp < hp0, `R-33: you stomp the dazed Colossus (${w.guardian!.hp}/${hp0})`);
  destroyRealmSession(s);
}

// R-34 Boomerang Savanna (3.44): X throws the boomerang forward, Y straight
// up. It lights sun totems (their reed gates open for good), cuts ropes
// (drawbridges come down) and fetches orbs. A log dropped on the Thunder
// Rhino leaves it dizzy, open to stomps
{
  const SAVANNA = 33;
  const s = createRealmSession(SAVANNA, jsEngine);
  const w = s.world;
  check(w.realm === 'savanna' && w.name === 'BOOMERANG SAVANNA' && w.code === 'R-34', 'R-34: Boomerang Savanna');
  const count = (t: number) => w.tiles.filter((v) => v === t).length;
  check(count(T.TOTEM) >= 3 && count(T.REED_GATE) >= 20 && count(T.ROPE) >= 20, `R-34: totems, reed gates and ropes (${count(T.TOTEM)}, ${count(T.REED_GATE)}, ${count(T.ROPE)})`);
  for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 12000, 4000);
  check(w.guardian?.kind === 'thunder_rhino' && w.guardian.name === 'THUNDER RHINO', 'R-34: guardian Thunder Rhino');
  for (const k of ['meerkat', 'hornbill', 'warthog', 'termite_soldier'] as const) check(w.enemies.some((e) => e.kind === k), `R-34: ${k}`);
  check(w.music === 'savanna' && BGM.has('savanna'), `R-34: Sun on the Grass plays (${w.music})`);
  for (const id of ['boomerang_throw', 'boomerang_whirr', 'boomerang_catch', 'boomerang_tink', 'totem_lit', 'rope_cut', 'bridge_drop', 'rope_regrow', 'log_thud', 'warthog_snort', 'rhino_paw', 'rhino_charge', 'rhino_crash', 'rhino_dazed', 'rhino_shake']) check(SFX.has(id), `R-34: sound ${id}`);
  check(w.ropeLogs.length === 4, `R-34: two logs hang over the plain (${w.ropeLogs.length / 2})`);
  const tileAt = (c: number, r: number) => w.tiles[r * w.cols + c];
  const put = (c: number, r: number) => Engine.pe_debug(s.handle, 5, (c << 16) | r);
  const idle = (n: number) => {
    const evs: GameEvent[] = [];
    for (let f = 0; f < n; f++) evs.push(...stepRealmSession(s, input(), 700, 360));
    return evs;
  };
  const sfx = (evs: GameEvent[], id: string) => evs.some((e) => e.type === 'sfx' && e.id === id);
  // X throws it forward at the totem in the tunnel: the reed gate opens
  put(109, 74);
  stepRealmSession(s, input({ left: true }), 700, 360);
  idle(20);
  let evs = stepRealmSession(s, input({ fire: true }), 700, 360);
  check(sfx(evs, 'boomerang_throw') && w.boomerang !== null, 'R-34: X throws the boomerang');
  evs.push(...idle(60));
  check(sfx(evs, 'totem_lit') && tileAt(104, 73) === T.TOTEM_LIT && tileAt(100, 72) === T.AIR, 'R-34: the totem lights and its reed gate opens');
  check(sfx(evs, 'boomerang_catch') && w.boomerang === null, 'R-34: the boomerang comes back to your hand');
  // Y throws it straight up at the one that hangs in the well
  put(83, 74);
  idle(20);
  evs = stepRealmSession(s, input({ spin: true }), 700, 360);
  evs.push(...idle(60));
  check(sfx(evs, 'totem_lit') && tileAt(83, 67) === T.TOTEM_LIT && tileAt(72, 72) === T.AIR, 'R-34: Y throws it up at the hanging totem');
  // X at a rope: the drawbridge comes down
  put(157, 74);
  stepRealmSession(s, input({ right: true }), 700, 360);
  idle(20);
  evs = stepRealmSession(s, input({ fire: true }), 700, 360);
  evs.push(...idle(60));
  check(sfx(evs, 'rope_cut') && sfx(evs, 'bridge_drop') && tileAt(161, 74) === T.DECK, 'R-34: cutting the rope lets the drawbridge down');
  // Debug 30 throws at once
  check(Engine.pe_debug(s.handle, 30, 0) === 1 && w.boomerang === null, 'R-34: debug 30 throws');
  idle(1);
  check(w.boomerang !== null, 'R-34: the boomerang flies');
  idle(80);
  // The Rhino, beaten with the buttons only: wait under a rope, throw up when
  // it charges, jump over it and stomp it while it is dizzy
  Engine.pe_debug(s.handle, 3, 0);
  put(22, 74);
  const ROPES = [29.5 * REALM_TILE, 52.5 * REALM_TILE];
  const fight = fightGuardian(s, (air) => {
    const g = w.guardian!;
    const px = w.player.x + w.player.w / 2;
    const gx = g.x + g.w / 2;
    const p: Partial<InputState> = {};
    const go = (x: number) => {
      p.right = x > px + 5;
      p.left = x < px - 5;
    };
    if (g.state === 3) {
      go(gx);
      p.jump = (w.player.onGround && Math.abs(px - gx) < 110) || (air > 0 && air < 14);
      return p;
    }
    const cost = (x: number) => Math.abs(x - px) - Math.min(300, Math.abs(x - gx));
    const rope = ROPES.filter((x) => w.ropeLogs.includes(Math.floor(x / REALM_TILE))).sort((a, b) => cost(a) - cost(b))[0];
    const speed = g.phase === 2 ? 6.4 : 5.6;
    const coming = (px - gx) * w.rhinoDir > 0;
    const bolt = w.strikes.find((b) => Math.abs(b.x - px) < 40);
    if (bolt) go(bolt.x > px ? px - 60 : px + 60);
    else if (rope !== undefined) {
      go(rope);
      const d = Math.abs(gx - rope);
      p.spin = g.state === 2 && coming && Math.abs(px - rope) < 20 && !w.boomerang && d < 44 * speed && d > 34 * speed;
    } else go((gx > 40 * REALM_TILE ? 24 : 58) * REALM_TILE);
    const near = Math.abs(px - gx) - 38;
    p.jump = (w.player.onGround && ((g.state === 2 && coming && near < 95) || (g.state !== 2 && near < 30))) || (air > 0 && air < 14);
    return p;
  });
  check(fight.won && w.guardian!.defeated && w.portal?.open === true, `R-34: the Thunder Rhino falls to the real buttons (${fight.text})`);
  check(fight.secs >= 40 && fight.secs <= 100 && fight.hits <= 6, `R-34: and the fight has the right length (${fight.text})`);
  destroyRealmSession(s);
}

// R-35 Honeycomb Apiary (3.45): X shoots Honey Glob (coats WAX_WALL -> HONEY_WALL,
// fills HIVE_VALVE -> HIVE_FULL opening WAX_GATE, gums Royal Hornet), Y puffs Smoker
// calming nearby SWARM curtains
{
  const APIARY = 34;
  const s = createRealmSession(APIARY, jsEngine);
  const w = s.world;
  check(w.realm === 'apiary' && w.name === 'HONEYCOMB APIARY' && w.code === 'R-35', 'R-35: Honeycomb Apiary');
  const count = (t: number) => w.tiles.filter((v) => v === t).length;
  check(count(T.WAX_WALL) >= 40 && count(T.SWARM) >= 12 && count(T.HIVE_VALVE) >= 2 && count(T.WAX_GATE) >= 12, `R-35: wax, swarms, valves and gates`);
  for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 12000, 4000);
  check(w.guardian?.kind === 'royal_hornet' && w.guardian.name === 'ROYAL HORNET', 'R-35: guardian Royal Hornet');
  for (const k of ['drone_bee', 'wax_grub', 'pollen_mite', 'wasp_guard'] as const) check(w.enemies.some((e) => e.kind === k), `R-35: ${k}`);
  check(w.music === 'apiary' && BGM.has('apiary'), `R-35: Golden Comb Rag plays (${w.music})`);
  for (const id of ['honey_splat', 'honey_coat', 'honey_climb', 'smoke_puff', 'valve_fill', 'hornet_drop', 'hornet_sting', 'hornet_buzz']) check(SFX.has(id), `R-35: sound ${id}`);
  const put = (c: number, r: number) => Engine.pe_debug(s.handle, 5, (c << 16) | r);
  const idle = (n: number) => {
    const evs: GameEvent[] = [];
    for (let f = 0; f < n; f++) evs.push(...stepRealmSession(s, input(), 700, 360));
    return evs;
  };
  const sfx = (evs: GameEvent[], id: string) => evs.some((e) => e.type === 'sfx' && e.id === id);
  // X shoots a Honey Glob onto the wax stump
  put(98, 110);
  idle(10);
  stepRealmSession(s, input({ right: true }), 700, 360);
  let evs = stepRealmSession(s, input({ fire: true }), 700, 360);
  evs.push(...idle(30));
  check(sfx(evs, 'honey_coat') && count(T.HONEY_WALL) >= 1, 'R-35: X honey glob coats wax wall sticky');
  // Y puffs the smoker next to the first bee curtain of the hive
  put(151, 88);
  idle(10);
  evs = stepRealmSession(s, input({ spin: true }), 700, 360);
  evs.push(...idle(10));
  check(sfx(evs, 'smoke_puff') && count(T.SWARM_CALM) >= 4, 'R-35: Y smoker calms swarm curtain');
  // The Royal Hornet, beaten with the buttons only: honey when it comes down,
  // over it when it dives, smoke for its bees, and a stomp when it falls
  Engine.pe_debug(s.handle, 3, 0);
  put(138, 38);
  const [L0, R0, FLOOR] = [132 * REALM_TILE, 176 * REALM_TILE, 38 * REALM_TILE];
  let last = input();
  const fight = fightGuardian(s, (air) => {
    const g = w.guardian!;
    const px = w.player.x + w.player.w / 2;
    const gx = g.x + g.w / 2;
    const d = gx - px;
    const p: Partial<InputState> = {};
    const go = (x: number) => {
      p.right = x > px + 5;
      p.left = x < px - 5;
    };
    const face = () => {
      if (w.player.facing > 0 !== d > 0) go(gx);
    };
    if (g.state === 3) {
      go(gx);
      p.jump = w.player.onGround && Math.abs(d) < 100 && g.y > FLOOR - 2.5 * REALM_TILE;
    } else if (g.state === 2) {
      const speed = g.vx ?? 0;
      p.jump = w.player.onGround && d * speed < 0 && Math.abs(d) < 30 + 22 * Math.abs(speed) && g.y > FLOOR - 4 * REALM_TILE;
    } else if (g.state === 6) go((L0 + R0) / 2);
    else {
      if (w.hornetBees) {
        go(gx);
        p.spin = Math.hypot(d, g.y - w.player.y) < 6 * REALM_TILE;
      } else if (g.state === 4 && g.y > FLOOR - 2.6 * REALM_TILE) {
        face();
        p.fire = true;
      } else if (Math.abs(d) > 56 && Math.abs(d) < 110) {
        face();
        p.up = true;
        p.fire = !p.left && !p.right;
      } else go(Math.abs(d) > 80 ? gx - Math.sign(d) * 80 : px - Math.sign(d) * 60);
      const sting = w.projectiles.some((q) => q.kind === 'stinger' && Math.abs(q.x - px) < 60 && (q.x - px) * q.vx < 0 && q.y > w.player.y + 2);
      p.jump = sting && w.player.onGround;
    }
    // (X and Y answer to a press, not to holding them)
    if (last.fire) p.fire = false;
    if (last.spin) p.spin = false;
    p.jump = p.jump || (air > 0 && air < 14);
    last = input(p);
    return p;
  });
  check(fight.won && w.portal.open, `R-35: the Royal Hornet falls to the real buttons (${fight.text})`);
  check(fight.secs >= 30 && fight.secs <= 100 && fight.hits <= 6, `R-35: and the fight has the right length (${fight.text})`);
  destroyRealmSession(s);
}

// R-36 Coral Caldera (3.46): X fires Thermal Jet (shatters BRITTLE_CORAL, spins TURBINE),
// Y toggles Caldera Pressure ON/OFF erupting GEYSER_PLUME and flipping Steam Nautilus
{
  const CALDERA = 35;
  const s = createRealmSession(CALDERA, jsEngine);
  const w = s.world;
  check(w.realm === 'caldera' && w.name === 'CORAL CALDERA' && w.code === 'R-36', 'R-36: Coral Caldera');
  const count = (t: number) => w.tiles.filter((v) => v === t).length;
  check(count(T.BRITTLE_CORAL) >= 12 && count(T.GEYSER_VENT) >= 6 && count(T.TURBINE) >= 2 && count(T.REEF_GATE) >= 12, `R-36: coral, geysers, turbines and gates`);
  for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 12000, 4000);
  check(w.guardian?.kind === 'steam_nautilus' && w.guardian.name === 'STEAM NAUTILUS', 'R-36: guardian Steam Nautilus');
  for (const k of ['puffer_orb', 'reef_shrimp', 'vent_crab', 'anemone_jelly'] as const) check(w.enemies.some((e) => e.kind === k), `R-36: ${k}`);
  check(w.music === 'caldera' && BGM.has('caldera'), `R-36: Thermal Current plays (${w.music})`);
  for (const id of ['thermal_jet', 'geyser_on', 'geyser_off', 'coral_break', 'turbine_spin', 'nautilus_flip', 'nautilus_steam']) check(SFX.has(id), `R-36: sound ${id}`);
  const put = (c: number, r: number) => Engine.pe_debug(s.handle, 5, (c << 16) | r);
  const idle = (n: number) => {
    const evs: GameEvent[] = [];
    for (let f = 0; f < n; f++) evs.push(...stepRealmSession(s, input(), 700, 360));
    return evs;
  };
  const sfx = (evs: GameEvent[], id: string) => evs.some((e) => e.type === 'sfx' && e.id === id);
  // Y turns geyser pressure ON
  let evs = stepRealmSession(s, input({ spin: true }), 700, 360);
  evs.push(...idle(10));
  check(sfx(evs, 'geyser_on') && w.pressure && count(T.GEYSER_PLUME) >= 12, 'R-36: Y toggles geysers ON');
  // X thermal jet smashes the coral in the lip of the crater
  put(60, 40);
  idle(10);
  stepRealmSession(s, input({ right: true }), 700, 360);
  const c0 = count(T.BRITTLE_CORAL);
  evs = stepRealmSession(s, input({ fire: true, right: true }), 700, 360);
  evs.push(...idle(20));
  check(sfx(evs, 'thermal_jet') && count(T.BRITTLE_CORAL) < c0, 'R-36: X thermal jet shatters brittle coral');
  // One jet per jump
  idle(30);
  put(30, 40);
  idle(10);
  for (let f = 0; f < 18; f++) stepRealmSession(s, input({ jump: true }), 700, 360);
  const jets0 = w.calderaJets;
  stepRealmSession(s, input({ fire: true, up: true }), 700, 360);
  idle(22);
  const air = !w.player.onGround;
  stepRealmSession(s, input({ fire: true, up: true }), 700, 360);
  check(air && w.calderaJets === jets0 + 1, 'R-36: one jet per jump');
  idle(60);
  // The Steam Nautilus, beaten with the buttons only: lead it over a vent, erupt
  // when the steam is full, stomp it, and jet the coral out of the way
  if (w.pressure) stepRealmSession(s, input({ spin: true }), 700, 360);
  Engine.pe_debug(s.handle, 3, 0);
  put(151, 108);
  const VENTS = [156, 169, 182];
  const FLOOR = 108 * REALM_TILE;
  const open = (c: number) => w.tiles[107 * w.cols + c] !== T.BRITTLE_CORAL;
  let last = input();
  const fight = fightGuardian(s, (inAir) => {
    const g = w.guardian!;
    const px = w.player.x + w.player.w / 2;
    const gx = g.x + g.w / 2;
    const d = gx - px;
    const p: Partial<InputState> = {};
    const go = (x: number) => {
      p.right = x > px + 5;
      p.left = x < px - 5;
    };
    const near = VENTS.filter(open).map((c) => c * REALM_TILE + 16).sort((a, b) => Math.abs(a - px) - Math.abs(b - px))[0];
    if (g.state === 3) {
      go(gx);
      p.spin = w.pressure;
      p.jump = w.player.onGround && Math.abs(d) < 90 && g.y > FLOOR - 2.5 * REALM_TILE;
    } else if (g.state === 2) {
      const speed = g.vx ?? 0;
      p.jump = w.player.onGround && d * speed < 0 && Math.abs(d) < 34 + 17 * Math.abs(speed);
    } else {
      go(near + (px < near ? -70 : 70));
      p.spin =
        w.pressure ||
        (g.state !== 5 && g.state !== 1 && w.steam >= 90 && Math.abs(px - near) > 40 && VENTS.some((c) => open(c) && Math.abs(c * REALM_TILE + 16 - gx) < 14));
      p.jump = w.player.onGround && w.projectiles.some((q) => Math.abs(q.x - px) < 56 && (q.x - px) * q.vx < 0 && q.y > w.player.y - 8);
    }
    const dir = p.right ? 1 : -1;
    const col = Math.floor(px / REALM_TILE);
    p.fire = (p.left || p.right) && (!open(col + dir) || !open(col + 2 * dir)) && !last.fire;
    if (last.spin) p.spin = false;
    p.jump = p.jump || (inAir > 0 && inAir < 14);
    last = input(p);
    return p;
  });
  check(fight.won && w.portal.open, `R-36: the Steam Nautilus falls to the real buttons (${fight.text})`);
  check(fight.secs >= 30 && fight.secs <= 110 && fight.hits <= 6, `R-36: and the fight has the right length (${fight.text})`);
  check(VENTS.every(open), 'R-36: its coral goes with it');
  destroyRealmSession(s);
}

// The realms made from one template (R-34 to R-38) got their own maps in 3.49:
// no two of them may put their shrines in nearly the same columns
{
  const OWN_MAPS = [33, 34, 35, 36, 37];
  const cols = OWN_MAPS.map((lvl) => {
    const s = createRealmSession(lvl, jsEngine);
    const list = s.world.shrines.map((q) => Math.floor(q.x / REALM_TILE));
    destroyRealmSession(s);
    return list;
  });
  for (let a = 0; a < cols.length; a++) {
    for (let b = a + 1; b < cols.length; b++) {
      const same = cols[a].filter((c, i) => Math.abs(c - cols[b][i]) <= 6).length;
      check(same <= 2, `R-${OWN_MAPS[a] + 1} and R-${OWN_MAPS[b] + 1} have their own layout (${same} of ${cols[a].length} shrines in the same place)`);
    }
  }
}

// R-37 and R-38: a duel with a guardian, all with the player's own buttons. The
// bot sees everything `LAG` frames late, dodges what flies at it and leaves the
// rest to `brain`. `moments` keeps the guardian states it went through.
interface DuelView {
  gx: number;
  gy: number;
  state: number;
  /** R-37: the color of its heart */
  color: number;
  shots: Array<{ x: number; y: number; vx: number; vy: number }>;
}
interface DuelMove {
  go: number;
  jump?: number;
  keys?: Partial<InputState>;
}
function duel(s: ReturnType<typeof createRealmSession>, brain: (v: DuelView, danger: boolean, f: number) => DuelMove): { won: boolean; seconds: number; hits: number; moments: Set<string> } {
  const LAG = 12;
  const w = s.world;
  const seen: DuelView[] = [];
  // Where each shot was a frame ago: the view doesn't carry its full speed
  let before = new Map<number, { x: number; y: number }>();
  const moments = new Set<string>();
  let hits = 0;
  let hp = w.player.hp;
  let jumping = 0;
  let f = 0;
  for (; f < 60 * 180 && !w.guardian!.defeated && w.player.hp > 0; f++) {
    const g = w.guardian!;
    seen.push({
      gx: g.x + g.w / 2,
      gy: g.y,
      state: g.state,
      color: w.gargoyleColor,
      shots: w.projectiles.map((p) => {
        const last = before.get(p.id) ?? p;
        return { x: p.x, y: p.y, vx: p.x - last.x, vy: p.y - last.y };
      }),
    });
    before = new Map(w.projectiles.map((p) => [p.id, { x: p.x, y: p.y }]));
    moments.add(`${g.phase}:${g.state}`);
    const v = seen[Math.max(0, seen.length - 1 - LAG)];
    const px = w.player.x + w.player.w / 2;
    const py = w.player.y + w.player.h / 2;
    const danger = v.shots.some((q) => Math.hypot(px - q.x, py - q.y) < 110 && q.vx * (px - q.x) + q.vy * (py - q.y) > 0);
    const m = brain(v, danger, f);
    if (m.jump && w.player.onGround && jumping === 0) jumping = m.jump;
    stepRealmSession(s, input({ left: m.go < -4, right: m.go > 4, jump: jumping > 0, ...m.keys }), 700, 360);
    if (jumping > 0) jumping--;
    if (w.player.hp < hp) hits++;
    hp = w.player.hp;
  }
  // (falling to a furious guardian ends its fury too: that isn't a win)
  return { won: w.guardian!.defeated && w.player.hp > 0, seconds: f / 60, hits, moments };
}

// R-37 Prism Citadel (3.47): X cycles Ruby/Emerald/Sapphire lens,
// Y fires matching Prism Ray lighting PRISM_LOCK and shattering Prism Gargoyle's shield
{
  const CITADEL = 36;
  const s = createRealmSession(CITADEL, jsEngine);
  const w = s.world;
  check(w.realm === 'citadel' && w.name === 'PRISM CITADEL' && w.code === 'R-37', 'R-37: Prism Citadel');
  const count = (t: number) => w.tiles.filter((v) => v === t).length;
  check(count(T.RUBY_ON) >= 10 && count(T.EMERALD_OFF) >= 10 && count(T.PRISM_LOCK) >= 2 && count(T.CRYSTAL_GATE) >= 12, `R-37: stained glass, locks and gates`);
  for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 12000, 4000);
  check(w.guardian?.kind === 'prism_gargoyle' && w.guardian.name === 'PRISM GARGOYLE', 'R-37: guardian Prism Gargoyle');
  for (const k of ['glass_moth', 'gargoyle_imp', 'bell_wisp', 'shard_knight'] as const) check(w.enemies.some((e) => e.kind === k), `R-37: ${k}`);
  check(w.music === 'citadel' && BGM.has('citadel'), `R-37: Cathedral of Light plays (${w.music})`);
  for (const id of ['lens_shift', 'prism_ray', 'prism_chime', 'gargoyle_shatter']) check(SFX.has(id), `R-37: sound ${id}`);
  const put = (c: number, r: number) => Engine.pe_debug(s.handle, 5, (c << 16) | r);
  const idle = (n: number) => {
    const evs: GameEvent[] = [];
    for (let f = 0; f < n; f++) evs.push(...stepRealmSession(s, input(), 700, 360));
    return evs;
  };
  const sfx = (evs: GameEvent[], id: string) => evs.some((e) => e.type === 'sfx' && e.id === id);
  // X shifts lens Ruby -> Emerald
  let evs = stepRealmSession(s, input({ fire: true }), 700, 360);
  evs.push(...idle(6));
  check(sfx(evs, 'lens_shift') && w.lens === 2 && count(T.EMERALD_ON) >= 10 && count(T.RUBY_OFF) >= 10, 'R-37: X shifts lens to Emerald');
  // Y fires Prism Ray
  evs = stepRealmSession(s, input({ spin: true }), 700, 360);
  check(sfx(evs, 'prism_ray') && w.prismRays.length >= 3, 'R-37: Y fires Prism Ray');
  // Debug 33 shatters Prism Gargoyle shield, then stomp hurts it
  Engine.pe_debug(s.handle, 3, 0);
  put(206, 58);
  idle(10);
  check(Engine.pe_debug(s.handle, 33, 5) === 1, 'R-37: debug 33 shatters Prism Gargoyle shield');
  idle(15);
  const hp0 = w.guardian!.hp;
  const g = w.guardian!;
  put(Math.floor((g.x + g.w / 2) / REALM_TILE), Math.floor(g.y / REALM_TILE) - 2);
  idle(30);
  check(w.guardian!.hp < hp0, `R-37: you stomp the dazed Prism Gargoyle (${w.guardian!.hp}/${hp0})`);
  destroyRealmSession(s);

  // The whole fight with real buttons: match its color, shoot it from below
  // (▲ + Y), stomp it, dodge the shard rain and jump over the dive
  for (const fury of [false, true]) {
    const d = createRealmSession(CITADEL, jsEngine);
    const dw = d.world;
    Engine.pe_debug(d.handle, 3, 0);
    if (fury) {
      Engine.pe_debug(d.handle, 10, 0);
      Engine.pe_debug(d.handle, 5, (Math.floor(dw.gongX / REALM_TILE) << 16) | Math.round(dw.gongY / REALM_TILE));
      for (let f = 0; f < 120; f++) stepRealmSession(d, input(), 700, 360);
      stepRealmSession(d, input({ up: true }), 700, 360);
      stepRealmSession(d, input(), 700, 360);
      check(dw.fury, 'R-37: the gong brings the Prism Gargoyle back furious');
    }
    let pressX = 0;
    let pressY = 0;
    let pace = 100;
    const r = duel(d, (v, danger) => {
      const px = dw.player.x + dw.player.w / 2;
      const dx = v.gx - px;
      const keys: Partial<InputState> = {};
      if (pressX > 0) keys.fire = --pressX === 1;
      if (pressY > 0) {
        pressY--;
        keys.up = pressY < 4;
        keys.spin = pressY === 1;
      }
      if (v.state === 3) return { go: dx, jump: Math.abs(dx) < 80 ? 16 : 0, keys };
      if (v.state === 5) return { go: dw.player.onGround ? 0 : -dx, jump: Math.abs(dx) < 230 ? 20 : 0, keys };
      if (v.state === 4) {
        // Never stand still under the rain: walk from end to end
        if (px < 201 * REALM_TILE) pace = 100;
        else if (px > 233 * REALM_TILE) pace = -100;
        return { go: pace, keys };
      }
      if (dw.lens !== v.color) pressX ||= dw.lensCool === 0 ? 6 : 0;
      else if (Math.abs(dx) < 40 && dw.prismCool === 0) pressY ||= 12;
      return { go: Math.abs(dx) > 26 ? dx : 0, jump: danger ? 14 : 0, keys };
    });
    const name = fury ? 'the furious Prism Gargoyle' : 'the Prism Gargoyle';
    check(r.won, `R-37: ${name} falls to real buttons (${r.seconds.toFixed(1)} s, ${r.hits} hits taken)`);
    check(r.seconds >= 20 && r.seconds < 120, `R-37: ${name} lasts a while (${r.seconds.toFixed(1)} s)`);
    check(['2:0', '2:2', '2:3', '2:4'].every((k) => r.moments.has(k)) && (fury || r.moments.has('1:4')), `R-37: ${name} dives in phase 2 and reforms its shield after every daze`);
    destroyRealmSession(d);
  }
}

// R-38 Alchemist's Cellar (3.48): X tosses arcing Transmute Flask (crystallizes
// ACID_POOL -> SALT_CRUST, lights CAULDRON, foams Grand Alembic), Y triggers mid-air Fizz Boost
{
  const ALCHEMY = 37;
  const s = createRealmSession(ALCHEMY, jsEngine);
  const w = s.world;
  check(w.realm === 'alchemy' && w.name === "ALCHEMIST'S CELLAR" && w.code === 'R-38', "R-38: Alchemist's Cellar");
  const count = (t: number) => w.tiles.filter((v) => v === t).length;
  check(count(T.ACID_POOL) >= 30 && count(T.CAULDRON) >= 4 && count(T.RUNE_GATE) >= 12, `R-38: acid pools, cauldrons and rune gates`);
  for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 12000, 4000);
  check(w.guardian?.kind === 'grand_alembic' && w.guardian.name === 'GRAND ALEMBIC', 'R-38: guardian Grand Alembic');
  for (const k of ['flask_slime', 'homunculus', 'fume_bat', 'mortar_golem'] as const) check(w.enemies.some((e) => e.kind === k), `R-38: ${k}`);
  check(w.music === 'alchemy' && BGM.has('alchemy'), `R-38: Bubbling Flasks plays (${w.music})`);
  for (const id of ['flask_toss', 'flask_splash', 'acid_cure', 'cauldron_lit', 'fizz_boost', 'alembic_foam']) check(SFX.has(id), `R-38: sound ${id}`);
  const put = (c: number, r: number) => Engine.pe_debug(s.handle, 5, (c << 16) | r);
  const idle = (n: number) => {
    const evs: GameEvent[] = [];
    for (let f = 0; f < n; f++) evs.push(...stepRealmSession(s, input(), 700, 360));
    return evs;
  };
  const sfx = (evs: GameEvent[], id: string) => evs.some((e) => e.type === 'sfx' && e.id === id);
  // X tosses flask into acid vat at cols 101..108
  put(98, 32);
  idle(10);
  stepRealmSession(s, input({ right: true }), 700, 360);
  let evs = stepRealmSession(s, input({ fire: true }), 700, 360);
  evs.push(...idle(55));
  check(sfx(evs, 'flask_toss') && sfx(evs, 'acid_cure') && count(T.SALT_CRUST) >= 4, 'R-38: X transmute flask crystallizes acid into salt crust');
  // Y triggers mid-air Fizz Boost
  for (let f = 0; f < 8; f++) stepRealmSession(s, input({ jump: true }), 700, 360);
  evs = stepRealmSession(s, input({ jump: true, spin: true }), 700, 360);
  check(sfx(evs, 'fizz_boost') && w.fizzUsed && w.player.vy < -5, 'R-38: Y mid-air Fizz Boost launches upward');
  // Debug 34 foams Grand Alembic, then stomp hurts it
  Engine.pe_debug(s.handle, 3, 0);
  put(250, 78);
  idle(10);
  check(Engine.pe_debug(s.handle, 34, 2) === 1, 'R-38: debug 34 foams Grand Alembic');
  idle(15);
  const hp0 = w.guardian!.hp;
  const g = w.guardian!;
  put(Math.floor((g.x + g.w / 2) / REALM_TILE), Math.floor(g.y / REALM_TILE) - 2);
  idle(30);
  check(w.guardian!.hp < hp0, `R-38: you stomp the foaming Grand Alembic (${w.guardian!.hp}/${hp0})`);
  destroyRealmSession(s);

  // The whole fight with real buttons: keep away, toss a flask while the lid
  // is open, stomp it, get out from under its leap and jump over the waves
  for (const fury of [false, true]) {
    const d = createRealmSession(ALCHEMY, jsEngine);
    const dw = d.world;
    Engine.pe_debug(d.handle, 3, 0);
    if (fury) {
      Engine.pe_debug(d.handle, 10, 0);
      Engine.pe_debug(d.handle, 5, (Math.floor(dw.gongX / REALM_TILE) << 16) | Math.round(dw.gongY / REALM_TILE));
      for (let f = 0; f < 120; f++) stepRealmSession(d, input(), 700, 360);
      stepRealmSession(d, input({ up: true }), 700, 360);
      stepRealmSession(d, input(), 700, 360);
      check(dw.fury, 'R-38: the gong brings the Grand Alembic back furious');
    } else {
      Engine.pe_debug(d.handle, 5, (257 << 16) | 78);
    }
    // Which way it runs from the leap (from a corner, under it)
    let flee = 0;
    const r = duel(d, (v, danger, f) => {
      const px = dw.player.x + dw.player.w / 2;
      const dx = v.gx - px;
      const away = px < 243 * REALM_TILE ? 100 : px > 283 * REALM_TILE ? -100 : -dx;
      const jump = danger ? 14 : 0;
      if (v.state === 3) return { go: dx, jump: Math.abs(dx) < 80 ? 16 : 0 };
      if (v.state !== 5 && v.state !== 6) flee = 0;
      else if (flee === 0) flee = dx > 0 && px < 247 * REALM_TILE ? 100 : dx < 0 && px > 279 * REALM_TILE ? -100 : -dx;
      if (v.state === 6) return { go: flee, jump, keys: { run: Math.abs(flee) === 100 } };
      if (v.state !== 1) return { go: Math.abs(dx) < 150 ? away : 0, jump };
      if (Math.abs(dx) > 250) return { go: dx, jump };
      if (Math.abs(dx) < 70) return { go: away, jump };
      const facing = dx > 0 === dw.player.facing > 0;
      return { go: facing ? 0 : dx, jump, keys: { fire: facing && dw.flaskCool === 0 && f % 2 === 0 } };
    });
    const name = fury ? 'the furious Grand Alembic' : 'the Grand Alembic';
    check(r.won, `R-38: ${name} falls to real buttons (${r.seconds.toFixed(1)} s, ${r.hits} hits taken)`);
    check(r.seconds >= 20 && r.seconds < 120, `R-38: ${name} lasts a while (${r.seconds.toFixed(1)} s)`);
    check(['2:6', '2:5', '2:3', '2:4'].every((k) => r.moments.has(k)) && (fury || r.moments.has('1:4')), `R-38: ${name} leaps in phase 2 and gets back up after every daze`);
    destroyRealmSession(d);
  }
}

// R-39 to R-41 (3.53): Beyond the Map. X, Y and the guardian's opening of each
// one with real buttons (the whole duels are played in `cargo test`)
for (const r of [
  { i: 38, id: 'yarn', code: 'R-39', name: 'YARNWICK', foe: 'king_tangle', foeName: 'KING TANGLE', beasts: ['pin_hog', 'button_bug', 'wool_moth', 'sock_snake'], tiles: [T.PEG, T.LOOSE], sfx: ['knit', 'scarf', 'thread', 'unravel', 'knob', 'yarn_roll'] },
  { i: 39, id: 'post', code: 'R-40', name: 'POSTMARK STATION', foe: 'grand_franker', foeName: 'GRAND FRANKER', beasts: ['box_hopper', 'letter_owl', 'stamp_roller', 'tube_mouse'], tiles: [T.SLOT], sfx: ['stamp_throw', 'stamped', 'swap', 'scale', 'parcel_land', 'press_warn', 'press_jam'] },
  { i: 40, id: 'fossil', code: 'R-41', name: 'FOSSIL HOLLOW', foe: 'bonehorn', foeName: 'OLD BONEHORN', beasts: ['raptorling', 'pterling', 'ammonite', 'tar_blob'], tiles: [T.BOULDER], sfx: ['nub_leap', 'nub_call', 'nub_hide', 'nub_charge', 'pebble', 'bone_chime', 'boulder_smash', 'bone_fall', 'bone_rattle'] },
]) {
  const s = createRealmSession(r.i, jsEngine);
  const w = s.world;
  const meta = REALM_METAS[r.i];
  check(meta.id === r.id && meta.code === r.code && meta.name === r.name && w.realm === r.id, `${r.code}: name and code`);
  check(meta.guardianName === r.foeName && w.guardian?.kind === r.foe, `${r.code}: guardian`);
  stepRealmSession(s, input(), 700, 360);
  const has = (t: number) => w.tiles.indexOf(t) >= 0;
  check([T.REALM_TOP, T.REALM_WALL, T.REALM_SEA, T.LOCK, T.LOCK_GATE, ...r.tiles].every(has), `${r.code}: its tiles are on the map`);
  check(BGM.has(r.id) && r.sfx.every((id) => (ALL_SFX as readonly string[]).includes(id)), `${r.code}: music and sounds`);
  const put = (col: number, row: number) => {
    Engine.pe_debug(s.handle, 5, (col << 16) | row);
    for (let f = 0; f < 12; f++) stepRealmSession(s, input(), 700, 360);
  };
  const press = (keys: Parameters<typeof input>[0], wait: number): GameEvent[] => {
    const evs = stepRealmSession(s, input(keys), 700, 360);
    for (let f = 0; f < wait; f++) evs.push(...stepRealmSession(s, input(), 700, 360));
    return evs;
  };
  const heard = (evs: GameEvent[], id: string) => evs.some((e) => e.type === 'sfx' && e.id === id);
  if (r.id === 'yarn') {
    put(83, 50);
    press({ right: true }, 2);
    const evs = press({ fire: true }, 60);
    check(heard(evs, 'knit') && w.tiles.filter((t) => t === T.KNIT).length === 5 && w.stitches === 5, 'R-39: X knits a bridge of five stitches');
    put(145, 50);
    const knob = press({ up: true, spin: true }, 20);
    check(heard(knob, 'knob') && w.knobsPulled === 1 && w.tiles[47 * w.cols + 146] !== T.LOCK_GATE, 'R-39: ▲ + Y pulls the thread knob and the tower opens');
  } else if (r.id === 'post') {
    put(90, 84);
    press({ right: true }, 2);
    const evs = press({ fire: true }, 70);
    check(heard(evs, 'stamped') && w.stampOn, 'R-40: X sticks a stamp to the parcel over the glue');
    const x0 = w.player.x;
    const swap = press({ spin: true }, 10);
    check(heard(swap, 'swap') && w.swaps === 1 && w.player.x > x0 + 10 * REALM_TILE, 'R-40: Y trades places with it, across the glue');
  } else {
    put(80, 40);
    const evs = press({ spin: true }, 10);
    check(w.nubOn && (heard(evs, 'nub_call') || heard(evs, 'nub_leap')), 'R-41: Y calls Nub and you ride it');
    const smash: GameEvent[] = [];
    put(106, 40);
    for (let k = 0; k < 4 && w.bouldersSmashed === 0; k++) {
      smash.push(...stepRealmSession(s, input({ right: true, fire: true }), 700, 360));
      for (let f = 0; f < 45; f++) smash.push(...stepRealmSession(s, input({ right: true }), 700, 360));
    }
    check(heard(smash, 'boulder_smash') && w.bouldersSmashed >= 1, "R-41: Nub's charge (X) smashes a boulder");
  }
  // (the view only holds the critters near you: visit the whole ground)
  const seen = new Set<string>();
  for (let col = 60; col <= 230; col += 10) {
    Engine.pe_debug(s.handle, 5, (col << 16) | (r.id === 'yarn' ? 50 : r.id === 'post' ? 84 : 40));
    for (let f = 0; f < 3; f++) stepRealmSession(s, input(), 700, 360);
    for (const e of w.enemies) seen.add(e.kind);
  }
  check(r.beasts.every((k) => seen.has(k)), `${r.code}: its four critters live there (${r.beasts.filter((k) => !seen.has(k)).join(', ') || 'all seen'})`);
  // The guardian knocked over (debug 35 to 37) takes one stomp
  const [arena, floor] = r.id === 'yarn' ? [245, 53] : r.id === 'post' ? [140, 20] : [245, 43];
  Engine.pe_debug(s.handle, 3, 0);
  put(arena, floor);
  check(Engine.pe_debug(s.handle, r.i - 3, 3) === 1, `${r.code}: debug ${r.i - 3} knocks ${r.foeName} over`);
  for (let f = 0; f < 15; f++) stepRealmSession(s, input(), 700, 360);
  const g = w.guardian!;
  const hp0 = g.hp;
  Engine.pe_debug(s.handle, 5, (Math.floor((g.x + g.w / 2) / REALM_TILE) << 16) | (Math.floor(g.y / REALM_TILE) - 2));
  for (let f = 0; f < 40; f++) stepRealmSession(s, input(), 700, 360);
  check(w.guardian!.hp === hp0 - 2, `${r.code}: one stomp hurts ${r.foeName} while it is down (${w.guardian!.hp}/${hp0})`);
  destroyRealmSession(s);
}

// Wonders (3.41): every now and then something wonderful happens in any
// realm (pe_debug 27 starts one at once): an Orb Shower, Moon Hop, a
// Guiding Wisp, Lucky Hour or a Wishing Star. None of it is saved
{
  const s = createRealmSession(0, jsEngine);
  const w = s.world;
  const idle = (n: number) => {
    const evs: GameEvent[] = [];
    for (let f = 0; f < n; f++) evs.push(...stepRealmSession(s, input(), 700, 360));
    return evs;
  };
  const sfx = (evs: GameEvent[], id: string) => evs.some((e) => e.type === 'sfx' && e.id === id);
  idle(10);
  check(w.wonder.kind === 0 && w.wondersSeen === 0, 'Wonders: none at the start');
  for (const id of ['wonder', 'wonder_end', 'wish_star_fall', 'wish_star_land', 'wisp_chime']) check(SFX.has(id), `Wonders: sound ${id}`);
  // Orb Shower
  Engine.pe_debug(s.handle, 27, 1);
  let evs = idle(240);
  check(w.wonder.kind === 1 && w.wondersSeen === 1, `Wonders: Orb Shower (${w.wonder.kind})`);
  check(w.wonderOrbs.length > 0 && w.wonderOrbs.length <= 24, `Wonders: the orbs fall (${w.wonderOrbs.length})`);
  // Moon Hop: you jump far higher
  const jump = () => {
    const y0 = w.player.y;
    let top = y0;
    for (let f = 0; f < 120; f++) {
      stepRealmSession(s, input({ jump: true }), 700, 360);
      top = Math.min(top, w.player.y);
    }
    idle(120);
    return y0 - top;
  };
  Engine.pe_debug(s.handle, 27, 0);
  idle(3);
  const normal = jump();
  Engine.pe_debug(s.handle, 27, 2);
  idle(1);
  check(w.wonder.kind === 2, 'Wonders: Moon Hop');
  const moon = jump();
  check(moon > normal * 1.6, `Wonders: you jump far higher (${Math.round(moon)} vs ${Math.round(normal)})`);
  // Guiding Wisp
  Engine.pe_debug(s.handle, 27, 3);
  idle(60);
  check(w.wonder.kind === 3 && w.wisp !== null, 'Wonders: a Guiding Wisp');
  // Wishing Star: it lands, and catching it grants the Prism Star
  Engine.pe_debug(s.handle, 27, 5);
  evs = idle(2);
  check(w.wishStar !== null && !w.wishStar.landed, 'Wonders: a Wishing Star falls');
  let landed = false;
  for (let f = 0; f < 400 && !landed; f++) {
    evs.push(...idle(1));
    landed = w.wishStar?.landed ?? false;
  }
  check(landed && sfx(evs, 'wish_star_land'), 'Wonders: the star lands');
  const st = w.wishStar!;
  Engine.pe_debug(s.handle, 5, (Math.floor(st.x / REALM_TILE) << 16) | Math.round((st.y + 12) / REALM_TILE));
  idle(4);
  check(w.wishStars === 1 && w.player.starTimer > 0, `Wonders: wish granted, Prism Star (${w.wishStars})`);
  check(w.wondersSeen === 4, `Wonders: four seen (${w.wondersSeen})`);
  destroyRealmSession(s);
}

// Pesca en todos los reinos
for (let i = 0; i < REALM_COUNT; i++) {
  const s = createRealmSession(i, jsEngine);
  const w = s.world;
  const spot = w.fishingSpots[0];
  Engine.pe_debug(s.handle, 5, (Math.floor(spot.x / REALM_TILE) << 16) | Math.round(spot.y / REALM_TILE));
  for (let f = 0; f < 8; f++) stepRealmSession(s, input(), 700, 360);
  stepRealmSession(s, input({ fire: true }), 700, 360);
  let bite = false;
  for (let f = 0; f < 320 && !bite; f++) {
    w.player.invuln = 99;
    const evs = stepRealmSession(s, input(), 700, 360);
    bite = evs.some((e) => e.type === 'sfx' && e.id === 'bite');
  }
  stepRealmSession(s, input({ jump: true }), 700, 360);
  check(bite && w.lastCatch.length > 0, `${w.code}: pescar (${w.lastCatch || 'nada'})`);
  destroyRealmSession(s);
}

// 3.6: Estrella Prisma (invencible, arrolla enemigos) y enemigos dorados (+10 orbes)
for (let i = 0; i < REALM_COUNT; i++) {
  const s = createRealmSession(i, jsEngine);
  const w = s.world;
  const tracker = new AchievementTracker();
  for (let f = 0; f < 10; f++) stepRealmSession(s, input(), 700, 360);
  tracker.begin(w);
  const star = w.pickups.find((p) => p.kind === 'super_star')!;
  Engine.pe_debug(s.handle, 5, (Math.floor(star.x / REALM_TILE) << 16) | (Math.floor(star.y / REALM_TILE) + 1));
  const evs = stepRealmSession(s, input(), 700, 360);
  for (let f = 0; f < 3; f++) stepRealmSession(s, input(), 700, 360);
  const got = evs.some((e) => e.type === 'sfx' && e.id === 'power_star') && w.player.starTimer > 500;
  check(got && w.music === 'power' && BGM.has('power'), `${w.code}: Estrella Prisma (invencible, música Carrera Prisma)`);
  // Vista enorme desde la esquina para ver a todos los enemigos y buscar uno dorado
  Engine.pe_debug(s.handle, 5, (1 << 16) | 1);
  stepRealmSession(s, input(), 24000, 8000);
  const gi = w.enemies.find((e) => e.golden)?.idx ?? -1;
  check(gi >= 0, `${w.code}: hay enemigos dorados`);
  if (gi >= 0) {
    const orbs = w.orbs;
    let killed = false;
    for (let k = 0; k < 4 && !killed; k++) {
      const e = w.enemies.find((x) => x.idx === gi);
      if (!e) {
        killed = true;
        break;
      }
      // Redondeado: un dorado que nada un poco sobre el fondo (R-19) queda
      // igual al alcance de la estrella
      Engine.pe_debug(s.handle, 5, (Math.floor((e.x + e.w / 2) / REALM_TILE) << 16) | Math.round((e.y + e.h) / REALM_TILE));
      stepRealmSession(s, input(), 24000, 8000);
      killed = !w.enemies.some((x) => x.idx === gi);
    }
    check(killed && w.goldenKills === 1 && w.starKills >= 1 && w.orbs >= orbs + 11, `${w.code}: la estrella arrolla al dorado (+${w.orbs - orbs} orbes)`);
  }
  const prog = {
    highScore: 0,
    totalOrbs: 0,
    lastRealmIndex: 0,
    realms: {},
    achievements: [] as string[],
    stats: { chests: 0, blocks: 0, buys: 0, quests: 0, bosses: 0, rings: 0, fish: 0, goldenFish: 0, stars: 0, hooks: 0, freezes: 0, echoOpens: 0, pianoNotes: 0, frozen: 0, starKills: 9, goldenKills: 9, brawls: 0, drills: 0, veins: 0, gems: 0, warps: 0, reflects: 0 },
  };
  const r = tracker.update(w, prog);
  check(r.unlocked.some((a) => a.id === 'prisma') && r.unlocked.some((a) => a.id === 'fiebre_oro'), `${w.code}: logros "Arcoíris imparable" y "Fiebre del oro"`);
  destroyRealmSession(s);
}

// 3.7: Desafío de Combate (3 oleadas) y medallas de reino
for (let i = 0; i < REALM_COUNT; i++) {
  const s = createRealmSession(i, jsEngine);
  const w = s.world;
  check(w.brawls.length === 1, `${w.code}: tótem de combate (${w.brawls[0]?.name ?? '-'})`);
  const b = w.brawls[0];
  Engine.pe_debug(s.handle, 5, (Math.floor(b.x / REALM_TILE) << 16) | Math.round(b.y / REALM_TILE));
  for (let f = 0; f < 4; f++) stepRealmSession(s, input(), 700, 360);
  const evs = stepRealmSession(s, input({ up: true }), 700, 360);
  for (let f = 0; f < 3; f++) stepRealmSession(s, input(), 700, 360);
  const ab = w.activeBrawl;
  check(
    !!ab && ab.wave === 1 && ab.left === 3 && evs.some((e) => e.type === 'sfx' && e.id === 'arena_wave') && w.music === 'boss',
    `${w.code}: ▲ empieza la oleada 1/3 (${ab?.left ?? 0} enemigos, música ${w.music})`
  );
  // Medallas: bronce/plata/oro según lo completado
  check(realmMedal(w) === 0 && medalChecks(w).length === 6, `${w.code}: sin medalla al empezar`);
  const silver = { ...w, cleared: true, relics: w.relicsTotal, chestsOpened: w.chests.length };
  check(realmMedal(silver) === 2, `${w.code}: medalla de plata con guardián, reliquias y cofres`);
  const gold = { ...silver, secretsFound: w.secrets.length, questState: 3, brawls: w.brawls.map((x) => ({ ...x, won: true })) };
  check(realmMedal(gold) === 3, `${w.code}: medalla de oro al 100%`);
  if (i === 0) {
    const tracker = new AchievementTracker();
    tracker.begin(gold);
    const prog = {
      highScore: 0,
      totalOrbs: 0,
      lastRealmIndex: 0,
      realms: {},
      achievements: [] as string[],
      stats: { chests: 0, blocks: 0, buys: 0, quests: 0, bosses: 0, rings: 0, fish: 0, goldenFish: 0, stars: 0, hooks: 0, freezes: 0, echoOpens: 0, pianoNotes: 0, frozen: 0, starKills: 0, goldenKills: 0, brawls: 0, drills: 0, veins: 0, gems: 0, warps: 0, reflects: 0 },
    };
    const r = tracker.update(gold, prog);
    const rec = (r.progress.realms as Record<number, { medal: number }>)[0];
    check(r.medal === 3 && rec?.medal === 3 && r.unlocked.some((a) => a.id === 'perfeccionista'), 'la medalla de oro se guarda y da el logro "Perfeccionista"');
    const again = tracker.update(gold, r.progress);
    check(again.medal === null, 'la medalla no se repite');
  }
  destroyRealmSession(s);
}

// 3.16: Revancha de guardianes: el gong despierta la furia del guardián vencido
for (let i = 0; i < REALM_COUNT; i++) {
  const s = createRealmSession(i, jsEngine);
  const w = s.world;
  const gc = Math.floor(w.gongX / REALM_TILE);
  const gr = Math.round(w.gongY / REALM_TILE);
  check(w.gongX > 0 && w.tiles[gr * w.cols + gc] !== T.AIR && w.tiles[(gr - 1) * w.cols + gc] === T.AIR, `${w.code}: gong de la revancha en suelo firme`);
  const atGong = () => {
    Engine.pe_debug(s.handle, 5, (gc << 16) | gr);
    for (let f = 0; f < 6; f++) stepRealmSession(s, input(), 700, 360);
    return stepRealmSession(s, input({ up: true }), 700, 360);
  };
  atGong();
  check(!w.fury, `${w.code}: el gong no suena con el guardián vivo`);
  Engine.pe_debug(s.handle, 10, 0);
  for (let f = 0; f < 5; f++) stepRealmSession(s, input(), 700, 360);
  check(w.guardian?.defeated === true && w.portal.open, `${w.code}: guardián vencido y portal abierto`);
  const evs = atGong();
  stepRealmSession(s, input(), 700, 360);
  const g = w.guardian;
  check(
    w.fury && !!g && g.active && !g.defeated && g.phase === 2 && evs.some((e) => e.type === 'sfx' && e.id === 'gong') && !w.portal.open && w.music === 'boss',
    `${w.code}: ▲ junto al gong: ${g?.name ?? '-'} vuelve furioso (fase ${g?.phase ?? 0}, ${g?.hp ?? 0}/${g?.maxHp ?? 0} de vida)`
  );
  const t0 = w.furyTime;
  for (let f = 0; f < 30; f++) {
    w.player.invuln = 99;
    stepRealmSession(s, input(), 700, 360);
  }
  check(w.furyTime > t0, `${w.code}: corre el cronómetro de la revancha`);
  // Alejarse de la arena calma la furia y vuelve a abrir el portal
  const far = [...w.fishingSpots].sort((a, b) => Math.abs(b.x - w.gongX) - Math.abs(a.x - w.gongX))[0];
  Engine.pe_debug(s.handle, 5, (Math.floor(far.x / REALM_TILE) << 16) | Math.round(far.y / REALM_TILE));
  for (let f = 0; f < 6; f++) stepRealmSession(s, input(), 700, 360);
  check(!w.fury && w.guardian?.defeated === true && w.portal.open, `${w.code}: alejarse calma la furia`);
  destroyRealmSession(s);
}

// 3.49: the portal is entered with ▲ and the run goes on when you come back.
// Fast travel used to end the realm at once: the portal stands on a shrine
type ClearEvent = Extract<GameEvent, { type: 'realm_cleared' }>;
for (let i = 0; i < REALM_COUNT; i++) {
  const s = createRealmSession(i, jsEngine);
  const w = s.world;
  const cleared = (evs: GameEvent[]) => evs.filter((e): e is ClearEvent => e.type === 'realm_cleared');
  const steps = (session: typeof s, n: number, p: Partial<InputState> = {}) => {
    const evs: GameEvent[] = [];
    for (let f = 0; f < n; f++) evs.push(...stepRealmSession(session, input(p), 700, 360));
    return evs;
  };
  Engine.pe_debug(s.handle, 1, 0);
  Engine.pe_debug(s.handle, 4, 37);
  steps(s, 5);
  const shrine = w.shrines.findIndex((q) => q.x === w.portal.x && q.y === w.portal.y);
  teleportRealmSession(s, shrine);
  const closed = [...steps(s, 10), ...steps(s, 1, { up: true })];
  check(shrine >= 0 && !w.portal.near && !w.cleared && cleared(closed).length === 0, `${w.code}: ▲ at the closed portal does nothing`);
  Engine.pe_debug(s.handle, 10, 0);
  steps(s, 5, { up: true });
  teleportRealmSession(s, shrine);
  const wait = [...steps(s, 20, { up: true }), ...steps(s, 280)];
  check(w.portal.open && w.portal.near && !w.cleared && cleared(wait).length === 0, `${w.code}: fast travel to the portal's shrine doesn't end the realm`);
  const orbs = w.orbs;
  const first = cleared(steps(s, 1, { up: true }));
  check(w.cleared && first.length === 1 && first[0].newOrbs === orbs, `${w.code}: ▲ at the portal ends it (${orbs} orbs)`);

  // On the clear screen the run is saved; it loads back at the open portal
  steps(s, 30);
  const data = saveRealmSession(s);
  const back = createRealmSession(i, jsEngine, data);
  steps(back, 30);
  const b = back.world;
  check(back.loaded && !b.cleared && b.portal.near && b.guardian?.defeated === true && b.orbs === orbs, `${w.code}: coming back, the run goes on at the open portal`);
  const second = cleared(steps(back, 1, { up: true }));
  const record = (p: SaveProgress, e: ClearEvent) => recordRealmClear(p, e.realmIndex, e.score, e.newOrbs, e.relics, e.exploredPct, e.timeFrames, e.secrets);
  if (first.length === 1 && second.length === 1) {
    const one = record(DEFAULT_PROGRESS, first[0]);
    const two = record(one, second[0]);
    check(
      two.totalOrbs === one.totalOrbs && two.highScore === one.highScore && two.realms[i].bestTimeFrames === one.realms[i].bestTimeFrames && second[0].timeFrames === first[0].timeFrames,
      `${w.code}: leaving twice pays once (${two.totalOrbs} orbs, ${two.highScore} points)`
    );
  } else check(false, `${w.code}: leaves the realm twice`);
  if (i === 0) {
    const next = nextMedal(w);
    check(next?.tier === 2 && next.missing.length === 2 && next.missing[0].startsWith('Relics 0/'), `the clear screen says what silver still needs (${next?.missing.join(', ')})`);
    // B stays in the realm, A asks for the next one
    steps(back, 60);
    steps(back, 1, { run: true });
    check(!b.cleared && !b.requestNext && b.portal.near, 'clear screen: B keeps playing here');
    steps(s, 30);
    steps(s, 1, { jump: true });
    check(w.cleared && w.requestNext, 'clear screen: A goes on to the next realm');
  }
  destroyRealmSession(back);
  destroyRealmSession(s);
}
{
  // El trofeo de furia queda en la ficha del reino y da el logro
  const s = createRealmSession(0, jsEngine);
  const tracker = new AchievementTracker();
  for (let f = 0; f < 5; f++) stepRealmSession(s, input(), 700, 360);
  tracker.begin(s.world);
  const prog = {
    highScore: 0,
    totalOrbs: 0,
    lastRealmIndex: 0,
    realms: {},
    achievements: [] as string[],
    stats: { chests: 0, blocks: 0, buys: 0, quests: 0, bosses: 0, rings: 0, fish: 0, goldenFish: 0, stars: 0, hooks: 0, freezes: 0, echoOpens: 0, pianoNotes: 0, frozen: 0, eruptions: 0, starKills: 0, goldenKills: 0, brawls: 0, drills: 0, veins: 0, gems: 0, warps: 0, reflects: 0 },
  };
  const won = { ...s.world, furyWins: 1, furyBest: 3600 };
  const r = tracker.update(won, prog);
  const rec = (r.progress.realms as Record<number, { fury?: boolean }>)[0];
  check(r.unlocked.some((a) => a.id === 'furia') && rec?.fury === true, 'logro "Furia domada" y trofeo 🔥 en la ficha de R-1');
  check(r.progress.stats.bosses === 0, 'la revancha no cuenta como un guardián más');
  destroyRealmSession(s);
}

// 3.19: Bestiario: cada especie tiene ficha y sprite, y el motor avisa cada derrota
{
  const atlas = buildGameAtlas();
  const found = new Map<string, Set<number>>();
  for (let i = 0; i < REALM_COUNT; i++) {
    const s = createRealmSession(i, jsEngine);
    const g = GUARDIANS.find((x) => x.realm === i);
    check(!!g && g.name === s.world.guardianName && atlas.frames.has(g.sprite), `${s.world.code}: ficha del guardián ${s.world.guardianName} (${g?.sprite ?? '-'})`);
    for (const night of [0, 4000]) {
      Engine.pe_debug(s.handle, 2, night);
      Engine.pe_debug(s.handle, 5, (1 << 16) | 1);
      stepRealmSession(s, input(), 24000, 8000);
      for (const e of s.world.enemies) {
        if (!found.has(e.kind)) found.set(e.kind, new Set());
        found.get(e.kind)!.add(i);
      }
    }
    destroyRealmSession(s);
  }
  const missing = [...found.keys()].filter((k) => !beastInfo(k));
  check(missing.length === 0, `todas las especies tienen ficha en el Bestiario (${found.size} especies) ${missing.join(',')}`);
  const badHome = BEASTS.filter((b) => !found.get(b.kind)?.has(b.realms[0]) || b.realms.some((r) => !found.get(b.kind)?.has(r)));
  check(badHome.length === 0, `cada ficha dice bien en qué reinos vive ${badHome.map((b) => b.kind).join(',')}`);
  // (3.49: R-31 to R-34 had none, and their veins looked like holes)
  const noVein = REALM_METAS.filter((m) => !['vein', 'gem'].every((k) => atlas.frames.has(`t_${k}_${m.id}_0`) && atlas.frames.has(`t_${k}_${m.id}_1`)));
  check(noVein.length === 0, `Every realm has its vein sprites (${noVein.map((m) => m.code).join(', ') || 'none missing'})`);
  const noSprite = BEASTS.filter((b) => !atlas.frames.has(beastSprite(b.kind)));
  check(noSprite.length === 0, `cada especie tiene sprite ${noSprite.map((b) => b.kind).join(',')}`);
  check(new Set(BEASTS.map((b) => b.kind)).size === BEASTS.length && GUARDIANS.length === REALM_COUNT, `${BEASTS.length} especies y ${GUARDIANS.length} guardianes sin repetir`);

  // Con la Estrella Prisma, arrollar un topo de R-1 avisa su especie
  const s = createRealmSession(0, jsEngine);
  const w = s.world;
  const tracker = new AchievementTracker();
  for (let f = 0; f < 10; f++) stepRealmSession(s, input(), 700, 360);
  tracker.begin(w);
  const star = w.pickups.find((p) => p.kind === 'super_star')!;
  Engine.pe_debug(s.handle, 5, (Math.floor(star.x / REALM_TILE) << 16) | (Math.floor(star.y / REALM_TILE) + 1));
  stepRealmSession(s, input(), 700, 360);
  Engine.pe_debug(s.handle, 5, (1 << 16) | 1);
  stepRealmSession(s, input(), 24000, 8000);
  const mole = w.enemies.find((e) => e.kind === 'mole')!;
  let kills: GameEvent[] = [];
  for (let k = 0; k < 4 && kills.length === 0; k++) {
    const e = w.enemies.find((x) => x.idx === mole.idx);
    if (!e) break;
    Engine.pe_debug(s.handle, 5, (Math.floor((e.x + e.w / 2) / REALM_TILE) << 16) | Math.floor((e.y + e.h) / REALM_TILE));
    kills = stepRealmSession(s, input(), 700, 360).filter((ev) => ev.type === 'kill');
  }
  check(kills.length === 1 && kills[0].type === 'kill' && kills[0].kind === 'mole', `R-1: el motor avisa la derrota de un topo (${JSON.stringify(kills[0] ?? null)})`);
  for (const ev of kills) if (ev.type === 'kill') tracker.noteKill(ev.kind, ev.golden);
  const prog = {
    highScore: 0,
    totalOrbs: 0,
    lastRealmIndex: 0,
    realms: {},
    achievements: [] as string[],
    stats: { chests: 0, blocks: 0, buys: 0, quests: 0, bosses: 0, rings: 0, fish: 0, goldenFish: 0, stars: 0, hooks: 0, freezes: 0, echoOpens: 0, pianoNotes: 0, frozen: 0, eruptions: 0, starKills: 0, goldenKills: 0, brawls: 0, drills: 0, veins: 0, gems: 0, warps: 0, reflects: 0, traps: 0, rides: 0, faroles: 0, shades: 0, cookies: 0, crushes: 0, flipped: 0, meteors: 0 },
  };
  const r = tracker.update(w, prog, 700, 360);
  check(r.progress.bestiary?.mole?.kills === 1 && r.discovered.some((b) => b.kind === 'mole'), `R-1: el topo entra al Bestiario con 1 derrota (${speciesSeen(r.progress)} especies)`);
  const again = tracker.update(w, r.progress, 700, 360);
  check(again.discovered.length === 0 && again.progress.bestiary?.mole?.kills === 1, 'el Bestiario no cuenta dos veces ni repite el aviso');
  const many = { ...r.progress, bestiary: Object.fromEntries(BEASTS.slice(0, 20).map((b) => [b.kind, { kills: 25, golden: 1 }])) };
  const r2 = tracker.update(w, many, 700, 360);
  check(r2.unlocked.some((a) => a.id === 'naturalista') && r2.unlocked.some((a) => a.id === 'gran_cazador'), 'logros "Naturalista" y "Gran cazador"');
  const clean = sanitizeBestiary(JSON.parse(JSON.stringify({ ...many.bestiary, no_existe: { kills: 3 }, mole: { kills: -2, golden: 9 } })));
  check(!clean.no_existe && clean.mole?.kills === 0 && clean.mole?.golden === 0 && clean.bat?.kills === 25, 'el Bestiario guardado se limpia al leerlo');
  check(Object.keys(sanitizeBestiary(undefined)).length === 0, 'un progreso viejo sin Bestiario carga uno vacío');
  destroyRealmSession(s);
}

// Música por trozos: en el teléfono una pista entera tarda segundos y congelaba
// el juego al entrar a un reino con música nueva. Ahora se sintetiza entre cuadros.
{
  let same = 0;
  let worst = 0;
  let fewest = Infinity;
  for (const t of ALL_BGM) {
    const song = getSong(t);
    const whole = encodeWav(renderSong(song));
    // Dos pasadas: por trozo se toma la más rápida (así una pausa del recolector no cuenta)
    let best: number[] = [];
    let out: Float32Array | null = null;
    for (let pass = 0; pass < 2; pass++) {
      const synth = new SongSynth(song);
      const times: number[] = [];
      for (;;) {
        const a = performance.now();
        const done = synth.work(0);
        times.push(performance.now() - a);
        if (done || times.length > 2_000_000) break;
      }
      best = pass === 0 ? times : best.map((x, i) => Math.min(x, times[i] ?? x));
      out = synth.out;
    }
    worst = Math.max(worst, ...best.slice(1));
    fewest = Math.min(fewest, best.length);
    const wav = new WavEncoder(out!);
    while (!wav.work(0));
    if (Buffer.compare(Buffer.from(wav.bytes), Buffer.from(whole)) === 0) same++;
  }
  check(same === ALL_BGM.length, `música por trozos: las ${ALL_BGM.length} pistas salen idénticas a sintetizarlas de una vez (${same})`);
  check(fewest >= 100 && worst < 12, `música por trozos: cada pista va en ${fewest}+ trozos y el más largo tarda ${worst.toFixed(2)} ms en Node`);
}

// Vestuario: un traje por reino y 4 especiales; se repintan dentro del atlas
{
  check(OUTFITS.length === REALM_COUNT + 5 && new Set(OUTFITS.map((o) => o.id)).size === OUTFITS.length, `Vestuario: ${OUTFITS.length} trajes con id único (uno por reino + clásico + 4 especiales)`);
  const perRealm = Array.from({ length: REALM_COUNT }, (_, i) => OUTFITS.filter((o) => o.realm === i));
  check(perRealm.every((l, i) => l.length === 1 && l[0].how.includes(`(${REALM_METAS[i].code})`)), 'Vestuario: cada reino regala exactamente un traje y lo dice en su pista');
  const artChars = new Set(Object.values(PLAYER).join('').split(''));
  check(OUTFIT_PARTS.every((ch) => artChars.has(ch)), 'Vestuario: todas las partes que pinta un traje existen en el arte de Rumbo');
  check(OUTFITS.filter((o) => o.id !== DEFAULT_OUTFIT).every((o) => Object.keys(o.colors).length >= 7), 'Vestuario: cada traje cambia gorra, bufanda, chaqueta y botas');
  const sigs = OUTFITS.map((o) => Buffer.from(outfitSprite(o).data).toString('base64'));
  check(new Set(sigs).size === OUTFITS.length, 'Vestuario: los trajes se ven distintos entre sí');
  // Repintar el atlas sólo toca los cuadros de Rumbo y se puede deshacer
  const atlas = buildGameAtlas();
  const before = Uint8Array.from(atlas.pixels);
  const rects = [...atlas.frames].filter(([n]) => n.startsWith('p_')).map(([, f]) => f);
  const inPlayer = (px: number) => {
    const x = px % atlas.width;
    const y = Math.floor(px / atlas.width);
    return rects.some((f) => x >= f.x && x < f.x + f.w && y >= f.y && y < f.y + f.h);
  };
  check(paintOutfit(atlas, outfitById(DEFAULT_OUTFIT)) === Object.keys(PLAYER).length * 2 && Buffer.compare(Buffer.from(atlas.pixels), Buffer.from(before)) === 0, `Vestuario: el traje clásico repinta los ${Object.keys(PLAYER).length * 2} cuadros idénticos al atlas original`);
  let outside = 0;
  let changed = 0;
  for (const o of OUTFITS.slice(1)) {
    paintOutfit(atlas, o);
    for (let i = 0; i < before.length; i += 4) {
      if (atlas.pixels[i] === before[i] && atlas.pixels[i + 1] === before[i + 1] && atlas.pixels[i + 2] === before[i + 2] && atlas.pixels[i + 3] === before[i + 3]) continue;
      if (inPlayer(i / 4)) changed++;
      else outside++;
    }
  }
  check(changed > 0 && outside === 0, `Vestuario: los trajes sólo repintan a Rumbo (${changed} píxeles cambiados, ${outside} fuera de sus cuadros)`);
  paintOutfit(atlas, outfitById(DEFAULT_OUTFIT));
  check(Buffer.compare(Buffer.from(atlas.pixels), Buffer.from(before)) === 0, 'Vestuario: volver al clásico deja el atlas como estaba');
  // Desbloqueos
  const rec = (cleared: boolean, medal = 0, fury = false): RealmRecord => ({ cleared, bestScore: 0, bestTimeFrames: null, bestExploredPct: 0, bestRelics: 0, bestSecrets: 0, medal, fury });
  const base: SaveProgress = { highScore: 0, totalOrbs: 0, lastRealmIndex: 0, realms: {}, achievements: [], stats: {} as SaveProgress['stats'] };
  check(unlockedOutfits(base).map((o) => o.id).join() === DEFAULT_OUTFIT, 'Vestuario: una partida nueva sólo tiene el traje clásico');
  check(resolveOutfit('minero', base) === DEFAULT_OUTFIT && resolveOutfit('no_existe', base) === DEFAULT_OUTFIT && resolveOutfit(undefined, base) === DEFAULT_OUTFIT, 'Vestuario: un traje bloqueado o desconocido se cambia por el clásico');
  const r1 = { ...base, realms: { 0: rec(true), 13: rec(true) } };
  check(resolveOutfit('minero', r1) === 'minero' && outfitUnlocked(outfitById('origami'), r1) && !outfitUnlocked(outfitById('marinero'), r1), 'Vestuario: vencer al guardián de R-1 y de R-14 da sus trajes');
  const gold = { ...base, realms: Object.fromEntries([0, 1, 2, 3].map((i) => [i, rec(true, 3)])) };
  check(!outfitUnlocked(outfitById('dorado'), gold) && outfitUnlocked(outfitById('dorado'), { ...gold, realms: { ...gold.realms, 4: rec(true, 3) } }), 'Vestuario: el Traje Dorado pide 5 medallas de oro');
  check(outfitUnlocked(outfitById('furia'), { ...base, realms: { 7: rec(true, 1, true) } }), 'Vestuario: ganar una revancha da el traje Furia');
  const book = (n: number) => ({ ...base, bestiary: Object.fromEntries(BEASTS.slice(0, n).map((b) => [b.kind, { kills: 1, golden: 0 }])) });
  check(!outfitUnlocked(outfitById('naturalista'), book(NATURALIST_SPECIES - 1)) && outfitUnlocked(outfitById('naturalista'), book(NATURALIST_SPECIES)), `Vestuario: el traje Naturalista pide ${NATURALIST_SPECIES} especies`);
  const all = { ...base, realms: Object.fromEntries(Array.from({ length: REALM_COUNT }, (_, i) => [i, rec(true)])) };
  check(outfitUnlocked(outfitById('leyenda'), all) && !outfitUnlocked(outfitById('leyenda'), r1) && unlockedOutfits(all).length === REALM_COUNT + 2, 'Vestuario: vencer a todos los guardianes da sus trajes y el de Leyenda');
  check(ALL_SFX.includes('wardrobe'), 'Vestuario: tiene su sonido');
}

// Arranque: nada caro se crea en cada render. useRef(crear()) evalúa crear()
// en CADA render; en GameView eso generaba un mundo entero de R-1 cada vez y
// la portada se pegaba al abrir el juego.
console.log('\n[Partidas guardadas]');
{
  // Partidas reales del motor 3.24 (antes de pasar el juego a inglés). Cada
  // versión nueva tiene que cargarlas igual: así nadie pierde su progreso.
  type SaveFixture = {
    engine: string;
    storageKeys: string[];
    progress: SaveProgress;
    settings: { outfit: string };
    // x, y: dónde quedó Rumbo al cargarla con 3.24 (si quedó dentro de un
    // bloque, el motor lo devuelve a su santuario)
    realms: Array<{ realm: number; x: number; y: number; save: string }>;
  };
  const fx = JSON.parse(readFileSync('scripts/fixtures/saves-3.24.json', 'utf8')) as SaveFixture;
  const storageSrc = readFileSync('src/storage/saveStorage.ts', 'utf8');
  const lostKeys = fx.storageKeys.filter((k) => !storageSrc.includes(`'${k}'`));
  check(lostKeys.length === 0, `Partidas: las claves de guardado no cambian${lostKeys.length ? ' (faltan ' + lostKeys.join(', ') + ')' : ''}`);

  // ¿Todo lo de «a» sigue en «b»? (b puede tener campos nuevos)
  const kept = (a: unknown, b: unknown, path: string, out: string[]): void => {
    if (a && typeof a === 'object') {
      if (!b || typeof b !== 'object') {
        out.push(path);
        return;
      }
      if (Array.isArray(a)) {
        if (!Array.isArray(b) || a.length !== b.length) out.push(path);
        else a.forEach((v, i) => kept(v, b[i], `${path}[${i}]`, out));
        return;
      }
      for (const [k, v] of Object.entries(a)) kept(v, (b as Record<string, unknown>)[k], `${path}.${k}`, out);
    } else if (a !== b) out.push(path);
  };
  const lost: string[] = [];
  kept(fx.progress, sanitizeProgress(JSON.parse(JSON.stringify(fx.progress)) as Partial<SaveProgress>), 'progreso', lost);
  check(lost.length === 0, `Partidas: el progreso de 3.24 se lee completo (medallas, récords, logros, estadísticas, Bestiario)${lost.length ? ' — se pierde ' + lost.slice(0, 5).join(', ') : ''}`);
  const achIds = new Set(ACHIEVEMENTS.map((a) => a.id));
  const goneAch = fx.progress.achievements.filter((id) => !achIds.has(id));
  check(goneAch.length === 0, `Partidas: los logros ganados siguen existiendo${goneAch.length ? ' (faltan ' + goneAch.join(', ') + ')' : ''}`);
  const goneStats = Object.keys(fx.progress.stats).filter((k) => !(k in DEFAULT_PROGRESS.stats));
  check(goneStats.length === 0, `Partidas: las estadísticas guardadas siguen contando${goneStats.length ? ' (faltan ' + goneStats.join(', ') + ')' : ''}`);
  check(OUTFITS.some((o) => o.id === fx.settings.outfit), `Partidas: el traje elegido (${fx.settings.outfit}) sigue existiendo`);

  check(fx.realms.length === 18, 'Partidas: hay una partida de 3.24 por cada uno de los 18 reinos');
  let realmFails = 0;
  for (const r of fx.realms) {
    const m = Object.fromEntries(r.save.split('\n').map((l) => [l.slice(0, l.indexOf('=')), l.slice(l.indexOf('=') + 1)]));
    const s = createRealmSession(r.realm, jsEngine, r.save);
    const w = s.world;
    const tiles = (m.tiles ?? '').split(',').filter(Boolean).map((t) => t.split(':').map(Number));
    const ok =
      s.loaded &&
      w.levelIndex === r.realm &&
      w.orbs === Number(m.orbs) &&
      w.score === Number(m.score) &&
      w.relics === Number(m.relics) &&
      w.chestsOpened === Number(m.chests) &&
      Math.abs(w.player.x - r.x) < 8 &&
      Math.abs(w.player.y - r.y) < 8 &&
      tiles.every(([i, t]) => w.tiles[i] === t);
    if (!ok) {
      realmFails++;
      console.error(`    R-${r.realm + 1}: cargada=${s.loaded} orbes ${w.orbs}/${m.orbs} puntos ${w.score}/${m.score} pos ${w.player.x.toFixed(0)},${w.player.y.toFixed(0)}/${r.x},${r.y}`);
    }
    destroyRealmSession(s);
  }
  check(realmFails === 0, `Partidas: las 18 partidas guardadas con 3.24 cargan con este motor (orbes, puntos, cofres, posición y el terreno cavado)`);

  // 3.49: R-34 to R-38 have new maps. Real saves made on the old ones (3.48,
  // never regenerated) load at the first shrine of the new map with everything
  // earned and without the old terrain.
  const fx48 = JSON.parse(readFileSync('scripts/fixtures/saves-3.48.json', 'utf8')) as { realms: Array<{ realm: number; name: string; save: string }> };
  check([33, 34, 35, 36, 37].every((i) => fx48.realms.filter((r) => r.realm === i).length === 2), 'Saves: two 3.48 saves of each of R-34 to R-38');
  const mapFails: string[] = [];
  for (const r of fx48.realms) {
    const m = Object.fromEntries(r.save.split('\n').map((l) => [l.slice(0, l.indexOf('=')), l.slice(l.indexOf('=') + 1)]));
    const fresh = createRealmSession(r.realm, jsEngine);
    const s = createRealmSession(r.realm, jsEngine, r.save);
    const [w, f] = [s.world, fresh.world];
    const flags = (l: boolean[]) => l.map((v) => (v ? '1' : '0')).join('');
    const wrong: string[] = [];
    if (!s.loaded) wrong.push('not loaded');
    if (w.orbs !== Number(m.orbs) || w.score !== Number(m.score)) wrong.push('orbs or score');
    if (w.relics !== Number(m.relics) || w.secretsFound !== Number(m.secrets) || w.chestsOpened !== Number(m.chests)) wrong.push('relics, secrets or chests');
    if (flags(w.chests.map((c) => c.opened)) !== m.chs || flags(w.secrets.map((c) => c.found)) !== m.sec) wrong.push('which chests or secrets');
    if (flags(w.fragments.map((c) => c.taken)) !== m.frag || flags(w.shrines.map((c) => c.active)) !== m.shr) wrong.push('goals or shrines');
    if (w.guardian!.defeated !== (m.guardian[0] === '1') || w.questState !== Number(m.quest[0])) wrong.push('guardian or quest');
    if (w.player.x !== f.player.x || w.player.y !== f.player.y) wrong.push('not at the first shrine');
    if (w.tiles.some((t, i) => t !== f.tiles[i])) wrong.push('old terrain on the new map');
    if (wrong.length) mapFails.push(`R-${r.realm + 1} ${r.name}: ${wrong.join('; ')}`);
    destroyRealmSession(s);
    destroyRealmSession(fresh);
  }
  check(mapFails.length === 0, `Saves: ${fx48.realms.length} saves of the old maps keep everything earned on the new ones${mapFails.length ? ' (' + mapFails.join(' | ') + ')' : ''}`);

  // Save backup code: everything saved fits in one code and comes back intact
  const fxProgress = sanitizeProgress(JSON.parse(JSON.stringify(fx.progress)) as Partial<SaveProgress>);
  const fxRealms: Record<number, string> = Object.fromEntries(fx.realms.map((r) => [r.realm, r.save]));
  const code = encodeBackup({ progress: fxProgress, settings: { ...DEFAULT_SETTINGS, outfit: fx.settings.outfit, language: 'es' }, realms: fxRealms });
  const back = decodeBackup(`Here is my save:\n${code.replace(/(.{76})/g, '$1\n')}\n`);
  const backLost: string[] = [];
  if (back) kept(fxProgress, back.progress, 'progress', backLost);
  check(
    !!back && backLost.length === 0 && back.settings.outfit === fx.settings.outfit && back.settings.language === 'es' && fx.realms.every((r) => back.realms[r.realm] === r.save),
    `Save backup: the code brings back the progress, the settings and the ${fx.realms.length} realms (${Math.round(code.length / 1024)} KB, even with line breaks)`
  );
  const broken = code.slice(0, code.length - 40) + code.slice(code.length - 39);
  check(decodeBackup(broken) === null && decodeBackup('hello') === null, 'Save backup: a cut or damaged code is rejected');
  const merged = mergeProgress(DEFAULT_PROGRESS, fxProgress);
  const mergedLost: string[] = [];
  kept(fxProgress, mergeProgress(fxProgress, { ...DEFAULT_PROGRESS, lastRealmIndex: fxProgress.lastRealmIndex }), 'progress', mergedLost);
  kept(fxProgress, merged, 'progress', mergedLost);
  check(
    mergedLost.length === 0 && merged.achievements.length === fxProgress.achievements.length && merged.highScore === fxProgress.highScore,
    'Save backup: restoring joins the progress and never loses medals, records, achievements or Bestiary counts'
  );
}

console.log('\n[Settings]');
{
  // What is saved: nothing the player chose is lost, and nothing broken gets through
  const noPhone = () => {
    throw new Error('asked for the phone language');
  };
  const es = () => langFromLocales([() => ['es-CL', 'en-CL']]);
  const en = () => langFromLocales([() => ['en-US', 'es-ES']]);
  const first = settingsFromText(null, es);
  check(
    first.language === 'es' && settingsFromText(null, en).language === 'en' && JSON.stringify({ ...first, language: 'en' }) === JSON.stringify(DEFAULT_SETTINGS),
    'Settings: the first start is in Spanish on a phone in Spanish and in English otherwise, with everything else by default'
  );
  const fail = () => {
    throw new Error('not here');
  };
  check(
    langFromLocales([fail, () => undefined, () => 'es_MX']) === 'es' &&
      langFromLocales([() => null, () => 'es']) === 'es' &&
      langFromLocales([() => ['fr-FR', 'es-ES'], () => 'es-ES']) === 'en' &&
      langFromLocales([() => 'est-EE']) === 'en' &&
      langFromLocales([fail, () => 7, () => [], () => '']) === 'en' &&
      langFromLocales([]) === 'en',
    'Settings: the phone language takes the first one it can read, and English if none can be read'
  );
  const old = { soundEnabled: false, musicEnabled: true, hapticsEnabled: false, controlScale: 1.15, showCompass: false, outfit: 'jardinero' };
  const oldBack = settingsFromText(JSON.stringify(old), noPhone);
  check(
    Object.entries(old).every(([k, v]) => oldBack[k as keyof GameSettings] === v) &&
      oldBack.language === 'en' &&
      oldBack.soundVolume === 100 &&
      oldBack.musicVolume === 100 &&
      !oldBack.leftHanded &&
      !oldBack.assistMode,
    'Settings: older settings keep every value, stay in English without a language, and the new options start off and at 100 %'
  );
  check(settingsFromText(JSON.stringify({ ...old, language: 'es' }), noPhone).language === 'es', 'Settings: a saved language is kept without asking the phone');
  check(volumeOf(oldBack, 'sound') === 0 && volumeOf(oldBack, 'music') === 100, 'Settings: an old SFX: OFF is silence, an old Music: ON sounds as always');
  const bad = sanitizeSettings({ soundEnabled: 'yes', musicVolume: 'loud', soundVolume: 1e9, controlScale: null, leftHanded: 1, assistMode: 'true', outfit: 5, language: 'fr' });
  check(JSON.stringify(bad) === JSON.stringify(DEFAULT_SETTINGS), 'Settings: values that make no sense become the default ones');
  check(
    sanitizeSettings({ musicVolume: 60, soundVolume: -3 }).musicVolume === 50 && sanitizeSettings({ soundVolume: -3 }).soundVolume === 0 && sanitizeSettings({ controlScale: 9 }).controlScale === 1.3,
    'Settings: a volume between two steps goes to the nearest one, and the size of the controls stays in range'
  );
  check(
    [null, [], 'x', 3].every((v) => JSON.stringify(sanitizeSettings(v)) === JSON.stringify(DEFAULT_SETTINGS)) && JSON.stringify(settingsFromText('{oops', es)) === JSON.stringify(DEFAULT_SETTINGS),
    'Settings: a damaged file gives the default settings'
  );

  // Volume steps: down to OFF and up again, each kind on its own
  let s: GameSettings = { ...DEFAULT_SETTINGS };
  const seen: number[] = [];
  for (const dir of [-1, -1, -1, -1, -1, 1, 1, 1, 1, 1] as const) {
    s = { ...s, ...changeVolume(s, 'music', dir) };
    seen.push(volumeOf(s, 'music'));
    if (seen.length === 5) check(!s.musicEnabled && s.soundEnabled, 'Settings: volume zero is the old OFF, so older versions understand it');
  }
  check(seen.join() === '75,50,25,0,0,25,50,75,100,100' && volumeOf(s, 'sound') === 100, 'Settings: the music goes 100, 75, 50, 25, OFF and back, and the effects do not change');

  // Backup codes, new and old
  const mine: GameSettings = { ...DEFAULT_SETTINGS, language: 'es', soundVolume: 25, musicVolume: 75, musicEnabled: false, leftHanded: true, assistMode: true, controlScale: 1.3 };
  const round = decodeBackup(encodeBackup({ progress: DEFAULT_PROGRESS, settings: mine, realms: {} }));
  check(JSON.stringify(round?.settings) === JSON.stringify(mine), 'Settings: a backup code brings back the volumes, the hand and the assist mode');
  const oldCode = decodeBackup(encodeBackup({ progress: DEFAULT_PROGRESS, settings: old as GameSettings, realms: {} }));
  check(JSON.stringify(oldCode?.settings) === JSON.stringify(oldBack), 'Settings: a backup code from an older version still works');

  // Touch controls: every size, both hands and the notch on either side
  const BTN = ['jump', 'run', 'fire', 'spin', 'build', 'smash'] as const;
  const ARROWS = [['left', -1, 0], ['right', 1, 0], ['up', 0, -1], ['down', 0, 1]] as const;
  const wrong: string[] = [];
  for (const [width, height] of [[568, 320], [667, 375], [844, 390], [932, 430], [1194, 834]])
    for (const [left, right] of [[0, 0], [59, 59], [59, 0], [0, 59]])
      for (const scale of [1, 1.15, 1.3]) {
        const at = (leftHanded: boolean) => controlLayout({ width, height, insets: { left, right, bottom: left || right ? 21 : 0 }, scale, leftHanded });
        const mirror = controlLayout({ width, height, insets: { left: right, right: left, bottom: left || right ? 21 : 0 }, scale, leftHanded: false });
        for (const hand of [false, true]) {
          const l = at(hand);
          const where = `${width}x${height} notch ${left}/${right} x${scale} ${hand ? 'left' : 'right'}-handed`;
          for (const k of [...BTN, 'dpad'] as const) {
            const b = l[k];
            if (b.x - b.r < 8 || b.x + b.r > width - 8 || b.y - b.r < 0 || b.y + b.r > height) wrong.push(`${where}: ${k} off the screen`);
            for (const [name, c] of Object.entries(CORNER_BUTTONS)) {
              const gap = Math.hypot(Math.max(c.left - b.x, 0, b.x - c.left - c.width), Math.max(c.top - b.y, 0, b.y - c.top - c.height)) - b.r;
              if (gap < 4) wrong.push(`${where}: ${k} under ${name}`);
            }
            if (hand && (Math.abs(b.x + mirror[k].x - width) > 0.01 || b.y !== mirror[k].y)) wrong.push(`${where}: ${k} is not mirrored`);
          }
          for (const k of BTN) {
            const got = readTouches(l, [l[k]], NO_BUTTONS, true);
            if (JSON.stringify(got) !== JSON.stringify({ ...NO_BUTTONS, [k]: true })) wrong.push(`${where}: touching ${k}`);
          }
          for (const [k, dx, dy] of ARROWS) {
            const got = readTouches(l, [{ x: l.dpad.x + dx * l.dpad.r * 0.7, y: l.dpad.y + dy * l.dpad.r * 0.7 }, l.jump], NO_BUTTONS);
            if (JSON.stringify(got) !== JSON.stringify({ ...NO_BUTTONS, [k]: true, jump: true })) wrong.push(`${where}: arrow ${k} with A`);
          }
        }
      }
  for (const w of wrong.slice(0, 8)) console.error('    ' + w);
  check(wrong.length === 0, `Controls: with either hand, every size and the notch on either side, all buttons fit, answer and leave PAUSE and MAP free (${wrong.length} problems)`);

  // Assist mode reaches the engine: two falls into the lava of R-8, one right after the other
  const falls = (assist: boolean) => {
    const g = createRealmSession(7, jsEngine);
    const wait = (n: number) => {
      for (let f = 0; f < n; f++) stepRealmSession(g, input(), 640, 360, assist);
    };
    wait(60);
    const hp = g.world.player.hp;
    const half: boolean[] = [];
    for (let i = 0; i < 2; i++) {
      Engine.pe_debug(g.handle, 5, (77 << 16) | 84);
      wait(1);
      half.push(!!g.world.player.halfHeart);
    }
    const out = { lost: hp - g.world.player.hp, half, on: g.world.player.assist };
    stepRealmSession(g, input(), 640, 360, false);
    const off = g.world.player.assist;
    destroyRealmSession(g);
    return { ...out, off };
  };
  const plain = falls(false);
  const eased = falls(true);
  check(plain.lost === 2 && !plain.on && !plain.half.includes(true), `Assist mode off: two falls into lava cost two hearts (${plain.lost})`);
  check(eased.lost === 0 && eased.on === true && eased.half.join() === 'true,true' && eased.off === false, `Assist mode on: they cost half a heart (${eased.lost} whole ones), and it turns off at once`);
  const all: InputState = { left: true, right: true, up: true, down: true, jump: true, run: true, fire: true, spin: true, build: true, smash: true };
  check(packInputBits(input(), true) === 512 && packInputBits(all) === 1535 && packInputBits(all, true) === 2047, 'Assist mode: it travels in its own bit and presses no button');
}

console.log('\n[Block Magnet of R-1 (3.51, 3.52)]');
{
  const g = createRealmSession(0, jsEngine);
  const go = (n: number, p: Partial<InputState> = {}) => {
    for (let f = 0; f < n; f++) stepRealmSession(g, input(p), 640, 360);
  };
  const solidCells = () => g.world.tiles.reduce((n, v) => n + (v !== 0 ? 1 : 0), 0);
  go(30);
  const whole = solidCells();
  const hp = g.world.player.hp;
  go(3, { smash: true });
  go(1);
  const on = g.world.smash !== null;
  const t0 = performance.now();
  go(1800);
  const ms = (performance.now() - t0) / 1800;
  const s = g.world.smash;
  check(on && s !== null && s.count > 1500 && s.radius === 3 + (s.count >= 2000 ? 1 : 0) && g.world.player.hp >= hp, `One tap and it smashes on its own: ${s?.count} blocks in 30 s without a scratch`);
  check(ms < 4, `It is light: ${ms.toFixed(2)} ms per frame`);
  check(whole - solidCells() >= (s?.count ?? 0) - 5, 'The client sees the holes');
  const save = saveRealmSession(g) ?? '';
  check(save.length < 40000, `The save stays small (${save.length} characters)`);
  go(2, { jump: true });
  check(g.world.smash === null, 'A stops it');
  // 3.52: held, every block shakes the phone, and letting go stops it
  const buzz: string[] = [];
  let sounds = 0;
  for (let f = 0; f < 600; f++) {
    for (const ev of stepRealmSession(g, input({ smash: true }), 640, 360)) {
      if (ev.type === 'haptic') buzz.push(ev.kind);
      if (ev.type === 'sfx' && (ev.id === 'gem' || ev.id === 'break_block')) sounds++;
    }
  }
  const held = g.world.smash;
  check(held !== null && held.held && buzz.length > 60 && new Set(buzz).size >= 3, `Held, you feel what breaks: ${buzz.length} vibrations in 10 s (${[...new Set(buzz)].join(', ')})`);
  check(sounds <= 61 && g.world.particles.length <= 150, `It doesn't flood the phone: ${sounds} sounds in 10 s, ${g.world.particles.length} sparks`);
  go(1);
  check(g.world.smash === null, 'Letting go stops it');
  g.rebuild = true;
  go(60);
  check(g.world.smash === null && solidCells() === whole, `The pause menu rebuilds the realm (${solidCells()} of ${whole})`);
  destroyRealmSession(g);
}

console.log('\n[Casitas de la Aldea Raíz (3.32)]');
{
  // You walk into both houses of R-1 with ▲ at their doors, decorate them with
  // X/Y and the pattern book, and the layout survives saving and clearing R-1.
  const s = createRealmSession(0, jsEngine);
  const w = s.world;
  const h = w.home;
  check(!!h && h.rooms.length === 2 && h.doors.length === 2, 'Casitas: R-1 has two houses with a door each');
  check(w.mapRows === 112 && w.rows > w.mapRows && w.exploredRows * 4 === 112, `Casitas: the rooms live under the map (${w.rows} rows, map ${w.mapRows}); explored % is unchanged`);
  const steps = (n: number, p: Partial<InputState> = {}): GameEvent[] => {
    const ev: GameEvent[] = [];
    for (let f = 0; f < n; f++) ev.push(...stepRealmSession(s, input(p), 700, 360));
    return ev;
  };
  const sfx = (ev: GameEvent[], id: string) => ev.some((e) => e.type === 'sfx' && e.id === id);
  if (h) {
    // Walk to the door of your house and press ▲
    const [dx, dy] = h.doors[0];
    Engine.pe_debug(s.handle, 5, (Math.floor(dx / REALM_TILE) << 16) | Math.round(dy / REALM_TILE));
    steps(30);
    check(h.near === 0 && /ENTER YOUR HOUSE/.test(w.hint), `Casitas: at the door the hint says how to go in (${w.hint})`);
    const evIn = [...steps(1, { up: true }), ...steps(60)];
    const g = h.rooms[0];
    check(h.inside === 0 && sfx(evIn, 'gate_open'), 'Casitas: ▲ at the door walks into your house');
    check(
      w.cameraX >= g.x - 100 && w.cameraX <= g.x + 100 && w.cameraY >= g.y - 40 && w.cameraY <= g.y + 40 && w.music === 'roots_night',
      `Casitas: the camera shows the room and a calm tune plays (${w.cameraX.toFixed(0)},${w.cameraY.toFixed(0)} vs ${g.x},${g.y})`
    );
    // Decorate: stand on the first floor spot and press X
    const stand = (x: number) => {
      const c = Math.floor(x / REALM_TILE);
      Engine.pe_debug(s.handle, 5, (c << 16) | Math.round(g.floorY / REALM_TILE));
      steps(4);
    };
    stand(h.rooms[0].floorX[0]);
    const evX = [...steps(1, { fire: true }), ...steps(2)];
    check(h.at === 0 && h.layout[0].floor[0] === 1 && sfx(evX, 'switch_toggle'), `Casitas: X puts a bed on a floor spot (${h.layout[0].floor[0]})`);
    // Away from the spots (between the door and the first spot)
    stand(g.exitX + 2 * REALM_TILE);
    const tilesBefore = w.tiles.slice();
    steps(30, { spin: true });
    steps(10, { down: true, jump: true });
    steps(4, { build: true });
    const room = (i: number) => {
      const r = Math.floor(i / w.cols);
      const c = i % w.cols;
      return r >= g.y / REALM_TILE && r < (g.y + g.h) / REALM_TILE && c >= g.x / REALM_TILE && c < (g.x + g.w) / REALM_TILE;
    };
    let broken = 0;
    for (let i = 0; i < w.tiles.length; i++) if (room(i) && w.tiles[i] !== tilesBefore[i]) broken++;
    check(broken === 0 && h.inside === 0, 'Casitas: tools, slams and blocks change nothing in the room, and holding Y does not leave it');
    // Locked furniture is skipped; things for sale show as previews
    stand(h.rooms[0].floorX[1]);
    const seen: number[] = [];
    for (let k = 0; k < 9; k++) {
      steps(1, { fire: true });
      steps(1);
      seen.push(h.layout[0].floor[1]);
    }
    check(!seen.some((id) => [6, 10, 11, 12].includes(id)) && seen.includes(7), `Casitas: locked furniture is skipped, furniture for sale shows as a preview (${seen.join(',')})`);
    check(/locked, next:/.test(w.hint), `Casitas: the hint explains what is locked (${w.hint})`);
    // The pattern book
    stand(g.bookX);
    steps(1, { fire: true });
    steps(1);
    check(h.at === 7 && h.layout[0].paper === 1, 'Casitas: X at the pattern book changes the wallpaper');
    // Out through the door: the layout is kept in the progress text
    stand(g.exitX);
    const evOut = [...steps(1, { up: true }), ...steps(3)];
    check(h.inside === -1 && sfx(evOut, 'gate_open') && Math.abs(w.player.x + 10 - dx) < 16, 'Casitas: ▲ at the door inside goes back out to the village');
    const text = h.text ?? '';
    check(/^homea=1\./m.test(text) && /homeown=0/.test(text), `Casitas: the client gets the layout to keep (${text.replace(/\n/g, ' ')})`);
    // Saved and loaded with R-1
    const saved = jsEngine.save(s.handle) ?? '';
    const s2 = createRealmSession(0, jsEngine, saved);
    check(s2.loaded && s2.world.home?.layout[0].floor[0] === 1 && s2.world.home?.layout[0].paper === 1, 'Casitas: the layout comes back with the R-1 save');
    destroyRealmSession(s2);
    // R-1 cleared: a fresh R-1 gets the layout from the progress
    const prog = sanitizeProgress({ ...DEFAULT_PROGRESS, home: text });
    const s3 = createRealmSession(0, jsEngine);
    applyHomeData(s3, prog.home, homeProgress(prog.stats, 0));
    stepRealmSession(s3, input(), 700, 360);
    check(s3.world.home?.layout[0].floor[0] === 1 && s3.world.player.x === createRealmSession(0, jsEngine).world.player.x, 'Casitas: after clearing R-1 the furniture comes back from the progress');
    // Progress unlocks: 5 guardians make the Music Box show up
    applyHomeData(s3, undefined, [5, 3, 5, 10]);
    Engine.pe_debug(s3.handle, 19, 0);
    stepRealmSession(s3, input(), 700, 360);
    const g3 = s3.world.home!.rooms[0];
    Engine.pe_debug(s3.handle, 5, (Math.floor(g3.floorX[2] / REALM_TILE) << 16) | Math.round(g3.floorY / REALM_TILE));
    for (let f = 0; f < 4; f++) stepRealmSession(s3, input(), 700, 360);
    const seen3: number[] = [];
    for (let k = 0; k < 13; k++) {
      stepRealmSession(s3, input({ fire: true }), 700, 360);
      stepRealmSession(s3, input(), 700, 360);
      seen3.push(s3.world.home!.layout[0].floor[2]);
    }
    check([6, 10, 11, 12].every((id) => seen3.includes(id)), `Casitas: chests, achievements, fish and guardians unlock more furniture (${seen3.join(',')})`);
    destroyRealmSession(s3);
    // Old saves: the 3.24 R-1 save loads with empty rooms; progress without houses keeps working
    const fx = JSON.parse(readFileSync('scripts/fixtures/saves-3.24.json', 'utf8')) as { realms: Array<{ realm: number; save: string }> };
    const old = fx.realms.find((r) => r.realm === 0);
    if (old) {
      const s4 = createRealmSession(0, jsEngine, old.save);
      const l4 = s4.world.home?.layout ?? [];
      check(s4.loaded && l4.length === 2 && l4.every((l) => l.floor.every((x) => x === 0) && l.wall.every((x) => x === 0)), 'Casitas: an R-1 save from 3.24 loads with empty starter rooms');
      destroyRealmSession(s4);
    }
    const noHome = sanitizeProgress({ ...DEFAULT_PROGRESS });
    check(noHome.home === undefined && sanitizeProgress({ home: 'homea=1.0.0.0.0.0.0.0.0\nevil=1\n' }).home === 'homea=1.0.0.0.0.0.0.0.0\n', 'Casitas: progress keeps only the houses lines, and older progress has none');
    const m = mergeProgress({ ...DEFAULT_PROGRESS, home: 'homea=1.0.0.0.0.0.0.0.0\nhomeown=128\n' }, { ...DEFAULT_PROGRESS, home: 'homea=3.0.0.0.0.0.0.0.0\nhomeown=512\n' });
    check(m.home === 'homea=3.0.0.0.0.0.0.0.0\nhomeown=640\n', `Casitas: restoring a backup keeps the furniture bought on either phone (${(m.home ?? '').replace(/\n/g, ' ')})`);
    const atlas = buildGameAtlas();
    const art = ['hm_bed', 'hm_rug', 'hm_table', 'hm_chair', 'hm_plant', 'hm_bookshelf', 'hm_lamp', 'hm_armchair', 'hm_stove', 'hm_wardrobe', 'hm_fishbowl', 'hm_musicbox', 'hm_painting', 'hm_clock', 'hm_banner', 'hm_trophies', 'hm_beam', 'hm_door', 'hm_book', 'hm_window', 'hw_0', 'hw_5', 'hf_0', 'hf_3'];
    const missingArt = art.filter((n) => !atlas.frames.has(n));
    check(missingArt.length === 0, `Casitas: the furniture, wallpapers and floors are in the atlas${missingArt.length ? ' (missing ' + missingArt.join(', ') + ')' : ''}`);
    check(ACHIEVEMENTS.some((a) => a.id === 'hogar_dulce'), 'Casitas: the "Home Sweet Home" achievement exists');
  }
  destroyRealmSession(s);
}

console.log('\n[Casitas en todos los reinos (3.33)]');
{
  // Every realm has a cottage: you walk in with ▲ at its door, decorate it and
  // walk out; each realm keeps its own layout and the furniture you own is shared.
  const atlas = buildGameAtlas();
  let progressText: string | undefined = 'homea=1.0.0.0.0.0.0.0.0\nhomeown=2\n';
  const failed: string[] = [];
  const keys: string[] = [];
  for (let i = 0; i < REALM_COUNT; i++) {
    const s = createRealmSession(i, jsEngine);
    const w = s.world;
    const h = w.home;
    const why: string[] = [];
    const want = i === 0 ? 2 : 1;
    if (!h || h.rooms.length !== want || h.doors.length !== want) why.push('no house');
    if (w.rows <= w.mapRows) why.push('no rooms under the map');
    if (h && h.rooms.some((g) => g.y < w.mapRows * REALM_TILE)) why.push('a room is inside the map');
    if (h && i > 0) {
      const steps = (n: number, p: Partial<InputState> = {}): GameEvent[] => {
        const ev: GameEvent[] = [];
        for (let f = 0; f < n; f++) ev.push(...stepRealmSession(s, input(p), 700, 360));
        return ev;
      };
      // Walk to the door and press ▲
      const [dx, dy] = h.doors[0];
      Engine.pe_debug(s.handle, 5, (Math.floor(dx / REALM_TILE) << 16) | Math.round(dy / REALM_TILE));
      steps(30);
      if (h.near !== 0 || !/^▲ ENTER THE /.test(w.hint)) why.push(`hint at the door "${w.hint}"`);
      steps(1, { up: true });
      steps(30);
      const g = h.rooms[0];
      if (h.inside !== 0) why.push('▲ did not walk in');
      else {
        if (w.player.y < w.mapRows * REALM_TILE || !/stand on a spot/.test(w.hint)) why.push('not in the room');
        // Decorate: X on the first floor spot
        Engine.pe_debug(s.handle, 5, (Math.floor(g.floorX[0] / REALM_TILE) << 16) | Math.round(g.floorY / REALM_TILE));
        steps(4);
        steps(1, { fire: true });
        steps(2);
        if (h.layout[0].floor[0] !== 1) why.push('X did not place a bed');
        // Out through the door
        Engine.pe_debug(s.handle, 5, (Math.floor(g.exitX / REALM_TILE) << 16) | Math.round(g.floorY / REALM_TILE));
        steps(4);
        steps(1, { up: true });
        steps(3);
        if (h.inside !== -1 || Math.abs(w.player.x + 10 - dx) > 16 || w.player.y > w.mapRows * REALM_TILE) why.push('▲ inside did not walk out');
        const key = `home${i + 1}`;
        keys.push(key);
        if (!new RegExp(`^${key}=1\\.`, 'm').test(h.text ?? '') || /^homea=/m.test(h.text ?? '')) why.push(`text "${(h.text ?? '').replace(/\n/g, ' ')}"`);
        progressText = updateHome(progressText, h.text);
      }
    }
    if (!atlas.frames.has(`d_house_a@${w.realm}`) && i > 0) why.push('no outside art');
    if (!atlas.frames.has(`hm_window@${w.realm}`) && i > 0) why.push('no window art');
    if (why.length) failed.push(`${w.code}: ${why.join(', ')}`);
    destroyRealmSession(s);
  }
  check(failed.length === 0, `Casitas: every realm has its house; you walk in with ▲, decorate it with X and walk out${failed.length ? ' (' + failed.join('; ') + ')' : ''}`);
  const lines = (progressText ?? '').split('\n').filter(Boolean);
  check(
    keys.length === REALM_COUNT - 1 && keys.every((k) => lines.some((l) => l.startsWith(`${k}=1.`))) && lines.some((l) => l.startsWith('homea=1.')) && /^homeown=\d+$/m.test(progressText ?? ''),
    `Casitas: the progress keeps every realm's house at once (${lines.length} lines)`
  );
  // Clearing a realm: a fresh R-7 gets its house back from the progress, and R-1 keeps its own
  const prog = sanitizeProgress({ ...DEFAULT_PROGRESS, home: progressText });
  const s7 = createRealmSession(6, jsEngine);
  applyHomeData(s7, prog.home, homeProgress(prog.stats, 0));
  stepRealmSession(s7, input(), 700, 360);
  const s1 = createRealmSession(0, jsEngine);
  applyHomeData(s1, prog.home, homeProgress(prog.stats, 0));
  stepRealmSession(s1, input(), 700, 360);
  check(s7.world.home?.layout[0].floor[0] === 1 && s1.world.home?.layout[0].floor[0] === 1 && s1.world.home?.layout[1].floor[0] === 0, 'Casitas: after clearing a realm its house comes back from the progress, and R-1 keeps its own');
  // pe_debug 19 goes in and out of any realm's house
  Engine.pe_debug(s7.handle, 19, 0);
  stepRealmSession(s7, input(), 700, 360);
  const inside = s7.world.home?.inside;
  Engine.pe_debug(s7.handle, 19, 1);
  stepRealmSession(s7, input(), 700, 360);
  check(inside === 0 && s7.world.home?.inside === -1, 'Casitas: pe_debug 19 walks into and out of a realm house');
  destroyRealmSession(s7);
  destroyRealmSession(s1);
  // A backup from a phone with R-1's house only joins one with other realms' houses
  const m = mergeProgress({ ...DEFAULT_PROGRESS, home: 'homea=1.0.0.0.0.0.0.0.0\nhome5=2.0.0.0.0.0.0.0.0\nhomeown=2\n' }, { ...DEFAULT_PROGRESS, home: 'homea=3.0.0.0.0.0.0.0.0\nhome9=4.0.0.0.0.0.0.0.0\nhomeown=8\n' });
  check(
    m.home === 'homea=3.0.0.0.0.0.0.0.0\nhome5=2.0.0.0.0.0.0.0.0\nhome9=4.0.0.0.0.0.0.0.0\nhomeown=10\n',
    `Casitas: restoring a backup keeps every realm's house from either phone (${(m.home ?? '').replace(/\n/g, ' ')})`
  );
  check(sanitizeProgress({ home: 'home7=1.0\nhome25b=2.0\nhome999=1\nhomex=1\n' }).home === 'home7=1.0\nhome25b=2.0\n', 'Casitas: progress keeps the lines of every realm house (and future ones), nothing else');
}

// The world map (3.49): every realm is in exactly one world, in the order of
// the journey; one realm is recommended; the first steps are only for somebody
// who never played; the ending shows once when every realm is beaten
console.log('\n[World map, first steps and ending]');
{
  const worldProblems = (worlds: WorldDef[]): string[] => {
    const out: string[] = [];
    for (const m of REALM_METAS) {
      const n = worlds.flatMap((w) => w.realms).filter((r) => r.id === m.id).length;
      if (n !== 1) out.push(`${m.code} is in ${n} worlds`);
    }
    const order = worlds.flatMap(worldRealms);
    if (order.some((v, i) => v < 0 || (i > 0 && v <= order[i - 1]))) out.push('out of order');
    for (const w of worlds) if (w.realms.length === 0) out.push(`${w.id} is empty`);
    return out;
  };
  const problems = worldProblems(WORLDS);
  check(problems.length === 0, `Worlds: every realm is in one world and in order (${WORLDS.map((w) => w.realms.length).join('+')}) ${problems.join(', ')}`);
  const without = WORLDS.map((w, i) => (i === 0 ? { ...w, realms: w.realms.slice(1) } : w));
  const twice = WORLDS.map((w, i) => (i === 1 ? { ...w, realms: [WORLDS[0].realms[4], ...w.realms] } : w));
  check(worldProblems(without).includes('R-1 is in 0 worlds') && worldProblems(twice).includes('R-5 is in 2 worlds'), 'Worlds: a realm in no world, or in two, is caught');
  check(new Set(WORLDS.map((w) => w.id)).size === WORLDS.length && new Set(WORLDS.map((w) => w.name)).size === WORLDS.length, 'Worlds: each has its own id and name');
  for (const w of WORLDS) for (const t of [w.name, w.line]) check(hasTranslation('es', t), `Worlds: "${t}" is translated`);
  const atlas = buildGameAtlas();
  const layers = new Set(buildBackgrounds().map((l) => l.name));
  const lost = WORLDS.flatMap((w) => [...w.decor, ...w.realms.flatMap((r) => [r.top, r.soil])]).filter((n) => !atlas.frames.has(n));
  for (const w of WORLDS) if (!layers.has(w.back)) lost.push(w.back);
  for (let i = 0; i < REALM_COUNT; i++) if (!GUARDIANS.some((g) => g.realm === i && atlas.frames.has(g.sprite))) lost.push(`guardian of ${REALM_METAS[i].code}`);
  check(lost.length === 0, `Worlds: every sprite of the map exists ${lost.join(',')}`);
  check(REALM_METAS.every((_, i) => worldRealms(WORLDS[worldOf(i)]).includes(i)), 'Worlds: worldOf finds the world of each realm');

  // Progress with some realms beaten, and the saved games of others
  const prog = (beaten: number[], patch: Partial<SaveProgress> = {}): SaveProgress =>
    sanitizeProgress({ realms: Object.fromEntries(beaten.map((i) => [i, { cleared: true, medal: 1 + (i % 3) } as RealmRecord])), ...patch });
  const saved = (...idx: number[]): boolean[] => Array.from({ length: REALM_COUNT }, (_, i) => idx.includes(i));
  const all = REALM_METAS.map((_, i) => i);
  check(recommendedRealm(prog([]), saved()) === 0, 'Recommended realm: a new player starts at R-1');
  check(recommendedRealm(prog([0], { lastRealmIndex: 4 }), saved(2, 4)) === 4, 'Recommended realm: the last one played, if it has a saved game');
  check(recommendedRealm(prog([0, 1], { lastRealmIndex: 1 }), saved(7)) === 2, 'Recommended realm: otherwise the first one not beaten');
  check(recommendedRealm(prog([0, 1, 2], { lastRealmIndex: 9 }), saved(0, 1, 2)) === 3, 'Recommended realm: a beaten realm with a saved game still counts as beaten');
  check(recommendedRealm(prog([0, 1], { lastRealmIndex: 1 }), saved(0, 1)) === 1 && nextOnJourney(prog([0, 1], { lastRealmIndex: 1 }), saved(0, 1)) === 2, 'Recommended realm: a beaten one can be continued, with the next one beside it');
  check(nextOnJourney(prog([0], { lastRealmIndex: 4 }), saved(4)) === -1, 'Recommended realm: no second button while it is not beaten');
  check(nextOnJourney(prog([0, 5, REALM_COUNT - 1], { lastRealmIndex: REALM_COUNT - 1 }), saved(REALM_COUNT - 1)) === 1, 'Recommended realm: after the last realm, the next one is the first left behind');
  check(recommendedRealm(prog(all, { lastRealmIndex: 12 }), saved()) === 12 && nextOnJourney(prog(all, { lastRealmIndex: 12 }), saved()) === -1, 'Recommended realm: with all beaten, the last one played');
  check(
    [0, 1, 2, 3].map((i) => realmAction(prog([0, 1]), saved(1, 2), i)).join() === '👑 BEATEN,👑 CONTINUE,▶ CONTINUE,▶ PLAY',
    'Realm button: a beaten realm with a saved game shows both things'
  );
  const wp = worldProgress(WORLDS[0], prog([0, 1, 2, 3]));
  check(wp.beaten === 4 && wp.total === 5 && wp.bronze === 2 && wp.silver === 1 && wp.gold === 1, 'Worlds: realms beaten and medals are counted');

  check(firstStepsDue(prog([]), saved()), 'First steps: shown to somebody who never played');
  check(
    ![prog([3]), prog([], { totalOrbs: 5 }), prog([], { achievements: ['primer_cofre'] }), prog([], { bestiary: { mole: { kills: 1, golden: 0 } } })].some((p) => firstStepsDue(p, saved())) &&
      !firstStepsDue(prog([]), saved(6)),
    'First steps: never shown to somebody with progress or a saved game'
  );
  check(firstStepsDue(prog([], { seen: { firstSteps: 3 }, totalOrbs: 9 }), saved(0)) && !firstStepsDue(prog([], { seen: { firstSteps: 'done' } }), saved()), 'First steps: they go on where they were left, and never come back once done or skipped');
  const fx = JSON.parse(readFileSync('scripts/fixtures/saves-3.24.json', 'utf8')) as { progress: Partial<SaveProgress> };
  const old = sanitizeProgress(fx.progress);
  check(old.seen === undefined && !firstStepsDue(old, saved()), 'First steps: a player from 3.24 loads and is not coached');

  check(!endingDue(prog(all.slice(1))) && endingDue(prog(all)), 'Ending: due when the last realm is beaten, not before');
  check(!endingDue(prog(all, { seen: { ending: true } })) && journeyComplete(prog(all, { seen: { ending: true } })), 'Ending: shown by itself once, and still available');
  check(!endingDue(old), 'Ending: a player from 3.24 with realms left does not get it');
  const totals = journeyTotals(prog(all, { totalOrbs: 77 }));
  check(totals.beaten === REALM_COUNT && totals.gold + totals.silver + totals.bronze === REALM_COUNT && totals.orbs === 77, 'Ending: the totals add up');

  const seen = sanitizeProgress({ seen: { ending: true, firstSteps: 2, junk: 1 } as SaveProgress['seen'] }).seen;
  check(JSON.stringify(seen) === '{"ending":true,"firstSteps":2}' && sanitizeProgress({ seen: 'x' as unknown as SaveProgress['seen'] }).seen === undefined, 'Progress: what was already shown is kept, and anything odd is dropped');
  const merged = mergeProgress(prog([], { seen: { firstSteps: 0 } }), prog([2], { seen: { ending: true } }));
  check(merged.seen?.ending === true && merged.seen.firstSteps === 'done', 'Progress: restoring the backup of a player who is past them ends the first steps');

  // The coaching in the real R-1: each step waits for the player to do it
  const s = createRealmSession(0, jsEngine);
  const w = s.world;
  const coach = new FirstSteps();
  const play = (frames: number, at: (f: number) => Partial<InputState>): void => {
    for (let f = 0; f < frames; f++) {
      const i = input(at(f));
      stepRealmSession(s, i, 700, 360);
      coach.update(i, w);
    }
  };
  const on = (): string => coach.current?.id ?? '-';
  play(100, () => ({}));
  check(on() === '-', 'First steps: they wait for the name of the realm to go');
  play(400, () => ({}));
  check(on() === 'move', 'First steps: standing still changes nothing');
  play(150, (f) => ({ right: f < 60 }));
  check(on() === 'jump', 'First steps: walking completes the first one');
  play(200, (f) => ({ right: f < 60 }));
  check(on() === 'jump', 'First steps: walking does not count as jumping');
  const did: string[] = [];
  const doing: Array<(f: number) => Partial<InputState>> = [
    (f) => ({ jump: f < 12 }),
    (f) => ({ run: f < 3 }),
    (f) => ({ jump: f < 12, down: f > 18 && f < 26 }),
    (f) => ({ fire: f < 3 }),
  ];
  for (const d of doing) {
    play(160, d);
    did.push(on());
  }
  check(did.join() === 'dash,slam,tool,shrine', `First steps: jump, dash, slam and drill (${did.join()})`);
  play(200, (f) => ({ right: f < 100 }));
  check(on() === 'shrine' && w.shrines.filter((x) => x.active).length === 1, 'First steps: the shrine of the village does not count');
  Engine.pe_debug(s.handle, 5, (Math.floor(w.shrines[1].x / REALM_TILE) << 16) | Math.floor(w.shrines[1].y / REALM_TILE));
  play(200, () => ({}));
  check(on() === 'map', `First steps: reaching another shrine leads to the map (${on()})`);
  coach.noteMapOpened();
  play(200, () => ({}));
  check(coach.done && coach.current === null, 'First steps: opening the map ends them');
  destroyRealmSession(s);
}

console.log('\n[Arranque]');
{
  const view = readFileSync('src/GameView.tsx', 'utf8');
  check(!/use(Ref|SharedValue)\s*(<[^>]*>)?\(\s*(new\s|create|build|render)/.test(view), 'GameView: no crea mundos ni objetos caros en cada render');
  const audio = readFileSync('src/audio/soundManager.ts', 'utf8');
  const init = audio.slice(audio.indexOf('async init('), audio.indexOf('private attachBgm('));
  check(init.length > 0 && !init.includes('createAudioPlayer'), 'Audio: al abrir el juego no se crean de golpe los reproductores de sonido');
  check(audio.includes('warmSfx') && audio.includes('private bgmPlayer('), 'Audio: los efectos se preparan de a poco y la música al tocarla');
}

// 3.8: Super Taladro (B + ▲ hacia arriba, el dash a los lados)
for (let i = 0; i < REALM_COUNT; i++) {
  const s = createRealmSession(i, jsEngine);
  const w = s.world;
  for (let f = 0; f < 60; f++) stepRealmSession(s, input(), 700, 360);
  const y0 = w.player.y;
  const evs = stepRealmSession(s, input({ up: true, run: true }), 700, 360);
  const started = w.player.drillUp > 0 && evs.some((e) => e.type === 'sfx' && e.id === 'drill');
  let top = w.player.y;
  for (let f = 0; f < 14; f++) {
    evs.push(...stepRealmSession(s, input(), 700, 360));
    top = Math.min(top, w.player.y);
  }
  const bonk = evs.some((e) => e.type === 'sfx' && e.id === 'slam');
  check(
    started && (y0 - top > 3 * REALM_TILE || bonk),
    `${w.code}: B + ▲ lanza el Super Taladro (sube ${((y0 - top) / REALM_TILE).toFixed(1)} casillas${bonk ? ', choca con roca' : ''})`
  );
  if (i === 0) {
    // Busca una cueva con techo de tierra y perfora hacia arriba
    const at = (c: number, r: number) => w.tiles[r * w.cols + c];
    const soft = new Set<number>([T.DIRT, T.GRASS, T.ROOT, T.SAND]);
    const floor = new Set<number>([T.DIRT, T.GRASS, T.STONE, T.BEDROCK, T.ROOT, T.SAND]);
    let spot: [number, number] | null = null;
    for (let r = 12; r < w.rows - 2 && !spot; r++) {
      for (let c = 40; c < w.cols - 40; c++) {
        if (at(c, r) === T.AIR && floor.has(at(c, r + 1)) && at(c + 1, r) === T.AIR && soft.has(at(c, r - 1)) && soft.has(at(c, r - 2))) {
          spot = [c, r];
          break;
        }
      }
    }
    check(!!spot, `R-1: cueva con techo de tierra para probar el taladro (${spot ? spot.join(',') : '-'})`);
    if (spot) {
      const [c, r] = spot;
      Engine.pe_debug(s.handle, 5, (c << 16) | (r + 1));
      for (let f = 0; f < 50; f++) stepRealmSession(s, input(), 700, 360);
      const breaks = w.drillBreaks;
      stepRealmSession(s, input({ up: true, run: true }), 700, 360);
      for (let f = 0; f < 14; f++) stepRealmSession(s, input(), 700, 360);
      check(
        at(c, r - 1) === T.AIR && at(c, r - 2) === T.AIR && w.drillBreaks >= breaks + 2,
        `R-1: el Super Taladro perfora el techo de tierra (${w.drillBreaks - breaks} bloques)`
      );
    }
    // 3.8.1: con el Taladro de Diamante también atraviesa la piedra
    let stoneSpot: [number, number] | null = null;
    for (let r = 12; r < w.rows - 2 && !stoneSpot; r++) {
      for (let c = 40; c < w.cols - 40; c++) {
        if (at(c, r) === T.AIR && at(c, r + 1) !== T.AIR && at(c + 1, r) === T.AIR && at(c, r - 1) === T.STONE && at(c, r - 2) === T.STONE) {
          stoneSpot = [c, r];
          break;
        }
      }
    }
    if (stoneSpot) {
      const [c, r] = stoneSpot;
      Engine.pe_debug(s.handle, 5, (c << 16) | (r + 1));
      for (let f = 0; f < 50; f++) stepRealmSession(s, input(), 700, 360);
      stepRealmSession(s, input({ up: true, run: true }), 700, 360);
      for (let f = 0; f < 16; f++) stepRealmSession(s, input(), 700, 360);
      const noDiamond = at(c, r - 1) === T.STONE;
      for (let f = 0; f < 120; f++) stepRealmSession(s, input(), 700, 360);
      Engine.pe_debug(s.handle, 7, 1);
      Engine.pe_debug(s.handle, 5, (c << 16) | (r + 1));
      for (let f = 0; f < 50; f++) stepRealmSession(s, input(), 700, 360);
      stepRealmSession(s, input({ up: true, run: true }), 700, 360);
      for (let f = 0; f < 16; f++) stepRealmSession(s, input(), 700, 360);
      check(
        noDiamond && at(c, r - 1) === T.AIR && at(c, r - 2) === T.AIR,
        `R-1: la piedra resiste sin diamante y el Super Taladro la atraviesa con el Taladro de Diamante (${c},${r})`
      );
    } else check(false, 'R-1: techo de piedra para probar el Taladro de Diamante');
  }
  destroyRealmSession(s);
}

// 3.9: Enredadera Relámpago (R-1): Y hace brotar 3 enredaderas por una semilla
{
  const s = createRealmSession(0, jsEngine);
  const w = s.world;
  for (let f = 0; f < 30; f++) stepRealmSession(s, input(), 700, 360);
  const pk = w.pickups.find((p) => p.kind === 'up_vine_burst');
  check(
    !!pk && Math.floor(pk.x / REALM_TILE) === 129 && Math.floor(pk.y / REALM_TILE) === 11,
    'R-1: la Enredadera Relámpago está en el corazón de la copa del Árbol Gigante (129,11)'
  );
  const at = (c: number, r: number) => w.tiles[r * w.cols + c];
  const floor = new Set<number>([T.DIRT, T.GRASS, T.STONE, T.BEDROCK, T.ROOT, T.SAND]);
  const vines = (c: number, r: number) => {
    let n = 0;
    for (let k = 0; k < 12; k++) if (at(c, r - k) === T.VINE) n++;
    return n;
  };
  // Lugares abiertos: suelo firme y 9 casillas de aire en 5 columnas seguidas
  const spots: Array<[number, number]> = [];
  for (let c = 20; c < w.cols - 20 && spots.length < 2; c++) {
    for (let r = 12; r < 60; r++) {
      let ok = true;
      for (let x = c - 2; x <= c + 2 && ok; x++) {
        if (!floor.has(at(x, r + 1))) ok = false;
        for (let k = 0; k < 9 && ok; k++) if (at(x, r - k) !== T.AIR) ok = false;
      }
      if (ok && (spots.length === 0 || c - spots[0][0] > 12)) {
        spots.push([c, r]);
        break;
      }
    }
  }
  check(spots.length === 2, `R-1: dos claros para probar las enredaderas (${spots.map((p) => p.join(',')).join(' / ')})`);
  const plant = ([c, r]: [number, number]) => {
    Engine.pe_debug(s.handle, 5, (c << 16) | (r + 1));
    for (let f = 0; f < 40; f++) stepRealmSession(s, input(), 700, 360);
    const seeds = w.player.seeds;
    stepRealmSession(s, input({ spin: true }), 700, 360);
    for (let f = 0; f < 3; f++) stepRealmSession(s, input(), 700, 360);
    return { used: seeds - w.player.seeds, left: vines(c - 2, r), mid: vines(c, r), right: vines(c + 2, r) };
  };
  if (spots.length === 2) {
    const a = plant(spots[0]);
    check(a.used === 1 && a.mid >= 6 && a.left === 0 && a.right === 0, `R-1: sin la mejora, Y planta una sola enredadera (${a.mid} casillas)`);
    Engine.pe_debug(s.handle, 8, 1);
    const b = plant(spots[1]);
    check(
      b.used === 1 && b.mid >= 6 && b.left >= 6 && b.right >= 6,
      `R-1: con la Enredadera Relámpago, Y hace brotar 3 enredaderas por una semilla (${b.left}/${b.mid}/${b.right} casillas)`
    );
  }
  destroyRealmSession(s);
}

// 3.11: vetas en los 8 reinos, la Minera, la Cueva de Vetas y el Turbotaladro
for (let i = 0; i < REALM_COUNT; i++) {
  const s = createRealmSession(i, jsEngine);
  const w = s.world;
  const at = (c: number, r: number) => w.tiles[r * w.cols + c];
  const veins = w.tiles.filter((t) => t === T.VEIN).length;
  const gems = w.tiles.filter((t) => t === T.GEM_VEIN).length;
  const miner = w.npcs.find((n) => n.kind === 'miner');
  const turbo = w.pickups.find((p) => p.kind === 'up_turbo_drill');
  check(veins >= 8 && gems >= 6, `${w.code}: vetas (${veins}) y vetas de gemas (${gems})`);
  check(
    !!miner && miner.shop.map((it) => it.kind).join(',') === 'vein_sense,wide_drill',
    `${w.code}: ${miner?.name ?? 'la Minera'} vende el Detector de Vetas y la Broca Ancha`
  );
  check(!!turbo, `${w.code}: el Turbotaladro espera en la Cueva de Vetas`);
  if (!turbo) {
    destroyRealmSession(s);
    continue;
  }
  for (let f = 0; f < 5; f++) stepRealmSession(s, input(), 700, 360);
  // El tapón de la cueva: la columna central sobre el Turbotaladro
  const c = Math.floor(turbo.x / REALM_TILE) + 2;
  const floor = Math.floor(turbo.y / REALM_TILE) + 1;
  let top = floor - 1;
  while (top > 0 && at(c, top) !== T.VEIN) top--;
  while (at(c, top - 1) === T.VEIN) top--;
  check(at(c - 1, top) === T.VEIN && at(c + 1, top) === T.VEIN, `${w.code}: tapón de vetas de 3 de ancho (${c},${top})`);
  // Pisotón sobre el tapón: rompe las vetas y cae a la cueva secreta
  const secrets = w.secretsFound;
  const broken = w.veinsBroken;
  Engine.pe_debug(s.handle, 5, (c << 16) | (top - 2));
  stepRealmSession(s, input(), 700, 360);
  stepRealmSession(s, input({ down: true }), 700, 360);
  for (let f = 0; f < 60 && !w.player.onGround; f++) stepRealmSession(s, input(), 700, 360);
  check(
    at(c, top) !== T.VEIN && at(c, top + 1) !== T.VEIN && w.veinsBroken >= broken + 6 && w.secretsFound === secrets + 1,
    `${w.code}: el pisotón abre la Cueva de Vetas (${w.veinsBroken - broken} vetas, secreto)`
  );
  // El dash contra la pared de gemas suelta orbes (junto al cofre: en R-2 el
  // pisotón pintó de azul el centro y ahí rebotas)
  Engine.pe_debug(s.handle, 5, ((c + 2) << 16) | floor);
  for (let f = 0; f < 20; f++) stepRealmSession(s, input(), 700, 360);
  const orbs = w.orbs;
  const gemsBefore = w.gemsBroken;
  stepRealmSession(s, input({ right: true }), 700, 360);
  stepRealmSession(s, input({ right: true, run: true }), 700, 360);
  for (let f = 0; f < 10; f++) stepRealmSession(s, input({ right: true }), 700, 360);
  check(w.gemsBroken > gemsBefore && w.orbs > orbs, `${w.code}: el dash rompe las vetas de gemas (+${w.orbs - orbs} orbes)`);
  // El Turbotaladro
  Engine.pe_debug(s.handle, 5, ((c - 2) << 16) | floor);
  for (let f = 0; f < 4; f++) stepRealmSession(s, input(), 700, 360);
  check(w.upgrades.turboDrill, `${w.code}: recoge el Turbotaladro`);
  destroyRealmSession(s);
}

// 3.11: el Turbotaladro da un segundo Super Taladro en el mismo salto
{
  const tryTwice = (turbo: boolean) => {
    const s = createRealmSession(3, jsEngine);
    const w = s.world;
    for (let f = 0; f < 60; f++) stepRealmSession(s, input(), 700, 360);
    Engine.pe_debug(s.handle, 9, turbo ? 4 : 0);
    stepRealmSession(s, input({ up: true, run: true }), 700, 360);
    const first = w.player.drillUp > 0;
    for (let f = 0; f < 17; f++) stepRealmSession(s, input(), 700, 360);
    const airborne = !w.player.onGround;
    const evs = stepRealmSession(s, input({ up: true, run: true }), 700, 360);
    const second = w.player.drillUp > 0 && evs.some((e) => e.type === 'sfx' && e.id === 'drill');
    destroyRealmSession(s);
    return { first, airborne, second };
  };
  const a = tryTwice(false);
  const b = tryTwice(true);
  check(a.first && a.airborne && !a.second, 'R-4: sin el Turbotaladro, un solo Super Taladro por salto');
  check(b.first && b.airborne && b.second, 'R-4: con el Turbotaladro, un segundo Super Taladro en el aire');
}

// Guardado y carga de partida
{
  const s = createRealmSession(0, jsEngine);
  for (let f = 0; f < 120; f++) stepRealmSession(s, input({ right: true }), 700, 360);
  const x = s.world.player.x;
  const data = jsEngine.save(s.handle);
  check(typeof data === 'string' && data.length > 100, 'R-1: guardar partida');
  destroyRealmSession(s);
  const s2 = createRealmSession(0, jsEngine, data);
  check(s2.loaded && Math.abs(s2.world.player.x - x) < 40, 'R-1: continuar partida en el mismo lugar');
  check(s2.world.explored.some((v) => v > 0), 'R-1: el mapa explorado se recupera');
  const s3 = createRealmSession(1, jsEngine, data);
  check(!s3.loaded, 'un guardado de otro reino no se aplica');
  destroyRealmSession(s2);
  destroyRealmSession(s3);
}

// Logros: abrir el primer cofre desbloquea "¡Un tesoro!"
{
  const s = createRealmSession(0, jsEngine);
  const tracker = new AchievementTracker();
  tracker.begin(s.world);
  let prog = {
    highScore: 0,
    totalOrbs: 0,
    lastRealmIndex: 0,
    realms: {},
    achievements: [] as string[],
    stats: { chests: 0, blocks: 0, buys: 0, quests: 0, bosses: 0, rings: 0, fish: 0, goldenFish: 0, stars: 0, hooks: 0, freezes: 0, echoOpens: 0, pianoNotes: 0, frozen: 0, starKills: 0, goldenKills: 0, brawls: 0, drills: 0, veins: 0, gems: 0, warps: 0, reflects: 0 },
  };
  const ch = s.world.chests[0];
  Engine.pe_debug(s.handle, 5, (Math.floor(ch.x / REALM_TILE) << 16) | Math.floor(ch.y / REALM_TILE));
  for (let f = 0; f < 5; f++) stepRealmSession(s, input(), 700, 360);
  const r = tracker.update(s.world, prog);
  prog = r.progress;
  check(r.unlocked.some((a) => a.id === 'primer_cofre') && prog.stats.chests === 1, 'logro "¡Un tesoro!" al abrir el primer cofre');
  const again = tracker.update(s.world, prog);
  check(again.unlocked.length === 0 && again.progress.stats.chests === 1, 'los logros no se repiten ni cuentan doble');
  destroyRealmSession(s);
}

// Language selector: every text the player can see has its Spanish entry
{
  const missing: string[] = [];
  const need = (text: string, where: string): void => {
    if (text.trim() && !hasTranslation('es', text)) missing.push(`${where}: ${JSON.stringify(text)}`);
  };
  const filesIn = (dir: string, ext: RegExp): string[] =>
    readdirSync(dir).flatMap((n) => {
      const p = join(dir, n);
      return statSync(p).isDirectory() ? filesIn(p, ext) : ext.test(n) ? [p] : [];
    });
  const unescape = (lit: string): string =>
    lit.replace(/\\u\{([0-9a-fA-F]+)\}|\\(.)/g, (_, hex: string | undefined, c: string | undefined) =>
      hex ? String.fromCodePoint(parseInt(hex, 16)) : c === 'n' ? '\n' : (c ?? ''),
    );
  const codeLines = (src: string): string[] =>
    src
      .split('\n')
      .filter((l) => !/^\s*(\/\/|\*|\/\*)/.test(l))
      .map((l) => l.split(' // ')[0]);

  // 1. Client data tables
  for (const m of REALM_METAS) for (const t of [m.name, m.tagline, m.guardianName, m.toolX, m.toolY]) need(t, `realm ${m.code}`);
  for (const a of ACHIEVEMENTS) for (const t of [a.title, a.desc]) need(t, `achievement ${a.id}`);
  for (const b of [...BEASTS, ...GUARDIANS]) for (const t of [b.name, b.tip]) need(t, 'bestiary');
  for (const o of OUTFITS) for (const t of [o.name, o.how]) need(t, `outfit ${o.id}`);
  for (const t of MEDAL_NAME) need(t, 'medal');
  for (const t of MUSIC_TRACKS) for (const x of [t.name, t.desc]) need(x, `song ${t.id}`);

  // 2. Client texts in the code: tr/trf/tl calls and the HUD labels the renderer draws
  const CLIENT_SKIP = new Set(['RUST JS', 'ES', 'EN', 'OPENREALMS-SAVE-1:']);
  const NOT_TEXT = /(^|\/)(i18n|engine|sprites)\/|(songs|chiptune|wavSynth)\.ts$/;
  const LIT = /'((?:[^'\\\n]|\\.)*)'|"((?:[^"\\\n]|\\.)*)"/g;
  for (const file of filesIn('src', /\.tsx?$/)) {
    if (NOT_TEXT.test(file.replace(/\\/g, '/'))) continue;
    const src = readFileSync(file, 'utf8');
    for (const m of src.matchAll(/\b(?:tr|trf|tl)\(\s*(?:'((?:[^'\\]|\\.)*)'|"((?:[^"\\]|\\.)*)")/g)) need(unescape(m[1] ?? m[2]), file);
    for (const line of codeLines(src)) {
      if (/^\s*import /.test(line)) continue;
      for (const m of line.matchAll(LIT)) {
        const t = unescape(m[1] ?? m[2]);
        if (CLIENT_SKIP.has(t) || t.includes('#') || t.startsWith('rgba')) continue;
        const caps = /[A-Z]{2}/.test(t) && /^[A-Z][A-Z0-9 '!?:.&/•▲▼◀▶-]+$/.test(t);
        const sentence = t.includes(' ') && /[A-Za-z]{2}/.test(t) && /[a-z]/.test(t);
        if (caps || sentence) need(t, file);
      }
    }
  }

  // 3. Engine texts (outside the tests). `format!` texts must match a template in `index.ts`.
  const engineText = (t: string): boolean => {
    if (!/[A-Za-z]/.test(t) || /^[a-z0-9_]+$/.test(t)) return false;
    if (t.includes(' ')) return true;
    return /^[A-Z][A-Z0-9'!?.-]{1,}$/.test(t);
  };
  for (const file of filesIn('rust/reinos-engine/src', /\.rs$/)) {
    if (/(tests|reach|json)\.rs$/.test(file)) continue;
    let src = readFileSync(file, 'utf8');
    const cut = src.indexOf('#[cfg(test)]');
    if (cut >= 0) src = src.slice(0, cut);
    for (const line of codeLines(src)) {
      for (const m of line.matchAll(/"((?:[^"\\]|\\.)*)"/g)) {
        const raw = m[1];
        if (raw.startsWith('reinos-abiertos-rust') || !engineText(raw)) continue;
        const sample = unescape(raw).replace(/\{[a-z_]*(:[^}]*)?\}/g, '7');
        if (sample === '+7 x7') continue;
        need(sample, file);
      }
    }
  }

  // 4. What the engine really shows in each realm: names, dialogues, shop, hints and quests
  for (let i = 0; i < REALM_COUNT; i++) {
    const s = createRealmSession(i, jsEngine);
    const w = s.world;
    const where = `${w.code} in play`;
    for (const t of [w.name, w.guardianName, w.hint, w.guardian?.name ?? '']) need(t, where);
    for (const sh of w.shrines) need(sh.name, where);
    for (const f of w.fragments) need(f.hint, where);
    for (const n of w.npcs) {
      need(n.name, where);
      for (const l of n.lines) need(l, where);
      for (const it of n.shop) need(it.label, where);
    }
    for (const t of w.trials) need(t.name, where);
    if (w.brawl) need(w.brawl.name, where);
    if (w.quest) for (const t of [w.quest.item, w.quest.offer, w.quest.waiting, w.quest.thanks]) need(t, where);
    destroyRealmSession(s);
  }

  for (const m of missing.slice(0, Number(process.env.MISSING_MAX ?? 25))) console.error('    missing Spanish → ' + m);
  check(missing.length === 0, `every text has its Spanish entry in src/i18n/es.ts (${missing.length} missing)`);

  // The switch works and English stays the default
  check(DEFAULT_SETTINGS.language === 'en' && getLang() === 'en', 'English is the default language');
  check(tr('SETTINGS') === 'SETTINGS', 'in English the texts are shown as they are');
  setLang('es');
  check(tr('SETTINGS') === 'AJUSTES' && tr('DEEP ROOTS') !== 'DEEP ROOTS', 'in Spanish the dictionary is used');
  check(tr('Shrine VILLAGE activated • open the MAP to travel').startsWith('Santuario '), 'engine texts with names are translated with templates');
  check(trf('WAVE {0}!', 2) === '¡OLEADA 2!', 'texts with gaps keep their numbers');
  check(tr(tr('SETTINGS')) === 'AJUSTES', 'translating twice changes nothing');
  check(tr('A text that is not in the dictionary') === 'A text that is not in the dictionary', 'an unknown text falls back to English');
  setLang('en');
}

// Rendimiento del motor compilado a JS
{
  const s = createRealmSession(0, jsEngine);
  const t0 = performance.now();
  for (let f = 0; f < 600; f++) {
    stepRealmSession(s, input({ right: f % 200 < 100, left: f % 200 >= 100, jump: f % 40 < 10, run: true }), 700, 360);
  }
  const ms = (performance.now() - t0) / 600;
  check(ms < 2, `paso de simulación + JSON rápido (${ms.toFixed(3)} ms/frame)`);
  destroyRealmSession(s);
}

if (failures > 0) {
  console.error(`\n✗ Fallaron ${failures} comprobaciones.`);
  process.exit(1);
}
console.log('\n✔ REINOS ABIERTOS 3.52: TODAS LAS PRUEBAS PASARON 🦀🌍');
