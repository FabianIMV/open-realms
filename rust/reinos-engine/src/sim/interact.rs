// ============================================================================
// Interacción: objetos, cofres, secretos, aldeanos, tienda y desafíos.
// ============================================================================

use crate::types::*;

impl RealmWorld {
    fn near(&self, x: f32, y: f32, rx: f32, ry: f32) -> bool {
        (self.pcx() - x).abs() < rx && (self.player.y + self.player.h - y).abs() < ry
    }

    pub(super) fn update_npcs(&mut self, events: &mut Vec<RealmEvent>, up_pressed: bool) {
        let mut best: i32 = -1;
        let mut best_d = f32::MAX;
        for (i, n) in self.npcs.iter().enumerate() {
            let d = (self.pcx() - n.x).abs();
            if d < 52.0 && (self.player.y + self.player.h - n.y).abs() < 40.0 && d < best_d {
                best = i as i32;
                best_d = d;
            }
        }
        if best != self.talk_npc {
            self.talk_npc = best;
            if best >= 0 {
                events.push(RealmEvent::Sfx("talk"));
            }
        }
        if best < 0 || !up_pressed || self.player.climbing {
            return;
        }
        let idx = best as usize;
        if self
            .quest
            .as_ref()
            .is_some_and(|q| q.npc == idx && q.state < 3)
        {
            self.talk_quest(events);
            return;
        }
        // La Minera (3.11), cuando ya le compraste todo, vuelve a dar sus consejos
        let miner_done = self.npcs[idx].kind == NpcKind::Miner
            && self.npcs[idx].shop.iter().all(|s| s.sold);
        if matches!(self.npcs[idx].kind, NpcKind::Merchant | NpcKind::Miner) && !miner_done {
            self.buy_from(events, idx);
        } else {
            let n = &mut self.npcs[idx];
            n.line = (n.line + 1) % n.lines.len().max(1);
            events.extend([RealmEvent::Sfx("talk"), RealmEvent::Haptic("tick")]);
        }
    }

    fn talk_quest(&mut self, events: &mut Vec<RealmEvent>) {
        let Some(q) = self.quest.as_mut() else {
            return;
        };
        if q.found {
            q.state = 3;
            let (thanks, reward, item) = (q.thanks, q.reward_orbs, q.item);
            self.orbs += reward;
            self.score += 2500;
            self.player.max_hp = (self.player.max_hp + 1).min(MAX_HP_CAP);
            self.player.hp = self.player.max_hp;
            self.show_hint(
                &format!(
                    "QUEST COMPLETE! {} • +{} ● and an extra heart",
                    thanks, reward
                ),
                320,
            );
            let (x, y) = (self.pcx(), self.pcy());
            self.fx(fxk::SPARKLE, x, y, fxc::GOLD, 30);
            self.text(x, y - 40.0, item, fxc::YELLOW);
            events.extend([RealmEvent::Sfx("quest"), RealmEvent::Haptic("success")]);
        } else if q.state == 0 {
            q.state = 1;
            let offer = q.offer;
            self.show_hint(offer, 320);
            events.extend([RealmEvent::Sfx("talk"), RealmEvent::Haptic("tick")]);
        } else {
            let waiting = q.waiting;
            self.show_hint(waiting, 240);
            events.push(RealmEvent::Sfx("talk"));
        }
    }

    fn buy_from(&mut self, events: &mut Vec<RealmEvent>, idx: usize) {
        let Some(item_idx) = self.npcs[idx].shop.iter().position(|s| !s.sold) else {
            self.text(
                self.npcs[idx].x,
                self.npcs[idx].y - 60.0,
                "SOLD OUT!",
                fxc::STONE,
            );
            events.push(RealmEvent::Sfx("goal_locked"));
            return;
        };
        let item = self.npcs[idx].shop[item_idx].clone();
        let (nx, ny) = (self.npcs[idx].x, self.npcs[idx].y);
        if self.orbs < item.price {
            let missing = item.price - self.orbs;
            self.text(nx, ny - 60.0, &format!("NEED {} ●", missing), fxc::RED);
            events.extend([
                RealmEvent::Sfx("goal_locked"),
                RealmEvent::Haptic("warning"),
            ]);
            return;
        }
        self.orbs -= item.price;
        self.npcs[idx].shop[item_idx].sold = true;
        let msg = match item.kind {
            ShopKind::HeartContainer => {
                self.player.max_hp = (self.player.max_hp + 1).min(MAX_HP_CAP);
                self.player.hp = self.player.max_hp;
                "EXTRA HEART! Your max health went up"
            }
            ShopKind::TreasureMap => {
                self.upgrades.treasure_map = true;
                "TREASURE MAP! Chests and relics show up on the map"
            }
            ShopKind::OrbMagnet => {
                self.upgrades.orb_magnet = true;
                "ORB MAGNET! You pull orbs in from far away"
            }
            ShopKind::DashTurbo => {
                self.upgrades.dash_turbo = true;
                "TURBO DASH! Almost instant recharge"
            }
            ShopKind::SeedPouch => {
                self.player.max_seeds = 15;
                self.player.seeds = 15;
                "SEED BAG! You can carry up to 15 seeds"
            }
            ShopKind::RapidInk => {
                self.upgrades.rapid_ink = true;
                "QUICK INK! You shoot more often"
            }
            ShopKind::PulseAmp => {
                self.upgrades.pulse_amp = true;
                "AMPLIFIED PULSE! More range and faster recharge"
            }
            ShopKind::BlockPack => {
                self.player.max_blocks = 60;
                self.player.blocks = (self.player.blocks + 20).min(60);
                "BOX OF BLOCKS! +20 blocks and you can carry up to 60"
            }
            ShopKind::WideDrill => {
                self.upgrades.wide_drill = true;
                "WIDE BIT! The Super Drill and the slam open 5 wide, and the dash 3 tall"
            }
            ShopKind::VeinSense => {
                self.upgrades.vein_sense = true;
                "VEIN SENSE! Veins glow on the map and gem veins give double"
            }
        };
        self.score += 500;
        self.show_hint(msg, 260);
        self.fx(fxk::SPARKLE, self.pcx(), self.pcy(), fxc::GOLD, 20);
        self.text(nx, ny - 60.0, "THANKS!", fxc::GOLD);
        events.extend([RealmEvent::Sfx("buy"), RealmEvent::Haptic("success")]);
    }

    pub(super) fn collect(&mut self, events: &mut Vec<RealmEvent>) {
        let magnet = self.upgrades.orb_magnet;
        let px0 = self.player.x - 6.0;
        let px1 = self.player.x + self.player.w + 6.0;
        let py0 = self.player.y - 6.0;
        let py1 = self.player.y + self.player.h + 6.0;
        let (pcx, pcy) = (self.pcx(), self.pcy());
        let mut gained_hint: Option<&'static str> = None;

        for idx in 0..self.pickups.len() {
            if self.pickups[idx].taken {
                if self.pickups[idx].respawn > 0 {
                    self.pickups[idx].respawn_timer -= 1;
                    if self.pickups[idx].respawn_timer <= 0 {
                        self.pickups[idx].taken = false;
                        self.dirty_pickups.push(idx);
                    }
                }
                continue;
            }
            let x = self.pickups[idx].x;
            let y = self.pickups[idx].y;
            let kind = self.pickups[idx].kind;
            let in_box = x >= px0 && x <= px1 && y >= py0 && y <= py1;
            let magnetized = magnet
                && matches!(kind, PickupKind::Orb | PickupKind::BigOrb)
                && (x - pcx).hypot(y - pcy) < 76.0;
            if !in_box && !magnetized {
                continue;
            }
            if kind == PickupKind::Heart && self.player.hp >= self.player.max_hp {
                continue;
            }
            if kind == PickupKind::Seed && self.player.seeds >= self.player.max_seeds {
                continue;
            }
            self.pickups[idx].taken = true;
            self.pickups[idx].respawn_timer = self.pickups[idx].respawn;
            self.dirty_pickups.push(idx);
            match kind {
                PickupKind::Orb => {
                    // 3.41 Lucky Hour: every orb counts twice
                    self.orbs += 1 + self.lucky_bonus(1);
                    self.score += 10;
                    self.fx(fxk::SPARKLE, x, y, fxc::SKY, 4);
                    events.push(RealmEvent::Sfx("coin"));
                }
                PickupKind::BigOrb => {
                    self.orbs += 5 + self.lucky_bonus(5);
                    self.score += 100;
                    self.text(x, y - 12.0, "+5 ●", fxc::SKY);
                    self.fx(fxk::SPARKLE, x, y, fxc::CYAN, 12);
                    events.extend([RealmEvent::Sfx("gem"), RealmEvent::Haptic("light")]);
                }
                PickupKind::Heart => {
                    self.player.hp = (self.player.hp + 2).min(self.player.max_hp);
                    self.text(x, y - 10.0, "+♥", fxc::RED);
                    events.push(RealmEvent::Sfx("heart"));
                }
                PickupKind::SuperStar => self.collect_star(events, x, y),
                PickupKind::BlockCrate => {
                    self.player.blocks = (self.player.blocks + 6).min(self.player.max_blocks);
                    self.text(x, y - 10.0, "+6 BLOCKS", fxc::ORANGE);
                    events.push(RealmEvent::Sfx("powerup_collect"));
                }
                PickupKind::QuestItem => {
                    let mut msg = None;
                    if let Some(q) = self.quest.as_mut() {
                        q.found = true;
                        q.state = q.state.max(2);
                        let who = self.npcs.get(q.npc).map(|n| n.name).unwrap_or("its owner");
                        msg = Some(format!("You found {}! Take it to {}", q.item, who));
                    }
                    if let Some(m) = msg {
                        self.show_hint(&m, 300);
                    }
                    self.fx(fxk::SPARKLE, x, y, fxc::YELLOW, 20);
                    events.extend([RealmEvent::Sfx("treasure"), RealmEvent::Haptic("success")]);
                }
                PickupKind::Seed => {
                    self.player.seeds = (self.player.seeds + 2).min(self.player.max_seeds);
                    self.text(x, y - 10.0, "+2 SEEDS", fxc::MINT);
                    events.push(RealmEvent::Sfx("powerup_collect"));
                }
                PickupKind::Relic => {
                    self.relics_collected += 1;
                    self.score += 1500;
                    let msg = format!("RELIC {}/{}", self.relics_collected, self.relics_total);
                    self.text(x, y - 14.0, &msg, fxc::GOLD);
                    self.fx(fxk::SPARKLE, x, y, fxc::GOLD, 24);
                    events.extend([RealmEvent::Sfx("treasure"), RealmEvent::Haptic("success")]);
                }
                PickupKind::HeartContainer => {
                    self.player.max_hp = (self.player.max_hp + 1).min(MAX_HP_CAP);
                    self.player.hp = self.player.max_hp;
                    self.text(x, y - 14.0, "EXTRA HEART!", fxc::RED);
                    events.extend([RealmEvent::Sfx("one_up"), RealmEvent::Haptic("success")]);
                }
                _ => {
                    let hint = match kind {
                        PickupKind::UpDoubleJump => {
                            self.upgrades.double_jump = true;
                            "DOUBLE-JUMP BOOTS! Press A again in the air"
                        }
                        PickupKind::UpDiamondDrill => {
                            self.upgrades.diamond_drill = true;
                            "DIAMOND DRILL! Now you drill through stone and brick in one hit"
                        }
                        PickupKind::UpVineBurst => {
                            self.upgrades.vine_burst = true;
                            "LIGHTNING VINE! Y sprouts 3 vines from one seed and launches enemies"
                        }
                        PickupKind::UpPaintOrange => {
                            self.upgrades.paint_orange = true;
                            self.player.paint_color = paint::ORANGE;
                            "ORANGE INK! Y switches color • you run twice as fast on it"
                        }
                        PickupKind::UpPaintGreen => {
                            self.upgrades.paint_green = true;
                            self.player.paint_color = paint::GREEN;
                            "GREEN INK! You stick to painted walls and ceilings"
                        }
                        PickupKind::UpOxygen => {
                            self.upgrades.oxygen_tank = true;
                            self.player.max_oxygen = 2400;
                            self.player.oxygen = 2400;
                            "OXYGEN TANK! You can dive twice as long"
                        }
                        PickupKind::UpMagnetBoots => {
                            self.upgrades.magnet_boots = true;
                            "MAGNET BOOTS! More reach and more magnetic boost"
                        }
                        PickupKind::UpLongHook => {
                            self.upgrades.long_hook = true;
                            "LONG HOOK! You reach rings much farther away"
                        }
                        PickupKind::UpDoubleGust => {
                            self.upgrades.double_gust = true;
                            self.player.gusts = 2;
                            "DOUBLE GUST! Two wind boosts (Y) in the air"
                        }
                        PickupKind::UpTurboDrill => {
                            self.upgrades.turbo_drill = true;
                            self.player.drill_air = false;
                            self.player.drill_extra = false;
                            "TURBO DRILL! Use the Super Drill (B+▲) twice in the same jump"
                        }
                        _ => "UPGRADE FOUND!",
                    };
                    self.player.max_hp = (self.player.max_hp + 1).min(MAX_HP_CAP);
                    self.player.hp = self.player.max_hp;
                    self.score += 1000;
                    self.fx(fxk::SPARKLE, x, y, fxc::YELLOW, 24);
                    events.extend([RealmEvent::Sfx("powerup"), RealmEvent::Haptic("success")]);
                    gained_hint = Some(hint);
                }
            }
        }
        if let Some(h) = gained_hint {
            self.show_hint(h, 320);
        }

        let mut got_frag = false;
        for idx in 0..self.fragments.len() {
            if self.fragments[idx].taken {
                continue;
            }
            let x = self.fragments[idx].x;
            let y = self.fragments[idx].y;
            if x >= px0 - 4.0 && x <= px1 + 4.0 && y >= py0 - 4.0 && y <= py1 + 4.0 {
                self.fragments[idx].taken = true;
                self.score += 2000;
                self.fx(fxk::SPARKLE, x, y, fxc::YELLOW, 28);
                self.fx(fxk::RING, x, y, fxc::PINK, 16);
                events.extend([RealmEvent::Sfx("fragment"), RealmEvent::Haptic("success")]);
                got_frag = true;
            }
        }
        if got_frag {
            self.on_fragment_collected(events);
        }
    }

    pub fn on_fragment_collected(&mut self, events: &mut Vec<RealmEvent>) {
        let got = self.fragments_collected();
        if got >= self.fragments_needed {
            let has_boss = self.guardian.as_ref().is_some_and(|g| !g.defeated);
            if has_boss {
                if let Some(ref mut g) = self.guardian {
                    g.active = true;
                    g.state = 0;
                    g.state_timer = 0;
                    g.x = g.home_x;
                    g.y = g.home_y;
                }
                let name = self.guardian.as_ref().map(|g| g.name).unwrap_or("GUARDIAN");
                let shrine = self.shrines.get(1).map(|s| s.name).unwrap_or("ALTAR");
                self.show_hint(
                    &format!("ALL GOALS COMPLETE! {} woke up at {}", name, shrine),
                    420,
                );
                if let Some(s) = self.shrines.get_mut(1) {
                    s.active = true;
                }
                self.shake = self.shake.max(8.0);
                events.extend([RealmEvent::Sfx("boss_roar"), RealmEvent::Haptic("warning")]);
            } else {
                self.portal_open = true;
                self.show_hint("PORTAL OPEN!", 300);
                events.push(RealmEvent::Sfx("vault_open"));
            }
        } else {
            let left = self.fragments_needed - got;
            self.show_hint(
                &format!(
                    "Goal {}/{} • {} left",
                    got, self.fragments_needed, left
                ),
                220,
            );
        }
    }

    pub(super) fn update_chests(&mut self, events: &mut Vec<RealmEvent>) {
        for idx in 0..self.chests.len() {
            if self.chests[idx].opened {
                continue;
            }
            let (x, y) = (self.chests[idx].x, self.chests[idx].y);
            if !self.near(x, y, 26.0, 30.0) {
                continue;
            }
            self.chests[idx].opened = true;
            self.chests_opened += 1;
            self.score += 400;
            self.fx(fxk::SPARKLE, x, y - 16.0, fxc::GOLD, 22);
            match self.chests[idx].loot {
                ChestLoot::Orbs(n) => {
                    self.orbs += n;
                    self.score += n * 10;
                    self.text(x, y - 34.0, &format!("+{} ●", n), fxc::SKY);
                    self.fx(fxk::BURST, x, y - 16.0, fxc::SKY, n.clamp(6, 24) as u8);
                }
                ChestLoot::HeartContainer => {
                    self.player.max_hp = (self.player.max_hp + 1).min(MAX_HP_CAP);
                    self.player.hp = self.player.max_hp;
                    self.text(x, y - 34.0, "EXTRA HEART!", fxc::RED);
                    self.show_hint("EXTRA HEART! Your max health went up", 220);
                }
                ChestLoot::Seeds(n) => {
                    self.player.seeds = (self.player.seeds + n).min(self.player.max_seeds);
                    self.text(x, y - 34.0, &format!("+{} SEEDS", n), fxc::MINT);
                }
            }
            events.extend([RealmEvent::Sfx("chest"), RealmEvent::Haptic("success")]);
        }
    }

    /// La primera vez que pasas junto a una veta, te explica cómo romperla (3.11).
    /// 3.33: it waits while you stand at a house door, so the door's hint shows.
    pub(super) fn update_vein_hint(&mut self) {
        if self.vein_hinted || self.frame % 10 != 0 || self.home.near >= 0 {
            return;
        }
        let c0 = (self.pcx() / TS).floor() as i32;
        let r0 = (self.pcy() / TS).floor() as i32;
        for r in (r0 - 3)..=(r0 + 3) {
            for c in (c0 - 4)..=(c0 + 4) {
                let t = self.tile_at(c, r);
                if t == tile::VEIN || t == tile::GEM_VEIN {
                    self.vein_hinted = true;
                    self.show_hint(
                        "VEIN! Break it with the Super Drill (B+▲ or the dash) or with a slam (▼ in the air)",
                        260,
                    );
                    return;
                }
            }
        }
    }

    pub(super) fn update_secrets(&mut self, events: &mut Vec<RealmEvent>) {
        let (cx, cy) = (self.pcx(), self.pcy());
        for idx in 0..self.secrets.len() {
            let s = &self.secrets[idx];
            if s.found || cx < s.x || cx > s.x + s.w || cy < s.y || cy > s.y + s.h {
                continue;
            }
            self.secrets[idx].found = true;
            self.secrets_found += 1;
            self.score += 1000;
            let total = self.secrets.len();
            self.show_hint(
                &format!("SECRET FOUND! ({}/{})", self.secrets_found, total),
                240,
            );
            self.fx(fxk::SPARKLE, cx, cy, fxc::CYAN, 20);
            events.extend([RealmEvent::Sfx("secret"), RealmEvent::Haptic("success")]);
        }
    }

    pub fn fail_trial(&mut self) {
        if let Some(ti) = self.active_trial.take() {
            if let Some(t) = self.trials.get_mut(ti) {
                if t.state == TrialState::Running {
                    t.state = TrialState::Idle;
                    t.cooldown = 90;
                    t.mask = 0;
                }
            }
        }
    }

    pub(super) fn update_trials(&mut self, events: &mut Vec<RealmEvent>) {
        let (cx, cy) = (self.pcx(), self.pcy());
        for idx in 0..self.trials.len() {
            if self.trials[idx].cooldown > 0 {
                self.trials[idx].cooldown -= 1;
            }
            match self.trials[idx].state {
                TrialState::Done => {}
                TrialState::Idle => {
                    let (tx, ty) = (self.trials[idx].x, self.trials[idx].y);
                    if self.active_trial.is_none()
                        && self.trials[idx].cooldown == 0
                        && self.near(tx, ty, 24.0, 34.0)
                    {
                        let t = &mut self.trials[idx];
                        t.state = TrialState::Running;
                        t.timer = t.time_limit;
                        t.mask = 0;
                        let n = t.rings.len();
                        let secs = t.time_limit / 60;
                        let name = t.name;
                        self.active_trial = Some(idx);
                        self.show_hint(
                            &format!("{}! Go through {} rings in {} s", name, n, secs),
                            240,
                        );
                        events
                            .extend([RealmEvent::Sfx("arena_wave"), RealmEvent::Haptic("medium")]);
                    }
                }
                TrialState::Running => {
                    let t = &mut self.trials[idx];
                    t.timer -= 1;
                    let mut hits: Vec<(f32, f32)> = Vec::new();
                    for (ri, &(rx, ry)) in t.rings.iter().enumerate() {
                        if t.mask & (1 << ri) != 0 {
                            continue;
                        }
                        if (rx - cx).abs() < 30.0 && (ry - cy).abs() < 34.0 {
                            t.mask |= 1 << ri;
                            hits.push((rx, ry));
                        }
                    }
                    let all = (1u32 << t.rings.len()) - 1;
                    let done = t.mask == all;
                    let timeout = t.timer <= 0;
                    let tick = t.timer > 0 && t.timer <= 300 && t.timer % 60 == 0;
                    for (rx, ry) in hits {
                        self.fx(fxk::RING, rx, ry, fxc::YELLOW, 14);
                        self.score += 100;
                        events.push(RealmEvent::Sfx("ring"));
                    }
                    if done {
                        self.trials[idx].state = TrialState::Done;
                        self.active_trial = None;
                        self.relics_collected += 1;
                        self.score += 3000;
                        let left = self.trials[idx].timer / 60;
                        self.show_hint(
                            &format!(
                                "CHALLENGE BEATEN with {} s to spare! +1 Relic ({}/{})",
                                left, self.relics_collected, self.relics_total
                            ),
                            300,
                        );
                        self.fx(fxk::SPARKLE, cx, cy, fxc::GOLD, 30);
                        events.extend([RealmEvent::Sfx("treasure"), RealmEvent::Haptic("success")]);
                    } else if timeout {
                        self.fail_trial();
                        self.show_hint("Time's up! Go back to the totem to try again", 220);
                        events
                            .extend([RealmEvent::Sfx("goal_locked"), RealmEvent::Haptic("error")]);
                    } else if tick {
                        events.push(RealmEvent::Sfx("clock"));
                    }
                }
            }
        }
    }
}
