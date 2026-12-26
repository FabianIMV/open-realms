// ============================================================================
// Serializador JSON manual (sin core::fmt para números): ~60x más rápido que
// write!/format! cuando el motor corre como JavaScript (wasm2js) en Expo Go.
// ============================================================================

use crate::types::*;

pub struct Json {
    pub s: String,
}

impl Json {
    pub fn with_capacity(n: usize) -> Self {
        Self {
            s: String::with_capacity(n),
        }
    }

    #[inline]
    pub fn raw(&mut self, x: &str) {
        self.s.push_str(x);
    }

    #[inline]
    pub fn ch(&mut self, c: char) {
        self.s.push(c);
    }

    pub fn int(&mut self, v: i64) {
        if v == 0 {
            self.s.push('0');
            return;
        }
        let mut n = if v < 0 {
            self.s.push('-');
            (v as i128).unsigned_abs() as u64
        } else {
            v as u64
        };
        let mut buf = [0u8; 20];
        let mut i = buf.len();
        while n > 0 {
            i -= 1;
            buf[i] = b'0' + (n % 10) as u8;
            n /= 10;
        }
        for &b in &buf[i..] {
            self.s.push(b as char);
        }
    }

    /// Número con un decimal fijo.
    pub fn f1(&mut self, v: f32) {
        if !v.is_finite() {
            self.s.push('0');
            return;
        }
        let t = (v * 10.0).round() as i64;
        if t < 0 {
            self.s.push('-');
        }
        let a = t.unsigned_abs();
        self.int((a / 10) as i64);
        let d = a % 10;
        if d != 0 {
            self.s.push('.');
            self.s.push((b'0' + d as u8) as char);
        }
    }

    pub fn boolean(&mut self, b: bool) {
        self.s.push_str(if b { "true" } else { "false" });
    }

    pub fn str(&mut self, x: &str) {
        self.s.push('"');
        for c in x.chars() {
            match c {
                '"' => self.s.push_str("\\\""),
                '\\' => self.s.push_str("\\\\"),
                '\n' => self.s.push_str("\\n"),
                c if (c as u32) < 0x20 => self.s.push(' '),
                c => self.s.push(c),
            }
        }
        self.s.push('"');
    }

    pub fn key(&mut self, k: &str) {
        self.s.push('"');
        self.s.push_str(k);
        self.s.push_str("\":");
    }

    pub fn kint(&mut self, k: &str, v: i64) {
        self.key(k);
        self.int(v);
        self.s.push(',');
    }

    pub fn kf(&mut self, k: &str, v: f32) {
        self.key(k);
        self.f1(v);
        self.s.push(',');
    }

    pub fn kb(&mut self, k: &str, v: bool) {
        self.key(k);
        self.boolean(v);
        self.s.push(',');
    }

    pub fn ks(&mut self, k: &str, v: &str) {
        self.key(k);
        self.str(v);
        self.s.push(',');
    }

    /// Quita una coma final antes de cerrar un objeto/arreglo.
    pub fn close(&mut self, c: char) {
        if self.s.ends_with(',') {
            self.s.pop();
        }
        self.s.push(c);
    }

    pub fn flags<I: Iterator<Item = bool>>(&mut self, k: &str, it: I) {
        self.key(k);
        self.s.push('"');
        for b in it {
            self.s.push(if b { '1' } else { '0' });
        }
        self.s.push_str("\",");
    }
}

impl RealmWorld {
    pub fn to_snapshot_json(&self) -> String {
        let mut j = Json::with_capacity(self.tiles.len() * 2 + 32_768);
        j.ch('{');
        j.ks("realm", self.realm.as_str());
        j.kint("levelIndex", self.level_index as i64);
        j.kint("cols", self.cols as i64);
        j.kint("rows", self.rows as i64);
        // 3.32: rows of the realm you play in (the houses' rooms live in
        // rows under it: the map and the minimap stop here)
        j.kint("mapRows", self.play_rows() as i64);
        if self.home.enabled {
            // Each room: x, y, width, height, floor y, exit x, book x,
            // 4 floor spot x, 3 wall spot x, wall spot y; then the doors
            use crate::sim::home::*;
            j.key("homeRooms");
            j.ch('[');
            for i in 0..self.home.rooms.len() {
                let (oc, or) = self.home.origin[i];
                let fy = self.home_floor_y(i);
                j.ch('[');
                for v in [oc as f32 * TS, or as f32 * TS, ROOM_W as f32 * TS, ROOM_H as f32 * TS, fy] {
                    j.f1(v);
                    j.ch(',');
                }
                j.f1(self.home_x(i, EXIT_I));
                j.ch(',');
                j.f1(self.home_x(i, BOOK_I));
                j.ch(',');
                for k in FLOOR_I.iter().chain(WALL_I.iter()) {
                    j.f1(self.home_x(i, *k));
                    j.ch(',');
                }
                j.f1(fy - WALL_UP);
                j.raw("],");
            }
            j.close(']');
            j.ch(',');
            j.key("homeDoors");
            j.ch('[');
            for &(x, y) in &self.home.doors {
                j.ch('[');
                j.f1(x);
                j.ch(',');
                j.f1(y);
                j.raw("],");
            }
            j.close(']');
            j.ch(',');
        }
        j.kint("dayLength", self.day_length as i64);
        j.kb("hasDayNight", self.has_day_night);
        j.kint("waterRow", self.water_row as i64);
        j.kf("portalX", self.portal_x);
        j.kf("portalY", self.portal_y);
        j.kint("fragmentsNeeded", self.fragments_needed as i64);
        j.kint("relicsTotal", self.relics_total as i64);
        // 3.16: gong de la revancha (suelo bajo su centro)
        j.kf("gongX", self.gong_x);
        j.kf("gongY", self.gong_y);
        j.ks(
            "guardianName",
            self.guardian.as_ref().map(|g| g.name).unwrap_or(""),
        );

        // Tiles y pintura como texto compacto: chr(48 + valor). Using u32 so
        // tile IDs >= 208 (R-36+) encode as valid Unicode codepoints U+0100+
        // instead of overflowing u8; JS charCodeAt(i) - 48 decodes them unchanged.
        j.key("tiles");
        j.ch('"');
        for &t in &self.tiles {
            j.s.push(char::from_u32(48 + t as u32).unwrap_or('0'));
        }
        j.raw("\",");
        j.key("paint");
        j.ch('"');
        for &p in &self.paint {
            j.s.push((48 + p) as char);
        }
        j.raw("\",");

        j.key("surface");
        j.ch('[');
        for &v in &self.surface_row {
            j.int(v as i64);
            j.ch(',');
        }
        j.close(']');
        j.ch(',');

        j.key("quest");
        if let Some(q) = &self.quest {
            j.ch('{');
            j.kint("npc", q.npc as i64);
            j.ks("item", q.item);
            j.ks("offer", q.offer);
            j.ks("waiting", q.waiting);
            j.ks("thanks", q.thanks);
            j.close('}');
            j.ch(',');
        } else {
            j.raw("null,");
        }

        j.key("shrines");
        j.ch('[');
        for s in &self.shrines {
            j.ch('{');
            j.kint("id", s.id as i64);
            j.kf("x", s.x);
            j.kf("y", s.y);
            j.kb("active", s.active);
            j.ks("name", s.name);
            j.close('}');
            j.ch(',');
        }
        j.close(']');
        j.ch(',');

        j.key("fragments");
        j.ch('[');
        for f in &self.fragments {
            j.ch('{');
            j.kint("id", f.id as i64);
            j.kf("x", f.x);
            j.kf("y", f.y);
            j.ks("hint", f.hint);
            j.close('}');
            j.ch(',');
        }
        j.close(']');
        j.ch(',');

        j.key("beacons");
        j.ch('[');
        for b in &self.beacons {
            j.ch('{');
            j.kint("id", b.id as i64);
            j.kf("x", b.x);
            j.kf("y", b.y);
            j.kint("color", b.color as i64);
            j.close('}');
            j.ch(',');
        }
        j.close(']');
        j.ch(',');

        j.key("zones");
        j.ch('[');
        for z in &self.zones {
            j.ch('{');
            j.kf("x", z.x);
            j.kf("y", z.y);
            j.kf("w", z.w);
            j.kf("h", z.h);
            j.ks(
                "kind",
                match z.kind {
                    ZoneKind::Updraft => "updraft",
                    ZoneKind::Bubbles => "bubbles",
                    ZoneKind::Storm => "storm",
                },
            );
            j.close('}');
            j.ch(',');
        }
        j.close(']');
        j.ch(',');

        j.key("rods");
        j.ch('[');
        for r in &self.rods {
            j.ch('[');
            j.f1(r.x);
            j.ch(',');
            j.f1(r.y);
            j.ch(',');
            j.int(r.arena as i64);
            j.raw("],");
        }
        j.close(']');
        j.ch(',');

        j.key("fishingSpots");
        j.ch('[');
        for f in &self.fishing_spots {
            j.ch('[');
            j.f1(f.x);
            j.ch(',');
            j.f1(f.y);
            j.ch(',');
            j.f1(f.bob_x);
            j.ch(',');
            j.f1(f.bob_y);
            j.raw("],");
        }
        j.close(']');
        j.ch(',');

        j.key("sunflowers");
        j.ch('[');
        for sf in &self.sunflowers {
            j.ch('[');
            j.f1(sf.x);
            j.ch(',');
            j.f1(sf.y);
            j.raw("],");
        }
        j.close(']');
        j.ch(',');

        j.key("pickups");
        j.ch('[');
        for pk in &self.pickups {
            j.ch('[');
            j.int(pk.id as i64);
            j.ch(',');
            j.str(pk.kind.as_str());
            j.ch(',');
            j.f1(pk.x);
            j.ch(',');
            j.f1(pk.y);
            j.ch(',');
            j.int(pk.bob as i64);
            j.ch(',');
            j.int(pk.taken as i64);
            j.raw("],");
        }
        j.close(']');
        j.ch(',');

        j.key("explored");
        j.ch('"');
        for &e in &self.explored {
            j.ch(if e > 0 { '1' } else { '0' });
        }
        j.raw("\",");

        j.key("chests");
        j.ch('[');
        for c in &self.chests {
            j.ch('[');
            j.f1(c.x);
            j.ch(',');
            j.f1(c.y);
            j.ch(',');
            j.int(c.hidden as i64);
            j.ch(',');
            j.int(matches!(c.loot, ChestLoot::HeartContainer) as i64);
            j.raw("],");
        }
        j.close(']');
        j.ch(',');

        j.key("npcs");
        j.ch('[');
        for n in &self.npcs {
            j.ch('{');
            j.ks("kind", n.kind.as_str());
            j.ks("name", n.name);
            j.kf("x", n.x);
            j.kf("y", n.y);
            j.key("lines");
            j.ch('[');
            for l in &n.lines {
                j.str(l);
                j.ch(',');
            }
            j.close(']');
            j.ch(',');
            j.key("shop");
            j.ch('[');
            for it in &n.shop {
                j.ch('{');
                j.ks("kind", it.kind.as_str());
                j.ks("label", it.kind.label());
                j.kint("price", it.price as i64);
                j.close('}');
                j.ch(',');
            }
            j.close(']');
            j.close('}');
            j.ch(',');
        }
        j.close(']');
        j.ch(',');

        j.key("brawls");
        j.ch('[');
        for b in &self.brawls {
            j.ch('{');
            j.ks("name", b.name);
            j.kf("x", b.x);
            j.kf("y", b.y);
            j.close('}');
            j.ch(',');
        }
        j.close(']');
        j.ch(',');

        j.key("trials");
        j.ch('[');
        for t in &self.trials {
            j.ch('{');
            j.ks("name", t.name);
            j.kf("x", t.x);
            j.kf("y", t.y);
            j.kint("time", t.time_limit as i64);
            j.key("rings");
            j.ch('[');
            for &(rx, ry) in &t.rings {
                j.ch('[');
                j.f1(rx);
                j.ch(',');
                j.f1(ry);
                j.raw("],");
            }
            j.close(']');
            j.close('}');
            j.ch(',');
        }
        j.close(']');
        j.ch(',');

        j.key("secrets");
        j.ch('[');
        for s in &self.secrets {
            j.ch('[');
            j.f1(s.x);
            j.ch(',');
            j.f1(s.y);
            j.ch(',');
            j.f1(s.w);
            j.ch(',');
            j.f1(s.h);
            j.raw("],");
        }
        j.close(']');
        j.ch(',');

        j.key("decor");
        j.ch('[');
        for d in &self.decor {
            j.ch('[');
            j.str(d.kind.as_str());
            j.ch(',');
            j.f1(d.x);
            j.ch(',');
            j.f1(d.y);
            j.raw("],");
        }
        j.close(']');
        j.close('}');
        j.s
    }

    pub fn to_step_json(&mut self, events: &[RealmEvent], view_w: f32, view_h: f32) -> String {
        let mut j = Json::with_capacity(4096);
        j.ch('{');
        j.kint("frame", self.frame as i64);
        j.kint("clock", self.clock as i64);
        j.kb("isNight", self.is_night);
        j.kf("cameraX", self.camera_x);
        j.kf("cameraY", self.camera_y);
        j.kf("shake", self.shake);
        j.kint("orbs", self.orbs as i64);
        j.kint("score", self.score as i64);
        j.kint("relics", self.relics_collected as i64);
        j.kint("secretsFound", self.secrets_found as i64);
        j.kint("chestsOpened", self.chests_opened as i64);
        j.kb("portalOpen", self.portal_open);
        j.kb("portalNear", self.at_portal());
        j.kint("respawnShrine", self.respawn_shrine as i64);
        j.kb("cleared", self.cleared);
        j.kint("clearTimer", self.clear_timer as i64);
        j.kb("requestNext", self.request_next);
        j.kint("returnHold", self.return_hold as i64);
        j.kint("hintTimer", self.hint_timer as i64);
        if self.hint_seq != self.hint_sent_seq {
            self.hint_sent_seq = self.hint_seq;
            j.ks("hint", &self.hint);
        }
        j.ks("music", self.music);
        if self.home.enabled {
            // 3.32: [inside, spot, door, 9 per room, previews per room]
            let h = &self.home;
            j.key("home");
            j.ch('[');
            for v in [h.inside as i64, h.at as i64, h.near as i64] {
                j.int(v);
                j.ch(',');
            }
            for r in &h.rooms {
                for &v in r.floor.iter().chain(r.wall.iter()) {
                    j.int(v as i64);
                    j.ch(',');
                }
                j.int(r.paper as i64);
                j.ch(',');
                j.int(r.flooring as i64);
                j.ch(',');
            }
            for i in 0..h.rooms.len() {
                if i > 0 {
                    j.ch(',');
                }
                j.int(h.ghosts(i) as i64);
            }
            j.raw("],");
            if h.seq != h.sent_seq {
                let text = h.to_text();
                self.home.sent_seq = self.home.seq;
                j.ks("homeText", &text);
            }
        }
        j.kint("combo", self.combo as i64);
        j.kint("talk", self.talk_npc as i64);
        j.kint("built", self.blocks_placed as i64);
        j.kint("fishCaught", self.fish_caught as i64);
        j.kint("goldenFish", self.golden_fish as i64);
        j.kint("starsCaught", self.stars_caught as i64);
        j.kint("hooksUsed", self.hooks_used as i64);
        if self.realm == RealmId::Clock {
            j.kint("timeFreeze", self.time_freeze as i64);
            j.kint("freezeCool", self.freeze_cool as i64);
            j.kint("echoCool", self.echo_cool as i64);
            j.key("echo");
            if let Some((ex, ey, t)) = self.echo {
                j.ch('[');
                j.f1(ex);
                j.ch(',');
                j.f1(ey);
                j.ch(',');
                j.int(t as i64);
                j.raw("],");
            } else {
                j.raw("null,");
            }
            j.key("rewindTo");
            match self.rewind_target() {
                Some((rx, ry)) if self.echo_cool == 0 => {
                    j.ch('[');
                    j.f1(rx);
                    j.ch(',');
                    j.f1(ry);
                    j.raw("],");
                }
                _ => j.raw("null,"),
            }
            j.key("platesDown");
            j.ch('[');
            for (c, r) in self.plates_down() {
                j.int(c as i64);
                j.ch(',');
                j.int(r as i64);
                j.ch(',');
            }
            j.close(']');
            j.ch(',');
        }
        if self.realm == RealmId::Mirror {
            j.key("mirrors");
            j.ch('[');
            for m in self.mirrors.iter() {
                match m {
                    Some(m) => {
                        j.ch('[');
                        j.int(m.c as i64);
                        j.ch(',');
                        j.int(m.r as i64);
                        j.ch(',');
                        j.int(m.nx as i64);
                        j.ch(',');
                        j.int(m.ny as i64);
                        j.raw("],");
                    }
                    None => j.raw("null,"),
                }
            }
            j.close(']');
            j.ch(',');
            j.key("mirrorGuide");
            if let Some((x0, y0, x1, y1)) = self.mirror_guide {
                j.ch('[');
                j.f1(x0);
                j.ch(',');
                j.f1(y0);
                j.ch(',');
                j.f1(x1);
                j.ch(',');
                j.f1(y1);
                j.raw("],");
            } else {
                j.raw("null,");
            }
        }
        if self.realm == RealmId::Bubble {
            // [id, tipo, x, y, radio, vida, enemigo] de las pompas cerca de la cámara
            let (x0, y0) = (self.camera_x - 120.0, self.camera_y - 120.0);
            let (x1, y1) = (self.camera_x + view_w + 120.0, self.camera_y + view_h + 120.0);
            j.key("pompas");
            j.ch('[');
            for p in self.pompas.iter() {
                if p.life < 0 || p.x < x0 || p.x > x1 || p.y < y0 || p.y > y1 {
                    continue;
                }
                j.ch('[');
                j.int(p.id as i64);
                j.ch(',');
                j.int(p.kind as i64);
                j.ch(',');
                j.f1(p.x);
                j.ch(',');
                j.f1(p.y);
                j.ch(',');
                j.f1(p.r);
                j.ch(',');
                j.int(p.life as i64);
                j.ch(',');
                j.int(p.enemy as i64);
                j.raw("],");
            }
            j.close(']');
            j.ch(',');
            j.kint("floatTimer", self.float_timer as i64);
            j.kb("floatForced", self.float_forced);
            j.kb("floatSpent", self.float_spent);
            j.kint("riding", self.riding.map(|id| id as i64).unwrap_or(-1));
        }
        if self.realm == RealmId::Garden {
            j.kint("sizeState", self.size_state as i64);
            j.kint("giantTimer", self.giant_timer as i64);
            j.kint("giantCool", self.giant_cool as i64);
        }
        if self.realm == RealmId::Observatory {
            j.kb("gravInv", self.grav_inv);
            j.kb("gravReady", self.grav_ready);
            j.kint("gravAir", self.grav_air as i64);
            j.kint("astroCool", self.astro_cool as i64);
            // [id, x, y, vx, vy] de las estrellas lanzadas
            j.key("astroStars");
            j.ch('[');
            for st in self.astro_stars.iter() {
                j.ch('[');
                j.int(st.id as i64);
                j.ch(',');
                j.f1(st.x);
                j.ch(',');
                j.f1(st.y);
                j.ch(',');
                j.f1(st.vx);
                j.ch(',');
                j.f1(st.vy);
                j.raw("],");
            }
            j.close(']');
            j.ch(',');
        }
        if self.realm == RealmId::Dunes {
            j.kint("sandCarry", self.sand_carry as i64);
            j.kint("digCool", self.dig_cool as i64);
            j.kint("pourCool", self.pour_cool as i64);
            j.kint("quickSink", self.quick_sink as i64);
        }
        if self.realm == RealmId::Dreams {
            j.kint("lullabyCool", self.lullaby_cool as i64);
            j.kint("alarmCool", self.alarm_cool as i64);
            // [id, x, y] de las notas de la canción de cuna
            j.key("lullabies");
            j.ch('[');
            for l in self.lullabies.iter() {
                j.ch('[');
                j.int(l.id as i64);
                j.ch(',');
                j.f1(l.x);
                j.ch(',');
                j.f1(l.y);
                j.raw("],");
            }
            j.close(']');
            j.ch(',');
            // [enemigo, col, fila, fotogramas] de los bichos dormidos
            j.key("sleepers");
            j.ch('[');
            for s in self.sleepers.iter() {
                j.ch('[');
                j.int(s.enemy as i64);
                j.ch(',');
                j.int(s.c as i64);
                j.ch(',');
                j.int(s.r as i64);
                j.ch(',');
                j.int(s.timer as i64);
                j.raw("],");
            }
            j.close(']');
            j.ch(',');
        }
        if self.realm == RealmId::Workshop {
            j.kint("paperCarry", self.paper_carry as i64);
            j.kint("snipCool", self.snip_cool as i64);
            j.kint("pasteCool", self.paste_cool as i64);
            j.kint("foldPress", self.fold_press as i64);
        }
        if self.realm == RealmId::Fireworks {
            j.kint("sparkCool", self.spark_cool as i64);
            j.kint("rocketCool", self.rocket_cool as i64);
            // [id, tipo (0 chispa, 1 cohete), x, y, vx, vy] en vuelo
            j.key("fwShots");
            j.ch('[');
            for s in self.fw_shots.iter() {
                j.ch('[');
                j.int(s.id as i64);
                j.ch(',');
                j.int(s.kind as i64);
                j.ch(',');
                j.f1(s.x);
                j.ch(',');
                j.f1(s.y);
                j.ch(',');
                j.f1(s.vx);
                j.ch(',');
                j.f1(s.vy);
                j.raw("],");
            }
            j.close(']');
            j.ch(',');
            // Brasas que ya se apagan: [col, fila] (parpadean)
            j.key("embersFading");
            j.ch('[');
            for e in self.embers.iter().filter(|e| e.2 <= crate::sim::fireworks::EMBER_FADE) {
                j.int(e.0 as i64);
                j.ch(',');
                j.int(e.1 as i64);
                j.ch(',');
            }
            j.close(']');
            j.ch(',');
            j.kint("phoenixPerch", self.phoenix_perch as i64);
        }
        if self.realm == RealmId::Railway {
            j.kint("cartOn", self.cart_on as i64);
            j.kint("cartDir", if self.cart_dir < 0.0 { -1 } else { 1 });
            j.kint("railCool", self.rail_cool as i64);
            j.kint("railsOut", self.laid_rails.len() as i64);
            // El riel tendido más viejo (el próximo en recogerse): [col, fila]
            j.key("railOldest");
            j.ch('[');
            if let Some(&(c, r)) = self.laid_rails.first() {
                j.int(c as i64);
                j.ch(',');
                j.int(r as i64);
                j.ch(',');
            }
            j.close(']');
            j.ch(',');
            j.kint("expressDir", if self.express_dir < 0.0 { -1 } else { 1 });
        }
        if self.realm == RealmId::Tides {
            j.kint("tideLevel", self.tide_level as i64);
            j.kint("tideRow", self.tide_row as i64);
            j.kint("tideCool", self.tide_cool as i64);
            j.kint("kingDir", if self.king_dir < 0.0 { -1 } else { 1 });
        }
        if self.realm == RealmId::Seasons {
            j.kint("season", self.season as i64);
            j.kint("seasonCool", self.season_cool as i64);
            j.kint("stagDir", if self.stag_dir < 0.0 { -1 } else { 1 });
        }
        if self.realm == RealmId::Globe {
            j.kint("tilt", self.tilt as i64);
            j.kint("tiltCool", self.tilt_cool as i64);
            j.kint("golemDir", if self.golem_dir < 0.0 { -1 } else { 1 });
        }
        if self.realm == RealmId::Bamboo {
            j.kint("waterCool", self.water_cool as i64);
            j.kint("cutCool", self.cut_cool as i64);
            j.kint("mantisDir", if self.mantis_dir < 0.0 { -1 } else { 1 });
        }
        if self.realm == RealmId::Manor {
            j.kint("ghostTimer", self.ghost_timer as i64);
            j.kint("ghostCool", self.ghost_cool as i64);
            j.kint("possess", self.possess_kind as i64);
            j.kint("dukeDir", if self.duke_dir < 0.0 { -1 } else { 1 });
        }
        if self.realm == RealmId::Temple {
            j.kint("rewindCool", self.rewind_cool as i64);
            j.kint("ageCool", self.age_cool as i64);
            j.kint("sphinxDir", if self.sphinx_dir < 0.0 { -1 } else { 1 });
        }
        if self.is_odd() {
            // 3.54: how strange things are right now
            j.kint("oddSeen", self.odd_seen as i64);
            j.kb("oddDoor", self.odd_door_at().is_some() && self.talk_npc < 0);
            j.kint("deep", self.deep as i64);
            j.kint("deepHold", self.deep_hold as i64);
            j.kint("slipTime", self.slip_time as i64);
            j.kint("shyTrips", self.shy_trips as i64);
            if let Some(x) = self.tenant_x {
                j.kf("tenantX", x);
                j.kf("tenantY", self.tenant_y);
            }
        }
        if self.realm == RealmId::Reverie {
            j.kb("eyesClosed", self.eyes_closed);
            j.kint("blinkCool", self.blink_cool as i64);
            j.kint("doorCool", self.door_cool as i64);
            j.kint("doorC", self.door_c as i64);
            j.kint("doorR", self.door_r as i64);
            j.kint("setDir", if self.set_dir < 0.0 { -1 } else { 1 });
        }
        if self.realm == RealmId::Halls {
            j.kb("lightsOff", self.lights_off);
            j.kint("switchCool", self.switch_cool as i64);
            j.kint("chalkCool", self.chalk_cool as i64);
            j.kb("loopBroken", self.loop_broken);
            j.kint("flickerDir", if self.flicker_dir < 0.0 { -1 } else { 1 });
            // [c, r, dir] of the chalk marks on the walls
            j.key("chalkMarks");
            j.ch('[');
            for &(c, r, d) in self.chalk_marks.iter() {
                j.ch('[');
                j.int(c as i64);
                j.ch(',');
                j.int(r as i64);
                j.ch(',');
                j.int(d as i64);
                j.raw("],");
            }
            j.close(']');
            j.ch(',');
        }
        if self.realm == RealmId::Cartridge {
            j.kint("clipboard", self.clipboard as i64);
            j.kint("byteCopyCool", self.byte_copy_cool as i64);
            j.kint("bytePasteCool", self.byte_paste_cool as i64);
            // [c, r, kind] of your pasted blocks, the oldest first
            j.key("pasted");
            j.ch('[');
            for &(c, r, k, _) in self.pasted.iter() {
                j.ch('[');
                j.int(c as i64);
                j.ch(',');
                j.int(r as i64);
                j.ch(',');
                j.int(k as i64);
                j.raw("],");
            }
            j.close(']');
            j.ch(',');
            // [x, y, state] of the Fragmented Sprite's shards
            j.key("shards");
            j.ch('[');
            for &(x, y, st, _, _) in self.shards.iter() {
                j.ch('[');
                j.int(x.round() as i64);
                j.ch(',');
                j.int(y.round() as i64);
                j.ch(',');
                j.int(st as i64);
                j.raw("],");
            }
            j.close(']');
            j.ch(',');
        }
        if self.realm == RealmId::Plaza {
            j.kb("escalatorsFlipped", self.esc_flipped);
            j.kint("flipCool", self.flip_cool as i64);
            j.kint("cartCool", self.cart_cool as i64);
            j.kb("ridingCart", self.riding_cart);
            // [x, y, vx] of your shopping cart (empty when it isn't out)
            j.key("cart");
            j.ch('[');
            if let Some(t) = self.trolley {
                j.f1(t.x);
                j.ch(',');
                j.f1(t.y);
                j.ch(',');
                j.f1(t.vx);
            }
            j.raw("],");
        }
        if self.realm == RealmId::Fair {
            j.kint("pumpCool", self.pump_cool as i64);
            // [kind, stage, x, y] of what the pump works on now (kind 0
            // nothing, 1 puffy block, 2 dome, 3 tube, 4 balloon, 5 Grand
            // Puff's valve: then stage is the pumps so far)
            j.key("pumpTarget");
            j.ch('[');
            for (k, v) in self.pump_target.iter().enumerate() {
                if k > 0 {
                    j.ch(',');
                }
                j.f1(*v);
            }
            j.raw("],");
            // [frames left, c, r, c, r...] of an over-pumped inflatable shaking
            j.key("wobble");
            j.ch('[');
            if self.wobble_timer > 0 {
                j.int(self.wobble_timer as i64);
                for &(c, r) in &self.wobble_cells {
                    j.ch(',');
                    j.int(c as i64);
                    j.ch(',');
                    j.int(r as i64);
                }
            }
            j.raw("],");
            // [x, y, stage, wobble] of each balloon platform (flat list)
            j.key("balloons");
            j.ch('[');
            for (k, b) in self.balloons.iter().enumerate() {
                if k > 0 {
                    j.ch(',');
                }
                j.f1(b.x);
                j.ch(',');
                j.f1(b.y);
                j.ch(',');
                j.int(b.stage as i64);
                j.ch(',');
                j.int(b.wobble as i64);
            }
            j.raw("],");
            j.kint("ridingBalloon", self.riding_balloon.map(|i| i as i64).unwrap_or(-1));
            j.kint("domeChain", self.dome_chain as i64);
            j.kf("puffFace", self.puff_face);
        }
        // 3.41 Wonders: [kind, frames left, frames it lasts] (kind 0: none)
        j.key("wonder");
        j.ch('[');
        j.int(self.wonder as i64);
        j.ch(',');
        j.int(self.wonder_timer as i64);
        j.ch(',');
        j.int(crate::sim::wonders::W_TIME[self.wonder.min(5) as usize] as i64);
        j.raw("],");
        if !self.wonder_orbs.is_empty() {
            // [x, y, life] of each shower orb (flat)
            j.key("wonderOrbs");
            j.ch('[');
            for (k, o) in self.wonder_orbs.iter().enumerate() {
                if k > 0 {
                    j.ch(',');
                }
                j.f1(o.x);
                j.ch(',');
                j.f1(o.y);
                j.ch(',');
                j.int(o.life as i64);
            }
            j.raw("],");
        }
        if self.smash.on {
            let (c, r) = self.smash.target.unwrap_or((-1, -1));
            j.key("smash");
            j.ch('[');
            j.int(self.smash.count as i64);
            j.ch(',');
            j.int(c as i64);
            j.ch(',');
            j.int(r as i64);
            j.ch(',');
            j.int(self.smash_radius() as i64);
            j.ch(',');
            j.int(self.smash.held as i64);
            j.raw("],");
        }
        if let Some((x, y)) = self.wisp {
            let (tx, ty) = self.wisp_target().unwrap_or((x, y));
            j.key("wisp");
            j.ch('[');
            j.f1(x);
            j.ch(',');
            j.f1(y);
            j.ch(',');
            j.f1(tx);
            j.ch(',');
            j.f1(ty);
            j.raw("],");
        }
        if let Some(s) = self.wish_star {
            j.key("wishStar");
            j.ch('[');
            j.f1(s.x);
            j.ch(',');
            j.f1(s.y);
            j.ch(',');
            j.int(s.landed as i64);
            j.ch(',');
            j.int(s.life as i64);
            j.raw("],");
        }
        if self.realm == RealmId::Highlands {
            j.kint("wind", self.wind as i64);
            j.kint("windCool", self.wind_cool as i64);
            j.kb("glider", self.glider);
            j.kb("onUpdraft", self.on_updraft);
            j.kint("kiteDir", if self.kite_dir < 0.0 { -1 } else { 1 });
        }
        if self.realm == RealmId::Theater {
            j.kint("lamp", self.lamp as i64);
            j.kint("lampCool", self.lamp_cool as i64);
            j.kint("puppetDir", if self.puppet_dir < 0.0 { -1 } else { 1 });
        }
        if self.realm == RealmId::Foundry {
            j.kint("rotorCool", self.rotor_cool as i64);
            j.kint("colossusDir", if self.colossus_dir < 0.0 { -1 } else { 1 });
        }
        if self.realm == RealmId::Savanna {
            j.kint("boomCool", self.boom_cool as i64);
            j.kint("rhinoDir", if self.rhino_dir < 0.0 { -1 } else { 1 });
            j.key("boomerang");
            match self.boomerang {
                Some(b) => {
                    j.ch('[');
                    j.f1(b.x);
                    j.ch(',');
                    j.f1(b.y);
                    j.ch(',');
                    j.int(b.back as i64);
                    j.ch(',');
                    j.int(b.t as i64);
                    j.raw("],");
                }
                None => j.raw("null,"),
            }
            j.key("logs");
            j.ch('[');
            for (k, l) in self.logs.iter().enumerate() {
                if k > 0 {
                    j.ch(',');
                }
                j.f1(l.x);
                j.ch(',');
                j.f1(l.y);
            }
            j.raw("],");
            // The logs that still hang over the plain: [col, row under the rope]
            j.key("ropeLogs");
            j.ch('[');
            let mut first = true;
            for l in &self.links {
                if l.kind != crate::sim::savanna::LINK_LOG || self.tile_at(l.c, l.r) != tile::ROPE {
                    continue;
                }
                let mut rb = l.r;
                while self.tile_at(l.c, rb + 1) == tile::ROPE {
                    rb += 1;
                }
                if !first {
                    j.ch(',');
                }
                first = false;
                j.int(l.c as i64);
                j.ch(',');
                j.int((rb + 1) as i64);
            }
            j.raw("],");
        }
        if self.realm == RealmId::Apiary {
            j.kint("honeyCool", self.honey_cool as i64);
            j.kint("smokeCool", self.smoke_cool as i64);
            j.kint("smokeTimer", self.smoke_timer as i64);
            j.kb("honeyCling", self.honey_cling);
            j.kint("hornetDir", if self.hornet_dir < 0.0 { -1 } else { 1 });
            j.kint("hornetGum", self.hornet_gum as i64);
            j.kint("hornetBees", self.hornet_bees as i64);
            j.key("honeyShots");
            j.ch('[');
            for (k, s) in self.honey_shots.iter().enumerate() {
                if k > 0 {
                    j.ch(',');
                }
                j.f1(s.x);
                j.ch(',');
                j.f1(s.y);
            }
            j.raw("],");
        }
        if self.realm == RealmId::Caldera {
            j.kb("pressure", self.pressure);
            j.kint("pressureCool", self.pressure_cool as i64);
            j.kint("jetCool", self.jet_cool as i64);
            j.kint("jetTimer", self.jet_timer as i64);
            j.kint("steam", self.steam as i64);
            j.kb("jetReady", !self.jet_air);
            j.kint("nautilusDir", if self.nautilus_dir < 0.0 { -1 } else { 1 });
        }
        if self.realm == RealmId::Citadel {
            j.kint("lens", self.lens as i64);
            j.kint("lensCool", self.lens_cool as i64);
            j.kint("prismCool", self.prism_cool as i64);
            j.kint("gargoyleDir", if self.gargoyle_dir < 0.0 { -1 } else { 1 });
            j.kint("gargoyleColor", self.gargoyle_color as i64);
            j.kint("gargoyleLayers", self.gargoyle_layers as i64);
            j.kb("gargoyleFlicker", self.gargoyle_flickers());
            j.key("prismRays");
            j.ch('[');
            for (k, r) in self.prism_rays.iter().enumerate() {
                if k > 0 {
                    j.ch(',');
                }
                j.f1(r.x);
                j.ch(',');
                j.f1(r.y);
                j.ch(',');
                j.int(r.color as i64);
            }
            j.raw("],");
        }
        if self.realm == RealmId::Alchemy {
            j.kint("flaskCool", self.flask_cool as i64);
            j.kb("fizzUsed", self.fizz_used);
            j.kint("fizzTimer", self.fizz_timer as i64);
            j.kint("alembicDir", if self.alembic_dir < 0.0 { -1 } else { 1 });
            j.kint("alembicRoom", self.alembic_room as i64);
            j.key("flasks");
            j.ch('[');
            for (k, f) in self.flasks.iter().enumerate() {
                if k > 0 {
                    j.ch(',');
                }
                j.f1(f.x);
                j.ch(',');
                j.f1(f.y);
            }
            j.raw("],");
        }
        // R-39 to R-41 (3.53)
        if self.realm == RealmId::Yarn {
            j.kint("yarnCool", self.yarn_cool as i64);
            j.kint("threadTimer", self.thread_timer as i64);
            j.key("thread");
            j.ch('[');
            for (k, v) in self.thread.iter().enumerate() {
                if k > 0 {
                    j.ch(',');
                }
                j.f1(*v);
            }
            j.raw("],");
            j.kint("tangleDir", if self.tangle_dir < 0.0 { -1 } else { 1 });
            j.kint("tanglePulls", self.tangle_pulls as i64);
        }
        if self.realm == RealmId::Post {
            j.kint("stampCool", self.stamp_cool as i64);
            j.kint("swapCool", self.swap_cool as i64);
            // Center, floor and whether it wears your stamp
            j.key("parcels");
            j.ch('[');
            let mut first = true;
            for (i, p) in self.parcels.iter().enumerate() {
                if p.lost > 0 {
                    continue;
                }
                if !first {
                    j.ch(',');
                }
                first = false;
                j.f1(p.x);
                j.ch(',');
                j.f1(p.y);
                j.ch(',');
                j.int((self.stamped == Stamped::Parcel(i)) as i64);
            }
            j.raw("],");
            j.kint("stampedCritter", match self.stamped {
                Stamped::Critter(i) => i as i64,
                _ => -1,
            });
            j.kb("stampOn", self.stamped != Stamped::Nothing);
            j.key("stampShots");
            j.ch('[');
            for (k, s) in self.stamp_shots.iter().enumerate() {
                if k > 0 {
                    j.ch(',');
                }
                j.f1(s.x);
                j.ch(',');
                j.f1(s.y);
            }
            j.raw("],");
        }
        if self.realm == RealmId::Fossil {
            j.kb("nubOn", self.nub_on);
            j.kint("nubCool", self.nub_cool as i64);
            j.kint("nubCharge", self.nub_charge as i64);
            j.kint("nubChargeCool", self.nub_charge_cool as i64);
            j.kint("boneDir", if self.bone_dir < 0.0 { -1 } else { 1 });
            j.kint("boneRams", self.bone_rams as i64);
            j.key("pebbles");
            j.ch('[');
            for (k, s) in self.pebbles.iter().enumerate() {
                if k > 0 {
                    j.ch(',');
                }
                j.f1(s.x);
                j.ch(',');
                j.f1(s.y);
            }
            j.raw("],");
        }
        if self.realm == RealmId::Flipper {
            fn flat(j: &mut Json, key: &str, vals: &[f32]) {
                j.key(key);
                j.ch('[');
                for (k, v) in vals.iter().enumerate() {
                    if k > 0 {
                        j.ch(',');
                    }
                    j.f1(*v);
                }
                j.raw("],");
            }
            // [x, y, side, length, angle in degrees] of each flipper
            let v: Vec<f32> = self
                .flippers
                .iter()
                .flat_map(|f| [f.x, f.y, f.side as f32, f.len, f.angle.to_degrees()])
                .collect();
            flat(&mut j, "flippers", &v);
            // [x, y] of each steel ball in play
            let v: Vec<f32> = self.steel_balls.iter().filter(|b| b.respawn == 0).flat_map(|b| [b.x, b.y]).collect();
            flat(&mut j, "steelBalls", &v);
            // [x, y, radius, flash] of each pop bumper
            let v: Vec<f32> = self.bumpers.iter().flat_map(|b| [b.x, b.y, b.r, b.flash as f32]).collect();
            flat(&mut j, "bumpers", &v);
            // [x, y, w, h, side, flash] of each slingshot
            let v: Vec<f32> = self
                .slings
                .iter()
                .flat_map(|s| [s.x, s.y, s.w, s.h, s.side as f32, s.flash as f32])
                .collect();
            flat(&mut j, "slings", &v);
            // [x, y, letter (char code), lit, group] of each rollover lane
            let v: Vec<f32> = self
                .lanes
                .iter()
                .flat_map(|l| [l.x, l.y, l.letter as f32, l.lit as i32 as f32, l.group as f32])
                .collect();
            flat(&mut j, "lanes", &v);
            // [x, y, pull 0..60] of each plunger
            let v: Vec<f32> = self.plungers.iter().flat_map(|p| [p.x, p.y, p.charge as f32]).collect();
            flat(&mut j, "plungers", &v);
            flat(&mut j, "flipHeld", &[self.flip_held[0] as i32 as f32, self.flip_held[1] as i32 as f32]);
            j.kint("ridingFlipper", self.riding_flipper.map(|i| i as i64).unwrap_or(-1));
            j.kint("flipRise", if self.flip_launch_y > 0.0 { self.flip_rise as i64 } else { 0 });
            // The Warden: [shield x, then x, y, lit of its three targets, frames
            // until they light again]
            if self.guardian.as_ref().is_some_and(|g| g.kind == GuardianKind::JackpotWarden) {
                let mut v = vec![self.warden_shield()];
                for k in 0..3 {
                    let (x, y) = self.warden_target(k);
                    v.extend([x, y, self.warden_lit[k] as i32 as f32]);
                }
                v.push(self.warden_relight as f32);
                flat(&mut j, "warden", &v);
            }
        }
        if self.realm == RealmId::Lantern {
            // [id, x, y, apoyo] de los faroles encendidos
            j.key("faroles");
            j.ch('[');
            for f in self.faroles.iter() {
                j.ch('[');
                j.int(f.id as i64);
                j.ch(',');
                j.f1(f.x);
                j.ch(',');
                j.f1(f.y);
                j.ch(',');
                j.int(f.rest as i64);
                j.raw("],");
            }
            j.close(']');
            j.ch(',');
            j.kint("flashTimer", self.flash_timer as i64);
            j.kint("flashCool", self.flash_cool as i64);
            j.kb("flashSpent", self.flash_spent);
        }
        if self.realm == RealmId::Music {
            j.kint("beatPhase", self.beat_phase as i64);
            j.kint("beatTimer", self.beat_timer as i64);
            j.kint("metroCool", self.metro_cool as i64);
        }
        if self.realm == RealmId::Music || self.realm == RealmId::Ice {
            j.key("bells");
            j.ch('[');
            for b in &self.bells {
                j.int(b.c as i64);
                j.ch(',');
                j.int(b.r as i64);
                j.ch(',');
                j.int(b.lit as i64);
                j.ch(',');
                j.int(b.arena as i64);
                j.ch(',');
                j.int(b.rung as i64);
                j.ch(',');
            }
            j.close(']');
            j.ch(',');
        }
        let (rung, total) = self.bells_rung();
        j.kint("bellsRung", rung as i64);
        j.kint("bellsTotal", total as i64);
        j.kint("pianoNotes", self.piano_notes as i64);
        j.kint("metroUsed", self.metro_used as i64);
        j.kint("frozenMade", self.frozen_made as i64);
        j.kint("flamesUsed", self.flames_used as i64);
        j.kint("eruptions", self.eruptions as i64);
        j.kint("knockdowns", self.knockdowns as i64);
        j.kint("mirrorsMade", self.mirrors_made as i64);
        j.kint("warps", self.warps as i64);
        j.kint("reflects", self.reflects as i64);
        j.kint("pompasBlown", self.pompas_blown as i64);
        j.kint("traps", self.traps as i64);
        j.kint("pops", self.pops as i64);
        j.kint("rides", self.rides as i64);
        j.kint("floats", self.floats as i64);
        j.kint("farolesThrown", self.faroles_thrown as i64);
        j.kint("flashes", self.flashes as i64);
        j.kint("shadesLit", self.shades_lit as i64);
        j.kint("farolesLost", self.faroles_lost as i64);
        j.kint("shrinks", self.shrinks as i64);
        j.kint("grows", self.grows as i64);
        j.kint("cookiesBroken", self.cookies_broken as i64);
        j.kint("giantCrushes", self.giant_crushes as i64);
        j.kint("gravFlips", self.grav_flips as i64);
        j.kint("starsThrown", self.stars_thrown as i64);
        j.kint("enemiesFlipped", self.enemies_flipped as i64);
        j.kint("meteorsBroken", self.meteors_broken as i64);
        j.kint("papersCut", self.papers_cut as i64);
        j.kint("papersPasted", self.papers_pasted as i64);
        j.kint("origamiCut", self.origami_cut as i64);
        j.kint("monarchCrashes", self.monarch_crashes as i64);
        j.kint("sandDug", self.sand_dug as i64);
        j.kint("sandPoured", self.sand_poured as i64);
        j.kint("sandBuried", self.sand_buried as i64);
        j.kint("scorpionStucks", self.scorpion_stucks as i64);
        j.kint("dreamSleeps", self.dream_sleeps as i64);
        j.kint("dreamFlowers", self.dream_flowers as i64);
        j.kint("dreamLaunches", self.dream_launches as i64);
        j.kint("insomniacScares", self.insomniac_scares as i64);
        j.kint("pillowBounces", self.pillow_bounces as i64);
        j.kint("fusesLit", self.fuses_lit as i64);
        j.kint("powderBlown", self.powder_blown as i64);
        j.kint("mortarLaunches", self.mortar_launches as i64);
        j.kint("rocketsFired", self.rockets_fired as i64);
        j.kint("phoenixFalls", self.phoenix_falls as i64);
        j.kint("cartRides", self.cart_rides as i64);
        j.kint("railsLaid", self.rails_laid as i64);
        j.kint("switchJumps", self.switch_jumps as i64);
        j.kint("coalSmashed", self.coal_smashed as i64);
        j.kint("cartRams", self.cart_rams as i64);
        j.kint("expressDerails", self.express_derails as i64);
        j.kint("tideShifts", self.tide_shifts as i64);
        j.kint("raftLifts", self.raft_lifts as i64);
        j.kint("clamSwims", self.clam_swims as i64);
        j.kint("kingStrands", self.king_strands as i64);
        j.kint("seasonShifts", self.season_shifts as i64);
        j.kint("leafBounces", self.leaf_bounces as i64);
        j.kint("iceSteps", self.ice_steps as i64);
        j.kint("stagSlips", self.stag_slips as i64);
        j.kint("tiltShifts", self.tilt_shifts as i64);
        j.kint("giftSlides", self.gift_slides as i64);
        j.kint("giftCrushes", self.gift_crushes as i64);
        j.kint("golemKnocks", self.golem_knocks as i64);
        j.kint("bambooWaters", self.bamboo_waters as i64);
        j.kint("bambooCuts", self.bamboo_cuts as i64);
        j.kint("bambooRides", self.bamboo_rides as i64);
        j.kint("mantisFlips", self.mantis_flips as i64);
        j.kint("ghostShifts", self.ghost_shifts as i64);
        j.kint("possessions", self.possessions as i64);
        j.kint("platesPressed", self.plates_pressed as i64);
        j.kint("specterSpooks", self.specters_spooked as i64);
        j.kint("dukeSpooks", self.duke_spooks as i64);
        j.kint("timeRewinds", self.time_rewinds as i64);
        j.kint("timeAges", self.time_ages as i64);
        j.kint("ancientTrees", self.ancient_trees as i64);
        j.kint("crittersAged", self.critters_aged as i64);
        j.kint("sphinxFalls", self.sphinx_falls as i64);
        j.kint("blinks", self.blinks as i64);
        j.kint("doorTrips", self.door_trips as i64);
        j.kint("dreamCritters", self.dream_critters as i64);
        j.kint("setDrops", self.set_drops as i64);
        j.kint("switchesFlipped", self.switches_flipped as i64);
        j.kint("chalkDrawn", self.chalk_drawn as i64);
        j.kint("seamsOpened", self.seams_opened as i64);
        j.kint("flickerFalls", self.flicker_falls as i64);
        j.kint("blocksCopied", self.blocks_copied as i64);
        j.kint("blocksPasted", self.blocks_pasted as i64);
        j.kint("heavyCrushes", self.heavy_crushes as i64);
        j.kint("shardsRestored", self.shards_restored as i64);
        j.kint("spriteFlawless", self.sprite_flawless as i64);
        j.kint("byteBounces", self.byte_bounces as i64);
        j.kb("debugMenuFound", self.debug_menu_found);
        j.kint("plazaFlips", self.plaza_flips as i64);
        j.kint("cartKnocks", self.cart_knocks as i64);
        j.kint("cartDrops", self.cart_drops as i64);
        j.kint("bustSplashes", self.bust_splashes as i64);
        j.kint("bustSkyhigh", self.bust_skyhigh as i64);
        j.kb("hiddenStoreFound", self.hidden_store_found);
        j.kint("fairPumps", self.fair_pumps as i64);
        j.kint("fairValves", self.fair_valves as i64);
        j.kint("houndPops", self.hound_pops as i64);
        j.kint("domeChainBest", self.dome_chain_best as i64);
        j.kint("puffBursts", self.puff_bursts as i64);
        j.kb("prizeBoothFound", self.prize_booth_found);
        j.kint("flips", self.flips as i64);
        j.kint("bumperPops", self.bumper_pops as i64);
        j.kint("targetsDropped", self.targets_dropped as i64);
        j.kint("flipBestRise", self.flip_best_rise as i64);
        j.kint("jackpots", self.jackpots as i64);
        j.kb("bonusLaneFound", self.bonus_lane_found);
        j.kint("windTurns", self.wind_turns as i64);
        j.kint("gliderOpens", self.glider_opens as i64);
        j.kint("updraftRides", self.updraft_rides as i64);
        j.kint("ramStops", self.ram_stops as i64);
        j.kint("kiteDrops", self.kite_drops as i64);
        j.kint("lampTurns", self.lamp_turns as i64);
        j.kint("puppetSlumps", self.puppet_slumps as i64);
        j.kint("rotorTurns", self.rotor_turns as i64);
        j.kint("rotorJams", self.rotor_jams as i64);
        j.kint("colossusBonks", self.colossus_bonks as i64);
        j.kint("boomerangThrows", self.boomerang_throws as i64);
        j.kint("totemsLit", self.totems_lit as i64);
        j.kint("ropesCut", self.ropes_cut as i64);
        j.kint("rhinoDrops", self.rhino_drops as i64);
        j.kint("boomerangOrbs", self.boomerang_orbs as i64);
        j.kint("apiaryShots", self.apiary_shots as i64);
        j.kint("apiaryPuffs", self.apiary_puffs as i64);
        j.kint("apiaryValves", self.apiary_valves as i64);
        j.kint("hornetDrops", self.hornet_drops as i64);
        j.kint("calderaJets", self.caldera_jets as i64);
        j.kint("calderaValves", self.caldera_valves as i64);
        j.kint("coralsBroken", self.corals_broken as i64);
        j.kint("nautilusFlips", self.nautilus_flips as i64);
        j.kint("lensShifts", self.lens_shifts as i64);
        j.kint("prismShots", self.prism_shots as i64);
        j.kint("prismsLit", self.prisms_lit as i64);
        j.kint("gargoyleDrops", self.gargoyle_drops as i64);
        j.kint("flasksThrown", self.flasks_thrown as i64);
        j.kint("acidCured", self.acid_cured as i64);
        j.kint("cauldronsLit", self.cauldrons_lit as i64);
        j.kint("fizzBoosts", self.fizz_boosts as i64);
        j.kint("alembicDrops", self.alembic_drops as i64);
        j.kint("stitches", self.stitches as i64);
        j.kint("scarves", self.scarves as i64);
        j.kint("unravels", self.unravels as i64);
        j.kint("knobsPulled", self.knobs_pulled as i64);
        j.kint("tangleFalls", self.tangle_falls as i64);
        j.kint("stampsThrown", self.stamps_thrown as i64);
        j.kint("swaps", self.swaps as i64);
        j.kint("scalesTipped", self.scales_tipped as i64);
        j.kint("frankerJams", self.franker_jams as i64);
        j.kint("nubRides", self.nub_rides as i64);
        j.kint("nubLeaps", self.nub_leaps as i64);
        j.kint("bouldersSmashed", self.boulders_smashed as i64);
        j.kint("chimesRung", self.chimes_rung as i64);
        j.kint("boneFalls", self.bone_falls as i64);
        j.kint("wondersSeen", self.wonders_seen as i64);
        j.kint("showerOrbs", self.shower_orbs as i64);
        j.kint("wishStars", self.wish_stars as i64);
        let (banks_down, banks_total) = self.banks_down();
        j.kint("banksDown", banks_down as i64);
        j.kint("banksTotal", banks_total as i64);
        j.kint("veinsBroken", self.veins_broken as i64);
        j.kint("gemsBroken", self.gems_broken as i64);
        j.kint("starKills", self.star_kills as i64);
        j.kint("goldenKills", self.golden_kills as i64);
        j.kint("drillBreaks", self.drill_breaks as i64);
        j.kint("cold", self.cold as i64);
        j.kint("freezesUsed", self.freezes_used as i64);
        j.kint("echoesUsed", self.echoes_used as i64);
        j.kint("echoOpens", self.echo_opens as i64);
        j.ks("lastCatch", self.last_catch);
        j.key("fishing");
        if let Some((spot, state, timer)) = self.fishing {
            j.ch('[');
            j.int(spot as i64);
            j.ch(',');
            j.int(state as i64);
            j.ch(',');
            j.int(timer as i64);
            j.raw("],");
        } else {
            j.raw("null,");
        }
        j.kint(
            "questState",
            self.quest.as_ref().map(|q| q.state as i64).unwrap_or(-1),
        );

        let p = &self.player;
        j.key("player");
        j.ch('{');
        j.kf("x", p.x);
        j.kf("y", p.y);
        j.kf("vx", p.vx);
        j.kf("vy", p.vy);
        j.kf("w", p.w);
        j.kf("h", p.h);
        j.kint("facing", if p.facing < 0.0 { -1 } else { 1 });
        j.kb("onGround", p.on_ground);
        j.kint("hp", p.hp as i64);
        j.kint("maxHp", p.max_hp as i64);
        j.kint("invuln", p.invuln as i64);
        // Assist mode: the client draws the half heart (sent only while it's on)
        if self.assist {
            j.kb("assist", true);
            j.kb("halfHeart", self.assist_half_lost());
        }
        j.kint("starTimer", p.star_timer as i64);
        j.kb("climbing", p.climbing);
        j.kb("swimming", p.swimming);
        j.kb("gliding", p.gliding);
        j.ks("stuck", p.stuck.as_str());
        j.kint("oxygen", p.oxygen as i64);
        j.kint("maxOxygen", p.max_oxygen as i64);
        j.kint("polarity", p.polarity as i64);
        j.kint("paintColor", p.paint_color as i64);
        j.kint("seeds", p.seeds as i64);
        j.kint("maxSeeds", p.max_seeds as i64);
        j.kint("blocks", p.blocks as i64);
        j.kint("maxBlocks", p.max_blocks as i64);
        j.kint("drilling", p.drilling as i64);
        j.kint("shooting", p.shooting as i64);
        j.kint("dashTimer", p.dash_timer as i64);
        j.kint("dashCooldown", p.dash_cooldown as i64);
        j.kb("slamming", p.slamming);
        j.kint("drillUp", p.drill_up as i64);
        j.kint("anim", p.anim as i64);
        j.kint("landTimer", p.land_timer as i64);
        j.kint("deathTimer", p.death_timer as i64);
        j.kb("hooked", p.hooked);
        j.kf("hookX", p.hook_x);
        j.kf("hookY", p.hook_y);
        j.kint("gusts", p.gusts as i64);
        j.close('}');
        j.ch(',');

        let u = &self.upgrades;
        j.key("upgrades");
        j.ch('{');
        j.kb("doubleJump", u.double_jump);
        j.kb("diamondDrill", u.diamond_drill);
        j.kb("paintOrange", u.paint_orange);
        j.kb("paintGreen", u.paint_green);
        j.kb("oxygenTank", u.oxygen_tank);
        j.kb("magnetBoots", u.magnet_boots);
        j.kb("treasureMap", u.treasure_map);
        j.kb("orbMagnet", u.orb_magnet);
        j.kb("dashTurbo", u.dash_turbo);
        j.kb("rapidInk", u.rapid_ink);
        j.kb("pulseAmp", u.pulse_amp);
        j.kb("longHook", u.long_hook);
        j.kb("doubleGust", u.double_gust);
        j.kb("vineBurst", u.vine_burst);
        j.kb("wideDrill", u.wide_drill);
        j.kb("veinSense", u.vein_sense);
        j.kb("turboDrill", u.turbo_drill);
        j.close('}');
        j.ch(',');

        j.key("guardian");
        if let Some(ref g) = self.guardian {
            j.ch('{');
            j.ks("kind", g.kind.as_str());
            j.ks("name", g.name);
            j.kf("x", g.x);
            j.kf("y", g.y);
            j.kf("w", g.w);
            j.kf("h", g.h);
            j.kint("hp", g.hp as i64);
            j.kint("maxHp", g.max_hp as i64);
            j.kb("active", g.active);
            j.kb("defeated", g.defeated);
            j.kint("phase", g.phase as i64);
            j.kint("state", g.state as i64);
            j.kint("hurtTimer", g.hurt_timer as i64);
            j.kint("polarity", g.polarity as i64);
            j.kint("neededColor", g.needed_color as i64);
            j.kb("onGround", g.on_ground);
            j.kint("stun", g.stun as i64);
            // 3.15: hacia dónde se mueve (el Escarabajo mira hacia su embestida)
            j.kf("vx", g.vx);
            j.close('}');
            j.ch(',');
        } else {
            j.raw("null,");
        }

        // Enemigos visibles (cerca de la cámara)
        let (cx0, cy0) = (self.camera_x - 260.0, self.camera_y - 260.0);
        let (cx1, cy1) = (
            self.camera_x + view_w + 260.0,
            self.camera_y + view_h + 260.0,
        );
        j.key("enemies");
        j.ch('[');
        for (i, e) in self.enemies.iter().enumerate() {
            if !e.alive || (e.night_only && !self.is_night) {
                continue;
            }
            if e.x < cx0 || e.x > cx1 || e.y < cy0 || e.y > cy1 {
                continue;
            }
            j.ch('[');
            j.int(i as i64);
            j.ch(',');
            j.str(e.kind.as_str());
            j.ch(',');
            j.f1(e.x);
            j.ch(',');
            j.f1(e.y);
            j.ch(',');
            j.f1(e.w);
            j.ch(',');
            j.f1(e.h);
            j.ch(',');
            j.int(if e.dir < 0.0 { -1 } else { 1 });
            j.ch(',');
            j.int(e.hurt_timer as i64);
            j.ch(',');
            j.int(e.state as i64);
            j.ch(',');
            j.int(e.tick as i64);
            j.ch(',');
            j.int(e.golden as i64);
            j.raw("],");
        }
        j.close(']');
        j.ch(',');

        j.key("pk");
        j.ch('[');
        for idx in self.dirty_pickups.drain(..) {
            j.ch('[');
            j.int(idx as i64);
            j.ch(',');
            j.int(self.pickups[idx].taken as i64);
            j.raw("],");
        }
        j.close(']');
        j.ch(',');

        j.flags("frag", self.fragments.iter().map(|f| f.taken));
        j.flags("beac", self.beacons.iter().map(|b| b.lit));
        j.flags("rod", self.rods.iter().map(|r| r.charged));
        j.key("rodGlow");
        j.ch('[');
        for r in &self.rods {
            j.int(r.glow as i64);
            j.ch(',');
        }
        j.close(']');
        j.ch(',');
        j.key("strikes");
        j.ch('[');
        for st in &self.strikes {
            j.ch('[');
            j.f1(st.x);
            j.ch(',');
            j.f1(st.top);
            j.ch(',');
            j.f1(st.bottom);
            j.ch(',');
            j.int(st.warn as i64);
            j.ch(',');
            j.int(st.hit as i64);
            j.ch(',');
            j.int(st.from_boss as i64);
            j.raw("],");
        }
        j.close(']');
        j.ch(',');
        j.flags("shr", self.shrines.iter().map(|s| s.active));
        j.flags("chs", self.chests.iter().map(|c| c.opened));
        j.flags("sec", self.secrets.iter().map(|s| s.found));
        j.flags(
            "trd",
            self.trials.iter().map(|t| t.state == TrialState::Done),
        );
        j.flags("brw", self.brawls.iter().map(|b| b.wins > 0));
        j.kint("brawlWins", self.brawl_wins as i64);
        // 3.50: moving platforms, a flat list of [x, y, width, ax, ay, bx,
        // by]: the two ends of its path (where its middle goes), or for a dial
        // its center, its radius and -1. And the one you stand on
        j.key("ferries");
        j.ch('[');
        for (k, f) in self.ferries.iter().enumerate() {
            if k > 0 {
                j.ch(',');
            }
            let (ax, ay, bx, by) = match f.path {
                FerryPath::Dial { cx, cy, r, .. } => (cx, cy, r, -1.0),
                FerryPath::Line { x0, y0, x1, y1, .. } | FerryPath::Pole { x0, y0, x1, y1 } => {
                    (x0 + f.w * 0.5, y0, x1 + f.w * 0.5, y1)
                }
            };
            for (n, v) in [f.x, f.y, f.w, ax, ay, bx, by].into_iter().enumerate() {
                if n > 0 {
                    j.ch(',');
                }
                j.f1(v);
            }
        }
        j.raw("],");
        j.kint("ridingFerry", self.riding_ferry.map(|i| i as i64).unwrap_or(-1));
        // 3.16: revancha de guardianes
        j.kb("fury", self.fury);
        j.kint("furyWins", self.fury_wins as i64);
        j.kint("furyTime", self.fury_time as i64);
        j.kint("furyBest", self.fury_best as i64);

        j.key("npcLines");
        j.ch('[');
        for n in &self.npcs {
            j.int(n.line as i64);
            j.ch(',');
        }
        j.close(']');
        j.ch(',');
        j.key("sold");
        j.ch('[');
        for n in &self.npcs {
            let mut mask = 0i64;
            for (i, it) in n.shop.iter().enumerate() {
                if it.sold {
                    mask |= 1 << i;
                }
            }
            j.int(mask);
            j.ch(',');
        }
        j.close(']');
        j.ch(',');

        j.key("brawl");
        if let Some(bi) = self.active_brawl {
            let b = &self.brawls[bi];
            j.ch('[');
            j.int(bi as i64);
            j.ch(',');
            j.int(b.wave as i64);
            j.ch(',');
            j.int(b.timer as i64);
            j.ch(',');
            j.int(self.brawl_left(bi) as i64);
            j.ch(',');
            j.int(b.pause as i64);
            j.raw("],");
        } else {
            j.raw("null,");
        }

        j.key("trial");
        if let Some(ti) = self.active_trial {
            let t = &self.trials[ti];
            j.ch('[');
            j.int(ti as i64);
            j.ch(',');
            j.int(t.timer as i64);
            j.ch(',');
            j.int(t.mask as i64);
            j.raw("],");
        } else {
            j.raw("null,");
        }

        j.key("proj");
        j.ch('[');
        for pr in &self.projectiles {
            j.ch('[');
            j.int(pr.id as i64);
            j.ch(',');
            j.str(pr.kind.as_str());
            j.ch(',');
            j.f1(pr.x);
            j.ch(',');
            j.f1(pr.y);
            j.ch(',');
            // La luz de R-9 no lleva pintura: el color dice de quién es (1 =
            // tuya, reflejada) y el radio trae su velocidad vertical
            let light = pr.kind == ProjectileKind::Light;
            j.int(if light { pr.player_owned as i64 } else { pr.color as i64 });
            j.ch(',');
            j.int(pr.life as i64);
            j.ch(',');
            j.int(pr.max_life as i64);
            j.ch(',');
            j.f1(if light { pr.vy } else { pr.radius });
            j.ch(',');
            j.f1(pr.vx);
            j.raw("],");
        }
        j.close(']');
        j.ch(',');

        j.key("fx");
        j.ch('[');
        for f in self.fx.drain(..) {
            j.ch('[');
            j.int(f.kind as i64);
            j.ch(',');
            j.f1(f.x);
            j.ch(',');
            j.f1(f.y);
            j.ch(',');
            j.int(f.color as i64);
            j.ch(',');
            j.int(f.n as i64);
            j.raw("],");
        }
        j.close(']');
        j.ch(',');

        j.key("ft");
        j.ch('[');
        for t in self.texts.drain(..) {
            j.ch('[');
            j.f1(t.x);
            j.ch(',');
            j.f1(t.y);
            j.ch(',');
            j.int(t.color as i64);
            j.ch(',');
            j.str(&t.text);
            j.raw("],");
        }
        j.close(']');
        j.ch(',');

        j.key("dt");
        j.ch('[');
        for (c, r, t) in self.dirty_tiles.drain(..) {
            j.ch('[');
            j.int(c as i64);
            j.ch(',');
            j.int(r as i64);
            j.ch(',');
            j.int(t as i64);
            j.raw("],");
        }
        j.close(']');
        j.ch(',');

        j.key("dp");
        j.ch('[');
        for (c, r, p) in self.dirty_paint.drain(..) {
            j.ch('[');
            j.int(c as i64);
            j.ch(',');
            j.int(r as i64);
            j.ch(',');
            j.int(p as i64);
            j.raw("],");
        }
        j.close(']');
        j.ch(',');

        j.key("de");
        j.ch('[');
        for idx in self.dirty_explore.drain(..) {
            j.int(idx as i64);
            j.ch(',');
        }
        j.close(']');
        j.ch(',');

        j.key("events");
        j.ch('[');
        for ev in events {
            match ev {
                RealmEvent::Sfx(id) => {
                    j.raw("{\"type\":\"sfx\",\"id\":");
                    j.str(id);
                    j.raw("},");
                }
                RealmEvent::Haptic(k) => {
                    j.raw("{\"type\":\"haptic\",\"kind\":");
                    j.str(k);
                    j.raw("},");
                }
                RealmEvent::Kill { kind, golden } => {
                    j.raw("{\"type\":\"kill\",\"kind\":");
                    j.str(kind);
                    j.raw(if *golden { ",\"golden\":true}," } else { ",\"golden\":false}," });
                }
                RealmEvent::Cleared {
                    realm_index,
                    score,
                    new_orbs,
                    relics,
                    explored_pct,
                    time_frames,
                    secrets,
                    chests,
                } => {
                    j.raw("{\"type\":\"realm_cleared\",");
                    j.kint("realmIndex", *realm_index as i64);
                    j.kint("score", *score as i64);
                    j.kint("newOrbs", *new_orbs as i64);
                    j.kint("relics", *relics as i64);
                    j.kint("exploredPct", *explored_pct as i64);
                    j.kint("timeFrames", *time_frames as i64);
                    j.kint("secrets", *secrets as i64);
                    j.kint("chests", *chests as i64);
                    j.close('}');
                    j.ch(',');
                }
            }
        }
        j.close(']');
        j.close('}');
        j.s
    }
}
