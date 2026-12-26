// ============================================================================
// Songs of the Music Room, in the order they are listed. The names and
// descriptions are English; their Spanish lives in `src/i18n/es.ts`.
// ============================================================================

import type { BgmTrackId } from '../game/types';

export interface MusicTrack {
  id: BgmTrackId;
  name: string;
  desc: string;
  icon: string;
}

export const MUSIC_TRACKS: MusicTrack[] = [
  { id: 'title', name: 'Open Realms', desc: 'Main theme from the title screen', icon: '👑' },
  { id: 'roots_day', name: 'Root Meadow', desc: 'R-1 by day: cheerful and countryside', icon: '🌳' },
  { id: 'roots_night', name: 'Firefly Night', desc: 'R-1 by night: calm and starry', icon: '🌙' },
  { id: 'caves', name: 'Crystal Caves', desc: 'Underground, with an echo', icon: '💎' },
  { id: 'ink', name: 'Ink Calypso', desc: 'R-2: harbors and pirate ships', icon: '🏴‍☠️' },
  { id: 'magnet', name: 'Magnetic Factory', desc: 'R-3: docks and industry', icon: '🧲' },
  { id: 'abyss', name: 'The Abyssal Trench', desc: 'R-3 in the deepest part of the sea', icon: '🌊' },
  { id: 'sky', name: 'Sky Peaks', desc: 'R-4: adventure among the clouds', icon: '☁️' },
  { id: 'storm', name: 'Thunderstorm', desc: 'R-4 under the lightning', icon: '⚡' },
  { id: 'clock', name: 'Music Box', desc: 'R-5: the Eternal Clockworks', icon: '⏰' },
  { id: 'symphony', name: 'Celestial Symphony', desc: 'R-6: a march to the beat of the blocks', icon: '🎼' },
  { id: 'aurora', name: 'Aurora Waltz', desc: 'R-7: crystal and snowflakes under the aurora', icon: '❄️' },
  { id: 'forge', name: 'Magma Anvil', desc: 'R-8: the gallop of the Magma Forge', icon: '🌋' },
  { id: 'mirror', name: 'Quicksilver Reflections', desc: 'R-9: the melody plays backwards, like in a mirror', icon: '🪞' },
  { id: 'bubble', name: 'Bubbles in the Sun', desc: 'R-10: the melody bounces and pops like the lagoon\'s bubbles', icon: '🫧' },
  { id: 'lantern', name: 'Lanterns in the Fog', desc: 'R-11: long notes that light up and fade among the trees', icon: '🏮' },
  { id: 'garden', name: 'Tea in the Garden', desc: 'R-12: octave jumps that shrink and grow, just like you', icon: '🌻' },
  { id: 'observatory', name: 'Upside-Down Orbits', desc: 'R-13: a melody that rises and then falls upside down, like gravity', icon: '🔭' },
  { id: 'workshop', name: 'Fold by Fold', desc: 'R-14: short notes like scissor snips and a bass that hops like a paper frog', icon: '✂️' },
  { id: 'dunes', name: 'Sand Caravan', desc: 'R-15: a melody that sways to the camels\' stride, with caravan bells', icon: '🐪' },
  { id: 'dreams', name: 'Starry Lullaby', desc: 'R-16: a music-box lullaby that rocks slowly, like a cradle under the moon', icon: '🌙' },
  { id: 'fireworks', name: 'Powder Night', desc: 'R-17: a melody that shoots up like a rocket and bursts into colorful arpeggios', icon: '🎆' },
  { id: 'railway', name: 'Steam of the Peaks', desc: 'R-18: a railway march with a bass that clatters like wheels on the rails', icon: '🚂' },
  { id: 'tides', name: 'Moon Tide', desc: 'R-19: a harbor shanty that sways in threes like waves against the pier', icon: '🌊' },
  { id: 'seasons', name: 'Wheel of the Year', desc: 'R-20: four bars for each season, from a bouncy spring to a still, bell-like winter', icon: '🍂' },
  { id: 'globe', name: 'Snow Globe Waltz', desc: 'R-21: a music-box waltz with sleigh bells, swaying left and right like a tilted globe', icon: '❄️' },
  { id: 'bamboo', name: 'Mist on the Terraces', desc: 'R-22: a pentatonic flute over a plucked koto, climbing step by step like bamboo toward the summit', icon: '🎋' },
  { id: 'manor', name: 'Midnight Waltz', desc: 'R-23: a creaky harpsichord waltz with a wavering theremin, for the ghosts that still dance in the ballroom', icon: '👻' },
  { id: 'temple', name: 'Sands of the Ages', desc: 'R-24: a reedy lead winds over an old desert scale, with a plucked lute and a hand drum', icon: '⏳' },
  { id: 'reverie', name: 'Afternoon Nap', desc: 'R-25: a soft, wobbly lead drifts over a music box in a dreamy Lydian key', icon: '☁️' },
  { id: 'halls', name: 'Fluorescent Hum', desc: 'R-26: a low, buzzing drone under a lonely square-wave tune that keeps losing its place, like a hallway you have walked before', icon: '💡' },
  { id: 'cartridge', name: 'Bitrot Waltz', desc: 'R-27: a chiptune waltz in three that skips, detunes and loses bars, as if the cartridge were dusty', icon: '👾' },
  { id: 'plaza', name: 'Plaza at Dusk', desc: 'R-28: slow lo-fi elevator music for an empty mall at sunset, with lazy seventh chords and a chime that echoes down the atrium', icon: '🌴' },
  { id: 'fair', name: 'Air Pump Polka', desc: 'R-29: a bouncy fairground polka in 2/4, with an oompah bass, off-beat chord stabs and a whistling lead', icon: '🎈' },
  { id: 'flipper', name: 'Extra Ball', desc: 'R-30: a fast, bright chiptune of rolling arpeggios and a punchy bass, with a little jackpot fanfare every few bars', icon: '🕹️' },
  { id: 'highlands', name: 'Over the Windmill Hills', desc: 'R-31: a whistling tin flute and a bouncy accordion in a breezy jig, with the sails of the windmills turning in the bass', icon: '🌾' },
  { id: 'theater', name: 'Waltz of the Strings', desc: 'R-32: a music-box waltz in 3/4 for an empty theatre, with a creaky barrel organ under it and a celesta that twinkles like the footlights', icon: '🎭' },
  { id: 'foundry', name: 'Anvil Shuffle', desc: 'R-33: a swinging industrial shuffle in D minor, with anvil hits on the off-beats, a puffing tuba bass and a whistle that blows at the end of every shift', icon: '⚙️' },
  { id: 'savanna', name: 'Sun on the Grass', desc: 'R-34: a warm, rolling groove in F with a kalimba melody, a marimba bass and hand drums that answer each other across the plain', icon: '🪃' },
  { id: 'apiary', name: 'Golden Comb Rag', desc: 'R-35: a cheerful sunlit ragtime in G with syncopated honeycomb chords and a bouncy walking bass', icon: '🍯' },
  { id: 'caldera', name: 'Thermal Current', desc: 'R-36: an upbeat island reef groove in D with bubbling arpeggios and a bright marimba lead', icon: '🪸' },
  { id: 'citadel', name: 'Cathedral of Light', desc: 'R-37: a baroque harpsichord toccata in C minor with shimmering stained-glass arpeggios', icon: '💎' },
  { id: 'alchemy', name: 'Bubbling Flasks', desc: 'R-38: a mischievous cellar groove in E minor with staccato flask chimes and a prowling bass', icon: '🧪' },
  { id: 'yarn', name: 'Knit One, Swing Two', desc: 'R-39: a cosy swinging tune in B flat, where every phrase crosses over the last one like a stitch', icon: '🧶' },
  { id: 'post', name: 'The Midnight Sorter', desc: 'R-40: a busy little march in G minor, with stamps for a snare and a melody that never misses its train', icon: '📮' },
  { id: 'fossil', name: 'Nub\'s Gallop', desc: 'R-41: a galloping tune in A with bone xylophone and big lazy dinosaur steps in the bass', icon: '🦕' },
  { id: 'liminal', name: 'You Have Been Here Before', desc: 'The strangest corners of R-25 and R-26: a music box winding down that forgets how it goes', icon: '🚪' },
  { id: 'power', name: 'Prism Rush', desc: 'Invincible with the Prism Star!', icon: '🌈' },
  { id: 'boss', name: 'Guardian', desc: 'The battle against the bosses', icon: '🔥' },
];
