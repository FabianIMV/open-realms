# Guide for AI agents (Gemini, Claude and others)

How to work on this repository **without a local machine**: you edit the code and GitHub Actions builds, tests and publishes it.

## Are you an agent without a terminal? (for example, Gemini with the GitHub connector)

**You don't need to build anything, install Rust or `wasm-pack` (this project doesn't use it), or run `eas update`.** You only edit files and open a PR; the cloud does the rest. This is how a complete change gets published, for example a new power:

1. Create a branch from the latest `main` (for example, `gemini/super-jump`).
2. Edit the Rust and/or TypeScript code following the [recipe](#recipe-adding-something-to-the-engine). **Don't touch `src/engine/generated/reinosEngine.js`**: even if you change Rust, the cloud regenerates that file.
3. If you changed anything in Rust, **bump the engine version** (step 6 of the recipe). It's mandatory, see golden rule 3.
4. Open a PR against `main`. The **Motor Rust** check runs on its own: `cargo test`, builds the engine, checks the types and plays the 30 realms.
5. If the check fails, read the job log in *Actions* (if your tools can't show it, ask the owner to copy the error for you), fix it on the same branch and push again.
6. With the check green, merge the PR if the owner asked you to (or ask them to do it).
7. Done: when it reaches `main`, the cloud rebuilds `reinosEngine.js`, pushes it in a bot commit and publishes the update with **EAS Update**. Nothing else to do.

## The project in 30 seconds

- **Open Realms**: an open-world 2D pixel-art platformer for iPhone (Expo SDK 58, React Native, Skia), in landscape. The hero is **Rumbo**, an original explorer with an aviator cap, goggles and a scarf (art in `game/sprites/art.ts`, colors in `PLAYER_PAL` in `game/sprites/palette.ts`).
- **All the game logic lives in a Rust engine** (`rust/reinos-engine`). It's compiled to JavaScript for Expo Go (`src/engine/generated/reinosEngine.js`) and as a native library in the EAS builds.
- The TypeScript client (`src/`) only draws, plays the music and reads the controls.
- It's an **original** game: don't use names, characters, music or art from existing games.

## Golden rules

1. **Never edit `src/engine/generated/reinosEngine.js`.** It's a generated file (1.7 MB); the cloud regenerates it on its own. If it shows up in a conflict, keep the `main` version.
2. **Work on your own branch and open a PR against `main`.** Create the branch from the latest `main` (suggestion: `gemini/<topic>`). Don't commit directly to `main`.
3. **If you change the Rust engine, always bump its version** (`VERSION` and `VERSION_CSTR` in `src/lib.rs`, and `version` in `Cargo.toml`). The installed app only uses its native engine if it has exactly the same version as the JS engine that arrives through EAS Update; otherwise it uses the JS one. With the version bumped, phones always run the new logic.
4. **Before merging, the PR's «Motor Rust» check has to be green.** If it fails, open the job log in the *Actions* tab (the failed step says which test or which realm), fix it on the same branch and push again.
5. **Game texts, code comments and commit messages in English.** Many older code comments and the check labels in `scripts/verify-reinos.ts` are still in Spanish: translate them little by little when you touch a file, never in a PR that also changes logic. Every new text the player sees also needs its Spanish in `src/i18n/es.ts` (the language selector): `npm run verify` lists the missing ones. Texts with numbers or names inside (`format!`) need a template in `src/i18n/index.ts`, and in the client you write them with `trf('Text {0}', value)`.
6. **Don't add dependencies to the Rust crate.** The engine uses none at runtime and everything has to compile to `wasm32` and then to JavaScript with `wasm2js`.
7. **Don't touch `.github/workflows/` or the secrets** unless the repository owner asks for it.
8. **Players' saved games are never lost.** Don't change the AsyncStorage keys (`src/storage/saveStorage.ts`) or the ids that get saved (outfits, achievements, stats, Bestiary species), and `save.rs` must keep reading old saves. `npm run verify` loads the real saves in `scripts/fixtures/saves-3.24.json` and fails if anything is lost. That file is never regenerated.

## What the cloud does

- **Motor Rust** (`.github/workflows/engine.yml`), on every PR and every push to `main`: `cargo test` → rebuilds `reinosEngine.js` → `npm run typecheck` → `npm run verify` (plays the 30 realms with the freshly built engine). On `main`, if the JS changed, it pushes it in an automatic commit by `github-actions[bot]`.
- **EAS Update** (`.github/workflows/eas-update.yml`): when Motor Rust finishes successfully on `main`, it publishes the game's OTA update. If anything fails, nothing is published.

## Code map

**Rust engine** (`rust/reinos-engine/src/`):

| File | What it contains |
|---|---|
| `lib.rs` | `pe_*` FFI API (create, step a frame, snapshot, save/load, travel, debug) and `VERSION` |
| `types.rs` | World, player, enemies, tiles (`tile::*`), hardness (`tile_hardness`), upgrades |
| `gen/` | One generator per realm: `roots.rs` R-1, `ink.rs` R-2, `magnet.rs` R-3, `storm.rs` R-4, `clock.rs` R-5, `music.rs` R-6, `ice.rs` R-7, `volcano.rs` R-8, `mirror.rs` R-9, `bubble.rs` R-10, `lantern.rs` R-11, `garden.rs` R-12, `observatory.rs` R-13, `workshop.rs` R-14, `dunes.rs` R-15, `dreams.rs` R-16, `fireworks.rs` R-17, `railway.rs` R-18, `tides.rs` R-19, `seasons.rs` R-20, `globe.rs` R-21, `bamboo.rs` R-22, `manor.rs` R-23, `temple.rs` R-24, `reverie.rs` R-25, `halls.rs` R-26, `cartridge.rs` R-27, `plaza.rs` R-28, `fair.rs` R-29, `flipper.rs` R-30. `veins.rs` adds veins, the Miner and the Vein Cave to all of them (3.11). `mod.rs` initializes the world |
| `sim/mod.rs` | 60 Hz loop: input, physics, collisions |
| `sim/tools.rs`, `sim/drill.rs` | X/Y tools, drill, stomp and Super Drill |
| `sim/actors.rs` | Enemies and guardians |
| `sim/interact.rs` | Chests, villagers, shop, shrines and on-screen hints |
| `sim/build.rs`, `power.rs`, `brawl.rs`, `fishing.rs`, `rematch.rs` | Building, Prism Star and golden enemies, Combat Challenge, fishing, guardian rematch (gong and fury mode, 3.16) |
| `sim/storm.rs`, `clock.rs`, `music.rs`, `ice.rs`, `volcano.rs`, `mirror.rs`, `bubble.rs`, `lantern.rs`, `garden.rs`, `observatory.rs`, `workshop.rs`, `dunes.rs`, `dreams.rs`, `fireworks.rs`, `railway.rs`, `tides.rs`, `seasons.rs`, `globe.rs`, `bamboo.rs`, `manor.rs`, `temple.rs`, `reverie.rs`, `halls.rs`, `cartridge.rs`, `plaza.rs`, `fair.rs`, `flipper.rs` | Mechanics of R-4 to R-30 (`mirror.rs`: Sun and Moon mirrors, crossing and reflected light; `bubble.rs`: bubbles, bubblers and the float bubble; `lantern.rs`: lanterns, flash, light blocks and shadow walls; `garden.rs`: shrinking and growing, mouse holes, leaves, cookies, brambles and the Beetle; `observatory.rs`: flipped gravity, plates, meteorites, quartz, shooting stars and the Comet; `workshop.rs`: paper scissors and glue, folds that give way, reams, origami and the Monarch Crane; `dunes.rs`: shovel and pour, loose sand that falls and slides, quicksand, sandfish, roller beetles, vultures and the Hourglass Scorpion; `dreams.rs`: lullaby and alarm clock, sleeping critters that become solid clouds, takeoff, nightmare thorns that bloom, bouncy pillows, walking alarm clocks and The Insomniac; `fireworks.rs`: spark and rocket, fuses the fire runs along, powder that explodes in a chain, mortars that launch you, embers you can stand on, firecrackers, dancing sparks, pinwheels and the Powder Phoenix; `railway.rs`: mine cart that runs on its own along the rails, rails you lay, switches that launch the cart, coal walls, track runners, cinderlings, puffs and the Iron Express; `tides.rs`: the tide rising and falling across three levels, rafts that float with the water, giant clams that only open underwater, mudskippers, tide stars, sawfish and the Bellshell King; `seasons.rs`: the wheel of the year that changes the season, flowers that open in spring, canopies you walk on in summer, leaf piles that bounce in autumn, snow and ice in winter, bumblebees, hedgehogs, frostlings and the Elder Stag; `globe.rs`: tilting the snow globe left and right, gift boxes that slide downhill and drop into gaps, the scale that only weighs gifts, sled hares, gumdrops, snow sprites and the Gingerbread Golem; `bamboo.rs`: watering bamboo shoots so they grow and lift you, felling stalks that fall as bridges, mist frogs, kite sparrows, nut monkeys and the Jade Mantis; `manor.rs`: ghost form that drifts through haunted walls and stands on ectoplasm, possessing rattle armors (heavy enough for the iron plates that raise the gates) and belfry bats (they fly), sheet specters that flee from a ghost and the Phantom Duke; `temple.rs`: the hourglass that rewinds (X) or ages (Y) the thing in front of you, rubble that stands back up as a wall and walls that crumble, rotten planks that are mended and rot again, saplings that grow into trees and ancient trees you stand on, sun scarabs (an egg or a fossil), dust mummies, glyph hawks and the Eon Sphinx, which falls into its pit when you age the bridge under it; `reverie.rs`: blinking (X) between the dream layer and the waking layer (each layer's tiles and critters are only real in their own, and a block never appears where you stand: it waits in `blink_pending`), the memory door (Y) you plant and step back through, floatie tellies, pool duckies, daydream moths, doorlings and the Dreaming Set, which only a drop from the walkway of dreams hurts; `halls.rs`: the light switch (X) that turns the whole realm dark or lit (the lights are never saved and come back on with fast travel and respawns), filing cabinets that shuffle one cell at a time towards you in the dark and stop next to you, the chalk (Y) that opens a nearby seam (a connected run of `SEAM` becomes `SEAM_OPEN`; open seams and moved cabinets are saved as changed tiles, the marks under the `tiza` key and the counters under `zumbido`) or leaves a chalk mark, the Looping Hallway that sends you back `LOOP_PERIOD` columns until a mark is drawn inside it, flicker tubes that fall in the dark, swivel chairs that roll in the dark, caution hoppers that freeze in the dark, buzzflies that follow your glow, and Old Flicker, which only falls from its ceiling rail in the dark and is hurt by a stomp while it lies dazed; `cartridge.rs`: copy (Y) puts the data block next to you on the clipboard and paste (X) places a copy in front of you, at most `MAX_PASTED` copies at once (the oldest dissolves); pasted copies are never saved and are normalized back to the empty tile on load, travel and respawn, while the clipboard is saved under `portapapeles` and the counters under `cartucho`; static is a non-solid hazard sea that hurts and scrambles crates, data bricks are plain solid ground, bounce bytes launch you very high, heavy bytes fall, crush critters and press byte plates that open their glitch gates for good; pixel mites, lag ghosts that snap back, checker slimes that split, scanline bats that are only solid while their line is lit, and the Fragmented Sprite, which can't be stomped: copy a shard from its orbit and paste it into the Checksum Altar to hurt it; `plaza.rs`: the flip (X) that reverses every escalator and moving walkway at once (`esc_flipped` is realm state only: it is never saved and is reset with the cart by `plaza_reset` on travel and respawn), escalators as diagonal conveyors (`carry_player` carries you along the steps and lifts you over each riser while one runs up; on one that runs down you can't jump), the shopping cart (Y drops one `Trolley`, Y again calls it back; it is pushable, rideable, carried by belts, presses `CART_PLATE`s only when it rolls fast and raises the `SHUTTER`s linked in `shutter_links` for good, which are saved as changed tiles), runaway carts that tip over on a flip, floor sweepers that shove you, mannequins that only move while you look away, food court gulls that snatch orbs, and the Marble Bust, which can't be stomped: flip the decks while it rolls toward the gap and they carry it into the fountain; the counters are saved under `plaza`; `fair.rs`: the air pump (X pumps the inflatable you face or stand on, Y lets its air out; `PUFF_*`, `DOME_*` and `TUBE_*` tiles in three stages, flat = walk-through skin, puffy = soft block, taut = bouncy; a whole connected inflatable changes at once, and pumping a taut one makes it wobble back to puffy), bounce domes that throw you higher when taut, tube bridges, balloon platforms (`w.balloons`) that rise when taut and sink when flat, the ball pit (`BALL_PIT`: you sink slowly and swim up with A), balloon hounds that pop small first, jacks-in-the-crate, streamer snakes with a paper tongue, bouncing balls, and Grand Puff, which can't be stomped: after a big bound it sits dazed and three pumps on its tail valve from behind burst a seam (the valve makes it angry); the air is never saved and the counters are saved under `feria`); `flipper.rs` R-30: X swings every left flipper and Y every right one (stand on one and swing to be launched, higher near the tip, a PERFECT FLIP if you swing as you land), pop bumpers and slingshots, rollover lanes that light their letters and open their gate when a group is lit, drop targets (`DROP_TARGET`) knocked down by steel balls or stomps that open their bank's gate, plungers (hold down to pull back), heavy steel balls that roll to the flipper tips and bowl over critters, and the Jackpot Warden, which stomps can't hurt: three steel balls through its shield onto its chest targets make a JACKPOT, three jackpots beat it; flippers, balls, bumpers and plungers are never saved, gates and targets live in the tiles, and the counters are saved under `flipper`) |
| `sim/home.rs` | The houses (3.32 in Root Village, 3.33 in every realm): each house decor (`HouseA`/`HouseB`) a realm places becomes an enterable house, the first `houses_in(level)` of them in placement order (`HOUSES`: R-1 has 2, every other realm 1; at most 4). Sealed rooms in 16 extra rows under the map (`mapRows` tells the client where the real map ends; room i starts at column `20 + 60*i`), doors (▲), decorating (X/Y on a spot, pattern book, buying previews with orbs), the furniture/wallpaper/floor catalog with its unlock rules, names (`house_name`) and starter looks (`starter_look`) per realm, and the save keys: `homea`/`homeb` (R-1), `home<n>` (realm R-n, a second house `home<n>b`), shared `homeown` (furniture owned) and `homeprog` (`homeonly=1` loads just the houses; a realm ignores other realms' keys). The client keeps every realm's layout in `progress.home` too |
| `json.rs` | Snapshot and per-frame changes as JSON for TypeScript (camelCase keys) |
| `save.rs` | Compact save format. New fields must be optional when reading, so old saves don't break |
| `tests.rs` | `cargo test` tests |

**TypeScript client** (`src/`):

| File | What it contains |
|---|---|
| `game/types.ts` | View types: they must match what `json.rs` emits |
| `game/realmBridge.ts` | Applies the engine's snapshot and changes |
| `game/render/renderer.ts` | Draws the world and the HUD with Skia (`minimap.ts`: minimap) |
| `game/sprites/homeArt.ts` | Furniture, wallpapers and floors of the houses (`HOME_SPRITES` maps the saved furniture ids to sprites; `hm_window@<realm>` is each realm's window) |
| `game/sprites/flipperArt.ts` | 3.39: R-30 critters (tilt gremlin, pop bug, rail roller, score sprite), the Jackpot Warden (`b_jackpot_warden0..3`: idle, hurt, tilted), the lucky token and the arcade decor (neon arrow, scoreboard, gear spring, arcade stool); its tiles (playfield floor, cabinet wall, chrome rail, drop targets, lane gate) are in `tiles.ts` |
| `game/sprites/fairArt.ts` | 3.38: R-29 critters (balloon hound, jack-in-the-crate, streamer snake, bouncing ball), Grand Puff (`b_grand_puff0..5`), the ring-toss hoop and the fair decor (bunting pole, candy tent, balloon bunch, Ferris wheel, prize stand); its tiles (boardwalk, candy-striped and quilted walls, the inflatables in every stage with rounded edges by neighbour mask, the ball pit) and the vein colors are in `tiles.ts` |
| `game/sprites/plazaArt.ts` | 3.37: R-28 critters (runaway cart, floor sweeper, mannequin, food court gull), the Marble Bust, your shopping cart (`o_trolley`), the arcade token and the mall decor; its tiles (marble, escalator steps with their arrows, walkways, shutters, cart plates) are in `tiles.ts` |
| `game/sprites/houseThemes.ts` | 3.33: each realm's house colors (outside `d_house_a@<realm>`/`d_house_b@<realm>` in `decor.ts`, window and room backdrop). A realm without an entry uses the Root Village look |
| `game/sprites/` | Pixel art in ASCII and procedural, one file per realm. The app icons (`assets/`) come from `scripts/build-icons.ts` |
| `audio/` | Chiptune tracker (`songs.ts`) and sound effects |
| `ui/` | Title screen, pause, map, achievements, Bestiary, Wardrobe and music room |
| `controls/ArcadeTouchControls.tsx` | Touch controls |
| `game/achievements.ts`, `game/medals.ts`, `game/bestiary.ts` | Achievements, medals and Bestiary pages (every new enemy species needs its page: `npm run verify` checks it) |
| `game/outfits.ts` | Wardrobe outfits: one per realm (won by beating its guardian) and 4 specials. If you add a realm, add its outfit: `npm run verify` checks it. An outfit only changes the letters `r R w y Y b B u` of Rumbo's art and is repainted inside the atlas (`setPlayerOutfit` in `render/assets.ts`) |
| `i18n/` | Language selector: `tr`/`trf` translate the English texts to the chosen language right before they are drawn. `es.ts` is the Spanish dictionary (keyed by the English text) and `index.ts` has the templates for engine texts with numbers or names inside |

**Scripts**: `scripts/verify-reinos.ts` (the `npm run verify` check), `scripts/build-engine-js.mjs` (Rust → JS) and `scripts/preview/` (README screenshots and clips).

## Recipe: adding something to the engine

1. A new field in `types.rs`, initialized in `gen/mod.rs`.
2. The logic, in the matching `sim/` file.
3. If the client needs to see it: `json.rs` → `src/game/types.ts` → `realmBridge.ts` → `renderer.ts`.
4. If it must be saved: `save.rs` (optional when reading).
5. A test in `tests.rs` and, if it's a realm mechanic, a check in `scripts/verify-reinos.ts`.
6. Bump the version: `VERSION` and `VERSION_CSTR` in `src/lib.rs`, `version` in `Cargo.toml` (the cloud updates `Cargo.lock` on its own) and the version in the `README.md` header.
7. Describe what's new in the `README.md`.
8. Add the Spanish of every new text to `src/i18n/es.ts` (and a template in `src/i18n/index.ts` for `format!` texts). `npm run verify` tells you which ones are missing.

## Recipe: giving a realm its house (R-31, R-32...)

1. In the realm's `gen/<realm>.rs`, put a `HouseA` or `HouseB` decor on solid ground near the start, **before** any other house decor of that realm (the first ones placed get the door). Keep its door (the decor's center, on the ground) away from paths, chests, villagers, shrines, trials and fishing spots; `every_house_door_is_on_safe_reachable_ground_away_from_things` in `tests.rs` checks it. Nothing else is needed: the rooms, the extra rows (`mapRows`) and the save key `home<n>` (n = realm number) come on their own.
2. Optional, in `sim/home.rs`: a name in `house_name` (default "COTTAGE"), a starter wallpaper/floor in `starter_look` (default the R-1 look), and an entry in `HOUSES` if the realm has more than one house (the next house decors placed get doors too; keys `home<n>b`, `home<n>c`...).
3. Optional, in `src/game/sprites/houseThemes.ts`: the realm's colors (outside, window, backdrop).
4. The Spanish of the house name in `src/i18n/es.ts`.

## Debugging

- `pe_debug(handle, cmd, arg)` in `lib.rs`: 1 activates the shrines, 2 sets the day/night clock, 3 wakes up the guardian, 4 sets the orbs, 5 places the player (`col << 16 | foot row`), 6 gives the magnet and the map, 7 gives the Diamond Drill, 8 gives the Lightning Vine, 9 sets the drill upgrades (bits: 1 Wide Bit, 2 Vein Detector, 4 Turbo Drill), 10 beats the guardian instantly (to test the rematch gong), 11 sets the sheets of paper you carry in R-14 (0 to 3), 12 sets the handfuls of sand you carry in R-15 (0 to 5), 13 sets the tide instantly in R-19 (0 low, 1 mid, 2 high), 14 sets the season instantly in R-20 (0 spring, 1 summer, 2 autumn, 3 winter), 15 sets the tilt of the globe instantly in R-21 (0 left, 1 level, 2 right), 16 grows the bamboo in a column to its full height in R-22 (arg = column), 17 sets your form in R-23 (0 your body, 1 a ghost, 2 a ghost that possesses the nearest armor or bat), 18 rewinds or ages the thing in one cell in R-24 (arg = `col << 16 | row << 1 | older`; it returns 1 if something changed), 19 drives the houses of the current realm (`arg & 0xff`: a house index enters it (R-1: 0 Rumbo's house, 1 the guest cottage; other realms: 0 their cottage), an index past the last house (R-1: 2, others: 1) goes back outside; with `arg >> 16` = id + 1 it instead places that piece on spot `(arg >> 8) & 0xff` of house `arg & 0xff` (0-3 floor spots, 4-6 wall spots, 7 wallpaper, 8 floor; id 0 empties a spot) and marks it owned), 20 closes (1) or opens (0) your eyes at once in R-25 (the layers swap as with X, without the cooldown), 21 switches the lights off (1) or on (0) at once in R-26 (without the cooldown or the sound), 22 sets the clipboard in R-27 (0 empty, 1 data brick, 2 bounce byte, 3 heavy byte), clearing both cooldowns (returns 0 outside R-27 or for a bad value), 23 sets the escalators and walkways in R-28 (0 their own way, 1 flipped) at once, without the cooldown or the chime (returns 0 outside R-28 or for a bad value), 24 sets the air of the whole inflatable at a cell in R-29 (`col << 16 | row << 2 | stage`, stage 0 flat, 1 puffy, 2 taut), without the cooldown (returns 0 outside R-29, on a cell that isn't an inflatable or for a bad stage), 25 swings the flippers in R-30: 1 the left ones, 2 the right ones, 3 both (returns 0 outside R-30 or for a bad value). Useful in tests and in `verify-reinos.ts`.
- With a machine: `cargo run -q --example dump -- <realm> c0 r0 c1 r1` prints a chunk of the map as ASCII.

## If you have a machine

```bash
npm ci
npm run rust:test      # cargo test
npm run engine:build   # Rust -> reinosEngine.js (Rust 1.97.0 + target wasm32-unknown-unknown)
npm run typecheck
npm run verify
```

## Working in parallel

Each agent works on its own branch (Claude uses `fmv/…` branches). Before starting a task, create the branch from the latest `main`. One PR per topic, with a description of what changes and how it was tested.

## Plans for later

[`FUTURE.md`](FUTURE.md) keeps what's left of the move to English: renaming the Expo project to `open-realms` at the next native build, translating the remaining code comments and check labels, and (optionally) renaming the identifiers.
