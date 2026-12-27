//! Pilgrimage of the Last Ember: 240 metres of the Keepers' last great pilgrim ship. The plan, the routes and the story
//! are in docs/ships/pilgrimage-giant.md; the letters below are its map.
use super::kit::*;
use super::voyage;
use super::super::*;

const FLOORS: [f32; 7] = [9.0, 6.0, 3.0, 0.0, -3.0, -6.0, -9.0];
const NAMES: [(usize, &str); 8] = [(0, "Bow watch"), (4, "Berths"), (12, "Long table"), (15, "Chapel"), (19, "Waist"), (23, "Boat hall"), (30, "Stokers' deck"), (35, "Engine house")];
/// Where the plan begins. The bow and the stern go on past its ends.
const Z0: f32 = -114.0;
/// One deck to a block, from the loft under the roof down to the bilge.
//  a anchor gear   b berths   c children    d stores, grain   e switches   f door engines   g galley   h singers' loft
//  i wall of names j charts   k workshop    l lamp room       m gauges     n nets           o mess     p pumps
//  q sick bay      r pipes    s stores      t trunks          u stokers' bunks  v helm  w wash  x water  y empty berths  z moulds
//  1 school room  2 and 3 the next cabin and the next berth, so that each is a room of its own
//  C chapel  H boat hall  K stokers' hall  M engine hall  T long table
const PLAN: [&str; 7] = [
"|    |        |   |CCCC|    |       |     |   |
 |    |        |   |CCCC|    |  ^    |     |   |
 |    |        |   |CCCC|    |.......|     |   |
 |    |        |   |CCCC|    |  ^    |     |   |
 |    |        |   |CCCC|    |       |     |   |",
"|    |wb2b2b2w|sss|CCCC|    |nnnnkkk|uuuuu|   |
 |    |2^2...^b|s^s|hCCC|    |nn^...k|u^uuu|   |
 |    |....s...|...|hCCC|    |n...s..|..s..|   |
 |    |2b2qqqb2|iii|hCCC|    |tt^tttt|o...^|   |
 |    |wb2qqqbw|iii|CCCC|    |ttttttt|ooooo|   |",
"|    |cccb2b2w|ggg|....|    |kkkknnn|lllll|   |
 |vv^v|c^cb2b^2|g^g|CCCC|    |kk^knnn|l^lll|mm |
 |vv..|....s..d|...|CCCC|....|....s..|..s..|.^ |
 |vvvv|yyy...b2|TTT|CCCC|    |ss^...s|p...^|mm |
 |    |yyy333bw|TTT|....|    |sssssss|ppppp|   |",
"|    |111b2b2w|ggg|....|    |HHHHHHH|^zzzz|   |
 |jj^j|1^2b....|g^g|CCCC|rrrr|HHHHHHH|KKKKK|MM |
 |....|s....ss.|...|CCCC|..r.|HHHHHHH|KKKKK|MM |
 |jjj.|..^qb2b2|TTT|CCCC|r...|HHHHHHH|KKKKK|MM |
 |    |yyqqb2bw|TTT|....|    |HHHHHHH|eeeee|   |",
"|    |ssstttts|ddd|....|    |HHHHHHH|^zzzz|   |
 |aa^.|...tttts|d^d|CCCC|    |HHHHHHH|KKKKK|MM |
 |....|ss....^.|...|CCCC|....|HHHHHHH|KKKKK|MM |
 |aaaa|st^ww...|ddd|CCCC|    |HHHHHHH|KKKKK|MM |
 |    |sttwwtss|ddd|....|    |HHHHHHH|eeeee|   |",
"|    |        |ddd|....|    |HHHHHHH|^zzzz|   |
 |    |xxxxxxxx|d^d|CCCC|    |HHHHHHH|KKKKK|MM |
 |    |......^.|...|CCCC|    |HHHHHHH|KKKK.|MM |
 |    |xx^xx...|ddd|CCCC|    |HHHHHHH|KKKKK|MM |
 |    |        |ddd|....|    |HHHHHHH|ppppp|   |",
"|    |        |   |    |    |       |     |   |
 |    |p  ...  | ^p|    |    |ff ...f|fff  |   |
 |    |....p.^.|...|    |    |....f..|..f..|   |
 |    |p ^  ...|  p|    |    |ff   ff|f...^|   |
 |    |        |   |    |    |       |     |   |",
];
/// The hull, one barrel for each generation that built on to it.
fn barrels() -> Vec<Barrel> {
    vec![
        // the first bow: narrow and deep, with a sharp foot
        Barrel::new(0, &[(3.6, 8.3), (6.2, 7.4), (7.5, 5.2), (7.5, 1.6), (7.5, -2.2), (5.9, -5.2), (2.4, -6.7)], 2, 1, &[1, 3, 5]),
        // homes: straight sides in uneven courses
        Barrel::new(4, &[(8.6, 9.6), (11.0, 7.4), (11.0, 3.2), (11.0, 0.4), (11.0, -4.9), (11.0, -7.4), (6.4, -11.0)], 3, 3, &[1, 3, 5]),
        // the nave: high shoulders, rounded over
        Barrel::new(15, &[(2.6, 21.0), (7.4, 19.0), (11.2, 14.6), (13.2, 9.4), (13.5, 4.6), (13.5, -0.6), (13.5, -4.8), (8.2, -11.0)], 1, 3, &[1, 3, 5, 7]),
        // the waist: bare and narrow
        Barrel::new(19, &[(2.5, 6.9), (4.2, 4.6), (4.2, 0.0), (4.2, -3.4), (2.5, -5.4)], 1, 1, &[1, 3]),
        // the boat hall: a big square shed
        Barrel::new(23, &[(12.4, 11.0), (14.5, 8.9), (14.5, 2.4), (14.5, -1.6), (14.5, -6.3), (14.5, -8.6), (11.4, -11.0)], 4, 4, &[1, 2, 4, 5]),
        // the stokers' deck
        Barrel::new(30, &[(7.6, 10.0), (10.2, 9.0), (12.0, 6.2), (12.0, 0.6), (12.0, -5.4), (8.6, -10.2)], 3, 3, &[1, 3, 5]),
        // the engine house, round
        Barrel::new(35, &[(3.3, 8.0), (6.4, 6.4), (8.0, 3.3), (8.0, -3.3), (6.4, -6.4), (3.3, -8.0)], 1, 1, &[1, 3, 5]),
    ]
}

pub(super) struct Ink { pub black: V3, pub ivory: V3, pub oxide: V3, pub grey: V3, pub gold: V3, pub steel: V3, pub green: V3, pub wood: V3, pub red: V3, pub blue: V3, pub cloth: V3 }

/// The deck and the frame a place is on, as the signs count them.
pub fn place(p: V3) -> (usize, usize) { (FLOORS.iter().position(|&f| p.y >= f - 0.2).map_or(FLOORS.len(), |d| d + 1), ((p.z - Z0) / SEG).floor().clamp(0.0, 38.0) as usize + 1) }
pub fn build(b: Builder, story: u8) -> Ship { raise(b, story).1 }
/// The ways through her as she stands: every open cell with its letter, and the cells that lead on from it.
pub fn map(story: u8) -> std::collections::BTreeMap<(usize, usize, usize), (u8, Vec<(usize, usize, usize)>)> {
    let t = raise(Builder::new(4), story).0;
    let key = |c: &Cell| (c.deck, c.lane, c.seg);
    t.links().iter().filter(|(c, _)| !t.closed.contains(c)).map(|(c, n)| (key(c), (t.of(*c), n.iter().filter(|e| !t.closed.contains(e)).map(key).collect()))).collect()
}
fn raise(b: Builder, story: u8) -> (Kit, Ship) {
    let k = Ink { black: c(0x23272e), ivory: c(0xc2baa6), oxide: c(0x6d2f27), grey: c(0x646b72), gold: c(0xa9843f), steel: c(0x8f959b), green: c(0x31493f), wood: c(0x6b4128), red: c(0xa33a2a), blue: c(0x2f6fb0), cloth: c(0x4a5560) };
    let mut t = Kit::new(b, barrels(), Z0, &FLOORS, &PLAN, &NAMES);
    let segs = t.segs;
    // the mouth of the boat hall takes the whole starboard side of it, but for a shut door at each end
    let mouth = |p: V3| p.x > 13.0 && p.y < 3.3 && p.y > -6.3 && p.z > t_z(24) - 0.5 && p.z < t_z(29) + 0.5;
    let old = [k.black, k.ivory, k.black, k.steel, k.grey, k.oxide, c(0x4a4038)];
    t.hull(&[(12.0, 0.6), (6.0, 0.86)], &[(4.0, 0.9)], &|b| [k.grey, k.grey, k.gold * 0.55, k.steel, k.grey, c(0x4d4745), c(0x4d4745)][b], &|p| !(mouth(p) && p.z > t_z(24) + 1.0 && p.z < t_z(29) - 1.0), &|f: Facet| {
        let (s, p) = (f.seg, f.mid);
        // plates in some courses are two frames long, and the joints of one course miss those of the next
        let long = if (s + f.side as i32 * 3 + f.bar as i32) % 5 < 3 { 2 } else { 1 };
        let set = |name, tint, label, most| Some((Skin { label, ..skin(name, tint).unwrap() }, most));
        if mouth(p) { return None; }
        // plates the yard took off on arrival: the side of the bow, a way into the berths, the grain store and the engine house
        if matches!((f.bar, s), (0, 2) if p.x < -6.0 && p.y > 1.6) || f.bar == 1 && (s == 7 && p.y > 9.0 && p.x < -2.0 || s == 13 && p.x < -7.0 && p.y < -8.0) || f.bar == 6 && s == 36 && p.x < -7.0 { return None; }
        // a place now and then has been mended with whatever was to hand
        let mended = (s * 7 + f.side as i32 * 11 + f.bar as i32 * 5).rem_euclid(17) == 0;
        let up = f.out.y > 0.5;
        let tint = if mended && f.bar != 3 { [k.oxide, k.grey, k.green, k.steel][(s + f.side as i32).rem_euclid(4) as usize] } else { old[f.bar] };
        match f.bar {
            0 => if up { set("Roof plate", k.ivory, "", 1) } else if p.y < -2.2 { set("Bilge plate", tint, "", 1) } else { set("Bow panel", tint, "", 1) },
            1 => {
                let side = f.out.x.abs() > 0.95;
                // homes have windows; the long table has a wall of them
                if side && p.x > 0.0 && s >= 12 && p.y > 0.4 && p.y < 7.4 { return glazed("Table window").map(|w| (w, 1)); }
                if side && p.y > 5.0 && s < 12 && s % 3 != 1 { return glazed("Berth window").map(|w| (w, 1)); }
                if side && p.y > 0.4 && p.y < 3.2 { let n = [(5, "PILGRIMAGE"), (7, "OF THE LAST"), (9, "EMBER")].iter().find(|n| s == n.0 || s == n.0 + 1); if let Some(n) = n { return set("Side plate", k.black, n.1, 2); } return set("Side plate", k.black, "", long); }
                if up { set("Roof plate", tint, "", long) } else if side && p.y > -4.9 { set("Side plate", tint, "", long) } else if p.y > -10.5 { set("Bilge plate", k.oxide, "", long) } else { set("Belly plate", k.oxide, "", 2) }
            }
            2 => {
                if f.out.x.abs() > 0.9 && p.y > -0.6 && p.y < 9.4 && (s == 16 || s == 17) { return glazed("Chapel window").map(|w| (w, 1)); }
                if up { set("Roof plate", if mended { k.steel } else { k.gold * 0.75 }, "", 1) } else if p.y < -4.8 { set("Bilge plate", tint, "", long) } else { set("Side plate", tint, "", if p.y > 9.0 { 1 } else { long }) }
            }
            3 => if up || f.out.y < -0.5 { set("Shoulder plate", tint, "", 2) } else if s % 2 == 0 { None } else { set("Side plate", tint, "", 1) },
            4 => {
                if p.x > 13.0 && p.y < 3.3 && p.y > -6.3 { return set("Boat door", k.red, "KEEP CLEAR", 1); }
                if up { set("Roof plate", if p.x.abs() > 6.0 { k.grey } else { k.steel }, "", 2) } else if f.out.y < -0.5 { set("Belly plate", k.oxide, "", 2) } else { set("Side plate", tint, if p.x < -13.0 && s == 25 && p.y > 4.0 { "BOATS" } else { "" }, 2) }
            }
            5 => if up { set("Roof plate", if mended { k.steel } else { c(0x4a4440) }, "", long) } else if p.y < -5.4 { set("Bilge plate", tint * 0.8, "", long) } else { set("Side plate", tint, "", long) },
            _ => if s > 38 { set("Tail panel", tint, "", 1) } else { set("Shoulder plate", tint, "", 1) },
        }
    });

    // ---- keel: two long beams under each section, one of them held by the yard ----
    for (n, (s0, _)) in NAMES.iter().enumerate() {
        let s1 = NAMES.get(n + 1).map_or(segs, |x| x.0);
        let low = t.bar(*s0).cy - t.bar(*s0).hh;
        for (m, s) in (*s0..s1).step_by(2).enumerate() {
            t.enter(s);
            let (a, mut e) = (t.z(s), t.z((s + 2).min(s1)));
            // clear of the purge port
            if a == t_z(34) { e -= 2.6; }
            let q = t.b.bx("Keel beam", Style::Beam, Bay::Press, Mat::Paint, k.black, v(0.0, low - 0.27, (a + e) * 0.5), v(0.4, 0.26, (e - a) * 0.5 - 0.6));
            if m == (s1 - s0) / 4 { t.b.parts[q].anchor = true; }
            for x in s..(s + 2).min(s1) { if t.z(x) + 3.2 > e { continue; } let z = t.z(x) + 3.0; let p = t.plate(v(0.0, low - 0.1, z)); t.b.join(q, p, v(1.2, low - 0.3, z)); }
        }
    }

    let at = |deck, lane, seg| Cell { deck, lane, seg };
    t.low = [((2, 1, 1), (2, 1, 2)), ((3, 1, 1), (3, 1, 2)), ((2, 0, 6), (2, 0, 7)), ((3, 0, 6), (3, 0, 7)), ((1, 0, 8), (1, 0, 9)), ((1, 3, 9), (1, 3, 10)), ((2, 1, 11), (2, 1, 12)), ((5, 1, 6), (5, 2, 6)), ((5, 1, 9), (5, 2, 9))].map(|(a, b)| (at(a.0, a.1, a.2), at(b.0, b.1, b.2))).to_vec();
    t.decks(&|t: &Kit, c: Cell| paint(&k, t.of(c), c));
    // each time the ship was built on to, its walls were made another way: 1 old iron, 2 painted boards, 3 bare steel, 4 big plain plates
    let kind = |s: usize| match s { 0..=3 | 15..=18 => 1.0, 4..=14 => 2.0, 23..=29 => 4.0, _ => 3.0 };
    for (c, &i) in &t.walls { t.b.parts[i].param[2] = kind(c.2) * 2.0; }
    for (c, &i) in &t.tiles { let p = &mut t.b.parts[i]; p.param[2] = kind(c.1) * 2.0; p.param[1] = (p.tint == k.wood) as i32 as f32; }
    furnish(&mut t, &k, story);
    boats(&mut t, &k);
    chapel(&mut t, &k);
    nave(&mut t, &k);
    stokers(&mut t, &k, story);
    outside(&mut t, &k, story);
    voyage::close(&mut t, &k, story);
    broken(&mut t, &k);
    doors(&mut t, &k);
    voyage::tell(&mut t, &k, story);
    // the plates the yard took off, and the mouth of the boat hall
    let outs: Vec<Cell> = [(2, 1, 2), (1, 1, 7), (5, 1, 13), (3, 1, 36)].into_iter().chain((24..29).flat_map(|s| [3, 4, 5].map(|d| (d, 3, s)))).map(|(deck, lane, seg)| Cell { deck, lane, seg }).collect();
    t.signs(&outs, 12);
    lights(&mut t);
    let mut s = std::mem::replace(&mut t.b, Builder::new(4)).finish(4, v(46.0, 7.0, 40.0));
    for p in &mut s.parts { p.value *= WORTH; }
    (t, s)
}
/// How much more the giant is worth than the ship's own present size.
const WORTH: f32 = 6.0;

/// Wall and floor paint, by what a room is for.
fn paint(k: &Ink, kind: u8, c: Cell) -> (V3, V3) {
    let floor = k.grey;
    match kind {
        b'b' | b'2' => ([k.ivory, c2(0x7f9482), c2(0xb8a27c), c2(0x8d6a58)][(c.seg * 3 + c.deck) % 4], k.wood),
        b'1' => (c2(0xb7b48f), k.wood),
        b'c' => (c2(0xc79a4b), c2(0x6f7f63)),
        b'y' | b'3' => (c2(0x7d96a0), k.wood),
        b'C' | b'h' => (c2(0x3a2a26), k.wood),
        b'T' | b'g' => (c2(0xb9a582), k.wood),
        b'i' => (c2(0x3f3b38), floor),
        b'w' | b'q' => (c2(0xa9b8b0), floor),
        b'K' | b'z' | b'M' | b'm' => (c2(0x4b4644), c2(0x4d4a48)),
        b'e' => (k.green, floor),
        b'H' | b'k' | b'n' => (c2(0x57636b), floor),
        b'o' | b'u' => (c2(0x7a4a36), floor),
        b'v' | b'a' | b'j' => (c2(0x5b574c), floor),
        _ => (k.ivory, floor),
    }
}
fn c2(h: u32) -> V3 { c(h) }

fn t_z(s: usize) -> f32 { Z0 + s as f32 * SEG }

/// Fill the rooms, each for what it is for.
fn furnish(t: &mut Kit, k: &Ink, story: u8) {
    let mut bins = 0;
    let spaces = t.spaces.clone();
    let plan = |t: &Kit, c: Cell, z: i32| t.at(c.deck as i32, c.lane as i32, c.seg as i32 + z);
    let (ws, va) = (Bay::Workshop, Bay::Vault);
    for s in &spaces { for (n, &c) in s.cells.iter().enumerate() {
        if c.deck == 0 { continue; }
        let r = (c.seg * 7 + c.lane * 3 + c.deck * 5) % 6;
        // things stand on the side away from the passage
        let out = if c.lane < 2 { -1.0 } else { 1.0 };
        let w = if n % 2 == 0 { 1.0f32 } else { -1.0 };
        // a bed must not stand in the door of a wash room
        let clear = [-1, 1].map(|z| plan(t, c, z) != b'w' && !t.low.iter().any(|&(a, b)| (a, b) == (c, Cell { seg: c.seg.wrapping_add_signed(z as isize), ..c }) || (b, a) == (c, Cell { seg: c.seg.wrapping_add_signed(z as isize), ..c })));
        let mut put = |name, style, bay, mat, tint, u: f32, z: f32, up: f32, h: V3| t.put(c, name, style, bay, mat, tint, u, z, up, h);
        match s.kind {
            // a cabin: two box beds with the window between them, and the family's things on the side by the door
            b'b' | b'2' => {
                let outer = c.lane == 0 || c.lane == 4;
                if outer || s.cells.len() < 2 {
                    for z in [-1.0f32, 1.0] { if !clear[(z > 0.0) as usize] { continue; } put("Family bunk", Style::Bunk, ws, Mat::Wood, k.wood, out, z, 0.0, v(1.02, 1.1, 0.5)); }
                    if outer { put(if r % 2 == 0 { "Window planter" } else { "Window seat" }, if r % 2 == 0 { Style::Tray } else { Style::Seat }, ws, Mat::Wood, k.wood, out, 0.0, 0.0, v(0.26, 0.3, 1.1)); }
                }
                if !outer && s.cells.len() > 1 {
                    put("Clothes locker", Style::Locker, va, Mat::Wood, k.wood, out, -1.0, 0.0, v(0.8, 1.0, 0.3));
                    put("Family shelf", Style::Locker, va, Mat::Wood, k.wood, out * 0.4, 1.0, 0.0, v(0.8, 0.95, 0.2));
                    { put("Cabin table", Style::Table, ws, Mat::Wood, k.wood, out * 0.9, 0.1, 0.0, v(0.45, 0.4, 0.75)); }
                    if r % 2 == 0 { put("Travel trunk", Style::Crate, va, Mat::Wood, [k.green, k.oxide, k.cloth][r % 3], -out, 1.0, 0.0, v(0.36, 0.3, 0.5)); }
                }
            }
            b'c' => {
                for z in [-1.0f32, 0.0, 1.0] { if z != 0.0 && !clear[(z > 0.0) as usize] { continue; } put("Small bunk", Style::Bunk, ws, Mat::Wood, [c2(0xb0643a), c2(0x4c7a78), c2(0xc79a4b)][(n + (z + 1.0) as usize) % 3], out, z, 0.0, v(0.75, 0.42, 0.42)); }
                if n % 2 == 0 { put("Low table", Style::Table, ws, Mat::Wood, k.wood, -0.5 * out, 0.2, 0.0, v(0.6, 0.24, 0.6)); }
                if n % 2 == 1 { put("Toy chest", Style::Crate, va, Mat::Wood, k.gold, -out, 1.0, 0.0, v(0.32, 0.25, 0.5)); }
            }
            b'1' => {
                for z in [-0.9f32, 0.0, 0.9] { for u in [-0.62f32, 0.05, 0.72] { put("School desk", Style::Table, ws, Mat::Wood, k.wood, u * out, z, 0.0, v(0.42, 0.34, 0.45)); } }
                if n == 0 { put("Book locker", Style::Locker, va, Mat::Wood, k.wood, -out, -1.0, 0.0, v(0.3, 0.8, 0.3)); }
            }
            b'y' | b'3' => {
                for z in [-0.95, 0.0, 0.95] { put("Stripped bunk", Style::Tray, ws, Mat::Dark, k.cloth, out, z, 0.0, v(1.0, 0.95, 0.42)); }
                put("Empty locker", Style::Locker, ws, Mat::Dark, k.cloth, -out, w, 0.0, v(0.3, 0.9, 0.5));
            }
            b'w' => { put("Wash trough", Style::Tray, ws, Mat::Steel, k.steel, out, 0.0, 0.0, v(0.35, 0.42, 1.4)); put("Water heater", Style::Battery, ws, Mat::Dark, k.steel, -out, 1.0, 0.0, v(0.35, 0.8, 0.4)); }
            b'q' => { put("Sick bed", Style::Bunk, ws, Mat::Dark, k.ivory, out, w * 0.9, 0.0, v(0.45, 0.42, 1.0)); if n % 2 == 0 { put("Medicine locker", Style::Locker, va, Mat::Paint, k.ivory, -out, 1.0, 0.0, v(0.3, 0.9, 0.5)); } }
            b'g' => {
                if n % 2 == 0 { put("Galley range", Style::Console, ws, Mat::Steel, k.steel, out, 0.0, 0.0, v(0.45, 0.5, 1.3)); } else { put("Bread oven", Style::Battery, ws, Mat::Dark, k.oxide, out, 0.6, 0.0, v(0.6, 0.85, 0.7)); }
                if r % 2 == 0 { put("Pot locker", Style::Locker, va, Mat::Copper, k.gold, -out, -1.0, 0.0, v(0.3, 0.9, 0.5)); }
            }
            b'd' => { let empty = r % 3 != 0; for z in [-1.0f32, 1.0] { bins += 1; let bad = story == 1 && (4..10).contains(&bins); let empty = empty || bad; put(if bad { "Bad grain bin" } else if empty { "Empty grain bin" } else { "Grain bin" }, if empty { Style::Tray } else { Style::Crate }, if empty { ws } else { va }, Mat::Paint, k.gold, out, z, 0.0, v(0.8, 0.7, 0.9)); } }
            b's' => { put("Linen locker", Style::Locker, ws, Mat::Dark, k.ivory, out, w, 0.0, v(0.35, 0.95, 0.9)); if r % 2 == 0 { put("Blanket bale", Style::Crate, va, Mat::Wood, k.cloth, out, -w, 0.0, v(0.45, 0.35, 0.6)); } }
            b'i' => { put("Wall of names", Style::Gauge, va, Mat::Copper, k.gold, out, 0.0, 0.0, v(0.08, 1.1, 1.7)); }
            b'j' => { if n % 2 == 0 { put("Route table", Style::Table, ws, Mat::Wood, k.wood, 0.3 * out, 0.0, 0.0, v(0.7, 0.45, 1.0)); } else { put("Voyage logs", Style::Locker, va, Mat::Wood, k.wood, out, w, 0.0, v(0.35, 1.0, 0.9)); } }
            b'h' => { put("Singers' bench", Style::Seat, ws, Mat::Wood, k.wood, 0.2 * out, -0.6, 0.0, v(0.8, 0.45, 0.4)); put("Singers' bench", Style::Seat, ws, Mat::Wood, k.wood, 0.2 * out, 0.6, 0.0, v(0.8, 0.45, 0.4)); if n == 1 { let bare = story == 2; put(if bare { "Stripped organ" } else { "Choir organ" }, Style::Organ, if bare { ws } else { va }, Mat::Wood, k.wood, out, 0.0, 0.0, v(0.5, 1.2, 1.0)); } }
            b'n' => { put("Rope reel", Style::Winch, ws, Mat::Steel, k.steel, out * 0.8, w * 0.8, 0.0, v(0.6, 0.5, 0.6)); if r % 2 == 0 { put("Net crate", Style::Crate, va, Mat::Paint, k.green, -out, -w, 0.0, v(0.5, 0.4, 0.6)); } }
            b'k' => { put("Work bench", Style::Table, ws, Mat::Steel, k.steel, out, w * 0.6, 0.0, v(0.4, 0.45, 1.1)); if r % 2 == 0 { put("Tool crate", Style::Crate, va, Mat::Paint, k.red, -out, -1.0, 0.0, v(0.4, 0.35, 0.5)); } else { put("Boat spares", Style::Crate, va, Mat::Paint, k.oxide, -out, 1.0, 0.0, v(0.5, 0.5, 0.7)); } }
            b't' => { for (z, u) in [(-1.0f32, out), (0.0, out), (1.0, out)] { put("Travel trunk", Style::Crate, va, Mat::Wood, [k.wood, k.green, k.oxide][(r + (z + 1.0) as usize) % 3], u, z, 0.0, v(0.55, 0.36, 0.5)); } }
            b'l' => { let bare = story == 2; put(if bare { "Empty lamp rack" } else { "Lamp rack" }, if bare { Style::Tray } else { Style::Locker }, if bare { ws } else { va }, if bare { Mat::Dark } else { Mat::Copper }, if bare { k.black } else { k.gold }, out, w, 0.0, v(0.35, 0.9, 0.8)); if n % 2 == 0 { put("Oil drum", Style::Crate, ws, Mat::Paint, k.oxide, -out, -w, 0.0, v(0.35, 0.5, 0.35)); } }
            b'o' => { if n % 2 == 0 { put("Mess table", Style::Table, ws, Mat::Wood, k.wood, 0.2, 0.0, 0.0, v(0.5, 0.42, 1.2)); } else { put("Mess bench", Style::Seat, ws, Mat::Wood, k.wood, out, 0.0, 0.0, v(0.35, 0.42, 1.0)); } }
            b'u' => { for z in [-1.0, 1.0] { put("Stoker's bunk", Style::Bunk, ws, Mat::Dark, k.oxide, out, z, 0.0, v(0.45, 0.4, 1.0)); } if n % 2 == 1 { put("Coat locker", Style::Locker, ws, Mat::Dark, k.cloth, -out, w, 0.0, v(0.3, 0.9, 0.5)); } }
            b'r' => { put("Heat pipe trunk", Style::Battery, ws, Mat::Copper, k.gold, out, 0.0, 0.0, v(0.6, 0.9, 2.6)); }
            b'v' if c.seg == 0 => { put("Helm console", Style::Console, va, Mat::Dark, k.black, 0.0, -1.0, 0.0, v(if c.lane == 2 { 0.9 } else { 1.6 }, 0.5, 0.4)); if c.lane == 2 { put("Helm seat", Style::Seat, ws, Mat::Dark, k.oxide, 0.0, 0.1, 0.0, v(0.32, 0.45, 0.32)); put("Helm wheel", Style::Spire, va, Mat::Wood, k.wood, 0.0, -0.42, 0.0, v(0.62, 0.8, 0.18)); } }
            // the watch stood round the wheel: gauges to port, the pipes to the engine house to starboard
            b'v' if c.lane != 2 && c.seg == 1 => { put("Watch desk", Style::Console, va, Mat::Dark, k.black, -out * 0.75, -0.35, 0.0, v(0.4, 0.5, 0.9)); put("Watch bench", Style::Seat, ws, Mat::Wood, k.wood, out, 0.0, 0.0, v(0.4, 0.42, 1.0)); if c.lane == 3 { put("Voice pipes", Style::Pylon, va, Mat::Copper, k.gold, -out, 0.75, 0.0, v(0.16, 0.7, 0.42)); } }
            b'v' if c.lane != 2 => { put("Watch bench", Style::Seat, ws, Mat::Wood, k.wood, out, 0.0, 0.0, v(0.4, 0.42, 1.0)); if r % 2 == 0 { put("Star clock", Style::Gauge, va, Mat::Copper, k.gold, out, 1.0, 0.0, v(0.4, 0.7, 0.3)); } }
            b'a' if c.lane != 2 => { if n % 2 == 0 { put("Anchor winch", Style::Winch, ws, Mat::Steel, k.steel, 0.4 * out, 0.0, 0.0, v(1.1, 0.7, 0.8)); } else { put("Chain locker", Style::Battery, ws, Mat::Dark, k.grey, out, 0.0, 0.0, v(0.8, 0.8, 1.2)); } }
            b'e' => { put("Switch locker", Style::Locker, ws, Mat::Dark, k.green, out, w, 0.0, v(0.35, 1.0, 0.9)); }
            b'z' if (c.deck, c.seg) != (3, 32) => { put("Ingot mould", Style::Tray, ws, Mat::Steel, k.steel, out * 0.6, w * 0.6, 0.0, v(0.7, 0.3, 1.0)); if r % 2 == 0 { put("Ingot stack", Style::Crate, va, Mat::Copper, k.gold, -out, -w, 0.0, v(0.4, 0.3, 0.6)); } }
            b'p' => { if r % 2 == 0 { put("Bilge pump", Style::Pump, ws, Mat::Paint, k.blue, out * 0.8, 0.0, 0.0, v(0.5, 0.5, 0.6)); } else { put("Cooling tank", Style::Battery, ws, Mat::Dark, k.steel, out, 0.0, 0.0, v(0.6, 0.8, 1.2)); } }
            b'x' => { put("Water tank", Style::Battery, ws, Mat::Dark, k.blue, out * 0.8, 0.0, 0.0, v(1.1, 0.95, 1.9)); }
            b'f' => { put("Door engine", Style::Pump, ws, Mat::Paint, k.oxide, out * 0.6, 0.0, 0.0, v(0.7, 0.6, 1.1)); }
            b'm' => { put("Gauge board", Style::Console, va, Mat::Dark, k.black, out, 0.0, 0.0, v(0.4, 0.6, 1.4)); }
            _ => {}
        }
    } }
    // the long table: one table, down one side of its hall, across the forward end and back up the other, benches on both sides
    let set = |t: &mut Kit, s: usize, name, style, mat, p: V3, h: V3, on: Option<usize>| {
        t.enter(s);
        let f = on.or_else(|| t.tiles.get(&(3, s, if p.x < 6.0 { 3 } else { 4 })).copied()).expect("no floor for the long table");
        let q = t.b.bx(name, style, if on.is_some() { va } else { ws }, mat, k.wood, p + Y * (h.y + 0.002), h);
        t.b.join(q, f, p + if on.is_some() { v(h.x + 0.2, 0.05, 0.0) } else { v(-h.x - 0.3, 0.3, 0.0) });
        q
    };
    for s in 12..15 { for x in [3.9f32, 8.0] {
        let z = t.z(s) + 3.0;
        let q = set(t, s, "Long table", Style::Table, Mat::Wood, v(x, 0.0, z + if s == 12 { 0.24 } else { 0.0 }), v(0.5, 0.4, if s == 12 { 2.745 } else { 2.985 }), None);
        for e in [-0.82f32, 0.82] { set(t, s, "Long bench", Style::Seat, Mat::Wood, v(x + e, 0.0, z + if s == 12 { 0.75 } else { 0.0 }), v(0.19, 0.24, if s == 12 { 2.15 } else { 2.9 }), None); }
        // the last four aboard ate at the near end
        if s == 14 && x > 6.0 { set(t, s, "Four bowls", Style::Tray, Mat::Wood, v(x, 0.804, z + 2.2), v(0.42, 0.07, 0.6), Some(q)); }
    } }
    set(t, 12, "Long table", Style::Table, Mat::Wood, v(5.95, 0.0, t_z(12) + 1.0), v(1.53, 0.4, 0.5), None);
    for s in 12..15 { t.put(Cell { deck: 3, lane: 4, seg: s }, "Window planter", Style::Tray, ws, Mat::Wood, k.wood, 1.0, 0.0, 0.0, v(0.26, 0.3, 1.1)); }
    keepsakes(t, k);
}
/// One thing in each of the rooms that tell the story that nobody forgets.
fn keepsakes(t: &mut Kit, k: &Ink) {
    let (ws, va) = (Bay::Workshop, Bay::Vault);
    let at = |deck, lane, seg| Cell { deck, lane, seg };
    let mid = |t: &Kit, c: Cell, y: f32| { let (lo, hi) = t.space(c); v((lo.x + hi.x) * 0.5, lo.y + y, (lo.z + hi.z) * 0.5) };
    t.put(at(2, 3, 2), "Star globe", Style::Gauge, va, Mat::Copper, k.gold, -0.2, 0.0, 0.0, v(0.62, 0.8, 0.62)).expect("no room for the globe");
    t.put(at(3, 3, 0), "Ship model", Style::Cells, va, Mat::Wood, k.wood, -0.9, 0.0, 0.0, v(0.3, 0.68, 1.1)).expect("no room for the model");
    t.put(at(4, 1, 14), "Grain scale", Style::Gauge, va, Mat::Copper, k.gold, 0.6, 0.0, 0.0, v(0.35, 0.8, 0.7)).expect("no room for the scale");
    t.put(at(2, 0, 13), "Great pot", Style::Tank, va, Mat::Copper, k.gold, -0.2, 0.3, 0.0, v(0.75, 0.62, 0.75)).expect("no room for the pot");
    for (s, u) in [(4usize, 0.0f32), (5, 0.3)] { t.dangle(at(2, 0, s), "Paper planets", ws, Mat::Wood, k.ivory, u, 0.12, v(0.7, 0.3, 0.5)).expect("no beam for the planets"); }
    let p = mid(t, at(3, 0, 6), 1.45);
    t.pin("Drawing wall", Mat::Wood, k.ivory, p, X, v(2.3, 0.85, 0.02)).expect("no wall for the drawings");
    let p = mid(t, at(2, 3, 4), 1.4);
    t.pin("Hand prints", Mat::Paint, k.ivory, p, -X, v(1.5, 0.75, 0.02)).expect("no wall for the hands");
    let p = mid(t, at(1, 1, 34), 1.45);
    t.pin("Coat row", Mat::Wood, k.wood, p, X, v(2.0, 0.55, 0.11)).expect("no wall for the coats");
}

/// The boat hall: five cradles with two big clamps each, and three pilgrim boats still held in them.
fn boats(t: &mut Kit, k: &Ink) {
    let y = FLOORS[5];
    for (n, z) in [29.2f32, 37.2, 45.2, 53.2, 61.2].into_iter().enumerate() {
        let s = ((z - t.z0) / SEG) as usize;
        t.enter(s);
        let x = if n % 2 == 0 { -2.6 } else { 2.6 };
        let lane = if n % 2 == 0 { 1 } else { 3 };
        let Some(&f) = t.tiles.get(&(5, s, lane)) else { continue };
        let kr = t.b.part("Boat cradle", Style::Truss, Bay::Press, Mat::Steel, k.grey, vec![Prim::new(Form::Box, v(0.3, 0.3, 1.5)), Prim::new(Form::Box, v(1.6, 0.2, 0.25)).at(v(0.0, 0.1, 0.0), QI)], v(x, y + 0.302, z), QI);
        t.b.join(kr, f, v(x + 0.9, y + 0.2, z + 1.0));
        // a Mudlark stands on its belly across the hall
        let full = n != 1 && n != 3;
        let boat = if full { t.stow(super::super::mudlark::build(Builder::new(0)), v(x, y + 0.602 + 1.75, z), Q::axis(Y, std::f32::consts::FRAC_PI_2)) } else { (0, 0) };
        for side in [-1.0f32, 1.0] {
            // the jaw closes on the first thing it meets at the height of the boat's side
            let (jx, jy) = (x - 1.2, y + 1.9);
            let mut d = 4.0f32;
            let mut hit = None;
            while d > 1.0 && hit.is_none() { d -= 0.01; hit = (boat.0..boat.1).find(|&i| t.b.parts[i].sdf(v(jx, jy, z + side * d)).0 < 0.02); }
            // an empty pair stands open
            let d = if full { d } else { 2.4 };
            let q = t.b.part("Docking clamp", Style::Pylon, Bay::Press, Mat::Paint, k.gold, vec![
                Prim::new(Form::Box, v(0.6, 0.95, 0.22)).at(v(0.0, -0.95, side * 0.62), QI),
                Prim::new(Form::Box, v(0.45, 0.24, 0.4)).at(v(0.0, 0.0, side * 0.43), QI),
                Prim::new(Form::Box, v(0.7, 0.42, 0.03)),
            ], v(jx, y + 1.902, z + side * (d + 0.035)), QI);
            let foot = *t.tiles.iter().filter(|x| x.0.0 == 5).min_by(|a, b| { let p = v(jx, y, z + side * (d + 0.65)); t.b.parts[*a.1].sdf(p).0.total_cmp(&t.b.parts[*b.1].sdf(p).0) }).unwrap().1;
            t.b.join(q, foot, v(jx - 1.1, y + 0.1, z + side * (d + 0.65)));
            if let Some(h) = hit { t.b.join_as(q, h, v(jx - 1.2, jy, z + side * d), Kind::Clamp, Line::None); }
        }
    }
}

/// The ember in its hearth at the foot of the chapel, with its feed, its cooling and the steps around it.
fn chapel(t: &mut Kit, k: &Ink) {
    let (y, z) = (FLOORS[5], -10.6f32);
    t.enter(17);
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
    for (s, l) in [(15usize, 1usize), (15, 3), (16, 1), (16, 3)] {
        for w in [-0.7f32, 0.0, 0.7] { t.put(Cell { deck: 5, lane: l, seg: s }, "Pew", Style::Seat, Bay::Workshop, Mat::Wood, k.wood, 0.0, w, 0.0, v(1.5, 0.45, 0.3)); }
    }
}

/// What makes the nave a nave: galleries on three decks behind rails, columns under them, and a banner for each family line.
fn nave(t: &mut Kit, k: &Ink) {
    for s in [-1.0f32, 1.0] {
        let lane = if s < 0.0 { 0 } else { 4 };
        for d in 2..5usize {
            for seg in 15..19usize {
                t.enter(seg);
                let (y, z) = (FLOORS[d], t.z(seg) + 3.0);
                let Some(&f) = t.tiles.get(&(d, seg, lane)) else { continue };
                let q = t.b.bx("Gallery rail", Style::Rail, Bay::Workshop, Mat::Copper, k.gold, v(s * 6.12, y + 0.502, z + 0.15), v(0.05, 0.5, 2.7));
                t.b.join(q, f, v(s * 6.6, y + 0.1, z));
                if d == 2 {
                    let b = t.b.bx("Family banner", Style::Fender, Bay::Workshop, Mat::Rubber, [k.oxide, k.green, c(0x8a6a2c), k.blue * 0.5][(seg + lane) % 4], v(s * 5.93, y - 2.3, z), v(0.03, 2.2, 0.95));
                    t.b.join(b, f, v(s * 5.7, y + 0.2, z));
                }
                let Some(&g) = t.tiles.get(&(d + 1, seg, lane)) else { continue };
                if seg == 15 { continue; }
                let (x, z) = (s * 6.32, t.z(seg) + 0.26);
                let p = t.b.rod("Gallery column", Style::Mast, Bay::Press, Mat::Wood, k.wood, v(x, FLOORS[d + 1] + 0.004, z), v(x, y - 0.104, z), 0.13, 0.13);
                t.b.join(p, f, v(x + s * 0.6, y - 0.1, z));
                t.b.join(p, g, v(x + s * 0.6, FLOORS[d + 1] + 0.1, z));
            }
        }
    }
}

/// The stokers' hall: two crucibles on their stands, the machines that fed the engines, and the power room beside it.
fn stokers(t: &mut Kit, k: &Ink, story: u8) {
    let y = FLOORS[5];
    for (s, l) in [(30usize, 1usize), (32, 3), (33, 1)] {
        let cell = Cell { deck: 5, lane: l, seg: s };
        let Some((f, p)) = t.spot(cell, 0.0, 0.0, 0.0, v(1.4, 0.5, 1.4)) else { continue };
        let stand = t.b.part("Crucible stand", Style::Pylon, Bay::Press, Mat::Steel, k.grey, vec![Prim::new(Form::Box, v(1.4, 0.5, 1.4))], p, QI);
        t.b.join(stand, f, v(p.x + 2.0, y + 0.3, p.z));
        // the one that tipped too far lies on the floor in front of its stand
        if story == 0 && s == 33 { voyage::spill(t, k); continue; }
        let pot = t.b.part("Crucible", Style::Spire, Bay::Workshop, Mat::Dark, k.black, vec![Prim::new(Form::Cone(0.9, 1.5), v(1.5, 1.5, 1.2))], p + v(0.0, 1.71, 0.0), Q::frame(Y, Z));
        t.b.join_as(pot, stand, p + v(1.6, 0.6, 0.0), Kind::Clamp, Line::None);
    }
    for (s, l) in [(31usize, 3usize), (32, 1), (34, 1), (34, 3)] { t.put(Cell { deck: 5, lane: l, seg: s }, "Heat exchanger", Style::Battery, Bay::Workshop, Mat::Dark, k.steel, 0.0, 0.0, 0.0, v(1.2, 1.1, 1.8)); }
    for (s, l) in [(35usize, 1usize), (35, 3), (36, 1), (36, 3)] { t.put(Cell { deck: 5, lane: l, seg: s }, "Engine governor", Style::Pump, Bay::Workshop, Mat::Paint, k.oxide, 0.0, 0.0, 0.0, v(1.1, 0.9, 1.6)); }
    // power: bank, breaker and four coils in a row, on the main deck beside the hall
    let at = |s: usize| Cell { deck: 3, lane: 4, seg: s };
    let mut last: Option<usize> = None;
    let mut wires = vec![];
    for (s, name, style, role, h) in [(30usize, "Battery bank", Style::Battery, Role::Source, v(0.5, 0.6, 0.8)), (31, "Breaker", Style::Breaker, Role::Breaker, v(0.4, 0.6, 0.2)), (32, "Engine coil", Style::Coil, Role::Coil, v(0.5, 0.5, 0.9)), (33, "Engine coil", Style::Coil, Role::Coil, v(0.5, 0.5, 0.9)), (34, "Engine coil", Style::Coil, Role::Coil, v(0.5, 0.5, 0.9))] {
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

/// What stands on the hull: spires, radiators, stacks, docking arms, tanks and engines.
fn outside(t: &mut Kit, k: &Ink, story: u8) {
    stem(t, k);
    spires(t, k, story);
    flanks(t, k);
    waist(t, k);
    fittings(t, k);
    engines(t, k);
}
/// The stem, and the lantern tower of the bow watch.
fn stem(t: &mut Kit, k: &Ink) {
    t.enter(0);
    let st = t.b.beam("Stem post", Style::Beam, Bay::Press, Mat::Paint, k.black, v(0.0, -2.6, -126.78), v(0.0, 8.8, -131.5), 0.35, 0.45);
    let p = t.plate(v(0.4, -2.4, -126.2));
    t.b.join(st, p, v(1.0, -2.4, -126.8));
    let z = t_z(1) + 3.0;
    let top = t.bar(0).cy + t.bar(0).hh;
    let mut under = t.plate(v(1.0, top, z));
    let mut y = top;
    for (n, (w, h)) in [(1.7f32, 1.5f32), (1.45, 1.5), (1.2, 1.4)].into_iter().enumerate() {
        let q = t.b.bx("Lantern tower", Style::Pylon, Bay::Press, Mat::Paint, if n == 1 { k.oxide } else { k.black }, v(0.0, y + h + 0.01, z), v(w, h, w));
        t.b.join(q, under, v(w + 0.5, y + 0.1, z));
        if n == 0 { t.b.join(q, under, v(-w - 0.5, y + 0.1, z + 0.8)); }
        (under, y) = (q, y + h * 2.0 + 0.01);
    }
    let l = t.b.bx("Bow lantern", Style::Organ, Bay::Vault, Mat::Copper, k.gold, v(0.0, y + 0.91, z), v(0.9, 0.9, 0.9));
    t.b.join(l, under, v(1.4, y + 0.1, z));
}
/// Five chimneys of the ember, close together over the nave, the tallest in the middle.
fn spires(t: &mut Kit, k: &Ink, story: u8) {
    let zc = -12.0f32;
    for (x, dz, h) in [(0.0f32, 0.0f32, 19.0f32), (0.0, -7.6, 12.0), (0.0, 7.6, 12.0), (-9.6, 0.0, 10.0), (9.6, 0.0, 10.0)] {
        let z = zc + dz + if dz == 0.0 { 3.0 } else { 0.0 };
        t.enter(((z - Z0) / SEG) as usize);
        let w = 0.75 + h * 0.055;
        // the shoulders of the nave slope, so the side ones stand on a stepped foot
        let on = t.plate(v(x, 21.5 - x.abs() * 0.45, z));
        // the foot is cut in steps to follow the roof
        let skin = |x: f32, z: f32| { let mut y = 24.0f32; while y > 8.0 && t.b.parts[on].sdf(v(x, y, z)).0 > 0.02 { y -= 0.02; } y };
        let n = if x == 0.0 { 1 } else { 6 };
        let low: Vec<f32> = (0..n).map(|i| { let a = |k: usize| x - w + 2.0 * w * k as f32 / n as f32; [(a(i), z - w), (a(i + 1), z - w), (a(i), z + w), (a(i + 1), z + w), ((a(i) + a(i + 1)) * 0.5, z)].iter().map(|p| skin(p.0, p.1)).fold(0.0, f32::max) }).collect();
        let hi = low.iter().copied().fold(0.0, f32::max);
        let mid = skin(x, z);
        let top = hi + if x == 0.0 { 1.0 } else { 1.7 };
        let half = (top - low.iter().copied().fold(99.0, f32::min)) * 0.5;
        let c = v(x, top - half, z);
        let steps = low.iter().enumerate().map(|(i, l)| Prim::new(Form::Box, v(w / n as f32, (top - l) * 0.5, w)).at(v(-w + w / n as f32 * (2 * i + 1) as f32, (top + l) * 0.5 - c.y, 0.0), QI)).collect();
        let q = t.b.part("Spire base", Style::Pylon, Bay::Press, Mat::Paint, k.grey, steps, c, QI);
        for s in [-1.0f32, 1.0] { t.b.join(q, on, v(x + if x == 0.0 { s * (w + 0.5) } else { 0.0 }, mid + 0.3, z + if x == 0.0 { 0.0 } else { s * (w + 0.5) })); }
        let y1 = top;
        let (rad, m) = (w * 0.9, h * 0.5);
        let ring = |r0: f32, r1: f32, a: f32, c: f32| Prim::new(Form::Cone(r0, r1), v(r0.max(r1), r0.max(r1), (c - a) * 0.5)).at(v(0.0, 0.0, (a + c) * 0.5 - m), QI);
        let s = t.b.part("Spire", Style::Spire, Bay::Workshop, Mat::Copper, k.gold, vec![ring(rad, rad * 0.8, 0.0, h * 0.2), Prim::new(Form::Box, v(rad * 0.92, rad * 0.92, h * 0.0125)).at(v(0.0, 0.0, h * 0.2125 - m), QI), ring(rad * 0.76, rad * 0.2, h * 0.225, h * 0.9)], v(x, y1 + 0.01 + m, z), Q::frame(Y, Z));
        t.b.join(s, q, v(x + w + 0.4, y1 + 0.2, z));
        // the brass tips, unless they went into the hearth
        if story != 2 {
            let f = |a: f32, b: f32, r0: f32, r1: f32| Prim::new(Form::Cone(r0, r1), v(r0.max(r1), r0.max(r1), (b - a) * 0.5)).at(v(0.0, 0.0, (a + b) * 0.5), QI);
            let l = h * 0.1;
            let tip = t.b.part("Spire finial", Style::Bell, Bay::Vault, Mat::Copper, c2(0xd9a441), vec![f(0.0, l * 0.3, rad * 0.24, rad * 0.5), f(l * 0.3, l * 0.6, rad * 0.5, rad * 0.16), f(l * 0.6, l * 1.5, rad * 0.16, 0.03)], v(x, y1 + 0.02 + h * 0.9, z), Q::frame(Y, Z));
            t.b.join(tip, s, v(x + rad * 0.6, y1 + 0.02 + h * 0.9, z));
        }
    }
}
/// Things on the sides that a person used: locks with a door to walk through, and rails to go along the hull by.
fn flanks(t: &mut Kit, k: &Ink) {
    for (x, y, z) in [(-1.0f32, -1.8f32, -87.0f32), (1.0, -1.8, -87.0), (-1.0, -1.8, -63.0), (1.0, -1.8, -63.0), (-1.0, -1.8, -39.0), (1.0, -1.8, -39.0), (1.0, -1.8, -3.0), (-1.0, -1.8, -3.0), (-1.0, -1.8, 33.0), (-1.0, -1.8, 57.0), (-1.0, 4.2, 45.0)] {
        t.enter(((z - Z0) / SEG) as usize);
        let hw = t.bar(((z - Z0) / SEG) as usize).wide(y);
        let p = t.plate(v(x * hw, y, z));
        let q = t.b.part("Side lock", Style::Door, Bay::Workshop, Mat::Paint, k.gold, vec![Prim::new(Form::Box, v(0.72, 1.2, 0.09))], v(x * (hw + 0.11), y, z), Q::axes(Y.cross(X * x), Y, X * x));
        for e in [-1.0f32, 1.0] { t.b.join(q, p, v(x * (hw + 0.1), y + e * 1.6, z)); }
    }
    for (y, a, b) in [(-1.2f32, -84.0f32, -66.0f32), (-1.2, -60.0, -42.0), (3.0, 24.0, 66.0)] { for x in [-1.0f32, 1.0] { if y > 0.0 && x > 0.0 { continue; } let mut z = a + 3.0; while z < b {
        t.enter(((z - Z0) / SEG) as usize);
        let hw = t.bar(((z - Z0) / SEG) as usize).wide(y);
        let p = t.plate(v(x * hw, y, z));
        let q = t.b.bx("Side rail", Style::Rail, Bay::Press, Mat::Paint, c(0xc98f1e), v(x * (hw + 0.115), y, z), v(0.1, 0.05, 2.6));
        t.b.join(q, p, v(x * (hw + 0.1), y + 0.5, z));
        z += 6.0;
    } } }
}
/// The waist: long braces from the chapel to the boat hall, and radiators for the ember's heat.
fn waist(t: &mut Kit, k: &Ink) {
    let (z0, z1) = (t_z(19) + 0.31, t_z(23) - 0.31);
    t.enter(20);
    for (x, y) in [(8.6f32, 7.4f32), (-8.6, 7.4), (9.4, -7.6), (-9.4, -7.6)] {
        let q = t.b.beam("Truss brace", Style::Truss, Bay::Press, Mat::Steel, k.steel, v(x, y, z0), v(x, y, z1), 0.3, 0.3);
        for z in [z0, z1] { let p = t.plate(v(x, y, z)); t.b.join(q, p, v(x + x.signum() * 0.8, y, z)); }
    }
    for s in [-1.0f32, 1.0] { for n in 0..3 {
        let z = t_z(19) + 4.6 + n as f32 * 7.4;
        t.enter(((z - Z0) / SEG) as usize);
        // out and up on a boom, in two leaves
        let dir = v(s * 0.8, 0.6, 0.0);
        let foot = v(s * 3.35, 5.6, z);
        let p = t.plate(foot);
        let boom = t.b.beam("Radiator boom", Style::Beam, Bay::Press, Mat::Steel, k.steel, foot + dir * 0.12, foot + dir * 22.6, 0.26, 0.26);
        t.b.join(boom, p, foot + v(0.0, 0.8, 0.5));
        for m in 0..3 {
            let c = foot + dir * (4.6 + m as f32 * 6.3);
            let up = Z.cross(dir) * s;
            let q = t.b.part("Heat radiator", Style::Radiator, Bay::Workshop, Mat::Steel, k.ivory, vec![Prim::new(Form::Box, v(3.08, 0.09, 3.4))], c + up * 0.36, Q::axes(dir * s, up, Z));
            for e in [-1.0f32, 1.0] { t.b.join(q, boom, c + dir * (e * 1.8) + up * 0.2 + Z * 0.7); }
        }
    } }
}
/// Vents, hatches, rails and shields, each where the rooms below need one.
fn fittings(t: &mut Kit, k: &Ink) {
    // the stokers' stacks, in a row, and what they breathe through
    for (n, z) in [71.0f32, 77.5, 84.0, 90.5].into_iter().enumerate() {
        t.enter(((z - Z0) / SEG) as usize);
        let top = t.bar(31).cy + t.bar(31).hh;
        let x = if n % 2 == 0 { -2.2 } else { 2.2 };
        let p = t.plate(v(x, top, z));
        let h = [2.6f32, 3.4, 3.4, 2.4][n];
        let q = t.b.rod("Vent stack", Style::Tube, Bay::Press, Mat::Dark, c(0x3a3532), v(x, top + 0.01, z), v(x, top + h * 2.0, z), 1.35, 1.1);
        for s in [-1.0f32, 1.0] { t.b.join(q, p, v(x + s * 2.0, top + 0.1, z)); }
    }
    // heat shields stand off both sides of the melting hall
    for s in [-1.0f32, 1.0] { for n in 0..3 {
        let z = 70.0 + n as f32 * 5.4;
        t.enter(((z - Z0) / SEG) as usize);
        let p = t.plate(v(s * 12.0, -2.2, z));
        let sd = t.b.bx("Shield mount", Style::Pylon, Bay::Press, Mat::Steel, k.grey, v(s * 12.42, -2.2, z), v(0.4, 0.5, 1.2));
        t.b.join(sd, p, v(s * 12.2, -1.2, z));
        let q = t.b.part("Heat shield", Style::Bulkhead, Bay::Workshop, Mat::Steel, k.steel, vec![Prim::new(Form::Plate([-2.6, 2.6, -2.6, 2.6]), v(2.6, 0.06, 3.0))], v(s * 12.9, -2.2, z), Q::axes(Z, X * s, Z.cross(X * s)));
        t.b.join(q, sd, v(s * 12.8, -1.2, z + 1.0));
    } }
    // on the roof and the flanks: over wash rooms, galley, shafts and locks
    let set: [(&'static str, f32, f32, f32, V3); 22] = [
        ("Vent cowl", -4.0, 14.0, -86.0, v(0.7, 0.5, 0.9)), ("Vent cowl", 5.0, 14.0, -48.0, v(0.7, 0.5, 0.9)), ("Vent cowl", -5.0, 14.0, -39.0, v(1.1, 0.8, 1.3)), ("Vent cowl", -2.0, 14.0, -33.5, v(1.1, 0.8, 1.3)), ("Vent cowl", -5.5, 14.0, -28.0, v(0.8, 0.6, 1.0)),
        ("Deck hatch", -3.6, 14.0, -80.0, v(0.8, 0.14, 0.8)), ("Deck hatch", -3.6, 14.0, -51.0, v(0.8, 0.14, 0.8)), ("Deck hatch", 3.8, 14.0, -66.0, v(0.8, 0.14, 0.8)),
        ("Roof light", 5.0, 14.0, -36.0, v(1.6, 0.5, 2.6)), ("Roof light", 5.0, 14.0, -30.0, v(1.6, 0.5, 2.6)),
        ("Deck hatch", 6.0, 16.0, 33.0, v(1.2, 0.16, 1.2)), ("Vent cowl", -7.0, 16.0, 30.0, v(0.9, 0.7, 1.1)), ("Vent cowl", -7.0, 16.0, 44.0, v(0.9, 0.7, 1.1)), ("Crane housing", 9.0, 16.0, 39.0, v(1.8, 1.0, 2.4)), ("Crane housing", 9.0, 16.0, 53.0, v(1.8, 1.0, 2.4)),
        ("Hand rail", 7.2, 14.0, -60.0, v(0.05, 0.45, 5.0)), ("Hand rail", -7.2, 14.0, -72.0, v(0.05, 0.45, 5.0)), ("Hand rail", 7.2, 14.0, -78.0, v(0.05, 0.45, 5.0)), ("Hand rail", 11.0, 16.0, 46.0, v(0.05, 0.45, 5.4)), ("Hand rail", -11.0, 16.0, 36.0, v(0.05, 0.45, 5.4)), ("Hand rail", -11.0, 16.0, 56.0, v(0.05, 0.45, 5.4)),
        ("Deck hatch", 5.4, 14.0, 88.0, v(0.8, 0.14, 0.8)),
    ];
    for (name, x, y, z, h) in set {
        t.enter(((z - Z0) / SEG) as usize);
        let top = { let b = t.bar(((z - Z0) / SEG) as usize); b.cy + b.hh };
        let _ = y;
        let p = t.plate(v(x, top, z));
        let (style, mat, bay, tint) = match name { "Vent cowl" => (Style::Pump, Mat::Paint, Bay::Workshop, k.steel), "Deck hatch" => (Style::Pylon, Mat::Paint, Bay::Workshop, k.oxide), "Roof light" => (Style::Glass, Mat::Glass, Bay::Vault, c(0xbfd9e6)), "Hand rail" => (Style::Rail, Mat::Paint, Bay::Press, k.gold), _ => (Style::Pylon, Mat::Paint, Bay::Press, k.gold) };
        let q = t.b.bx(name, style, bay, mat, tint, v(x, top + h.y + 0.01, z), h);
        t.b.join(q, p, v(x + h.x + 0.4, top + 0.2, z));
    }
    // two arms with a pad each, for boats too many for the hall
    for z in [t_z(23) + 2.6, t_z(30) - 2.6] {
        t.enter(((z - Z0) / SEG) as usize);
        let p = t.plate(v(14.5, 0.8, z));
        let root = t.b.bx("Docking arm root", Style::Pylon, Bay::Press, Mat::Paint, k.oxide, v(15.32, 0.8, z), v(0.8, 1.1, 1.1));
        for s in [-1.0f32, 1.0] { t.b.join(root, p, v(14.6, 0.8 + s * 1.7, z)); }
        let arm = t.b.beam("Docking arm", Style::Truss, Bay::Press, Mat::Steel, k.gold, v(16.14, 0.8, z), v(28.0, 0.8, z), 0.5, 0.5);
        t.b.join(arm, root, v(16.2, 1.9, z));
        let pad = t.b.bx("Docking pad", Style::Fender, Bay::Workshop, Mat::Rubber, k.black, v(28.42, 0.8, z), v(0.4, 1.5, 1.5));
        t.b.join(pad, arm, v(28.0, 1.8, z));
    }
}
/// Four engines close round the engine house and one in the middle, with four tanks and one purge port.
fn engines(t: &mut Kit, k: &Ink) {
    let end = t_z(t.segs);
    t.enter(t.segs - 1);
    let red = k.red;
    let mut blocks = vec![];
    for x in [-1.0f32, 1.0] { for y in [4.6f32, -4.6] {
        // the pylon sits where the round hull faces outwards
        let hull = t.plate(v(x * 8.0, y * 0.575, end - 3.0));
        let py = t.b.bx("Engine pylon", Style::Pylon, Bay::Press, Mat::Paint, k.black, v(x * 8.75, y * 0.575, end - 3.0), v(0.74, 0.7, 2.4));
        for z in [-1.6f32, 1.6] { t.b.join(py, hull, v(x * 8.1, y * 0.575 + y.signum(), end - 3.0 + z)); }
        let (ex, r) = (x * 11.6, 2.45f32);
        let e = t.b.rod("Engine block", Style::Engine, Bay::Workshop, Mat::Steel, k.steel, v(ex, y, end - 7.0), v(ex, y, end + 1.0), r, r);
        t.b.join(e, py, v(x * 9.6, y * 0.575 + y.signum(), end - 3.0));
        let e2 = t.b.rod("Engine block", Style::Engine, Bay::Workshop, Mat::Steel, k.steel, v(ex, y, end + 1.02), v(ex, y, end + 8.0), r, r);
        t.b.join(e2, e, v(ex, y + 3.0 * y.signum(), end + 1.0));
        let bell = t.b.bell("Engine bell", v(ex, y, end + 8.02), v(ex, y, end + 14.0), 1.3, 3.3);
        t.b.join(bell, e2, v(ex + x * 1.6, y + 1.5, end + 8.4));
        blocks.push((x, y, e, ex));
    } }
    // the middle one is the first engine the ship had, and the biggest
    let back = t.plate(v(0.5, 1.0, end + 4.4));
    let m0 = t.b.rod("Engine block", Style::Engine, Bay::Workshop, Mat::Steel, k.grey, v(0.0, 0.0, end + 4.32), v(0.0, 0.0, end + 10.0), 3.4, 3.4);
    t.b.join(m0, back, v(2.0, 3.6, end + 4.4));
    let other = t.plate(v(-1.5, 1.0, end + 4.4));
    t.b.join(m0, other, v(-2.0, 3.6, end + 4.4));
    let b0 = t.b.bell("Engine bell", v(0.0, 0.0, end + 10.02), v(0.0, 0.0, end + 18.0), 2.0, 4.6);
    t.b.join(b0, m0, v(2.4, 1.5, end + 10.2));
    // two fuel tanks a side against the stokers' deck, one line, one purge port
    let low = t.bar(33).cy - t.bar(33).hh;
    let pz = end - 20.6;
    let belly = t.plate(v(0.0, low, pz));
    t.enter(33);
    let port = t.b.bx("Purge port", Style::Pump, Bay::Workshop, Mat::Paint, k.oxide, v(0.0, low - 0.37, pz), v(0.4, 0.35, 0.4));
    t.b.role(port, Role::Purge);
    t.b.label(port, "PURGE");
    t.b.join(port, belly, v(0.9, low - 0.2, pz));
    for x in [-1.0f32, 1.0] {
        let m = |p: V3| v(p.x * x, p.y, p.z);
        let mut valves = vec![];
        let ty = 3.4f32;
        for z in [end - 34.0, end - 25.0] {
            t.enter(((z - Z0) / SEG) as usize);
            let hull = t.plate(m(v(12.0, ty, z)));
            let sd = t.b.bx("Tank saddle", Style::Pylon, Bay::Press, Mat::Steel, k.grey, m(v(12.42, ty, z)), v(0.4, 0.7, 1.4));
            t.b.join(sd, hull, m(v(12.2, ty + 1.2, z)));
            t.b.join(sd, hull, m(v(12.2, ty - 1.2, z)));
            let q = t.b.rod("Fuel tank", Style::Tank, Bay::Workshop, Mat::Steel, k.ivory, m(v(14.45, ty, z - 3.2)), m(v(14.45, ty, z + 3.2)), 1.62, 1.62);
            t.b.role(q, Role::Tank);
            t.b.join(q, sd, m(v(13.0, ty + 1.4, z)));
            let vl = t.b.rod("Fuel valve", Style::Valve, Bay::Workshop, Mat::Paint, red, m(v(14.45, ty, z + 3.22)), m(v(14.45, ty, z + 3.62)), 0.26, 0.26);
            t.b.role(vl, Role::FuelValve);
            t.b.join_as(vl, q, m(v(15.2, ty + 0.6, z + 3.4)), Kind::Collar, Line::Fuel);
            valves.push((vl, z + 3.62));
        }
        let fuel = |t: &mut Kit, p: &[V3]| { let p: Vec<V3> = p.iter().map(|&q| m(q)).collect(); t.b.run("Fuel line", Role::FuelLine, &p, 0.11, red) };
        // forward tank: out and under the after one, to the junction
        let j = v(14.45, 1.2, end - 20.2);
        let a = fuel(t, &[v(14.45, ty, valves[0].1 + 0.02), v(14.45, 1.2, valves[0].1 + 0.9), j - Z * 0.02]);
        t.b.join_as(a, valves[0].0, m(v(15.1, ty + 0.4, valves[0].1)), Kind::Collar, Line::Fuel);
        let e = fuel(t, &[v(14.45, ty, valves[1].1 + 0.02), v(14.45, ty - 0.3, valves[1].1 + 0.4), j + v(0.0, 0.25, 0.2)]);
        t.b.join_as(e, valves[1].0, m(v(15.1, ty + 0.4, valves[1].1)), Kind::Collar, Line::Fuel);
        t.b.join_as(e, a, m(j + v(0.6, 0.3, 0.0)), Kind::Collar, Line::Fuel);
        let cross = fuel(t, &[j + v(-0.12, -0.12, 0.0), v(13.4, -5.6, pz), v(8.9, low - 0.35, pz), v(0.46, low - 0.35, pz)]);
        t.b.join_as(cross, a, m(j + v(0.3, -0.5, -0.2)), Kind::Collar, Line::Fuel);
        t.b.join_as(cross, port, m(v(0.7, low - 0.9, pz)), Kind::Collar, Line::Fuel);
        for &(ex, ey, blk, bx) in &blocks {
            if ex != x { continue; }
            let q = v(bx.abs() + 0.8, ey, 0.0);
            let l = fuel(t, &[j + v(0.12, if ey > 0.0 { 0.1 } else { -0.1 }, 0.1), v(q.x, q.y, end - 9.0), v(q.x, q.y, end - 7.06)]);
            t.b.join_as(l, a, m(j + v(0.6, if ey > 0.0 { 0.4 } else { -0.4 }, 0.1)), Kind::Collar, Line::Fuel);
            t.b.join_as(l, blk, m(v(q.x + 0.5, ey + 0.3, end - 7.3)), Kind::Collar, Line::Fuel);
        }
    }
}

/// What breaks the long passages: places where the pipes cross low and then high, stacks that one goes round, and the
/// stretch where the main water trunk froze, burst and came down.
fn broken(t: &mut Kit, k: &Ink) {
    let (ws, at) = (Bay::Workshop, |deck, lane, seg| Cell { deck, lane, seg });
    for c in [at(1, 2, 11), at(2, 2, 3), at(2, 2, 22), at(3, 2, 0), at(4, 2, 0)] {
        t.put(c, "Pipe step", Style::Battery, Bay::Press, Mat::Dark, k.grey, 0.0, 0.4, 0.0, v(1.175, 0.72, 0.22)).expect("no room for the step");
        t.dangle(c, "Pipe drop", Bay::Press, Mat::Dark, k.grey, 0.0, 0.0, v(1.2, 0.78, 0.22)).expect("no beam for the drop");
    }
    for (s, u, w) in [(24usize, -1.0f32, -0.5f32), (24, 1.0, 0.5), (27, 1.0, -0.5), (27, -1.0, 0.5)] { t.put(at(0, 2, s), "Net stack", Style::Crate, ws, Mat::Wood, k.wood, u, w, 0.0, v(0.72, 1.1, 0.5)); }
    // where a passage goes round something there is a cupboard on the inner side, so one cannot see down it slantwise
    for c in t.spaces.iter().filter(|s| s.kind == b'.').flat_map(|s| s.cells.clone()).collect::<Vec<_>>() {
        if c.lane == 2 || t.at(c.deck as i32, c.lane as i32, c.seg as i32 - 1) != b'.' || t.at(c.deck as i32, c.lane as i32, c.seg as i32 + 1) != b'.' { continue; }
        let (lo, hi) = t.space(c);
        for w in [-0.8f32, 0.8] { t.put(c, "Passage press", Style::Locker, ws, Mat::Wood, k.wood, if c.lane == 1 { 1.0 } else { -1.0 }, w, 0.0, v((hi.x - lo.x) * 0.235, 1.38, 0.3)).expect("no room for the press"); }
    }
    let c = at(5, 2, 8);
    t.closed.push(c);
    let (f, p) = t.spot(c, 0.0, 0.0, 0.0, v(1.12, 0.6, 2.3)).expect("no room for the fallen trunk");
    let lean = |y: f32, x: f32, z: f32, a: f32| Prim::new(Form::Box, v(0.5, 0.34, 2.1)).at(v(x, y, z), Q::axis(X, a));
    let q = t.b.part("Fallen water trunk", Style::Battery, Bay::Press, Mat::Steel, k.steel, vec![Prim::new(Form::Box, v(1.12, 0.6, 2.3)), lean(1.15, -0.55, 0.2, 0.13), lean(1.15, 0.55, -0.2, -0.13)], p, QI);
    t.b.join(q, f, p + v(1.4, -0.5, 0.0));
}

/// Doors in the doorways: most stand open, as they were left.
fn doors(t: &mut Kit, k: &Ink) {
    for (n, w) in t.ways.clone().into_iter().enumerate() {
        let room = if t.of(w.from) == b'.' { w.to } else { w.from };
        let kind = t.of(room);
        if w.low { continue; }
        // shafts and halls stand open; rooms have doors
        if kind == b'^' || kind.is_ascii_uppercase() { continue; }
        let (name, tint) = match kind { b'b' | b'2' | b'c' | b'y' | b'3' | b'u' => ("Cabin door", k.gold), b'e' | b'm' | b'p' | b'f' => ("Machine door", k.oxide), _ => ("Room door", k.ivory) };
        // no door hangs on the side of the nave, where the boards are
        t.door(w, name, tint, n % 3 != 0, if t.of(w.to) == b'C' { -1.0 } else { 1.0 }, if n % 2 == 0 { 1.0 } else { -1.0 });
    }
}

/// The lamps of a room that people lived in: a big soft light for every three stretches of it, from a lamp that is there to be
/// seen. In a cabin it is the strip under the boards over the beds.
fn home(t: &mut Kit, s: &Space) -> bool {
    let brass = c2(0xa9843f);
    let (col, fill, name, rod, h) = match s.kind {
        b'b' | b'2' => (v(1.0, 0.72, 0.42) * 5.0, 0.012, "Cabin canopy", 0.0, ZERO),
        b'c' => (v(1.0, 0.70, 0.38) * 8.0, 0.012, "Ceiling lamp", 0.0, v(0.3, 0.07, 0.3)),
        b'v' | b'j' => (v(1.0, 0.80, 0.55) * 11.0, 0.016, "Hanging lamp", 0.3, v(0.24, 0.14, 0.24)),
        b'1' | b'i' | b'h' | b'g' | b'o' => (v(1.0, 0.80, 0.55) * 8.5, 0.010, "Hanging lamp", 0.3, v(0.24, 0.14, 0.24)),
        b'y' | b'3' | b'u' => (v(1.0, 0.82, 0.62) * 8.0, 0.012, "Ceiling lamp", 0.0, v(0.3, 0.07, 0.3)),
        b'q' | b'w' | b'l' | b't' | b's' | b'k' | b'd' => (v(1.0, 0.92, 0.78) * 6.5, 0.010, "Ceiling lamp", 0.0, v(0.3, 0.07, 0.3)),
        b'T' => (v(1.0, 0.78, 0.50) * 17.0, 0.007, "Hanging lamp", 2.1, v(0.34, 0.2, 0.34)),
        _ => return false,
    };
    let (mut lo, mut hi) = (v(1e9, 1e9, 1e9), v(-1e9, -1e9, -1e9));
    for c in &s.cells { let (l, h) = t.space(*c); lo = lo.min(l); hi = hi.max(h); }
    let (a, b) = out(s, lo - v(0.1, 0.2, 0.2), hi + v(0.1, 0.4, 0.2));
    let (s0, s1) = (s.cells.iter().map(|c| c.seg).min().unwrap(), s.cells.iter().map(|c| c.seg).max().unwrap());
    let top = s.cells.iter().map(|c| c.deck).min().unwrap();
    if name == "Cabin canopy" {
        // boards hung low between the two cross walls, over the beds
        let c = *s.cells.iter().find(|c| c.lane == 0 || c.lane == 4).unwrap_or(&s.cells[0]);
        let ends: Vec<usize> = [c.seg.wrapping_sub(1), c.seg].iter().filter_map(|&z| t.walls.get(&(c.deck, c.lane, z, false)).copied()).collect();
        let (l, h) = t.space(c);
        let ends: Vec<usize> = ends.into_iter().filter(|&w| { let z = t.b.parts[w].pos.z; let e = if z > t.z(c.seg) + 1.0 { -0.056 } else { 0.056 }; t.b.parts[w].sdf(v((l.x + h.x) * 0.5, l.y + 2.36, z + e)).0 < 0.03 }).collect();
        let half = v((h.x - l.x) * 0.5 - 0.12, 0.03, SEG * 0.5 - 0.056);
        if !ends.is_empty() {
            t.enter(c.seg);
            let p = v((l.x + h.x) * 0.5, l.y + 2.36, t.z(c.seg) + SEG * 0.5);
            let q = t.b.bx(name, Style::Pylon, Bay::Workshop, Mat::Wood, c2(0xb39a72), p, half);
            for w in ends { let z = t.b.parts[w].pos.z; t.b.join(q, w, v(p.x, p.y - 0.4, z + (p.z - z) * 0.05)); }
            shine(t, q, v((lo.x + hi.x) * 0.5, p.y - 0.25, p.z), col, (a, b), 11.0, 2.0, fill);
            return true;
        }
    }
    let mut n = s0;
    while n <= s1 {
        let e = (n + 2).min(s1);
        let mut row: Vec<Cell> = s.cells.iter().copied().filter(|c| c.deck == top && (n..=e).contains(&c.seg)).collect();
        let m = (n + e) as f32 * 0.5 + 0.1;
        row.sort_by(|a, b| (a.seg as f32 - m).abs().total_cmp(&(b.seg as f32 - m).abs()).then(a.lane.cmp(&b.lane)));
        let free = |c: &Cell| !t.walls.contains_key(&(c.deck, c.lane, c.seg, false));
        row.sort_by_key(|c| !free(c));
        let (name, rod, h) = if name == "Cabin canopy" || !free(&row[0]) { ("Ceiling lamp", 0.0, v(0.3, 0.07, 0.3)) } else { (name, rod, h) };
        // over the long table there is one for each stretch of each arm, and the middle one stands for them all
        let mut lit = None;
        if s.kind == b'T' { for c in &row { let (l, h1) = t.space(*c); let x = if c.lane == 3 { 3.9f32 } else { 8.0 }; let q = t.dangle(*c, name, Bay::Vault, Mat::Copper, brass, (x - l.x) / (h1.x - l.x) * 2.0 - 1.0, rod, h); lit = lit.or(q); } }
        else { for c in &row { lit = t.dangle(*c, name, Bay::Vault, Mat::Copper, brass, 0.0, rod, h); if lit.is_some() { break; } } }
        if let Some(q) = lit {
            let p = t.b.parts[q].pos;
            let c = row.iter().fold(ZERO, |a, c| { let (l, h) = t.space(*c); a + (l + h) * 0.5 }) * (1.0 / row.len() as f32);
            shine(t, q, v(c.x, p.y - h.y - 0.25, c.z), col, (a, b), if s.kind == b'T' { 20.0 } else { 15.0 }, if s.kind == b'T' { 7.0 } else { 3.0 }, fill);
        }
        n = e + 1;
    }
    true
}
/// A room by the hull is lit as far as the plates of it.
fn out(s: &Space, mut a: V3, mut b: V3) -> (V3, V3) { let by = |o: usize, i: usize| s.cells.iter().any(|c| c.lane == o || c.lane == i && (c.seg < 4 || (19..23).contains(&c.seg) || c.seg > 34)); if by(0, 1) { a.x -= 1.4; } if by(4, 3) { b.x += 1.4; } (a, b) }
#[allow(clippy::too_many_arguments)]
fn shine(t: &mut Kit, part: usize, at: V3, col: V3, (lo, hi): (V3, V3), reach: f32, soft: f32, fill: f32) {
    t.b.lamp(part, at, -Y, col, lo, hi);
    let l = t.b.lamps.last_mut().unwrap();
    (l.reach, l.soft, l.fill) = (reach, soft, fill);
}
/// A work light in every third stretch of passage and one in each room. Each hall has one strong light with a reason to be
/// there, bright enough to show its shape from any door: the ember, the flood over the boats, the furnace, the table lamp.
fn lights(t: &mut Kit) {
    // the forepeak ahead of the wheel is lit from the middle console
    if let Some(q) = t.b.parts.iter().position(|p| p.name == "Helm console" && p.pos.x.abs() < 0.5) { shine(t, q, v(0.0, 5.4, Z0 - 2.0), v(1.0, 0.82, 0.58) * 13.0, (v(-9.0, 2.6, Z0 - 16.0), v(9.0, 9.0, Z0 + 1.0)), 16.0, 3.0, 0.01); }
    let (warm, amber, cold) = (v(1.0, 0.76, 0.48) * 5.0, v(1.0, 0.5, 0.22) * 6.0, v(0.8, 0.9, 1.0) * 5.0);
    for s in t.spaces.clone() {
        if home(t, &s) { continue; }
        if s.cells.len() > 5 { if let Some((name, near, up, col, reach)) = match s.kind {
            b'C' => Some(("Ember", v(0.0, -4.0, -9.0), 1.9, v(1.0, 0.55, 0.26) * 62.0, 30.0)),
            b'H' => Some(("Deck beam", v(0.0, 3.0, 45.0), -0.5, v(0.86, 0.94, 1.0) * 95.0, 36.0)),
            b'K' => Some(("Crucible", v(0.0, -5.0, 80.0), 2.0, v(1.0, 0.5, 0.2) * 62.0, 26.0)),
            b'M' => Some(("Deck beam", v(0.0, 3.0, 105.0), -0.5, v(1.0, 0.66, 0.4) * 32.0, 18.0)),
            _ => None,
        } {
            let p = (0..t.b.parts.len()).filter(|&i| t.b.parts[i].name == name).min_by(|&a, &b| (t.b.parts[a].pos - near).len().total_cmp(&(t.b.parts[b].pos - near).len())).unwrap();
            let (mut a, mut b) = (v(1e9, 1e9, 1e9), v(-1e9, -1e9, -1e9));
            for c in &s.cells { let (l, h) = t.space(*c); a = a.min(l); b = b.max(h); }
            let at = t.b.parts[p].pos + Y * up;
            let (a, b) = out(&s, a - v(0.3, 0.2, 0.3), b + v(0.3, 0.5, 0.3));
            shine(t, p, at, col, (a, b), reach, 2.0, if s.kind == b'H' { 0.0025 } else { 0.0012 });
        } }
        let every = match s.kind { b'.' => 3, b'^' => 9, b'C' | b'K' | b'H' | b'M' | b'T' => 5, _ => 4 };
        let col = match s.kind { b'C' | b'K' | b'M' => amber, b'H' | b'k' | b'x' | b'f' | b'p' => cold, _ => warm };
        for (n, c) in s.cells.iter().enumerate() {
            // where a shaft or a side way meets the passage there is always a lamp, and a brighter one
            let cross = s.kind == b'.' && t.ways.iter().any(|w| (w.from == *c && t.of(w.to) == b'^') || (w.to == *c && t.of(w.from) == b'^') || c.lane == 2 && (t.at(c.deck as i32, 1, c.seg as i32) == b'.' || t.at(c.deck as i32, 3, c.seg as i32) == b'.'));
            if !cross && n % every != every / 2 && !(s.cells.len() <= every / 2 && n == 0) { continue; }
            let (lo, hi) = t.space(*c);
            // hang it from the beam at the end of the cell, or the wall if there is no beam
            let side = [-2, -1, 1, 1, 2][c.lane];
            if c.deck == 0 { continue; }
            let Some(&p) = t.beams.get(&(c.deck - 1, c.seg + 1, side)) else { continue };
            let at = v((lo.x + hi.x) * 0.5, hi.y - 0.06, hi.z - 0.12);
            // the light stays in its own room
            let same = |d: i32, l: i32, z: i32| t.at(c.deck as i32 + d, c.lane as i32 + l, c.seg as i32 + z) == s.kind;
            let (mut a, mut b) = (lo - v(0.05, 0.1, 0.2), hi + v(0.05, 0.4, 0.2));
            for l in 1..5 { if (1..=l).all(|m| same(0, -m, 0)) { a.x = t.span(c.deck, c.lane - l as usize, c.seg).0; } if (1..=l).all(|m| same(0, m, 0)) { b.x = t.span(c.deck, c.lane + l as usize, c.seg).1; } }
            for z in 1..4 { if (1..=z).all(|m| same(0, 0, -m)) { a.z -= SEG; } if (1..=z).all(|m| same(0, 0, m)) { b.z += SEG; } }
            for d in 1..4 { if s.kind.is_ascii_uppercase() || s.kind == b'^' { if (1..=d).all(|m| same(m, 0, 0)) { a.y -= HIGH; } if (1..=d).all(|m| same(-m, 0, 0)) { b.y += HIGH; } } }
            t.b.lamp(p, at, v(0.0, -1.0, -0.3), if cross { col * 1.5 } else { col }, a, b);
            if cross { t.b.lamps.last_mut().unwrap().reach = 13.0; }
        }
    }
}
