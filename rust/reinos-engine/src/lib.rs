// ============================================================================
// reinos-engine: motor Rust de REINOS ABIERTOS 3.0
// - Nativo (iOS dev build): staticlib + C-ABI (reinos_*), módulo Expo ReinosRust.
// - Expo Go: el mismo código compilado a wasm32 y luego a JavaScript (wasm2js),
//   expuesto con la API pe_* (handles u32, buffer de salida reutilizable).
// ============================================================================

pub mod gen;
pub mod json;
pub mod save;
pub mod sim;
pub mod types;

#[cfg(test)]
mod reach;
#[cfg(test)]
mod reach_tests;
#[cfg(test)]
mod tests;

use std::collections::HashMap;
#[cfg(not(target_arch = "wasm32"))]
use std::ffi::CString;
#[cfg(not(target_arch = "wasm32"))]
use std::os::raw::c_char;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock};

pub use gen::build_realm_world;
use types::{RealmInput, RealmWorld};

static NEXT_HANDLE: AtomicU32 = AtomicU32::new(1);
static WORLDS: OnceLock<Mutex<HashMap<u32, RealmWorld>>> = OnceLock::new();

fn worlds() -> &'static Mutex<HashMap<u32, RealmWorld>> {
    WORLDS.get_or_init(|| Mutex::new(HashMap::new()))
}

pub const VERSION: &str = "reinos-abiertos-rust 3.54.0";
#[cfg(not(target_arch = "wasm32"))]
static VERSION_CSTR: &[u8] = b"reinos-abiertos-rust 3.54.0\0";

fn create(level_index: u32) -> u32 {
    let id = NEXT_HANDLE.fetch_add(1, Ordering::Relaxed);
    let world = build_realm_world(level_index as usize);
    if let Ok(mut map) = worlds().lock() {
        map.insert(id, world);
    }
    id
}

fn destroy(handle: u32) {
    if let Ok(mut map) = worlds().lock() {
        map.remove(&handle);
    }
}

fn snapshot(handle: u32) -> String {
    match worlds().lock() {
        Ok(map) => match map.get(&handle) {
            Some(w) => w.to_snapshot_json(),
            None => "{\"error\":\"invalid_handle\"}".to_string(),
        },
        Err(_) => "{\"error\":\"lock_poisoned\"}".to_string(),
    }
}

fn step(handle: u32, input_bits: u32, view_w: f32, view_h: f32) -> String {
    let input = RealmInput::from_bits(input_bits);
    match worlds().lock() {
        Ok(mut map) => match map.get_mut(&handle) {
            Some(w) => {
                let events = w.step(input, view_w, view_h);
                w.to_step_json(&events, view_w, view_h)
            }
            None => "{\"error\":\"invalid_handle\"}".to_string(),
        },
        Err(_) => "{\"error\":\"lock_poisoned\"}".to_string(),
    }
}

fn teleport(handle: u32, shrine_index: u32) -> bool {
    if let Ok(mut map) = worlds().lock() {
        if let Some(w) = map.get_mut(&handle) {
            return w.teleport_to_shrine(shrine_index as usize);
        }
    }
    false
}

fn save(handle: u32) -> String {
    match worlds().lock() {
        Ok(map) => map
            .get(&handle)
            .map(|w| w.to_save_string())
            .unwrap_or_default(),
        Err(_) => String::new(),
    }
}

fn load(handle: u32, text: &str) -> bool {
    if let Ok(mut map) = worlds().lock() {
        if let Some(w) = map.get_mut(&handle) {
            return w.apply_save(text);
        }
    }
    false
}

#[cfg(not(target_arch = "wasm32"))]
fn to_c(s: String) -> *mut c_char {
    CString::new(s)
        .unwrap_or_else(|_| CString::new("{}").unwrap())
        .into_raw()
}

// ----------------------------------------------------------------------------
// API C nativa (iOS). Se mantienen las firmas u64 del módulo Swift existente.
// ----------------------------------------------------------------------------

#[cfg(not(target_arch = "wasm32"))]
#[no_mangle]
pub extern "C" fn reinos_engine_version() -> *const c_char {
    VERSION_CSTR.as_ptr() as *const c_char
}

#[cfg(not(target_arch = "wasm32"))]
#[no_mangle]
pub extern "C" fn reinos_realm_create(level_index: u32) -> u64 {
    create(level_index) as u64
}

#[cfg(not(target_arch = "wasm32"))]
#[no_mangle]
pub extern "C" fn reinos_realm_destroy(handle: u64) {
    destroy(handle as u32);
}

#[cfg(not(target_arch = "wasm32"))]
#[no_mangle]
pub extern "C" fn reinos_realm_snapshot(handle: u64) -> *mut c_char {
    to_c(snapshot(handle as u32))
}

#[cfg(not(target_arch = "wasm32"))]
#[no_mangle]
pub extern "C" fn reinos_realm_step(
    handle: u64,
    input_bits: u32,
    view_w: f32,
    view_h: f32,
) -> *mut c_char {
    to_c(step(handle as u32, input_bits, view_w, view_h))
}

#[cfg(not(target_arch = "wasm32"))]
#[no_mangle]
pub extern "C" fn reinos_realm_teleport(handle: u64, shrine_index: u32) -> i32 {
    teleport(handle as u32, shrine_index) as i32
}

#[cfg(not(target_arch = "wasm32"))]
#[no_mangle]
pub extern "C" fn reinos_realm_save(handle: u64) -> *mut c_char {
    to_c(save(handle as u32))
}

/// Carga un guardado (texto UTF-8 terminado en NUL). 1 si se aplicó.
#[cfg(not(target_arch = "wasm32"))]
#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn reinos_realm_load(handle: u64, data: *const c_char) -> i32 {
    if data.is_null() {
        return 0;
    }
    let text = unsafe { std::ffi::CStr::from_ptr(data) };
    match text.to_str() {
        Ok(t) => load(handle as u32, t) as i32,
        Err(_) => 0,
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn reinos_string_free(ptr: *mut c_char) {
    if ptr.is_null() {
        return;
    }
    unsafe {
        let _ = CString::from_raw(ptr);
    }
}

// ----------------------------------------------------------------------------
// API para JavaScript (wasm32 → wasm2js). El texto queda en un buffer interno;
// JS lee `pe_out_ptr()` / `pe_out_len()` directamente de la memoria lineal.
// ----------------------------------------------------------------------------

static OUT: Mutex<String> = Mutex::new(String::new());

fn put_out(s: String) -> u32 {
    let len = s.len() as u32;
    if let Ok(mut o) = OUT.lock() {
        *o = s;
    }
    len
}

#[no_mangle]
pub extern "C" fn pe_out_ptr() -> u32 {
    OUT.lock().map(|o| o.as_ptr() as usize as u32).unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn pe_out_len() -> u32 {
    OUT.lock().map(|o| o.len() as u32).unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn pe_version() -> u32 {
    put_out(VERSION.to_string())
}

#[no_mangle]
pub extern "C" fn pe_create(level_index: u32) -> u32 {
    create(level_index)
}

#[no_mangle]
pub extern "C" fn pe_destroy(handle: u32) {
    destroy(handle);
}

#[no_mangle]
pub extern "C" fn pe_snapshot(handle: u32) -> u32 {
    put_out(snapshot(handle))
}

#[no_mangle]
pub extern "C" fn pe_step(handle: u32, input_bits: u32, view_w: f32, view_h: f32) -> u32 {
    put_out(step(handle, input_bits, view_w, view_h))
}

#[no_mangle]
pub extern "C" fn pe_teleport(handle: u32, shrine_index: u32) -> u32 {
    teleport(handle, shrine_index) as u32
}

#[no_mangle]
pub extern "C" fn pe_save(handle: u32) -> u32 {
    put_out(save(handle))
}

static IN: Mutex<Vec<u8>> = Mutex::new(Vec::new());

/// Reserva un buffer de entrada de `len` bytes; JS escribe ahí y llama a pe_load.
#[no_mangle]
pub extern "C" fn pe_in_alloc(len: u32) -> u32 {
    match IN.lock() {
        Ok(mut v) => {
            v.clear();
            v.resize(len as usize, 0);
            v.as_ptr() as usize as u32
        }
        Err(_) => 0,
    }
}

#[no_mangle]
pub extern "C" fn pe_load(handle: u32, len: u32) -> u32 {
    let text = match IN.lock() {
        Ok(v) => String::from_utf8_lossy(&v[..(len as usize).min(v.len())]).into_owned(),
        Err(_) => return 0,
    };
    load(handle, &text) as u32
}

/// Utilidades de depuración para vistas previas y pruebas automáticas.
/// cmd 1: activa todos los santuarios. cmd 2: fija el reloj (día/noche) a `arg`.
/// cmd 3: despierta al guardián. cmd 4: fija los orbes a `arg`.
/// cmd 5: coloca al jugador. cmd 6: imán y mapa. cmd 7: Taladro de Diamante (arg != 0).
/// cmd 8: Enredadera Relámpago (arg != 0). cmd 9: mejoras del taladro (bits:
/// 1 Broca Ancha, 2 Detector de Vetas, 4 Turbotaladro). cmd 10: vence al guardián.
/// cmd 11: hojas de papel (R-14). cmd 12: puñados de arena (R-15).
/// cmd 13: fija la marea al instante (R-19: 0 baja, 1 media, 2 alta).
/// cmd 14: fija la estación al instante (R-20: 0 primavera, 1 verano,
/// 2 otoño, 3 invierno). cmd 15: sets the tilt of the snow globe at once
/// (R-21: 0 left, 1 level, 2 right). cmd 16: grows the bamboo in column `arg`
/// to its full height at once (R-22). cmd 17: your form in the Haunted Manor
/// (R-23: 0 your body, 1 a ghost, 2 possess the nearest armor or bat).
/// cmd 18: the hourglass on one cell (R-24: arg = col << 16 | row << 1 |
/// 1 to age it, 0 to rewind it). cmd 19: the houses (3.32 in R-1, 3.33 in
/// every realm): `arg & 0xff` = the house to walk into (0 the first; in R-1
/// 0 is your house and 1 the guest cottage), a number past the last house
/// (R-1: 2, elsewhere 1, or 0xff anywhere) goes back outside; with
/// `arg >> 16` = id + 1 it places that furniture id (marked as bought) on
/// spot `(arg >> 8) & 0xff` of house `arg & 0xff` instead (0..3 floor
/// spots, 4..6 wall spots, 7 wallpaper, 8 floor; id 0 empties a spot).
/// cmd 20: your eyes in the Pastel Reverie (R-25: 0 open, 1 closed), at once
/// and without a cooldown.
/// cmd 21: the lights in the Humming Halls (R-26: 0 on, 1 off), at once and
/// without a cooldown.
/// cmd 22: the clipboard in the Corrupted Cartridge (R-27: 0 empty, 1 data
/// brick, 2 bounce byte, 3 heavy byte), with no cooldowns.
/// cmd 23: the escalators and walkways of Dusk Plaza (R-28: 0 their own way,
/// 1 flipped), at once and without a cooldown.
/// cmd 24: the air in an inflatable of Bounce Fair (R-29): `arg` =
/// `col << 16 | row << 2 | stage` (stage 0 flat, 1 puffy, 2 taut) sets the
/// whole inflatable at that cell to that stage, at once (even into you).
/// cmd 25: swings the flippers of Flipper Heights (R-30): `arg` 1 the left
/// ones, 2 the right ones, 3 both (as a tap of X, Y or both).
/// cmd 26: sets the wind of the Windmill Highlands (R-31) at once: `arg` 0
/// west, 1 calm, 2 east; the sail-bridges go where it wants them.
/// cmd 27: starts a wonder at once (3.41, any realm): `arg` 1 Orb Shower, 2
/// Moon Hop, 3 Guiding Wisp, 4 Lucky Hour, 5 Wishing Star; 0 ends it.
/// cmd 28: sets the lamp of the Shadow Playhouse (R-32) at once: `arg` 0
/// left, 1 house lights, 2 right; every shadow goes where it wants to be.
/// cmd 29: the gears of the Gearwork Foundry (R-33): `arg` 0 turns them all
/// left, 1 right (as X or Y, with jams and no cooldown); 2..5 points every
/// rotor north, east, south or west at once, unchecked.
/// cmd 30: throws the boomerang of the Boomerang Savanna (R-34) at once:
/// `arg` 0 forward, 1 up (even if one is already in the air).
/// Returns 1 if it worked.
#[no_mangle]
pub extern "C" fn pe_debug(handle: u32, cmd: u32, arg: u32) -> u32 {
    if let Ok(mut map) = worlds().lock() {
        if let Some(w) = map.get_mut(&handle) {
            match cmd {
                1 => {
                    for s in &mut w.shrines {
                        s.active = true;
                    }
                }
                2 => w.clock = arg,
                3 => {
                    // Despierta al guardián (como si se hubieran reunido los objetivos)
                    for f in &mut w.fragments {
                        f.taken = true;
                    }
                    for b in &mut w.beacons {
                        b.lit = true;
                    }
                    for r in w.rods.iter_mut().filter(|r| !r.arena) {
                        r.charged = true;
                    }
                    let mut evs = Vec::new();
                    w.on_fragment_collected(&mut evs);
                    if let Some(g) = &w.guardian {
                        // El Titán flota: el suelo de su arena está 7 casillas más abajo
                        let floor = match g.kind {
                            types::GuardianKind::StormTitan => 7.0 * types::TS,
                            types::GuardianKind::ClockMaster | types::GuardianKind::Maestro => {
                                6.0 * types::TS
                            }
                            // La Ballena nada 9 casillas sobre la arena
                            types::GuardianKind::FoamWhale => 9.0 * types::TS - g.h,
                            // El Búho vuela 10 casillas sobre el claro
                            types::GuardianKind::EclipseOwl => {
                                crate::sim::lantern::OWL_DROP - g.h
                            }
                            _ => 0.0,
                        };
                        let (gx, gy) = (g.home_x, g.home_y + g.h + floor);
                        w.player.x = gx - 160.0;
                        w.player.y = gy - w.player.h;
                    }
                }
                4 => w.orbs = arg as i32,
                7 => w.upgrades.diamond_drill = arg != 0,
                8 => w.upgrades.vine_burst = arg != 0,
                9 => {
                    // Mejoras del taladro (3.11): bit 0 Broca Ancha, bit 1
                    // Detector de Vetas, bit 2 Turbotaladro
                    w.upgrades.wide_drill = arg & 1 != 0;
                    w.upgrades.vein_sense = arg & 2 != 0;
                    w.upgrades.turbo_drill = arg & 4 != 0;
                }
                10 => {
                    // 3.16: vence al guardián al instante (para probar la revancha)
                    if let Some(g) = w.guardian.as_mut() {
                        g.defeated = true;
                        g.active = false;
                        g.hp = 0;
                    }
                    w.fury = false;
                    w.portal_open = true;
                }
                13 => {
                    // 3.26 (R-19): pone la marea al instante (0 baja, 1 media, 2 alta)
                    if w.realm == types::RealmId::Tides {
                        w.tide_level = (arg as i32).clamp(0, 2);
                        w.set_tide_now();
                    }
                }
                14 => {
                    // 3.27 (R-20): pone la estación al instante
                    if w.realm == types::RealmId::Seasons {
                        w.season = (arg as i32).rem_euclid(4);
                        w.set_season_now();
                    }
                }
                19 => {
                    // 3.32/3.33: walk into a house of any realm, or place furniture in it
                    return w.home_debug(arg);
                }
                25 => {
                    // 3.39 (R-30): swings the flippers
                    return w.debug_swing(arg) as u32;
                }
                27 => {
                    // 3.41: starts (or with 0 ends) a wonder at once
                    let mut ev = Vec::new();
                    if arg == 0 {
                        w.wonder_timer = w.wonder_timer.min(1);
                        return 1;
                    }
                    return w.start_wonder(&mut ev, arg as u8) as u32;
                }
                35 => {
                    // 3.53 (R-39): drives Yarnwick
                    return w.debug_yarn(arg) as u32;
                }
                36 => {
                    // 3.53 (R-40): drives Postmark Station
                    return w.debug_post(arg) as u32;
                }
                37 => {
                    // 3.53 (R-41): drives Fossil Hollow
                    return w.debug_fossil(arg) as u32;
                }
                34 => {
                    // 3.48 (R-38): drives the Alchemist's Cellar
                    return w.debug_alchemy(arg) as u32;
                }
                33 => {
                    // 3.47 (R-37): drives the Prism Citadel
                    return w.debug_citadel(arg) as u32;
                }
                32 => {
                    // 3.46 (R-36): drives the Coral Caldera
                    return w.debug_caldera(arg) as u32;
                }
                31 => {
                    // 3.45 (R-35): drives the Honeycomb Apiary
                    return w.debug_apiary(arg) as u32;
                }
                30 => {
                    // 3.44 (R-34): throws the boomerang at once
                    return w.debug_throw(arg) as u32;
                }
                29 => {
                    // 3.43 (R-33): turns or sets the gears at once
                    return w.debug_gears(arg) as u32;
                }
                28 => {
                    // 3.42 (R-32): sets the lamp at once, shadows included
                    return w.debug_lamp(arg) as u32;
                }
                26 => {
                    // 3.40 (R-31): sets the wind at once, sails included
                    if w.realm == types::RealmId::Highlands && arg <= 2 {
                        w.wind = arg as i32 - 1;
                        w.wind_cool = 0;
                        w.set_sails_now();
                        return 1;
                    }
                    return 0;
                }
                24 => {
                    // 3.38 (R-29): sets the air in an inflatable
                    let (c, r, st) = ((arg >> 16) as i32, ((arg >> 2) & 0x3fff) as i32, (arg & 3) as u8);
                    if w.realm == types::RealmId::Fair && st <= 2 {
                        return w.debug_inflate(c, r, st) as u32;
                    }
                    return 0;
                }
                23 => {
                    // 3.37 (R-28): sets which way the escalators run
                    if w.realm == types::RealmId::Plaza && arg <= 1 {
                        w.esc_flipped = arg == 1;
                        w.flip_cool = 0;
                        return 1;
                    }
                    return 0;
                }
                22 => {
                    // 3.36 (R-27): puts a block kind on the clipboard
                    if w.realm == types::RealmId::Cartridge && arg <= 3 {
                        w.clipboard = arg as u8;
                        w.byte_copy_cool = 0;
                        w.byte_paste_cool = 0;
                        return 1;
                    }
                    return 0;
                }
                21 => {
                    // 3.35 (R-26): switches the lights off or on at once
                    if w.realm == types::RealmId::Halls {
                        let mut ev = Vec::new();
                        w.set_lights(&mut ev, arg >= 1, false);
                        w.switch_cool = 0;
                        if arg == 2 {
                            // 3.54: the Tenant is about to show up
                            w.tenant_time = sim::odd::TENANT_WAIT;
                        }
                        return 1;
                    }
                }
                20 => {
                    // 3.34 (R-25): opens or closes your eyes at once
                    if w.realm == types::RealmId::Reverie {
                        let mut ev = Vec::new();
                        w.set_eyes(&mut ev, arg >= 1, false);
                        w.blink_cool = 0;
                        if arg == 2 {
                            // 3.54: straight into the deep dream
                            w.sink_deeper(&mut ev);
                        }
                        return 1;
                    }
                }
                18 => {
                    // 3.31 (R-24): rewinds or ages the thing in one cell
                    if w.realm == types::RealmId::Temple {
                        let c = (arg >> 16) as i32;
                        let r = ((arg & 0xffff) >> 1) as i32;
                        let mut ev = Vec::new();
                        return w.change_cell(&mut ev, c, r, arg & 1 == 1) as u32;
                    }
                }
                17 => {
                    // 3.30 (R-23): your body, a ghost, or the nearest critter
                    if w.realm == types::RealmId::Manor {
                        let mut ev = Vec::new();
                        w.release_host(&mut ev, false);
                        w.ghost_timer = 0;
                        w.ghost_cool = 0;
                        if arg >= 1 {
                            w.ghost_timer = crate::sim::manor::GHOST_MAX;
                        }
                        if arg == 2 {
                            if let Some(idx) = w.possess_target() {
                                w.possess(&mut ev, idx);
                            }
                        }
                    }
                }
                16 => {
                    // 3.29 (R-22): grows a stalk of bamboo to its full height
                    if w.realm == types::RealmId::Bamboo {
                        w.grow_column_full(arg as i32);
                    }
                }
                15 => {
                    // 3.28 (R-21): tilts the snow globe at once
                    if w.realm == types::RealmId::Globe {
                        w.tilt = (arg as i32).clamp(0, 2) - 1;
                        w.tilt_cool = 0;
                    }
                }
                12 => {
                    // 3.20 (R-15): fija los puñados de arena que llevas (0 a 5)
                    w.sand_carry = (arg as i32).clamp(0, crate::sim::dunes::SAND_MAX);
                }
                11 => {
                    // 3.18 (R-14): fija las hojas de papel que llevas (0 a 3)
                    w.paper_carry = (arg as i32).clamp(0, crate::sim::workshop::PAPER_MAX);
                }
                6 => {
                    w.upgrades.orb_magnet = true;
                    w.upgrades.treasure_map = true;
                }
                5 => {
                    // Coloca al jugador en la columna/fila (arg = col << 16 | fila del suelo)
                    let c = (arg >> 16) as f32;
                    let r = (arg & 0xffff) as f32;
                    w.player.x = c * types::TS + 6.0;
                    w.player.y = r * types::TS - w.player.h;
                    w.player.vx = 0.0;
                    w.player.vy = 0.0;
                    w.camera_x = w.player.x - 320.0;
                    w.camera_y = w.player.y - 190.0;
                }
                _ => return 0,
            }
            return 1;
        }
    }
    0
}
