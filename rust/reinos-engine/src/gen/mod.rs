// ============================================================================
// Generador de Reinos: utilidades compartidas para construir mapas a mano
// (con ruido determinista) y poblarlos de vida: NPCs, cofres, desafíos...
// ============================================================================

mod clock;
mod extras;
mod music;
mod ice;
mod ink;
mod magnet;
mod roots;
mod storm;
pub(crate) mod veins;
mod volcano;
mod mirror;
mod bubble;
mod lantern;
mod garden;
mod observatory;
mod workshop;
mod dunes;
mod dreams;
mod fireworks;
mod railway;
mod tides;
mod seasons;
mod globe;
mod bamboo;
mod manor;
mod temple;
mod reverie;
mod halls;
mod cartridge;
mod plaza;
mod fair;
pub(crate) mod flipper;
mod highlands;
mod theater;
mod foundry;
mod savanna;
mod apiary;
mod caldera;
mod citadel;
mod alchemy;
mod beyond;
mod yarn;
mod post;
mod fossil;

use crate::types::*;

pub struct Rng(u32);

impl Rng {
    pub fn new(seed: u32) -> Self {
        Self(seed.max(1))
    }

    pub fn next_f32(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x6D2B_79F5);
        let mut t = self.0;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        ((t ^ (t >> 14)) as f32) / 4294967296.0
    }

    pub fn range(&mut self, lo: i32, hi: i32) -> i32 {
        if hi <= lo {
            return lo;
        }
        lo + (self.next_f32() * (hi - lo + 1) as f32).floor() as i32
    }

    pub fn chance(&mut self, p: f32) -> bool {
        self.next_f32() < p
    }
}

pub fn empty_world(realm: RealmId, cols: usize, rows: usize) -> RealmWorld {
    let ec = cols.div_ceil(EXPLORE_CELL);
    let er = rows.div_ceil(EXPLORE_CELL);
    RealmWorld {
        realm,
        level_index: realm as usize,
        cols,
        rows,
        tiles: vec![tile::AIR; cols * rows],
        paint: vec![paint::NONE; cols * rows],
        tile_damage: vec![0; cols * rows],
        explored: vec![0; ec * er],
        explored_cols: ec,
        explored_rows: er,
        surface_row: vec![rows as i16; cols],
        water_row: -1,
        player: Player {
            x: 0.0,
            y: 0.0,
            w: 20.0,
            h: 28.0,
            vx: 0.0,
            vy: 0.0,
            facing: 1.0,
            on_ground: false,
            coyote: 0,
            jump_buffer: 0,
            air_jumps: 0,
            jump_rising: false,
            hp: 6,
            max_hp: 6,
            invuln: 60,
            climbing: false,
            swimming: false,
            gliding: false,
            stuck: StuckState::None,
            oxygen: 1200,
            max_oxygen: 1200,
            polarity: 1,
            polarity_cooldown: 0,
            paint_color: paint::BLUE,
            seeds: 5,
            max_seeds: 9,
            tool_cooldown: 0,
            drilling: 0,
            shooting: 0,
            dash_timer: 0,
            dash_cooldown: 0,
            slamming: false,
            anim: 0,
            land_timer: 0,
            last_safe_x: 0.0,
            last_safe_y: 0.0,
            death_timer: 0,
            blocks: 0,
            max_blocks: 30,
            hooked: false,
            hook_x: 0.0,
            hook_y: 0.0,
            rope: 0.0,
            gusts: 1,
            star_timer: 0,
            drill_up: 0,
            drill_air: false,
            drill_extra: false,
            slam_chain: false,
        },
        upgrades: Upgrades::default(),
        enemies: Vec::new(),
        guardian: None,
        pickups: Vec::new(),
        fragments: Vec::new(),
        fragments_needed: 6,
        relics_total: 0,
        relics_collected: 0,
        shrines: Vec::new(),
        beacons: Vec::new(),
        zones: Vec::new(),
        sunflowers: Vec::new(),
        chests: Vec::new(),
        npcs: Vec::new(),
        trials: Vec::new(),
        secrets: Vec::new(),
        decor: Vec::new(),
        projectiles: Vec::new(),
        portal_x: 0.0,
        portal_y: 0.0,
        portal_open: false,
        respawn_shrine: 0,
        orbs: 0,
        score: 0,
        clock: 0,
        day_length: 4800,
        has_day_night: false,
        is_night: false,
        camera_x: 0.0,
        camera_y: 0.0,
        shake: 0.0,
        frame: 0,
        hint: String::new(),
        hint_timer: 330,
        hint_seq: 1,
        hint_sent_seq: 0,
        cleared: false,
        clear_timer: 0,
        request_next: false,
        exit_paid: 0,
        exit_orbs: 0,
        exit_time: 0,
        prev_jump: false,
        prev_fire: false,
        prev_spin: false,
        prev_up: false,
        prev_run: false,
        next_id: 1,
        deaths: 0,
        return_hold: 0,
        music: "",
        music_candidate: "",
        music_hold: 0,
        active_trial: None,
        brawls: Vec::new(),
        active_brawl: None,
        brawl_wins: 0,
        gong_x: 0.0,
        gong_y: 0.0,
        fury: false,
        fury_wins: 0,
        fury_time: 0,
        fury_best: 0,
        fury_cool: 0,
        fury_base_hp: 0,
        secrets_found: 0,
        chests_opened: 0,
        talk_npc: -1,
        quest: None,
        prev_build: false,
        assist: false,
        assist_half: 0,
        blocks_placed: 0,
        pristine_tiles: Vec::new(),
        pristine_paint: Vec::new(),
        rods: Vec::new(),
        strikes: Vec::new(),
        storm_timer: 120,
        crumbles: Vec::new(),
        fishing_spots: Vec::new(),
        fishing: None,
        last_catch: "",
        fish_caught: 0,
        golden_fish: 0,
        star_timer: 0,
        stars_caught: 0,
        hooks_used: 0,
        time_freeze: 0,
        freeze_cool: 0,
        freezes_used: 0,
        echo: None,
        echo_cool: 0,
        echoes_used: 0,
        history: Vec::new(),
        history_head: 0,
        time_gates: Vec::new(),
        echo_opens: 0,
        beat_phase: 0,
        beat_timer: 0,
        beat_cells: Vec::new(),
        beat_pending: Vec::new(),
        metro_cool: 0,
        metro_used: 0,
        bells: Vec::new(),
        piano_col: -1,
        piano_notes: 0,
        frozen_made: 0,
        flames_used: 0,
        eruptions: 0,
        knockdowns: 0,
        mirrors: [None, None],
        mirror_cool: 0,
        mirror_exit: -1,
        mirror_fling: 0,
        mirrors_made: 0,
        warps: 0,
        reflects: 0,
        mirror_hinted: false,
        mirror_guide: None,
        pompas: Vec::new(),
        vents: Vec::new(),
        riding: None,
        float_timer: 0,
        float_forced: false,
        float_spent: false,
        pompas_blown: 0,
        traps: 0,
        pops: 0,
        rides: 0,
        floats: 0,
        pompa_hinted: false,
        whale_hint: 0,
        faroles: Vec::new(),
        light_cells: Vec::new(),
        flash_timer: 0,
        flash_cool: 0,
        flash_spent: false,
        faroles_thrown: 0,
        flashes: 0,
        shades_lit: 0,
        faroles_lost: 0,
        farol_hinted: false,
        light_sfx_cool: 0,
        owl_cool: 0,
        size_state: 0,
        giant_timer: 0,
        giant_cool: 0,
        garden_fall: 0.0,
        garden_hint_cool: 0,
        shrinks: 0,
        grows: 0,
        cookies_broken: 0,
        giant_crushes: 0,
        grav_inv: false,
        grav_ready: true,
        grav_air: 0,
        pad_cool: 0,
        astro_stars: Vec::new(),
        astro_cool: 0,
        astro_hint_cool: 0,
        grav_flips: 0,
        stars_thrown: 0,
        enemies_flipped: 0,
        meteors_broken: 0,
        paper_carry: 0,
        snip_cool: 0,
        paste_cool: 0,
        fold_press: 0,
        bent_folds: Vec::new(),
        paper_refill: Vec::new(),
        paper_hint_cool: 0,
        papers_cut: 0,
        papers_pasted: 0,
        origami_cut: 0,
        monarch_crashes: 0,
        sand_carry: 0,
        dig_cool: 0,
        pour_cool: 0,
        quick_sink: 0,
        sand_hint_cool: 0,
        sand_dug: 0,
        sand_poured: 0,
        sand_buried: 0,
        scorpion_stucks: 0,
        lullabies: Vec::new(),
        sleepers: Vec::new(),
        lullaby_cool: 0,
        alarm_cool: 0,
        dream_hint_cool: 0,
        dream_sleeps: 0,
        dream_flowers: 0,
        dream_launches: 0,
        insomniac_scares: 0,
        pillow_bounces: 0,
        fw_shots: Vec::new(),
        spark_cool: 0,
        rocket_cool: 0,
        fuse_fire: Vec::new(),
        fuse_burnt: Vec::new(),
        powder_queue: Vec::new(),
        embers: Vec::new(),
        mortar_lock: Vec::new(),
        fw_hint_cool: 0,
        phoenix_perches: Vec::new(),
        phoenix_perch: 0,
        phoenix_path: [0.0; 5],
        fuses_lit: 0,
        powder_blown: 0,
        mortar_launches: 0,
        rockets_fired: 0,
        phoenix_falls: 0,
        cart_on: false,
        cart_dir: 1.0,
        cart_vx: 0.0,
        rail_cool: 0,
        rail_hint_cool: 0,
        laid_rails: Vec::new(),
        switch_lock: 0,
        express_dir: 1.0,
        cart_rides: 0,
        rails_laid: 0,
        switch_jumps: 0,
        coal_smashed: 0,
        cart_rams: 0,
        express_derails: 0,
        tide_level: 1,
        tide_row: 0,
        tide_cool: 0,
        tide_tick: 0,
        tide_cells: Vec::new(),
        rafts: Vec::new(),
        clams: Vec::new(),
        king_dir: -1.0,
        tide_shifts: 0,
        raft_lifts: 0,
        clam_swims: 0,
        king_strands: 0,
        in_clam: false,
        season: 0,
        season_cool: 0,
        season_cells: Vec::new(),
        stag_dir: -1.0,
        season_shifts: 0,
        leaf_bounces: 0,
        ice_steps: 0,
        stag_slips: 0,
        tilt: 0,
        tilt_cool: 0,
        gifts: Vec::new(),
        golem_dir: -1.0,
        tilt_shifts: 0,
        gift_slides: 0,
        gift_crushes: 0,
        golem_knocks: 0,
        gift_runs: Vec::new(),
        bamboo_grow: Vec::new(),
        water_cool: 0,
        cut_cool: 0,
        mantis_dir: -1.0,
        bamboo_waters: 0,
        bamboo_cuts: 0,
        bamboo_rides: 0,
        mantis_flips: 0,
        ghost_timer: 0,
        ghost_cool: 0,
        possess_idx: -1,
        possess_kind: 0,
        manor_links: Vec::new(),
        duke_dir: -1.0,
        duke_tx: 0.0,
        armor_hinted: false,
        bat_hinted: false,
        ghost_shifts: 0,
        possessions: 0,
        plates_pressed: 0,
        specters_spooked: 0,
        duke_spooks: 0,
        rewind_cool: 0,
        age_cool: 0,
        fossils: Vec::new(),
        sphinx_dir: -1.0,
        sphinx_tx: 0.0,
        time_rewinds: 0,
        time_ages: 0,
        ancient_trees: 0,
        critters_aged: 0,
        sphinx_falls: 0,
        eyes_closed: false,
        blink_cool: 0,
        door_cool: 0,
        blink_pending: Vec::new(),
        door_c: -1,
        door_r: -1,
        set_dir: -1.0,
        blinks: 0,
        odd_seen: 0,
        wrong_doors: 0,
        slips: 0,
        deep_dreams: 0,
        deep: 0,
        deep_hold: -1,
        hole_trips: 0,
        shy_trips: 0,
        slip_time: 0,
        tenant_time: 0,
        tenant_x: None,
        tenant_y: 0.0,
        door_trips: 0,
        dream_critters: 0,
        set_drops: 0,
        lights_off: false,
        switch_cool: 0,
        chalk_cool: 0,
        chalk_marks: Vec::new(),
        loop_broken: false,
        loop_trips: 0,
        cabinet_timer: 0,
        flicker_dir: -1.0,
        switches_flipped: 0,
        chalk_drawn: 0,
        seams_opened: 0,
        flicker_falls: 0,
        clipboard: 0,
        byte_copy_cool: 0,
        byte_paste_cool: 0,
        pasted: Vec::new(),
        byte_links: Vec::new(),
        slime_twins: Vec::new(),
        lag_marks: Vec::new(),
        shards: Vec::new(),
        shard_scatter: 0,
        sprite_tx: 0.0,
        sprite_ty: 0.0,
        sprite_clean: true,
        sprite_hp_seen: 0,
        blocks_copied: 0,
        blocks_pasted: 0,
        heavy_crushes: 0,
        shards_restored: 0,
        sprite_flawless: 0,
        debug_menu_found: false,
        byte_bounces: 0,
        esc_flipped: false,
        flip_cool: 0,
        esc_lift: 0,
        trolley: None,
        cart_cool: 0,
        riding_cart: false,
        shutter_links: Vec::new(),
        bust_flip_timer: 0,
        bust_floorless: true,
        plaza_flips: 0,
        cart_knocks: 0,
        cart_drops: 0,
        bust_splashes: 0,
        bust_skyhigh: 0,
        hidden_store_found: false,
        pump_cool: 0,
        balloons: Vec::new(),
        ferries: Vec::new(),
        riding_ferry: None,
        ferry_hinted: false,
        smash: Smash::default(),
        riding_balloon: None,
        wobble_cells: Vec::new(),
        wobble_timer: 0,
        pump_target: [0.0; 4],
        dome_chain: 0,
        puff_fight: false,
        puff_hops: 0,
        puff_face: -1.0,
        fair_pumps: 0,
        fair_valves: 0,
        hound_pops: 0,
        dome_chain_best: 0,
        puff_bursts: 0,
        prize_booth_found: false,
        flippers: Vec::new(),
        steel_balls: Vec::new(),
        bumpers: Vec::new(),
        slings: Vec::new(),
        lanes: Vec::new(),
        plungers: Vec::new(),
        flip_gates: Vec::new(),
        target_banks: Vec::new(),
        flip_held: [false; 2],
        riding_flipper: None,
        flip_landed: -1000,
        flip_prev_vy: 0.0,
        flip_launch_y: 0.0,
        flip_rise: 0,
        warden_lit: [true; 3],
        warden_relight: 0,
        warden_fight: false,
        warden_spark: 0,
        flips: 0,
        bumper_pops: 0,
        targets_dropped: 0,
        flip_best_rise: 0,
        jackpots: 0,
        bonus_lane_found: false,
        wind: 0,
        wind_cool: 0,
        glider: false,
        on_updraft: false,
        sail_spans: Vec::new(),
        sail_creak: 0,
        kite_dir: -1.0,
        wind_turns: 0,
        glider_opens: 0,
        updraft_rides: 0,
        ram_stops: 0,
        kite_drops: 0,
        lamp: 0,
        lamp_cool: 0,
        casters: Vec::new(),
        shadow_cells: Vec::new(),
        shadow_mark: Vec::new(),
        shadow_lingering: false,
        puppet_dir: -1.0,
        lamp_turns: 0,
        puppet_slumps: 0,
        rotors: Vec::new(),
        rotor_cool: 0,
        colossus_dir: -1.0,
        rotor_turns: 0,
        rotor_jams: 0,
        colossus_bonks: 0,
        boomerang: None,
        boom_cool: 0,
        links: Vec::new(),
        logs: Vec::new(),
        rope_regrow: Vec::new(),
        rhino_dir: -1.0,
        rhino_charges: 0,
        hornet_gum: 0,
        hornet_gum_t: 0,
        hornet_swoops: 0,
        hornet_bees: false,
        hornet_bees_t: 0,
        boomerang_throws: 0,
        totems_lit: 0,
        ropes_cut: 0,
        rhino_drops: 0,
        boomerang_orbs: 0,
        honey_shots: Vec::new(),
        honey_cool: 0,
        smoke_cool: 0,
        smoke_timer: 0,
        swarm_calm: Vec::new(),
        honey_cling: false,
        hornet_dir: -1.0,
        apiary_shots: 0,
        apiary_puffs: 0,
        apiary_valves: 0,
        hornet_drops: 0,
        pressure: false,
        pressure_cool: 0,
        jet_cool: 0,
        jet_timer: 0,
        jet_air: false,
        steam: 90,
        erupt_t: 0,
        nautilus_turn: 0,
        nautilus_rolls: 0,
        nautilus_plugs: Vec::new(),
        geyser_vents: Vec::new(),
        nautilus_dir: -1.0,
        caldera_jets: 0,
        caldera_valves: 0,
        corals_broken: 0,
        nautilus_flips: 0,
        lens: 1,
        lens_cool: 0,
        prism_cool: 0,
        prism_rays: Vec::new(),
        lens_pending: Vec::new(),
        gargoyle_dir: -1.0,
        gargoyle_color: 1,
        gargoyle_layers: 1,
        gargoyle_clock: 0,
        gargoyle_turn: 0,
        gargoyle_aim: 0.0,
        lens_shifts: 0,
        prism_shots: 0,
        prisms_lit: 0,
        gargoyle_drops: 0,
        flasks: Vec::new(),
        flask_cool: 0,
        fizz_used: false,
        fizz_timer: 0,
        alembic_dir: -1.0,
        alembic_room: 0,
        flasks_thrown: 0,
        acid_cured: 0,
        cauldrons_lit: 0,
        fizz_boosts: 0,
        alembic_drops: 0,
        knit: Vec::new(),
        scarf: Vec::new(),
        yarn_cool: 0,
        thread: [0.0; 4],
        thread_timer: 0,
        tangle_dir: -1.0,
        tangle_pulls: 0,
        tangle_bumps: 0,
        stitches: 0,
        scarves: 0,
        unravels: 0,
        knobs_pulled: 0,
        tangle_falls: 0,
        parcels: Vec::new(),
        riding_parcel: None,
        stamp_shots: Vec::new(),
        stamped: Stamped::Nothing,
        stamp_cool: 0,
        swap_cool: 0,
        franker_presses: 0,
        stamps_thrown: 0,
        swaps: 0,
        scales_tipped: 0,
        franker_jams: 0,
        nub_on: false,
        nub_cool: 0,
        nub_charge: 0,
        nub_charge_cool: 0,
        pebbles: Vec::new(),
        pebble_cool: 0,
        bone_dir: -1.0,
        bone_charges: 0,
        bone_rams: 0,
        nub_rides: 0,
        nub_leaps: 0,
        boulders_smashed: 0,
        chimes_rung: 0,
        bone_falls: 0,
        wonder: 0,
        wonder_timer: 0,
        wonder_wait: crate::sim::wonders::FIRST_WAIT,
        wonder_walk: 0.0,
        wonder_last_x: 0.0,
        wonder_orbs: Vec::with_capacity(crate::sim::wonders::SHOWER_MAX),
        wisp: None,
        wish_star: None,
        wonders_seen: 0,
        shower_orbs: 0,
        wish_stars: 0,
        home: Home::default(),
        star_kills: 0,
        golden_kills: 0,
        drill_breaks: 0,
        drill_hinted: false,
        veins_broken: 0,
        gems_broken: 0,
        vein_hinted: false,
        cold: 0,
        rng: 0x9e37_79b9 ^ (realm as u32 * 7919 + 1),
        combo: 0,
        combo_timer: 0,
        dirty_tiles: Vec::new(),
        dirty_paint: Vec::new(),
        dirty_explore: Vec::new(),
        dirty_pickups: Vec::new(),
        fx: Vec::new(),
        texts: Vec::new(),
    }
}

/// Constructor de mundos: escribe tiles y entidades sobre un RealmWorld.
pub struct Gen {
    pub w: RealmWorld,
    pub rng: Rng,
}

/// Enemigos por oleada como máximo en un Desafío de Combate
pub const BRAWL_SLOTS: usize = 5;

/// Una Estrella Prisma vuelve a aparecer al minuto de tomarla
pub const STAR_RESPAWN: i32 = 3600;

pub fn tc(c: i32) -> f32 {
    c as f32 * TS + TS * 0.5
}

impl Gen {
    pub fn new(realm: RealmId, cols: usize, rows: usize, seed: u32) -> Self {
        Self {
            w: empty_world(realm, cols, rows),
            rng: Rng::new(seed),
        }
    }

    pub fn cols(&self) -> i32 {
        self.w.cols as i32
    }

    pub fn rows(&self) -> i32 {
        self.w.rows as i32
    }

    fn id(&mut self) -> u32 {
        let id = self.w.next_id;
        self.w.next_id += 1;
        id
    }

    pub fn get(&self, c: i32, r: i32) -> u8 {
        if c < 0 || r < 0 || c >= self.cols() || r >= self.rows() {
            return tile::BEDROCK;
        }
        self.w.tiles[r as usize * self.w.cols + c as usize]
    }

    /// Marco de roca madre: columnas de los bordes y fila del fondo. Se
    /// escribe directo porque `set` protege (y por eso ignora) esas casillas.
    pub fn frame(&mut self) {
        let (cols, rows) = (self.w.cols, self.w.rows);
        for r in 0..rows {
            self.w.tiles[r * cols] = tile::BEDROCK;
            self.w.tiles[r * cols + cols - 1] = tile::BEDROCK;
        }
        for c in 0..cols {
            self.w.tiles[(rows - 1) * cols + c] = tile::BEDROCK;
        }
    }

    /// Escribe un tile protegiendo el marco de roca madre del mapa.
    pub fn set(&mut self, c: i32, r: i32, t: u8) {
        if c < 0 || r < 0 || c >= self.cols() || r >= self.rows() {
            return;
        }
        if c == 0 || c == self.cols() - 1 || r == self.rows() - 1 {
            return;
        }
        self.w.tiles[r as usize * self.w.cols + c as usize] = t;
    }

    pub fn rect(&mut self, c0: i32, r0: i32, w: i32, h: i32, t: u8) {
        for r in r0..(r0 + h) {
            for c in c0..(c0 + w) {
                self.set(c, r, t);
            }
        }
    }

    /// Rellena sólo donde hay aire (no pisa estructuras).
    pub fn rect_if_air(&mut self, c0: i32, r0: i32, w: i32, h: i32, t: u8) {
        for r in r0..(r0 + h) {
            for c in c0..(c0 + w) {
                if self.get(c, r) == tile::AIR {
                    self.set(c, r, t);
                }
            }
        }
    }

    pub fn ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, t: u8) {
        let r0 = (cy - ry).floor() as i32;
        let r1 = (cy + ry).ceil() as i32;
        let c0 = (cx - rx).floor() as i32;
        let c1 = (cx + rx).ceil() as i32;
        for r in r0..=r1 {
            for c in c0..=c1 {
                let dx = (c as f32 - cx) / rx;
                let dy = (r as f32 - cy) / ry;
                if dx * dx + dy * dy <= 1.0 && self.get(c, r) != tile::BEDROCK {
                    self.set(c, r, t);
                }
            }
        }
    }

    /// Cueva con suelo plano caminable.
    pub fn cave(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, floor: u8) {
        self.ellipse(cx, cy, rx, ry, tile::AIR);
        let fr = (cy + ry * 0.55).round() as i32;
        let half = (rx * 0.72) as i32;
        for c in (cx as i32 - half)..=(cx as i32 + half) {
            if self.get(c, fr) != tile::BEDROCK {
                self.set(c, fr, floor);
            }
            // Relleno bajo el suelo para no dejar huecos colgantes
            for r in (fr + 1)..(fr + 3) {
                if self.get(c, r) == tile::AIR {
                    self.set(c, r, floor);
                }
            }
        }
    }

    /// Túnel horizontal de 3 de alto entre dos columnas.
    pub fn tunnel_h(&mut self, c0: i32, c1: i32, floor_row: i32, floor: u8) {
        let (a, b) = if c0 <= c1 { (c0, c1) } else { (c1, c0) };
        for c in a..=b {
            for r in (floor_row - 3)..floor_row {
                if self.get(c, r) != tile::BEDROCK {
                    self.set(c, r, tile::AIR);
                }
            }
            if self.get(c, floor_row) == tile::AIR {
                self.set(c, floor_row, floor);
            }
        }
    }

    /// Pozo vertical de ancho w con enredadera en el centro para volver a subir.
    pub fn shaft(&mut self, c: i32, r0: i32, r1: i32, w: i32, vine: bool) {
        for r in r0..=r1 {
            for dc in 0..w {
                if self.get(c + dc, r) != tile::BEDROCK {
                    self.set(c + dc, r, tile::AIR);
                }
            }
            if vine {
                self.set(c + w / 2, r, tile::VINE);
            }
        }
    }

    pub fn enemy(&mut self, kind: EnemyKind, col: i32, foot_row: i32, dir: f32) {
        let (ew, eh, hp) = kind.stats();
        // Uno de cada seis enemigos es dorado: aguanta un golpe más y suelta +10 orbes
        let eligible = self.w.enemies.iter().filter(|e| e.kind.can_be_golden()).count();
        let golden = kind.can_be_golden() && eligible % 6 == 2;
        let hp = if golden { hp + 1 } else { hp };
        let cx = tc(col);
        let x = cx - ew * 0.5;
        let y = foot_row as f32 * TS - eh;
        let id = self.id();
        self.w.enemies.push(Enemy {
            id,
            kind,
            x,
            y,
            w: ew,
            h: eh,
            vx: 0.0,
            vy: 0.0,
            hp,
            max_hp: hp,
            alive: true,
            dir,
            home_x: x,
            home_y: y,
            tick: (col as u32 * 31) % 97,
            hurt_timer: 0,
            state: 0,
            timer: 0,
            on_ground: false,
            night_only: kind == EnemyKind::Shade,
            respawn_timer: 0,
            golden,
            arena: false,
        });
    }

    pub fn pickup(&mut self, kind: PickupKind, c: i32, r: i32, respawn: i32) {
        let id = self.id();
        self.w.pickups.push(Pickup {
            id,
            kind,
            x: tc(c),
            y: r as f32 * TS + TS * 0.5,
            taken: false,
            respawn,
            respawn_timer: 0,
            bob: (c * 7 + r * 13).rem_euclid(60),
        });
        if kind == PickupKind::Relic {
            self.w.relics_total += 1;
        }
    }

    /// Hilera de orbes (dc, dr por paso). Se saltan los que caen en sólido.
    pub fn orbs(&mut self, c0: i32, r0: i32, count: i32, dc: i32, dr: i32) {
        for i in 0..count {
            let c = c0 + i * dc;
            let r = r0 + i * dr;
            if !is_solid(self.get(c, r)) {
                self.pickup(PickupKind::Orb, c, r, 0);
            }
        }
    }

    /// Arco de orbes que sugiere un salto.
    pub fn orb_arc(&mut self, c0: i32, base_row: i32, count: i32, height: f32) {
        for i in 0..count {
            let t = if count > 1 {
                i as f32 / (count - 1) as f32
            } else {
                0.5
            };
            let lift = (t * std::f32::consts::PI).sin() * height;
            let r = base_row - lift.round() as i32;
            let c = c0 + i;
            if !is_solid(self.get(c, r)) {
                self.pickup(PickupKind::Orb, c, r, 0);
            }
        }
    }

    pub fn fragment(&mut self, c: i32, r: i32, hint: &'static str) {
        let id = self.id();
        self.w.fragments.push(Fragment {
            id,
            x: tc(c),
            y: r as f32 * TS + TS * 0.5,
            taken: false,
            hint,
        });
    }

    /// Santuario de 5 tiles de ancho con suelo firme y espacio libre encima.
    pub fn shrine(&mut self, c: i32, foot_row: i32, name: &'static str, floor: u8) {
        for cc in (c - 2)..=(c + 2) {
            let ft = self.get(cc, foot_row);
            if !is_solid(ft) || ft == tile::CRACKED || ft == tile::MUSHROOM {
                self.set(cc, foot_row, floor);
            }
            for r in (foot_row - 4)..foot_row {
                if !is_water(self.get(cc, r)) {
                    self.set(cc, r, tile::AIR);
                }
            }
        }
        let id = self.w.shrines.len();
        self.w.shrines.push(Shrine {
            id,
            x: tc(c),
            y: foot_row as f32 * TS,
            active: id == 0,
            name,
        });
    }

    pub fn chest(&mut self, c: i32, foot_row: i32, loot: ChestLoot, hidden: bool) {
        if !is_solid(self.get(c, foot_row)) {
            self.set(c, foot_row, tile::STONE);
        }
        if is_solid(self.get(c, foot_row - 1)) {
            self.set(c, foot_row - 1, tile::AIR);
        }
        let id = self.id();
        self.w.chests.push(Chest {
            id,
            x: tc(c),
            y: foot_row as f32 * TS,
            opened: false,
            loot,
            hidden,
        });
    }

    pub fn npc(
        &mut self,
        kind: NpcKind,
        name: &'static str,
        c: i32,
        foot_row: i32,
        lines: &[&'static str],
        shop: &[(ShopKind, i32)],
    ) {
        let id = self.id();
        self.w.npcs.push(Npc {
            id,
            kind,
            name,
            x: tc(c),
            y: foot_row as f32 * TS,
            lines: lines.to_vec(),
            line: 0,
            shop: shop
                .iter()
                .map(|&(kind, price)| ShopItem {
                    kind,
                    price,
                    sold: false,
                })
                .collect(),
        });
    }

    /// Misión del aldeano `npc` (índice): el objeto aparece en (c, r).
    #[allow(clippy::too_many_arguments)]
    pub fn quest(
        &mut self,
        npc: usize,
        item: &'static str,
        c: i32,
        r: i32,
        offer: &'static str,
        waiting: &'static str,
        thanks: &'static str,
    ) {
        self.pickup(PickupKind::QuestItem, c, r, 0);
        self.w.quest = Some(Quest {
            npc,
            item,
            offer,
            waiting,
            thanks,
            state: 0,
            found: false,
            reward_orbs: 30,
        });
    }

    pub fn trial(
        &mut self,
        name: &'static str,
        c: i32,
        foot_row: i32,
        rings: &[(i32, i32)],
        seconds: i32,
    ) {
        let id = self.id();
        self.w.trials.push(Trial {
            id,
            name,
            x: tc(c),
            y: foot_row as f32 * TS,
            rings: rings
                .iter()
                .map(|&(rc, rr)| (tc(rc), rr as f32 * TS + TS * 0.5))
                .collect(),
            time_limit: seconds * 60,
            timer: 0,
            mask: 0,
            state: TrialState::Idle,
            cooldown: 0,
        });
        // Cada desafío premia con una reliquia
        self.w.relics_total += 1;
    }

    /// Desafío de Combate: tótem en (c, foot_row) con oleadas de estos enemigos.
    /// El suelo de c-7..=c+7 debe ser firme y tener 5 filas libres encima.
    pub fn brawl(&mut self, name: &'static str, c: i32, foot_row: i32, kinds: &[EnemyKind]) {
        let id = self.id();
        self.w.brawls.push(Brawl {
            id,
            name,
            x: tc(c),
            y: foot_row as f32 * TS,
            c,
            foot_row,
            kinds: kinds.to_vec(),
            enemies: Vec::new(),
            running: false,
            wave: 0,
            timer: 0,
            pause: 0,
            cooldown: 0,
            wins: 0,
        });
    }

    pub fn secret(&mut self, c: i32, r: i32, w: i32, h: i32) {
        self.w.secrets.push(Secret {
            x: c as f32 * TS,
            y: r as f32 * TS,
            w: w as f32 * TS,
            h: h as f32 * TS,
            found: false,
        });
    }

    pub fn decor(&mut self, kind: DecorKind, c: i32, foot_row: i32) {
        self.w.decor.push(Decor {
            kind,
            x: tc(c),
            y: foot_row as f32 * TS,
        });
    }

    pub fn zone(&mut self, kind: ZoneKind, c: i32, r: i32, w: i32, h: i32, force: f32) {
        self.w.zones.push(Zone {
            x: c as f32 * TS,
            y: r as f32 * TS,
            w: w as f32 * TS,
            h: h as f32 * TS,
            kind,
            force,
        });
    }

    pub fn sunflower(&mut self, c: i32, foot_row: i32) {
        self.rect(c - 1, foot_row - 3, 3, 3, tile::AIR);
        let id = self.id();
        self.w.sunflowers.push(Sunflower {
            id,
            x: tc(c),
            y: foot_row as f32 * TS,
        });
    }

    pub fn beacon(&mut self, c: i32, foot_row: i32, color: u8) {
        let id = self.id();
        self.w.beacons.push(Beacon {
            id,
            x: tc(c),
            y: foot_row as f32 * TS,
            color,
            lit: false,
        });
    }

    pub fn guardian(
        &mut self,
        kind: GuardianKind,
        name: &'static str,
        c: i32,
        foot_row: i32,
        size: f32,
        hp: i32,
    ) {
        let x = tc(c) - size * 0.5;
        let y = foot_row as f32 * TS - size;
        self.w.guardian = Some(Guardian {
            kind,
            name,
            x,
            y,
            w: size,
            h: size,
            vx: 1.6,
            vy: 0.0,
            hp,
            max_hp: hp,
            active: false,
            defeated: false,
            phase: 1,
            state: 0,
            state_timer: 0,
            hurt_timer: 0,
            polarity: 1,
            needed_color: paint::BLUE,
            home_x: x,
            home_y: y,
            on_ground: false,
            stun: 0,
        });
    }

    /// 3.50: a moving platform `w` tiles wide. `t` is where on its path it
    /// starts (0 to 1)
    pub fn ferry(&mut self, w: i32, t: f32, path: FerryPath) {
        let mut f = Ferry { x: 0.0, y: 0.0, w: w as f32 * TS, t, path };
        f.settle();
        self.w.ferries.push(f);
    }

    /// 3.50: a platform that goes back and forth between two cells (the left
    /// end of the platform and the row you stand on)
    pub fn ferry_line(&mut self, w: i32, from: (i32, i32), to: (i32, i32), period: f32, t: f32) {
        let (x0, y0) = (from.0 as f32 * TS, from.1 as f32 * TS);
        let (x1, y1) = (to.0 as f32 * TS, to.1 as f32 * TS);
        self.ferry(w, t, FerryPath::Line { x0, y0, x1, y1, period });
    }

    /// 3.50: `n` platforms turning around the dial at (`c`, `r`)
    pub fn dial(&mut self, c: i32, r: i32, radius: f32, n: i32, w: i32, period: f32) {
        for k in 0..n {
            let path = FerryPath::Dial { cx: tc(c), cy: tc(r), r: radius * TS, period };
            self.ferry(w, k as f32 / n as f32, path);
        }
    }

    pub fn rod(&mut self, c: i32, foot_row: i32, arena: bool) {
        if !is_solid(self.get(c, foot_row)) {
            self.set(c, foot_row, tile::MARBLE);
        }
        self.w.rods.push(Rod {
            x: tc(c),
            y: foot_row as f32 * TS,
            charged: false,
            arena,
            glow: 0,
        });
    }

    /// Lugar de pesca en (c, fila del piso); el corcho cae al primer líquido hacia `dir`.
    pub fn fishing_spot(&mut self, c: i32, foot_row: i32, dir: i32) {
        let bc = c + dir * 2;
        let mut r = foot_row;
        while r < self.rows() - 1 {
            let t = self.get(bc, r);
            if is_water(t) || is_hazard_sea(t) {
                break;
            }
            r += 1;
        }
        self.w.fishing_spots.push(FishingSpot {
            x: tc(c),
            y: foot_row as f32 * TS,
            bob_x: tc(bc),
            bob_y: r as f32 * TS + 4.0,
        });
    }

    /// Compuerta del tiempo: placas en el suelo (fila de los pies) y una
    /// columna de compuerta de `h` casillas desde `gate_r0`.
    pub fn time_gate(
        &mut self,
        plates: &[(i32, i32)],
        gate_c: i32,
        gate_r0: i32,
        h: i32,
        need_all: bool,
    ) {
        for &(c, r) in plates {
            self.set(c, r, tile::PLATE);
        }
        let mut gates = Vec::new();
        for r in gate_r0..gate_r0 + h {
            self.set(gate_c, r, tile::GATE);
            gates.push((gate_c, r));
        }
        self.w.time_gates.push(TimeGate {
            plates: plates.to_vec(),
            gates,
            need_all,
            open: false,
            hold: 0,
            echo_credit: false,
        });
    }

    /// Bloques del compás (R-6): rojos empiezan sólidos y los azules apagados.
    pub fn beat_blocks(&mut self, c: i32, r: i32, w: i32, h: i32, red: bool) {
        for rr in r..r + h {
            for cc in c..c + w {
                self.set(cc, rr, if red { tile::BEAT_RED } else { tile::BEAT_BLUE_OFF });
                let idx = rr as usize * self.w.cols + cc as usize;
                self.w.beat_cells.retain(|&(i, _)| i != idx);
                self.w.beat_cells.push((idx, red));
            }
        }
    }

    /// Campana (R-6): suena con una nota. Las de la arena aturden al Maestro.
    pub fn bell(&mut self, c: i32, r: i32, arena: bool) {
        self.set(c, r, tile::BELL);
        self.w.bells.push(Bell {
            c,
            r,
            lit: 0,
            arena,
            rung: false,
        });
    }

    /// Brasero (R-7): se enciende con el fuego (Y). Los de la arena derriten
    /// la armadura del Yeti. Reutiliza la lista de campanas.
    pub fn brazier(&mut self, c: i32, r: i32, arena: bool) {
        self.set(c, r, tile::BRAZIER);
        self.w.bells.push(Bell {
            c,
            r,
            lit: 0,
            arena,
            rung: false,
        });
    }

    pub fn portal_at_shrine(&mut self, idx: usize) {
        if let Some(s) = self.w.shrines.get(idx) {
            self.w.portal_x = s.x;
            self.w.portal_y = s.y;
        }
    }

    /// Primer tile sólido (o plataforma) en o debajo de `r`.
    pub fn floor_below(&self, c: i32, r: i32) -> i32 {
        let mut rr = r.max(0);
        while rr < self.rows() - 1 {
            let t = self.get(c, rr);
            if is_solid(t) || is_one_way(t, false) {
                return rr;
            }
            rr += 1;
        }
        self.rows() - 1
    }

    /// Primer tile sólido encima de `r` (techo).
    pub fn ceil_above(&self, c: i32, r: i32) -> i32 {
        let mut rr = r;
        while rr > 0 {
            if is_solid(self.get(c, rr)) {
                return rr;
            }
            rr -= 1;
        }
        0
    }

    /// Murciélago colgado del techo de la cueva sobre (c, r).
    pub fn bat(&mut self, c: i32, r: i32) {
        let ceil = self.ceil_above(c, r);
        let (_, eh, _) = EnemyKind::Bat.stats();
        let foot = ((ceil + 1) as f32 * TS + eh) / TS;
        self.enemy(EnemyKind::Bat, c, foot.ceil() as i32, 1.0);
    }

    /// Enemigo caminante apoyado en el suelo bajo (c, r).
    pub fn walker(&mut self, kind: EnemyKind, c: i32, r: i32, dir: f32) {
        let fr = self.floor_below(c, r);
        self.enemy(kind, c, fr, dir);
    }

    /// Recalcula la fila de superficie (primer sólido desde arriba) por columna.
    pub fn compute_surface(&mut self) {
        for c in 0..self.cols() {
            let mut sr = self.rows();
            for r in 0..self.rows() {
                let t = self.get(c, r);
                if is_solid(t) && t != tile::CLOUD {
                    sr = r;
                    break;
                }
            }
            self.w.surface_row[c as usize] = sr as i16;
        }
    }

    pub fn finish(mut self, start_shrine: usize) -> RealmWorld {
        // Enemigos reservados para las oleadas de cada Desafío de Combate
        for bi in 0..self.w.brawls.len() {
            let kind = self.w.brawls[bi].kinds[0];
            let (ew, eh, hp) = kind.stats();
            let (x, y) = (self.w.brawls[bi].x, self.w.brawls[bi].y - eh);
            for _ in 0..BRAWL_SLOTS {
                let id = self.id();
                let idx = self.w.enemies.len();
                self.w.enemies.push(Enemy {
                    id,
                    kind,
                    x,
                    y,
                    w: ew,
                    h: eh,
                    vx: 0.0,
                    vy: 0.0,
                    hp,
                    max_hp: hp,
                    alive: false,
                    dir: 1.0,
                    home_x: x,
                    home_y: y,
                    tick: 0,
                    hurt_timer: 0,
                    state: 0,
                    timer: 0,
                    on_ground: false,
                    night_only: false,
                    respawn_timer: 0,
                    golden: false,
                    arena: true,
                });
                self.w.brawls[bi].enemies.push(idx);
            }
        }
        // Dos Estrellas Prisma por reino, flotando sobre santuarios intermedios
        for si in [2usize, 4] {
            if let Some(s) = self.w.shrines.get(si) {
                // Justo sobre el punto de reaparición: se alcanza con un salto recto
                let c = (s.x / TS).floor() as i32 + 1;
                let r = (s.y / TS).round() as i32 - 3;
                self.pickup(PickupKind::SuperStar, c, r, STAR_RESPAWN);
            }
        }
        let s = &self.w.shrines[start_shrine];
        self.w.player.x = s.x - self.w.player.w * 0.5 + 26.0;
        self.w.player.y = s.y - self.w.player.h;
        self.w.player.last_safe_x = self.w.player.x;
        self.w.player.last_safe_y = self.w.player.y;
        self.w.respawn_shrine = start_shrine;
        self.w
    }
}

/// 3.11.1: dos objetos en la misma casilla se ven encimados (un orbe sobre
/// una mejora, sobre la Estrella Prisma...). Corre los orbes a una casilla
/// libre vecina; el orden de la lista no cambia (las partidas guardan índices).
fn spread_pickups(w: &mut RealmWorld) {
    let n = w.pickups.len();
    for j in 0..n {
        for i in 0..n {
            if i == j {
                continue;
            }
            let (a, b) = (&w.pickups[i], &w.pickups[j]);
            if (a.x - b.x).abs() >= 12.0 || (a.y - b.y).abs() >= 12.0 {
                continue;
            }
            // Se mueve el orbe; si los dos son orbes, el segundo
            let movable = |k: PickupKind| matches!(k, PickupKind::Orb | PickupKind::BigOrb);
            let mv = if movable(b.kind) && (!movable(a.kind) || j > i) {
                j
            } else if movable(a.kind) && !movable(b.kind) {
                i
            } else {
                continue;
            };
            let (c, r) = ((w.pickups[mv].x / TS).floor() as i32, (w.pickups[mv].y / TS).floor() as i32);
            for (dc, dr) in [(0, -1), (1, 0), (-1, 0), (1, -1), (-1, -1), (0, 1), (2, 0), (-2, 0)] {
                let (nc, nr) = (c + dc, r + dr);
                if nc <= 0 || nr <= 0 || nc >= w.cols as i32 - 1 || nr >= w.rows as i32 - 1 {
                    continue;
                }
                if is_solid(w.tiles[nr as usize * w.cols + nc as usize]) {
                    continue;
                }
                let (nx, ny) = (tc(nc), nr as f32 * TS + TS * 0.5);
                if w.pickups.iter().any(|p| (p.x - nx).abs() < 12.0 && (p.y - ny).abs() < 12.0) {
                    continue;
                }
                w.pickups[mv].x = nx;
                w.pickups[mv].y = ny;
                break;
            }
        }
    }
}

/// Media anchura (en px) de la zona segura de cada santuario (ver `ward_shrines`).
pub const SHRINE_WARD: f32 = 3.5 * TS;

/// 3.11.1: ningún enemigo nace dentro de la zona segura de un santuario. Se
/// corre al borde de la zona (del mismo lado), sobre suelo firme si lo tenía.
fn clear_shrine_zones(w: &mut RealmWorld) {
    let solid = |w: &RealmWorld, c: i32, r: i32| {
        c < 0 || r < 0 || c >= w.cols as i32 || r >= w.rows as i32 || is_solid(w.tiles[r as usize * w.cols + c as usize])
    };
    for i in 0..w.enemies.len() {
        let e = w.enemies[i].clone();
        if e.arena {
            continue;
        }
        let Some(s) = w.shrines.iter().find(|s| {
            let zx = s.x + 13.0;
            (e.home_x + e.w * 0.5 - zx).abs() < SHRINE_WARD + e.w * 0.5
                && e.home_y + e.h > s.y - 4.0 * TS
                && e.home_y < s.y + TS
        }) else {
            continue;
        };
        let zx = s.x + 13.0;
        let side = if e.home_x + e.w * 0.5 < zx { -1.0 } else { 1.0 };
        let foot_r = ((e.home_y + e.h + 2.0) / TS).floor() as i32;
        let grounded = solid(w, ((e.home_x + e.w * 0.5) / TS).floor() as i32, foot_r);
        let mut placed = false;
        for k in 0..8 {
            for dir in [side, -side] {
                let x = if dir < 0.0 {
                    zx - SHRINE_WARD - e.w - 4.0 - k as f32 * TS
                } else {
                    zx + SHRINE_WARD + 4.0 + k as f32 * TS
                };
                let (c0, c1) = ((x / TS).floor() as i32, ((x + e.w - 1.0) / TS).floor() as i32);
                let (r0, r1) = ((e.home_y / TS).floor() as i32, ((e.home_y + e.h - 1.0) / TS).floor() as i32);
                let body_free = (c0..=c1).all(|c| (r0..=r1).all(|r| !solid(w, c, r)));
                let ground_ok = !grounded || (c0..=c1).all(|c| solid(w, c, foot_r));
                if body_free && ground_ok {
                    let en = &mut w.enemies[i];
                    en.home_x = x;
                    en.x = x;
                    en.dir = dir;
                    placed = true;
                    break;
                }
            }
            if placed {
                break;
            }
        }
        if !placed {
            // Sin lugar cerca: ese enemigo no aparece
            let en = &mut w.enemies[i];
            en.alive = false;
            en.respawn_timer = i32::MAX;
        }
    }
}

pub fn build_realm_world(level_index: usize) -> RealmWorld {
    let level_index = level_index % REALM_COUNT;
    let mut w = match level_index {
        0 => roots::build(),
        1 => ink::build(),
        2 => magnet::build(),
        3 => storm::build(),
        4 => clock::build(),
        5 => music::build(),
        6 => ice::build(),
        7 => volcano::build(),
        8 => mirror::build(),
        9 => bubble::build(),
        10 => lantern::build(),
        11 => garden::build(),
        12 => observatory::build(),
        13 => workshop::build(),
        14 => dunes::build(),
        15 => dreams::build(),
        16 => fireworks::build(),
        17 => railway::build(),
        18 => tides::build(),
        19 => seasons::build(),
        20 => globe::build(),
        21 => bamboo::build(),
        22 => manor::build(),
        23 => temple::build(),
        24 => reverie::build(),
        25 => halls::build(),
        26 => cartridge::build(),
        27 => plaza::build(),
        28 => fair::build(),
        29 => flipper::build(),
        30 => highlands::build(),
        31 => theater::build(),
        32 => foundry::build(),
        33 => savanna::build(),
        34 => apiary::build(),
        35 => caldera::build(),
        36 => citadel::build(),
        37 => alchemy::build(),
        38 => yarn::build(),
        39 => post::build(),
        _ => fossil::build(),
    };
    w.level_index = level_index;
    // Vetas, Minera y Cueva de Vetas (3.11): se agregan al final para que los
    // índices de objetos, cofres y secretos de las partidas viejas no cambien
    let mut w = extras::add(veins::add(w));
    spread_pickups(&mut w);
    clear_shrine_zones(&mut w);
    // 3.32/3.33: the houses of every realm can be entered; their rooms go in
    // new rows under the map, so nothing in the realm moves
    w.add_home_rooms();
    // R-10: lista de burbujeros (son indestructibles: no cambian)
    for r in 0..w.rows {
        for c in 0..w.cols {
            if w.tiles[r * w.cols + c] == tile::VENT {
                w.vents.push(Vent {
                    c: c as i32,
                    r: r as i32,
                    timer: ((c * 37) % 90) as i32,
                });
            }
        }
    }
    // R-11: casillas de luz y de sombra (cambian con los faroles)
    w.light_cells = (0..w.tiles.len())
        .filter(|&i| is_light_tile(w.tiles[i]))
        .collect();
    // 3.16: gong de la revancha, junto a la arena del guardián
    w.place_gong();
    w.music = crate::sim::music_for(&w);
    w.music_candidate = w.music;
    w.pristine_tiles = w.tiles.clone();
    w.pristine_paint = w.paint.clone();
    w
}
