// ============================================================================
// Logros: se evalúan en el cliente a partir de la vista del mundo y se guardan
// en el progreso. Los contadores acumulados suman sólo lo nuevo de cada sesión
// (así continuar una partida guardada no cuenta dos veces lo mismo).
// ============================================================================

import { BEASTS, onScreen, recordBestiary, speciesSeen, totalKills, type BeastInfo } from './bestiary';
import { realmMedal } from './medals';
import { fragmentsCollected } from './realmBridge';
import { REALM_COUNT, T, type PlayerStats, type RealmRecord, type RealmView, type SaveProgress } from './types';

export interface AchievementDef {
  id: string;
  title: string;
  desc: string;
}

export const ACHIEVEMENTS: AchievementDef[] = [
  { id: 'primer_cofre', title: 'Treasure!', desc: 'Open your first chest' },
  { id: 'cazatesoros', title: 'Treasure Hunter', desc: 'Open 15 chests' },
  { id: 'arquitecto', title: 'Architect', desc: 'Build 50 blocks' },
  { id: 'cliente', title: 'Regular Customer', desc: 'Buy 5 things in the shops' },
  { id: 'samaritano', title: 'Good Samaritan', desc: 'Finish a villager\'s quest' },
  { id: 'heroe', title: 'Village Hero', desc: 'Finish 3 villager quests' },
  { id: 'explorador', title: 'Explorer', desc: 'Explore 50% of a realm' },
  { id: 'coleccionista', title: 'Collector', desc: 'Gather all 5 relics in a realm' },
  { id: 'ojo_halcon', title: 'Hawk Eye', desc: 'Find every secret in a realm' },
  { id: 'imparable', title: 'Unstoppable', desc: 'Reach a x5 combo' },
  { id: 'matagigantes', title: 'Giant Slayer', desc: 'Defeat a guardian' },
  { id: 'leyenda', title: 'Legend of the Realms', desc: `Finish all ${REALM_COUNT} realms` },
  { id: 'rico', title: 'Deep Pockets', desc: 'Carry 300 orbs at once' },
  { id: 'contrarreloj', title: 'Against the Clock', desc: 'Beat a ring challenge' },
  { id: 'abismo', title: 'Rock Bottom', desc: 'Touch the bottom of the Abyssal Trench' },
  { id: 'estrellas', title: 'Under the Stars', desc: 'Explore Deep Roots at night' },
  { id: 'fragmentos', title: 'Puzzle Master', desc: 'Gather all 6 goals in a realm' },
  { id: 'sobreviviente', title: 'Heart of Iron', desc: 'Reach 10 hearts' },
  { id: 'pescador', title: 'Angler\'s Patience', desc: 'Catch 10 fish' },
  { id: 'pez_dorado', title: 'Golden Fish!', desc: 'Catch a golden fish' },
  { id: 'tarzan', title: 'Vine Swinger', desc: 'Use the hook 50 times' },
  { id: 'cazaestrellas', title: 'Star Catcher', desc: 'Catch 20 shooting stars' },
  { id: 'pararrayos', title: 'Lightning Tamer', desc: 'Charge all 6 lightning rods in the Peaks' },
  { id: 'cronos', title: 'Time Lord', desc: 'Stop time 25 times' },
  { id: 'eco', title: 'Team Echo', desc: 'Your echo holds 5 gates open' },
  { id: 'relojero', title: 'Final Tick-Tock', desc: 'Defeat the Grand Clockmaker' },
  { id: 'pianista', title: 'Pianist', desc: 'Play 60 notes on the giant keyboard' },
  { id: 'campanero', title: 'Bell Ringer', desc: 'Ring all 6 bells of the Symphony' },
  { id: 'maestro', title: 'Bravo, Maestro!', desc: 'Defeat the Symphonic Maestro' },
  { id: 'rompehielos', title: 'Ice Builder', desc: 'Freeze 80 water tiles' },
  { id: 'fogatero', title: 'Firestarter', desc: 'Light all 6 braziers of the Glacier' },
  { id: 'yeti', title: 'Legend Hunter', desc: 'Defeat the Glacial Yeti' },
  { id: 'volcan', title: 'Volcanic Heart', desc: 'Cast 30 Eruptions in the Magma Forge' },
  { id: 'derribo', title: 'High Takedown', desc: 'Topple the Magma Colossus in mid-jump' },
  { id: 'coloso', title: 'Forger of Legends', desc: 'Defeat the Magma Colossus' },
  { id: 'otro_lado', title: 'Through the Looking Glass', desc: 'Go through a mirror in the Palace of Mirrors' },
  { id: 'azogue', title: 'Quicksilver Traveler', desc: 'Go through 50 mirrors' },
  { id: 'luz_devuelta', title: 'Light Returned', desc: 'Reflect 10 enemy beams through your mirrors' },
  { id: 'arlequin', title: 'Shattered Glass', desc: 'Defeat the Glass Harlequin' },
  { id: 'en_pompa', title: 'Foam Passenger', desc: 'Ride on a bubble' },
  { id: 'atrapapompas', title: 'Bubble Trapper', desc: 'Trap 30 enemies in bubbles' },
  { id: 'plop', title: 'Pop, Pop!', desc: 'Pop 10 bubbles with an enemy inside in R-10' },
  { id: 'ballena', title: 'Foam Rider', desc: 'Defeat the Foam Whale' },
  { id: 'farolero', title: 'Lamplighter', desc: 'Throw 40 lanterns in the Lantern Woods' },
  { id: 'sin_sombras', title: 'No Shadows', desc: 'Defeat 15 Gloomlings by shining light on them' },
  { id: 'puente_luz', title: 'Path of Light', desc: 'Walk on a lit bridge of light' },
  { id: 'buho', title: 'End of the Eclipse', desc: 'Defeat the Eclipse Owl' },
  { id: 'ratonera', title: 'Mouse-Sized', desc: 'Go through a mouse hole while tiny' },
  { id: 'migas', title: 'Only Crumbs Left', desc: 'Smash 40 giant cookies' },
  { id: 'pisadas', title: 'Giant Footsteps', desc: 'Crush 30 brambles or bugs while giant' },
  { id: 'escarabajo', title: 'Belly Up', desc: 'Defeat the Armored Beetle' },
  { id: 'al_reves', title: 'Upside Down', desc: 'Walk on the ceiling with flipped gravity' },
  { id: 'volteretas', title: 'Star Flips', desc: 'Flip 25 enemies with shooting stars' },
  { id: 'meteoritos', title: 'Meteor Shower', desc: 'Break 15 meteor rocks with a hard landing' },
  { id: 'cometa', title: 'Comet Snuffed', desc: 'Defeat the Wandering Comet' },
  { id: 'bolsillos', title: 'Paper Pockets', desc: 'Carry 3 sheets of paper at once' },
  { id: 'tijeretazo', title: 'Snip Snip', desc: 'Cut 30 sheets of paper with the scissors' },
  { id: 'origamista', title: 'Origami Hunter', desc: 'Cut 15 origamis with the scissors' },
  { id: 'monarca', title: 'Origami Unfolded', desc: 'Defeat the Monarch Crane' },
  { id: 'saco_lleno', title: 'Full Sack', desc: 'Carry 5 handfuls of sand at once' },
  { id: 'excavador', title: 'Dune Digger', desc: 'Dig 60 handfuls of loose sand with the shovel' },
  { id: 'sepulturero', title: 'Under the Sand', desc: 'Bury 10 bugs by pouring sand on them' },
  { id: 'escorpion', title: 'Clock Stopped', desc: 'Defeat the Hourglass Scorpion' },
  { id: 'cuenta_ovejas', title: 'Counting Sheep', desc: 'Put 25 bugs to sleep with the lullaby' },
  { id: 'despegue', title: 'Dream Takeoff', desc: 'Fly off 10 times from a sleeping bug' },
  { id: 'jardin_suenos', title: 'Garden of Dreams', desc: 'Turn 40 nightmare thorns into flowers' },
  { id: 'insomne', title: 'Sweet Dreams', desc: 'Defeat the Insomniac' },
  { id: 'bala_humana', title: 'Human Cannonball', desc: 'Fly 5 times from a mortar' },
  { id: 'polvorin', title: 'Powder Keg', desc: 'Blow up 40 powder crates' },
  { id: 'palmeras', title: 'Sky of Sparklers', desc: 'Launch 30 rockets' },
  { id: 'fenix', title: 'Phoenix Snuffed', desc: 'Defeat the Powder Phoenix' },
  { id: 'cambio_de_via', title: 'Switching Tracks', desc: 'Jump 15 times off an uphill switch' },
  { id: 'carbonero', title: 'Coal Breaker', desc: 'Break 4 coal walls with the mine cart' },
  { id: 'arrollador', title: 'Coming Through!', desc: 'Run over 10 bugs with the mine cart' },
  { id: 'expreso', title: 'End of the Line', desc: 'Defeat the Iron Express' },
  { id: 'mareas', title: 'Moon Puller', desc: 'Change the tide 30 times' },
  { id: 'balsero', title: 'Raft Rider', desc: 'Rise 40 rows riding rafts on the tide' },
  { id: 'buzo_almejas', title: 'Clam Diver', desc: 'Swim through 5 open giant clams' },
  { id: 'campanacha', title: 'Silent Bell', desc: 'Defeat the Bellshell King' },
  { id: 'rueda_anio', title: 'Wheel of the Year', desc: 'Change the season 40 times' },
  { id: 'hojarasca', title: 'Leaf Leaper', desc: 'Bounce on autumn leaf piles 25 times' },
  { id: 'patinador', title: 'Ice Skater', desc: 'Skate across frozen ponds for a good while' },
  { id: 'ciervo', title: 'Antlers at Rest', desc: 'Defeat the Elder Stag' },
  { id: 'bola_nieve', title: 'Globe Shaker', desc: 'Tilt the snow globe 40 times' },
  { id: 'reparto', title: 'Special Delivery', desc: 'Slide gift boxes 300 cells in total' },
  { id: 'envueltos', title: 'Gift-Wrapped', desc: 'Squash 8 critters with sliding gifts' },
  { id: 'golem', title: 'Half-Baked', desc: 'Defeat the Gingerbread Golem' },
  { id: 'jardinero', title: 'Green Thumb', desc: 'Water the bamboo 40 times' },
  { id: 'talador', title: 'Timber!', desc: 'Fell 15 stalks of bamboo' },
  { id: 'ascensor', title: 'Going Up', desc: 'Ride growing bamboo up 30 rows in the Bamboo Peaks' },
  { id: 'mantis', title: 'Toppled Jade', desc: 'Defeat the Jade Mantis' },
  { id: 'fantasma', title: 'Out of Body', desc: 'Turn into a ghost 40 times' },
  { id: 'poseido', title: 'Borrowed Bodies', desc: 'Possess 20 suits of armor or bats' },
  { id: 'susto', title: 'Boo!', desc: 'Spook 10 sheet specters as a ghost in the Haunted Manor' },
  { id: 'duque', title: 'Last Waltz', desc: 'Defeat the Phantom Duke' },
  { id: 'rebobinar', title: 'Rewind!', desc: 'Rewind 40 things or critters with the hourglass' },
  { id: 'milenios', title: 'Ancient History', desc: 'Age 40 things or critters with the hourglass' },
  { id: 'milenario', title: 'Old Growth', desc: 'Grow 10 ancient trees in the Temple of Ages' },
  { id: 'esfinge', title: 'Riddle Solved', desc: 'Defeat the Eon Sphinx' },
  { id: 'parpadeo', title: 'Forty Winks', desc: 'Blink 100 times between the dream and the waking world' },
  { id: 'puerta', title: 'Door to Door', desc: 'Step through the memory door 25 times' },
  { id: 'lucecita', title: 'Night Light', desc: 'Beat 15 dream critters in the Pastel Reverie' },
  { id: 'televisor', title: 'Off the Air', desc: 'Defeat the Dreaming Set' },
  { id: 'interruptor', title: 'Lights Out', desc: 'Flip the light switch 100 times' },
  { id: 'tiza', title: 'Chalk It Up', desc: 'Draw 40 chalk marks on the walls' },
  { id: 'costura', title: 'Hidden Seams', desc: 'Open the 3 seams of the Humming Halls' },
  { id: 'fluorescente', title: 'Burnt Out', desc: 'Defeat Old Flicker' },
  { id: 'sonador', title: 'Lucid', desc: 'Find the 8 oddities of the Pastel Reverie' },
  { id: 'inquilino', title: 'Good Neighbor', desc: 'Find the 8 oddities of the Humming Halls' },
  { id: 'pegar', title: 'Ctrl+V', desc: 'Paste 50 data blocks' },
  { id: 'byte_pesado', title: 'Heavy Data', desc: 'Crush a critter with a heavy byte' },
  { id: 'checksum', title: 'Clean Checksum', desc: 'Restore every shard of the Fragmented Sprite without getting hit' },
  { id: 'menu_debug', title: 'Developer Mode', desc: 'Find the hidden debug menu in the Corrupted Cartridge' },
  { id: 'escaleras', title: 'Going Up, Going Down', desc: 'Flip the escalators 100 times' },
  { id: 'carrito', title: 'Aisle Bowling', desc: 'Bowl over 10 critters with your rolling shopping cart' },
  { id: 'busto_aereo', title: 'Never Touched the Floor', desc: 'Beat the Marble Bust without setting foot on the floor of the Fountain Court' },
  { id: 'tienda_oculta', title: 'Closed for Renovation', desc: 'Find the hidden store in the Dusk Plaza' },
  { id: 'bombin', title: 'Pump It Up', desc: 'Pump air into inflatables 200 times' },
  { id: 'triple_rebote', title: 'Bounce, Bounce, Bounce', desc: 'Bounce off a taut dome 3 times in a row without landing' },
  { id: 'globos_pinchados', title: 'Pop Goes the Hound', desc: 'Pop 20 Balloon Hounds' },
  { id: 'caseta_premios', title: 'Everybody Wins', desc: 'Find the hidden prize booth in the Bounce Fair' },
  { id: 'aleteo', title: 'Flipper Frenzy', desc: 'Swing the flippers 300 times' },
  { id: 'tiro_al_cielo', title: 'Sky Shot', desc: 'Rise 12 rows in a single flipper launch' },
  { id: 'banco_completo', title: 'Clean Sweep', desc: 'Knock down every bank of drop targets in Flipper Heights' },
  { id: 'carril_bonus', title: 'Bonus Round', desc: 'Find the hidden bonus lane in Flipper Heights' },
  { id: 'veleta', title: 'Weathervane', desc: 'Turn the wind 40 times' },
  { id: 'termica', title: 'Thermal Rider', desc: 'Ride 25 updrafts with the pinwheel glider' },
  { id: 'contraviento', title: 'Headwind', desc: 'Stop 10 charging rams with a headwind in the Windmill Highlands' },
  { id: 'volantin', title: 'Cut the String', desc: 'Defeat the Tempest Kite' },
  { id: 'maravillado', title: 'Wonderstruck', desc: 'Witness 10 wonders in your travels' },
  { id: 'lluvia_dorada', title: 'Golden Rain', desc: 'Catch 100 orbs from Orb Showers' },
  { id: 'deseo_cumplido', title: 'Make a Wish', desc: 'Catch a Wishing Star before it fades' },
  { id: 'tramoyista', title: 'Stagehand', desc: 'Switch the stage lamps 50 times' },
  { id: 'hilos_flojos', title: 'Slack Strings', desc: 'Make the Grand Marionette slump in the shadows 6 times' },
  { id: 'telon', title: 'Curtain Call', desc: 'Defeat the Grand Marionette' },
  { id: 'engranaje', title: 'Cogwheel', desc: 'Turn the gears 60 times' },
  { id: 'atasco', title: 'Spanner in the Works', desc: 'Jam a gear arm 25 times' },
  { id: 'chatarra', title: 'Scrap Metal', desc: 'Defeat the Brass Colossus' },
  { id: 'vuelve', title: 'It Always Comes Back', desc: 'Throw the boomerang 80 times' },
  { id: 'recogedor', title: 'Fetch!', desc: 'Let the boomerang fetch 50 orbs' },
  { id: 'estampida', title: 'Stampede Stopper', desc: 'Defeat the Thunder Rhino' },
  { id: 'mielero', title: 'Sweet Shot', desc: 'Shoot 40 honey globs in the Honeycomb Apiary' },
  { id: 'ahumador', title: 'Calm the Swarm', desc: 'Puff the beeswax smoker 20 times' },
  { id: 'avispon', title: 'Royal Sting', desc: 'Defeat the Royal Hornet' },
  { id: 'chorro_termal', title: 'Jet Stream', desc: 'Dash 40 times with the Thermal Jet' },
  { id: 'rompecoral', title: 'Reef Breaker', desc: 'Shatter 15 brittle coral walls' },
  { id: 'nautilo', title: 'Under Pressure', desc: 'Defeat the Steam Nautilus' },
  { id: 'cambia_lente', title: 'Spectrum Shifter', desc: 'Cycle the stained-glass lens 40 times' },
  { id: 'farero_prisma', title: 'Light Keeper', desc: 'Light 4 prism locks in the Prism Citadel' },
  { id: 'gargola', title: 'Shattered Spire', desc: 'Defeat the Prism Gargoyle' },
  { id: 'salinero', title: 'Salt Maker', desc: 'Crystallize 20 acid pools with Transmute Flasks' },
  { id: 'burbuja_alquimica', title: 'Effervescent', desc: 'Leap 30 times with the Fizz Boost' },
  { id: 'alambique', title: 'Master Alchemist', desc: 'Defeat the Grand Alembic' },
  { id: 'punto_derecho', title: 'Purl Diver', desc: 'Knit 200 stitches in Yarnwick' },
  { id: 'hilo_suelto', title: 'Loose Ends', desc: 'Unravel a wall and pull a thread knob in Yarnwick' },
  { id: 'rey_ovillo', title: 'The King Unravels', desc: 'Defeat King Tangle' },
  { id: 'correo_urgente', title: 'Special Delivery', desc: 'Trade places 50 times with your stamp' },
  { id: 'peso_justo', title: 'Postage Due', desc: 'Tip 3 scales with a parcel' },
  { id: 'franqueadora', title: 'Return to Sender', desc: 'Defeat the Grand Franker' },
  { id: 'salto_nub', title: 'Best Friends', desc: 'Leap 40 times off Nub' },
  { id: 'rompepiedras', title: 'Bulldozer', desc: 'Smash 6 boulders with Nub' },
  { id: 'viejo_hueso', title: 'Bone to Pick', desc: 'Defeat Old Bonehorn' },
  { id: 'prisma', title: 'Unstoppable Rainbow', desc: 'Run over 10 enemies with the Prism Star' },
  { id: 'fiebre_oro', title: 'Gold Rush', desc: 'Defeat 10 golden enemies' },
  { id: 'gladiador', title: 'Gladiator', desc: 'Beat a Combat Challenge' },
  { id: 'veterano', title: 'Arena Veteran', desc: 'Beat 10 Combat Challenges' },
  { id: 'topo', title: 'Unstoppable Mole', desc: 'Break 150 blocks with the Super Drill' },
  { id: 'buscavetas', title: 'Vein Seeker', desc: 'Break 40 veins across the realms' },
  { id: 'joyero', title: 'Jeweler', desc: 'Break 20 gem veins' },
  { id: 'turbotaladro', title: 'Double Drilling', desc: 'Find the Turbo Drill in a Vein Cave' },
  { id: 'furia', title: 'Fury Tamed', desc: 'Win a guardian\'s fury rematch (ring its gong)' },
  { id: 'domador', title: 'Fury Tamer', desc: 'Win the fury rematch in 6 realms' },
  { id: 'sin_miedo', title: 'Fearless', desc: `Win the fury rematch in all ${REALM_COUNT} realms` },
  { id: 'hogar_dulce', title: 'Home Sweet Home', desc: 'Fill every spot of a house' },
  { id: 'naturalista', title: 'Naturalist', desc: 'Discover 20 Bestiary species' },
  { id: 'enciclopedia', title: 'Living Encyclopedia', desc: `Discover all ${BEASTS.length} Bestiary species` },
  { id: 'gran_cazador', title: 'Big Game Hunter', desc: 'Defeat 500 enemies (Bestiary count)' },
  { id: 'perfeccionista', title: 'Perfectionist', desc: 'Win the gold medal in a realm' },
  { id: 'leyenda_dorada', title: 'Golden Legend', desc: `Win the gold medal in all ${REALM_COUNT} realms` },
];

function popcount(n: number): number {
  let c = 0;
  while (n) {
    c += n & 1;
    n >>>= 1;
  }
  return c;
}

interface Snapshot {
  chests: number;
  blocks: number;
  buys: number;
  questDone: boolean;
  bossDown: boolean;
  rings: number;
  fish: number;
  goldenFish: number;
  stars: number;
  hooks: number;
  freezes: number;
  echoOpens: number;
  pianoNotes: number;
  frozen: number;
  eruptions: number;
  starKills: number;
  goldenKills: number;
  brawls: number;
  drills: number;
  veins: number;
  gems: number;
  warps: number;
  reflects: number;
  traps: number;
  rides: number;
  faroles: number;
  shades: number;
  cookies: number;
  crushes: number;
  flipped: number;
  meteors: number;
  papers: number;
  origami: number;
  sandDug: number;
  buried: number;
  sleeps: number;
  launches: number;
  powder: number;
  cannonLaunches: number;
  rockets: number;
  coal: number;
  switches: number;
  tides: number;
  rafts: number;
  seasons: number;
  leaves: number;
  tilts: number;
  gifts: number;
  waters: number;
  cuts: number;
  ghosts: number;
  possessions: number;
  rewinds: number;
  ages: number;
  blinks: number;
  doorTrips: number;
  lightFlips: number;
  chalkStrokes: number;
  pastes: number;
  byteCrushes: number;
  escFlips: number;
  cartKnocks: number;
  fairPumps: number;
  houndPops: number;
  flips: number;
  bumperPops: number;
  winds: number;
  updrafts: number;
  wonders: number;
  showerOrbs: number;
  wishStars: number;
  lamps: number;
  gearTurns: number;
  gearJams: number;
  throws: number;
  fetched: number;
  honeyShots: number;
  smokePuffs: number;
  thermalJets: number;
  coralsBroken: number;
  lensShifts: number;
  prismsLit: number;
  acidCured: number;
  fizzBoosts: number;
  stitches: number;
  swaps: number;
  scalesTipped: number;
  nubLeaps: number;
  bouldersSmashed: number;
}

/** R-11: ¿el jugador está parado sobre un puente de luz encendido? */
function onLight(w: RealmView): boolean {
  const p = w.player;
  const r = Math.floor((p.y + p.h + 2) / 32);
  for (const x of [p.x + 2, p.x + p.w - 2]) {
    const c = Math.floor(x / 32);
    if (c >= 0 && c < w.cols && r >= 0 && r < w.rows && w.tiles[r * w.cols + c] === T.LUMEN) return true;
  }
  return false;
}

/** R-12: ¿el jugador diminuto está dentro de una ratonera? */
function inMouseHole(w: RealmView): boolean {
  if (w.sizeState >= 0) return false;
  const p = w.player;
  const c = Math.floor((p.x + p.w / 2) / 32);
  const r = Math.floor((p.y + p.h / 2) / 32);
  return c >= 0 && c < w.cols && r >= 0 && r < w.rows && w.tiles[r * w.cols + c] === T.RATONERA;
}

/** 3.32: every floor and wall spot of a house (3.33: of any realm) holds furniture you own */
function homeFull(w: RealmView): boolean {
  const h = w.home;
  if (!h) return false;
  return h.layout.some((l, i) => l.floor.every((id) => id > 0) && l.wall.every((id) => id > 0) && h.ghosts[i] === 0);
}

function snap(w: RealmView): Snapshot {
  return {
    chests: w.chestsOpened,
    blocks: w.blocksPlaced,
    buys: w.npcs.reduce((a, n) => a + popcount(n.soldMask), 0),
    questDone: w.questState === 3,
    // 3.16: durante la revancha el guardián ya estaba vencido (no cuenta doble)
    bossDown: w.guardian?.defeated === true || w.fury,
    rings: w.trials.filter((t) => t.done).length,
    fish: w.fishCaught,
    goldenFish: w.goldenFish,
    stars: w.starsCaught,
    hooks: w.hooksUsed,
    freezes: w.freezesUsed,
    echoOpens: w.echoOpens,
    pianoNotes: w.pianoNotes,
    frozen: w.frozenMade,
    eruptions: w.eruptions,
    starKills: w.starKills,
    goldenKills: w.goldenKills,
    brawls: w.brawlWins,
    drills: w.drillBreaks,
    veins: w.veinsBroken,
    gems: w.gemsBroken,
    warps: w.warps,
    reflects: w.reflects,
    traps: w.traps,
    rides: w.rides,
    faroles: w.farolesThrown,
    shades: w.shadesLit,
    cookies: w.cookiesBroken ?? 0,
    crushes: w.giantCrushes ?? 0,
    flipped: w.enemiesFlipped ?? 0,
    meteors: w.meteorsBroken ?? 0,
    papers: w.papersCut ?? 0,
    origami: w.origamiCut ?? 0,
    sandDug: w.sandDug ?? 0,
    buried: w.sandBuried ?? 0,
    sleeps: w.dreamSleeps ?? 0,
    launches: w.dreamLaunches ?? 0,
    powder: w.powderBlown ?? 0,
    cannonLaunches: w.mortarLaunches ?? 0,
    rockets: w.rocketsFired ?? 0,
    coal: w.coalSmashed ?? 0,
    switches: w.switchJumps ?? 0,
    tides: w.tideShifts ?? 0,
    rafts: w.raftLifts ?? 0,
    seasons: w.seasonShifts ?? 0,
    leaves: w.leafBounces ?? 0,
    tilts: w.tiltShifts ?? 0,
    gifts: w.giftSlides ?? 0,
    waters: w.bambooWaters ?? 0,
    cuts: w.bambooCuts ?? 0,
    ghosts: w.ghostShifts ?? 0,
    possessions: w.possessions ?? 0,
    rewinds: w.timeRewinds ?? 0,
    ages: w.timeAges ?? 0,
    blinks: w.blinks ?? 0,
    doorTrips: w.doorTrips ?? 0,
    lightFlips: w.switchesFlipped ?? 0,
    chalkStrokes: w.chalkDrawn ?? 0,
    pastes: w.blocksPasted ?? 0,
    byteCrushes: w.heavyCrushes ?? 0,
    escFlips: w.plazaFlips ?? 0,
    cartKnocks: w.cartKnocks ?? 0,
    fairPumps: w.fairPumps ?? 0,
    houndPops: w.houndPops ?? 0,
    flips: w.flips ?? 0,
    bumperPops: w.bumperPops ?? 0,
    winds: w.windTurns ?? 0,
    updrafts: w.updraftRides ?? 0,
    wonders: w.wondersSeen ?? 0,
    showerOrbs: w.showerOrbs ?? 0,
    wishStars: w.wishStars ?? 0,
    lamps: w.lampTurns ?? 0,
    gearTurns: w.rotorTurns ?? 0,
    gearJams: w.rotorJams ?? 0,
    throws: w.boomerangThrows ?? 0,
    fetched: w.boomerangOrbs ?? 0,
    honeyShots: w.apiaryShots ?? 0,
    smokePuffs: w.apiaryPuffs ?? 0,
    thermalJets: w.calderaJets ?? 0,
    coralsBroken: w.coralsBroken ?? 0,
    lensShifts: w.lensShifts ?? 0,
    prismsLit: w.prismsLit ?? 0,
    acidCured: w.acidCured ?? 0,
    fizzBoosts: w.fizzBoosts ?? 0,
    stitches: w.stitches ?? 0,
    swaps: w.swaps ?? 0,
    scalesTipped: w.scalesTipped ?? 0,
    nubLeaps: w.nubLeaps ?? 0,
    bouldersSmashed: w.bouldersSmashed ?? 0,
  };
}

export class AchievementTracker {
  private base: Snapshot | null = null;
  private world: RealmView | null = null;
  /** 3.19: derrotas avisadas por el motor desde la última revisión */
  private kills: { kind: string; golden: boolean }[] = [];

  noteKill(kind: string, golden: boolean): void {
    if (this.kills.length < 500) this.kills.push({ kind, golden });
  }

  /** Llamar al iniciar/continuar un reino: fija la línea base de la sesión. */
  begin(w: RealmView): void {
    this.world = w;
    this.base = snap(w);
  }

  /**
   * Suma lo nuevo al progreso y devuelve los logros recién desbloqueados.
   * No muta `prog`: devuelve el progreso actualizado (o el mismo si no cambió).
   */
  update(
    w: RealmView,
    progIn: SaveProgress,
    viewW = 700,
    viewH = 360
  ): { progress: SaveProgress; unlocked: AchievementDef[]; medal: number | null; discovered: BeastInfo[] } {
    if (this.world !== w || !this.base) this.begin(w);
    const now = snap(w);
    const b = this.base!;
    // 3.19: Bestiario (especies en pantalla y derrotas avisadas por el motor)
    const seen = w.enemies.filter((e) => onScreen(w, e, viewW, viewH)).map((e) => e.kind);
    const bes = recordBestiary(progIn, seen, this.kills);
    this.kills = [];
    const prog = bes.progress;
    const discovered = bes.discovered;
    const stats: PlayerStats = { ...prog.stats };
    let changed = prog !== progIn;
    const add = (k: keyof PlayerStats, d: number) => {
      if (d > 0) {
        stats[k] += d;
        changed = true;
      }
    };
    add('chests', now.chests - b.chests);
    add('blocks', now.blocks - b.blocks);
    add('buys', now.buys - b.buys);
    add('rings', now.rings - b.rings);
    add('fish', now.fish - b.fish);
    add('goldenFish', now.goldenFish - b.goldenFish);
    add('stars', now.stars - b.stars);
    add('hooks', now.hooks - b.hooks);
    add('freezes', now.freezes - b.freezes);
    add('echoOpens', now.echoOpens - b.echoOpens);
    add('pianoNotes', now.pianoNotes - b.pianoNotes);
    add('frozen', now.frozen - b.frozen);
    add('eruptions', now.eruptions - b.eruptions);
    add('starKills', now.starKills - b.starKills);
    add('goldenKills', now.goldenKills - b.goldenKills);
    add('brawls', now.brawls - b.brawls);
    add('drills', now.drills - b.drills);
    add('veins', now.veins - b.veins);
    add('gems', now.gems - b.gems);
    add('warps', now.warps - b.warps);
    add('reflects', now.reflects - b.reflects);
    add('traps', now.traps - b.traps);
    add('rides', now.rides - b.rides);
    add('faroles', now.faroles - b.faroles);
    add('shades', now.shades - b.shades);
    add('cookies', now.cookies - b.cookies);
    add('crushes', now.crushes - b.crushes);
    add('flipped', now.flipped - b.flipped);
    add('meteors', now.meteors - b.meteors);
    add('papers', now.papers - b.papers);
    add('origami', now.origami - b.origami);
    add('sandDug', now.sandDug - b.sandDug);
    add('buried', now.buried - b.buried);
    add('sleeps', now.sleeps - b.sleeps);
    add('launches', now.launches - b.launches);
    add('powder', now.powder - b.powder);
    add('cannonLaunches', now.cannonLaunches - b.cannonLaunches);
    add('coal', now.coal - b.coal);
    add('switches', now.switches - b.switches);
    add('tides', now.tides - b.tides);
    add('rafts', now.rafts - b.rafts);
    add('seasons', now.seasons - b.seasons);
    add('leaves', now.leaves - b.leaves);
    add('tilts', now.tilts - b.tilts);
    add('gifts', now.gifts - b.gifts);
    add('waters', now.waters - b.waters);
    add('cuts', now.cuts - b.cuts);
    add('ghosts', now.ghosts - b.ghosts);
    add('possessions', now.possessions - b.possessions);
    add('rewinds', now.rewinds - b.rewinds);
    add('ages', now.ages - b.ages);
    add('blinks', now.blinks - b.blinks);
    add('doorTrips', now.doorTrips - b.doorTrips);
    add('lightFlips', now.lightFlips - b.lightFlips);
    add('chalkStrokes', now.chalkStrokes - b.chalkStrokes);
    add('pastes', now.pastes - b.pastes);
    add('byteCrushes', now.byteCrushes - b.byteCrushes);
    add('escFlips', now.escFlips - b.escFlips);
    add('cartKnocks', now.cartKnocks - b.cartKnocks);
    add('fairPumps', now.fairPumps - b.fairPumps);
    add('houndPops', now.houndPops - b.houndPops);
    add('flips', now.flips - b.flips);
    add('bumperPops', now.bumperPops - b.bumperPops);
    add('winds', now.winds - b.winds);
    add('updrafts', now.updrafts - b.updrafts);
    add('wonders', now.wonders - b.wonders);
    add('showerOrbs', now.showerOrbs - b.showerOrbs);
    add('wishStars', now.wishStars - b.wishStars);
    add('lamps', now.lamps - b.lamps);
    add('gearTurns', now.gearTurns - b.gearTurns);
    add('gearJams', now.gearJams - b.gearJams);
    add('throws', now.throws - b.throws);
    add('fetched', now.fetched - b.fetched);
    add('honeyShots', now.honeyShots - b.honeyShots);
    add('smokePuffs', now.smokePuffs - b.smokePuffs);
    add('thermalJets', now.thermalJets - b.thermalJets);
    add('coralsBroken', now.coralsBroken - b.coralsBroken);
    add('lensShifts', now.lensShifts - b.lensShifts);
    add('prismsLit', now.prismsLit - b.prismsLit);
    add('acidCured', now.acidCured - b.acidCured);
    add('fizzBoosts', now.fizzBoosts - b.fizzBoosts);
    add('stitches', now.stitches - b.stitches);
    add('swaps', now.swaps - b.swaps);
    add('scalesTipped', now.scalesTipped - b.scalesTipped);
    add('nubLeaps', now.nubLeaps - b.nubLeaps);
    add('bouldersSmashed', now.bouldersSmashed - b.bouldersSmashed);
    if (now.questDone && !b.questDone) add('quests', 1);
    if (now.bossDown && !b.bossDown) add('bosses', 1);
    this.base = now;

    // Medalla del reino: sólo sube
    let realms = prog.realms;
    let medalUp: number | null = null;
    const m = realmMedal(w);
    const prevRec: RealmRecord = prog.realms[w.levelIndex] ?? {
      cleared: false,
      bestScore: 0,
      bestTimeFrames: null,
      bestExploredPct: 0,
      bestRelics: 0,
      bestSecrets: 0,
      medal: 0,
    };
    if (m > (prevRec.medal ?? 0)) {
      realms = { ...prog.realms, [w.levelIndex]: { ...prevRec, medal: m } };
      medalUp = m;
      changed = true;
    }
    // 3.16: trofeo de furia del reino (revancha ganada)
    if (w.furyWins > 0 && !realms[w.levelIndex]?.fury) {
      realms = { ...realms, [w.levelIndex]: { ...prevRec, ...realms[w.levelIndex], fury: true } };
      changed = true;
    }
    const golds = Object.values(realms).filter((r) => (r?.medal ?? 0) >= 3).length;
    const furies = Object.values(realms).filter((r) => r?.fury === true).length;

    const have = new Set(prog.achievements);
    const unlocked: AchievementDef[] = [];
    const cleared = Object.values(prog.realms).filter((r) => r.cleared).length;
    const explored = w.explored.length ? (w.explored.reduce((a, v) => a + (v > 0 ? 1 : 0), 0) * 100) / w.explored.length : 0;
    const prow = (w.player.y + w.player.h / 2) / 32;
    const cond: Record<string, boolean> = {
      hogar_dulce: homeFull(w),
      primer_cofre: stats.chests >= 1,
      cazatesoros: stats.chests >= 15,
      arquitecto: stats.blocks >= 50,
      cliente: stats.buys >= 5,
      samaritano: stats.quests >= 1,
      heroe: stats.quests >= 3,
      explorador: explored >= 50,
      coleccionista: w.relicsTotal > 0 && w.relics >= w.relicsTotal,
      ojo_halcon: w.secrets.length > 0 && w.secretsFound >= w.secrets.length,
      imparable: w.combo >= 5,
      matagigantes: stats.bosses >= 1,
      leyenda: cleared >= REALM_COUNT,
      rico: w.orbs >= 300,
      contrarreloj: stats.rings >= 1,
      abismo: w.realm === 'magnet' && prow >= 118,
      estrellas: w.realm === 'roots' && w.isNight,
      fragmentos: fragmentsCollected(w) >= w.fragmentsNeeded,
      sobreviviente: w.player.maxHp >= 10,
      pescador: stats.fish >= 10,
      pez_dorado: stats.goldenFish >= 1,
      tarzan: stats.hooks >= 50,
      cazaestrellas: stats.stars >= 20,
      pararrayos: w.realm === 'storm' && w.rods.length > 0 && w.rods.every((r) => r.arena || r.charged),
      cronos: stats.freezes >= 25,
      eco: stats.echoOpens >= 5,
      relojero: w.realm === 'clock' && w.guardian?.defeated === true,
      pianista: stats.pianoNotes >= 60,
      campanero: w.realm === 'music' && w.bellsTotal > 0 && w.bellsRung >= w.bellsTotal,
      maestro: w.realm === 'music' && w.guardian?.defeated === true,
      rompehielos: stats.frozen >= 80,
      fogatero: w.realm === 'ice' && w.bellsTotal > 0 && w.bellsRung >= w.bellsTotal,
      yeti: w.realm === 'ice' && w.guardian?.defeated === true,
      volcan: stats.eruptions >= 30,
      derribo: w.realm === 'volcano' && w.knockdowns >= 1,
      coloso: w.realm === 'volcano' && w.guardian?.defeated === true,
      otro_lado: stats.warps >= 1,
      azogue: stats.warps >= 50,
      luz_devuelta: stats.reflects >= 10,
      en_pompa: stats.rides >= 1,
      atrapapompas: stats.traps >= 30,
      plop: w.realm === 'bubble' && w.pops >= 10,
      ballena: w.realm === 'bubble' && w.guardian?.defeated === true,
      farolero: stats.faroles >= 40,
      sin_sombras: stats.shades >= 15,
      puente_luz: w.realm === 'lantern' && w.player.onGround && onLight(w),
      buho: w.realm === 'lantern' && w.guardian?.defeated === true,
      ratonera: w.realm === 'garden' && inMouseHole(w),
      migas: stats.cookies >= 40,
      pisadas: stats.crushes >= 30,
      escarabajo: w.realm === 'garden' && w.guardian?.defeated === true,
      al_reves: w.realm === 'observatory' && w.gravInv && w.player.onGround && Math.abs(w.player.vx) > 1,
      volteretas: stats.flipped >= 25,
      meteoritos: stats.meteors >= 15,
      cometa: w.realm === 'observatory' && w.guardian?.defeated === true,
      bolsillos: w.realm === 'workshop' && w.paperCarry >= 3,
      tijeretazo: stats.papers >= 30,
      origamista: stats.origami >= 15,
      monarca: w.realm === 'workshop' && w.guardian?.defeated === true,
      saco_lleno: w.realm === 'dunes' && w.sandCarry >= 5,
      excavador: stats.sandDug >= 60,
      sepulturero: stats.buried >= 10,
      escorpion: w.realm === 'dunes' && w.guardian?.defeated === true,
      cuenta_ovejas: stats.sleeps >= 25,
      despegue: stats.launches >= 10,
      jardin_suenos: w.realm === 'dreams' && w.dreamFlowers >= 40,
      insomne: w.realm === 'dreams' && w.guardian?.defeated === true,
      bala_humana: stats.cannonLaunches >= 5,
      polvorin: stats.powder >= 40,
      palmeras: w.realm === 'fireworks' && w.rocketsFired >= 30,
      fenix: w.realm === 'fireworks' && w.guardian?.defeated === true,
      cambio_de_via: stats.switches >= 15,
      mareas: stats.tides >= 30,
      balsero: stats.rafts >= 40,
      buzo_almejas: w.realm === 'tides' && w.clamSwims >= 5,
      campanacha: w.realm === 'tides' && w.guardian?.defeated === true,
      rueda_anio: stats.seasons >= 40,
      hojarasca: stats.leaves >= 25,
      patinador: w.realm === 'seasons' && w.iceSteps >= 60,
      ciervo: w.realm === 'seasons' && w.guardian?.defeated === true,
      bola_nieve: stats.tilts >= 40,
      reparto: stats.gifts >= 300,
      envueltos: w.realm === 'globe' && w.giftCrushes >= 8,
      golem: w.realm === 'globe' && w.guardian?.defeated === true,
      jardinero: stats.waters >= 40,
      talador: stats.cuts >= 15,
      ascensor: w.realm === 'bamboo' && w.bambooRides >= 30,
      mantis: w.realm === 'bamboo' && w.guardian?.defeated === true,
      fantasma: stats.ghosts >= 40,
      poseido: stats.possessions >= 20,
      susto: w.realm === 'manor' && w.specterSpooks >= 10,
      duque: w.realm === 'manor' && w.guardian?.defeated === true,
      rebobinar: stats.rewinds >= 40,
      milenios: stats.ages >= 40,
      milenario: w.realm === 'temple' && w.ancientTrees >= 10,
      esfinge: w.realm === 'temple' && w.guardian?.defeated === true,
      parpadeo: stats.blinks >= 100,
      puerta: stats.doorTrips >= 25,
      lucecita: w.realm === 'reverie' && w.dreamCritters >= 15,
      televisor: w.realm === 'reverie' && w.guardian?.defeated === true,
      interruptor: stats.lightFlips >= 100,
      tiza: stats.chalkStrokes >= 40,
      costura: w.realm === 'halls' && w.seamsOpened >= 3,
      fluorescente: w.realm === 'halls' && w.guardian?.defeated === true,
      sonador: w.realm === 'reverie' && w.oddSeen === 0xff,
      inquilino: w.realm === 'halls' && w.oddSeen === 0xff,
      pegar: stats.pastes >= 50,
      byte_pesado: stats.byteCrushes >= 1,
      checksum: w.realm === 'cartridge' && w.spriteFlawless >= 1,
      menu_debug: w.realm === 'cartridge' && w.debugMenuFound,
      escaleras: stats.escFlips >= 100,
      carrito: stats.cartKnocks >= 10,
      busto_aereo: w.realm === 'plaza' && w.bustSkyhigh >= 1,
      tienda_oculta: w.realm === 'plaza' && w.hiddenStoreFound,
      bombin: stats.fairPumps >= 200,
      triple_rebote: w.realm === 'fair' && w.domeChainBest >= 3,
      globos_pinchados: stats.houndPops >= 20,
      caseta_premios: w.realm === 'fair' && w.prizeBoothFound,
      aleteo: stats.flips >= 300,
      tiro_al_cielo: w.realm === 'flipper' && w.flipBestRise >= 120,
      banco_completo: w.realm === 'flipper' && w.banksTotal > 0 && w.banksDown === w.banksTotal,
      carril_bonus: w.realm === 'flipper' && w.bonusLaneFound,
      veleta: stats.winds >= 40,
      termica: stats.updrafts >= 25,
      contraviento: w.realm === 'highlands' && w.ramStops >= 10,
      volantin: w.realm === 'highlands' && w.guardian?.defeated === true,
      maravillado: stats.wonders >= 10,
      lluvia_dorada: stats.showerOrbs >= 100,
      deseo_cumplido: stats.wishStars >= 1,
      tramoyista: stats.lamps >= 50,
      hilos_flojos: w.realm === 'theater' && w.puppetSlumps >= 6,
      telon: w.realm === 'theater' && w.guardian?.defeated === true,
      engranaje: stats.gearTurns >= 60,
      atasco: stats.gearJams >= 25,
      chatarra: w.realm === 'foundry' && w.guardian?.defeated === true,
      vuelve: stats.throws >= 80,
      recogedor: stats.fetched >= 50,
      estampida: w.realm === 'savanna' && w.guardian?.defeated === true,
      mielero: stats.honeyShots >= 40,
      ahumador: stats.smokePuffs >= 20,
      avispon: w.realm === 'apiary' && w.guardian?.defeated === true,
      chorro_termal: stats.thermalJets >= 40,
      rompecoral: stats.coralsBroken >= 15,
      nautilo: w.realm === 'caldera' && w.guardian?.defeated === true,
      cambia_lente: stats.lensShifts >= 40,
      farero_prisma: stats.prismsLit >= 4,
      gargola: w.realm === 'citadel' && w.guardian?.defeated === true,
      salinero: stats.acidCured >= 20,
      burbuja_alquimica: stats.fizzBoosts >= 30,
      alambique: w.realm === 'alchemy' && w.guardian?.defeated === true,
      punto_derecho: stats.stitches >= 200,
      hilo_suelto: w.realm === 'yarn' && w.unravels >= 1 && w.knobsPulled >= 1,
      rey_ovillo: w.realm === 'yarn' && w.guardian?.defeated === true,
      correo_urgente: stats.swaps >= 50,
      peso_justo: stats.scalesTipped >= 3,
      franqueadora: w.realm === 'post' && w.guardian?.defeated === true,
      salto_nub: stats.nubLeaps >= 40,
      rompepiedras: stats.bouldersSmashed >= 6,
      viejo_hueso: w.realm === 'fossil' && w.guardian?.defeated === true,
      carbonero: stats.coal >= 4,
      arrollador: w.realm === 'railway' && w.cartRams >= 10,
      expreso: w.realm === 'railway' && w.guardian?.defeated === true,
      arlequin: w.realm === 'mirror' && w.guardian?.defeated === true,
      prisma: stats.starKills >= 10,
      fiebre_oro: stats.goldenKills >= 10,
      gladiador: stats.brawls >= 1,
      veterano: stats.brawls >= 10,
      topo: stats.drills >= 150,
      buscavetas: stats.veins >= 40,
      joyero: stats.gems >= 20,
      turbotaladro: w.upgrades.turboDrill,
      furia: furies >= 1,
      domador: furies >= 6,
      sin_miedo: furies >= REALM_COUNT,
      naturalista: speciesSeen(prog) >= 20,
      enciclopedia: speciesSeen(prog) >= BEASTS.length,
      gran_cazador: totalKills(prog) >= 500,
      perfeccionista: golds >= 1,
      leyenda_dorada: golds >= REALM_COUNT,
    };
    for (const a of ACHIEVEMENTS) {
      if (!have.has(a.id) && cond[a.id]) unlocked.push(a);
    }
    if (!changed && unlocked.length === 0) return { progress: prog, unlocked, medal: null, discovered };
    return {
      progress: { ...prog, realms, stats, achievements: [...prog.achievements, ...unlocked.map((a) => a.id)] },
      unlocked,
      medal: medalUp,
      discovered,
    };
  }
}
