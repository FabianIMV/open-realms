# Open Realms — plans for later

> **Status:** part 2 mostly done (engine 3.27.0). Game texts went English in 3.25, and the docs, screenshots and trailer followed with 3.27. Part 1 is still pending.
> Golden rule 5 in [`AGENTS.md`](AGENTS.md) now says English for game texts, code comments and commit messages.

Two jobs:

1. [Rename the Expo project](#1-rename-the-expo-project) to `open-realms`, at the next native build. **Pending.**
2. [Move the whole project to English](#2-move-the-project-to-english): game texts and docs are done; old code comments, check labels and identifiers are left.

The GitHub repository is already renamed: **`fabianimv/open-realms`**.

---

## 1. Rename the Expo project

### Where things stand

| Setting | Current value | Where |
|---|---|---|
| Display name | `Open Realms` (already set; shows up with the next build) | `app.json` → `expo.name` |
| Slug | `super-plomero-bros` | `app.json` → `expo.slug` |
| EAS project id | `1c173fbb-2457-45dd-aed2-33e47a35d155` | `app.json` → `extra.eas.projectId` and `updates.url` |
| iOS bundle id | `com.fabianimv.superplomerobros` | `app.json` → `ios.bundleIdentifier` |
| Android package | not set | `app.json` → `android.package` |

### Why it waits

The `slug` must match the EAS project that `projectId` points to. Changing only the slug in `app.json` makes `eas update` fail (and the **Publish update** workflow with it). And the phone that has the app installed only receives OTA updates from the project it was built with. So the rename goes together with a new native build.

### Steps

1. **The name people see (no build, no risk):** expo.dev → the project → *Settings* → display name: `Open Realms`. It only changes how the project is shown. The slug, the `projectId` and the updates stay the same, so nothing changes in `app.json`. The slug itself can't be renamed ([expo.fyi](https://expo.fyi/eas-project-id)). For most purposes this is enough; skip step 2.
2. **Only if the slug has to change too, create a new project:**
   1. In `app.json`, set `"slug": "open-realms"` and remove `extra.eas.projectId` and `updates.url`.
   2. Run `eas init`. It creates the `open-realms` project and writes the new `projectId`.
   3. Run `eas update:configure`. It writes the new `updates.url`.
   4. Run `eas build -p ios --profile production` (or `preview`) and install the new build.
   5. The old installed app stays on the old project and stops getting updates. Delete it once the new one works.
3. **Display name:** `"name": "Open Realms"` is already in `app.json`. It's the name under the icon. It only changes with a new build.
4. **Bundle id (optional):** `com.fabianimv.openrealms` looks nicer, but it is a *different app* for iOS: a new App Store Connect / TestFlight record, and the saved games (AsyncStorage) of the old app don't carry over. Players never see the bundle id. **Recommendation: keep `com.fabianimv.superplomerobros`** unless the game goes to the App Store under the new name. If it changes, the **save backup code** (Settings on the title screen → Share save code, then Restore from code in the new app) carries every saved game over.
5. **CI:** `.eas/workflows/publish-update.yml` runs in the Expo project that this repository is connected to (expo.dev → the project → *GitHub*). A new project needs that connection again, and the old one has to be disconnected.

If the native module gets renamed (see step 5 of part 2), do it in the same release as this build, so only one new install is needed.

---

## 2. Move the project to English

### What's done

- **Game texts (3.25):** every text the player sees, in the engine (dialogue, signs, hints, toasts, guardian names) and the client (title screen, pause, map, achievements, medals, Bestiary, Wardrobe, music room, realm names, song titles, HUD).
- **Docs (3.27):** `README.md`, `AGENTS.md` and `GEMINI.md`, with golden rule 5 switched to English.
- **Screenshots and trailer (3.27):** everything in `docs/screenshots/` and `docs/media/trailer.gif` was regenerated from the English game.

### What's left

- **Code comments** in Rust and TypeScript (about 100 files still have Spanish comments). Translate them little by little, never in the same PR as a logic change.
- **Check labels** in `scripts/verify-reinos.ts` (~200 lines) and some test names and messages in `rust/reinos-engine/src/tests.rs`.
- **Workflow comments** and the bot's commit message in `.github/workflows/*.yml`, only with the owner's OK (golden rule 7).
- **Identifiers** (optional, step 5 below).

### Original size of the job (rough count on 2026-12-08, before the move)

| Area | Amount | Where |
|---|---|---|
| Engine texts (Rust) | ~1,500 string literals | `rust/reinos-engine/src/gen/*.rs`, `sim/*.rs`: NPC dialogue, signs, chests, hints, toasts, guardian names |
| Client texts (TypeScript) | ~1,000 string literals | `src/ui/*`, `src/game/achievements.ts`, `bestiary.ts`, `medals.ts`, `outfits.ts`, realm names in `src/game/types.ts`, song titles in `src/audio/songs.ts`, HUD in `src/game/render/` |
| Verification messages | ~370 check labels | `scripts/verify-reinos.ts` (labels only; almost no check compares game text). One test in `rust/reinos-engine/src/tests.rs` compares a hint (`"Llévasela"`) |
| Code comments | most files | Rust and TypeScript |
| Docs | 3 files + workflow comments | `README.md`, `AGENTS.md`, `GEMINI.md`, `.github/workflows/*.yml` |

Saved games are not affected: `save.rs` stores numbers and flags, not text. And they are guarded: `npm run verify` loads real saves from engine 3.24 (`scripts/fixtures/saves-3.24.json`, all 18 realms plus progress and settings) and fails if anything is lost, if a storage key changes, or if a saved id (outfit, achievement, stat, Bestiary species) disappears. Never regenerate that file.

### Suggested order

One PR per step, each one with the **Motor Rust** check green before merging.

1. ~~**Docs.**~~ Done in 3.27.
2. ~~**Client texts (TypeScript).**~~ Done in 3.25. The check labels in `scripts/verify-reinos.ts` are still Spanish: translate them whenever it's convenient.
3. ~~**Engine texts (Rust).**~~ Done in 3.25.
4. **Code comments.** Can be done little by little, in any order.
5. **Identifiers (last, riskiest):**
   - Crate `rust/reinos-engine` (`reinos_engine`) → `open-realms-engine` (`open_realms_engine`). Also `libreinos_engine.a` in `scripts/build-rust-ios.sh`.
   - Generated `src/engine/generated/reinosEngine.js` → `openRealmsEngine.js`: `scripts/build-engine-js.mjs`, `src/engine/jsEngine.ts`, and `ENGINE_JS` in `.github/workflows/engine.yml` (owner's OK needed).
   - Engine version prefix `reinos-abiertos-rust` → `open-realms-rust` (`VERSION` and `VERSION_CSTR` in `lib.rs`; `verify-reinos.ts` checks the engine name). It's safe at any time: like with every version bump, the installed app runs the JS engine until the next native build brings a native engine with the same version.
   - Native module `modules/reinos-rust` (`ReinosRust`, `ReinosRustModule.swift`, `ReinosRust.podspec`) → `open-realms-rust` / `OpenRealmsRust`. Needs a new native build: do it together with part 1.
   - `package.json` name `reinos-abiertos` → `open-realms`; `scripts/verify-reinos.ts` → `scripts/verify-realms.ts` (and the `verify` npm script).
   - FFI function prefixes (`pe_*`, `reinos_*`) can stay; nobody sees them.
   - ⚠️ **Do not rename the AsyncStorage keys** (`@reinos_abiertos_*` in `src/storage/saveStorage.ts`): players would lose their progress and saved games. If new names are really wanted, add a one-time migration (read the old key → write the new one → delete the old one).

### Things to watch

- **Screenshots and trailer** are already in English. If a realm changes, regenerate them with `npm run preview:frames` and `bash scripts/preview/clips.sh`.
- **Text length:** English is usually shorter, but still check the title screen cards and HUD boxes on small screens (667×375).
- **Both languages?** Keeping Spanish *and* English would need a language setting, and the engine would have to send message ids instead of finished text. That is a much bigger refactor; English only is the simple path.

### Done when

- [ ] Expo project is `open-realms`, the app shows **Open Realms** under the icon, and OTA updates arrive.
- [x] No Spanish text left in the game, and `npm run verify` passes.
- [x] README, AGENTS and GEMINI in English, and golden rule 5 says English.
- [x] Screenshots and trailer regenerated.
- [ ] Code comments and check labels in English.
- [ ] Identifiers renamed (optional), with saved games still loading.
