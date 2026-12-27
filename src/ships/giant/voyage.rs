//! The last voyage of the Vigil, as the rooms tell it. docs/ships/hundredth-winter.md has the whole of it, and the
//! words here are the words there: a test holds the two against each other. Story 0 is the spill, 1 the bad bins, 2 the
//! light bars. Everything in a story belongs together, so nothing is ever taken from two of them.
use super::kit::*;
use super::vigil::Ink;
use super::super::*;

fn at(deck: usize, lane: usize, seg: usize) -> Cell { Cell { deck, lane, seg } }

/// The places that a story has shut. The way round is always the next deck up.
pub(super) fn close(t: &mut Kit, k: &Ink, story: u8) {
    let ws = Bay::Workshop;
    match story {
        // brass ran under both doors of the last stretch of the hall and set there
        0 => {
            let c = at(5, 2, 34);
            t.closed.push(c);
            t.put(c, "Set brass", Style::Pylon, Bay::Vault, Mat::Copper, k.gold, 0.0, 0.0, 0.0, v(1.1, 0.14, 2.5));
            for w in t.ways.clone() {
                if w.from != c && w.to != c { continue; }
                t.enter(34);
                let rot = t.b.parts[w.wall].rot;
                let side = if w.from == c { -1.0 } else { 1.0 };
                let z = rot.rot(Z) * side;
                let q = t.b.part("Door set in brass", Style::Door, ws, Mat::Paint, k.oxide, vec![Prim::new(Form::Box, v(0.63, 1.11, 0.055))], w.at + z * 0.115, rot);
                t.b.join(q, w.wall, w.at + z * 0.05 + Y * 1.5);
            }
        }
        // the sick are behind these
        1 => {
            t.closed.extend([at(4, 2, 7), at(4, 2, 8)]);
            for (s, w) in [(7usize, -1.0f32), (8, 1.0)] { t.put(at(4, 2, s), "Barrier", Style::Fender, ws, Mat::Wood, k.wood, 0.0, w, 0.0, v(1.17, 1.3, 0.05)); }
            for (l, w) in [(3usize, -0.9f32), (3, 0.9), (4, -0.9), (4, 0.9)] { t.put(at(4, l, 7), "Sick bed", Style::Bunk, ws, Mat::Dark, k.ivory, 0.0, w, 0.0, v(0.45, 0.42, 1.0)); }
        }
        // what the vote saved from the hearth, packed in tight
        _ => {
            t.closed.extend([at(4, 2, 20), at(4, 2, 21)]);
            let c = [("Saved loom", k.wood, 0.62f32), ("Saved trunk", k.green, 0.42), ("Saved clock case", k.gold, 0.55), ("Saved chairs", k.oxide, 0.5), ("Saved music chest", k.wood, 0.45), ("Saved cradle", k.ivory, 0.4)];
            for (n, s) in [20usize, 21].into_iter().enumerate() { for row in 0..4 { for x in 0..2 {
                let (a, b) = (c[(n * 3 + row * 5 + x * 2) % 6], c[(n * 3 + row * 5 + x * 2 + 1) % 6]);
                let (u, w) = (x as f32 * 2.0 - 1.0, row as f32 * 0.6 - 0.9);
                let (h0, h1) = (v(0.56, a.2, 0.7), v(0.54, (1.27 - a.2).min(b.2 + 0.25), 0.66));
                let Some(q) = t.put(at(4, 2, s), a.0, Style::Crate, ws, Mat::Wood, a.1, u, w, 0.0, h0) else { continue };
                let p = t.b.parts[q].pos + Y * (h0.y + h1.y + 0.004);
                let e = t.b.bx(b.0, Style::Crate, ws, Mat::Wood, b.1, p, h1);
                t.b.join(e, q, p + v(-u * 0.9, -h1.y, 0.0));
            } } }
        }
    }
}
/// The crucible that tipped, and the brass in front of it.
pub(super) fn spill(t: &mut Kit, k: &Ink) {
    let (y, s) = (t.floors[5], 33usize);
    let z = t.z(s) + 2.2;
    let Some(&f) = t.tiles.get(&(5, s, 2)) else { return };
    t.enter(s);
    let pot = t.b.part("Tipped crucible", Style::Spire, Bay::Workshop, Mat::Dark, k.black, vec![Prim::new(Form::Cone(0.9, 1.5), v(1.5, 1.5, 1.2))], v(-0.6, y + 1.505, z), Q::frame(X, Y));
    t.b.join(pot, f, v(0.5, y + 0.2, z - 0.8));
    t.put(at(5, 2, s), "Set brass", Style::Pylon, Bay::Vault, Mat::Copper, k.gold, 0.0, 1.0, 0.0, v(1.1, 0.07, 0.8));
}

/// Everything that tells the story in words or in things left where they were.
pub(super) fn tell(t: &mut Kit, k: &Ink, story: u8) {
    let (ws, va) = (Bay::Workshop, Bay::Vault);
    let (slate, wood, paper) = (c(0x2a2f33), k.wood, k.ivory);
    let of = |x: [&'static str; 3]| x[story as usize];
    // name, words, colour, cell, the way it is looked at, height of a line
    let mut all: Vec<(&'static str, &'static str, V3, Cell, V3, f32)> = vec![
        ("Slate", "~One crossing left\nLast one done.\nNine days to\nthe yard port.", slate, at(2, 1, 1), Z, 0.15),
        ("Course board", "Day 140 Tarn.\nDay 166 left.\nNo garden ship.", slate, at(3, 3, 1), -X, 0.15),
        ("Winter board", "Winter 100.\nWatch kept.", wood, at(2, 3, 2), X, 0.2),
        ("Course board", "Day 151.\nPilgrimage is in.\nHer ember is\nfailing too.", slate, at(3, 3, 2), -X, 0.13),
        ("Courier's note", "Garden ship turned back.\nBorder shut.", paper, at(3, 1, 1), X, 0.07),
        ("Tally board", "90 bins\nof 270", slate, at(4, 3, 13), -X, 0.2),
        ("Notice board", "38 off at Tarn.\nKeep their\nblankets dry.", wood, at(2, 3, 6), -X, 0.13),
        ("Notice board", "29 of the 38\nwere ours.", wood, at(1, 1, 32), X, 0.13),
        ("Notice board", "Kids get\nfull bowls.\nDon't ask.", wood, at(2, 1, 6), X, 0.13),
        ("Ration board", "~Two bowls\nOne bowl", slate, at(2, 1, 14), X, 0.2),
        ("Vote board", of(["Turn back 212.\nGo on and stay 61.", "Turn back 171.\nGo on and stay 45.", "Turn back 212.\nGo on and stay 61."]), slate, at(3, 3, 14), -X, 0.24),
        ("Last name plate", "Voyage 31.\nTurned back.\nAll ashore\nbut four.", k.gold, at(1, 3, 13), -X, 0.13),
        ("Notice board", "Short service.\nSit if you\nneed to.", wood, at(1, 1, 15), -Z, 0.13),
        ("Case plate", "Ash from the first hearth.\nOne jar each voyage.", k.gold, at(5, 1, 15), -Z, 0.1),
        ("Feed board", "Feed 6 and 6.\nJoss, Adel,\nWren, Tomas.", slate, at(5, 3, 18), Z, 0.17),
        ("Trunk tag", "Berth 40. Ines.\nTrunk left\nat Tarn.", paper, at(1, 3, 25), -X, 0.07),
        ("Watch board", of(["Only two on\ntilt again.\nNeed four.", "Nine sick.\nTwo of us.\nCan't keep up.", "Bars are light.\nWeigh them all."]), slate, at(1, 4, 32), -X, 0.15),
    ];
    let shut = of(["Brass set hard.\nGo up a deck.", "Closed.\nLeave food\nat the door.", "Not melting\nthese. Come and\nget yours."]);
    let (a, b) = [(at(5, 2, 33), at(5, 2, 35)), (at(4, 2, 6), at(4, 2, 9)), (at(4, 2, 19), at(4, 2, 22))][story as usize];
    all.push(("Door board", shut, wood, a, Z, 0.09));
    all.push(("Door board", shut, wood, b, -Z, 0.09));
    if story == 1 { all.push(("Bin board", "It was the grain.\nBins 4 to 9.\nDon't use.", k.red, at(4, 1, 13), X, 0.15)); }
    for (name, words, tint, c, dir, big) in all {
        let (lo, hi) = t.space(c);
        let m = v((lo.x + hi.x) * 0.5, lo.y + if name == "Case plate" { 2.1 } else { 1.5 }, (lo.z + hi.z) * 0.5 + dir.z * 1.8);
        let done = t.hang(name, words, tint, m, dir, big);
        assert!(done.is_some(), "no wall for {name} {words:?}");
    }
    // the empty cradles have a board each
    let gone = of(["14 hurt and\nthe kids.\nGone in.", "Took the worst\n20 in to port.", "Gone in to\nask for bars."]);
    for z in [37.2f32, 53.2] { t.hang("Cradle board", gone, wood, v(-0.6, t.floors[5] + 0.32, z), X, 0.09).expect("no cradle for its board"); }
    for (z, n) in [(29.2f32, "One.\nPatience."), (45.2, "Three.\nThrift."), (61.2, "Five.\nWarm Hands.")] { t.hang("Cradle name", n, wood, v(0.6, t.floors[5] + 0.32, z), -X, 0.12).expect("no cradle for its name"); }
    // why the small craft are still here
    t.hang("Boat board", "All the fuel is\nin Two and Four.\nThe rest are dry.", wood, v(5.0, t.floors[5] + 1.6, 26.0), -Z, 0.12).expect("no wall for the boat board");
    // no words on these
    t.hang("Voyage chart", "", paper, { let (lo, hi) = t.space(at(3, 0, 5)); v((lo.x + hi.x) * 0.5, lo.y + 1.5, (lo.z + hi.z) * 0.5) }, X, 0.3);

    // the children's shelf is still full; the stokers slept beside the ember at the end
    t.put(at(2, 1, 6), "Bowl shelf", Style::Table, va, Mat::Wood, k.wood, -0.6, 0.0, 0.0, v(0.25, 0.8, 0.7)).expect("no room");
    t.put(at(5, 1, 15), "Ash jar case", Style::Cells, va, Mat::Wood, k.wood, 0.0, -1.0, 0.0, v(1.7, 0.7, 0.2)).expect("no room");
    t.put(at(5, 3, 18), "Feed rack", Style::Tray, va, Mat::Steel, k.steel, -0.3, 0.55, 0.0, v(0.9, 0.55, 0.35)).expect("no room");
    for (u, w) in [(-0.9f32, -1.0f32), (0.9, -1.0), (-0.9, 0.5), (0.9, 0.5)] { t.put(at(5, 1, 18), "Stoker's bunk", Style::Bunk, ws, Mat::Dark, k.oxide, u, w, 0.0, v(0.45, 0.4, 1.0)).expect("no room"); }
    t.put(at(5, 3, 18), "Bowl bench", Style::Seat, ws, Mat::Wood, k.wood, -0.5, -0.6, 0.0, v(0.9, 0.24, 0.25)).expect("no room");
    // the ember's cooling runs back beside the melting hall
    let (x, y) = (5.72f32, t.floors[4] + 1.9);
    let mut last: Option<usize> = None;
    for s in 30..34usize {
        t.enter(s);
        let (a, b) = (t.z(s) + 0.2, t.z(s + 1) - 0.02 + if s < 33 { 0.2 } else { -0.4 });
        let q = t.b.run("Cooling main", Role::Plain, &[v(x, y, a), v(x, y, b - 0.02)], 0.14, k.blue);
        if let Some(&w) = t.walls.get(&(4, 3, s, true)) { t.b.join(q, w, v(x, y + 0.5, a + 1.6)); }
        if let Some(l) = last { t.b.join_as(q, l, v(x - 0.4, y, a - 0.01), Kind::Collar, Line::None); }
        if story == 0 && s == 32 { let p = t.b.rod("Pipe patch", Style::Tube, ws, Mat::Steel, k.steel, v(x, y, a + 2.4), v(x, y, a + 3.4), 0.2, 0.2); t.b.join(p, q, v(x - 0.4, y, a + 2.4)); }
        last = Some(q);
    }
    t.put(at(3, 0, 32), "Mould bench", Style::Table, ws, Mat::Steel, k.steel, -0.2, 0.0, 0.0, v(0.4, 0.45, 0.9)).map(|b| {
        if story == 2 { t.enter(32); let p = t.b.parts[b].pos + Y * (0.45 + 0.082); let q = t.b.bx("Split bar", Style::Pylon, va, Mat::Steel, k.steel, p, v(0.08, 0.08, 0.42)); t.b.join(q, b, p + v(0.3, -0.1, 0.0)); }
    });
}
