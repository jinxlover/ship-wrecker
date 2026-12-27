//! Pilgrimage of the Last Ember: 240 metres of the Keepers' last great pilgrim ship. The plan, the routes and the story
//! are in docs/ships/pilgrimage-giant.md; the letters below are its map.
use super::kit::*;
use super::super::*;

const FLOORS: [f32; 7] = [9.0, 6.0, 3.0, 0.0, -3.0, -6.0, -9.0];
const NAMES: [(usize, &str); 7] = [(0, "Bow watch"), (4, "Berths"), (12, "Long table"), (15, "Chapel"), (19, "Boat hall"), (26, "Stokers' deck"), (31, "Engine house")];
//  a anchors  b family berths  c children  d dry store  e power  f door gear  g galley  h singers  i wall of names
//  j charts  k workshop  l lamp room  m gauges  n nets and rope  o stokers' mess  p pumps  q sick bay  s linen
//  t trunks  u stokers' bunks  v bow watch  w wash room  x water  y young people's bunks  z moulds
//  C chapel  H boat hall  K stokers' hall  M engine hall  T long table
const PLAN: [&str; 7] = [
"|    |        |   |    |       |     |   |
 |    | ^    ^ | ^ |    |  ^    | ^   |   |
 | ...|........|...|....|.......|.....|.  |
 |    |        |   |    |  ^    |    ^|   |
 |    |        |   |    |       |     |   |",
"|    |wbbbbbbw|sss|hhhh|nnnnkkk|uuuuu|   |
 |vvvv|b^bbbb^b|s^s|hhhh|nn^kkkk|u^uuu|mm |
 |vv..|........|...|....|.......|.....|.. |
 |vvvv|bbbqqqbb|iii|hhhh|tt^tttt|oooo^|mm |
 |    |wbbqqqbw|iii|hhhh|ttttttt|ooooo|   |",
"|    |cccbbbbw|ggg|....|kkkknnn|lllll|   |
 |aaaa|c^cbbb^b|g^g|CCCC|kk^knnn|l^lll|mm |
 |a...|........|...|CCCC|.......|.....|.. |
 |aaaa|yyyyyybb|TTT|CCCC|ss^ssss|pppp^|mm |
 |    |yyyyyybw|TTT|....|sssssss|ppppp|   |",
"|    |bbbbbbbw|ggg|....|HHHHHHH|^zzzz|   |
 |jjjj|b^bbbb^b|g^g|CCCC|HHHHHHH|KKKKK|MM |
 |....|........|...|CCCC|HHHHHHH|KKKKK|MM |
 |jjjj|yyqqbbbb|TTT|CCCC|HHHHHHH|KKKKK|MM |
 |    |yyqqbbbw|TTT|....|HHHHHHH|eeeee|   |",
"|    |ssstttts|ddd|....|HHHHHHH|^zzzz|   |
 |aaaa|s^tttt^s|d^d|CCCC|HHHHHHH|KKKKK|MM |
 |....|........|...|CCCC|HHHHHHH|KKKKK|MM |
 |aaaa|ssttttss|ddd|CCCC|HHHHHHH|KKKKK|MM |
 |    |ssttttss|ddd|....|HHHHHHH|eeeee|   |",
"|    |        |ddd|....|HHHHHHH|^zzzz|   |
 |    |x^xxxx^x|d^d|CCCC|HHHHHHH|KKKKK|MM |
 | ...|........|...|CCCC|HHHHHHH|KKKKK|MM |
 |    |xxxxxxxx|ddd|CCCC|HHHHHHH|KKKKK|MM |
 |    |        |ddd|....|HHHHHHH|ppppp|   |",
"|    |        |   |    |       |     |   |
 |    |p^p  p^p| ^p|pppp|ff   ff|fff  |   |
 |    |........|...|....|.......|.....|^  |
 |    |p      p|  p|pppp|ff   ff|fff  |   |
 |    |        |   |    |       |     |   |",
];

struct Ink { black: V3, ivory: V3, oxide: V3, grey: V3, gold: V3, steel: V3, green: V3, wood: V3, red: V3, blue: V3, cloth: V3 }

pub fn build(b: Builder) -> Ship {
    let k = Ink { black: c(0x23272e), ivory: c(0xc2baa6), oxide: c(0x6d2f27), grey: c(0x646b72), gold: c(0xa9843f), steel: c(0x8f959b), green: c(0x31493f), wood: c(0x6b4128), red: c(0xa33a2a), blue: c(0x2f6fb0), cloth: c(0x4a5560) };
    // high sides that lean in to a narrow bottom, each long side in several plates
    let corner = [(0.7f32, 1.0f32), (1.0, 0.72), (1.0, -0.35), (0.4, -1.0), (-0.4, -1.0), (-1.0, -0.35), (-1.0, 0.72), (-0.7, 1.0)];
    let mut o: Outline = vec![];
    for (i, n) in [1, 3, 2, 2, 2, 3, 1, 4].into_iter().enumerate() { let (p, q) = (corner[i], corner[(i + 1) % 8]); for m in 0..n { let t = m as f32 / n as f32; o.push((mix(p.0, q.0, t), mix(p.1, q.1, t))); } }
    let (hw, hh, z0) = (12.0, 11.0, -102.0);
    let mut t = Kit::new(b, o, hw, hh, z0, &FLOORS, &PLAN, &NAMES);
    let segs = t.segs;

    // ---- hull: three short stretches of bow, the long body, and the stern drawn in ----
    let mut st = vec![Station(-120.0, hw * 0.52, hh * 0.6, 2.2), Station(-114.0, hw * 0.74, hh * 0.79, 1.2), Station(-108.0, hw * 0.91, hh * 0.93, 0.4)];
    let first = st.len();
    st.extend((0..=segs).map(|f| Station(z0 + f as f32 * SEG, hw, hh, 0.0)));
    let end = z0 + segs as f32 * SEG;
    st.push(Station(end + 6.0, hw * 0.86, hh * 0.86, 0.4));
    let sk = t.hull(&st, 3, k.grey, |s, i| {
        let s = s as i32 - first as i32;
        let p = |name, tint, label| Some(Skin { label, ..skin(name, tint).unwrap() });
        match (s, i) {
            // the mouth of the boat hall: its two after doors are shut
            (20..=22, 2 | 3) => None,
            (23..=24, 2 | 3) => p("Boat door", k.oxide, "KEEP CLEAR"),
            // plates the yard took off on arrival: a way into the loft, the bow, the lower deck and the engine house
            (3, 14) | (0, 11) | (9, 9) | (32, 12) => None,
            // tall windows on both sides of the chapel, and a row over the long table
            (15..=18, 1 | 2 | 11 | 12) => glazed("Chapel window"),
            (12..=14, 1 | 2) => glazed("Table window"),
            (5 | 7, 2) => p("Side plate", k.black, "PILGRIMAGE"),
            (6 | 8, 2) => p("Side plate", k.black, "LAST EMBER"),
            (7, 11) => p("Side plate", k.black, "PILGRIMAGE"),
            (10, 11) => p("Side plate", k.black, "LAST EMBER"),
            (_, 1..=3 | 10..=12) => skin("Side plate", k.black),
            (_, 4..=9) => skin(if (6..=7).contains(&i) { "Belly plate" } else { "Bilge plate" }, k.oxide),
            (_, 14..=17) => skin("Roof plate", k.ivory),
            _ => skin("Shoulder plate", k.ivory),
        }
    });

    // ---- keel: two long beams under each section, one of them held by the yard ----
    for (n, (s0, _)) in NAMES.iter().enumerate() {
        let s1 = NAMES.get(n + 1).map_or(segs, |x| x.0);
        for (m, s) in (*s0..s1).step_by(2).enumerate() {
            t.enter(s);
            let (a, e) = (t.z(s), t.z((s + 2).min(s1)));
            let q = t.b.bx("Keel beam", Style::Beam, Bay::Press, Mat::Paint, k.black, v(0.0, -hh - 0.27, (a + e) * 0.5), v(0.4, 0.26, (e - a) * 0.5 - 0.02));
            if m == (s1 - s0) / 4 { t.b.parts[q].anchor = true; }
            for x in s..(s + 2).min(s1) { if let Some(p) = sk[x + first][6] { t.b.join(q, p, v(1.2, -hh - 0.3, t.z(x) + 3.0)); } }
        }
    }

    t.decks(first, &|t: &Kit, c: Cell| paint(&k, t.of(c), c));
    ends(&mut t, &k, &sk, first);
    furnish(&mut t, &k);
    boats(&mut t, &k);
    chapel(&mut t, &k);
    stokers(&mut t, &k);
    outside(&mut t, &k, &sk, first);
    doors(&mut t, &k);
    lights(&mut t);
    let mut s = t.b.finish(4, v(46.0, 7.0, 40.0));
    for p in &mut s.parts { p.value *= WORTH; }
    s
}
/// How much more the giant is worth than the ship's own present size.
const WORTH: f32 = 6.0;

/// Wall and floor paint, by what a room is for.
fn paint(k: &Ink, kind: u8, c: Cell) -> (V3, V3) {
    let floor = k.grey;
    match kind {
        b'b' => ([k.ivory, k.green, k.ivory, c2(0x7b5a44)][(c.seg / 2 + c.deck) % 4], k.wood),
        b'c' => (c2(0xc79a4b), c2(0x6f7f63)),
        b'y' => (c2(0x55707a), k.wood),
        b'C' | b'h' => (c2(0x3a2a26), k.wood),
        b'T' | b'g' => (c2(0xb9a582), k.wood),
        b'i' => (c2(0x3f3b38), floor),
        b'w' | b'q' => (c2(0xa9b8b0), floor),
        b'K' | b'z' | b'M' | b'm' => (c2(0x4b4644), c2(0x4d4a48)),
        b'e' => (k.green, floor),
        b'H' | b'k' | b'n' => (c2(0x57636b), floor),
        b'o' | b'u' => (c2(0x7a4a36), floor),
        _ => (k.ivory, floor),
    }
}
fn c2(h: u32) -> V3 { c(h) }

/// The plates that close the bow and the stern.
fn ends(t: &mut Kit, k: &Ink, sk: &[Vec<Option<usize>>], first: usize) {
    let _ = (sk, first);
    t.enter(0);
    let o = t.o.clone();
    let last = t.arcs.len() - 1;
    for (f, z, s, name) in [(0usize, -1.0f32, Station(-120.0, t.hw * 0.52, t.hh * 0.6, 2.2), "Bow plate"), (last, 1.0, Station(t.z(t.segs) + 6.0, t.hw * 0.86, t.hh * 0.86, 0.4), "Stern plate")] {
        if f > 0 { t.enter(t.segs - 1); }
        // in strips from deck to deck, port and starboard, so no plate is too big for a bay
        let ys: Vec<f32> = [-1.0f32, -0.62, -0.2, 0.22, 0.62, 1.0].to_vec();
        for w in ys.windows(2) { for x in [-1.0f32, 1.0] {
            let e = |u: f32| width(&o, u.clamp(-0.999, 0.999)) * s.1;
            let (y0, y1) = (s.3 + w[0] * s.2, s.3 + w[1] * s.2);
            let zf = s.0 + z * 0.24;
            let p = [v(0.0, y0, zf), v(x * e(w[0]), y0, zf), v(x * e(w[1]), y1, zf), v(0.0, y1, zf)];
            let q = t.b.panel(skin(name, k.black).unwrap(), p, Z * z, 0.14, 0.012);
            // each plate sits on the frame behind it
            let m = v(x * (e((w[0] + w[1]) * 0.5) - 0.3), (y0 + y1) * 0.5, zf);
            let a = *t.arcs[f].iter().min_by(|&&a, &&b| t.b.parts[a].sdf(m).0.total_cmp(&t.b.parts[b].sdf(m).0)).unwrap();
            t.b.join(q, a, m + v(x * 0.8, 0.0, z * 0.3));
            if x > 0.0 { let q0 = q - 1; t.b.join_as(q, q0, v(0.0, (y0 + y1) * 0.5, zf + z * 0.4), Kind::Weld, Line::None); }
        } }
    }
}

/// Fill the rooms, each for what it is for.
fn furnish(t: &mut Kit, k: &Ink) {
    let spaces = t.spaces.clone();
    let (ws, va) = (Bay::Workshop, Bay::Vault);
    for s in &spaces { for (n, &c) in s.cells.iter().enumerate() {
        if c.deck == 0 { continue; }
        let r = (c.seg * 7 + c.lane * 3 + c.deck * 5) % 6;
        // things stand on the side away from the passage
        let out = if c.lane < 2 { -1.0 } else { 1.0 };
        let w = if n % 2 == 0 { 1.0f32 } else { -1.0 };
        let mut put = |name, style, bay, mat, tint, u: f32, z: f32, up: f32, h: V3| t.put(c, name, style, bay, mat, tint, u, z, up, h);
        match s.kind {
            b'b' => {
                put("Family bunk", Style::Bunk, ws, Mat::Dark, k.green, out, -1.0, 0.0, v(0.5, 0.4, 1.0));
                put("Family bunk", Style::Bunk, ws, Mat::Dark, k.green, out, 1.0, 0.0, v(0.5, 0.4, 1.0));
                if r % 2 == 0 { put("Clothes locker", Style::Locker, va, Mat::Wood, k.wood, -out, -1.0, 0.0, v(0.32, 0.9, 0.45)); }
                if r % 3 == 0 { put("Travel trunk", Style::Crate, va, Mat::Wood, k.green, -out, 1.0, 0.0, v(0.36, 0.3, 0.5)); }
            }
            b'c' => {
                put("Small bunk", Style::Bunk, ws, Mat::Dark, c2(0xb0643a), out, -1.0, 0.0, v(0.38, 0.28, 0.72));
                put("Small bunk", Style::Bunk, ws, Mat::Dark, c2(0x4c7a78), out, 1.0, 0.0, v(0.38, 0.28, 0.72));
                if n % 3 == 1 { put("Low table", Style::Table, ws, Mat::Wood, k.wood, 0.0, 0.0, 0.0, v(0.6, 0.24, 0.6)); }
                if n % 3 == 2 { put("Toy chest", Style::Crate, va, Mat::Wood, k.gold, -out, 1.0, 0.0, v(0.32, 0.25, 0.5)); }
            }
            b'y' => {
                for z in [-1.0, 1.0] { put("Stripped bunk", Style::Tray, ws, Mat::Dark, k.cloth, out, z, 0.0, v(0.5, 0.2, 1.0)); }
                put("Empty locker", Style::Locker, ws, Mat::Dark, k.cloth, -out, w, 0.0, v(0.32, 0.9, 0.45));
            }
            b'w' => { put("Wash trough", Style::Tray, ws, Mat::Steel, k.steel, out, 0.0, 0.0, v(0.35, 0.42, 1.4)); put("Water heater", Style::Battery, ws, Mat::Dark, k.steel, -out, 1.0, 0.0, v(0.35, 0.8, 0.4)); }
            b'q' => { put("Sick bed", Style::Bunk, ws, Mat::Dark, k.ivory, out, w * 0.9, 0.0, v(0.45, 0.42, 1.0)); if n % 2 == 0 { put("Medicine locker", Style::Locker, va, Mat::Paint, k.ivory, -out, 1.0, 0.0, v(0.3, 0.9, 0.5)); } }
            b'g' => {
                if n % 2 == 0 { put("Galley range", Style::Console, ws, Mat::Steel, k.steel, out, 0.0, 0.0, v(0.45, 0.5, 1.3)); } else { put("Bread oven", Style::Battery, ws, Mat::Dark, k.oxide, out, 0.6, 0.0, v(0.6, 0.85, 0.7)); }
                if r % 2 == 0 { put("Pot locker", Style::Locker, va, Mat::Copper, k.gold, -out, -1.0, 0.0, v(0.3, 0.9, 0.5)); }
            }
            b'd' => { let empty = r % 3 != 0; for z in [-1.0f32, 1.0] { put(if empty { "Empty grain bin" } else { "Grain bin" }, if empty { Style::Tray } else { Style::Crate }, if empty { ws } else { va }, Mat::Paint, k.gold, out, z, 0.0, v(0.8, 0.7, 0.9)); } }
            b's' => { put("Linen locker", Style::Locker, ws, Mat::Dark, k.ivory, out, w, 0.0, v(0.35, 0.95, 0.9)); if r % 2 == 0 { put("Blanket bale", Style::Crate, va, Mat::Wood, k.cloth, out, -w, 0.0, v(0.45, 0.35, 0.6)); } }
            b'i' => { put("Wall of names", Style::Gauge, va, Mat::Copper, k.gold, out, 0.0, 0.0, v(0.08, 1.1, 1.7)); }
            b'j' => { if n % 2 == 0 { put("Chart table", Style::Table, ws, Mat::Wood, k.wood, 0.3 * out, 0.0, 0.0, v(0.7, 0.45, 1.0)); } else { put("Voyage logs", Style::Locker, va, Mat::Wood, k.wood, out, w, 0.0, v(0.35, 1.0, 0.9)); } }
            b'h' => { put("Singers' bench", Style::Seat, ws, Mat::Wood, k.wood, 0.2 * out, -0.6, 0.0, v(0.8, 0.45, 0.4)); put("Singers' bench", Style::Seat, ws, Mat::Wood, k.wood, 0.2 * out, 0.6, 0.0, v(0.8, 0.45, 0.4)); if n == 1 { put("Choir organ", Style::Organ, va, Mat::Wood, k.wood, out, 0.0, 0.0, v(0.5, 1.2, 1.0)); } }
            b'n' => { put("Rope reel", Style::Winch, ws, Mat::Steel, k.steel, out * 0.8, w * 0.8, 0.0, v(0.6, 0.5, 0.6)); if r % 2 == 0 { put("Net crate", Style::Crate, va, Mat::Paint, k.green, -out, -w, 0.0, v(0.5, 0.4, 0.6)); } }
            b'k' => { put("Work bench", Style::Table, ws, Mat::Steel, k.steel, out, w * 0.6, 0.0, v(0.4, 0.45, 1.1)); if r % 2 == 0 { put("Tool crate", Style::Crate, va, Mat::Paint, k.red, -out, -1.0, 0.0, v(0.4, 0.35, 0.5)); } else { put("Boat spares", Style::Crate, va, Mat::Paint, k.oxide, -out, 1.0, 0.0, v(0.5, 0.5, 0.7)); } }
            b't' => { for (z, u) in [(-1.0f32, out), (0.0, out), (1.0, out)] { put("Travel trunk", Style::Crate, va, Mat::Wood, [k.wood, k.green, k.oxide][(r + (z + 1.0) as usize) % 3], u, z, 0.0, v(0.55, 0.36, 0.5)); } }
            b'l' => { put("Lamp rack", Style::Locker, va, Mat::Copper, k.gold, out, w, 0.0, v(0.35, 0.9, 0.8)); if n % 2 == 0 { put("Oil drum", Style::Crate, ws, Mat::Paint, k.oxide, -out, -w, 0.0, v(0.35, 0.5, 0.35)); } }
            b'o' => { if n % 2 == 0 { put("Mess table", Style::Table, ws, Mat::Wood, k.wood, 0.2, 0.0, 0.0, v(0.5, 0.42, 1.2)); } else { put("Mess bench", Style::Seat, ws, Mat::Wood, k.wood, out, 0.0, 0.0, v(0.35, 0.42, 1.0)); } }
            b'u' => { for z in [-1.0, 1.0] { put("Stoker's bunk", Style::Bunk, ws, Mat::Dark, k.oxide, out, z, 0.0, v(0.45, 0.4, 1.0)); } if n % 2 == 1 { put("Coat locker", Style::Locker, ws, Mat::Dark, k.cloth, -out, w, 0.0, v(0.3, 0.9, 0.5)); } }
            b'v' if c.seg == 0 => { put("Helm console", Style::Console, va, Mat::Dark, k.black, 0.0, -1.0, 0.0, v(if c.lane == 2 { 0.9 } else { 1.6 }, 0.5, 0.4)); if c.lane == 2 { put("Helm seat", Style::Seat, ws, Mat::Dark, k.oxide, 0.0, 0.1, 0.0, v(0.32, 0.45, 0.32)); } }
            b'v' if c.lane != 2 => { put("Watch bench", Style::Seat, ws, Mat::Wood, k.wood, out, 0.0, 0.0, v(0.4, 0.42, 1.0)); if r % 2 == 0 { put("Star clock", Style::Gauge, va, Mat::Copper, k.gold, out, 1.0, 0.0, v(0.4, 0.7, 0.3)); } }
            b'a' if c.lane != 2 => { if n % 2 == 0 { put("Anchor winch", Style::Winch, ws, Mat::Steel, k.steel, 0.4 * out, 0.0, 0.0, v(1.1, 0.7, 0.8)); } else { put("Chain locker", Style::Battery, ws, Mat::Dark, k.grey, out, 0.0, 0.0, v(0.8, 0.8, 1.2)); } }
            b'e' => { put("Switch locker", Style::Locker, ws, Mat::Dark, k.green, out, w, 0.0, v(0.35, 1.0, 0.9)); }
            b'z' => { put("Ingot mould", Style::Tray, ws, Mat::Steel, k.steel, out * 0.6, w * 0.6, 0.0, v(0.7, 0.3, 1.0)); if r % 2 == 0 { put("Ingot stack", Style::Crate, va, Mat::Copper, k.gold, -out, -w, 0.0, v(0.4, 0.3, 0.6)); } }
            b'p' => { if r % 2 == 0 { put("Bilge pump", Style::Pump, ws, Mat::Paint, k.blue, out * 0.8, 0.0, 0.0, v(0.5, 0.5, 0.6)); } else { put("Cooling tank", Style::Battery, ws, Mat::Dark, k.steel, out, 0.0, 0.0, v(0.6, 0.8, 1.2)); } }
            b'x' => { put("Water tank", Style::Battery, ws, Mat::Dark, k.blue, out * 0.8, 0.0, 0.0, v(1.1, 0.95, 1.9)); }
            b'f' => { put("Door engine", Style::Pump, ws, Mat::Paint, k.oxide, out * 0.6, 0.0, 0.0, v(0.7, 0.6, 1.1)); }
            b'm' => { put("Gauge board", Style::Console, va, Mat::Dark, k.black, out, 0.0, 0.0, v(0.4, 0.6, 1.4)); }
            _ => {}
        }
    } }
    // the long table itself, down the middle of its hall, with benches on both sides
    for s in 12..15 { for (x, name, style, h) in [(5.9f32, "Long table", Style::Table, v(0.65, 0.42, 2.8)), (4.5, "Long bench", Style::Seat, v(0.25, 0.24, 2.6)), (7.3, "Long bench", Style::Seat, v(0.25, 0.24, 2.6))] {
        let z = t.z(s) + 3.0;
        t.enter(s);
        // the table stands over the wall line between two floor plates
        let lane = if x < 6.0 { 3 } else { 4 };
        let Some(&f) = t.tiles.get(&(3, s, lane)) else { continue };
        let q = t.b.bx(name, style, Bay::Workshop, Mat::Wood, k.wood, v(x, h.y + 0.002, z), h);
        t.b.join(q, f, v(x - 1.4, 0.3, z));
    } }
}

/// The boat hall: five cradles, three pilgrim boats still in them, each held by its clamps.
fn boats(t: &mut Kit, k: &Ink) {
    let y = FLOORS[5];
    for (n, z) in [17.5f32, 26.0, 34.5, 43.0, 50.0].into_iter().enumerate() {
        let s = ((z - t.z0) / SEG) as usize;
        t.enter(s);
        let x = if n % 2 == 0 { -2.6 } else { 2.6 };
        let lane = if n % 2 == 0 { 1 } else { 3 };
        let Some(&f) = t.tiles.get(&(5, s, lane)) else { continue };
        let kr = t.b.part("Boat cradle", Style::Truss, Bay::Press, Mat::Steel, k.grey, vec![Prim::new(Form::Box, v(0.3, 0.3, 1.5)).at(v(-0.0, 0.0, 0.0), QI), Prim::new(Form::Box, v(1.6, 0.2, 0.25)).at(v(0.0, 0.1, 0.0), QI)], v(x, y + 0.302, z), QI);
        t.b.join(kr, f, v(x + 0.9, y + 0.2, z + 1.0));
        if n == 1 || n == 3 { continue; }
        // a Mudlark stands on its keel across the hall
        let boat = super::super::mudlark::build(Builder::new(0));
        let low = -1.38 - 0.26;
        let (a, e) = t.stow(boat, v(x, y + 0.302 + 0.3 - low - 0.0, z), Q::axis(Y, std::f32::consts::FRAC_PI_2));
        let keel = (a..e).find(|&i| t.b.parts[i].name == "Keel beam").unwrap();
        t.b.join_as(keel, kr, v(x + 0.6, y + 0.7, z + 0.6), Kind::Clamp, Line::None);
    }
}

/// The ember in its hearth at the foot of the chapel, with its feed, its cooling and the steps around it.
fn chapel(t: &mut Kit, k: &Ink) {
    let (y, z) = (FLOORS[5], 0.0f32);
    t.enter(16);
    let er = 1.25f32;
    let Some(&f) = t.tiles.get(&(5, 17, 2)) else { return };
    let z = z + 1.6;
    let base = v(0.0, y + 0.36, z);
    let ec = v(0.0, y + 0.8 + er, z);
    let mut cr = vec![Prim::new(Form::Cone(1.15, 1.0), v(1.15, 1.15, 0.35)).at(ZERO, Q::frame(Y, Z))];
    let arms: Vec<V3> = [60.0f32, 180.0, 300.0].iter().map(|a| v(a.to_radians().sin(), 0.0, a.to_radians().cos())).collect();
    for d in &arms { cr.push(Prim::new(Form::Box, v(0.24, 1.15, 0.14)).at(*d * (er + 0.16) + Y * 0.75, Q::axes(v(d.z, 0.0, -d.x), Y, *d))); }
    let cradle = t.b.part("Ember hearth", Style::Cradle, Bay::Workshop, Mat::Dark, k.black, cr, base, QI);
    for x in [-0.8f32, 0.8] { t.b.join(cradle, f, v(x, y + 0.2, z + 1.8)); }
    let ember = t.b.ball("Ember", Style::Ember, Bay::Vault, Mat::Glow, c(0xff7a2a), ec, v(er, er, er));
    t.b.role(ember, Role::Ember);
    t.b.parts[ember].value *= 5.0;
    for d in &arms { t.b.join_as(ember, cradle, ec + *d * (er + 0.12) + Y * 1.2, Kind::Latch, Line::None); }
    // feed and cooling come along the floor from the wall behind
    let c17 = Cell { deck: 5, lane: 2, seg: 18 };
    let feed = t.put(c17, "Ember feed", Style::Valve, Bay::Workshop, Mat::Paint, k.red, 0.8, 0.4, 0.0, v(0.28, 0.5, 0.2)).unwrap();
    t.b.role(feed, Role::Feed);
    let p = t.b.parts[feed].pos;
    let fp = t.b.run("Feed pipe", Role::Plain, &[p + v(0.0, -0.2, -0.22), v(p.x, y + 0.3, z + 2.2), v(0.45, y + 0.3, z + 1.1)], 0.1, k.gold);
    t.b.join_as(fp, feed, p + v(0.3, 0.3, -0.4), Kind::Collar, Line::None);
    t.b.join_as(fp, cradle, v(0.5, y + 0.9, z + 1.4), Kind::Collar, Line::None);
    let pump = t.put(c17, "Coolant pump", Style::Pump, Bay::Workshop, Mat::Paint, k.blue, -0.9, -0.2, 0.0, v(0.4, 0.5, 0.5)).unwrap();
    t.b.role(pump, Role::Coolant);
    let p = t.b.parts[pump].pos;
    let l = t.b.run("Coolant line", Role::Plain, &[p + v(0.0, -0.2, -0.52), v(p.x, y + 0.3, z + 2.0), v(-0.5, y + 0.3, z + 1.1)], 0.12, c(0x4f86b8));
    t.b.join_as(l, pump, p + v(0.1, 0.5, -0.6), Kind::Collar, Line::Coolant);
    t.b.join_as(l, cradle, v(-0.6, y + 0.9, z + 1.4), Kind::Collar, Line::Coolant);
    // pews face the hearth from both ends
    for (s, l) in [(15usize, 1usize), (15, 3), (16, 1), (16, 3), (18, 1), (18, 3)] {
        for w in [-0.7f32, 0.0, 0.7] { t.put(Cell { deck: 5, lane: l, seg: s }, "Pew", Style::Seat, Bay::Workshop, Mat::Wood, k.wood, 0.0, w, 0.0, v(1.5, 0.45, 0.3)); }
    }
}

/// The stokers' hall: two crucibles on their stands, the machines that fed the engines, and the power room beside it.
fn stokers(t: &mut Kit, k: &Ink) {
    let y = FLOORS[5];
    for (s, l) in [(26usize, 1usize), (28, 3), (29, 1)] {
        let cell = Cell { deck: 5, lane: l, seg: s };
        let Some((f, p)) = t.spot(cell, 0.0, 0.0, 0.0, v(1.4, 0.5, 1.4)) else { continue };
        let stand = t.b.part("Crucible stand", Style::Pylon, Bay::Press, Mat::Steel, k.grey, vec![Prim::new(Form::Box, v(1.4, 0.5, 1.4))], p, QI);
        t.b.join(stand, f, v(p.x + 2.0, y + 0.3, p.z));
        let pot = t.b.part("Crucible", Style::Spire, Bay::Workshop, Mat::Dark, k.black, vec![Prim::new(Form::Cone(0.9, 1.5), v(1.5, 1.5, 1.2))], p + v(0.0, 1.71, 0.0), Q::frame(Y, Z));
        t.b.join_as(pot, stand, p + v(1.6, 0.6, 0.0), Kind::Clamp, Line::None);
    }
    for (s, l) in [(27usize, 3usize), (28, 1), (30, 1), (30, 3)] { t.put(Cell { deck: 5, lane: l, seg: s }, "Heat exchanger", Style::Battery, Bay::Workshop, Mat::Dark, k.steel, 0.0, 0.0, 0.0, v(1.2, 1.1, 1.8)); }
    for (s, l) in [(31usize, 1usize), (31, 3), (32, 1), (32, 3)] { t.put(Cell { deck: 5, lane: l, seg: s }, "Engine governor", Style::Pump, Bay::Workshop, Mat::Paint, k.oxide, 0.0, 0.0, 0.0, v(1.1, 0.9, 1.6)); }
    // power: bank, breaker and four coils in a row, on the main deck beside the hall
    let at = |s: usize| Cell { deck: 3, lane: 4, seg: s };
    let mut last: Option<usize> = None;
    let mut wires = vec![];
    for (s, name, style, role, h) in [(26usize, "Battery bank", Style::Battery, Role::Source, v(0.5, 0.6, 0.8)), (27, "Breaker", Style::Breaker, Role::Breaker, v(0.4, 0.6, 0.2)), (28, "Engine coil", Style::Coil, Role::Coil, v(0.5, 0.5, 0.9)), (29, "Engine coil", Style::Coil, Role::Coil, v(0.5, 0.5, 0.9)), (30, "Engine coil", Style::Coil, Role::Coil, v(0.5, 0.5, 0.9))] {
        let i = if style == Style::Coil {
            let (f, p) = t.spot(at(s), -0.2, 0.0, 0.0, v(0.5, 0.95, 0.5)).unwrap();
            let i = t.b.rod(name, style, Bay::Workshop, Mat::Copper, c(0x9a5f3a), p - Y * 0.95, p + Y * 0.95, 0.5, 0.5);
            t.b.join(i, f, v(p.x + 1.0, 0.3, p.z));
            i
        } else { t.put(at(s), name, style, Bay::Workshop, Mat::Paint, if role == Role::Breaker { k.gold } else { k.green }, -0.2, 0.0, 0.0, h).unwrap() };
        t.b.role(i, role);
        if let Some(a) = last {
            let (p, q) = (t.b.parts[a].pos, t.b.parts[i].pos);
            let (pz, qz) = (t.b.parts[a].half.z.min(0.9), t.b.parts[i].half.z.min(0.9));
            let (pz, qz) = (if t.b.parts[a].role == Role::Coil { 0.5 } else { pz }, if role == Role::Coil { 0.5 } else { qz });
            let w = t.b.run("Power run", Role::Wire, &[v(p.x, 0.62, p.z + pz + 0.05), v(q.x, 0.62, q.z - qz - 0.05)], 0.08, c(0x1c1d20));
            t.b.join_as(w, a, v(p.x + 0.4, 0.9, p.z + pz + 0.1), Kind::Plug, Line::Power);
            t.b.join_as(w, i, v(q.x + 0.4, 0.9, q.z - qz - 0.1), Kind::Plug, Line::Power);
            wires.push(w);
        }
        last = Some(i);
    }
}

/// Engines, tanks, spires and the stem.
fn outside(t: &mut Kit, k: &Ink, sk: &[Vec<Option<usize>>], first: usize) {
    let hh = t.hh;
    // seven spires along the roof, the tallest over the chapel
    for (s, h) in [(5usize, 7.0f32), (9, 8.5), (13, 10.0), (16, 14.0), (20, 10.0), (24, 8.5), (28, 7.0)] {
        t.enter(s);
        let z = t.z(s) + 3.0;
        let w = 0.7 + h * 0.06;
        let Some(on) = sk[s + first][16] else { continue };
        let on2 = sk[s + first][15].unwrap_or(on);
        let q = t.b.bx("Spire base", Style::Pylon, Bay::Press, Mat::Paint, k.grey, v(0.0, hh + 0.41, z), v(w, 0.4, w));
        t.b.join(q, on, v(-w - 0.6, hh + 0.1, z));
        t.b.join(q, on2, v(w + 0.6, hh + 0.1, z));
        let (r, m) = (w * 0.9, h * 0.5);
        let ring = |r0: f32, r1: f32, a: f32, c: f32| Prim::new(Form::Cone(r0, r1), v(r0.max(r1), r0.max(r1), (c - a) * 0.5)).at(v(0.0, 0.0, (a + c) * 0.5 - m), QI);
        let s = t.b.part("Spire", Style::Spire, Bay::Workshop, Mat::Copper, k.gold, vec![ring(r, r * 0.8, 0.0, h * 0.2), Prim::new(Form::Box, v(r * 0.92, r * 0.92, h * 0.0125)).at(v(0.0, 0.0, h * 0.2125 - m), QI), ring(r * 0.76, 0.04, h * 0.225, h)], v(0.0, hh + 0.82 + m, z), Q::frame(Y, Z));
        t.b.join(s, q, v(w, hh + 1.2, z + w));
    }
    // the stem and its bow lantern
    t.enter(0);
    let stem = t.b.beam("Stem post", Style::Beam, Bay::Press, Mat::Paint, k.black, v(0.0, -3.9, -120.4), v(0.0, 9.0, -124.5), 0.35, 0.4);
    let plate = (0..t.b.parts.len()).filter(|&i| t.b.parts[i].name == "Bow plate").min_by(|&a, &b| t.b.parts[a].sdf(v(0.3, -3.0, -120.6)).0.total_cmp(&t.b.parts[b].sdf(v(0.3, -3.0, -120.6)).0)).unwrap();
    t.b.join(stem, plate, v(0.9, -3.4, -121.0));
    // four engines around the stern, each a mount, two blocks and a bell
    let end = t.z(t.segs);
    t.enter(t.segs - 1);
    let red = k.red;
    let mut blocks = vec![];
    for x in [-1.0f32, 1.0] { for (y, facet) in [(5.4f32, if x > 0.0 { 1usize } else { 12 }), (-1.9, if x > 0.0 { 3 } else { 10 })] {
        let Some(hull) = sk[t.segs - 1 + first][facet] else { continue };
        let py = t.b.bx("Engine pylon", Style::Pylon, Bay::Press, Mat::Paint, k.black, v(x * 12.75, y, end - 3.0), v(0.75, 0.5, 2.4));
        for z in [-1.6f32, 1.6] { t.b.join(py, hull, v(x * 12.4, y + 1.0, end - 3.0 + z)); }
        let ex = x * 15.75;
        let e = t.b.rod("Engine block", Style::Engine, Bay::Workshop, Mat::Steel, k.steel, v(ex, y, end - 7.0), v(ex, y, end + 1.0), 2.25, 2.25);
        t.b.join(e, py, v(x * 13.3, y + 1.0, end - 3.0));
        let e2 = t.b.rod("Engine block", Style::Engine, Bay::Workshop, Mat::Steel, k.steel, v(ex, y, end + 1.02), v(ex, y, end + 8.0), 2.25, 2.25);
        t.b.join(e2, e, v(ex, y + 3.0, end + 1.0));
        let bell = t.b.bell("Engine bell", v(ex, y, end + 8.02), v(ex, y, end + 13.0), 1.2, 2.7);
        t.b.join(bell, e2, v(ex + x * 1.6, y + 1.5, end + 8.4));
        blocks.push((x, y, e, ex));
    } }
    // two fuel tanks a side ahead of the engines, one line, one purge port
    let port = t.b.bx("Purge port", Style::Pump, Bay::Workshop, Mat::Paint, k.oxide, v(0.0, -hh - 0.37, end - 14.6), v(0.4, 0.35, 0.4));
    let belly = sk[t.segs - 3 + first][6].unwrap();
    t.b.role(port, Role::Purge);
    t.b.label(port, "PURGE");
    t.b.join(port, belly, v(0.9, -hh - 0.2, end - 14.6));
    for x in [-1.0f32, 1.0] {
        let m = |p: V3| v(p.x * x, p.y, p.z);
        let mut valves = vec![];
        let ty = 1.9f32;
        for z in [end - 27.0, end - 18.0] {
            let s = ((z - t.z0) / SEG) as usize;
            t.enter(s);
            let hull = sk[s + first][if x > 0.0 { 2 } else { 11 }].unwrap();
            let sd = t.b.bx("Tank saddle", Style::Pylon, Bay::Press, Mat::Steel, k.grey, m(v(12.3, ty, z)), v(0.3, 0.7, 1.4));
            t.b.join(sd, hull, m(v(12.3, ty + 1.2, z)));
            t.b.join(sd, hull, m(v(12.3, ty - 1.2, z)));
            let q = t.b.rod("Fuel tank", Style::Tank, Bay::Workshop, Mat::Steel, k.ivory, m(v(14.2, ty, z - 3.2)), m(v(14.2, ty, z + 3.2)), 1.6, 1.6);
            t.b.role(q, Role::Tank);
            t.b.join(q, sd, m(v(12.9, ty + 1.4, z)));
            let vl = t.b.rod("Fuel valve", Style::Valve, Bay::Workshop, Mat::Paint, red, m(v(14.2, ty, z + 3.22)), m(v(14.2, ty, z + 3.62)), 0.26, 0.26);
            t.b.role(vl, Role::FuelValve);
            t.b.join_as(vl, q, m(v(15.0, ty + 0.6, z + 3.4)), Kind::Collar, Line::Fuel);
            valves.push((vl, z + 3.62));
        }
        let fuel = |t: &mut Kit, p: &[V3]| { let p: Vec<V3> = p.iter().map(|&q| m(q)).collect(); t.b.run("Fuel line", Role::FuelLine, &p, 0.11, red) };
        // forward tank: down and under the after one, to the junction
        let j = v(14.2, -0.4, end - 13.4);
        let a = fuel(t, &[v(14.2, ty, valves[0].1 + 0.02), v(14.2, -0.4, valves[0].1 + 0.9), j - Z * 0.02]);
        t.b.join_as(a, valves[0].0, m(v(14.8, ty + 0.4, valves[0].1)), Kind::Collar, Line::Fuel);
        let e = fuel(t, &[v(14.2, ty, valves[1].1 + 0.02), v(14.2, ty - 0.3, valves[1].1 + 0.4), j + v(0.0, 0.25, 0.2)]);
        t.b.join_as(e, valves[1].0, m(v(14.8, ty + 0.4, valves[1].1)), Kind::Collar, Line::Fuel);
        t.b.join_as(e, a, m(j + v(0.6, 0.3, 0.0)), Kind::Collar, Line::Fuel);
        let cross = fuel(t, &[j + v(-0.12, -0.12, 0.0), v(12.6, -3.6, end - 13.8), v(5.3, -hh - 0.35, end - 14.6), v(0.46, -hh - 0.35, end - 14.6)]);
        t.b.join_as(cross, a, m(j + v(0.3, -0.5, -0.2)), Kind::Collar, Line::Fuel);
        t.b.join_as(cross, port, m(v(0.7, -hh - 0.9, end - 14.6)), Kind::Collar, Line::Fuel);
        for &(ex, ey, blk, bx) in &blocks {
            if ex != x { continue; }
            let q = v(bx.abs() - 0.6, ey, 0.0);
            let l = fuel(t, &[j + v(0.12, if ey > 0.0 { 0.1 } else { -0.1 }, 0.1), v(q.x, q.y, end - 9.0), v(q.x, q.y, end - 7.06)]);
            t.b.join_as(l, a, m(j + v(0.6, if ey > 0.0 { 0.4 } else { -0.4 }, 0.1)), Kind::Collar, Line::Fuel);
            t.b.join_as(l, blk, m(v(q.x + 0.5, ey + 0.3, end - 7.3)), Kind::Collar, Line::Fuel);
        }
    }
}

/// Doors in the doorways: most stand open, as they were left.
fn doors(t: &mut Kit, k: &Ink) {
    for (n, w) in t.ways.clone().into_iter().enumerate() {
        let room = if t.of(w.from) == b'.' { w.to } else { w.from };
        let kind = t.of(room);
        // shafts and halls stand open; rooms have doors
        if kind == b'^' || kind.is_ascii_uppercase() { continue; }
        let (name, tint) = match kind { b'b' | b'c' | b'y' | b'u' => ("Cabin door", k.gold), b'e' | b'm' | b'p' | b'f' => ("Machine door", k.oxide), _ => ("Room door", k.ivory) };
        t.door(w, name, tint, n % 3 != 0, 1.0, if n % 2 == 0 { 1.0 } else { -1.0 });
    }
}

/// A work light in every third stretch of passage and one in each room, two or more in the halls.
fn lights(t: &mut Kit) {
    let (warm, amber, cold) = (v(1.0, 0.76, 0.48) * 5.0, v(1.0, 0.5, 0.22) * 6.0, v(0.8, 0.9, 1.0) * 5.0);
    for s in t.spaces.clone() {
        let every = match s.kind { b'.' => 3, b'^' => 9, b'C' | b'K' | b'H' | b'M' | b'T' => 5, _ => 4 };
        let col = match s.kind { b'C' | b'K' | b'M' => amber, b'H' | b'k' | b'x' | b'f' | b'p' => cold, _ => warm };
        for (n, c) in s.cells.iter().enumerate() {
            if n % every != every / 2 && !(s.cells.len() <= every / 2 && n == 0) { continue; }
            let (lo, hi) = t.space(*c);
            // hang it from the beam at the end of the cell, or the wall if there is no beam
            let side = [-2, -1, 1, 1, 2][c.lane];
            if c.deck == 0 { continue; }
            let Some(&p) = t.beams.get(&(c.deck - 1, c.seg + 1, side)) else { continue };
            let at = v((lo.x + hi.x) * 0.5, hi.y - 0.06, hi.z - 0.12);
            // the light stays in its own room
            let same = |d: i32, l: i32, z: i32| t.at(c.deck as i32 + d, c.lane as i32 + l, c.seg as i32 + z) == s.kind;
            let (mut a, mut b) = (lo - v(0.05, 0.1, 0.2), hi + v(0.05, 0.4, 0.2));
            for l in 1..5 { if (1..=l).all(|m| same(0, -m, 0)) { a.x = t.span(c.deck, c.lane - l as usize).0; } if (1..=l).all(|m| same(0, m, 0)) { b.x = t.span(c.deck, c.lane + l as usize).1; } }
            for z in 1..4 { if (1..=z).all(|m| same(0, 0, -m)) { a.z -= SEG; } if (1..=z).all(|m| same(0, 0, m)) { b.z += SEG; } }
            for d in 1..4 { if s.kind.is_ascii_uppercase() || s.kind == b'^' { if (1..=d).all(|m| same(m, 0, 0)) { a.y -= HIGH; } if (1..=d).all(|m| same(-m, 0, 0)) { b.y += HIGH; } } }
            t.b.lamp(p, at, v(0.0, -1.0, -0.3), col, a, b);
        }
    }
}
