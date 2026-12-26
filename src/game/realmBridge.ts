// ============================================================================
// Puente TS <-> motor Rust. Crea una sesión, aplica los deltas JSON de cada
// frame sobre una RealmView y dispara partículas/textos del lado cliente.
// ============================================================================

import type { EngineBackend } from '../engine/jsEngine';
import { spawnFx, spawnText, stepFx } from './fx';
import {
  EXPLORE_CELL,
  REALM_METAS,
  type BgmTrackId,
  type DecorKind,
  type EnemyKind,
  type GameEvent,
  type FerryView,
  type GuardianView,
  type HomeLayout,
  type HomeRoomGeo,
  type HomeView,
  type InputState,
  type MirrorPortalView,
  type FarolView,
  type AstroStarView,
  type LullabyView,
  type SleeperView,
  type FwShotView,
  type PompaView,
  type NpcKind,
  type PaintColor,
  type PickupKind,
  type PlayerView,
  type QuestView,
  type ProjectileKind,
  type RealmId,
  type RealmView,
  type RodView,
  type UpgradesView,
} from './types';

export interface RealmSession {
  world: RealmView;
  handle: number;
  engine: EngineBackend;
  alive: boolean;
  /** true si se continuó una partida guardada */
  loaded: boolean;
  /** 3.52: the next step puts back every block of R-1 */
  rebuild?: boolean;
}

interface Snapshot {
  realm: RealmId;
  levelIndex: number;
  cols: number;
  rows: number;
  /** 3.32: rows of the realm you play in (missing before 3.32) */
  mapRows?: number;
  /** 3.32: [x, y, w, h, floorY, exitX, bookX, 4 floor x, 3 wall x, wall y] per room (3.33: in every realm) */
  homeRooms?: number[][];
  homeDoors?: Array<[number, number]>;
  dayLength: number;
  hasDayNight: boolean;
  waterRow: number;
  portalX: number;
  portalY: number;
  fragmentsNeeded: number;
  relicsTotal: number;
  /** 3.16: gong de la revancha */
  gongX?: number;
  gongY?: number;
  guardianName: string;
  quest: QuestView | null;
  tiles: string;
  paint: string;
  surface: number[];
  shrines: Array<{ id: number; x: number; y: number; active: boolean; name: string }>;
  fragments: Array<{ id: number; x: number; y: number; hint: string }>;
  beacons: Array<{ id: number; x: number; y: number; color: PaintColor }>;
  zones: Array<{ x: number; y: number; w: number; h: number; kind: 'updraft' | 'bubbles' | 'storm' }>;
  rods?: Array<[number, number, number]>;
  fishingSpots?: Array<[number, number, number, number]>;
  sunflowers: Array<[number, number]>;
  pickups: Array<[number, PickupKind, number, number, number, number?]>;
  explored?: string;
  chests: Array<[number, number, number, number]>;
  npcs: Array<{
    kind: NpcKind;
    name: string;
    x: number;
    y: number;
    lines: string[];
    shop: Array<{ kind: string; label: string; price: number }>;
  }>;
  trials: Array<{ name: string; x: number; y: number; time: number; rings: Array<[number, number]> }>;
  brawls?: Array<{ name: string; x: number; y: number }>;
  secrets: Array<[number, number, number, number]>;
  decor: Array<[DecorKind, number, number]>;
}

interface StepDelta {
  frame: number;
  clock: number;
  isNight: boolean;
  cameraX: number;
  cameraY: number;
  shake: number;
  orbs: number;
  score: number;
  relics: number;
  secretsFound: number;
  chestsOpened: number;
  portalOpen: boolean;
  /** 3.49: ▲ would take you through the portal */
  portalNear?: boolean;
  respawnShrine: number;
  cleared: boolean;
  clearTimer: number;
  requestNext: boolean;
  returnHold: number;
  hintTimer: number;
  hint?: string;
  /** 3.32: [inside, spot, door, 9 per room, previews per room] */
  home?: number[];
  homeText?: string;
  music: BgmTrackId;
  combo: number;
  talk: number;
  questState: number;
  built: number;
  fishCaught?: number;
  goldenFish?: number;
  starsCaught?: number;
  hooksUsed?: number;
  timeFreeze?: number;
  freezeCool?: number;
  echoCool?: number;
  echo?: [number, number, number] | null;
  rewindTo?: [number, number] | null;
  platesDown?: number[];
  freezesUsed?: number;
  echoesUsed?: number;
  echoOpens?: number;
  beatPhase?: number;
  beatTimer?: number;
  metroCool?: number;
  bells?: number[];
  bellsRung?: number;
  bellsTotal?: number;
  pianoNotes?: number;
  metroUsed?: number;
  frozenMade?: number;
  flamesUsed?: number;
  eruptions?: number;
  knockdowns?: number;
  mirrors?: [MirrorPortalView | null, MirrorPortalView | null];
  mirrorGuide?: [number, number, number, number] | null;
  mirrorsMade?: number;
  warps?: number;
  reflects?: number;
  pompas?: PompaView[];
  floatTimer?: number;
  floatForced?: boolean;
  floatSpent?: boolean;
  riding?: number;
  pompasBlown?: number;
  traps?: number;
  pops?: number;
  rides?: number;
  floats?: number;
  faroles?: FarolView[];
  flashTimer?: number;
  flashCool?: number;
  flashSpent?: boolean;
  farolesThrown?: number;
  flashes?: number;
  shadesLit?: number;
  farolesLost?: number;
  fury?: boolean;
  furyWins?: number;
  furyTime?: number;
  furyBest?: number;
  sizeState?: number;
  giantTimer?: number;
  giantCool?: number;
  shrinks?: number;
  grows?: number;
  cookiesBroken?: number;
  giantCrushes?: number;
  gravInv?: boolean;
  gravReady?: boolean;
  gravAir?: number;
  astroCool?: number;
  astroStars?: AstroStarView[];
  gravFlips?: number;
  starsThrown?: number;
  enemiesFlipped?: number;
  meteorsBroken?: number;
  paperCarry?: number;
  snipCool?: number;
  pasteCool?: number;
  foldPress?: number;
  papersCut?: number;
  papersPasted?: number;
  origamiCut?: number;
  monarchCrashes?: number;
  sandCarry?: number;
  digCool?: number;
  pourCool?: number;
  quickSink?: number;
  sandDug?: number;
  sandPoured?: number;
  sandBuried?: number;
  scorpionStucks?: number;
  lullabyCool?: number;
  alarmCool?: number;
  lullabies?: LullabyView[];
  sleepers?: SleeperView[];
  dreamSleeps?: number;
  dreamFlowers?: number;
  dreamLaunches?: number;
  insomniacScares?: number;
  pillowBounces?: number;
  sparkCool?: number;
  rocketCool?: number;
  fwShots?: FwShotView[];
  embersFading?: number[];
  phoenixPerch?: number;
  fusesLit?: number;
  powderBlown?: number;
  mortarLaunches?: number;
  rocketsFired?: number;
  phoenixFalls?: number;
  cartOn?: number;
  cartDir?: number;
  railCool?: number;
  railsOut?: number;
  railOldest?: number[];
  expressDir?: number;
  cartRides?: number;
  railsLaid?: number;
  switchJumps?: number;
  coalSmashed?: number;
  cartRams?: number;
  expressDerails?: number;
  tideLevel?: number;
  tideRow?: number;
  tideCool?: number;
  kingDir?: number;
  tideShifts?: number;
  raftLifts?: number;
  clamSwims?: number;
  kingStrands?: number;
  season?: number;
  seasonCool?: number;
  stagDir?: number;
  seasonShifts?: number;
  leafBounces?: number;
  iceSteps?: number;
  stagSlips?: number;
  tilt?: number;
  tiltCool?: number;
  golemDir?: number;
  tiltShifts?: number;
  giftSlides?: number;
  giftCrushes?: number;
  golemKnocks?: number;
  waterCool?: number;
  cutCool?: number;
  mantisDir?: number;
  bambooWaters?: number;
  bambooCuts?: number;
  bambooRides?: number;
  mantisFlips?: number;
  ghostTimer?: number;
  ghostCool?: number;
  possess?: number;
  dukeDir?: number;
  ghostShifts?: number;
  possessions?: number;
  platesPressed?: number;
  specterSpooks?: number;
  dukeSpooks?: number;
  rewindCool?: number;
  ageCool?: number;
  sphinxDir?: number;
  timeRewinds?: number;
  timeAges?: number;
  ancientTrees?: number;
  crittersAged?: number;
  sphinxFalls?: number;
  oddSeen?: number;
  oddDoor?: boolean;
  deep?: number;
  deepHold?: number;
  slipTime?: number;
  shyTrips?: number;
  tenantX?: number;
  tenantY?: number;
  eyesClosed?: boolean;
  blinkCool?: number;
  doorCool?: number;
  doorC?: number;
  doorR?: number;
  setDir?: number;
  blinks?: number;
  doorTrips?: number;
  dreamCritters?: number;
  setDrops?: number;
  lightsOff?: boolean;
  switchCool?: number;
  chalkCool?: number;
  loopBroken?: boolean;
  flickerDir?: number;
  chalkMarks?: [number, number, number][];
  switchesFlipped?: number;
  chalkDrawn?: number;
  seamsOpened?: number;
  flickerFalls?: number;
  clipboard?: number;
  byteCopyCool?: number;
  bytePasteCool?: number;
  pasted?: [number, number, number][];
  shards?: [number, number, number][];
  blocksCopied?: number;
  blocksPasted?: number;
  heavyCrushes?: number;
  shardsRestored?: number;
  spriteFlawless?: number;
  byteBounces?: number;
  debugMenuFound?: boolean;
  escalatorsFlipped?: boolean;
  flipCool?: number;
  cartCool?: number;
  ridingCart?: boolean;
  cart?: number[];
  plazaFlips?: number;
  cartKnocks?: number;
  cartDrops?: number;
  bustSplashes?: number;
  bustSkyhigh?: number;
  hiddenStoreFound?: boolean;
  pumpCool?: number;
  pumpTarget?: number[];
  wobble?: number[];
  balloons?: number[];
  ridingBalloon?: number;
  ferries?: number[];
  ridingFerry?: number;
  domeChain?: number;
  puffFace?: number;
  fairPumps?: number;
  fairValves?: number;
  houndPops?: number;
  domeChainBest?: number;
  puffBursts?: number;
  prizeBoothFound?: boolean;
  flippers?: number[];
  steelBalls?: number[];
  bumpers?: number[];
  slings?: number[];
  lanes?: number[];
  plungers?: number[];
  flipHeld?: number[];
  ridingFlipper?: number;
  flipRise?: number;
  warden?: number[];
  flips?: number;
  bumperPops?: number;
  targetsDropped?: number;
  flipBestRise?: number;
  jackpots?: number;
  bonusLaneFound?: boolean;
  banksDown?: number;
  banksTotal?: number;
  wind?: number;
  windCool?: number;
  glider?: boolean;
  onUpdraft?: boolean;
  kiteDir?: number;
  windTurns?: number;
  gliderOpens?: number;
  updraftRides?: number;
  ramStops?: number;
  kiteDrops?: number;
  lamp?: number;
  lampCool?: number;
  puppetDir?: number;
  lampTurns?: number;
  puppetSlumps?: number;
  rotorCool?: number;
  colossusDir?: number;
  rotorTurns?: number;
  rotorJams?: number;
  colossusBonks?: number;
  boomCool?: number;
  rhinoDir?: number;
  boomerang?: number[] | null;
  logs?: number[];
  ropeLogs?: number[];
  boomerangThrows?: number;
  totemsLit?: number;
  ropesCut?: number;
  rhinoDrops?: number;
  boomerangOrbs?: number;
  honeyCool?: number;
  smokeCool?: number;
  smokeTimer?: number;
  honeyCling?: boolean;
  hornetDir?: number;
  hornetGum?: number;
  hornetBees?: number;
  honeyShots?: number[];
  apiaryShots?: number;
  apiaryPuffs?: number;
  apiaryValves?: number;
  hornetDrops?: number;
  pressure?: boolean;
  pressureCool?: number;
  jetCool?: number;
  jetTimer?: number;
  steam?: number;
  jetReady?: boolean;
  nautilusDir?: number;
  calderaJets?: number;
  calderaValves?: number;
  coralsBroken?: number;
  nautilusFlips?: number;
  lens?: number;
  lensCool?: number;
  prismCool?: number;
  gargoyleDir?: number;
  gargoyleColor?: number;
  gargoyleLayers?: number;
  gargoyleFlicker?: boolean;
  prismRays?: number[];
  lensShifts?: number;
  prismShots?: number;
  prismsLit?: number;
  gargoyleDrops?: number;
  flaskCool?: number;
  fizzUsed?: boolean;
  fizzTimer?: number;
  alembicDir?: number;
  alembicRoom?: number;
  flasks?: number[];
  flasksThrown?: number;
  acidCured?: number;
  cauldronsLit?: number;
  fizzBoosts?: number;
  alembicDrops?: number;
  yarnCool?: number;
  threadTimer?: number;
  tanglePulls?: number;
  stampCool?: number;
  swapCool?: number;
  nubCool?: number;
  nubCharge?: number;
  nubChargeCool?: number;
  boneRams?: number;
  stitches?: number;
  scarves?: number;
  unravels?: number;
  knobsPulled?: number;
  tangleFalls?: number;
  stampsThrown?: number;
  swaps?: number;
  scalesTipped?: number;
  frankerJams?: number;
  nubRides?: number;
  nubLeaps?: number;
  bouldersSmashed?: number;
  chimesRung?: number;
  boneFalls?: number;
  tangleDir?: number;
  boneDir?: number;
  stampedCritter?: number;
  thread?: number[];
  parcels?: number[];
  stampShots?: number[];
  pebbles?: number[];
  stampOn?: boolean;
  nubOn?: boolean;
  wonder?: number[];
  wonderOrbs?: number[];
  wisp?: number[];
  smash?: number[];
  wishStar?: number[];
  wondersSeen?: number;
  showerOrbs?: number;
  wishStars?: number;
  veinsBroken?: number;
  gemsBroken?: number;
  cold?: number;
  starKills?: number;
  drillBreaks?: number;
  goldenKills?: number;
  lastCatch?: string;
  fishing?: [number, number, number] | null;
  rod?: string;
  rodGlow?: number[];
  strikes?: Array<[number, number, number, number, number, number]>;
  /** w y h llegan desde 3.15 (R-12: el jugador cambia de tamaño) */
  player: Omit<PlayerView, 'w' | 'h'> & { w?: number; h?: number };
  upgrades: UpgradesView;
  guardian: GuardianView | null;
  enemies: Array<[number, EnemyKind, number, number, number, number, number, number, number, number, number]>;
  pk: Array<[number, number]>;
  frag: string;
  beac: string;
  shr: string;
  chs: string;
  sec: string;
  trd: string;
  brw?: string;
  brawlWins?: number;
  brawl?: [number, number, number, number, number] | null;
  npcLines: number[];
  sold: number[];
  trial: [number, number, number] | null;
  proj: Array<[number, ProjectileKind, number, number, number, number, number, number, number]>;
  fx: Array<[number, number, number, number, number]>;
  ft: Array<[number, number, number, string]>;
  dt: Array<[number, number, number]>;
  dp: Array<[number, number, number]>;
  de: number[];
  events: GameEvent[];
}

/** `assist` is the assist mode setting: not a button, but it goes with every step */
export function packInputBits(input: InputState, assist = false): number {
  let bits = 0;
  if (input.left) bits |= 1;
  if (input.right) bits |= 2;
  if (input.up) bits |= 4;
  if (input.down) bits |= 8;
  if (input.jump) bits |= 16;
  if (input.run) bits |= 32;
  if (input.fire) bits |= 64;
  if (input.spin) bits |= 128;
  if (input.build) bits |= 256;
  if (assist) bits |= 512;
  if (input.smash) bits |= 1024;
  return bits;
}

function decodeTiles(s: string): Uint8Array {
  const out = new Uint8Array(s.length);
  for (let i = 0; i < s.length; i++) out[i] = s.charCodeAt(i) - 48;
  return out;
}

const emptyLayout = (): HomeLayout => ({ floor: [0, 0, 0, 0], wall: [0, 0, 0], paper: 0, flooring: 0 });

function buildHome(snap: Snapshot): HomeView | null {
  if (!snap.homeRooms || !snap.homeDoors) return null;
  return {
    rooms: snap.homeRooms.map(
      (r): HomeRoomGeo => ({
        x: r[0],
        y: r[1],
        w: r[2],
        h: r[3],
        floorY: r[4],
        exitX: r[5],
        bookX: r[6],
        floorX: r.slice(7, 11),
        wallX: r.slice(11, 14),
        wallY: r[14],
      }),
    ),
    doors: snap.homeDoors.map(([x, y]): [number, number] => [x, y]),
    inside: -1,
    at: -1,
    near: -1,
    layout: snap.homeRooms.map(() => emptyLayout()),
    ghosts: snap.homeRooms.map(() => 0),
    text: null,
    textVersion: 0,
  };
}

function applyHome(h: HomeView, d: number[], text: string | undefined): void {
  h.inside = d[0];
  h.at = d[1];
  h.near = d[2];
  const n = h.layout.length;
  for (let i = 0; i < n; i++) {
    const o = 3 + i * 9;
    const l = h.layout[i];
    for (let k = 0; k < 4; k++) l.floor[k] = d[o + k];
    for (let k = 0; k < 3; k++) l.wall[k] = d[o + 4 + k];
    l.paper = d[o + 7];
    l.flooring = d[o + 8];
  }
  for (let i = 0; i < n; i++) h.ghosts[i] = d[3 + n * 9 + i] ?? 0;
  if (text !== undefined) {
    h.text = text;
    h.textVersion++;
  }
}

function buildView(snap: Snapshot, backend: 'native' | 'js'): RealmView {
  const meta = REALM_METAS[snap.levelIndex % REALM_METAS.length];
  const ec = Math.ceil(snap.cols / EXPLORE_CELL);
  const mapRows = snap.mapRows ?? snap.rows;
  const er = Math.ceil(mapRows / EXPLORE_CELL);
  return {
    realm: snap.realm,
    levelIndex: snap.levelIndex,
    name: meta.name,
    code: meta.code,
    cols: snap.cols,
    rows: snap.rows,
    mapRows,
    home: buildHome(snap),
    tiles: decodeTiles(snap.tiles),
    paint: decodeTiles(snap.paint),
    surface: Int16Array.from(snap.surface),
    waterRow: snap.waterRow,
    dayLength: snap.dayLength,
    hasDayNight: snap.hasDayNight,
    explored: snap.explored ? Uint8Array.from(snap.explored, (ch) => (ch === '1' ? 1 : 0)) : new Uint8Array(ec * er),
    exploredCols: ec,
    exploredRows: er,
    exploredVersion: 0,
    tileVersion: 0,
    shrines: snap.shrines.map((s) => ({ ...s })),
    fragments: snap.fragments.map((f) => ({ ...f, taken: false })),
    beacons: snap.beacons.map((b) => ({ ...b, lit: false })),
    zones: snap.zones,
    sunflowers: snap.sunflowers.map(([x, y]) => ({ x, y })),
    pickups: snap.pickups.map(([id, kind, x, y, bob, taken]) => ({ id, kind, x, y, bob, taken: taken === 1 })),
    chests: snap.chests.map(([x, y, hidden, heart]) => ({ x, y, hidden: hidden === 1, heart: heart === 1, opened: false })),
    npcs: snap.npcs.map((n) => ({ ...n, line: 0, soldMask: 0 })),
    trials: snap.trials.map((t) => ({ ...t, done: false })),
    brawls: (snap.brawls ?? []).map((b) => ({ ...b, won: false })),
    brawlWins: 0,
    gongX: snap.gongX ?? 0,
    gongY: snap.gongY ?? 0,
    fury: false,
    furyWins: 0,
    furyTime: 0,
    furyBest: 0,
    secrets: snap.secrets.map(([x, y, w, h]) => ({ x, y, w, h, found: false })),
    decor: snap.decor.map(([kind, x, y]) => ({ kind, x, y })),
    portal: { x: snap.portalX, y: snap.portalY, open: false, near: false },
    fragmentsNeeded: snap.fragmentsNeeded,
    relicsTotal: snap.relicsTotal,
    guardianName: snap.guardianName,
    frame: 0,
    clock: 0,
    isNight: false,
    cameraX: 0,
    cameraY: 0,
    shake: 0,
    orbs: 0,
    score: 0,
    relics: 0,
    secretsFound: 0,
    chestsOpened: 0,
    respawnShrine: 0,
    cleared: false,
    clearTimer: 0,
    requestNext: false,
    returnHold: 0,
    hint: '',
    hintTimer: 0,
    music: 'roots_day',
    combo: 0,
    talk: -1,
    quest: snap.quest,
    questState: snap.quest ? 0 : -1,
    blocksPlaced: 0,
    rods: (snap.rods ?? []).map(([x, y, arena]): RodView => ({ x, y, arena: arena === 1, charged: false, glow: 0 })),
    strikes: [],
    fishingSpots: (snap.fishingSpots ?? []).map(([x, y, bobX, bobY]) => ({ x, y, bobX, bobY })),
    fishing: null,
    lastCatch: '',
    fishCaught: 0,
    goldenFish: 0,
    starsCaught: 0,
    hooksUsed: 0,
    timeFreeze: 0,
    freezeCool: 0,
    echoCool: 0,
    echo: null,
    rewindTo: null,
    platesDown: [],
    freezesUsed: 0,
    echoesUsed: 0,
    echoOpens: 0,
    beatPhase: 0,
    beatTimer: 0,
    metroCool: 0,
    bells: [],
    bellsRung: 0,
    bellsTotal: 0,
    pianoNotes: 0,
    metroUsed: 0,
    frozenMade: 0,
    flamesUsed: 0,
    eruptions: 0,
    knockdowns: 0,
    mirrors: [null, null],
    mirrorGuide: null,
    mirrorsMade: 0,
    warps: 0,
    reflects: 0,
    pompas: [],
    floatTimer: 0,
    floatForced: false,
    floatSpent: false,
    riding: -1,
    pompasBlown: 0,
    traps: 0,
    pops: 0,
    rides: 0,
    floats: 0,
    faroles: [],
    flashTimer: 0,
    flashCool: 0,
    flashSpent: false,
    farolesThrown: 0,
    flashes: 0,
    shadesLit: 0,
    farolesLost: 0,
    sizeState: 0,
    giantTimer: 0,
    giantCool: 0,
    shrinks: 0,
    grows: 0,
    cookiesBroken: 0,
    giantCrushes: 0,
    gravInv: false,
    gravReady: true,
    gravAir: 0,
    astroCool: 0,
    astroStars: [],
    gravFlips: 0,
    starsThrown: 0,
    enemiesFlipped: 0,
    meteorsBroken: 0,
    paperCarry: 0,
    snipCool: 0,
    pasteCool: 0,
    foldPress: 0,
    papersCut: 0,
    papersPasted: 0,
    origamiCut: 0,
    monarchCrashes: 0,
    sandCarry: 0,
    digCool: 0,
    pourCool: 0,
    quickSink: 0,
    sandDug: 0,
    sandPoured: 0,
    sandBuried: 0,
    scorpionStucks: 0,
    lullabyCool: 0,
    alarmCool: 0,
    lullabies: [],
    sleepers: [],
    dreamSleeps: 0,
    dreamFlowers: 0,
    dreamLaunches: 0,
    insomniacScares: 0,
    pillowBounces: 0,
    sparkCool: 0,
    rocketCool: 0,
    fwShots: [],
    embersFading: [],
    phoenixPerch: 0,
    fusesLit: 0,
    powderBlown: 0,
    mortarLaunches: 0,
    rocketsFired: 0,
    phoenixFalls: 0,
    cartOn: 0,
    cartDir: 1,
    railCool: 0,
    railsOut: 0,
    railOldest: [],
    expressDir: 1,
    cartRides: 0,
    railsLaid: 0,
    switchJumps: 0,
    coalSmashed: 0,
    cartRams: 0,
    expressDerails: 0,
    tideLevel: 1,
    tideRow: 0,
    tideCool: 0,
    kingDir: -1,
    tideShifts: 0,
    raftLifts: 0,
    clamSwims: 0,
    kingStrands: 0,
    season: 0,
    seasonCool: 0,
    stagDir: -1,
    seasonShifts: 0,
    leafBounces: 0,
    iceSteps: 0,
    stagSlips: 0,
    tilt: 0,
    tiltCool: 0,
    golemDir: -1,
    tiltShifts: 0,
    giftSlides: 0,
    giftCrushes: 0,
    golemKnocks: 0,
    waterCool: 0,
    cutCool: 0,
    mantisDir: -1,
    bambooWaters: 0,
    bambooCuts: 0,
    bambooRides: 0,
    mantisFlips: 0,
    ghostTimer: 0,
    ghostCool: 0,
    possess: 0,
    dukeDir: -1,
    ghostShifts: 0,
    possessions: 0,
    platesPressed: 0,
    specterSpooks: 0,
    dukeSpooks: 0,
    rewindCool: 0,
    ageCool: 0,
    sphinxDir: -1,
    timeRewinds: 0,
    timeAges: 0,
    ancientTrees: 0,
    crittersAged: 0,
    sphinxFalls: 0,
    oddSeen: 0,
    oddDoor: false,
    deep: 0,
    deepHold: -1,
    slipTime: 0,
    shyTrips: 0,
    tenant: null,
    eyesClosed: false,
    blinkCool: 0,
    doorCool: 0,
    doorC: -1,
    doorR: -1,
    setDir: -1,
    blinks: 0,
    doorTrips: 0,
    dreamCritters: 0,
    setDrops: 0,
    lightsOff: false,
    switchCool: 0,
    chalkCool: 0,
    loopBroken: false,
    flickerDir: -1,
    chalkMarks: [],
    switchesFlipped: 0,
    chalkDrawn: 0,
    seamsOpened: 0,
    flickerFalls: 0,
    clipboard: 0,
    byteCopyCool: 0,
    bytePasteCool: 0,
    pasted: [],
    shards: [],
    blocksCopied: 0,
    blocksPasted: 0,
    heavyCrushes: 0,
    shardsRestored: 0,
    spriteFlawless: 0,
    byteBounces: 0,
    debugMenuFound: false,
    escalatorsFlipped: false,
    flipCool: 0,
    cartCool: 0,
    ridingCart: false,
    cart: null,
    plazaFlips: 0,
    cartKnocks: 0,
    cartDrops: 0,
    bustSplashes: 0,
    bustSkyhigh: 0,
    hiddenStoreFound: false,
    pumpCool: 0,
    pumpTarget: [0, 0, 0, 0],
    wobble: [],
    balloons: [],
    ridingBalloon: -1,
    ferries: [],
    ridingFerry: -1,
    domeChain: 0,
    puffFace: -1,
    fairPumps: 0,
    fairValves: 0,
    houndPops: 0,
    domeChainBest: 0,
    puffBursts: 0,
    prizeBoothFound: false,
    flippers: [],
    steelBalls: [],
    bumpers: [],
    slings: [],
    lanes: [],
    plungers: [],
    flipHeld: [false, false],
    ridingFlipper: -1,
    flipRise: 0,
    warden: null,
    flips: 0,
    bumperPops: 0,
    targetsDropped: 0,
    flipBestRise: 0,
    jackpots: 0,
    bonusLaneFound: false,
    banksDown: 0,
    banksTotal: 0,
    wind: 0,
    windCool: 0,
    glider: false,
    onUpdraft: false,
    kiteDir: -1,
    windTurns: 0,
    gliderOpens: 0,
    updraftRides: 0,
    ramStops: 0,
    kiteDrops: 0,
    lamp: 0,
    lampCool: 0,
    puppetDir: -1,
    lampTurns: 0,
    puppetSlumps: 0,
    rotorCool: 0,
    colossusDir: -1,
    rotorTurns: 0,
    rotorJams: 0,
    colossusBonks: 0,
    boomCool: 0,
    rhinoDir: -1,
    boomerang: null,
    logs: [],
    ropeLogs: [],
    boomerangThrows: 0,
    totemsLit: 0,
    ropesCut: 0,
    rhinoDrops: 0,
    boomerangOrbs: 0,
    honeyCool: 0,
    smokeCool: 0,
    smokeTimer: 0,
    honeyCling: false,
    hornetDir: -1,
    hornetGum: 0,
    hornetBees: false,
    honeyShots: [],
    apiaryShots: 0,
    apiaryPuffs: 0,
    apiaryValves: 0,
    hornetDrops: 0,
    pressure: false,
    pressureCool: 0,
    jetCool: 0,
    jetTimer: 0,
    steam: 90,
    jetReady: true,
    nautilusDir: -1,
    calderaJets: 0,
    calderaValves: 0,
    coralsBroken: 0,
    nautilusFlips: 0,
    lens: 1,
    lensCool: 0,
    prismCool: 0,
    gargoyleDir: -1,
    gargoyleColor: 1,
    gargoyleLayers: 1,
    gargoyleFlicker: false,
    prismRays: [],
    lensShifts: 0,
    prismShots: 0,
    prismsLit: 0,
    gargoyleDrops: 0,
    flaskCool: 0,
    fizzUsed: false,
    fizzTimer: 0,
    alembicDir: -1,
    alembicRoom: 0,
    flasks: [],
    flasksThrown: 0,
    acidCured: 0,
    cauldronsLit: 0,
    fizzBoosts: 0,
    alembicDrops: 0,
    yarnCool: 0,
    threadTimer: 0,
    tanglePulls: 0,
    stampCool: 0,
    swapCool: 0,
    nubCool: 0,
    nubCharge: 0,
    nubChargeCool: 0,
    boneRams: 0,
    stitches: 0,
    scarves: 0,
    unravels: 0,
    knobsPulled: 0,
    tangleFalls: 0,
    stampsThrown: 0,
    swaps: 0,
    scalesTipped: 0,
    frankerJams: 0,
    nubRides: 0,
    nubLeaps: 0,
    bouldersSmashed: 0,
    chimesRung: 0,
    boneFalls: 0,
    tangleDir: 1,
    boneDir: 1,
    stampedCritter: -1,
    thread: [],
    parcels: [],
    stampShots: [],
    pebbles: [],
    stampOn: false,
    nubOn: false,
    wonder: { kind: 0, timer: 0, total: 0 },
    wonderOrbs: [],
    wisp: null,
    smash: null,
    wishStar: null,
    wondersSeen: 0,
    showerOrbs: 0,
    wishStars: 0,
    veinsBroken: 0,
    gemsBroken: 0,
    cold: 0,
    starKills: 0,
    drillBreaks: 0,
    goldenKills: 0,
    introTimer: 240,
    player: {
      x: 0,
      y: 0,
      w: 20,
      h: 28,
      vx: 0,
      vy: 0,
      facing: 1,
      onGround: false,
      hp: 6,
      maxHp: 6,
      invuln: 0,
      starTimer: 0,
      climbing: false,
      swimming: false,
      gliding: false,
      stuck: 'none',
      oxygen: 1200,
      maxOxygen: 1200,
      polarity: 1,
      paintColor: 1,
      seeds: 5,
      maxSeeds: 9,
      drilling: 0,
      shooting: 0,
      dashTimer: 0,
      dashCooldown: 0,
      slamming: false,
      drillUp: 0,
      anim: 0,
      landTimer: 0,
      deathTimer: 0,
      blocks: 0,
      maxBlocks: 30,
      hooked: false,
      hookX: 0,
      hookY: 0,
      gusts: 1,
    },
    upgrades: {
      doubleJump: false,
      diamondDrill: false,
      paintOrange: false,
      paintGreen: false,
      oxygenTank: false,
      magnetBoots: false,
      treasureMap: false,
      orbMagnet: false,
      dashTurbo: false,
      rapidInk: false,
      pulseAmp: false,
      longHook: false,
      doubleGust: false,
      vineBurst: false,
      wideDrill: false,
      veinSense: false,
      turboDrill: false,
    },
    guardian: null,
    enemies: [],
    projectiles: [],
    activeTrial: null,
    activeBrawl: null,
    particles: [],
    floatTexts: [],
    engineBackend: backend,
  };
}

function applyFlags(s: string, n: number, set: (i: number, v: boolean) => void): void {
  for (let i = 0; i < s.length && i < n; i++) set(i, s.charCodeAt(i) === 49);
}

export function applyDelta(w: RealmView, d: StepDelta): void {
  w.frame = d.frame;
  w.clock = d.clock;
  w.isNight = d.isNight;
  w.cameraX = d.cameraX;
  w.cameraY = d.cameraY;
  w.shake = d.shake;
  w.orbs = d.orbs;
  w.score = d.score;
  w.relics = d.relics;
  w.secretsFound = d.secretsFound;
  w.chestsOpened = d.chestsOpened;
  w.portal.open = d.portalOpen;
  w.portal.near = d.portalNear ?? false;
  w.respawnShrine = d.respawnShrine;
  w.cleared = d.cleared;
  w.clearTimer = d.clearTimer;
  w.requestNext = d.requestNext;
  w.returnHold = d.returnHold;
  w.hintTimer = d.hintTimer;
  if (d.hint !== undefined) w.hint = d.hint;
  if (w.home && d.home) applyHome(w.home, d.home, d.homeText);
  w.music = d.music;
  w.combo = d.combo;
  w.talk = d.talk;
  w.questState = d.questState;
  w.blocksPlaced = d.built;
  w.fishCaught = d.fishCaught ?? 0;
  w.goldenFish = d.goldenFish ?? 0;
  w.starsCaught = d.starsCaught ?? 0;
  w.hooksUsed = d.hooksUsed ?? 0;
  w.timeFreeze = d.timeFreeze ?? 0;
  w.freezeCool = d.freezeCool ?? 0;
  w.echoCool = d.echoCool ?? 0;
  w.echo = d.echo ?? null;
  w.rewindTo = d.rewindTo ?? null;
  w.platesDown = d.platesDown ?? [];
  w.freezesUsed = d.freezesUsed ?? 0;
  w.echoesUsed = d.echoesUsed ?? 0;
  w.echoOpens = d.echoOpens ?? 0;
  w.beatPhase = d.beatPhase ?? 0;
  w.beatTimer = d.beatTimer ?? 0;
  w.metroCool = d.metroCool ?? 0;
  w.bells = d.bells ?? [];
  w.bellsRung = d.bellsRung ?? 0;
  w.bellsTotal = d.bellsTotal ?? 0;
  w.pianoNotes = d.pianoNotes ?? 0;
  w.metroUsed = d.metroUsed ?? 0;
  w.frozenMade = d.frozenMade ?? 0;
  w.flamesUsed = d.flamesUsed ?? 0;
  w.eruptions = d.eruptions ?? 0;
  w.knockdowns = d.knockdowns ?? 0;
  w.mirrors = d.mirrors ?? [null, null];
  w.mirrorGuide = d.mirrorGuide ?? null;
  w.mirrorsMade = d.mirrorsMade ?? 0;
  w.warps = d.warps ?? 0;
  w.reflects = d.reflects ?? 0;
  w.pompas = d.pompas ?? [];
  w.floatTimer = d.floatTimer ?? 0;
  w.floatForced = d.floatForced ?? false;
  w.floatSpent = d.floatSpent ?? false;
  w.riding = d.riding ?? -1;
  w.pompasBlown = d.pompasBlown ?? 0;
  w.traps = d.traps ?? 0;
  w.pops = d.pops ?? 0;
  w.rides = d.rides ?? 0;
  w.floats = d.floats ?? 0;
  w.faroles = d.faroles ?? [];
  w.flashTimer = d.flashTimer ?? 0;
  w.flashCool = d.flashCool ?? 0;
  w.flashSpent = d.flashSpent ?? false;
  w.farolesThrown = d.farolesThrown ?? 0;
  w.flashes = d.flashes ?? 0;
  w.shadesLit = d.shadesLit ?? 0;
  w.farolesLost = d.farolesLost ?? 0;
  w.sizeState = d.sizeState ?? 0;
  w.giantTimer = d.giantTimer ?? 0;
  w.giantCool = d.giantCool ?? 0;
  w.shrinks = d.shrinks ?? 0;
  w.grows = d.grows ?? 0;
  w.cookiesBroken = d.cookiesBroken ?? 0;
  w.giantCrushes = d.giantCrushes ?? 0;
  w.gravInv = d.gravInv ?? false;
  w.gravReady = d.gravReady ?? true;
  w.gravAir = d.gravAir ?? 0;
  w.astroCool = d.astroCool ?? 0;
  w.astroStars = d.astroStars ?? [];
  w.gravFlips = d.gravFlips ?? 0;
  w.starsThrown = d.starsThrown ?? 0;
  w.enemiesFlipped = d.enemiesFlipped ?? 0;
  w.meteorsBroken = d.meteorsBroken ?? 0;
  w.paperCarry = d.paperCarry ?? 0;
  w.snipCool = d.snipCool ?? 0;
  w.pasteCool = d.pasteCool ?? 0;
  w.foldPress = d.foldPress ?? 0;
  w.papersCut = d.papersCut ?? 0;
  w.papersPasted = d.papersPasted ?? 0;
  w.origamiCut = d.origamiCut ?? 0;
  w.monarchCrashes = d.monarchCrashes ?? 0;
  w.sandCarry = d.sandCarry ?? 0;
  w.digCool = d.digCool ?? 0;
  w.pourCool = d.pourCool ?? 0;
  w.quickSink = d.quickSink ?? 0;
  w.sandDug = d.sandDug ?? 0;
  w.sandPoured = d.sandPoured ?? 0;
  w.sandBuried = d.sandBuried ?? 0;
  w.scorpionStucks = d.scorpionStucks ?? 0;
  w.lullabyCool = d.lullabyCool ?? 0;
  w.alarmCool = d.alarmCool ?? 0;
  w.lullabies = d.lullabies ?? [];
  w.sleepers = d.sleepers ?? [];
  w.dreamSleeps = d.dreamSleeps ?? 0;
  w.dreamFlowers = d.dreamFlowers ?? 0;
  w.dreamLaunches = d.dreamLaunches ?? 0;
  w.insomniacScares = d.insomniacScares ?? 0;
  w.pillowBounces = d.pillowBounces ?? 0;
  w.sparkCool = d.sparkCool ?? 0;
  w.rocketCool = d.rocketCool ?? 0;
  w.fwShots = d.fwShots ?? [];
  w.embersFading = d.embersFading ?? [];
  w.phoenixPerch = d.phoenixPerch ?? 0;
  w.fusesLit = d.fusesLit ?? 0;
  w.powderBlown = d.powderBlown ?? 0;
  w.mortarLaunches = d.mortarLaunches ?? 0;
  w.rocketsFired = d.rocketsFired ?? 0;
  w.phoenixFalls = d.phoenixFalls ?? 0;
  w.cartOn = d.cartOn ?? 0;
  w.cartDir = d.cartDir ?? 1;
  w.railCool = d.railCool ?? 0;
  w.railsOut = d.railsOut ?? 0;
  w.railOldest = d.railOldest ?? [];
  w.expressDir = d.expressDir ?? 1;
  w.cartRides = d.cartRides ?? 0;
  w.railsLaid = d.railsLaid ?? 0;
  w.switchJumps = d.switchJumps ?? 0;
  w.coalSmashed = d.coalSmashed ?? 0;
  w.cartRams = d.cartRams ?? 0;
  w.expressDerails = d.expressDerails ?? 0;
  w.tideLevel = d.tideLevel ?? 1;
  w.tideRow = d.tideRow ?? 0;
  w.tideCool = d.tideCool ?? 0;
  w.kingDir = d.kingDir ?? -1;
  w.tideShifts = d.tideShifts ?? 0;
  w.raftLifts = d.raftLifts ?? 0;
  w.clamSwims = d.clamSwims ?? 0;
  w.kingStrands = d.kingStrands ?? 0;
  w.season = d.season ?? 0;
  w.seasonCool = d.seasonCool ?? 0;
  w.stagDir = d.stagDir ?? -1;
  w.seasonShifts = d.seasonShifts ?? 0;
  w.leafBounces = d.leafBounces ?? 0;
  w.iceSteps = d.iceSteps ?? 0;
  w.stagSlips = d.stagSlips ?? 0;
  w.tilt = d.tilt ?? 0;
  w.tiltCool = d.tiltCool ?? 0;
  w.golemDir = d.golemDir ?? -1;
  w.tiltShifts = d.tiltShifts ?? 0;
  w.giftSlides = d.giftSlides ?? 0;
  w.giftCrushes = d.giftCrushes ?? 0;
  w.golemKnocks = d.golemKnocks ?? 0;
  w.waterCool = d.waterCool ?? 0;
  w.cutCool = d.cutCool ?? 0;
  w.mantisDir = d.mantisDir ?? -1;
  w.bambooWaters = d.bambooWaters ?? 0;
  w.bambooCuts = d.bambooCuts ?? 0;
  w.bambooRides = d.bambooRides ?? 0;
  w.mantisFlips = d.mantisFlips ?? 0;
  w.ghostTimer = d.ghostTimer ?? 0;
  w.ghostCool = d.ghostCool ?? 0;
  w.possess = d.possess ?? 0;
  w.dukeDir = d.dukeDir ?? -1;
  w.ghostShifts = d.ghostShifts ?? 0;
  w.possessions = d.possessions ?? 0;
  w.platesPressed = d.platesPressed ?? 0;
  w.specterSpooks = d.specterSpooks ?? 0;
  w.dukeSpooks = d.dukeSpooks ?? 0;
  w.rewindCool = d.rewindCool ?? 0;
  w.ageCool = d.ageCool ?? 0;
  w.sphinxDir = d.sphinxDir ?? -1;
  w.timeRewinds = d.timeRewinds ?? 0;
  w.timeAges = d.timeAges ?? 0;
  w.ancientTrees = d.ancientTrees ?? 0;
  w.crittersAged = d.crittersAged ?? 0;
  w.sphinxFalls = d.sphinxFalls ?? 0;
  w.oddSeen = d.oddSeen ?? 0;
  w.oddDoor = d.oddDoor ?? false;
  w.deep = d.deep ?? 0;
  w.deepHold = d.deepHold ?? -1;
  w.slipTime = d.slipTime ?? 0;
  w.shyTrips = d.shyTrips ?? 0;
  w.tenant = d.tenantX != null && d.tenantY != null ? { x: d.tenantX, y: d.tenantY } : null;
  w.eyesClosed = d.eyesClosed ?? false;
  w.blinkCool = d.blinkCool ?? 0;
  w.doorCool = d.doorCool ?? 0;
  w.doorC = d.doorC ?? -1;
  w.doorR = d.doorR ?? -1;
  w.setDir = d.setDir ?? -1;
  w.blinks = d.blinks ?? 0;
  w.doorTrips = d.doorTrips ?? 0;
  w.dreamCritters = d.dreamCritters ?? 0;
  w.setDrops = d.setDrops ?? 0;
  w.lightsOff = d.lightsOff ?? false;
  w.switchCool = d.switchCool ?? 0;
  w.chalkCool = d.chalkCool ?? 0;
  w.loopBroken = d.loopBroken ?? false;
  w.flickerDir = d.flickerDir ?? -1;
  w.chalkMarks = d.chalkMarks ?? [];
  w.switchesFlipped = d.switchesFlipped ?? 0;
  w.chalkDrawn = d.chalkDrawn ?? 0;
  w.seamsOpened = d.seamsOpened ?? 0;
  w.flickerFalls = d.flickerFalls ?? 0;
  w.clipboard = d.clipboard ?? 0;
  w.byteCopyCool = d.byteCopyCool ?? 0;
  w.bytePasteCool = d.bytePasteCool ?? 0;
  w.pasted = d.pasted ?? [];
  w.shards = d.shards ?? [];
  w.blocksCopied = d.blocksCopied ?? 0;
  w.blocksPasted = d.blocksPasted ?? 0;
  w.heavyCrushes = d.heavyCrushes ?? 0;
  w.shardsRestored = d.shardsRestored ?? 0;
  w.spriteFlawless = d.spriteFlawless ?? 0;
  w.byteBounces = d.byteBounces ?? 0;
  w.debugMenuFound = d.debugMenuFound ?? false;
  w.escalatorsFlipped = d.escalatorsFlipped ?? false;
  w.flipCool = d.flipCool ?? 0;
  w.cartCool = d.cartCool ?? 0;
  w.ridingCart = d.ridingCart ?? false;
  w.cart = d.cart && d.cart.length >= 3 ? [d.cart[0], d.cart[1], d.cart[2]] : null;
  w.plazaFlips = d.plazaFlips ?? 0;
  w.cartKnocks = d.cartKnocks ?? 0;
  w.cartDrops = d.cartDrops ?? 0;
  w.bustSplashes = d.bustSplashes ?? 0;
  w.bustSkyhigh = d.bustSkyhigh ?? 0;
  w.hiddenStoreFound = d.hiddenStoreFound ?? false;
  w.pumpCool = d.pumpCool ?? 0;
  w.pumpTarget =
    d.pumpTarget && d.pumpTarget.length >= 4
      ? [d.pumpTarget[0], d.pumpTarget[1], d.pumpTarget[2], d.pumpTarget[3]]
      : [0, 0, 0, 0];
  w.wobble = d.wobble ?? [];
  {
    const b = d.balloons ?? [];
    const list: { x: number; y: number; stage: number; wobble: number }[] = [];
    for (let i = 0; i + 3 < b.length; i += 4) {
      list.push({ x: b[i], y: b[i + 1], stage: b[i + 2], wobble: b[i + 3] });
    }
    w.balloons = list;
  }
  w.ridingBalloon = d.ridingBalloon ?? -1;
  {
    const f = d.ferries ?? [];
    const list: FerryView[] = [];
    for (let i = 0; i + 6 < f.length; i += 7) {
      list.push({ x: f[i], y: f[i + 1], w: f[i + 2], ax: f[i + 3], ay: f[i + 4], bx: f[i + 5], by: f[i + 6] });
    }
    w.ferries = list;
  }
  w.ridingFerry = d.ridingFerry ?? -1;
  w.domeChain = d.domeChain ?? 0;
  w.puffFace = d.puffFace ?? -1;
  w.fairPumps = d.fairPumps ?? 0;
  w.fairValves = d.fairValves ?? 0;
  w.houndPops = d.houndPops ?? 0;
  w.domeChainBest = d.domeChainBest ?? 0;
  w.puffBursts = d.puffBursts ?? 0;
  w.prizeBoothFound = d.prizeBoothFound ?? false;
  {
    // R-30: flat arrays of the pinball pieces
    const f = d.flippers ?? [];
    const flippers: RealmView['flippers'] = [];
    for (let i = 0; i + 4 < f.length; i += 5) {
      flippers.push({ x: f[i], y: f[i + 1], side: f[i + 2], len: f[i + 3], angle: f[i + 4] });
    }
    w.flippers = flippers;
    const sb = d.steelBalls ?? [];
    const balls: RealmView['steelBalls'] = [];
    for (let i = 0; i + 1 < sb.length; i += 2) balls.push({ x: sb[i], y: sb[i + 1] });
    w.steelBalls = balls;
    const bu = d.bumpers ?? [];
    const bumpers: RealmView['bumpers'] = [];
    for (let i = 0; i + 3 < bu.length; i += 4) bumpers.push({ x: bu[i], y: bu[i + 1], r: bu[i + 2], flash: bu[i + 3] });
    w.bumpers = bumpers;
    const sl = d.slings ?? [];
    const slings: RealmView['slings'] = [];
    for (let i = 0; i + 5 < sl.length; i += 6) {
      slings.push({ x: sl[i], y: sl[i + 1], w: sl[i + 2], h: sl[i + 3], side: sl[i + 4], flash: sl[i + 5] });
    }
    w.slings = slings;
    const la = d.lanes ?? [];
    const lanes: RealmView['lanes'] = [];
    for (let i = 0; i + 4 < la.length; i += 5) {
      lanes.push({ x: la[i], y: la[i + 1], letter: String.fromCharCode(la[i + 2]), lit: la[i + 3] > 0, group: la[i + 4] });
    }
    w.lanes = lanes;
    const pl = d.plungers ?? [];
    const plungers: RealmView['plungers'] = [];
    for (let i = 0; i + 2 < pl.length; i += 3) plungers.push({ x: pl[i], y: pl[i + 1], charge: pl[i + 2] });
    w.plungers = plungers;
    const fh = d.flipHeld ?? [];
    w.flipHeld = [(fh[0] ?? 0) > 0, (fh[1] ?? 0) > 0];
    const wa = d.warden;
    if (wa && wa.length >= 11) {
      const targets: { x: number; y: number; lit: boolean }[] = [];
      for (let k = 0; k < 3; k++) targets.push({ x: wa[1 + k * 3], y: wa[2 + k * 3], lit: wa[3 + k * 3] > 0 });
      w.warden = { shield: wa[0], targets, relight: wa[10] };
    } else {
      w.warden = null;
    }
  }
  w.ridingFlipper = d.ridingFlipper ?? -1;
  w.flipRise = d.flipRise ?? 0;
  w.flips = d.flips ?? 0;
  w.bumperPops = d.bumperPops ?? 0;
  w.targetsDropped = d.targetsDropped ?? 0;
  w.flipBestRise = d.flipBestRise ?? 0;
  w.jackpots = d.jackpots ?? 0;
  w.bonusLaneFound = d.bonusLaneFound ?? false;
  w.banksDown = d.banksDown ?? 0;
  w.banksTotal = d.banksTotal ?? 0;
  w.wind = d.wind ?? 0;
  w.windCool = d.windCool ?? 0;
  w.glider = d.glider ?? false;
  w.onUpdraft = d.onUpdraft ?? false;
  w.kiteDir = d.kiteDir ?? -1;
  w.windTurns = d.windTurns ?? 0;
  w.gliderOpens = d.gliderOpens ?? 0;
  w.updraftRides = d.updraftRides ?? 0;
  w.ramStops = d.ramStops ?? 0;
  w.kiteDrops = d.kiteDrops ?? 0;
  w.lamp = d.lamp ?? 0;
  w.lampCool = d.lampCool ?? 0;
  w.puppetDir = d.puppetDir ?? -1;
  w.lampTurns = d.lampTurns ?? 0;
  w.puppetSlumps = d.puppetSlumps ?? 0;
  w.rotorCool = d.rotorCool ?? 0;
  w.colossusDir = d.colossusDir ?? -1;
  w.rotorTurns = d.rotorTurns ?? 0;
  w.rotorJams = d.rotorJams ?? 0;
  w.colossusBonks = d.colossusBonks ?? 0;
  w.boomCool = d.boomCool ?? 0;
  w.rhinoDir = d.rhinoDir ?? -1;
  const bm = d.boomerang;
  w.boomerang = bm && bm.length >= 4 ? { x: bm[0], y: bm[1], back: bm[2] === 1, t: bm[3] } : null;
  w.logs = d.logs ?? [];
  w.ropeLogs = d.ropeLogs ?? [];
  w.boomerangThrows = d.boomerangThrows ?? 0;
  w.totemsLit = d.totemsLit ?? 0;
  w.ropesCut = d.ropesCut ?? 0;
  w.rhinoDrops = d.rhinoDrops ?? 0;
  w.boomerangOrbs = d.boomerangOrbs ?? 0;
  w.honeyCool = d.honeyCool ?? 0;
  w.smokeCool = d.smokeCool ?? 0;
  w.smokeTimer = d.smokeTimer ?? 0;
  w.honeyCling = d.honeyCling ?? false;
  w.hornetDir = d.hornetDir ?? -1;
  w.hornetGum = d.hornetGum ?? 0;
  w.hornetBees = (d.hornetBees ?? 0) === 1;
  w.honeyShots = d.honeyShots ?? [];
  w.apiaryShots = d.apiaryShots ?? 0;
  w.apiaryPuffs = d.apiaryPuffs ?? 0;
  w.apiaryValves = d.apiaryValves ?? 0;
  w.hornetDrops = d.hornetDrops ?? 0;
  w.pressure = d.pressure ?? false;
  w.pressureCool = d.pressureCool ?? 0;
  w.jetCool = d.jetCool ?? 0;
  w.jetTimer = d.jetTimer ?? 0;
  w.steam = d.steam ?? 90;
  w.jetReady = d.jetReady ?? true;
  w.nautilusDir = d.nautilusDir ?? -1;
  w.calderaJets = d.calderaJets ?? 0;
  w.calderaValves = d.calderaValves ?? 0;
  w.coralsBroken = d.coralsBroken ?? 0;
  w.nautilusFlips = d.nautilusFlips ?? 0;
  w.lens = d.lens ?? 1;
  w.lensCool = d.lensCool ?? 0;
  w.prismCool = d.prismCool ?? 0;
  w.gargoyleDir = d.gargoyleDir ?? -1;
  w.gargoyleColor = d.gargoyleColor ?? 1;
  w.gargoyleLayers = d.gargoyleLayers ?? 1;
  w.gargoyleFlicker = d.gargoyleFlicker ?? false;
  w.prismRays = d.prismRays ?? [];
  w.lensShifts = d.lensShifts ?? 0;
  w.prismShots = d.prismShots ?? 0;
  w.prismsLit = d.prismsLit ?? 0;
  w.gargoyleDrops = d.gargoyleDrops ?? 0;
  w.flaskCool = d.flaskCool ?? 0;
  w.fizzUsed = d.fizzUsed ?? false;
  w.fizzTimer = d.fizzTimer ?? 0;
  w.alembicDir = d.alembicDir ?? -1;
  w.alembicRoom = d.alembicRoom ?? 0;
  w.flasks = d.flasks ?? [];
  w.flasksThrown = d.flasksThrown ?? 0;
  w.acidCured = d.acidCured ?? 0;
  w.cauldronsLit = d.cauldronsLit ?? 0;
  w.fizzBoosts = d.fizzBoosts ?? 0;
  w.alembicDrops = d.alembicDrops ?? 0;
  w.yarnCool = d.yarnCool ?? 0;
  w.threadTimer = d.threadTimer ?? 0;
  w.tanglePulls = d.tanglePulls ?? 0;
  w.stampCool = d.stampCool ?? 0;
  w.swapCool = d.swapCool ?? 0;
  w.nubCool = d.nubCool ?? 0;
  w.nubCharge = d.nubCharge ?? 0;
  w.nubChargeCool = d.nubChargeCool ?? 0;
  w.boneRams = d.boneRams ?? 0;
  w.stitches = d.stitches ?? 0;
  w.scarves = d.scarves ?? 0;
  w.unravels = d.unravels ?? 0;
  w.knobsPulled = d.knobsPulled ?? 0;
  w.tangleFalls = d.tangleFalls ?? 0;
  w.stampsThrown = d.stampsThrown ?? 0;
  w.swaps = d.swaps ?? 0;
  w.scalesTipped = d.scalesTipped ?? 0;
  w.frankerJams = d.frankerJams ?? 0;
  w.nubRides = d.nubRides ?? 0;
  w.nubLeaps = d.nubLeaps ?? 0;
  w.bouldersSmashed = d.bouldersSmashed ?? 0;
  w.chimesRung = d.chimesRung ?? 0;
  w.boneFalls = d.boneFalls ?? 0;
  w.tangleDir = d.tangleDir ?? 1;
  w.boneDir = d.boneDir ?? 1;
  w.stampedCritter = d.stampedCritter ?? -1;
  w.thread = d.thread ?? [];
  w.parcels = d.parcels ?? [];
  w.stampShots = d.stampShots ?? [];
  w.pebbles = d.pebbles ?? [];
  w.stampOn = d.stampOn ?? false;
  w.nubOn = d.nubOn ?? false;
  {
    // 3.41 Wonders
    const wd = d.wonder ?? [];
    w.wonder = { kind: wd[0] ?? 0, timer: wd[1] ?? 0, total: wd[2] ?? 0 };
    const wo = d.wonderOrbs ?? [];
    const orbs: RealmView['wonderOrbs'] = [];
    for (let i = 0; i + 2 < wo.length; i += 3) orbs.push({ x: wo[i], y: wo[i + 1], life: wo[i + 2] });
    w.wonderOrbs = orbs;
    const ws = d.wisp;
    w.wisp = ws && ws.length >= 4 ? { x: ws[0], y: ws[1], tx: ws[2], ty: ws[3] } : null;
    const st = d.wishStar;
    w.wishStar = st && st.length >= 4 ? { x: st[0], y: st[1], landed: st[2] > 0, life: st[3] } : null;
  }
  const sm = d.smash;
  w.smash = sm && sm.length >= 4 ? { count: sm[0], col: sm[1], row: sm[2], radius: sm[3], held: sm[4] === 1 } : null;
  w.wondersSeen = d.wondersSeen ?? 0;
  w.showerOrbs = d.showerOrbs ?? 0;
  w.wishStars = d.wishStars ?? 0;
  w.veinsBroken = d.veinsBroken ?? 0;
  w.gemsBroken = d.gemsBroken ?? 0;
  w.cold = d.cold ?? 0;
  w.starKills = d.starKills ?? 0;
  w.goldenKills = d.goldenKills ?? 0;
  w.drillBreaks = d.drillBreaks ?? 0;
  w.lastCatch = d.lastCatch ?? '';
  w.fishing = d.fishing ?? null;
  if (d.rod) applyFlags(d.rod, w.rods.length, (i, v) => (w.rods[i].charged = v));
  if (d.rodGlow) for (let i = 0; i < w.rods.length; i++) w.rods[i].glow = d.rodGlow[i] ?? 0;
  const st = d.strikes ?? [];
  w.strikes.length = st.length;
  for (let i = 0; i < st.length; i++) {
    const [x, top, bottom, warn, hit, fromBoss] = st[i];
    w.strikes[i] = { x, top, bottom, warn, hit, fromBoss: fromBoss === 1 };
  }
  if (w.introTimer > 0) w.introTimer--;
  Object.assign(w.player, d.player);
  w.player.assist = d.player.assist ?? false;
  w.player.halfHeart = d.player.halfHeart ?? false;
  w.upgrades = d.upgrades;
  w.guardian = d.guardian;

  const en = w.enemies;
  en.length = d.enemies.length;
  for (let i = 0; i < d.enemies.length; i++) {
    const [idx, kind, x, y, ew, eh, dir, hurt, state, tick, gold] = d.enemies[i];
    const golden = gold === 1;
    const e = en[i];
    if (e) {
      e.idx = idx;
      e.kind = kind;
      e.x = x;
      e.y = y;
      e.w = ew;
      e.h = eh;
      e.dir = dir;
      e.hurt = hurt;
      e.state = state;
      e.tick = tick;
      e.golden = golden;
    } else {
      en[i] = { idx, kind, x, y, w: ew, h: eh, dir, hurt, state, tick, golden };
    }
  }

  for (const [idx, taken] of d.pk) {
    const p = w.pickups[idx];
    if (p) p.taken = taken === 1;
  }
  applyFlags(d.frag, w.fragments.length, (i, v) => (w.fragments[i].taken = v));
  applyFlags(d.beac, w.beacons.length, (i, v) => (w.beacons[i].lit = v));
  applyFlags(d.shr, w.shrines.length, (i, v) => (w.shrines[i].active = v));
  applyFlags(d.chs, w.chests.length, (i, v) => (w.chests[i].opened = v));
  applyFlags(d.sec, w.secrets.length, (i, v) => (w.secrets[i].found = v));
  applyFlags(d.trd, w.trials.length, (i, v) => (w.trials[i].done = v));
  if (d.brw) applyFlags(d.brw, w.brawls.length, (i, v) => (w.brawls[i].won = v));
  w.brawlWins = d.brawlWins ?? 0;
  w.fury = d.fury ?? false;
  w.furyWins = d.furyWins ?? 0;
  w.furyTime = d.furyTime ?? 0;
  w.furyBest = d.furyBest ?? 0;
  const br = d.brawl;
  w.activeBrawl = br ? { idx: br[0], wave: br[1], timer: br[2], left: br[3], pause: br[4] } : null;
  for (let i = 0; i < w.npcs.length; i++) {
    w.npcs[i].line = d.npcLines[i] ?? 0;
    w.npcs[i].soldMask = d.sold[i] ?? 0;
  }
  w.activeTrial = d.trial ? { idx: d.trial[0], timer: d.trial[1], mask: d.trial[2] } : null;

  w.projectiles = d.proj.map(([id, kind, x, y, color, life, maxLife, radius, vx]) => ({
    id,
    kind,
    x,
    y,
    color,
    life,
    maxLife,
    radius,
    vx,
  }));

  stepFx(w);
  for (const [k, x, y, c, n] of d.fx) spawnFx(w, k, x, y, c, n);
  for (const [x, y, c, text] of d.ft) spawnText(w, x, y, c, text);

  if (d.dt.length > 0) {
    for (const [c, r, t] of d.dt) w.tiles[r * w.cols + c] = t;
    w.tileVersion++;
  }
  for (const [c, r, p] of d.dp) w.paint[r * w.cols + c] = p;
  if (d.de.length > 0) {
    for (const idx of d.de) w.explored[idx] = 1;
    w.exploredVersion++;
  }
}

export function createRealmSession(levelIndex: number, engine: EngineBackend, saveData?: string | null): RealmSession {
  const idx = ((levelIndex % REALM_METAS.length) + REALM_METAS.length) % REALM_METAS.length;
  const handle = engine.create(idx);
  let loaded = false;
  let baseTiles: Uint8Array | undefined;
  if (saveData) {
    try {
      // El mapa original, antes de aplicar la partida: el fondo se calcula con él
      baseTiles = decodeTiles((JSON.parse(engine.snapshot(handle)) as Snapshot).tiles);
      loaded = engine.load(handle, saveData);
    } catch {
      loaded = false;
    }
  }
  const snap = JSON.parse(engine.snapshot(handle)) as Snapshot;
  const world = buildView(snap, engine.kind);
  if (loaded && baseTiles && baseTiles.length === world.tiles.length) world.baseTiles = baseTiles;
  // Primer paso para tener jugador/cámara listos antes del primer render
  applyDelta(world, JSON.parse(engine.step(handle, 0, 640, 360)) as StepDelta);
  return { world, handle, engine, alive: true, loaded };
}

/** Saved game text of the current run (null if the engine can't). 3.49: also
 *  on the clear screen: it loads back at the open portal, not cleared. */
export function saveRealmSession(session: RealmSession): string | null {
  if (!session.alive) return null;
  try {
    return session.engine.save(session.handle);
  } catch {
    return null;
  }
}

export function destroyRealmSession(session: RealmSession | null): void {
  if (!session || !session.alive) return;
  session.alive = false;
  try {
    session.engine.destroy(session.handle);
  } catch {
    // Ignorar errores al liberar
  }
}

export function teleportRealmSession(session: RealmSession, shrineIndex: number): boolean {
  if (!session.alive) return false;
  return session.engine.teleport(session.handle, shrineIndex);
}

export function stepRealmSession(session: RealmSession, input: InputState, viewW: number, viewH: number, assist = false): GameEvent[] {
  if (!session.alive) return [];
  let bits = packInputBits(input, assist);
  if (session.rebuild) {
    bits |= 2048;
    session.rebuild = false;
  }
  const raw = session.engine.step(session.handle, bits, viewW, viewH);
  const d = JSON.parse(raw) as StepDelta;
  if (typeof d.frame !== 'number') return [];
  applyDelta(session.world, d);
  return d.events;
}

export function fragmentsCollected(w: RealmView): number {
  let n = 0;
  for (const f of w.fragments) if (f.taken) n++;
  for (const b of w.beacons) if (b.lit) n++;
  for (const r of w.rods) if (r.charged && !r.arena) n++;
  return n;
}

/** 3.32: gives the engine the houses' layout the player keeps (it survives
 *  clearing a realm; 3.33: the engine takes only its realm's lines and the
 *  furniture owned) and the progress that unlocks furniture:
 *  [guardians beaten, fish caught, chests opened, achievements]. */
export function applyHomeData(session: RealmSession, layout: string | undefined, prog: [number, number, number, number]): boolean {
  if (!session.alive || !session.world.home) return false;
  const p = prog.map((n) => Math.max(0, Math.floor(Number(n) || 0))).join(',');
  try {
    return session.engine.load(session.handle, `homeonly=1\nhomeprog=${p}\n${layout ?? ''}`);
  } catch {
    return false;
  }
}

/** 3.32: the progress numbers that unlock furniture, from the saved stats */
export function homeProgress(stats: { bosses?: number; fish?: number; chests?: number } | undefined, achievements: number): [number, number, number, number] {
  return [stats?.bosses ?? 0, stats?.fish ?? 0, stats?.chests ?? 0, achievements];
}
