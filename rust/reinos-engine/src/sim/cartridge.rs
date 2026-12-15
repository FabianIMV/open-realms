// ============================================================================
// R-27 CORRUPTED CARTRIDGE: Rumbo falls inside a damaged game cartridge.
// Palette stripes slide out of line, scanlines roll over everything, tile
// fragments float loose, magenta-and-black missing-texture blocks stand in
// for whatever should have been there and the sky is pure static.
//  - Y is COPY: the data block in front of you (a data brick, a bounce byte
//    or a heavy byte) goes onto your clipboard. The block stays where it is.
//  - X is PASTE: a copy of whatever is on the clipboard appears in the empty
//    cell in front of you (on the ground, first the floor cell ahead, so
//    you can bridge a pit one brick at a time). Only MAX_PASTED copies exist
//    at once: one more and the oldest dissolves. Pasted blocks are only
//    copies: they vanish when you travel or respawn, and they aren't saved
//    (the clipboard is).
//      * a data brick is just solid ground (and static can't scramble it);
//      * a bounce byte springs you very high;
//      * a heavy byte falls if there's nothing under it, crushes the
//        critters it lands on and presses byte plates, which open the
//        corrupted gates linked to them for good.
//  - Static is a hazard sea: it scrambles you back to solid ground.
//  - The Fragmented Sprite blinks from place to place around the Checksum
//    Vault with three glitched shards of itself in orbit. It can't be
//    stomped: copy a shard (Y, next to it) and paste it into the Checksum
//    Altar (X, next to the altar). Each restored shard hurts it. While you
//    carry one it chases you faster; in its fury it blinks more often and
//    scatters its shards further.
// ============================================================================

use crate::types::*;

use super::RealmEvent;

/// Bounce of a bounce byte (and the extra with the jump button held)
pub const BYTE_BOUNCE: f32 = 17.0;
pub const BYTE_JUMP: f32 = 1.5;
/// Frames between two copies and two pastes
pub const COPY_COOL: i32 = 14;
pub const PASTE_COOL: i32 = 14;
/// Pasted blocks that can exist at once (one more and the oldest dissolves)
pub const MAX_PASTED: usize = 3;
/// Frames a falling heavy byte takes to drop one cell
pub const HEAVY_FALL: u64 = 3;
/// What can be on the clipboard
pub const CLIP_EMPTY: u8 = 0;
pub const CLIP_BRICK: u8 = 1;
pub const CLIP_BOUNCE: u8 = 2;
pub const CLIP_HEAVY: u8 = 3;
pub const CLIP_SHARD: u8 = 4;

/// The ground row of the map
pub const G: i32 = 74;
/// The hidden debug menu over the Debug Room (column, row, width, height)
pub const DEBUG_MENU: (i32, i32, i32, i32) = (45, 63, 6, 4);
/// The Dead Pixel Cave (columns, and the first air row)
pub const CAVE_L: i32 = 241;
pub const CAVE_R: i32 = 300;
pub const CAVE_TOP: i32 = 64;
/// The Checksum Vault: the arena's columns, its first air row and its floor
pub const ARENA_L: i32 = 304;
pub const ARENA_R: i32 = 353;
pub const ARENA_TOP: i32 = 51;
pub const ARENA_FLOOR: i32 = 74;
/// The Checksum Altar (column; it stands on the floor)
pub const ALTAR_C: i32 = 306;
/// Size and health of the Fragmented Sprite (each restored shard takes 2)
pub const SPRITE_SIZE: f32 = 56.0;
pub const SPRITE_HP: i32 = 6;
/// The Fragmented Sprite (phase 1, phase 2, fury): frames between two
/// blinks, frames between two glitch pixels, chase speed while you carry a
/// shard and how far its shards scatter
pub const BLINK_EVERY: [i32; 3] = [200, 150, 110];
pub const SHOT_EVERY: [i32; 3] = [95, 75, 60];
pub const CHASE: [f32; 3] = [2.2, 2.7, 3.3];
pub const SCATTER: [f32; 3] = [150.0, 180.0, 240.0];
/// How far the shards orbit, and how long they stay scattered after a blink
pub const ORBIT_R: f32 = 72.0;
pub const SCATTER_TIME: i32 = 170;
/// How close a shard has to be to copy it, and the altar to paste one
pub const SHARD_REACH: f32 = 64.0;
pub const ALTAR_REACH: f32 = 3.0 * TS;
/// Size of a checker slime after it splits
pub const SLIME_SMALL: (f32, f32) = (18.0, 16.0);

/// A copy you pasted (it isn't saved)
pub fn is_pasted(t: u8) -> bool {
    matches!(t, tile::PASTE_BRICK | tile::PASTE_BOUNCE | tile::PASTE_HEAVY)
}

/// The kind of data a block holds (0 if it isn't a data block)
pub fn data_kind(t: u8) -> u8 {
    match t {
        tile::DATA_BRICK | tile::PASTE_BRICK => CLIP_BRICK,
        tile::BOUNCE_BYTE | tile::PASTE_BOUNCE => CLIP_BOUNCE,
        tile::HEAVY_BYTE | tile::PASTE_HEAVY => CLIP_HEAVY,
        _ => CLIP_EMPTY,
    }
}

/// The tile a pasted copy of `kind` becomes
pub fn paste_tile(kind: u8) -> u8 {
    match kind {
        CLIP_BOUNCE => tile::PASTE_BOUNCE,
        CLIP_HEAVY => tile::PASTE_HEAVY,
        _ => tile::PASTE_BRICK,
    }
}

/// Cells a copy can be pasted into (and a heavy byte falls through)
pub fn pastable(t: u8) -> bool {
    matches!(t, tile::AIR | tile::STATIC | tile::WATER)
}

fn copied_text(kind: u8) -> &'static str {
    match kind {
        CLIP_BOUNCE => "BOUNCE BYTE COPIED!",
        CLIP_HEAVY => "HEAVY BYTE COPIED!",
        _ => "DATA BRICK COPIED!",
    }
}

impl RealmWorld {
    fn tool_cells(&self) -> (i32, i32, i32, i32) {
        let p = &self.player;
        let cc = (self.pcx() / TS).floor() as i32;
        let fc = ((self.pcx() + p.facing.signum() * (p.w * 0.5 + 12.0)) / TS).floor() as i32;
        let foot_r = ((p.y + p.h + 2.0) / TS).floor() as i32;
        let body_r = ((p.y + p.h - 4.0) / TS).floor() as i32;
        (cc, fc, foot_r, body_r)
    }

    fn cell_overlaps_player(&self, c: i32, r: i32) -> bool {
        let p = &self.player;
        let (bx, by) = (c as f32 * TS, r as f32 * TS);
        p.x + p.w > bx + 1.0 && p.x < bx + TS - 1.0 && p.y + p.h > by + 1.0 && p.y < by + TS - 1.0
    }

    fn cell_overlaps_someone(&self, c: i32, r: i32) -> bool {
        let (bx, by) = (c as f32 * TS, r as f32 * TS);
        let hit = |x: f32, y: f32, w: f32, h: f32| x + w > bx + 2.0 && x < bx + TS - 2.0 && y + h > by + 2.0 && y < by + TS - 2.0;
        self.enemies.iter().any(|e| e.alive && hit(e.x, e.y, e.w, e.h))
            || self.npcs.iter().any(|n| hit(n.x - 12.0, n.y - 40.0, 24.0, 40.0))
            || self.guardian.as_ref().is_some_and(|g| !g.defeated && hit(g.x, g.y, g.w, g.h))
    }

    // ------------------------------------------------------------------
    // Y: copy
    // ------------------------------------------------------------------

    /// The data block Y would copy (column, row, kind)
    fn copy_target(&self) -> Option<(i32, i32, u8)> {
        let (cc, fc, foot_r, body_r) = self.tool_cells();
        [(fc, body_r), (fc, body_r - 1), (fc, foot_r), (cc, foot_r)]
            .into_iter()
            .map(|(c, r)| (c, r, data_kind(self.tile_at(c, r))))
            .find(|&(_, _, k)| k != CLIP_EMPTY)
    }

    /// The loose shard of the Fragmented Sprite closest to you, if in reach
    fn shard_in_reach(&self) -> Option<usize> {
        let (px, py) = (self.pcx(), self.pcy());
        let mut best: Option<(f32, usize)> = None;
        for (i, s) in self.shards.iter().enumerate() {
            if s.2 != 0 {
                continue;
            }
            let d = (s.0 - px).hypot(s.1 - py);
            if d <= SHARD_REACH && best.is_none_or(|b| d < b.0) {
                best = Some((d, i));
            }
        }
        best.map(|b| b.1)
    }

    /// Drops a shard you were carrying (it flies back to the sprite)
    fn drop_shard(&mut self) {
        for s in self.shards.iter_mut() {
            if s.2 == 1 {
                s.2 = 0;
            }
        }
    }

    /// Y: copies the data block in front of you (or a shard of the sprite)
    pub(super) fn copy_data_tool(&mut self, events: &mut Vec<RealmEvent>) {
        if self.byte_copy_cool > 0 {
            return;
        }
        self.byte_copy_cool = COPY_COOL;
        if let Some(i) = self.shard_in_reach() {
            self.drop_shard();
            self.shards[i].2 = 1;
            self.clipboard = CLIP_SHARD;
            let (x, y) = (self.shards[i].0, self.shards[i].1);
            self.fx(fxk::RING, x, y, fxc::MAGENTA, 12);
            self.fx(fxk::SPARKLE, x, y, fxc::CYAN, 10);
            self.text(x, y - 20.0, "SHARD COPIED! PASTE IT IN THE ALTAR (X)", fxc::MAGENTA);
            events.extend([RealmEvent::Sfx("shard_copy"), RealmEvent::Haptic("medium")]);
            return;
        }
        let Some((c, r, kind)) = self.copy_target() else {
            if self.hint_timer == 0 {
                self.show_hint("Nothing to copy here • stand next to a data block and press Y", 160);
            }
            events.push(RealmEvent::Sfx("bump"));
            return;
        };
        if self.clipboard == CLIP_SHARD {
            self.drop_shard();
        }
        self.clipboard = kind;
        self.blocks_copied += 1;
        let (x, y) = (c as f32 * TS + TS * 0.5, r as f32 * TS + TS * 0.5);
        self.fx(fxk::RING, x, y, fxc::CYAN, 10);
        self.fx(fxk::SPARKLE, x, y, fxc::WHITE, 6);
        self.text(x, y - 22.0, copied_text(kind), fxc::CYAN);
        events.extend([RealmEvent::Sfx("copy"), RealmEvent::Haptic("light")]);
    }

    // ------------------------------------------------------------------
    // X: paste
    // ------------------------------------------------------------------

    /// The empty cell X would paste into
    fn paste_target(&self) -> Option<(i32, i32)> {
        let (_, fc, foot_r, body_r) = self.tool_cells();
        let options = if self.player.on_ground {
            [(fc, foot_r), (fc, body_r), (fc, body_r - 1)]
        } else {
            [(fc, body_r), (fc, foot_r), (fc, body_r - 1)]
        };
        let rows = self.play_rows() as i32;
        options.into_iter().find(|&(c, r)| {
            c > 0
                && r > 0
                && c < self.cols as i32 - 1
                && r < rows - 1
                && pastable(self.tile_at(c, r))
                && !self.cell_overlaps_player(c, r)
                && !self.cell_overlaps_someone(c, r)
                && !self.home_protects(c, r)
        })
    }

    /// X: pastes a copy of the clipboard (or restores a shard at the altar)
    pub(super) fn paste_data_tool(&mut self, events: &mut Vec<RealmEvent>) {
        if self.byte_paste_cool > 0 {
            return;
        }
        self.byte_paste_cool = PASTE_COOL;
        match self.clipboard {
            CLIP_EMPTY => {
                if self.hint_timer == 0 {
                    self.show_hint("The clipboard is empty • copy a data block first (Y)", 160);
                }
                events.push(RealmEvent::Sfx("goal_locked"));
            }
            CLIP_SHARD => {
                if !self.restore_shard(events) {
                    let (x, y) = (self.pcx(), self.player.y);
                    self.text(x, y - 16.0, "PASTE THE SHARD IN THE CHECKSUM ALTAR!", fxc::MAGENTA);
                    events.push(RealmEvent::Sfx("goal_locked"));
                }
            }
            kind => match self.paste_target() {
                Some((c, r)) => {
                    self.paste_block(events, c, r, kind);
                }
                None => events.push(RealmEvent::Sfx("bump")),
            },
        }
    }

    /// Pastes a block of `kind` at (c, r); the oldest copy dissolves if
    /// there are too many. Returns true if it was pasted.
    pub fn paste_block(&mut self, events: &mut Vec<RealmEvent>, c: i32, r: i32, kind: u8) -> bool {
        let under = self.tile_at(c, r);
        if !pastable(under) {
            return false;
        }
        while self.pasted.len() >= MAX_PASTED {
            self.dissolve_oldest(events, true);
        }
        let t = paste_tile(kind);
        self.set_tile(c, r, t);
        if self.tile_at(c, r) != t {
            return false;
        }
        self.pasted.push((c, r, kind, under));
        self.blocks_pasted += 1;
        let (x, y) = (c as f32 * TS + TS * 0.5, r as f32 * TS + TS * 0.5);
        let col = match kind {
            CLIP_BOUNCE => fxc::CYAN,
            CLIP_HEAVY => fxc::PURPLE,
            _ => fxc::MAGENTA,
        };
        self.fx(fxk::BURST, x, y, col, 10);
        self.fx(fxk::SPARKLE, x, y, fxc::WHITE, 6);
        events.extend([RealmEvent::Sfx("paste"), RealmEvent::Haptic("light")]);
        if kind == CLIP_HEAVY && self.tile_at(c, r + 1) == tile::BYTE_PLATE {
            self.press_byte_plate(events, c, r + 1);
        }
        true
    }

    /// The oldest pasted copy dissolves (`loud`: with its effect and sound)
    pub fn dissolve_oldest(&mut self, events: &mut Vec<RealmEvent>, loud: bool) {
        if self.pasted.is_empty() {
            return;
        }
        let (c, r, _, under) = self.pasted.remove(0);
        if is_pasted(self.tile_at(c, r)) {
            self.set_tile(c, r, under);
        }
        if loud {
            let (x, y) = (c as f32 * TS + TS * 0.5, r as f32 * TS + TS * 0.5);
            self.fx(fxk::DUST, x, y, fxc::MAGENTA, 10);
            self.fx(fxk::SPARKLE, x, y, fxc::CYAN, 6);
            events.push(RealmEvent::Sfx("paste_dissolve"));
        }
    }

    /// Your pasted copies vanish and a shard you carried flies back (fast
    /// travel and respawn)
    pub(crate) fn cartridge_reset(&mut self) {
        if self.realm != RealmId::Cartridge {
            return;
        }
        let mut ev = Vec::new();
        while !self.pasted.is_empty() {
            self.dissolve_oldest(&mut ev, false);
        }
        if self.clipboard == CLIP_SHARD {
            self.clipboard = CLIP_EMPTY;
            self.drop_shard();
        }
    }

    // ------------------------------------------------------------------
    // Heavy bytes, byte plates and corrupted gates
    // ------------------------------------------------------------------

    /// A heavy byte lands on a byte plate: it sinks and opens its gates
    pub fn press_byte_plate(&mut self, events: &mut Vec<RealmEvent>, c: i32, r: i32) {
        if self.tile_at(c, r) != tile::BYTE_PLATE {
            return;
        }
        self.set_tile(c, r, tile::PLATE_DOWN);
        let (x, y) = (c as f32 * TS + TS * 0.5, r as f32 * TS);
        self.fx(fxk::RING, x, y, fxc::PURPLE, 14);
        events.extend([RealmEvent::Sfx("heavy_thud"), RealmEvent::Haptic("heavy")]);
        let gates: Vec<(i32, i32)> = self
            .byte_links
            .iter()
            .filter(|l| l[0] == c && l[1] == r)
            .map(|l| (l[2], l[3]))
            .collect();
        for (gc, gr) in gates {
            let opened = self.open_glitch_gate(gc, gr);
            if opened > 0 {
                let (x, y) = (gc as f32 * TS + TS * 0.5, gr as f32 * TS + TS * 2.0);
                self.fx(fxk::BURST, x, y, fxc::MAGENTA, 18);
                self.fx(fxk::SPARKLE, x, y, fxc::CYAN, 14);
                self.text(x, y - 30.0, "GATE UNCORRUPTED!", fxc::CYAN);
                self.shake = self.shake.max(5.0);
                events.push(RealmEvent::Sfx("glitch_gate"));
            }
        }
    }

    /// Opens the corrupted gate at (c, r) and every gate cell joined to it
    pub fn open_glitch_gate(&mut self, c: i32, r: i32) -> usize {
        let mut stack = vec![(c, r)];
        let mut opened = 0;
        while let Some((c, r)) = stack.pop() {
            if opened >= 64 || self.tile_at(c, r) != tile::GLITCH_GATE {
                continue;
            }
            self.set_tile(c, r, tile::AIR);
            opened += 1;
            stack.extend([(c + 1, r), (c - 1, r), (c, r + 1), (c, r - 1)]);
        }
        opened
    }

    /// Heavy bytes with nothing under them fall, crushing critters and
    /// pressing plates
    fn update_heavies(&mut self, events: &mut Vec<RealmEvent>) {
        if self.frame % HEAVY_FALL != 0 {
            return;
        }
        let rows = self.play_rows() as i32;
        for i in 0..self.pasted.len() {
            let (c, r, kind, under) = self.pasted[i];
            if kind != CLIP_HEAVY || self.tile_at(c, r) != tile::PASTE_HEAVY {
                continue;
            }
            let below = self.tile_at(c, r + 1);
            if below == tile::BYTE_PLATE {
                self.press_byte_plate(events, c, r + 1);
                continue;
            }
            if !pastable(below) || self.cell_overlaps_player(c, r + 1) || r + 1 >= rows - 1 {
                continue;
            }
            // Whatever is in the cell below gets crushed
            let (bx, by) = (c as f32 * TS, (r + 1) as f32 * TS);
            let victims: Vec<usize> = (0..self.enemies.len())
                .filter(|&k| {
                    let e = &self.enemies[k];
                    e.alive && e.x + e.w > bx + 2.0 && e.x < bx + TS - 2.0 && e.y + e.h > by + 2.0 && e.y < by + TS + 6.0
                })
                .collect();
            for k in victims {
                self.enemies[k].hurt_timer = 0;
                self.damage_enemy(events, k, 99, 0.0);
                if !self.enemies[k].alive {
                    self.heavy_crushes += 1;
                    let e = &self.enemies[k];
                    let (x, y) = (e.x + e.w * 0.5, e.y + e.h);
                    self.text(x, y - 30.0, "CRUSHED!", fxc::PURPLE);
                    events.push(RealmEvent::Sfx("heavy_thud"));
                }
            }
            self.set_tile(c, r, under);
            self.set_tile(c, r + 1, tile::PASTE_HEAVY);
            self.pasted[i] = (c, r + 1, kind, below);
            let now = self.tile_at(c, r + 2);
            if !pastable(now) {
                let (x, y) = (c as f32 * TS + TS * 0.5, (r + 2) as f32 * TS);
                self.fx(fxk::DUST, x, y, fxc::STONE, 8);
                self.shake = self.shake.max(3.0);
                events.push(RealmEvent::Sfx("heavy_thud"));
            }
        }
    }

    /// Standing on a byte plate yourself does nothing
    fn plate_hint(&mut self) {
        if !self.player.on_ground || self.hint_timer > 0 || self.frame % 20 != 0 {
            return;
        }
        let (_, _, foot_r, _) = self.tool_cells();
        let p = &self.player;
        let (c0, c1) = (((p.x + 2.0) / TS).floor() as i32, ((p.x + p.w - 2.0) / TS).floor() as i32);
        if (c0..=c1).any(|c| self.tile_at(c, foot_r) == tile::BYTE_PLATE) {
            let (x, y) = (self.pcx(), self.player.y);
            self.text(x, y - 16.0, "TOO LIGHT!", fxc::PURPLE);
            self.show_hint("Too light for a byte plate • paste a heavy byte on it (X)", 200);
        }
    }

    // ------------------------------------------------------------------
    // Critters
    // ------------------------------------------------------------------

    /// A scanline bat whose line is switched off is just a picture: it
    /// neither hurts nor can be stomped. Returns true if the touch is handled.
    pub(super) fn cartridge_contact(&mut self, idx: usize) -> bool {
        if self.realm != RealmId::Cartridge {
            return false;
        }
        let e = &self.enemies[idx];
        e.kind == EnemyKind::ScanlineBat && e.state == 0
    }

    /// Pixel mite: scuttles in jittery bursts, stops, hops and turns
    pub(super) fn mite_step(&mut self, idx: usize, dx: f32, dy: f32) {
        let roll = self.rand();
        let e = &mut self.enemies[idx];
        e.timer -= 1;
        if e.timer <= 0 && e.hurt_timer == 0 {
            e.timer = 6 + (roll % 22) as i32;
            let pick = (roll >> 8) % 5;
            let near = dx.abs() < 220.0 && dy.abs() < 90.0;
            if near && pick < 3 && dx.abs() > 4.0 {
                e.dir = dx.signum();
            } else if pick == 3 {
                e.dir = -e.dir;
            }
            e.state = ((roll >> 12) % 3) as u8;
            if e.on_ground && (roll >> 16) % 4 == 0 {
                e.vy = -4.5;
                e.on_ground = false;
            }
        }
        let speed = match e.state {
            0 => 0.0,
            1 => 1.2,
            _ => 2.8,
        };
        self.walker_step(idx, speed);
    }

    /// Lag ghost: drifts after you in stutters and now and then snaps back
    /// to where it was a second ago
    pub(super) fn lag_ghost_step(&mut self, idx: usize, dx: f32, dy: f32) {
        let (tick, x, y) = {
            let e = &self.enemies[idx];
            (e.tick, e.x, e.y)
        };
        let mark = match self.lag_marks.iter().position(|m| m.0 == idx) {
            Some(i) => i,
            None => {
                self.lag_marks.push((idx, x, y));
                self.lag_marks.len() - 1
            }
        };
        let near = dx.abs() < 320.0 && dy.abs() < 220.0;
        let snap = near && tick % 97 == 50;
        if snap {
            let (_, mx, my) = self.lag_marks[mark];
            let e = &mut self.enemies[idx];
            e.x = mx;
            e.y = my;
            e.state = 1;
            e.timer = 14;
            let (cx, cy) = (mx + e.w * 0.5, my + e.h * 0.5);
            self.fx(fxk::DUST, cx, cy, fxc::MAGENTA, 6);
            return;
        }
        if tick % 60 == 0 {
            self.lag_marks[mark] = (idx, x, y);
        }
        let e = &mut self.enemies[idx];
        e.on_ground = false;
        e.vy = 0.0;
        if e.timer > 0 {
            e.timer -= 1;
            if e.timer == 0 {
                e.state = 0;
            }
        }
        // It only moves every other few frames: a stutter
        if (tick / 8) % 2 == 0 || e.hurt_timer > 0 {
            return;
        }
        let (cx, cy) = (e.x + e.w * 0.5, e.y + e.h * 0.5);
        let (hx, hy) = (e.home_x + e.w * 0.5, e.home_y + e.h * 0.5);
        let leash = (cx - hx).abs() < 9.0 * TS && (cy - hy).abs() < 6.0 * TS;
        let (tx, ty) = if near && leash { (cx + dx, cy + dy) } else { (hx, hy) };
        let sp = if near { 2.2 } else { 1.2 };
        e.x += ((tx - cx) * 0.08).clamp(-sp, sp);
        e.y += ((ty - cy) * 0.08).clamp(-sp, sp);
        if (tx - cx).abs() > 2.0 {
            e.dir = (tx - cx).signum();
        }
    }

    /// Checker slime: oozes along and hops at you now and then. After it
    /// respawns it is whole again
    pub(super) fn slime_step(&mut self, idx: usize, dx: f32, dy: f32) {
        let (fw, fh, _) = EnemyKind::CheckerSlime.stats();
        let e = &mut self.enemies[idx];
        if e.state == 0 && (e.w - fw).abs() > 0.5 {
            let (cx, foot) = (e.x + e.w * 0.5, e.y + e.h);
            e.w = fw;
            e.h = fh;
            e.x = cx - fw * 0.5;
            e.y = foot - fh;
        }
        e.timer += 1;
        let near = dx.abs() < 200.0 && dy.abs() < 80.0;
        if e.on_ground && e.hurt_timer == 0 && e.timer >= if near { 70 } else { 130 } {
            e.timer = 0;
            if near && dx.abs() > 4.0 {
                e.dir = dx.signum();
            }
            e.vy = if e.state == 0 { -5.5 } else { -4.5 };
            e.on_ground = false;
        }
        let speed = if e.state == 0 { 0.7 } else { 1.4 };
        self.walker_step(idx, speed);
    }

    /// The first stomp on a whole checker slime splits it in two smaller
    /// blobs. Returns true if it split (the hit is handled).
    pub(super) fn split_slime(&mut self, events: &mut Vec<RealmEvent>, idx: usize, amount: i32, dir: f32) -> bool {
        let e = &self.enemies[idx];
        if e.state != 0 || amount >= 99 || e.hp - amount <= 0 {
            return false;
        }
        let (cx, foot) = (e.x + e.w * 0.5, e.y + e.h);
        let (sw, sh) = SLIME_SMALL;
        let e = &mut self.enemies[idx];
        e.hp -= amount;
        e.hurt_timer = 14;
        e.state = 1;
        e.w = sw;
        e.h = sh;
        e.x = cx - sw - 2.0;
        e.y = foot - sh;
        e.dir = -1.0;
        e.vx = -3.0 + dir * 0.0;
        e.vy = -4.0;
        e.on_ground = false;
        if let Some(&(_, t)) = self.slime_twins.iter().find(|&&(p, _)| p == idx) {
            if t < self.enemies.len() && !self.enemies[t].alive {
                let tw = &mut self.enemies[t];
                tw.alive = true;
                tw.hp = 1;
                tw.state = 1;
                tw.w = sw;
                tw.h = sh;
                tw.x = cx + 2.0;
                tw.y = foot - sh;
                tw.dir = 1.0;
                tw.vx = 3.0;
                tw.vy = -4.0;
                tw.hurt_timer = 14;
                tw.timer = 0;
                tw.on_ground = false;
                tw.respawn_timer = i32::MAX;
            }
        }
        self.fx(fxk::BURST, cx, foot - 12.0, fxc::MAGENTA, 12);
        self.text(cx, foot - 40.0, "SPLIT!", fxc::MAGENTA);
        events.extend([RealmEvent::Sfx("slime_split"), RealmEvent::Haptic("medium")]);
        true
    }

    /// Scanline bat: flies back and forth along its scanline, which keeps
    /// switching on and off
    pub(super) fn scanline_bat_step(&mut self, idx: usize) {
        let (x, y, w, h, dir, tick, home_x) = {
            let e = &self.enemies[idx];
            (e.x, e.y, e.w, e.h, e.dir, e.tick, e.home_x)
        };
        let ahead = ((x + if dir > 0.0 { w + 2.0 } else { -2.0 }) / TS).floor() as i32;
        let wall = self.solid_at(ahead, ((y + h * 0.5) / TS).floor() as i32);
        let e = &mut self.enemies[idx];
        e.on_ground = false;
        e.vy = 0.0;
        let phase = (tick as i64 + idx as i64 * 37).rem_euclid(210);
        e.state = if phase < 120 { 1 } else { 0 };
        if e.hurt_timer > 0 {
            return;
        }
        if wall || (dir > 0.0 && x > home_x + 6.0 * TS) || (dir < 0.0 && x < home_x - 6.0 * TS) {
            e.dir = -dir;
        } else {
            e.x += dir * if e.state == 1 { 1.8 } else { 1.0 };
        }
        e.y = e.home_y;
    }

    // ------------------------------------------------------------------
    // The Fragmented Sprite
    // ------------------------------------------------------------------

    /// Where the Checksum Altar's top is (centre x, top y)
    pub fn altar_pos() -> (f32, f32) {
        (ALTAR_C as f32 * TS + TS * 0.5, (ARENA_FLOOR - 1) as f32 * TS)
    }

    /// X next to the altar with a shard on the clipboard: it goes back into
    /// the sprite's checksum and hurts it. Returns true if it was restored.
    fn restore_shard(&mut self, events: &mut Vec<RealmEvent>) -> bool {
        let (ax, ay) = Self::altar_pos();
        if (self.pcx() - ax).abs() > ALTAR_REACH || (self.pcy() - ay).abs() > ALTAR_REACH {
            return false;
        }
        let Some(i) = self.shards.iter().position(|s| s.2 == 1) else {
            self.clipboard = CLIP_EMPTY;
            return false;
        };
        let fighting = self
            .guardian
            .as_ref()
            .is_some_and(|g| g.kind == GuardianKind::FragmentedSprite && g.active && !g.defeated);
        if !fighting {
            return false;
        }
        self.shards[i].2 = 2;
        self.clipboard = CLIP_EMPTY;
        self.shards_restored += 1;
        self.fx(fxk::RING, ax, ay, fxc::CYAN, 18);
        self.fx(fxk::SPARKLE, ax, ay - 8.0, fxc::MAGENTA, 16);
        self.text(ax, ay - 40.0, "PIECE RESTORED!", fxc::CYAN);
        events.push(RealmEvent::Sfx("shard_restore"));
        if let Some(g) = self.guardian.as_mut() {
            g.stun = 1;
            g.hurt_timer = 0;
        }
        let clean = self.sprite_clean;
        self.damage_guardian(events, 2, None);
        if let Some(g) = self.guardian.as_mut() {
            g.stun = 0;
        }
        if self.guardian.as_ref().is_some_and(|g| g.defeated) {
            if clean {
                self.sprite_flawless += 1;
                self.text(ax, ay - 64.0, "FLAWLESS CHECKSUM!", fxc::GOLD);
            }
            self.shards.clear();
        }
        true
    }

    /// Lays out the three shards around the sprite at the start of a fight
    fn deal_shards(&mut self, cx: f32, cy: f32) {
        self.shards = (0..3).map(|_| (cx, cy, 0u8, cx, cy)).collect();
        self.shard_scatter = 0;
    }

    fn update_sprite(&mut self, events: &mut Vec<RealmEvent>) {
        let Some(g0) = self.guardian.as_ref() else {
            return;
        };
        if g0.kind != GuardianKind::FragmentedSprite {
            return;
        }
        if !g0.active || g0.defeated {
            if !self.shards.is_empty() {
                self.shards.clear();
                if self.clipboard == CLIP_SHARD {
                    self.clipboard = CLIP_EMPTY;
                }
            }
            return;
        }
        let mut g = g0.clone();
        let lvl = if self.fury {
            2
        } else if g.phase == 2 {
            1
        } else {
            0
        };
        let (gx, gy) = (g.x + g.w * 0.5, g.y + g.h * 0.5);
        if self.shards.is_empty() {
            self.deal_shards(gx, gy);
            self.sprite_clean = true;
            self.sprite_hp_seen = self.player.hp;
            self.sprite_tx = gx;
            self.sprite_ty = gy;
        }
        if self.player.hp < self.sprite_hp_seen {
            self.sprite_clean = false;
        }
        self.sprite_hp_seen = self.player.hp;
        if self.clipboard != CLIP_SHARD {
            self.drop_shard();
        }
        if self.shards.iter().all(|s| s.2 == 2) {
            // A fresh set of shards splits off it
            for s in self.shards.iter_mut() {
                *s = (gx, gy, 0, gx, gy);
            }
        }
        let (px, py) = (self.pcx(), self.pcy());
        let (lo, hi) = ((ARENA_L + 1) as f32 * TS, ARENA_R as f32 * TS - g.w);
        let floor_y = ARENA_FLOOR as f32 * TS;
        let mut shots: Vec<(f32, f32, f32, f32)> = Vec::new();
        let mut blinked: Option<(f32, f32)> = None;
        if g.state_timer > 0 && g.state_timer % BLINK_EVERY[lvl] == 0 {
            // Blink: somewhere else in the vault, away from you and the altar
            let roll = self.rand();
            let mut nx = lo + (roll % 1000) as f32 / 1000.0 * (hi - lo);
            if (nx + g.w * 0.5 - px).abs() < 5.0 * TS {
                nx = if px > (lo + hi) * 0.5 { lo + (roll % 97) as f32 } else { hi - (roll % 97) as f32 };
            }
            let nx = nx.clamp((ALTAR_C + 4) as f32 * TS, hi);
            let lift = 3.0 + ((roll >> 10) % 3) as f32 * 0.5;
            blinked = Some((g.x + g.w * 0.5, g.y + g.h * 0.5));
            g.x = nx;
            g.y = floor_y - lift * TS - g.h;
            self.sprite_ty = g.y;
            self.shard_scatter = SCATTER_TIME;
            let (cx, cy) = (g.x + g.w * 0.5, g.y + g.h * 0.5);
            for (i, s) in self.shards.iter_mut().enumerate() {
                let a = i as f32 * 2.094 + ((roll >> 4) % 628) as f32 * 0.01;
                let d = SCATTER[lvl] * (0.7 + 0.15 * i as f32);
                s.3 = (cx + a.cos() * d).clamp(lo + 8.0, hi + g.w - 8.0);
                s.4 = (cy + a.sin() * d * 0.6).clamp(ARENA_TOP as f32 * TS + 24.0, floor_y - 36.0);
            }
        } else {
            // Drifts after you (fast while you carry one of its shards)
            let carrying = self.clipboard == CLIP_SHARD;
            let sp = if carrying { CHASE[lvl] } else { 0.6 };
            let (tx, ty) = if carrying {
                (px - g.w * 0.5, (py - g.h * 0.5).min(floor_y - 2.2 * TS - g.h))
            } else {
                (px - g.w * 0.5, self.sprite_ty)
            };
            g.x = (g.x + ((tx - g.x) * 0.05).clamp(-sp, sp)).clamp(lo, hi);
            g.y = (g.y + ((ty - g.y) * 0.05).clamp(-sp, sp)).clamp(ARENA_TOP as f32 * TS + 8.0, floor_y - TS - g.h);
            g.y += (self.frame as f32 * 0.09).sin() * 0.4;
            let close = (px - gx).abs() < 600.0 && (py - gy).abs() < 500.0;
            if close && g.state_timer > 30 && g.state_timer % SHOT_EVERY[lvl] == 0 {
                let d = (px - gx).hypot(py - gy).max(1.0);
                let (ux, uy) = ((px - gx) / d, (py - gy) / d);
                let spread: &[f32] = if lvl == 2 { &[-0.3, 0.0, 0.3] } else { &[0.0] };
                for a in spread {
                    let (s, c) = a.sin_cos();
                    shots.push((gx, gy, (ux * c - uy * s) * 3.6, (ux * s + uy * c) * 3.6));
                }
            }
        }
        g.vx = if px > g.x + g.w * 0.5 { 1.0 } else { -1.0 };
        let (cx, cy) = (g.x + g.w * 0.5, g.y + g.h * 0.5);
        self.guardian = Some(g);
        // The shards orbit it, scatter after a blink, ride along with you or
        // sit in the altar
        let (ax, ay) = Self::altar_pos();
        let scattered = self.shard_scatter > 0;
        if self.shard_scatter > 0 {
            self.shard_scatter -= 1;
        }
        let t = self.frame as f32 * 0.035;
        let player_head = (px, self.player.y - 14.0);
        for (i, s) in self.shards.iter_mut().enumerate() {
            let (tx, ty) = match s.2 {
                1 => player_head,
                2 => (ax + (i as f32 - 1.0) * 10.0, ay - 8.0),
                _ if scattered => (s.3, s.4),
                _ => {
                    let a = t + i as f32 * 2.094;
                    (cx + a.cos() * ORBIT_R, cy + a.sin() * ORBIT_R)
                }
            };
            let k = if s.2 == 1 { 0.5 } else { 0.12 };
            s.0 += ((tx - s.0) * k).clamp(-7.0, 7.0);
            s.1 += ((ty - s.1) * k).clamp(-7.0, 7.0);
        }
        if let Some((ox, oy)) = blinked {
            self.fx(fxk::DUST, ox, oy, fxc::MAGENTA, 12);
            self.fx(fxk::SPARKLE, cx, cy, fxc::CYAN, 12);
            events.push(RealmEvent::Sfx("sprite_blink"));
        }
        if !shots.is_empty() {
            for (x, y, vx, vy) in shots {
                self.spawn_enemy_shot(ProjectileKind::GlitchPixel, x, y, vx, vy, paint::NONE);
            }
            events.push(RealmEvent::Sfx("glitch_shot"));
        }
    }

    // ------------------------------------------------------------------

    pub(super) fn update_cartridge(&mut self, events: &mut Vec<RealmEvent>) {
        if self.realm != RealmId::Cartridge {
            return;
        }
        if self.byte_copy_cool > 0 {
            self.byte_copy_cool -= 1;
        }
        if self.byte_paste_cool > 0 {
            self.byte_paste_cool -= 1;
        }
        self.update_heavies(events);
        self.plate_hint();
        // A twin slime that was beaten never comes back on its own, and a
        // slime that respawned is whole again
        let (fw, fh, _) = EnemyKind::CheckerSlime.stats();
        for i in 0..self.slime_twins.len() {
            let (p, t) = self.slime_twins[i];
            if t < self.enemies.len() && !self.enemies[t].alive {
                self.enemies[t].respawn_timer = i32::MAX;
            }
            if p < self.enemies.len() {
                let e = &mut self.enemies[p];
                if e.alive && e.state == 0 && (e.w - fw).abs() > 0.5 {
                    let (cx, foot) = (e.x + e.w * 0.5, e.y + e.h);
                    e.w = fw;
                    e.h = fh;
                    e.x = cx - fw * 0.5;
                    e.y = foot - fh;
                }
            }
        }
        // The hidden debug menu
        if !self.debug_menu_found {
            let (c0, r0, w, h) = DEBUG_MENU;
            let (pc, pr) = ((self.pcx() / TS).floor() as i32, (self.pcy() / TS).floor() as i32);
            if (c0..c0 + w).contains(&pc) && (r0..r0 + h).contains(&pr) {
                self.debug_menu_found = true;
                let (x, y) = (self.pcx(), self.player.y);
                self.text(x, y - 24.0, "DEBUG MENU FOUND!", fxc::GOLD);
                self.fx(fxk::SPARKLE, x, y, fxc::CYAN, 20);
                events.extend([RealmEvent::Sfx("secret"), RealmEvent::Haptic("success")]);
            }
        }
        // Glitch pixels crackle as they fly
        if self.frame % 5 == 0 {
            let px: Vec<(f32, f32)> = self
                .projectiles
                .iter()
                .filter(|p| p.kind == ProjectileKind::GlitchPixel)
                .map(|p| (p.x, p.y))
                .take(6)
                .collect();
            for (x, y) in px {
                self.fx(fxk::SPARKLE, x, y, fxc::MAGENTA, 1);
            }
        }
        self.update_sprite(events);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gen::build_realm_world;

    pub const CART_LEVEL: usize = 26;

    fn idle(w: &mut RealmWorld, n: usize) {
        for _ in 0..n {
            w.player.invuln = 600;
            w.step(RealmInput::default(), 760.0, 360.0);
        }
    }

    fn press(w: &mut RealmWorld, input: RealmInput) {
        w.player.invuln = 600;
        w.step(input, 760.0, 360.0);
        w.step(RealmInput::default(), 760.0, 360.0);
    }

    /// Puts the player with its centre on column `c`, its feet on row
    /// `foot`, facing right
    fn put(w: &mut RealmWorld, c: f32, foot: i32) {
        w.player.x = c * TS - w.player.w * 0.5;
        w.player.y = foot as f32 * TS - w.player.h;
        w.player.vx = 0.0;
        w.player.vy = 0.0;
        w.player.on_ground = true;
        w.player.facing = 1.0;
        w.player.invuln = 600;
        w.camera_x = w.player.x - 380.0;
        w.camera_y = w.player.y - 180.0;
        idle(w, 3);
    }

    fn cart() -> RealmWorld {
        let mut w = build_realm_world(CART_LEVEL);
        idle(&mut w, 5);
        w
    }

    fn no_enemies(w: &mut RealmWorld) {
        for e in w.enemies.iter_mut() {
            e.alive = false;
            e.respawn_timer = 1_000_000;
        }
    }

    fn x_btn() -> RealmInput {
        RealmInput { fire: true, ..Default::default() }
    }

    fn y_btn() -> RealmInput {
        RealmInput { spin: true, ..Default::default() }
    }

    fn copy(w: &mut RealmWorld) {
        w.byte_copy_cool = 0;
        press(w, y_btn());
    }

    fn paste(w: &mut RealmWorld) {
        w.byte_paste_cool = 0;
        press(w, x_btn());
    }

    fn walk(w: &mut RealmWorld, right: bool, jump: bool, n: usize) {
        let i = RealmInput { right, left: !right, jump, ..Default::default() };
        for _ in 0..n {
            w.player.invuln = 600;
            w.step(i, 760.0, 360.0);
        }
    }

    fn foot(w: &RealmWorld) -> f32 {
        (w.player.y + w.player.h) / TS
    }

    fn count(w: &RealmWorld, t: u8) -> usize {
        w.tiles.iter().filter(|&&v| v == t).count()
    }

    fn first(w: &RealmWorld, k: EnemyKind) -> usize {
        w.enemies.iter().position(|e| e.kind == k && !e.arena && e.alive).expect("critter")
    }

    /// Hops onto the block in column `bc` (right in front), lets it spring
    /// you and holds right; true if you end up standing on row `r`
    fn hop_up_to(w: &mut RealmWorld, bc: i32, r: i32) -> bool {
        let mut sprung = false;
        for i in 0..260 {
            w.player.invuln = 600;
            let over = w.pcx() >= bc as f32 * TS + TS * 0.5 - 3.0;
            let input = RealmInput { right: sprung || !over, jump: i < 12, ..Default::default() };
            w.step(input, 760.0, 360.0);
            sprung |= w.player.vy < -13.0;
            if sprung && w.player.on_ground && w.player.vy == 0.0 {
                break;
            }
        }
        (foot(w) - r as f32).abs() < 0.05
    }

    #[test]
    fn the_map_has_its_pieces() {
        let w = build_realm_world(CART_LEVEL);
        assert_eq!(w.realm, RealmId::Cartridge);
        assert_eq!(w.clipboard, CLIP_EMPTY);
        assert!(w.pasted.is_empty());
        assert!(count(&w, tile::GLITCH_GROUND) > 250, "glitched ground");
        assert!(count(&w, tile::STATIC) >= 120, "static pits");
        assert!(count(&w, tile::MISSING) > 200, "missing textures");
        // The sample shelf in the Debug Room, and the sources on the way
        assert_eq!(w.tile_at(29, 73), tile::DATA_BRICK);
        assert_eq!(w.tile_at(31, 73), tile::BOUNCE_BYTE);
        assert_eq!(w.tile_at(33, 73), tile::HEAVY_BYTE);
        assert_eq!(w.tile_at(58, 73), tile::DATA_BRICK);
        assert_eq!(w.tile_at(236, 55), tile::HEAVY_BYTE);
        // Two byte plates, each one linked to a whole gate
        assert_eq!(w.byte_links.len(), 2);
        for l in &w.byte_links {
            assert_eq!(w.tile_at(l[0], l[1]), tile::BYTE_PLATE);
            for r in CAVE_TOP..G {
                assert_eq!(w.tile_at(l[2], r), tile::GLITCH_GATE, "gate at {},{r}", l[2]);
            }
        }
        assert_eq!(w.tile_at(ALTAR_C, ARENA_FLOOR - 1), tile::ALTAR);
        for k in [EnemyKind::PixelMite, EnemyKind::LagGhost, EnemyKind::CheckerSlime, EnemyKind::ScanlineBat] {
            assert!(w.enemies.iter().filter(|e| e.kind == k && !e.arena && e.alive).count() >= 4, "{:?}", k);
        }
        // Each slime has a twin, asleep until it splits
        assert!(w.slime_twins.len() >= 4);
        for &(p, t) in &w.slime_twins {
            assert_eq!(w.enemies[p].kind, EnemyKind::CheckerSlime);
            assert_eq!(w.enemies[t].kind, EnemyKind::CheckerSlime);
            assert!(w.enemies[p].alive && !w.enemies[t].alive);
        }
        let g = w.guardian.as_ref().unwrap();
        assert_eq!(g.kind, GuardianKind::FragmentedSprite);
        assert_eq!((g.w, g.hp), (SPRITE_SIZE, SPRITE_HP));
        let gc = (g.x + g.w * 0.5) / TS;
        assert!(gc > ARENA_L as f32 && gc < ARENA_R as f32);
        // The vault is open floor under a ceiling
        for c in ARENA_L..=ARENA_R {
            assert!(w.solid_at(c, ARENA_FLOOR));
            assert!(w.solid_at(c, ARENA_TOP - 1));
        }
        // Static isn't solid ground: it's a hazard sea
        assert!(!is_solid(tile::STATIC) && is_hazard_sea(tile::STATIC));
    }

    #[test]
    fn copy_keeps_the_block_and_paste_puts_a_copy_in_front() {
        let mut w = cart();
        no_enemies(&mut w);
        // Nothing on the clipboard: X does nothing
        put(&mut w, 45.5, G);
        paste(&mut w);
        assert!(w.pasted.is_empty());
        // Copy the bounce byte of the shelf: it stays there
        put(&mut w, 30.5, G);
        assert_eq!(w.tile_at(31, 73), tile::BOUNCE_BYTE);
        copy(&mut w);
        assert_eq!(w.clipboard, CLIP_BOUNCE);
        assert_eq!(w.tile_at(31, 73), tile::BOUNCE_BYTE, "the block stays put");
        assert_eq!(w.blocks_copied, 1);
        // Too soon to copy again
        put(&mut w, 28.5, G);
        w.byte_copy_cool = 5;
        press(&mut w, y_btn());
        assert_eq!(w.clipboard, CLIP_BOUNCE);
        copy(&mut w);
        assert_eq!(w.clipboard, CLIP_BRICK);
        // Paste on flat ground: a block in front of you, at your feet
        put(&mut w, 45.5, G);
        paste(&mut w);
        assert_eq!(w.tile_at(46, 73), tile::PASTE_BRICK);
        assert_eq!(w.pasted, vec![(46, 73, CLIP_BRICK, tile::AIR)]);
        assert_eq!(w.blocks_pasted, 1);
        // In the air: in front of your body
        put(&mut w, 39.5, G);
        w.player.y -= 2.0 * TS;
        w.player.on_ground = false;
        w.player.vy = -1.0;
        paste(&mut w);
        let &(c, r, k, _) = w.pasted.last().unwrap();
        assert_eq!((c, k), (40, CLIP_BRICK));
        assert!(r <= 72, "up in the air: row {r}");
        // Copying a pasted copy works too
        put(&mut w, 45.5, G);
        w.clipboard = CLIP_HEAVY;
        copy(&mut w);
        assert_eq!(w.clipboard, CLIP_BRICK);
    }

    #[test]
    fn only_three_copies_exist_at_once() {
        let mut w = cart();
        no_enemies(&mut w);
        w.clipboard = CLIP_BRICK;
        for (i, c) in [40.5f32, 43.5, 46.5, 49.5].iter().enumerate() {
            put(&mut w, *c, G);
            paste(&mut w);
            assert_eq!(w.pasted.len(), (i + 1).min(MAX_PASTED));
        }
        assert_eq!(w.tile_at(41, 73), tile::AIR, "the oldest copy dissolved");
        for c in [44, 47, 50] {
            assert_eq!(w.tile_at(c, 73), tile::PASTE_BRICK);
        }
        assert_eq!(w.blocks_pasted, 4);
    }

    #[test]
    fn bricks_bridge_a_static_pit_but_crates_dont() {
        let mut w = cart();
        no_enemies(&mut w);
        // Walking into the static scrambles you back to solid ground
        put(&mut w, 60.5, G);
        let hp = w.player.hp;
        let mut hurt = false;
        for _ in 0..60 {
            walk(&mut w, true, false, 1);
            hurt |= w.player.hp < hp;
        }
        idle(&mut w, 90);
        assert!(hurt, "the static hurts");
        assert!(w.pcx() / TS < 62.6 && (foot(&w) - G as f32).abs() < 0.05, "back on solid ground: {}", w.pcx() / TS);
        assert!(w.solid_at(((w.player.x + 2.0) / TS) as i32, G));
        // A crate can't go over static
        put(&mut w, 61.5, G);
        let blocks = w.player.blocks;
        let mut ev = Vec::new();
        w.try_build(&mut ev, RealmInput::default());
        assert_eq!(w.player.blocks, blocks);
        assert_eq!(w.tile_at(62, G), tile::STATIC);
        // A rolling bridge of pasted bricks gets you across
        w.clipboard = CLIP_BRICK;
        put(&mut w, 61.5, G);
        for _ in 0..20 {
            if w.pcx() / TS >= 71.6 {
                break;
            }
            paste(&mut w);
            let &(c, r, _, under) = w.pasted.last().unwrap();
            assert_eq!((r, under), (G, tile::STATIC));
            for _ in 0..40 {
                walk(&mut w, true, false, 1);
                if w.pcx() / TS >= c as f32 + 0.6 {
                    break;
                }
            }
            idle(&mut w, 4);
        }
        assert!(w.pasted.len() <= MAX_PASTED);
        walk(&mut w, true, false, 30);
        assert!(w.pcx() / TS > 72.0, "across the pit: {}", w.pcx() / TS);
        assert_eq!(w.tile_at(62, G), tile::STATIC, "the first bricks dissolved back into static");
        assert!(w.blocks_pasted >= 10);
    }

    #[test]
    fn bounce_bytes_climb_the_overflow_stairs() {
        let mut w = cart();
        no_enemies(&mut w);
        // The ledges are too high to jump
        put(&mut w, 210.5, 68);
        walk(&mut w, true, true, 60);
        idle(&mut w, 30);
        assert!((foot(&w) - 68.0).abs() < 0.05, "a jump doesn't reach the next ledge");
        // A pasted bounce byte springs you up each one
        w.clipboard = CLIP_BOUNCE;
        put(&mut w, 210.5, 68);
        paste(&mut w);
        assert_eq!(w.tile_at(211, 67), tile::PASTE_BOUNCE);
        assert!(hop_up_to(&mut w, 211, 62), "up on the second ledge, foot {}", foot(&w));
        put(&mut w, 220.5, 62);
        paste(&mut w);
        assert_eq!(w.tile_at(221, 61), tile::PASTE_BOUNCE);
        assert!(hop_up_to(&mut w, 221, 56), "up on the plateau, foot {}", foot(&w));
        assert!(w.byte_bounces >= 2);
        // The shelf's own bounce byte springs you too
        put(&mut w, 29.5, G - 1);
        w.player.x = 31.5 * TS - w.player.w * 0.5;
        w.player.y = 70.0 * TS;
        w.player.on_ground = false;
        let mut top = f32::MAX;
        for _ in 0..80 {
            w.player.invuln = 600;
            w.step(RealmInput::default(), 760.0, 360.0);
            top = top.min(foot(&w));
        }
        assert!(top < 66.0, "sprang high: {top}");
    }

    #[test]
    fn a_bounce_byte_finds_the_hidden_debug_menu() {
        let mut w = cart();
        no_enemies(&mut w);
        assert!(!w.debug_menu_found);
        let found = w.secrets.iter().filter(|s| s.found).count();
        w.clipboard = CLIP_BOUNCE;
        put(&mut w, 41.5, G);
        paste(&mut w);
        assert_eq!(w.tile_at(42, 73), tile::PASTE_BOUNCE);
        let (_, mr, _, mh) = DEBUG_MENU;
        assert!(hop_up_to(&mut w, 42, mr + mh), "in the debug menu, foot {}", foot(&w));
        idle(&mut w, 2);
        assert!(w.debug_menu_found);
        assert!(w.secrets.iter().filter(|s| s.found).count() > found);
    }

    #[test]
    fn heavy_bytes_press_plates_and_open_the_gates() {
        let mut w = cart();
        no_enemies(&mut w);
        // You are too light for a plate
        put(&mut w, 264.5, G);
        idle(&mut w, 60);
        assert_eq!(w.tile_at(264, G), tile::BYTE_PLATE);
        assert_eq!(w.tile_at(268, 70), tile::GLITCH_GATE);
        // Copy the heavy byte at the top of the stairs...
        put(&mut w, 235.5, PLATEAU_TOP);
        copy(&mut w);
        assert_eq!(w.clipboard, CLIP_HEAVY);
        // ... and paste it on the plate, far away
        put(&mut w, 263.5, G);
        paste(&mut w);
        assert_eq!(w.tile_at(264, G - 1), tile::PASTE_HEAVY);
        assert_eq!(w.tile_at(264, G), tile::PLATE_DOWN);
        for r in CAVE_TOP..G {
            assert_eq!(w.tile_at(268, r), tile::AIR, "the gate opened at row {r}");
        }
        // Hop over the heavy byte and walk through
        for i in 0..160 {
            walk(&mut w, true, i % 30 < 12, 1);
        }
        assert!(w.pcx() / TS > 270.0, "through the gate: {}", w.pcx() / TS);
        // The second gate, into the vault
        put(&mut w, 296.5, G);
        paste(&mut w);
        assert_eq!(w.tile_at(297, G), tile::PLATE_DOWN);
        assert_eq!(w.tile_at(301, 70), tile::AIR);
        // The gates stay open in a save; the pasted copies aren't saved
        let save = w.to_save_string();
        let mut w2 = build_realm_world(CART_LEVEL);
        assert!(w2.apply_save(&save));
        assert_eq!(w2.tile_at(264, G), tile::PLATE_DOWN);
        assert_eq!(w2.tile_at(268, 70), tile::AIR);
        assert_eq!(w2.tile_at(264, G - 1), tile::AIR, "pasted copies aren't saved");
        assert_eq!(w2.clipboard, CLIP_HEAVY, "the clipboard is");
        assert!(w2.pasted.is_empty());
    }

    /// The plateau's top row (the heavy byte sits on it)
    const PLATEAU_TOP: i32 = 56;

    #[test]
    fn a_falling_heavy_byte_crushes_a_critter() {
        let mut w = cart();
        let m = first(&w, EnemyKind::PixelMite);
        for (i, e) in w.enemies.iter_mut().enumerate() {
            if i != m {
                e.alive = false;
                e.respawn_timer = 1_000_000;
            }
        }
        // Park the mite on open ground in the Static Plains
        put(&mut w, 80.5, G);
        {
            let e = &mut w.enemies[m];
            e.x = 76.5 * TS - e.w * 0.5;
            e.y = G as f32 * TS - e.h;
            e.state = 0;
            e.timer = 100_000;
            e.vy = 0.0;
        }
        idle(&mut w, 4);
        let mut ev = Vec::new();
        assert!(w.paste_block(&mut ev, 76, 69, CLIP_HEAVY));
        idle(&mut w, 30);
        assert!(!w.enemies[m].alive, "crushed");
        assert_eq!(w.heavy_crushes, 1);
        assert_eq!(w.tile_at(76, G - 1), tile::PASTE_HEAVY, "it landed on the ground");
        assert_eq!(w.tile_at(76, 69), tile::AIR);
        assert_eq!(w.pasted.last().map(|p| (p.0, p.1)), Some((76, G - 1)));
        // Bricks and bounce bytes stay where they're pasted
        assert!(w.paste_block(&mut ev, 80, 66, CLIP_BRICK));
        idle(&mut w, 30);
        assert_eq!(w.tile_at(80, 66), tile::PASTE_BRICK);
    }

    #[test]
    fn copies_vanish_on_travel_and_old_saves_load() {
        let mut w = cart();
        no_enemies(&mut w);
        w.clipboard = CLIP_BRICK;
        put(&mut w, 61.5, G);
        paste(&mut w);
        assert_eq!(w.tile_at(62, G), tile::PASTE_BRICK);
        w.blocks_copied = 4;
        w.heavy_crushes = 2;
        w.debug_menu_found = true;
        let save = w.to_save_string();
        // Fast travel: the copies are gone, the static is back
        assert!(w.teleport_to_shrine(0));
        assert!(w.pasted.is_empty());
        assert_eq!(w.tile_at(62, G), tile::STATIC);
        assert_eq!(w.clipboard, CLIP_BRICK, "the clipboard stays");
        let mut w2 = build_realm_world(CART_LEVEL);
        assert!(w2.apply_save(&save));
        assert_eq!(w2.tile_at(62, G), tile::STATIC, "a pasted copy isn't saved");
        assert_eq!((w2.blocks_copied, w2.blocks_pasted, w2.heavy_crushes), (4, 1, 2));
        assert!(w2.debug_menu_found);
        assert_eq!(w2.clipboard, CLIP_BRICK);
        // A shard on the clipboard isn't saved
        w.clipboard = CLIP_SHARD;
        let save = w.to_save_string();
        let mut w3 = build_realm_world(CART_LEVEL);
        assert!(w3.apply_save(&save));
        assert_eq!(w3.clipboard, CLIP_EMPTY);
        // An old save (without the new keys) loads with everything at zero
        let old: String = save
            .split('\n')
            .filter(|l| !l.starts_with("cartucho=") && !l.starts_with("portapapeles="))
            .collect::<Vec<_>>()
            .join("\n");
        let mut w4 = build_realm_world(CART_LEVEL);
        assert!(w4.apply_save(&old));
        assert_eq!((w4.blocks_copied, w4.blocks_pasted, w4.heavy_crushes, w4.shards_restored), (0, 0, 0, 0));
        assert!(!w4.debug_menu_found);
        assert_eq!(w4.clipboard, CLIP_EMPTY);
        // The debug command puts a block on the clipboard
        let h = crate::pe_create(CART_LEVEL as u32);
        assert_eq!(crate::pe_debug(h, 22, 3), 1);
        assert_eq!(crate::pe_debug(h, 22, 9), 0);
        crate::pe_destroy(h);
    }

    #[test]
    fn critters_of_the_cartridge() {
        // Pixel mite: scuttles in bursts and turns around
        let mut w = cart();
        let m = first(&w, EnemyKind::PixelMite);
        put(&mut w, 84.5, G);
        let (mut turns, mut stops, mut last_dir) = (0, 0, w.enemies[m].dir);
        for _ in 0..400 {
            idle(&mut w, 1);
            let e = &w.enemies[m];
            if e.dir != last_dir {
                turns += 1;
                last_dir = e.dir;
            }
            if e.state == 0 {
                stops += 1;
            }
        }
        assert!(turns >= 2 && stops > 0, "jittery: {turns} turns, {stops} stops");
        // Lag ghost: now and then it snaps back to where it was
        let mut w = cart();
        let g = first(&w, EnemyKind::LagGhost);
        let mut snapped = false;
        for _ in 0..300 {
            let e = w.enemies[g].clone();
            w.player.x = e.x + 140.0;
            w.player.y = e.y;
            w.player.vy = 0.0;
            idle(&mut w, 1);
            let n = &w.enemies[g];
            snapped |= n.state == 1 && (n.x - e.x).hypot(n.y - e.y) > 6.0;
        }
        assert!(snapped, "the lag ghost rubber-banded");
        // Checker slime: the first stomp splits it in two
        let mut w = cart();
        let &(p, t) = w.slime_twins.first().unwrap();
        let stomp = |w: &mut RealmWorld, i: usize| {
            let e = w.enemies[i].clone();
            w.player.x = e.x + e.w * 0.5 - w.player.w * 0.5;
            w.player.y = e.y - w.player.h - 6.0;
            w.player.vy = 6.0;
            w.player.on_ground = false;
            for _ in 0..6 {
                w.player.invuln = 600;
                w.step(RealmInput::default(), 760.0, 360.0);
                if w.enemies[i].hurt_timer > 0 || !w.enemies[i].alive {
                    break;
                }
            }
        };
        idle(&mut w, 20);
        stomp(&mut w, p);
        assert!(w.enemies[p].alive && w.enemies[p].state == 1, "split, not beaten");
        assert!(w.enemies[t].alive, "its twin popped out");
        assert_eq!((w.enemies[p].w, w.enemies[t].w), (SLIME_SMALL.0, SLIME_SMALL.0));
        idle(&mut w, 30);
        stomp(&mut w, t);
        assert!(!w.enemies[t].alive);
        idle(&mut w, 30);
        stomp(&mut w, p);
        assert!(!w.enemies[p].alive, "the small blob is beaten with one stomp");
        // The twin never comes back on its own; the slime comes back whole
        w.player.x = 10.0 * TS;
        w.player.y = (G as f32) * TS - w.player.h;
        idle(&mut w, 1900);
        assert!(!w.enemies[t].alive);
        assert!(w.enemies[p].alive);
        idle(&mut w, 2);
        assert_eq!(w.enemies[p].w, EnemyKind::CheckerSlime.stats().0);
        // Scanline bat: harmless while its line is off, it hurts while on
        let mut w = cart();
        let b = first(&w, EnemyKind::ScanlineBat);
        let touch = |w: &mut RealmWorld| -> bool {
            let e = w.enemies[b].clone();
            let hp = w.player.hp;
            w.player.invuln = 0;
            w.player.x = e.x + e.w * 0.5 - w.player.w * 0.5;
            w.player.y = e.y + e.h * 0.5 - w.player.h * 0.5;
            w.player.vy = -0.5;
            w.step(RealmInput::default(), 760.0, 360.0);
            w.player.hp < hp
        };
        for _ in 0..300 {
            idle(&mut w, 1);
            if w.enemies[b].state == 0 {
                break;
            }
        }
        assert_eq!(w.enemies[b].state, 0);
        assert!(!touch(&mut w), "its line is off");
        for _ in 0..300 {
            idle(&mut w, 1);
            if w.enemies[b].state == 1 {
                break;
            }
        }
        w.player.hp = w.player.max_hp;
        assert!(touch(&mut w), "its line is on");
    }

    fn wake(w: &mut RealmWorld) {
        no_enemies(w);
        if let Some(g) = w.guardian.as_mut() {
            g.active = true;
            g.state = 0;
            g.state_timer = 0;
            g.x = g.home_x;
            g.y = g.home_y;
        }
        idle(w, 2);
        assert!(w.guardian.as_ref().unwrap().active);
        assert_eq!(w.shards.len(), 3);
    }

    /// Copies the first loose shard (standing right under it)
    fn grab_shard(w: &mut RealmWorld) -> bool {
        for _ in 0..400 {
            let Some(i) = w.shards.iter().position(|s| s.2 == 0) else {
                idle(w, 1);
                continue;
            };
            let (sx, sy) = (w.shards[i].0, w.shards[i].1);
            w.player.x = sx - w.player.w * 0.5;
            w.player.y = sy - w.player.h * 0.5;
            w.player.vy = 0.0;
            w.player.on_ground = false;
            copy(w);
            if w.clipboard == CLIP_SHARD {
                return true;
            }
        }
        false
    }

    fn restore(w: &mut RealmWorld) {
        assert!(grab_shard(w), "copied a shard");
        put(w, ALTAR_C as f32 - 1.0, ARENA_FLOOR);
        paste(w);
    }

    #[test]
    fn the_fragmented_sprite_cant_be_stomped() {
        let mut w = cart();
        wake(&mut w);
        let hp = w.guardian.as_ref().unwrap().hp;
        let mut ev = Vec::new();
        w.damage_guardian(&mut ev, 2, None);
        assert_eq!(w.guardian.as_ref().unwrap().hp, hp);
        let g = w.guardian.as_ref().unwrap().clone();
        w.player.x = g.x + g.w * 0.5 - w.player.w * 0.5;
        w.player.y = g.y - w.player.h - 8.0;
        w.player.vy = 6.0;
        w.player.on_ground = false;
        idle(&mut w, 4);
        assert_eq!(w.guardian.as_ref().unwrap().hp, hp, "a stomp does nothing");
        // It blinks around the vault and fires glitch pixels
        let x0 = w.guardian.as_ref().unwrap().x;
        let mut moved = false;
        let mut fired = false;
        for _ in 0..(BLINK_EVERY[0] as usize + 20) {
            put(&mut w, ALTAR_C as f32 + 2.5, ARENA_FLOOR);
            moved |= (w.guardian.as_ref().unwrap().x - x0).abs() > 3.0 * TS;
            fired |= w.projectiles.iter().any(|p| p.kind == ProjectileKind::GlitchPixel);
        }
        assert!(moved && fired);
        let g = w.guardian.as_ref().unwrap();
        assert!(g.x >= ARENA_L as f32 * TS && g.x + g.w <= (ARENA_R + 1) as f32 * TS);
    }

    #[test]
    fn a_shard_pasted_in_the_altar_hurts_it() {
        let mut w = cart();
        wake(&mut w);
        let hp = w.guardian.as_ref().unwrap().hp;
        assert!(grab_shard(&mut w));
        assert_eq!(w.shards.iter().filter(|s| s.2 == 1).count(), 1);
        // Pasting it anywhere but the altar does nothing
        put(&mut w, 340.5, ARENA_FLOOR);
        paste(&mut w);
        assert_eq!(w.clipboard, CLIP_SHARD);
        assert_eq!(w.guardian.as_ref().unwrap().hp, hp);
        assert!(w.pasted.is_empty());
        // While you carry it, it chases you faster
        let g0 = w.guardian.as_ref().unwrap().clone();
        put(&mut w, 320.5, ARENA_FLOOR);
        let before = w.guardian.as_ref().unwrap().x;
        idle(&mut w, 30);
        let carried = (w.guardian.as_ref().unwrap().x - before).abs();
        let _ = g0;
        // At the altar it goes back in and hurts it
        put(&mut w, ALTAR_C as f32 - 1.0, ARENA_FLOOR);
        paste(&mut w);
        assert_eq!(w.clipboard, CLIP_EMPTY);
        assert_eq!(w.guardian.as_ref().unwrap().hp, hp - 2);
        assert_eq!(w.shards_restored, 1);
        assert_eq!(w.shards.iter().filter(|s| s.2 == 2).count(), 1);
        // Without a shard it drifts slower
        put(&mut w, 320.5, ARENA_FLOOR);
        let before = w.guardian.as_ref().unwrap().x;
        idle(&mut w, 30);
        let empty = (w.guardian.as_ref().unwrap().x - before).abs();
        assert!(carried > empty, "faster with a shard: {carried} vs {empty}");
        // Copying a data block drops the shard you carried
        assert!(grab_shard(&mut w));
        w.clipboard = CLIP_BRICK;
        idle(&mut w, 2);
        assert_eq!(w.shards.iter().filter(|s| s.2 == 1).count(), 0);
    }

    #[test]
    fn the_fragmented_sprite_can_be_beaten() {
        let mut w = cart();
        wake(&mut w);
        for round in 0..6 {
            if w.guardian.as_ref().unwrap().defeated {
                break;
            }
            restore(&mut w);
            assert!(round < 5, "the sprite should be whole again");
        }
        assert!(w.guardian.as_ref().unwrap().defeated);
        assert!(w.portal_open);
        assert_eq!(w.shards_restored, 3);
        assert_eq!(w.sprite_flawless, 1, "not a single hit");
        assert!(w.shards.is_empty());
        // Once hurt, the fight isn't flawless any more
        let mut w = cart();
        wake(&mut w);
        restore(&mut w);
        let hp = w.player.hp;
        w.player.invuln = 0;
        let mut ev = Vec::new();
        w.hurt_player(&mut ev, 0.0);
        assert!(w.player.hp < hp);
        for _ in 0..6 {
            if w.guardian.as_ref().unwrap().defeated {
                break;
            }
            restore(&mut w);
        }
        assert!(w.guardian.as_ref().unwrap().defeated);
        assert_eq!(w.sprite_flawless, 0);
    }

    #[test]
    fn its_fury_scatters_further_and_can_be_won() {
        let mut w = cart();
        wake(&mut w);
        for _ in 0..6 {
            if w.guardian.as_ref().unwrap().defeated {
                break;
            }
            restore(&mut w);
        }
        assert!(w.guardian.as_ref().unwrap().defeated);
        // Ring the gong
        w.player.x = w.gong_x - w.player.w * 0.5;
        w.player.y = w.gong_y - w.player.h;
        w.player.vx = 0.0;
        w.player.vy = 0.0;
        idle(&mut w, 10);
        w.step(RealmInput { up: true, ..Default::default() }, 760.0, 360.0);
        idle(&mut w, 2);
        assert!(w.fury, "the gong brings the rematch");
        assert_eq!(w.shards.len(), 3, "a fresh set of shards");
        // It scatters its shards further in its fury
        let mut far = 0.0f32;
        for _ in 0..(BLINK_EVERY[2] as usize * 2) {
            put(&mut w, ALTAR_C as f32 + 1.5, ARENA_FLOOR);
            let g = w.guardian.as_ref().unwrap();
            let (gx, gy) = (g.x + g.w * 0.5, g.y + g.h * 0.5);
            for s in &w.shards {
                far = far.max((s.0 - gx).hypot(s.1 - gy));
            }
        }
        assert!(far > ORBIT_R + 40.0, "scattered: {far}");
        // Its fury is beaten the same way, in more pieces
        let restored = w.shards_restored;
        for round in 0..10 {
            if !w.fury {
                break;
            }
            restore(&mut w);
            assert!(round < 9, "the fury should have been tamed");
        }
        assert!(!w.fury);
        assert_eq!(w.fury_wins, 1);
        assert!(w.shards_restored - restored >= 5);
    }
}
