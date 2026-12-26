// ============================================================================
// Bestiario (3.19): fichas de todas las especies de enemigos y de los
// guardianes. Una especie se descubre al verla en pantalla; el motor avisa
// cada derrota con un evento `kill` y aquí se lleva la cuenta.
// ============================================================================

import type { BestiaryEntry, EnemyKind, EnemyView, GuardianKind, RealmView, SaveProgress } from './types';

export interface BeastInfo {
  kind: EnemyKind;
  name: string;
  /** Reinos donde vive (índices); el primero es su hogar */
  realms: number[];
  tip: string;
  /** No se puede derrotar (sólo se esquiva) */
  invincible?: boolean;
}

export interface GuardianInfo {
  kind: GuardianKind;
  name: string;
  realm: number;
  sprite: string;
  tip: string;
}

export const BEASTS: BeastInfo[] = [
  // R-1 Raíces Hondas
  { kind: 'mole', name: 'Mole', realms: [0], tip: 'Walks through the dirt and the tunnels. Stomp it or use the drill.' },
  { kind: 'beetle', name: 'Beetle', realms: [0, 7, 8, 10], tip: 'Walks side to side nonstop. A good stomp stops it.' },
  { kind: 'bat', name: 'Bat', realms: [0, 4, 5, 6, 7, 8, 9, 10, 11, 12], tip: 'Hangs in caves and swoops when you walk by. Lives in almost every realm.' },
  { kind: 'chomper', name: 'Chomper Plant', realms: [0], tip: 'It doesn\'t move, but it spits seeds. Get close between shots.' },
  { kind: 'shade', name: 'Night Shade', realms: [0], tip: 'Only comes out at night. If you see its eyes in the dark, get ready to jump.' },
  // R-2 Archipiélago Tinta
  { kind: 'eraser', name: 'Ink Blot', realms: [1], tip: 'Patrols the archipelago islands. One stomp and done.' },
  { kind: 'inkling', name: 'Ink Hopper', realms: [1], tip: 'Hops suddenly when you get close: wait for it to land.' },
  { kind: 'gull', name: 'Seagull', realms: [1], tip: 'Glides over the sea and dives down. Stomp it in the air.' },
  { kind: 'ink_shark', name: 'Ink Shark', realms: [1], tip: 'Under the ink only its fin shows; it leaps out of the sea to bite you.' },
  // R-3 Fosa Magnética
  { kind: 'crab', name: 'Crab', realms: [2, 3, 7, 8, 9], tip: 'Charges sideways when it sees you. Jump on it mid-charge.' },
  { kind: 'drone', name: 'Drone', realms: [2], tip: 'Flies on patrol through the industrial trench.' },
  { kind: 'jelly', name: 'Jellyfish', realms: [2, 9], tip: 'Floats up and down in the water.' },
  { kind: 'puffer', name: 'Pufferfish', realms: [2], tip: 'Puffs up with spikes when you get close: then you can\'t stomp it. Wait until it deflates.' },
  { kind: 'eel', name: 'Electric Eel', realms: [2], tip: 'Don\'t touch it while it\'s charged: stomp it when it\'s calm.' },
  { kind: 'turret', name: 'Turret', realms: [2], tip: 'Shoots from its fixed base. Get close between shots.' },
  // R-4 Cumbres del Trueno
  { kind: 'gargoyle', name: 'Gargoyle', realms: [3], tip: 'Sleeps as stone and dives at you when you pass.' },
  { kind: 'storm_cloud', name: 'Storm Cloud', realms: [3], tip: 'Floats above you and drops lightning. Don\'t stay under it.' },
  { kind: 'hawk', name: 'Hawk', realms: [3], tip: 'Flies high and dives at you.' },
  // R-5 Relojería Eterna
  { kind: 'pendulum', name: 'Blade Pendulum', realms: [4], tip: 'No hit can break it: stop time (X) to get past.', invincible: true },
  { kind: 'windup', name: 'Wind-Up Soldier', realms: [4], tip: 'Marches fast and stops to wind itself up: that\'s your moment.' },
  { kind: 'cuckoo', name: 'Cuckoo', realms: [4], tip: 'Pops out of its clock and shoots gears.' },
  // R-6 Sinfonía Celeste
  { kind: 'note_hopper', name: 'Hopping Note', realms: [5], tip: 'Hops to the beat of the music.' },
  { kind: 'cymbal', name: 'Cymbals', realms: [5], tip: 'They float and crash with a wave that hurts. Back off when they come together.' },
  // R-7 Glaciar Aurora
  { kind: 'penguin', name: 'Penguin', realms: [6], tip: 'Waddles calmly, then suddenly belly-slides across the ice.' },
  { kind: 'snowman', name: 'Snowman', realms: [6], tip: 'Throws snowballs in an arc.' },
  { kind: 'icicle', name: 'Icicle', realms: [6], tip: 'Hangs from the ceiling and falls when you walk under it.' },
  // R-8 Forja de Magma
  { kind: 'salamander', name: 'Salamander', realms: [7], tip: 'Walks on hot rock and spits magma balls.' },
  // R-9 Palacio de los Espejos
  { kind: 'mimic', name: 'Reflection', realms: [8], tip: 'Your glass shadow: near you it copies your steps in reverse.' },
  { kind: 'prism', name: 'Watcher Prism', realms: [8], tip: 'Floats and shoots beams of light that your mirrors can bend.' },
  // R-10 Laguna de Pompas
  { kind: 'urchin', name: 'Foam Urchin', realms: [9], tip: 'Its spikes can\'t be stomped: trap it in a bubble (X).' },
  { kind: 'bubble_fish', name: 'Bubbler Fish', realms: [9], tip: 'Blows bubbles that trap you and lift you up.' },
  // R-11 Bosque de Faroles
  { kind: 'moth', name: 'Moon Moth', realms: [10], tip: 'Flutters toward your lanterns and puts them out.' },
  { kind: 'shadeling', name: 'Gloomling', realms: [10], tip: 'Pure shadow: you can only stomp it when a lantern or your flash lights it up.' },
  // R-12 Jardín del Gigante
  { kind: 'ant', name: 'Worker Ant', realms: [11], tip: 'Walks along and speeds up when it sees you.' },
  { kind: 'ladybug', name: 'Ladybug', realms: [11], tip: 'Flutters over its home and dives if you pass underneath.' },
  { kind: 'snail', name: 'Snail', realms: [11], tip: 'Its shell can take anything except a giant\'s foot.' },
  // R-13 Observatorio Invertido
  { kind: 'selenite', name: 'Selenite', realms: [12], tip: 'A little moon rock that walks on ceilings; a shooting star (Y) knocks it down.' },
  { kind: 'orbiter', name: 'Orbiter', realms: [12], tip: 'A tiny planet that spins in orbit and follows you a bit.' },
  { kind: 'meteorin', name: 'Meteorling', realms: [12], tip: 'Every now and then it flips its gravity: falls upward and walks on the ceiling.' },
  // R-14 Taller de Papel
  { kind: 'paper_crane', name: 'Paper Crane', realms: [13], tip: 'Floats still and dives if you pass underneath.' },
  { kind: 'paper_frog', name: 'Paper Frog', realms: [13], tip: 'Every now and then it jumps at you: wait for it to land.' },
  { kind: 'paper_plane', name: 'Paper Plane', realms: [13], tip: 'Glides from side to side. Stomp it in the air.' },
  { kind: 'sand_fish', name: 'Sandfish', realms: [14], tip: 'Swims under loose sand and leaps if you pass close. Dig above it to pull it out.' },
  { kind: 'roller_beetle', name: 'Roller Beetle', realms: [14], tip: 'Curls into a ball and rolls at you. Afterwards it\'s dizzy: stomp it.' },
  { kind: 'vulture', name: 'Dune Vulture', realms: [14], tip: 'Circles overhead and drops clods that turn into sand.' },
  { kind: 'dream_sheep', name: 'Dreamy Sheep', realms: [15], tip: 'Hops toward you. Asleep, it\'s a fluffy cloud to stand on.' },
  { kind: 'nightmare', name: 'Nightmarling', realms: [15], tip: 'Dives if you pass underneath. Asleep, its cloud stays floating.' },
  { kind: 'alarm_clock', name: 'Walking Alarm Clock', realms: [15], tip: 'Every now and then it rings and wakes up sleepers nearby.' },
  { kind: 'firecracker', name: 'Firecracker', realms: [16], tip: 'If it sees you, it lights its fuse and runs at you. Stomp it before it blows up.' },
  { kind: 'spark_sprite', name: 'Dancing Spark', realms: [16], tip: 'Flutters around and lights the fuses it touches. A spark (X) puts it out.' },
  { kind: 'pinwheel', name: 'Pinwheel', realms: [16], tip: 'You can\'t stomp it while it spins: wait until it gets dizzy and jump on it.' },
  { kind: 'rail_runner', name: 'Track Runner', realms: [17], tip: 'Runs back and forth on the rails and turns around at the end of the track. Stomp it or run it over with the cart.' },
  { kind: 'coal_imp', name: 'Cinderling', realms: [17], tip: 'A lump of coal with embers for eyes that jumps at you when you get close.' },
  { kind: 'smoke_puff', name: 'Puff', realms: [17], tip: 'Floats over the tracks. Stomp it and it launches you sky-high like a boiler.' },
  { kind: 'mudskipper', name: 'Mudskipper', realms: [18], tip: 'Hops toward you on the sand and darts after you in the water. Easier to stomp on dry land.' },
  { kind: 'tidestar', name: 'Tide Star', realms: [18], tip: 'Underwater it spins with its spikes out. Lower the tide (Y) and it crawls on the sand: stomp it then.' },
  { kind: 'sawfish', name: 'Sawfish', realms: [18], tip: 'Patrols the water and lunges when it sees you ahead. With low tide it flops on the sand, stranded.' },
  { kind: 'bumblebee', name: 'Bumblebee', realms: [19], tip: 'In spring and summer it buzzes around and dives at you. In autumn it flies slowly, and in winter it sleeps on the ground.' },
  { kind: 'hedgehog', name: 'Hedgehog', realms: [19], tip: 'In autumn it curls into a spiky ball and rolls at you: don\'t stomp it then. In winter it hibernates.' },
  { kind: 'frostling', name: 'Frostling', realms: [19], tip: 'Half melted most of the year. In winter it skates fast and throws snowballs: bring back the spring.' },
  { kind: 'sled_hare', name: 'Sled Hare', realms: [20], tip: 'It hops around slowly. When the globe tilts it jumps on its sled and rides downhill at full speed, even off ledges.' },
  { kind: 'gumdrop', name: 'Gumdrop', realms: [20], tip: 'It crouches and hops toward you. On a tilted globe its hops drift downhill. A sliding gift squashes it flat.' },
  { kind: 'snow_sprite', name: 'Snow Sprite', realms: [20], tip: 'It swirls around its home. When the globe tilts it is swept downhill with the snow, and it floats back when the globe is level.' },
  { kind: 'mist_frog', name: 'Mist Frog', realms: [21], tip: 'It crouches and hops toward you, high and far. A spray of water knocks it out, and so does a stalk falling on it.' },
  { kind: 'kite_sparrow', name: 'Kite Sparrow', realms: [21], tip: 'It glides around the chasms and swoops on you when you walk below it. Water soaks its wings.' },
  { kind: 'nut_monkey', name: 'Nut Monkey', realms: [21], tip: 'It sits on top of the bamboo and throws acorns. Water it and it tumbles down dazed, or fell its stalk: timber!' },
  { kind: 'rattle_armor', name: 'Rattle Armor', realms: [22], tip: 'An empty suit of armour that clanks back and forth. Stomp it twice, or turn into a ghost (X) and possess it (Y): it is heavy enough to press iron plates and spikes cannot hurt it.' },
  { kind: 'belfry_bat', name: 'Belfry Bat', realms: [22], tip: 'It hangs from the ceiling and swoops when you pass below. Possess it as a ghost (Y) and hold A to fly up shafts no body can climb.' },
  { kind: 'sheet_specter', name: 'Sheet Specter', realms: [22], tip: 'A floating sheet that chases you and goes right through walls. It hurts flesh and bone, but it flees from a ghost: touch it in ghost form and it vanishes in a poof.' },
  { kind: 'sun_scarab', name: 'Sun Scarab', realms: [23], tip: 'It rolls at you when you get close. Rewind it (X) and it turns back into a harmless egg; age it (Y) and it hardens into a fossil you can stand on for a while.' },
  { kind: 'dust_mummy', name: 'Dust Mummy', realms: [23], tip: 'It shuffles along the halls and lunges when it sees you. Rewind it (X) into a little mummy that runs away, or age it (Y) and it crumbles into dust.' },
  { kind: 'glyph_hawk', name: 'Glyph Hawk', realms: [23], tip: 'It circles above the courts and dives at you. Rewind it (X) into a chick, or age it (Y) until it is too old to fly. Age it once more and it turns to dust.' },
  { kind: 'floatie_telly', name: 'Floatie Telly', realms: [24], tip: 'An old television that bobs in the air and spits slow sparks of static. It only exists while you are awake: close your eyes (X) and it is just a faint picture.' },
  { kind: 'pool_ducky', name: 'Pool Ducky', realms: [24], tip: 'A rubber duck that waddles around the pools and hops at you with a squeak. A waking critter: blink (X) and you walk right through it.' },
  { kind: 'daydream_moth', name: 'Daydream Moth', realms: [24], tip: 'A soft moth that drifts after you in lazy loops. It only exists in the dream: with your eyes open it cannot touch you, and you cannot touch it.' },
  { kind: 'doorling', name: 'Doorling', realms: [24], tip: 'A little door on legs. It creaks, swings open and charges. A dream critter that takes two stomps: open your eyes (X) if you would rather not meet it.' },
  { kind: 'flicker_tube', name: 'Flicker Tube', realms: [25], tip: 'A fluorescent tube that creeps along the ceiling and drops a buzzing spark when you walk under it. Switch the lights off (X): it loses its grip and lies dazed on the floor, ready for a stomp.' },
  { kind: 'swivel_chair', name: 'Swivel Chair', realms: [25], tip: 'An office chair that sits perfectly still while the lights are on. In the dark it rolls after you, faster than you would think.' },
  { kind: 'caution_hopper', name: 'Caution Hopper', realms: [25], tip: 'A wet-floor sign that hops after you whenever it can see you. Switch the lights off (X) and it freezes where it stands: walk right past it.' },
  { kind: 'buzzfly', name: 'Buzzfly', realms: [25], tip: 'A moth that circles its favourite lamp. When the lights go out, you are the only glow left, and it drifts after you.' },
  { kind: 'pixel_mite', name: 'Pixel Mite', realms: [26], tip: 'A loose pixel with legs. It scuttles in jittery bursts, stops dead, hops and changes its mind. One stomp sends it back to the void.' },
  { kind: 'lag_ghost', name: 'Lag Ghost', realms: [26], tip: 'A see-through copy of something that was here a second ago. It stutters after you and now and then snaps back to where it was, so never trust where it seems to be.' },
  { kind: 'checker_slime', name: 'Checker Slime', realms: [26], tip: 'A wobbly blob of missing texture. Stomp it and it splits into two small blobs that hop faster; stomp those too. A heavy byte dropped on it does the job at once.' },
  { kind: 'scanline_bat', name: 'Scanline Bat', realms: [26], tip: 'It flies back and forth along a scanline that keeps switching on and off. While its line is dark it is only a picture: it cannot hurt you, and you cannot stomp it.' },
  { kind: 'runaway_cart', name: 'Runaway Cart', realms: [27], tip: 'A shopping cart that nobody pushes any more. It rattles up and down the aisles and the walkways, and a stomp only clangs off its basket. Flip the belt under it (X) to tip it over, then stomp it.' },
  { kind: 'floor_sweeper', name: 'Floor Sweeper', realms: [27], tip: 'A tireless little cleaning robot that buffs the marble back and forth. It does not hurt, but its brushes shove you out of its way, even off a ledge. Its lid is soft: stomp it.' },
  { kind: 'mannequin', name: 'Mannequin', realms: [27], tip: 'It stands perfectly still in its pose while you look its way, harmless as a shop dummy, and shuffles after you as soon as you turn your back. Face it, then stomp it.' },
  { kind: 'balloon_hound', name: 'Balloon Hound', realms: [28], tip: 'A dog twisted out of long pink balloons that hops along the boardwalk. The first stomp pops some of its air out and it scampers off small; stomp it again to pop it for good.' },
  { kind: 'jack_crate', name: 'Jack-in-the-Crate', realms: [28], tip: 'A striped crate that sits still until you come near, then springs open with a grinning head on a spring. Shut, it only clonks when you stomp it: wait for it to pop up and stomp the head.' },
  { kind: 'streamer_snake', name: 'Streamer Snake', realms: [28], tip: 'A long party streamer that wriggles up and down walls. When you are level with it, it lashes out a long paper tongue: jump over it or come at it from above.' },
  { kind: 'bouncy_ball', name: 'Bouncing Ball', realms: [28], tip: 'A big striped ball with cross little eyes that bounces and ricochets off the walls. Watch its bounce and stomp it on the way down.' },
  { kind: 'tilt_gremlin', name: 'Tilt Gremlin', realms: [29], tip: 'A twitchy little imp of loose wires that scurries about the cabinet and now and then gives the nearest flipper a sneaky jolt. Mind your footing on a flipper when one is near, and stomp it.' },
  { kind: 'pop_bug', name: 'Pop Bug', realms: [29], tip: 'A beetle with a shell like a pop bumper. Walk into it and the shell pops you away with a chime; only a stomp, a dash or a steel ball gets past it.' },
  { kind: 'rail_roller', name: 'Rail Roller', realms: [29], tip: 'A chrome bead with a grumpy face that plods along the floor, but races at full speed along the rails of the ramps. Time your jump, or bowl it over with a steel ball.' },
  { kind: 'score_sprite', name: 'Score Sprite', realms: [29], tip: 'A flickering glow of points that hovers about flashing numbers. When you pass under it, it swoops down to pinch a few orbs. Stomp it from above, then it scatters.' },
  { kind: 'tumbleweed', name: 'Tumbleweed', realms: [30], tip: 'A ball of dry brush that goes wherever the wind goes, even off a cliff. In calm air it only wobbles toward you. Turn the wind (Y) to roll it away, or stomp it.' },
  { kind: 'kestrel', name: 'Kestrel', realms: [30], tip: 'It hovers into the wind high above the hills and dives at you when you pass below. It drifts downwind, so turn the wind (Y) to move it out of your way.' },
  { kind: 'woolly_ram', name: 'Woolly Ram', realms: [30], tip: 'It lowers its head and charges. Blow the wind in its face (Y) and the headwind stops it dead: dizzy, it cannot hurt you. A tailwind only makes it faster!' },
  { kind: 'shadow_hound', name: 'Shadow Hound', realms: [31], tip: 'A dog made of hand-shadow that runs and leaps at you while a stage lamp burns. Bring the house lights up (press the lamp that burns again) and it fades to a pair of faint eyes, harmless.' },
  { kind: 'stage_rat', name: 'Stage Rat', realms: [31], tip: 'A grey rat that scurries along the boards and hops now and then, chewing old tickets. Quick, but one stomp sends it running.' },
  { kind: 'marionette', name: 'Marionette', realms: [31], tip: 'A little wooden puppet that dangles on its string and drops on you when you pass below, then it is reeled back up. Stomp it while it clatters on the boards.' },
  { kind: 'spotlight_moth', name: 'Spotlight Moth', realms: [31], tip: 'A pale moth that flutters toward the burning lamp and swoops at you now and then. Switch lamps to draw it to the other side of the stage.' },
  { kind: 'spark_mite', name: 'Spark Mite', realms: [32], tip: 'A crackling ball of sparks on wire legs that darts at you and hops. Small and quick: stomp it, or let a gear arm sweep it away.' },
  { kind: 'cog_crab', name: 'Cog Crab', realms: [32], tip: 'A slow brass crab whose shell is a cog. It takes two stomps, but one sweep of a gear arm sends it rolling.' },
  { kind: 'steam_imp', name: 'Steam Imp', realms: [32], tip: 'A grinning puff of steam that bobs over the furnaces and drifts toward you. Stomp it from above before it wraps you up.' },
  { kind: 'rivet_bat', name: 'Rivet Bat', realms: [32], tip: 'An iron bat that hangs from the girders and swoops down when you pass below, then flaps back up to its perch.' },
  { kind: 'meerkat', name: 'Meerkat', realms: [33], tip: 'A sandy meerkat that scampers and hops at you. Every so often it stands up on its hind legs to look around: that is the moment to bonk it with the boomerang.' },
  { kind: 'hornbill', name: 'Hornbill', realms: [33], tip: 'A black-and-white bird with a big yellow casque that glides over the grass and swoops when you pass below. Throw the boomerang up (Y) to knock it out of the sky.' },
  { kind: 'warthog', name: 'Warthog', realms: [33], tip: 'It trots about, then lowers its tusks and charges with a snort. Two hits: stomp it or throw the boomerang at it, and jump the charge.' },
  { kind: 'termite_soldier', name: 'Termite Soldier', realms: [33], tip: 'A big-jawed termite that marches slowly over the hills. It takes two hits, but it is slow enough to stomp at leisure.' },
  { kind: 'court_gull', name: 'Food Court Gull', realms: [27], tip: 'A bold gull that circles the food court and swoops for your orbs. It snatches a few if it reaches you, so stomp it in the air or bowl it over with your cart.' },
  { kind: 'drone_bee', name: 'Drone Bee', realms: [34], tip: 'A plump worker bee that patrols the apiary comb. One stomp sends it buzzing away, or splat it with honey.' },
  { kind: 'wax_grub', name: 'Wax Grub', realms: [34], tip: 'A soft golden larva that wiggles along the wax ledges. Slow and easy to stomp.' },
  { kind: 'pollen_mite', name: 'Pollen Mite', realms: [34], tip: 'A fuzzy yellow mite that hops quickly between clover patches. Time your stomp as it lands.' },
  { kind: 'wasp_guard', name: 'Wasp Guard', realms: [34], tip: 'A stern striped wasp that hovers and dashes at intruders. Gum its wings with honey (X) or stomp it between lunges.' },
  { kind: 'puffer_orb', name: 'Puffer Orb', realms: [35], tip: 'A round reef fish that puffs up with spines on a rhythm. Wait until it deflates before stomping, or blast past with the Thermal Jet.' },
  { kind: 'reef_shrimp', name: 'Reef Shrimp', realms: [35], tip: 'A snappy coral shrimp that darts across the sand and leaps. One stomp or jet dash knocks it out.' },
  { kind: 'vent_crab', name: 'Vent Crab', realms: [35], tip: 'A tough blue-shelled crab that guards the geyser vents. It takes two stomps, or let a Thermal Jet knock it sideways.' },
  { kind: 'anemone_jelly', name: 'Anemone Jelly', realms: [35], tip: 'A glowing coral jelly that drifts up and down in the caldera currents. Stomp its bell from above.' },
  { kind: 'glass_moth', name: 'Glass Moth', realms: [36], tip: 'A stained-glass moth that flutters between the cathedral arches. Shoot a Prism Ray (Y) or stomp it in mid-air.' },
  { kind: 'gargoyle_imp', name: 'Gargoyle Imp', realms: [36], tip: 'A mischievous stone imp that hops along the belfry ledges. One clean stomp cracks it.' },
  { kind: 'bell_wisp', name: 'Bell Wisp', realms: [36], tip: 'A ringing spark of light that glides through the naves. Time your jump or zap it with a Prism Ray.' },
  { kind: 'shard_knight', name: 'Shard Knight', realms: [36], tip: 'An armored crystal sentinel that marches with a prism shield. It takes two stomps or a sharp ray.' },
  { kind: 'flask_slime', name: 'Flask Slime', realms: [37], tip: 'A bouncy green slime spilled from a cracked beaker. It hops toward you—stomp it or splash it with a Transmute Flask.' },
  { kind: 'homunculus', name: 'Homunculus', realms: [37], tip: 'A tiny clay apprentice that scurries across the cellar stone and leaps at visitors.' },
  { kind: 'fume_bat', name: 'Fume Bat', realms: [37], tip: 'A violet cellar bat trailing glowing vapor. Swoops down when you pass beneath its perch.' },
  { kind: 'mortar_golem', name: 'Mortar Golem', realms: [37], tip: 'A sturdy stone pestle-and-mortar construct that stomps along the vaults. Takes two hits to crack.' },
  { kind: 'pin_hog', name: 'Pin Hog', realms: [38], tip: 'A pincushion on trotters. It lowers its head and charges when it sees you: jump over it. It takes two stomps, between the pins.' },
  { kind: 'button_bug', name: 'Button Bug', realms: [38], tip: 'A lost coat button that hops along the hills. One stomp, or a good pull of the thread (Y), and it pops off.' },
  { kind: 'wool_moth', name: 'Wool Moth', realms: [38], tip: 'It flutters over the dye pools, right where your bridges go. Stomp it from the last stitch, or jump over it.' },
  { kind: 'sock_snake', name: 'Sock Snake', realms: [38], tip: 'Somebody is missing a sock. It stops now and then to look around: that is the moment to stomp it.' },
  { kind: 'box_hopper', name: 'Box Hopper', realms: [39], tip: 'A box that got tired of waiting to be delivered. Stomp it, or stamp it (X) and trade places with it (Y).' },
  { kind: 'letter_owl', name: 'Letter Owl', realms: [39], tip: 'It flies the night mail over the glue vats. Stamp it and press Y: for a moment you are the one in the air.' },
  { kind: 'stamp_roller', name: 'Stamp Roller', realms: [39], tip: 'A heavy ink roller that charges in a straight line. It takes two stomps, or one parcel dropped on its head.' },
  { kind: 'tube_mouse', name: 'Tube Mouse', realms: [39], tip: 'It carries one letter at a time through the pneumatic tubes, and it is always late. One stomp.' },
  { kind: 'raptorling', name: 'Raptorling', realms: [40], tip: 'Fresh out of the egg, and still wearing half of it. It hops at you: stomp it, or bowl it over with Nub (X).' },
  { kind: 'pterling', name: 'Pterling', realms: [40], tip: 'A little glider that circles over the tar. Throw a pebble up at it (▲ + X), or leap off Nub onto its back.' },
  { kind: 'ammonite', name: 'Ammonite', realms: [40], tip: 'It tucks into its spiral shell and rolls at you. Two stomps, or one charge of Nub.' },
  { kind: 'tar_blob', name: 'Tar Blob', realms: [40], tip: 'A piece of the pit that went for a walk. One stomp and it is a puddle again.' },
];

export const GUARDIANS: GuardianInfo[] = [
  { kind: 'king_mole', name: 'DRILL KING MOLE', realm: 0, sprite: 'b_king_mole0', tip: 'Digs under you and shoots up: move away, and stomp it while it\'s stuck head first in the ground.' },
  { kind: 'chroma_kraken', name: 'CHROMATIC KRAKEN', realm: 1, sprite: 'b_kraken0', tip: 'When it drops on the island it runs out of breath: stomp it. Paint of the color of its aura hurts it any time.' },
  { kind: 'magnet_leviathan', name: 'LEVIATHAN CORE', realm: 2, sprite: 'b_leviathan0', tip: 'Jump over it when it rolls. When it crashes its magnets go out: hit it with the opposite pole.' },
  { kind: 'storm_titan', name: 'THUNDER TITAN', realm: 3, sprite: 'b_titan0', tip: 'Make its lightning hit a lightning rod to stun it.' },
  { kind: 'clock_master', name: 'GRAND CLOCKMAKER', realm: 4, sprite: 'b_clock_master0', tip: 'Stop time so it falls to the ground.' },
  { kind: 'maestro', name: 'SYMPHONIC MAESTRO', realm: 5, sprite: 'b_maestro0', tip: 'Ring all 3 bells at once: a perfect chord stuns it.' },
  { kind: 'yeti', name: 'GLACIAL YETI', realm: 6, sprite: 'b_yeti0', tip: 'Light the 3 braziers in its cave at once.' },
  { kind: 'magma_colossus', name: 'MAGMA COLOSSUS', realm: 7, sprite: 'b_magma_colossus0', tip: 'Topple it with an Eruption while it\'s in the air.' },
  { kind: 'glass_harlequin', name: 'GLASS HARLEQUIN', realm: 8, sprite: 'b_glass_harlequin0', tip: 'Send its own light back with two mirrors.' },
  { kind: 'foam_whale', name: 'FOAM WHALE', realm: 9, sprite: 'b_foam_whale0', tip: 'Stomp its back when it dives down.' },
  { kind: 'eclipse_owl', name: 'ECLIPSE OWL', realm: 10, sprite: 'b_eclipse_owl0', tip: 'Dazzle it with a lantern or your flash.' },
  { kind: 'armored_beetle', name: 'ARMORED BEETLE', realm: 11, sprite: 'b_armored_beetle0', tip: 'Grow giant and stop its charge.' },
  { kind: 'wandering_comet', name: 'WANDERING COMET', realm: 12, sprite: 'b_wandering_comet0', tip: 'Knock it down with a shooting star.' },
  { kind: 'paper_monarch', name: 'MONARCH CRANE', realm: 13, sprite: 'b_paper_monarch0', tip: 'Glue a sheet in its path: it crashes and falls crumpled.' },
  { kind: 'hourglass_scorpion', name: 'HOURGLASS SCORPION', realm: 14, sprite: 'b_hourglass_scorpion0', tip: 'Pour sand on its mound while it\'s underground: it gets stuck and comes out stunned.' },
  { kind: 'insomniac', name: 'THE INSOMNIAC', realm: 15, sprite: 'b_insomniac0', tip: 'Sing it a lullaby when it yawns: it falls asleep and drops. Stomp it or give it a scare.' },
  { kind: 'powder_phoenix', name: 'POWDER PHOENIX', realm: 16, sprite: 'b_powder_phoenix0', tip: 'Light the fuse of the tower where it perches: the mortar knocks it down.' },
  { kind: 'iron_express', name: 'IRON EXPRESS', realm: 17, sprite: 'b_iron_express0', tip: 'Set the switch uphill (X) right before it passes: it derails and you stomp its boiler.' },
  { kind: 'bellshell_king', name: 'BELLSHELL KING', realm: 18, sprite: 'b_bellshell_king0', tip: 'In the water it is untouchable. Lower the tide (Y): stranded on its back, stomp its belly before it rings its bell.' },
  { kind: 'elder_stag', name: 'ELDER STAG', realm: 19, sprite: 'b_elder_stag0', tip: 'It leaps over the water of its pond. Bring the winter and wait across the frozen pond: it slips and falls on its side. Stomp its back!' },
  { kind: 'gingerbread_golem', name: 'GINGERBREAD GOLEM', realm: 20, sprite: 'b_golem0', tip: 'Its icing is hard as rock. Tilt the globe so a gift slides into it: it falls flat. Stomp its head, and jump over the shockwave of its stomps!' },
  { kind: 'jade_mantis', name: 'JADE MANTIS', realm: 21, sprite: 'b_mantis0', tip: 'Its jade armour shrugs off stomps, and its scythes fell any bamboo in its way. Lure it over a shoot and water it (X): it flips on its back. Then stomp its belly!' },
  { kind: 'phantom_duke', name: 'PHANTOM DUKE', realm: 22, sprite: 'b_duke0', tip: 'Your blows pass right through him, and he hides inside the haunted pillars of his ballroom. Turn into a ghost (X) and touch him: spooked, he falls to the floor. Back in your body, stomp him!' },
  { kind: 'eon_sphinx', name: 'EON SPHINX', realm: 23, sprite: 'b_sphinx0', tip: 'Time cannot touch it, but it can touch the floor. Wait for it to prowl over the plank bridge, age the planks (Y) and it crashes into the pit. Stomp it while it is stuck, then rewind the bridge (X) to mend it.' },
  { kind: 'dreaming_set', name: 'THE DREAMING SET', realm: 24, sprite: 'b_dreaming_set0', tip: 'It only exists in the waking world, and it floats too high to reach from the floor. Close your eyes (X), climb the dream steps onto the walkway above it and open your eyes right over it: you drop onto its screen.' },
  { kind: 'old_flicker', name: 'OLD FLICKER', realm: 25, sprite: 'b_old_flicker0', tip: 'A giant light fixture that slides along the ceiling rail of the Grand Room, far out of reach. Switch the lights off (X): it runs on its backup battery for a moment, then crashes to the floor, dazed. Stomp it before it switches the lights back on!' },
  { kind: 'fragmented_sprite', name: 'THE FRAGMENTED SPRITE', realm: 26, sprite: 'b_fragmented_sprite0', tip: 'A broken character sprite that blinks around the Checksum Vault, with three shards of itself in orbit. Stomping it does nothing: copy a shard (Y) when one drifts close and paste it into the Checksum Altar (X). It chases you while you carry one, and in its fury it scatters its shards further.' },
  { kind: 'grand_puff', name: 'GRAND PUFF, THE BOUNCE DRAGON', realm: 28, sprite: 'b_grand_puff0', tip: 'A huge inflatable dragon that bounces around the Big Top. Stomping it only bounces you off, and letting air out of its tail valve (Y) makes it furious. After a big bound it sits dazed for a moment: get behind it and pump its tail valve (X) three times to burst a seam. Three seams beat it. In its fury it throws confetti and bounces twice as often.' },
  { kind: 'jackpot_warden', name: 'THE JACKPOT WARDEN', realm: 29, sprite: 'b_jackpot_warden0', tip: 'A great scoring machine that floats above the Backglass Arena with three glowing targets on its chest behind a sliding shield. Stomps only clang off: wait for the steel balls to settle on the two flippers below and flip them at the lit targets when the shield is out of the way. Dim all three for a JACKPOT; three jackpots beat it. In its fury the targets dance and two more balls join in (multiball).' },
  { kind: 'tempest_kite', name: 'TEMPEST KITE', realm: 30, sprite: 'b_kite0', tip: 'A giant living kite that only flies while the wind blows, swooping down at you. Calm the wind (Y) and it flutters down to the grass: stomp it before it whips the wind up and takes off again!' },
  { kind: 'thunder_rhino', name: 'THUNDER RHINO', realm: 33, sprite: 'b_thunder_rhino0', tip: 'A storm-striped rhino that paws the ground and charges across its plain, crashing into the edges. Stomps bounce off its hide. While it charges, head down, throw the boomerang up to cut a rope just before it runs under the log: dizzy, it takes one stomp and gallops off. With its head up it tosses the log aside. The ropes take a while to grow back. When it gets angry it turns round for a second charge, and then rears up and calls down thunder: stand between the marks on the ground.' },
  { kind: 'brass_colossus', name: 'BRASS COLOSSUS', realm: 32, sprite: 'b_brass_colossus0', tip: 'A steam-driven giant that stomps back and forth across its forge and vents rivets from its chimney. Stomps only clang off its armour: wait until it walks right under the great gear arm and turn the gears so the arm swings down onto its head. Dazed, it can be stomped. In its fury it walks faster and vents more often.' },
  { kind: 'grand_marionette', name: 'GRAND MARIONETTE', realm: 31, sprite: 'b_grand_marionette0', tip: 'A huge harlequin puppet that dances over its stage on its strings and stamps sparks off the boards. Stomps bounce off it while it is lit: lure it under one of the two tall flats and light the lamp that throws their shadow over it. In the shadow its strings go slack and it slumps to the boards: stomp it before it is pulled back up! In its fury it shies away from the shadows.' },
  { kind: 'marble_bust', name: 'THE MARBLE BUST', realm: 27, sprite: 'b_marble_bust0', tip: 'A huge marble bust that rolls back and forth on the moving walkways of the Fountain Court. Stomping it does nothing: flip the walkways (X) at the right moment so they carry it over the edge into the fountain. Three splashes beat it, and it rolls faster after each one. In its fury it flips the escalators itself.' },
  { kind: 'royal_hornet', name: 'ROYAL HORNET', realm: 34, sprite: 'b_royal_hornet0', tip: 'A crowned hornet that hovers over the Royal Comb, too high for honey. It comes down to dive at you (jump over it) and to fire a fan of stingers (stand between two): that is when the honey (X, or ▲ + X) sticks to its wings. Two globs before they dry and it drops onto the floor for one stomp. When it gets angry it takes three, and its bees cover it: puff the smoker (Y) near it first.' },
  { kind: 'steam_nautilus', name: 'STEAM NAUTILUS', realm: 35, sprite: 'b_steam_nautilus0', tip: 'A brass-shelled nautilus that glides round you, spits foam and rolls along the floor in its shell (jump over it). Only a fresh eruption flips it: keep the geysers calm until the vents boil, lead it over one and press Y, then stomp its belly once. When it gets angry it rolls back too and clogs two vents with coral: blast them open with the jet (X).' },
  { kind: 'prism_gargoyle', name: 'PRISM GARGOYLE', realm: 36, sprite: 'b_prism_gargoyle0', tip: 'A winged cathedral sentinel wrapped in a colored crystal shield. Shift your lens (X) to match the color of its aura and fire a Prism Ray (Y) to shatter the shield—then stomp it while it lies dazed!' },
  { kind: 'grand_alembic', name: 'GRAND ALEMBIC', realm: 37, sprite: 'b_grand_alembic0', tip: 'A towering copper still with its lid clamped shut. When the lid rattles and opens, toss a Transmute Flask (X) in to make it foam over, then stomp it. Half beaten, it leaps, sends waves along the floor and takes two flasks!' },
  { kind: 'king_tangle', name: 'KING TANGLE', realm: 38, sprite: 'b_king_tangle0', tip: 'A ball of wool with a crown that rolls from wall to wall: jump over it. When it stops, out of breath, its loose end comes out: pull it (Y) and it falls apart. Stomp it before it winds itself up. Half beaten, it leaps at you, sends waves along the lawn and takes two pulls!' },
  { kind: 'grand_franker', name: 'GRAND FRANKER', realm: 39, sprite: 'b_grand_franker0', tip: 'A flying franking machine that presses whatever is under it. Stamp a parcel (X), stand under the machine until it takes aim, and trade places (Y): it jams on the parcel. Then jump on it. Half beaten, it aims faster and drops paper darts.' },
  { kind: 'bonehorn', name: 'OLD BONEHORN', realm: 40, sprite: 'b_bonehorn0', tip: 'It paws the ground and charges until its horns stick in the wall: leap over it. While it is stuck, ram it with Nub (X) and it falls to pieces. Stomp its skull! Half beaten, it charges twice, shakes rocks off the ceiling and takes two rams.' },
];

const BY_KIND = new Map<string, BeastInfo>(BEASTS.map((b) => [b.kind, b]));

export function beastInfo(kind: string): BeastInfo | undefined {
  return BY_KIND.get(kind);
}

/** Sprite de la ficha (el primer cuadro, mirando a la derecha) */
export function beastSprite(kind: string): string {
  return `e_${kind}0`;
}

export function speciesSeen(prog: SaveProgress): number {
  const b = prog.bestiary ?? {};
  return BEASTS.filter((x) => b[x.kind]).length;
}

export function totalKills(prog: SaveProgress): number {
  let n = 0;
  for (const e of Object.values(prog.bestiary ?? {})) n += e.kills;
  return n;
}

/** ¿El enemigo se ve en pantalla? (la cámara más un pequeño margen) */
export function onScreen(w: RealmView, e: EnemyView, viewW: number, viewH: number): boolean {
  const x = e.x + e.w / 2 - w.cameraX;
  const y = e.y + e.h / 2 - w.cameraY;
  return x > -8 && x < viewW + 8 && y > -8 && y < viewH + 8;
}

/**
 * Suma especies vistas y derrotas al progreso. Devuelve el progreso nuevo (o
 * el mismo si nada cambió) y las especies descubiertas ahora.
 */
export function recordBestiary(
  prog: SaveProgress,
  seen: Iterable<string>,
  kills: ReadonlyArray<{ kind: string; golden: boolean }>
): { progress: SaveProgress; discovered: BeastInfo[] } {
  const prev = prog.bestiary ?? {};
  const next: Record<string, BestiaryEntry> = { ...prev };
  const discovered: BeastInfo[] = [];
  let changed = false;
  const touch = (kind: string): BestiaryEntry | null => {
    const info = BY_KIND.get(kind);
    if (!info) return null;
    changed = true;
    const cur = next[kind];
    if (!cur) {
      discovered.push(info);
      next[kind] = { kills: 0, golden: 0 };
    } else if (cur === prev[kind]) {
      next[kind] = { ...cur };
    }
    return next[kind];
  };
  for (const kind of seen) if (!next[kind]) touch(kind);
  for (const k of kills) {
    const e = touch(k.kind);
    if (!e) continue;
    e.kills++;
    if (k.golden) e.golden++;
  }
  if (!changed) return { progress: prog, discovered };
  return { progress: { ...prog, bestiary: next }, discovered };
}

/** Limpia el bestiario leído del almacenamiento */
export function sanitizeBestiary(raw: unknown): Record<string, BestiaryEntry> {
  const out: Record<string, BestiaryEntry> = {};
  if (!raw || typeof raw !== 'object') return out;
  for (const [kind, v] of Object.entries(raw as Record<string, unknown>)) {
    if (!BY_KIND.has(kind) || !v || typeof v !== 'object') continue;
    const o = v as Partial<BestiaryEntry>;
    const kills = typeof o.kills === 'number' && o.kills > 0 ? Math.floor(o.kills) : 0;
    const golden = typeof o.golden === 'number' && o.golden > 0 ? Math.min(kills, Math.floor(o.golden)) : 0;
    out[kind] = { kills, golden };
  }
  return out;
}
