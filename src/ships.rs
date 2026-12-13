//! Five original wrecks, built from axis-aligned parts held together by seams.
use crate::math::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Shape { Box, Cyl(usize), Ball, Cone(usize, bool) }
/// Where a part is paid for.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Bay { Press = 0, Workshop = 1, Vault = 2 }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Role { Plain, Fuel, Coil, Ember, AirValve, FuelValve, Breaker }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mat { Paint = 0, Metal = 1, Glass = 2, Glow = 3, Leaf = 4, Stripe = 5, Crate = 6 }

#[derive(Clone, Debug)]
pub struct Part {
    pub name: &'static str, pub shape: Shape, pub bay: Bay, pub role: Role, pub mat: Mat,
    pub pos: V3, pub half: V3, pub color: V3, pub value: f32, pub mass: f32,
    pub sealed: bool, pub anchor: bool, pub alive: bool, pub body: usize, pub glow: f32, pub heat: f32,
    /// Heat left in each freshly cut face: -x +x -y +y -z +z.
    pub hot: [f32; 6],
    /// Faces left scorched by a cut.
    pub burnt: [bool; 6],
}
#[derive(Clone, Debug)]
pub struct Joint { pub a: usize, pub b: usize, pub pos: V3, pub half: V3, pub heat: f32, pub tough: f32, pub alive: bool }

pub struct ShipInfo { pub name: &'static str, pub kind: &'static str, pub blurb: &'static str, pub warn: &'static str, pub worth: f32, pub tough: f32 }
pub const SHIPS: [ShipInfo; 5] = [
    ShipInfo { name: "Mudlark", kind: "Harbour tug", blurb: "Small, simple and open at the back.", warn: "No hazards. A good place to learn.", worth: 1400.0, tough: 1.0 },
    ShipInfo { name: "Paper Heron", kind: "Mail courier", blurb: "Long wings and a hold full of undelivered post.", warn: "The cabin still holds air. Open the blue air valve before cutting it.", worth: 3000.0, tough: 1.5 },
    ShipInfo { name: "Tin Orchard", kind: "Greenhouse hauler", blurb: "Four glasshouses strung along one spine.", warn: "Live fuel. Close the red fuel valve before cutting near the round tanks.", worth: 5600.0, tough: 2.1 },
    ShipInfo { name: "Quiet Thunder", kind: "Storm surveyor", blurb: "A weather ship ringed with charged coils.", warn: "The coils arc every few seconds. Throw the breaker inside the hull.", worth: 9800.0, tough: 2.9 },
    ShipInfo { name: "Winter Assembly", kind: "Ember liner", blurb: "The last great liner, with its ember still burning.", warn: "Air, fuel and coils, plus an ember that overheats once it is cut loose.", worth: 19000.0, tough: 3.8 },
];

/// A bonus job: deliver `need` parts called `part` to the right bay. An empty name means lose nothing.
pub struct Job { pub text: &'static str, pub part: &'static str, pub need: u32, pub pay: u32 }
const fn job(text: &'static str, part: &'static str, need: u32, pay: u32) -> Job { Job { text, part, need, pay } }
pub const JOBS: [[Job; 3]; 5] = [
    [job("Deliver both tug engines", "Tug engine", 2, 120), job("Deliver the tool crate", "Tool crate", 1, 60), job("Lose nothing, salvage 75%", "", 1, 150)],
    [job("Deliver both courier engines", "Courier engine", 2, 250), job("Deliver the letter crates", "Letter crate", 3, 200), job("Lose nothing, salvage 75%", "", 1, 300)],
    [job("Deliver the lemon trees", "Lemon tree", 2, 350), job("Deliver the fuel tanks", "Fuel tank", 3, 500), job("Lose nothing, salvage 75%", "", 1, 550)],
    [job("Deliver the storm coils", "Storm coil", 6, 900), job("Deliver the storm glass", "Storm glass", 3, 500), job("Lose nothing, salvage 75%", "", 1, 900)],
    [job("Deliver the ember", "Ember", 1, 2000), job("Deliver the liner engines", "Liner engine", 4, 1200), job("Lose nothing, salvage 75%", "", 1, 1800)],
];

pub struct Ship { pub parts: Vec<Part>, pub joints: Vec<Joint>, pub rear: f32, pub wide: f32 }

const TH: f32 = 0.14;
fn c(h: u32) -> V3 { let f = |s: u32| (((h >> s) & 255) as f32 / 255.0).powf(2.2); v(f(16), f(8), f(0)) }

struct Seg { floor: usize, left: usize, right: usize, top: usize }
struct B { parts: Vec<Part>, joints: Vec<Joint>, tough: f32 }
impl B {
    fn p(&mut self, name: &'static str, shape: Shape, bay: Bay, mat: Mat, pos: V3, half: V3, color: V3) -> usize {
        let vol = half.x * half.y * half.z * 8.0 * match shape { Shape::Box => 1.0, Shape::Cyl(_) => 0.78, Shape::Ball => 0.52, Shape::Cone(..) => 0.3 };
        let (dens, worth) = match bay { Bay::Press => (42.0, 1.0), Bay::Workshop => (55.0, 2.4), Bay::Vault => (26.0, 3.0) };
        self.parts.push(Part { name, shape, bay, role: Role::Plain, mat, pos, half, color, value: worth * vol.powf(0.6), mass: (vol * dens).max(8.0),
            sealed: false, anchor: false, alive: true, body: 0, glow: 0.0, heat: 0.0, hot: [0.0; 6], burnt: [false; 6] });
        self.parts.len() - 1
    }
    fn hull(&mut self, name: &'static str, pos: V3, half: V3, color: V3) -> usize { self.p(name, Shape::Box, Bay::Press, Mat::Paint, pos, half, color) }
    fn mach(&mut self, name: &'static str, s: Shape, pos: V3, half: V3, color: V3) -> usize { self.p(name, s, Bay::Workshop, Mat::Metal, pos, half, color) }
    fn cargo(&mut self, name: &'static str, pos: V3, half: V3, color: V3) -> usize { self.p(name, Shape::Box, Bay::Vault, Mat::Crate, pos, half, color) }
    /// Put a seam where two touching parts meet, somewhere a laser can reach it.
    fn weld(&mut self, a: usize, b: usize) { self.weld_s(a, b, 1.0) }
    fn weld_s(&mut self, a: usize, b: usize, sign: f32) {
        let (p, q) = (&self.parts[a], &self.parts[b]);
        let (mut pos, mut o) = (ZERO, ZERO);
        for i in 0..3 {
            let lo = (p.pos[i] - p.half[i]).max(q.pos[i] - q.half[i]);
            let hi = (p.pos[i] + p.half[i]).min(q.pos[i] + q.half[i]);
            pos[i] = (lo + hi) * 0.5; o[i] = (hi - lo).abs() * 0.5;
        }
        let big = |i: usize| o[i] > 0.4;
        let axis = [p.shape, q.shape].iter().find_map(|s| if let Shape::Cyl(a) | Shape::Cone(a, _) = s { Some(*a) } else { None });
        let ball = p.shape == Shape::Ball || q.shape == Shape::Ball;
        let dims: Vec<usize> = (0..3).filter(|&i| big(i)).collect();
        if dims.len() >= 2 && !ball {
            // prefer running along a cylinder, otherwise the upper edge, otherwise the end
            let d = match axis { Some(a) if big(a) => a, _ => if big(1) { 1 } else { *dims.last().unwrap() } };
            pos[d] += o[d] * sign;
            o[d] = 0.1;
        }
        let mut half = ZERO;
        for i in 0..3 { half[i] = if o[i] <= 0.4 { (o[i] + 0.07).max(0.17) } else { 0.42 }; }
        self.joints.push(Joint { a, b, pos, half, heat: 0.0, tough: self.tough, alive: true });
    }
    fn fuselage(&mut self, z0: f32, n: usize, hw: f32, hh: f32, len: f32, cols: [V3; 3]) -> Vec<Seg> {
        let mut out: Vec<Seg> = vec![];
        for i in 0..n {
            let z = z0 + len * (i as f32 + 0.5);
            let hl = len * 0.5 - 0.015;
            let f = self.hull("Deck plate", v(0.0, -hh, z), v(hw, TH, hl), cols[1]);
            let l = self.hull("Side plate", v(-hw + TH, 0.0, z), v(TH, hh - TH, hl), cols[0]);
            let r = self.hull("Side plate", v(hw - TH, 0.0, z), v(TH, hh - TH, hl), cols[0]);
            let t = self.hull("Roof plate", v(0.0, hh, z), v(hw, TH, hl), if i % 2 == 0 { cols[0] } else { cols[2] });
            for (a, b) in [(l, f), (r, f), (l, t), (r, t)] { self.weld(a, b); }
            if let Some(p) = out.last() { let (pf, pt) = (p.floor, p.top); self.weld(pf, f); self.weld(pt, t); }
            out.push(Seg { floor: f, left: l, right: r, top: t });
        }
        out
    }
    fn keel(&mut self, segs: &[Seg], z0: f32, hh: f32, len: f32, col: V3) -> usize {
        let hz = segs.len() as f32 * len * 0.5;
        let k = self.hull("Keel beam", v(0.0, -hh - TH - 0.3, z0 + hz), v(0.36, 0.3, hz), col);
        self.parts[k].anchor = true;
        for s in segs {
            let f = s.floor;
            let z = self.parts[f].pos.z;
            self.joints.push(Joint { a: k, b: f, pos: v(0.0, -hh - TH, z), half: v(0.46, 0.17, 0.42), heat: 0.0, tough: self.tough, alive: true });
        }
        k
    }
    fn wall(&mut self, name: &'static str, z: f32, hw: f32, hh: f32, col: V3, s: &Seg) -> usize {
        let b = self.hull(name, v(0.0, 0.0, z), v(hw - TH * 2.0, hh - TH, 0.11), col);
        self.weld(b, s.left); self.weld(b, s.right);
        b
    }
    fn role(&mut self, i: usize, r: Role) { self.parts[i].role = r; }
}

pub fn build(which: usize) -> Ship {
    let mut b = B { parts: vec![], joints: vec![], tough: SHIPS[which].tough };
    let (cream, teal, ochre, slate, rust, ink, ice, plum) = (c(0xe6dcc3), c(0x2f7f86), c(0xd69a3a), c(0x56617a), c(0xa8492f), c(0x2a3048), c(0xbfd9e6), c(0x6b3f69));
    let steel = c(0x8d97a6);
    use Shape::*;
    match which {
        0 => {
            let (hw, hh, l, z0) = (2.2, 1.6, 4.2, -4.2);
            let s = b.fuselage(z0, 2, hw, hh, l, [ochre, slate, cream]);
            b.keel(&s, z0, hh, l, ink);
            let w = b.wall("Bow plate", z0 + 0.12, hw, hh, cream, &s[0]);
            let nose = b.p("Bumper cone", Cone(2, false), Bay::Press, Mat::Stripe, v(0.0, 0.0, z0 - 0.9), v(1.5, 1.3, 0.9), ochre);
            b.weld(w, nose);
            for (x, sd) in [(-1.0, s[1].left), (1.0, s[1].right)] {
                let e = b.mach("Tug engine", Cyl(2), v(x * (hw + 0.75), -0.2, 2.6), v(0.75, 0.75, 1.7), steel);
                b.weld(e, sd);
                let n = b.mach("Engine bell", Cone(2, false), v(x * (hw + 0.75), -0.2, 4.8), v(0.65, 0.65, 0.5), rust);
                b.weld(n, e);
            }
            let mast = b.mach("Crane post", Box, v(0.0, hh + TH + 1.1, 1.6), v(0.25, 1.1, 0.25), steel); b.weld(mast, s[1].top);
            let arm = b.mach("Crane arm", Box, v(0.0, hh + TH + 2.4, 0.2), v(0.2, 0.2, 2.2), ochre); b.weld(arm, mast);
            let k1 = b.cargo("Tool crate", v(-1.0, -hh + TH + 0.55, -2.4), v(0.6, 0.55, 0.6), teal); b.weld(k1, s[0].floor);
            let k2 = b.cargo("Rope locker", v(0.9, -hh + TH + 0.45, 1.2), v(0.5, 0.45, 0.7), rust); b.weld(k2, s[1].floor);
        }
        1 => {
            let (hw, hh, l, z0) = (1.7, 1.45, 3.8, -5.7);
            let s = b.fuselage(z0, 3, hw, hh, l, [cream, slate, teal]);
            b.keel(&s, z0, hh, l, ink);
            let w = b.wall("Cabin front", z0 + 0.12, hw, hh, cream, &s[0]);
            let w2 = b.wall("Cabin door", z0 + l - 0.14, hw, hh, teal, &s[0]);
            let nose = b.p("Cabin window", Ball, Bay::Vault, Mat::Glass, v(0.0, 0.1, z0 - 0.95), v(1.2, 1.0, 0.98), ice); b.weld(nose, w);
            for i in [s[0].floor, s[0].left, s[0].right, s[0].top, w, w2] { b.parts[i].sealed = true; }
            let av = b.mach("Air valve", Cyl(0), v(-hw - 0.25, 0.3, z0 + 2.0), v(0.25, 0.4, 0.4), c(0x2f79ff)); b.weld(av, s[0].left); b.role(av, Role::AirValve);
            let seat = b.mach("Flight desk", Box, v(0.0, -hh + TH + 0.5, z0 + 1.2), v(0.9, 0.5, 0.4), plum); b.weld(seat, s[0].floor);
            for (x, sd) in [(-1.0, s[1].left), (1.0, s[1].right)] {
                let i = b.hull("Inner wing", v(x * (hw + 2.4), 0.4, 0.2), v(2.4, 0.13, 1.5), cream); b.weld(i, sd);
                let o = b.hull("Outer wing", v(x * (hw + 7.0), 0.4, 0.5), v(2.2, 0.11, 1.0), teal); b.weld(o, i);
                let e = b.mach("Courier engine", Cyl(2), v(x * (hw + 2.6), -0.48, 0.6), v(0.75, 0.75, 1.7), steel); b.weld(e, i);
                let n = b.mach("Engine bell", Cone(2, false), v(x * (hw + 2.6), -0.48, 2.8), v(0.6, 0.6, 0.5), rust); b.weld(n, e);
            }
            let fin = b.hull("Tail fin", v(0.0, hh + TH + 1.2, z0 + l * 2.6), v(0.12, 1.2, 1.2), teal); b.weld(fin, s[2].top);
            for (i, (x, z)) in [(-0.75, -0.9), (0.75, -0.2), (-0.7, 1.1), (0.75, 3.0), (-0.6, 3.9)].iter().enumerate() {
                let k = b.cargo(["Letter crate", "Parcel crate"][i % 2], v(*x, -hh + TH + 0.5, *z), v(0.5, 0.5, 0.55), if i % 2 == 0 { rust } else { ochre });
                b.weld(k, s[if *z < 1.9 { 1 } else { 2 }].floor);
            }
        }
        2 => {
            let mut sp = vec![];
            for i in 0..4 {
                let k = b.hull("Spine beam", v(0.0, 0.0, -7.5 + 5.0 * i as f32), v(0.6, 0.6, 2.48), if i % 2 == 0 { slate } else { teal });
                if let Some(&p) = sp.last() { b.weld(p, k); }
                sp.push(k);
            }
            b.parts[sp[1]].anchor = true;
            let cab = b.fuselage(-14.2, 1, 1.9, 1.5, 4.2, [rust, slate, cream]);
            let cw = b.wall("Cab back", -10.12, 1.9, 1.5, cream, &cab[0]); b.weld(cw, sp[0]);
            let gl = b.p("Cab window", Box, Bay::Vault, Mat::Glass, v(0.0, 0.0, -14.1), v(1.6, 1.34, 0.08), ice); b.weld(gl, cab[0].left); b.weld(gl, cab[0].right);
            let desk = b.mach("Helm desk", Box, v(0.0, -0.9, -13.0), v(0.9, 0.45, 0.4), plum); b.weld(desk, cab[0].floor);
            for i in 0..4 {
                let x = if i % 2 == 0 { -1.0 } else { 1.0 };
                let (si, z) = if i < 2 { (1, -3.0) } else { (2, 3.2) };
                let arm = b.hull("Pod arm", v(x * 1.5, 0.0, z), v(0.9, 0.2, 0.4), slate); b.weld(arm, sp[si]);
                let tray = b.hull("Garden tray", v(x * 4.1, -0.2, z), v(1.7, 0.25, 2.3), rust); b.weld(tray, arm);
                let hood = b.p("Glass hood", Box, Bay::Vault, Mat::Glass, v(x * 4.1, 1.35, z), v(1.6, 1.3, 2.2), ice); b.weld(hood, tray);
                for (dz, n) in [(-1.0, "Lemon tree"), (1.0, "Plum tree")] {
                    let t = b.p(n, Ball, Bay::Vault, Mat::Leaf, v(x * 4.1, 0.95, z + dz), v(0.85, 0.9, 0.85), if dz < 0.0 { c(0x5f9a3c) } else { c(0x3f7d54) });
                    b.weld(t, tray);
                }
            }
            for i in 0..3 {
                let z = [-7.6, 0.1, 7.2][i];
                let t = b.mach("Fuel tank", Ball, v(0.0, 2.0, z), v(1.4, 1.4, 1.4), c(0xd9523b)); b.weld(t, sp[[0, 1, 3][i]]); b.role(t, Role::Fuel);
            }
            let fv = b.mach("Fuel valve", Cyl(0), v(0.85, 0.0, 7.6), v(0.25, 0.42, 0.42), c(0xff3524)); b.weld(fv, sp[3]); b.role(fv, Role::FuelValve);
            let plate = b.hull("Engine mount", v(0.0, 0.0, 10.2), v(2.4, 2.0, 0.18), slate); b.weld(plate, sp[3]);
            for x in [-1.25, 1.25] { let e = b.mach("Hauler engine", Cyl(2), v(x, 0.0, 12.2), v(1.1, 1.1, 1.8), steel); b.weld(e, plate);
                let n = b.mach("Engine bell", Cone(2, false), v(x, 0.0, 14.6), v(0.9, 0.9, 0.6), rust); b.weld(n, e); }
        }
        3 => {
            let (hw, hh, l, z0) = (2.2, 1.9, 4.2, -8.4);
            let s = b.fuselage(z0, 4, hw, hh, l, [slate, ink, plum]);
            b.keel(&s, z0, hh, l, ochre);
            let w = b.wall("Bow plate", z0 + 0.12, hw, hh, plum, &s[0]);
            let dish = b.mach("Storm dish", Cone(2, true), v(0.0, 0.0, z0 - 1.0), v(1.8, 1.8, 1.0), cream); b.weld(dish, w);
            let br = b.mach("Breaker", Box, v(-hw + TH * 2.0 + 0.2, 0.2, 2.0), v(0.2, 0.45, 0.35), c(0xffc62b)); b.weld(br, s[2].left); b.role(br, Role::Breaker);
            for i in 0..6 {
                let sg = &s[[1, 2, 3][i / 2]];
                let z = z0 + l * ([1, 2, 3][i / 2] as f32 + 0.5);
                let (x, side) = if i % 2 == 0 { (-1.0, sg.left) } else { (1.0, sg.right) };
                let a = b.hull("Coil arm", v(x * (hw + 0.8), 0.6, z), v(0.8, 0.2, 0.3), ochre); b.weld(a, side);
                let k = b.mach("Storm coil", Cyl(1), v(x * (hw + 2.35), 0.6, z), v(0.75, 1.7, 0.75), c(0x7c8fe0)); b.weld(k, a); b.role(k, Role::Coil);
            }
            for i in 0..3 {
                let z = z0 + l * (i as f32 + 0.5);
                let m = b.mach("Weather mast", Cyl(1), v(0.0, hh + TH + 1.5, z), v(0.16, 1.5, 0.16), steel); b.weld(m, s[i].top);
                let o = b.p("Storm glass", Ball, Bay::Vault, Mat::Glass, v(0.0, hh + TH + 3.45, z), v(0.5, 0.5, 0.5), c(0x9fc2ff)); b.weld(o, m);
                let bat = b.mach("Battery bank", Box, v(1.0, -hh + TH + 0.6, z), v(0.6, 0.6, 1.1), teal); b.weld(bat, s[i].floor);
                let k = b.cargo("Chart case", v(-0.9, -hh + TH + 0.4, z + 0.5), v(0.6, 0.4, 0.5), rust); b.weld(k, s[i].floor);
            }
            for x in [-1.0, 1.0] { let sd = if x < 0.0 { s[3].left } else { s[3].right };
                let e = b.mach("Survey engine", Cyl(2), v(x * (hw + 0.8), -1.0, 6.9), v(0.8, 0.8, 2.0), steel); b.weld(e, sd);
                let n = b.mach("Engine bell", Cone(2, false), v(x * (hw + 0.8), -1.0, 9.4), v(0.7, 0.7, 0.5), rust); b.weld(n, e); }
        }
        _ => {
            let (hw, hh, l, z0) = (3.2, 2.7, 4.6, -13.8);
            let s = b.fuselage(z0, 6, hw, hh, l, [cream, plum, ochre]);
            b.keel(&s, z0, hh, l, ink);
            let w = b.wall("Great bow", z0 + 0.12, hw, hh, plum, &s[0]);
            let w2 = b.wall("Chapel door", z0 + l - 0.14, hw, hh, ochre, &s[0]);
            for i in [s[0].floor, s[0].left, s[0].right, s[0].top, w, w2] { b.parts[i].sealed = true; }
            let rose = b.p("Bow window", Ball, Bay::Vault, Mat::Glass, v(0.0, 0.0, z0 - 1.5), v(2.2, 2.2, 1.5), c(0xe7b7d8)); b.weld(rose, w);
            let av = b.mach("Air valve", Cyl(0), v(hw + 0.25, 0.3, z0 + 2.2), v(0.25, 0.42, 0.42), c(0x2f79ff)); b.weld(av, s[0].right); b.role(av, Role::AirValve);
            let organ = b.mach("Chart organ", Box, v(0.0, -hh + TH + 1.0, z0 + 1.6), v(1.4, 1.0, 0.6), rust); b.weld(organ, s[0].floor);
            for i in 0..6 {
                let z = z0 + l * (i as f32 + 0.5);
                let base = b.hull("Spire base", v(0.0, hh + TH + 0.4, z), v(0.8, 0.4, 0.8), plum); b.weld(base, s[i].top);
                let sp = b.p("Spire", Cone(1, true), Bay::Press, Mat::Paint, v(0.0, hh + TH + 0.8 + 1.5, z), v(0.7, 1.5, 0.7), ochre); b.weld(sp, base);
                if i == 2 || i == 3 { for x in [-1.0, 1.0] { let sd = if x < 0.0 { s[i].left } else { s[i].right };
                    let a = b.hull("Coil arm", v(x * (hw + 0.8), 0.6, z), v(0.8, 0.22, 0.32), ochre); b.weld(a, sd);
                    let k = b.mach("Liner coil", Cyl(1), v(x * (hw + 2.4), 0.6, z), v(0.8, 2.0, 0.8), c(0x7c8fe0)); b.weld(k, a); b.role(k, Role::Coil); } }
                if i == 1 || i == 4 { for x in [-1.0, 1.0] { let sd = if x < 0.0 { s[i].left } else { s[i].right };
                    let t = b.mach("Fuel tank", Ball, v(x * (hw + 1.5), 0.3, z), v(1.5, 1.5, 1.5), c(0xd9523b)); b.weld(t, sd); b.role(t, Role::Fuel); } }
                if i > 0 && i != 4 {
                    let k = b.cargo(["Wine chest", "Travel trunk", "Music box"][i % 3], v(-1.7, -hh + TH + 0.55, z), v(0.65, 0.55, 0.75), if i % 2 == 0 { teal } else { rust }); b.weld(k, s[i].floor);
                    let k = b.cargo(["Silver case", "Painting crate", "Clock crate"][i % 3], v(1.7, -hh + TH + 0.7, z + 0.6), v(0.6, 0.7, 0.6), if i % 2 == 0 { ochre } else { plum }); b.weld(k, s[i].floor);
                }
            }
            let br = b.mach("Breaker", Box, v(-hw + TH * 2.0 + 0.2, 0.4, z0 + l * 2.2), v(0.2, 0.5, 0.4), c(0xffc62b)); b.weld(br, s[2].left); b.role(br, Role::Breaker);
            let fv = b.mach("Fuel valve", Cyl(0), v(hw - TH * 2.0 - 0.25, 0.4, z0 + l * 5.4), v(0.25, 0.45, 0.45), c(0xff3524)); b.weld(fv, s[5].right); b.role(fv, Role::FuelValve);
            let cz = z0 + l * 4.5;
            let cr = b.mach("Ember cradle", Box, v(0.0, -hh + TH + 0.5, cz), v(1.1, 0.5, 1.1), steel); b.weld(cr, s[4].floor);
            let em = b.p("Ember", Ball, Bay::Vault, Mat::Glow, v(0.0, -hh + TH + 2.0, cz), v(1.0, 1.0, 1.0), c(0xff8a3c)); b.weld(em, cr); b.role(em, Role::Ember); b.parts[em].value *= 5.0;
            for x in [-1.0, 1.0] { let sd = if x < 0.0 { s[5].left } else { s[5].right };
                for y in [-1.3, 1.3] {
                    let e = b.mach("Liner engine", Cyl(2), v(x * (hw + 1.0), y, 12.0), v(1.0, 1.0, 2.4), steel); b.weld(e, sd);
                    let n = b.mach("Engine bell", Cone(2, false), v(x * (hw + 1.0), y, 15.0), v(0.85, 0.85, 0.6), rust); b.weld(n, e); } }
        }
    }
    let sum: f32 = b.parts.iter().map(|p| p.value).sum();
    let k = SHIPS[which].worth / sum;
    for p in &mut b.parts { p.value *= k; }
    let rear = b.parts.iter().map(|p| p.pos.z + p.half.z).fold(0.0, f32::max);
    let wide = b.parts.iter().map(|p| p.pos.x.abs() + p.half.x).fold(0.0, f32::max);
    Ship { parts: b.parts, joints: b.joints, rear, wide }
}
