// ============================================================================
// R-1 RAÍCES HONDAS (384 x 112): aldea, bosque de hongos, árbol gigante,
// ruinas con sala secreta, acantilado, cuevas, caverna de cristal, lago
// subterráneo, laberinto de raíces y bóveda de piedra profunda.
//
// 3.50: the giant tree is hollow (a door at its foot, leaf lifts and vines
// inside, branches outside through its knotholes), there is a burrow in plain
// sight under the way out of the village (the first thing to dig for), and
// the long tunnels have steps, high vaults, mushrooms and hanging roots.
// ============================================================================

use super::Gen;
use crate::types::*;

const COLS: usize = 384;
const ROWS: usize = 112;

fn flatten(surf: &mut [i32], c0: usize, c1: usize, h: i32, margin: usize) {
    for c in c0.saturating_sub(margin)..=(c1 + margin).min(surf.len() - 1) {
        if c >= c0 && c <= c1 {
            surf[c] = h;
        } else {
            let d = if c < c0 { c0 - c } else { c - c1 } as f32;
            let t = d / (margin as f32 + 1.0);
            surf[c] = (h as f32 * (1.0 - t) + surf[c] as f32 * t).round() as i32;
        }
    }
}

/// 3.50: a long flat tunnel becomes a walk: vaults to jump in, steps on the
/// floor, mushrooms, and hanging roots you jump over (or drill through)
fn liven_tunnel(g: &mut Gen, c0: i32, c1: i32, floor: i32) {
    let mut c = c0 + 2;
    let mut k = 0;
    while c + 7 <= c1 - 1 {
        match k % 3 {
            0 => {
                // A vault with a ledge on each side of it
                g.rect(c, floor - 6, 7, 3, tile::AIR);
                g.rect(c + 1, floor - 7, 5, 1, tile::AIR);
                g.rect(c + 2, floor - 3, 3, 1, tile::ROOT);
            }
            1 => {
                // A mound, and roots hanging over it
                g.rect(c, floor - 5, 7, 2, tile::AIR);
                g.rect(c + 1, floor - 1, 5, 1, tile::DIRT);
                g.set(c + 2, floor - 5, tile::ROOT);
                g.set(c + 4, floor - 5, tile::ROOT);
            }
            _ => {
                // A mushroom under a chimney
                g.rect(c + 1, floor - 8, 4, 5, tile::AIR);
                g.rect(c + 2, floor, 2, 1, tile::MUSHROOM);
            }
        }
        c += 8;
        k += 1;
    }
}

/// Laberinto de piedra con pasillos y enredaderas (backtracker determinista).
fn root_maze(g: &mut Gen, c0: i32, r0: i32, nx: i32, ny: i32) {
    const CW: i32 = 4; // ancho interior de celda
    const CH: i32 = 3; // alto interior de celda
    g.rect(
        c0 - 1,
        r0 - 1,
        nx * (CW + 1) + 1,
        ny * (CH + 1) + 1,
        tile::STONE,
    );
    for j in 0..ny {
        for i in 0..nx {
            g.rect(c0 + i * (CW + 1), r0 + j * (CH + 1), CW, CH, tile::AIR);
        }
    }
    let n = (nx * ny) as usize;
    let mut visited = vec![false; n];
    let mut stack: Vec<(i32, i32)> = vec![(0, 0)];
    visited[0] = true;
    while let Some(&(i, j)) = stack.last() {
        let mut opts: Vec<(i32, i32)> = Vec::new();
        for (di, dj) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let ni = i + di;
            let nj = j + dj;
            if ni >= 0 && nj >= 0 && ni < nx && nj < ny && !visited[(nj * nx + ni) as usize] {
                opts.push((ni, nj));
            }
        }
        if opts.is_empty() {
            stack.pop();
            continue;
        }
        let pick = opts[g.rng.range(0, opts.len() as i32 - 1) as usize];
        visited[(pick.1 * nx + pick.0) as usize] = true;
        let (ai, aj) = (i, j);
        let (bi, bj) = pick;
        if aj == bj {
            // Pasaje horizontal: quita la pared entre celdas
            let wall_c = c0 + ai.max(bi) * (CW + 1) - 1;
            g.rect(wall_c, r0 + aj * (CH + 1), 1, CH, tile::AIR);
        } else {
            // Pasaje vertical con enredadera para trepar
            let top = aj.min(bj);
            let wall_r = r0 + top * (CH + 1) + CH;
            let vc = c0 + ai * (CW + 1) + 1;
            g.rect(vc, wall_r, 2, 1, tile::AIR);
            for r in (r0 + top * (CH + 1))..(r0 + (top + 1) * (CH + 1) + CH) {
                g.set(vc, r, tile::VINE);
            }
        }
        stack.push(pick);
    }
}

pub fn build() -> RealmWorld {
    let mut g = Gen::new(RealmId::Roots, COLS, ROWS, 104_729);
    g.w.has_day_night = true;
    g.w.day_length = 5400;
    g.w.clock = 300;
    g.w.hint = "Root Village • X drills, Y plants vines, B Dash, ▲ talks to villagers"
        .to_string();

    // ------------------------------------------------------------------
    // 1. Relieve de superficie
    // ------------------------------------------------------------------
    let mut surf = vec![40i32; COLS];
    for (c, s) in surf.iter_mut().enumerate() {
        let cf = c as f32;
        let h = 40.0
            + (cf * 0.045).sin() * 3.0
            + (cf * 0.11).cos() * 1.6
            + (cf * 0.017 + 1.0).sin() * 2.4;
        *s = (h.round() as i32).clamp(34, 46);
    }
    flatten(&mut surf, 38, 80, 38, 6); // Aldea Raíz
    flatten(&mut surf, 166, 188, 38, 5); // Altar Central
    flatten(&mut surf, 198, 252, 39, 5); // Ruinas
    flatten(&mut surf, 264, 286, 41, 3); // Estanque
    for s in surf.iter_mut().take(380).skip(322) {
        *s = 27; // Meseta del acantilado
    }

    for c in 0..(COLS as i32) {
        let sc = surf[c as usize];
        for r in sc..(ROWS as i32) {
            let t = if r >= ROWS as i32 - 2 || c <= 1 || c >= COLS as i32 - 2 {
                tile::BEDROCK
            } else if r == sc {
                tile::GRASS
            } else if r < sc + 7 {
                tile::DIRT
            } else if r < 86 {
                let n = g.rng.next_f32();
                if n < 0.07 {
                    tile::ORE
                } else if r > 62 && n < 0.13 {
                    tile::STONE
                } else {
                    tile::DIRT
                }
            } else {
                let n = g.rng.next_f32();
                if n < 0.62 {
                    tile::STONE
                } else if n < 0.70 {
                    tile::ORE
                } else {
                    tile::DIRT
                }
            };
            g.set(c, r, t);
        }
        // Marco de roca madre lateral
        for r in 0..(ROWS as i32) {
            if c <= 0 || c >= COLS as i32 - 1 {
                g.w.tiles[r as usize * COLS + c as usize] = tile::BEDROCK;
            }
        }
    }
    for c in 0..COLS {
        g.w.tiles[(ROWS - 1) * COLS + c] = tile::BEDROCK;
    }

    // ------------------------------------------------------------------
    // 2. Superficie: aldea, hongos, árbol gigante, altar, ruinas, bosque
    // ------------------------------------------------------------------
    // Pozo de la aldea con sala secreta bajo un suelo agrietado
    g.shaft(75, 38, 46, 2, true);
    g.rect(75, 47, 2, 1, tile::CRACKED);
    g.cave(79.0, 50.0, 6.0, 2.6, tile::DIRT);
    g.rect(74, 48, 2, 3, tile::AIR);

    // Bosque de hongos: hongos gigantes y setas rebotadoras
    for (stalk, cap_row, cap_w) in [(89, 31, 7), (99, 26, 7), (107, 33, 5)] {
        let sr = surf[stalk as usize];
        g.rect(stalk, cap_row + 1, 2, sr - cap_row - 1, tile::ROOT);
        g.rect(stalk - cap_w / 2 + 1, cap_row, cap_w, 1, tile::MUSHROOM);
    }
    for c in [84, 85, 95, 96] {
        let sr = surf[c as usize];
        g.set(c, sr, tile::MUSHROOM);
    }

    // Árbol gigante con copa de hojas en tres pisos
    let foot = surf[129];
    g.rect(125, 15, 9, foot - 15, tile::ROOT);
    g.rect(126, 15, 7, foot - 15, tile::AIR);
    for c in [125, 133] {
        // Doors at its foot
        g.rect(c, foot - 4, 1, 4, tile::AIR);
        g.rect(c - 2, foot, 5, 1, tile::ROOT);
    }
    g.rect_if_air(114, 14, 33, 1, tile::LEAVES);
    g.rect_if_air(118, 10, 25, 1, tile::LEAVES);
    g.rect_if_air(122, 6, 17, 1, tile::LEAVES);
    for r in 15..surf[126] {
        g.set(126, r, tile::VINE);
    }
    for r in 15..surf[132] {
        g.set(132, r, tile::VINE);
    }
    for r in 11..14 {
        g.set(120, r, tile::VINE);
        g.set(140, r, tile::VINE);
    }
    for r in 7..10 {
        g.set(124, r, tile::VINE);
        g.set(137, r, tile::VINE);
    }

    // Knotholes and branches: out to the west, the east and the west again
    for (hole, r, c0, w) in [(125, 30, 116, 9), (133, 25, 134, 10), (125, 20, 117, 8)] {
        g.rect(hole, r - 3, 1, 3, tile::AIR);
        g.rect(hole, r, 1, 1, tile::ROOT);
        g.rect(c0, r, w, 1, tile::ROOT);
        let tip = if c0 < 125 { c0 } else { c0 + w - 2 };
        g.rect(tip, r, 2, 1, tile::MUSHROOM);
        g.rect_if_air(if c0 < 125 { c0 - 3 } else { c0 + w }, r - 4, 3, 1, tile::LEAVES);
    }
    // Inside: knots to stand on, and two leaves on the warm air
    for (c, r) in [(127, 30), (130, 25), (127, 20)] {
        g.rect(c, r, 2, 1, tile::PLANK);
    }
    g.ferry_line(2, (128, foot - 2), (128, 16), 760.0, 0.0);
    g.ferry_line(2, (130, 17), (130, foot - 2), 620.0, 0.4);

    // The burrow: you see it under your feet on the way out of the village
    g.rect(79, 41, 6, 3, tile::AIR);
    for r in 41..44 {
        g.set(81, r, tile::VINE);
    }

    // Altar central de piedra
    g.rect(169, 38, 15, 2, tile::STONE);

    // Ruinas: torre con cornisas, isla flotante, templo y sala secreta
    g.rect(204, 24, 6, 15, tile::BRICK);
    for (i, r) in [36, 33, 30, 27].iter().enumerate() {
        let c = if i % 2 == 0 { 201 } else { 198 };
        g.rect(c, *r, 3, 1, tile::BRICK);
    }
    g.rect(213, 19, 12, 1, tile::GRASS);
    g.rect(213, 20, 12, 2, tile::DIRT);
    g.rect(215, 22, 8, 1, tile::DIRT);
    // Templo
    g.rect(222, 32, 19, 1, tile::BRICK);
    g.rect(222, 33, 1, 3, tile::BRICK);
    g.rect(240, 33, 1, 6, tile::BRICK);
    g.rect(223, 33, 17, 6, tile::AIR);
    g.rect(240, 36, 1, 3, tile::CRACKED);
    // Sala secreta
    g.rect(241, 34, 10, 1, tile::BRICK);
    g.rect(250, 34, 1, 5, tile::BRICK);
    g.rect(241, 35, 9, 4, tile::AIR);
    g.rect(241, 39, 10, 1, tile::BRICK);
    g.secret(241, 35, 9, 4);

    // Estanque del bosque
    for c in 268..=282 {
        let sr = surf[c as usize];
        for r in sr..(sr + 4) {
            g.set(c, r, tile::WATER);
        }
    }

    // Acantilado: enredadera natural en la cara oeste y cornisa media
    for r in 27..surf[321] {
        g.set(321, r, tile::VINE);
    }
    g.rect(318, 33, 3, 1, tile::DIRT);

    // ------------------------------------------------------------------
    // 3. Cielo: plataformas de luciérnagas, islas y nubes
    // ------------------------------------------------------------------
    for (i, (c, r)) in [
        (12, 34),
        (18, 32),
        (24, 29),
        (30, 27),
        (36, 24),
        (42, 22),
        (48, 19),
        (54, 17),
    ]
    .iter()
    .enumerate()
    {
        g.rect(*c, *r, 4 + (i as i32 % 2), 1, tile::NIGHT_PLAT);
    }
    g.rect(58, 15, 12, 1, tile::GRASS);
    g.rect(59, 16, 10, 1, tile::DIRT);
    for (c, r) in [(326, 23), (333, 20), (340, 17), (347, 14)] {
        g.rect(c, r, 4, 1, tile::NIGHT_PLAT);
    }
    g.rect(352, 12, 11, 1, tile::GRASS);
    g.rect(353, 13, 9, 1, tile::DIRT);
    g.rect(366, 6, 6, 1, tile::CLOUD);
    for (c, r) in [(150, 24), (158, 21), (166, 24), (186, 26), (194, 23)] {
        g.rect(c, r, 4, 1, tile::CLOUD);
    }

    // ------------------------------------------------------------------
    // 4. Subsuelo: cuevas, túneles, pozos, cristal, lago, laberinto, bóveda
    // ------------------------------------------------------------------
    let caves: [(f32, f32, f32, f32); 8] = [
        (30.0, 54.0, 12.0, 4.5),
        (66.0, 56.0, 10.0, 4.0),
        (104.0, 53.0, 13.0, 4.5),
        (148.0, 56.0, 14.0, 5.0),
        (196.0, 54.0, 11.0, 4.5),
        (245.0, 56.0, 13.0, 4.5),
        (290.0, 54.0, 12.0, 4.5),
        (342.0, 56.0, 12.0, 4.5),
    ];
    for (cx, cy, rx, ry) in caves {
        g.cave(cx, cy, rx, ry, tile::DIRT);
    }
    g.tunnel_h(38, 60, 57, tile::DIRT);
    g.tunnel_h(112, 138, 56, tile::DIRT);
    g.tunnel_h(204, 236, 57, tile::DIRT);
    g.tunnel_h(298, 334, 57, tile::DIRT);
    liven_tunnel(&mut g, 44, 60, 57);
    liven_tunnel(&mut g, 114, 134, 56);
    liven_tunnel(&mut g, 206, 233, 57);
    liven_tunnel(&mut g, 303, 332, 57);

    // Pozos desde la superficie (con enredadera para volver a subir)
    for (c, cave_floor) in [(34, 56), (140, 58), (236, 58), (300, 56)] {
        let sr = surf[c as usize];
        g.shaft(c, sr, cave_floor - 1, 3, true);
    }

    // Caverna de Cristal (gran cámara) con vetas de cristal
    g.cave(140.0, 74.0, 30.0, 8.0, tile::DIRT);
    for r in 64..84 {
        for c in 108..174 {
            if g.get(c, r) == tile::AIR {
                continue;
            }
            let near_air = g.get(c - 1, r) == tile::AIR
                || g.get(c + 1, r) == tile::AIR
                || g.get(c, r - 1) == tile::AIR
                || g.get(c, r + 1) == tile::AIR;
            if near_air && g.rng.chance(0.38) {
                g.set(c, r, tile::CRYSTAL);
            }
        }
    }
    g.rect(154, 75, 5, 1, tile::ROOT);
    g.rect(161, 73, 7, 1, tile::ROOT);
    g.rect(118, 75, 5, 1, tile::ROOT);
    g.shaft(144, 59, 70, 3, true);

    // Rampa escalonada hacia el fondo de cristal
    g.tunnel_h(166, 176, 80, tile::STONE);
    g.tunnel_h(176, 184, 84, tile::STONE);
    g.tunnel_h(184, 192, 88, tile::STONE);
    g.tunnel_h(192, 200, 92, tile::STONE);
    for (c, r0, r1) in [(176, 77, 83), (184, 81, 87), (192, 85, 91)] {
        for r in r0..=r1 {
            g.set(c, r, tile::VINE);
        }
    }
    g.cave(203.0, 97.0, 14.0, 5.0, tile::STONE);
    g.tunnel_h(196, 200, 96, tile::STONE);
    for r in 89..96 {
        g.set(199, r, tile::VINE);
    }

    // Lago subterráneo
    g.cave(236.0, 75.0, 22.0, 7.0, tile::DIRT);
    for r in 75..79 {
        for c in 214..259 {
            if g.get(c, r) == tile::AIR {
                g.set(c, r, tile::WATER);
            }
        }
    }
    g.shaft(250, 59, 71, 3, true);

    // Laberinto de raíces de piedra + sala secreta tras una grieta
    root_maze(&mut g, 292, 66, 10, 4);
    g.shaft(293, 57, 65, 2, true);
    g.rect(341, 74, 1, 3, tile::CRACKED);
    g.rect(342, 73, 7, 1, tile::STONE);
    g.rect(342, 74, 6, 3, tile::AIR);
    g.rect(342, 77, 7, 1, tile::STONE);
    g.rect(348, 74, 1, 3, tile::STONE);
    g.secret(342, 74, 6, 3);

    // Bóveda de piedra bajo la Caverna de Cristal (Taladro de Diamante)
    g.ellipse(122.0, 93.0, 11.0, 5.5, tile::STONE);
    g.cave(122.0, 93.0, 8.0, 3.2, tile::STONE);
    g.secret(115, 91, 14, 4);
    for r in 84..88 {
        g.set(122, r, tile::CRYSTAL);
    }

    for (c, s) in surf.iter().enumerate() {
        g.w.surface_row[c] = *s as i16;
    }
    // Inside the trunk you see wood, not sky
    for c in 126..133 {
        g.w.surface_row[c] = 15;
    }

    // ------------------------------------------------------------------
    // 5. Santuarios, portal y guardián
    // ------------------------------------------------------------------
    g.shrine(44, 38, "ROOT VILLAGE", tile::STONE);
    g.shrine(176, 38, "CENTRAL ALTAR", tile::STONE);
    g.shrine(130, 6, "TREETOP", tile::ROOT);
    g.shrine(104, 55, "HERMIT'S GROTTO", tile::DIRT);
    g.shrine(128, 78, "CRYSTAL CAVERN", tile::DIRT);
    g.shrine(203, 100, "CRYSTAL DEPTHS", tile::STONE);
    g.shrine(340, 27, "EAST CLIFF", tile::GRASS);
    g.shrine(292, surf[292], "EAST WOODS", tile::GRASS);
    g.portal_at_shrine(1);
    // Desafío de Combate (3.7): tres oleadas de enemigos del reino
    g.brawl("CLIFF ARENA", 330, 27, &[EnemyKind::Mole, EnemyKind::Beetle, EnemyKind::Bat]);
    g.guardian(
        GuardianKind::KingMole,
        "DRILL KING MOLE",
        176,
        38,
        56.0,
        14,
    );

    // ------------------------------------------------------------------
    // 6. Habitantes, tienda y desafíos
    // ------------------------------------------------------------------
    g.npc(
        NpcKind::Elder,
        "GRANDPA ROOT",
        51,
        38,
        &[
            "Welcome to Root Village, Rumbo!",
            "Six fragments sleep below and above the ground.",
            "If all six shine, the King Mole will wake up.",
            "The Central Altar is east of the giant tree.",
            "Press ▲ near us to keep chatting.",
        ],
        &[],
    );
    g.npc(
        NpcKind::Merchant,
        "BARTER OWL",
        59,
        38,
        &["Hoo-hoo! ▲ to buy with your orbs."],
        &[
            (ShopKind::TreasureMap, 25),
            (ShopKind::SeedPouch, 20),
            (ShopKind::OrbMagnet, 40),
            (ShopKind::HeartContainer, 55),
            (ShopKind::DashTurbo, 70),
        ],
    );
    g.npc(
        NpcKind::Kid,
        "PIPA",
        67,
        38,
        &[
            "The giant tree touches the clouds!",
            "The village well sounds hollow... stomp it!",
            "Cracks break with a Dash or a Slam.",
            "At night, firefly stairs light up.",
        ],
        &[],
    );
    let gruta_floor = g.floor_below(98, 53);
    g.npc(
        NpcKind::Sage,
        "HERMIT",
        98,
        gruta_floor,
        &[
            "Gray stone only gives way to the Diamond Drill.",
            "You'll find it among the crystals, further down.",
            "Under that cavern there's a sealed vault...",
            "The underground lake hides a fragment.",
        ],
        &[],
    );
    g.decor(DecorKind::Sign, 40, 38);
    g.decor(DecorKind::Lamp, 47, 38);
    g.decor(DecorKind::HouseA, 54, 38);
    g.decor(DecorKind::Tent, 60, 38);
    g.decor(DecorKind::HouseB, 70, 38);
    g.decor(DecorKind::Lamp, 64, 38);
    g.decor(DecorKind::Barrel, 73, 38);
    g.decor(DecorKind::Fence, 78, 38);
    g.decor(DecorKind::Flowers, 49, 38);
    g.decor(DecorKind::Flowers, 66, 38);
    g.decor(DecorKind::Pillar, 169, 38);
    g.decor(DecorKind::Pillar, 183, 38);
    g.decor(DecorKind::Statue, 172, 38);
    for (k, c) in [
        (DecorKind::Pillar, 216),
        (DecorKind::Pillar, 198),
        (DecorKind::Rock, 228),
        (DecorKind::Statue, 254),
        (DecorKind::BigTree, 262),
        (DecorKind::Bush, 266),
        (DecorKind::BigTree, 288),
        (DecorKind::Bush, 297),
        (DecorKind::BigTree, 306),
        (DecorKind::Bush, 314),
        (DecorKind::Flowers, 18),
        (DecorKind::Bush, 8),
        (DecorKind::BigTree, 152),
        (DecorKind::Flowers, 160),
        (DecorKind::Rock, 345),
        (DecorKind::Bush, 360),
        (DecorKind::Tent, 108),
    ] {
        g.decor(k, c, surf[c as usize]);
    }

    let meadow = |c: i32| surf[c as usize];
    g.trial(
        "MEADOW RACE",
        28,
        meadow(28),
        &[
            (14, meadow(14) - 3),
            (20, meadow(20) - 6),
            (36, meadow(36) - 2),
            (50, 35),
            (62, 35),
            (78, 34),
            (85, meadow(85) - 6),
            (95, meadow(95) - 6),
            (103, meadow(103) - 3),
            (112, meadow(112) - 3),
        ],
        30,
    );
    g.trial(
        "TREE CLIMB",
        116,
        meadow(116),
        &[
            (124, meadow(124) - 3),
            (126, 30),
            (126, 22),
            (132, 17),
            (120, 12),
            (138, 8),
            (130, 3),
        ],
        32,
    );

    // ------------------------------------------------------------------
    // 7. Objetivos, mejoras, cofres y tesoros
    // ------------------------------------------------------------------
    g.fragment(30, 55, "West Cave");
    g.fragment(136, 3, "Top of the Giant Tree");
    g.fragment(246, 37, "Secret Room of the Ruins");
    g.fragment(236, 77, "Bottom of the Underground Lake");
    g.fragment(165, 71, "Crystal Cavern Ledge");
    g.fragment(357, 10, "Cliff Island");

    g.pickup(PickupKind::UpDoubleJump, 152, 57, 0);
    g.pickup(PickupKind::UpDiamondDrill, 150, 76, 0);

    g.pickup(PickupKind::Relic, 369, 4, 0);
    g.pickup(PickupKind::Relic, 122, 94, 0);
    g.pickup(PickupKind::Relic, 318, 75, 0);

    g.chest(99, 26, ChestLoot::Orbs(15), false);
    g.chest(244, 39, ChestLoot::HeartContainer, true);
    g.chest(252, 58, ChestLoot::Orbs(12), false);
    g.chest(275, surf[275] + 4, ChestLoot::Seeds(4), false);
    g.chest(118, 95, ChestLoot::Orbs(30), true);
    g.chest(220, 19, ChestLoot::Orbs(18), false);
    g.chest(345, 77, ChestLoot::HeartContainer, true);
    g.chest(80, 51, ChestLoot::Orbs(14), true);
    g.chest(63, 15, ChestLoot::Orbs(20), false);
    g.secret(74, 48, 12, 4);

    // Orbes guía y premios
    g.orb_arc(8, meadow(10) - 2, 9, 3.0);
    g.orb_arc(40, 36, 10, 1.5);
    g.orbs(86, 29, 6, 1, 0);
    g.orbs(97, 24, 5, 1, 0);
    g.orb_arc(150, meadow(150) - 2, 12, 4.0);
    g.orbs(169, 35, 14, 1, 0);
    g.orb_arc(256, meadow(256) - 2, 10, 3.0);
    g.orbs(270, meadow(272) + 2, 10, 1, 0);
    g.orb_arc(300, meadow(300) - 2, 14, 4.0);
    g.orbs(330, 25, 8, 2, 0);
    g.orbs(20, 55, 6, 2, 0);
    g.orbs(60, 55, 6, 2, 0);
    g.orbs(186, 55, 8, 2, 0);
    g.orbs(282, 54, 8, 2, 0);
    g.orbs(120, 76, 12, 3, 0);
    g.orbs(216, 72, 10, 4, 0);
    // (none over the trunk: saves keep the orbs by index)
    g.orbs(118, 13, 3, 4, 0);
    g.orbs(134, 13, 4, 4, 0);
    g.orbs(124, 9, 6, 3, 0);
    g.orbs(28, 26, 6, 4, -1);
    g.pickup(PickupKind::BigOrb, 64, 14, 0);
    g.pickup(PickupKind::BigOrb, 207, 23, 0);
    g.pickup(PickupKind::BigOrb, 228, 78, 0);
    g.pickup(PickupKind::BigOrb, 297, 67, 0);
    g.pickup(PickupKind::BigOrb, 340, 79, 0);
    g.pickup(PickupKind::BigOrb, 210, 98, 0);
    g.pickup(PickupKind::BigOrb, 370, 25, 0);

    for c in [48, 110, 178, 262, 336] {
        g.pickup(PickupKind::Heart, c, surf[c as usize] - 1, 420);
    }
    g.pickup(PickupKind::Heart, 108, 54, 420);
    g.pickup(PickupKind::Heart, 132, 77, 420);
    for c in [42, 118, 196, 290, 350] {
        g.pickup(PickupKind::Seed, c, surf[c as usize] - 1, 300);
    }
    g.pickup(PickupKind::Seed, 100, 54, 300);
    g.pickup(PickupKind::Seed, 206, 98, 300);

    // Girasoles impulsores
    for c in [14, 112, 160, 258, 312] {
        g.sunflower(c, surf[c as usize]);
    }

    // ------------------------------------------------------------------
    // 8. Enemigos
    // ------------------------------------------------------------------
    for (c, dir) in [
        (20, 1.0),
        (90, -1.0),
        (112, 1.0),
        (158, -1.0),
        (196, 1.0),
        (262, -1.0),
        (306, 1.0),
    ] {
        g.enemy(EnemyKind::Mole, c, surf[c as usize], dir);
    }
    for (c, dir) in [(150, 1.0), (230, -1.0), (290, 1.0), (338, -1.0), (362, 1.0)] {
        g.enemy(EnemyKind::Beetle, c, surf[c as usize], dir);
    }
    for (c, r) in [
        (30, 54),
        (196, 54),
        (245, 56),
        (342, 56),
        (140, 74),
        (160, 74),
    ] {
        g.walker(EnemyKind::Mole, c, r, -1.0);
    }
    g.walker(EnemyKind::Beetle, 92, 53, 1.0);
    g.walker(EnemyKind::Beetle, 210, 97, -1.0);
    for (c, r) in [
        (66, 56),
        (108, 52),
        (152, 55),
        (200, 53),
        (286, 53),
        (130, 70),
        (150, 70),
        (230, 72),
        (206, 96),
    ] {
        g.bat(c, r);
    }
    for (c, r) in [
        (40, 26),
        (80, 22),
        (150, 20),
        (230, 22),
        (300, 18),
        (350, 16),
        (60, 12),
    ] {
        g.enemy(EnemyKind::Shade, c, r, 1.0);
    }

    // ------------------------------------------------------------------
    // 9. Misión de Pipa y consejos de construcción
    // ------------------------------------------------------------------
    g.w.npcs[0]
        .lines
        .push("What you drill turns into blocks: press the block button to build.");
    g.w.npcs[2]
        .lines
        .push("I can make stairs with dirt blocks!");
    g.quest(
        2,
        "PIPA'S BALL",
        135,
        77,
        "PIPA: I lost my red ball in the Crystal Cavern, under the tree! Can you bring it to me?",
        "PIPA: My ball is in the Crystal Cavern. Go down the well next to the giant tree.",
        "PIPA: My ball! You're the best!",
    );
    g.pickup(PickupKind::BigOrb, 140, 76, 0);
    // ------------------------------------------------------------------
    // Ronda 5: Plantas Mordisco y lugares de pesca (estanque y lago)
    // ------------------------------------------------------------------
    for (c, dir) in [(105, 1.0), (186, -1.0), (256, 1.0), (325, 1.0)] {
        g.enemy(EnemyKind::Chomper, c, surf[c as usize], dir);
    }
    g.fishing_spot(266, 41, 1);
    for c in 215..219 {
        g.set(c, 74, tile::PLANK);
    }
    g.fishing_spot(217, 74, 1);

    // ------------------------------------------------------------------
    // 3.9: Enredadera Relámpago en el corazón de la copa del Árbol Gigante,
    // sobre el tronco. Va al final para no mover los índices de los objetos
    // en las partidas guardadas.
    // ------------------------------------------------------------------
    g.pickup(PickupKind::UpVineBurst, 129, 11, 0);

    g.finish(0)
}
