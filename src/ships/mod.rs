//! What ships are made of, and the tools used to author them.
//!
//! A ship is a list of parts (each a set of convex pieces) held together by seams. Skins are lofted over
//! ring frames that stand on a keel, so every hull has thickness and every part hangs off something.
use crate::math::*;
use crate::shape::*;

mod burdock;
pub mod giant;
mod courtesy;
mod harrow;
mod heron;
mod linnet;
mod mudlark;
mod orchard;
pub mod shade;
mod thunder;
mod winter;
pub mod almanac;
pub mod avalanche;
mod careful;
mod ropewalk;
mod unrung;

/// Where a part is paid for.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Bay { Press = 0, Workshop = 1, Vault = 2 }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Role {
    Plain,
    Door,
    /// Vents one room.
    AirValve,
    Tank, FuelLine, FuelValve, Purge,
    Source, Wire, Breaker, Coil,
    Ember, Feed, Coolant,
    /// Liquid nitrogen: the tanks, the pipes, the valve on each tank, valves between pipes, and valves that let gas out.
    ColdTank, ColdLine, TankValve, ColdValve, ColdVent,
    Magnet, Keeper,
    /// Steel bolted across a magnet's poles. It closes the field for as long as it is joined on.
    Shield,
    /// An explosive charge still fitted to the ship, or pulled out of it.
    Charge,
    /// A machine still running: the handle that stops it, the pin that locks it, the bottle that drives it and the pump that fills the bottle.
    Stop, Pin, Bottle, Pump,
    /// The magnet brake and the lock pin of a turning cage. `Part::param[3]` says which cage.
    Brake, Lock,
    /// Holds molten metal, takes it, or is made of it. See `melt.rs`.
    Vessel, Mould, Casting,
    /// Polished on one face, a bare lens, a cover for either, and a motor. See `mirrors.rs`.
    Mirror, Lens, Cover, Drive,
}
/// Which model builder draws the part. The numbers are shared with `web/src/models.js`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Style {
    Skin = 0, Frame, Deck, Bulkhead, Beam, Truss, Engine, Bell, Tank, Pipe,
    Wire, Valve, Breaker, Crate, Locker, Console, Seat, Glass, Dome, Dish,
    Mast, Coil, Battery, Radiator, Wing, Tree, Tray, Door, Cradle, Ember,
    Pump, Bunk, Fender, Winch, Gauge, Spire, Pylon, Pod, Organ, Table,
    Cover, Stay, Liner, Tube, Jet,
    Dewar, Skirt, Cells, Rail,
    Lead, Cask, Core, Isotope, Oven, Probe, Rig,
    Magnet, Keeper, Scrap, Tine, Brace,
    Stop, Pin, Bottle,
    Bobbin, Retarder, Drum, Rope, Lock,
    Furnace, Winding, Mould, Casting, Track, Ladder,
    Mirror, Lens, Flap, Case, Ingot, Hopper, Baffle,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mat { Paint = 0, Steel, Dark, Rust, Copper, Rubber, Foil, Glass, Leaf, Wood, Glow }
/// What runs through a seam. Cutting a live one has consequences.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Line { None = 0, Fuel, Power, Coolant, Cold, /** The plug between a charge and its cable. */ Lead, /** Gas under pressure, between a pump and a bottle. */ Gas }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind { Weld = 0, Bracket, Collar, Plug, Latch, Clamp,
    /// Held by a magnet and nothing else. Never cut: it ends when the field does.
    Grip }

pub const NOROOM: u8 = 255;

#[derive(Clone, Debug)]
pub struct Part {
    pub name: &'static str, pub label: &'static str, pub bay: Bay, pub role: Role, pub style: Style, pub mat: Mat, pub tint: V3,
    pub prims: Vec<Prim>, pub pos: V3, pub rot: Q, pub half: V3, pub radius: f32, pub value: f32, pub mass: f32,
    /// Rooms this part helps to seal.
    pub rooms: [u8; 2],
    pub anchor: bool, pub alive: bool, pub body: usize, pub glow: f32, pub heat: f32,
    /// Heat left in each freshly cut face: -x +x -y +y -z +z.
    /// Heat along each slanted cut, in the order the plate lists them.
    pub slant: [f32; 4],
    pub hot: [f32; 6],
    pub burnt: [bool; 6],
    /// Valves open, breakers closed, doors open, pumps running.
    pub on: bool,
    /// Fuel left in a tank or line, or charge left in a coil.
    pub content: f32,
    /// Pressure in a cold pipe, and how much of a cold pipe or tank the sun is on, from 0 to 1.
    pub kpa: f32, pub sun: f32,
    /// Built in under tension, so it springs out when its last seam goes.
    pub load: bool,
    pub slide: V3, pub open: f32,
    /// How far this piece's origin has moved from the uncut part, so surface patterns stay put.
    pub tex: V3,
    /// The part this one was cut from, or itself.
    pub src: usize,
    /// How often it has been cut in two.
    pub cuts: u8,
    /// Marks burned off it by cutting into it.
    pub spoilt: f32,
    pub param: [f32; 4],
    /// Which section of the ship it belongs to, as an index into the ship's list.
    pub sec: u16,
    /// Which turning cage this belongs to, counted from 1, or 0.
    pub spin: u8,
    /// Tap holes: where, and which way they face.
    pub holes: Vec<[V3; 2]>,
    /// Which hinge carries it, counted from one, or 0.
    pub hinge: u8,
}
impl Part {
    /// Distance and outward direction from a point in body space.
    /// Is any of it closer than `d` to a point? Cheaper than the full distance.
    pub fn within(&self, p: V3, d: f32) -> bool {
        if (p - self.pos).len() > self.radius + d { return false; }
        let l = self.rot.inv(p - self.pos);
        self.prims.iter().any(|q| { let r = q.half.len() + d; let o = l - q.pos; o.dot(o) < r * r && q.sdf(q.rot.inv(o)).0 < d })
    }
    pub fn sdf(&self, p: V3) -> (f32, V3) {
        let l = self.rot.inv(p - self.pos);
        let mut best = (1e9, ZERO);
        for q in &self.prims {
            let (d, n) = q.sdf(q.rot.inv(l - q.pos));
            if d < best.0 { best = (d, q.rot.rot(n)); }
        }
        (best.0, self.rot.rot(best.1))
    }
}
/// A cut point. `rot` puts x along the seam, y out of the surface and z across the gap, towards `a`.
#[derive(Clone, Debug)]
pub struct Joint {
    pub a: usize, pub b: usize, pub pos: V3, pub rot: Q, pub half: V3, pub heat: f32, pub hot: f32, pub tough: f32, pub alive: bool,
    pub kind: Kind, pub line: Line, pub seal: bool,
    /// Which cells along x are still whole, and how many there are. See `weld.rs`.
    pub left: u64, pub n: u8,
    /// Placed by hand: `weld::fit` leaves its line where the ship put it.
    pub hand: bool,
    /// Where each half sits on its own part, so the halves stay behind once cut.
    pub on: [(usize, V3, Q); 2],
}
/// A stretch of a big ship: what its signs call it, and the box around it. An ordinary ship is one section with no name.
#[derive(Clone, Debug)]
pub struct Section { pub name: &'static str, pub lo: V3, pub hi: V3 }
#[derive(Clone, Debug)]
pub struct Room { pub name: &'static str, pub lo: V3, pub hi: V3, pub p: f32 }
impl Room {
    pub fn has(&self, p: V3) -> bool { p.x > self.lo.x && p.y > self.lo.y && p.z > self.lo.z && p.x < self.hi.x && p.y < self.hi.y && p.z < self.hi.z }
    pub fn vol(&self) -> f32 { let d = self.hi - self.lo; d.x * d.y * d.z }
    pub fn mid(&self) -> V3 { (self.lo + self.hi) * 0.5 }
}
/// A work light fixed to a part. It only lights the box around it, so it cannot shine through walls.
#[derive(Clone, Debug)]
pub struct Lamp { /** How far it shines, in metres. */ pub reach: f32, /** How large the light is in metres, which evens it out, and how much of it comes back off the walls. */ pub soft: f32, pub fill: f32, pub pos: V3, pub dir: V3, pub col: V3, pub part: usize, pub at: V3, pub lo: V3, pub hi: V3 }

/// Ship numbers. A number never changes, because saves are kept by it. `ORDER` says which ship opens when.
pub const LINNET: usize = 5;
pub const BURDOCK: usize = 6;
pub const SHADE: usize = 7;
pub const ALMANAC: usize = 8;
pub const HARROW: usize = 9;
pub const COURTESY: usize = 10;
pub const AVALANCHE: usize = 11;
pub const ROPEWALK: usize = 12;
pub const UNRUNG: usize = 13;
pub const CAREFUL: usize = 14;
/// The order in which ships open, first to last. The menu lists them this way too.
pub const ORDER: [usize; SHIPS.len()] = [0, LINNET, 1, 2, BURDOCK, 3, ALMANAC, SHADE, HARROW, AVALANCHE, CAREFUL, ROPEWALK, COURTESY, UNRUNG, 4];
/// Where a ship stands in `ORDER`.
pub fn place(ship: usize) -> usize { ORDER.iter().position(|&s| s == ship).unwrap_or(0) }

/// Par for each ship, in seconds: double the fastest shift of the scripted player in `tests/play.rs`. Change these to retune the speed score.
pub const PAR: &[f32] = &[275.0, 560.0, 650.0, 740.0, 2915.0, 190.0, 430.0, 1405.0, 1000.0, 1260.0, 1495.0, 2290.0, 3200.0, 1795.0, 1580.0];
pub struct ShipInfo { pub name: &'static str, pub kind: &'static str, pub blurb: &'static str, pub warn: &'static str, pub worth: f32, pub tough: f32, /** Target time for a full speed score, in seconds. */ pub par: f32 }
pub const SHIPS: &[ShipInfo] = &[
    ShipInfo { name: "Mudlark", kind: "Harbour tug", blurb: "Pushes dead hulls into dock and lifts the heavy parts off them.", warn: "The crane legs are under load. Stand to one side when you free them.", worth: 1400.0, tough: 1.0, par: PAR[0] },
    ShipInfo { name: "Paper Heron", kind: "Mail courier", blurb: "Carries letters and data. No signal outruns a ship, so couriers do.", warn: "Two rooms still hold air. Vent them with the blue valves before you cut the skin.", worth: 3000.0, tough: 1.5, par: PAR[1] },
    ShipInfo { name: "Tin Orchard", kind: "Greenhouse hauler", blurb: "Feeds dry stations. The trees ride along so the fruit arrives fresh.", warn: "The fuel carries its own oxygen, so it burns in a vacuum. Close the red valves, purge, then cut.", worth: 5600.0, tough: 2.1, par: PAR[2] },
    ShipInfo { name: "Quiet Thunder", kind: "Storm surveyor", blurb: "Reads the storms on gas giants, so fuel skimmers know where to fly.", warn: "Open the breaker, then wait. The coils hold their charge after the power is off.", worth: 9800.0, tough: 2.9, par: PAR[3] },
    ShipInfo { name: "Winter Assembly", kind: "Ember liner", blurb: "Carried passengers between stars for forty years on a single ember.", warn: "Air, fuel and power, plus an ember. Shut the feed, cool it, release it, then move fast.", worth: 19000.0, tough: 3.8, par: PAR[4] },
    ShipInfo { name: "Quick Linnet", kind: "Racing skiff", blurb: "Races round buoys. One seat, a ball of fuel and a big engine.", warn: "Three fuel valves. One is under the pump covers, and the covers are under load.", worth: 2300.0, tough: 1.8, par: PAR[5] },
    ShipInfo { name: "Slow Burdock", kind: "Asteroid prospector", blurb: "Grips a boulder and drills out a core to test.", warn: "Legs and engine struts are under load. Shut all three tanks, then purge at the port over the engine.", worth: 3400.0, tough: 2.0, par: PAR[6] },
    ShipInfo { name: "Borrowed Shade", kind: "Nitrogen carrier", blurb: "Carries liquid nitrogen to stations, which need it to make air.", warn: "Sunlight boils the liquid in the pipes. Shut the tank valves, open the vents and the valves that join the lines, then let the sun in from the bow vent back.", worth: 26000.0, tough: 4.4, par: PAR[7] },
    ShipInfo { name: "Lean Almanac", kind: "Science cruiser", blurb: "Drills cores out of dead moons and reads how old they are.", warn: "A hot source on the tail, two bare cores inside. Stay behind lead. Open the breaker, then send each one off alone.", worth: 14500.0, tough: 3.2, par: PAR[8] },
    ShipInfo { name: "Patient Harrow", kind: "Lane sweeper", blurb: "Combs lost steel out of the shipping lanes, so nothing hits it at speed.", warn: "The magnets never switch off. Loose steel flies to them. Cover the poles with a keeper first.", worth: 17000.0, tough: 4.4, par: PAR[9] },
    ShipInfo { name: "Grave Courtesy", kind: "Patrol frigate", blurb: "Stopped smugglers. Two hulls, so one could be lost.", warn: "Six charges are still fitted. Look for the word CHARGE before you cut, and pull each one out before you free the steel it sits on.", worth: 30000.0, tough: 4.6, par: PAR[10] },
    ShipInfo { name: "Slow Avalanche", kind: "Ore carrier", blurb: "Crushes ore on the way home and throws the waste out behind it.", warn: "Every machine is still running. Stop it, pin it, then bleed it. The coils stay live until the breaker is open.", worth: 24000.0, tough: 4.2, par: PAR[11] },
    ShipInfo { name: "Evening Ropewalk", kind: "Rope layer", blurb: "Lays the long ropes that stations hang on, in the place they will hang.", warn: "Two cages are turning. Brake and pin both, then open the breaker. Two rooms hold air.", worth: 26000.0, tough: 4.4, par: PAR[12] },
    ShipInfo { name: "Unrung Bell", kind: "Bell foundry", blurb: "Flew to ships with burnt-out engines and cast them new bells.", warn: "The furnace is full. Shoot its side to let the metal into a mould, and stand clear of the hole.", worth: 25000.0, tough: 4.2, par: PAR[13] },
    ShipInfo { name: "Careful Noon", kind: "Solar furnace tender", blurb: "Melts copper ore with sunlight for camps too small to own a smelter.", warn: "Mirrors bounce your cut. The dashed line shows where it lands. The shell folds shut if it loses power.", worth: 14000.0, tough: 2.9, par: PAR[14] },
];

/// Capital ships: hundreds of metres long, worked on over many shifts, and listed apart from the others. Their numbers follow the
/// last ordinary ship, so they move when one is added; a save keeps them by their place on this list instead.
pub const CAPITALS: &[ShipInfo] = &[
    ShipInfo { name: "Hundredth Winter", kind: "Capital ship, pilgrim carrier", blurb: "A town that flies: homes, a school, a kitchen for four hundred and a hall of boats.", warn: "Air, fuel, power and an ember. You will not finish in one shift. Pick a section and start there.", worth: 114000.0, tough: 3.8, par: BIG_PAR },
];
pub const VIGIL: usize = SHIPS.len();
/// Any ship by its number.
pub fn info(i: usize) -> &'static ShipInfo { SHIPS.get(i).unwrap_or_else(|| &CAPITALS[i - SHIPS.len()]) }
pub fn jobs(i: usize) -> &'static [Job; 3] { JOBS.get(i).unwrap_or_else(|| &CAPITAL_JOBS[i - SHIPS.len()]) }
/// The number of a capital ship on its own list.
pub fn capital(i: usize) -> Option<usize> { i.checked_sub(SHIPS.len()).filter(|&k| k < CAPITALS.len()) }

/// A bonus job: deliver `need` parts called `part` to the right bay. An empty name means lose nothing.
pub struct Job { pub text: &'static str, pub part: &'static str, pub need: u32, pub pay: u32 }
const fn job(text: &'static str, part: &'static str, need: u32, pay: u32) -> Job { Job { text, part, need, pay } }
/// Members the builders left under tension: crane stays, wing spars, truss braces, the storm ring, hull stringers, sprung legs, the shade's edge rails.
const LOADED: &[&str] = &["Crane leg", "Wing spar", "Truss brace", "Ring section", "Side stringer", "Stay", "Pump cover", "Grab leg", "Shade rail", "Thrust strut", "Stay cable", "Drill pipe", "Boom brace", "Drum tie", "Roof slab", "Bow strut", "Thrower strut", "Bed tie", "Bed keel", "Tie rod"];
static CAPITAL_JOBS: [[Job; 3]; CAPITALS.len()] = [
    [job("Deliver the ember", "Ember", 1, 8000), job("Deliver the five engine bells", "Engine bell", 5, 6000), job("Lose nothing, salvage 75%", "", 1, 12000)],
];
pub static JOBS: [[Job; 3]; SHIPS.len()] = [
    [job("Deliver both tug engines", "Tug engine", 2, 120), job("Deliver the tool crate", "Tool crate", 1, 60), job("Lose nothing, salvage 75%", "", 1, 150)],
    [job("Deliver both courier engines", "Courier engine", 2, 250), job("Deliver the letter crates", "Letter crate", 3, 200), job("Lose nothing, salvage 75%", "", 1, 300)],
    [job("Deliver the lemon trees", "Lemon tree", 2, 350), job("Deliver the fuel tanks", "Fuel tank", 3, 500), job("Lose nothing, salvage 75%", "", 1, 550)],
    [job("Deliver the storm coils", "Storm coil", 6, 900), job("Deliver the storm glass", "Storm glass", 3, 500), job("Lose nothing, salvage 75%", "", 1, 900)],
    [job("Deliver the ember", "Ember", 1, 2000), job("Deliver the liner engines", "Liner engine", 4, 1200), job("Lose nothing, salvage 75%", "", 1, 1800)],
    [job("Deliver the race engine", "Race engine", 1, 250), job("Deliver the start bottle", "Start bottle", 1, 100), job("Lose nothing, salvage 75%", "", 1, 150)],
    [job("Deliver the grab legs", "Grab leg", 3, 350), job("Deliver the core boxes", "Core box", 3, 250), job("Lose nothing, salvage 75%", "", 1, 400)],
    [job("Deliver the nitrogen tanks, 75% full", "Nitrogen tank", 3, 2500), job("Deliver the kettle engines", "Kettle engine", 4, 1500), job("Lose nothing, salvage 75%", "", 1, 2300)],
    [job("Deliver the hot source", "Hot source", 1, 1500), job("Deliver the two bare cores", "Hot core", 2, 900), job("Lose nothing, salvage 75%", "", 1, 1400)],
    [job("Deliver the sweep magnets closed", "Sweep magnet", 3, 1800), job("Deliver the engine magnet closed", "Engine magnet", 1, 1200), job("Lose nothing, salvage 75%", "", 1, 2400)],
    [job("Deliver the gun rings", "Gun ring", 4, 2000), job("Deliver five of the charges", "Release charge", 5, 1800), job("Lose nothing, salvage 75%", "", 1, 2900)],
    [job("Deliver the set ore", "Set ore", 6, 2200), job("Deliver the thrower hoops", "Thrower hoop", 3, 1400), job("Lose nothing, salvage 75%", "", 1, 2200)],
    [job("Deliver the bobbins", "Bobbin", 18, 2400), job("Deliver the haul wheels", "Haul wheel", 2, 1400), job("Lose nothing, salvage 75%", "", 1, 2400)],
    [job("Deliver eight copper pigs", "Copper pig", 8, 2200), job("Deliver both new bells", "New bell", 2, 1400), job("Lose nothing, salvage 75%", "", 1, 2200)],
    [job("Deliver the shell mirrors uncracked", "Shell mirror", 5, 1300), job("Deliver the spare mirrors uncracked", "Spare mirror", 4, 500), job("Lose nothing, salvage 75%", "", 1, 1300)],
];

#[derive(Clone)]
pub struct Ship {
    pub parts: Vec<Part>, pub joints: Vec<Joint>, pub rooms: Vec<Room>, pub lamps: Vec<Lamp>, pub sections: Vec<Section>, pub machines: Vec<crate::machines::Plan>, pub rotors: Vec<crate::spin::Rotor>,
    /// Molten metal on board, and whether the ship stands on its engines instead of lying along z.
    pub melts: Vec<crate::melt::Melt>, pub upright: bool,
    /// Lines that groups of parts turn about. See `mirrors.rs`.
    pub hinges: Vec<crate::mirrors::Hinge>,
    pub rear: f32, pub wide: f32, pub start: V3,
}

/// Linear colour from an sRGB hex value.
pub fn c(h: u32) -> V3 { let f = |s: u32| (((h >> s) & 255) as f32 / 255.0).powf(2.2); v(f(16), f(8), f(0)) }
pub const X: V3 = v(1.0, 0.0, 0.0);
pub const Y: V3 = v(0.0, 1.0, 0.0);
pub const Z: V3 = v(0.0, 0.0, 1.0);

/// One cross-section of a lofted hull: position along z, half width, half height and height of the centre.
#[derive(Clone, Copy)]
pub struct Station(pub f32, pub f32, pub f32, pub f32);
impl Station { fn p(&self, u: (f32, f32), inset: f32) -> V3 { v(u.0 * (self.1 - inset), self.3 + u.1 * (self.2 - inset), self.0) } }
/// Hull outline as unit points, clockwise or not; a symmetrical, convex polygon.
pub type Outline = Vec<(f32, f32)>;
/// Flat top, sides and floor with cut corners.
pub fn chamfered(k: f32, m: f32) -> Outline { vec![(k, 1.0), (1.0, m), (1.0, -m), (k, -1.0), (-k, -1.0), (-1.0, -m), (-1.0, m), (-k, 1.0)] }
/// A regular many-sided tube with a flat on top.
pub fn round(n: usize) -> Outline {
    let k = 1.0 / (std::f32::consts::PI / n as f32).cos();
    (0..n).map(|i| { let a = (i as f32 + 0.5) / n as f32 * std::f32::consts::TAU; (a.sin() * k, a.cos() * k) }).collect()
}
/// Half width of an outline at a unit height.
fn width(o: &Outline, y: f32) -> f32 {
    let mut w = 0.0f32;
    for i in 0..o.len() {
        let (a, b) = (o[i], o[(i + 1) % o.len()]);
        if (a.1 - y) * (b.1 - y) <= 0.0 && (a.1 - b.1).abs() > 1e-5 { w = w.max(mix(a.0, b.0, (y - a.1) / (b.1 - a.1)).abs()); }
        else if (a.1 - y).abs() < 1e-5 { w = w.max(a.0.abs()); }
    }
    w
}

/// How to dress one skin panel.
#[derive(Clone, Copy)]
pub struct Skin { pub name: &'static str, pub label: &'static str, pub style: Style, pub mat: Mat, pub bay: Bay, pub tint: V3 }
pub fn skin(name: &'static str, tint: V3) -> Option<Skin> { Some(Skin { name, label: "", style: Style::Skin, mat: Mat::Paint, bay: Bay::Press, tint }) }
pub fn glazed(name: &'static str) -> Option<Skin> { Some(Skin { name, label: "", style: Style::Glass, mat: Mat::Glass, bay: Bay::Vault, tint: c(0xbfd9e6) }) }

pub struct Builder { pub parts: Vec<Part>, pub joints: Vec<Joint>, pub rooms: Vec<Room>, pub lamps: Vec<Lamp>, pub sections: Vec<Section>, sec: u16, pub machines: Vec<crate::machines::Plan>, pub rotors: Vec<crate::spin::Rotor>,
    /// Molten metal on board, and whether the ship stands on its engines instead of lying along z.
    pub melts: Vec<crate::melt::Melt>, pub upright: bool, pub hinges: Vec<crate::mirrors::Hinge>, tough: f32 }
impl Builder {
    pub fn new(which: usize) -> Builder { Builder { parts: vec![], joints: vec![], rooms: vec![], lamps: vec![], sections: vec![Section { name: "", lo: ZERO, hi: ZERO }], sec: 0, machines: vec![], rotors: vec![], melts: vec![], upright: false, hinges: vec![], tough: info(which).tough } }
    /// Everything made from here on belongs to a named stretch of a big ship. A name used before goes back to that stretch.
    pub fn section(&mut self, name: &'static str) {
        if self.parts.is_empty() { self.sections.clear(); }
        self.sec = self.sections.iter().position(|s| s.name == name).unwrap_or_else(|| { self.sections.push(Section { name, lo: ZERO, hi: ZERO }); self.sections.len() - 1 }) as u16;
    }

    // ---- parts ----
    #[allow(clippy::too_many_arguments)]
    pub fn part(&mut self, name: &'static str, style: Style, bay: Bay, mat: Mat, tint: V3, prims: Vec<Prim>, pos: V3, rot: Q) -> usize {
        let vol: f32 = prims.iter().map(|p| p.volume()).sum();
        let (dens, worth) = match bay { Bay::Press => (150.0, 1.0), Bay::Workshop => (62.0, 2.4), Bay::Vault => (30.0, 3.0) };
        let dens = if style == Style::Skin || style == Style::Glass || style == Style::Deck || style == Style::Wing || style == Style::Bulkhead { 190.0 } else { dens };
        // thin parts count for the space they cover, not only for their metal
        let worth = worth * (vol + 0.12 * prims.iter().map(|p| p.half.x * p.half.y + p.half.y * p.half.z + p.half.x * p.half.z).sum::<f32>()).powf(0.6);
        let half = prims.iter().fold(ZERO, |a, p| a.max(p.pos.abs() + p.bound()));
        let radius = prims.iter().map(|p| p.pos.len() + p.radius()).fold(0.0, f32::max);
        let n = self.parts.len();
        self.parts.push(Part {
            name, label: "", bay, role: Role::Plain, style, mat, tint, prims, pos, rot, half, radius, value: worth, mass: (vol * dens).max(8.0),
            rooms: [NOROOM; 2], anchor: false, alive: true, body: 0, glow: 0.0, heat: 0.0, hot: [0.0; 6], slant: [0.0; 4], burnt: [false; 6],
            on: false, content: 0.0, kpa: 0.0, sun: 0.0, load: false, slide: ZERO, open: 0.0, tex: ZERO, src: n, cuts: 0, spoilt: 0.0, param: [0.0; 4], sec: self.sec, spin: 0, holes: vec![], hinge: 0,
        });
        n
    }
    pub fn bx(&mut self, name: &'static str, style: Style, bay: Bay, mat: Mat, tint: V3, pos: V3, half: V3) -> usize { self.part(name, style, bay, mat, tint, vec![Prim::new(Form::Box, half)], pos, QI) }
    pub fn ball(&mut self, name: &'static str, style: Style, bay: Bay, mat: Mat, tint: V3, pos: V3, half: V3) -> usize { self.part(name, style, bay, mat, tint, vec![Prim::new(Form::Ball, half)], pos, QI) }
    /// A cylinder or cone from one point to another.
    #[allow(clippy::too_many_arguments)]
    pub fn rod(&mut self, name: &'static str, style: Style, bay: Bay, mat: Mat, tint: V3, a: V3, b: V3, r0: f32, r1: f32) -> usize {
        let r = r0.max(r1);
        let d = b - a;
        self.part(name, style, bay, mat, tint, vec![Prim::new(Form::Cone(r0, r1), v(r, r, d.len() * 0.5))], (a + b) * 0.5, Q::frame(d, Y))
    }
    /// A straight square beam from one point to another.
    #[allow(clippy::too_many_arguments)]
    pub fn beam(&mut self, name: &'static str, style: Style, bay: Bay, mat: Mat, tint: V3, a: V3, b: V3, w: f32, h: f32) -> usize {
        self.part(name, style, bay, mat, tint, vec![Prim::new(Form::Box, v(w, h, (b - a).len() * 0.5))], (a + b) * 0.5, Q::frame(b - a, Y))
    }
    /// A run of pipe or conduit along a path.
    pub fn run(&mut self, name: &'static str, role: Role, pts: &[V3], r: f32, tint: V3) -> usize {
        let mid = (pts[0] + pts[pts.len() - 1]) * 0.5;
        let prims = pts.windows(2).map(|w| {
            let d = w[1] - w[0];
            Prim::new(Form::Cone(r, r), v(r, r, d.len() * 0.5 + r * 0.6)).at((w[0] + w[1]) * 0.5 - mid, Q::frame(d, Y))
        }).collect();
        let (style, mat) = if role == Role::Wire { (Style::Wire, Mat::Rubber) } else { (Style::Pipe, Mat::Steel) };
        let i = self.part(name, style, Bay::Workshop, mat, tint, prims, mid, QI);
        self.parts[i].role = role;
        if role == Role::FuelLine { self.parts[i].content = 1.0; }
        i
    }
    /// An engine bell: a thin wall you can see into.
    pub fn bell(&mut self, name: &'static str, a: V3, b: V3, r0: f32, r1: f32) -> usize {
        let d = b - a;
        let (n, t, hz) = (8, 0.05, d.len() * 0.5);
        let k = (std::f32::consts::PI / n as f32).tan();
        let mut prims = vec![Prim::new(Form::Cone(r0 * 0.96, r0 * 0.96), v(r0, r0, 0.06)).at(v(0.0, 0.0, -hz + 0.06), QI)];
        for i in 0..n {
            let t0 = i as f32 / n as f32 * std::f32::consts::TAU;
            let o = v(t0.cos(), t0.sin(), 0.0);
            let along = (o * (r1 - r0) + Z * (2.0 * hz)).norm();
            let x = v(-o.y, o.x, 0.0);
            let y = along.cross(x);
            let (l0, l1) = (r0 * k, r1 * k);
            prims.push(Prim::new(Form::Plate([-l0, l0, -l1, l1]), v(l1.max(l0), t, ((r1 - r0).powi(2) + 4.0 * hz * hz).sqrt() * 0.5)).at(o * ((r0 + r1) * 0.5 - t), Q::axes(x, y, along)));
        }
        let i = self.part(name, Style::Bell, Bay::Workshop, Mat::Copper, c(0x8a5a3c), prims, (a + b) * 0.5, Q::frame(d, Y));
        self.parts[i].param = [r0, r1, hz, 0.0];
        i
    }
    /// A flat panel with four corners. The edges p0-p1 and p3-p2 must be parallel. The panel hangs `th` thick inside `out`.
    pub fn panel(&mut self, s: Skin, p: [V3; 4], out: V3, th: f32, gap: f32) -> usize {
        let (m0, m1) = ((p[0] + p[1]) * 0.5, (p[3] + p[2]) * 0.5);
        let e0 = (p[1] - p[0]).norm();
        let e1 = (p[2] - p[3]).norm();
        let mut x = (e0 + e1).norm();
        let z = (m1 - m0).off(x).norm();
        let mut y = z.cross(x);
        let flip = y.dot(out) < 0.0;
        if flip { x = -x; y = -y; }
        let hz = (m1 - m0).dot(z) * 0.5 - gap;
        let mid = (m0 + m1) * 0.5;
        let sx = |q: V3| (q - mid).dot(x);
        let mut e = [sx(p[0]), sx(p[1]), sx(p[3]), sx(p[2])];
        if flip { e.swap(0, 1); e.swap(2, 3); }
        for (i, k) in e.iter_mut().enumerate() { *k += if i % 2 == 0 { gap } else { -gap }; }
        // keep the frame centred on the plate, so half sizes and cuts stay simple
        let c0 = (e[0] + e[1] + e[2] + e[3]) * 0.25;
        for k in &mut e { *k -= c0; }
        let hx = e.iter().fold(0.0f32, |a, b| a.max(b.abs()));
        self.part(s.name, s.style, s.bay, s.mat, s.tint, vec![Prim::new(Form::Plate(e), v(hx, th * 0.5, hz))], mid + x * c0 - y * (th * 0.5), Q::axes(x, y, z))
    }
    /// Make the last two pieces one piece without a seam, such as two flat panes that become one bent sheet. Its middle is the first piece's.
    pub fn one(&mut self) -> usize {
        let b = self.parts.pop().unwrap();
        let a = self.parts.pop().unwrap();
        let mid = (a.pos + b.pos) * 0.5;
        let prims = [&a, &b].iter().flat_map(|p| p.prims.iter().map(|q| Prim { pos: a.rot.conj().rot(p.pos + p.rot.rot(q.pos) - mid), rot: a.rot.conj().mul(p.rot).mul(q.rot), ..q.clone() })).collect();
        let i = self.part(a.name, a.style, a.bay, a.mat, a.tint, prims, mid, a.rot);
        self.parts[i].value = a.value + b.value;
        i
    }
    /// A ring frame that skins are welded to.
    pub fn ring(&mut self, st: Station, o: &Outline, inset: f32, tint: V3) -> usize {
        let (n, d, w) = (o.len(), 0.11, 0.13);
        let c0 = v(0.0, st.3, st.0);
        let prims = (0..n).map(|i| {
            let (p, q) = (st.p(o[i], inset) - c0, st.p(o[(i + 1) % n], inset) - c0);
            let m = (p + q) * 0.5;
            let x = (q - p).norm();
            let y = Z.cross(x);
            let y = if y.dot(m) < 0.0 { -y } else { y };
            let x = y.cross(Z);
            Prim::new(Form::Box, v((q - p).len() * 0.5 - 0.02, d, w)).at(m - y * d, Q::axes(x, y, Z))
        }).collect();
        self.part("Ring frame", Style::Frame, Bay::Press, Mat::Steel, tint, prims, c0, QI)
    }
    /// A wall across the hull, with an optional doorway: x of its centre, half width, sill and head heights.
    #[allow(clippy::too_many_arguments)]
    pub fn bulkhead(&mut self, name: &'static str, st: Station, o: &Outline, inset: f32, th: f32, tint: V3, door: Option<(f32, f32, f32, f32)>) -> usize {
        let c0 = v(0.0, st.3, st.0);
        let (hw, hh) = (st.1 - inset, st.2 - inset);
        let mut ys: Vec<f32> = o.iter().map(|p| p.1 * hh).collect();
        if let Some(d) = door { ys.push(d.2 - st.3); ys.push(d.3 - st.3); }
        ys.sort_by(f32::total_cmp);
        ys.dedup_by(|a, b| (*a - *b).abs() < 0.02);
        let q = Q::axes(X, -Z, Y);
        let mut prims = vec![];
        for y in ys.windows(2) {
            let (y0, y1) = (y[0], y[1]);
            let e = 1e-4;
            let (w0, w1) = (width(o, y0 / hh + e) * hw, width(o, y1 / hh - e) * hw);
            let m = (y0 + y1) * 0.5;
            let mut strip = |a0: f32, b0: f32, a1: f32, b1: f32| {
                let c = (a0 + b0 + a1 + b1) * 0.25;
                let e = [a0 - c, b0 - c, a1 - c, b1 - c];
                let hx = e.iter().fold(0.0f32, |a, b| a.max(b.abs()));
                if hx > 0.03 { prims.push(Prim::new(Form::Plate(e), v(hx, th * 0.5, (y1 - y0) * 0.5)).at(v(c, m, 0.0), q)); }
            };
            match door {
                Some(d) if m > d.2 - st.3 && m < d.3 - st.3 => { strip(-w0, d.0 - d.1, -w1, d.0 - d.1); strip(d.0 + d.1, w0, d.0 + d.1, w1); }
                _ => strip(-w0, w0, -w1, w1),
            }
        }
        self.part(name, Style::Bulkhead, Bay::Press, Mat::Paint, tint, prims, c0, QI)
    }
    /// A sliding door on the face of a bulkhead. `side` is +1 or -1 along z; `slide` is the way it opens.
    #[allow(clippy::too_many_arguments)]
    pub fn door(&mut self, name: &'static str, wall: usize, d: (f32, f32, f32, f32), side: f32, slide: f32, rooms: [u8; 2], tint: V3) -> usize {
        let w = &self.parts[wall];
        let z = w.pos.z + side * (w.half.z + 0.065);
        let half = v(d.1 + 0.08, (d.3 - d.2) * 0.5 + 0.06, 0.055);
        let pos = v(d.0, (d.2 + d.3) * 0.5, z);
        let i = self.bx(name, Style::Door, Bay::Workshop, Mat::Paint, tint, pos, half);
        self.parts[i].role = Role::Door;
        self.parts[i].slide = v(slide * (d.1 * 2.0 + 0.1), 0.0, 0.0);
        self.parts[i].rooms = rooms;
        self.seam(i, wall, pos + v(slide * d.1, half.y, side * 0.02), X, v(0.0, 0.0, side), Y, v(0.36, 0.12, 0.12), Kind::Bracket, Line::None, false);
        i
    }

    // ---- seams ----
    #[allow(clippy::too_many_arguments)]
    pub fn seam(&mut self, a: usize, b: usize, pos: V3, along: V3, out: V3, _gap: V3, half: V3, kind: Kind, line: Line, seal: bool) -> usize {
        let x = along.norm();
        let y = out.off(x).norm();
        let mut z = x.cross(y);
        let mut x = x;
        // z points from b towards a
        if z.dot(self.parts[a].sdf(pos).1 - self.parts[b].sdf(pos).1) > 0.0 { z = -z; x = -x; }
        let rot = Q::axes(x, y, z);
        let on = [a, b].map(|i| { let p = &self.parts[i]; (i, p.rot.inv(pos - p.pos), p.rot.conj().mul(rot)) });
        self.joints.push(Joint { a, b, pos, rot, half, heat: 0.0, hot: 0.0, tough: self.tough, alive: true, kind, line, seal, on, left: 1, n: 1, hand: false });
        self.joints.len() - 1
    }
    /// Join two touching parts at the point of contact nearest to `hint`, facing `hint`.
    pub fn join(&mut self, a: usize, b: usize, hint: V3) -> usize { self.join_as(a, b, hint, Kind::Bracket, Line::None) }
    pub fn join_as(&mut self, a: usize, b: usize, hint: V3, kind: Kind, line: Line) -> usize {
        let mut p = hint;
        for _ in 0..60 {
            let (d, n) = self.parts[a].sdf(p);
            p -= n * (d * 0.9);
            let (d, n) = self.parts[b].sdf(p);
            p -= n * (d * 0.9);
        }
        let (na, nb) = (self.parts[a].sdf(p + ZERO).1, self.parts[b].sdf(p).1);
        let mut gap = (nb - na).norm();
        if gap == ZERO { gap = nb; }
        let mut out = (hint - p).off(gap);
        if out.len() < 0.05 { out = Y.off(gap); }
        if out.len() < 0.05 { out = X.off(gap); }
        let out = out.norm();
        let half = match kind { Kind::Collar => v(0.24, 0.2, 0.14), Kind::Plug => v(0.17, 0.15, 0.13), Kind::Latch => v(0.3, 0.2, 0.2), _ => v(0.34, 0.17, 0.16) };
        self.seam(a, b, p + out * 0.04, gap.cross(out), out, gap, half, kind, line, false)
    }

    // ---- hulls ----
    /// Skins over frames. `dress(segment, facet)` picks what each panel is, or leaves it open.
    /// `frames` holds one part per station. Returns the skins by segment and facet.
    pub fn loft(&mut self, st: &[Station], o: &Outline, frames: &[usize], rooms: &[u8], mut dress: impl FnMut(usize, usize) -> Option<Skin>) -> Vec<Vec<Option<usize>>> {
        let (n, th) = (o.len(), 0.14);
        let mut all = vec![];
        for s in 0..st.len() - 1 {
            let mut row = vec![];
            for i in 0..n {
                let Some(d) = dress(s, i) else { row.push(None); continue };
                let j = (i + 1) % n;
                let p = [st[s].p(o[i], 0.0), st[s].p(o[j], 0.0), st[s + 1].p(o[j], 0.0), st[s + 1].p(o[i], 0.0)];
                let mid = (p[0] + p[1] + p[2] + p[3]) * 0.25;
                let out = mid - v(0.0, (st[s].3 + st[s + 1].3) * 0.5, mid.z);
                let k = self.panel(d, p, out, th, 0.018);
                self.parts[k].label = d.label;
                let room = rooms.get(s).copied().unwrap_or(NOROOM);
                self.parts[k].rooms = [room, NOROOM];
                self.parts[k].param = [s as f32, i as f32, 0.0, 0.0];
                let (x, y, z) = { let q = self.parts[k].rot; (q.rot(X), q.rot(Y), q.rot(Z)) };
                for (f, e, g) in [(s, 0, -1.0f32), (s + 1, 3, 1.0)] {
                    let m = if e == 0 { (p[0] + p[1]) * 0.5 } else { (p[3] + p[2]) * 0.5 };
                    let w = if e == 0 { (p[1] - p[0]).len() } else { (p[2] - p[3]).len() } * 0.5;
                    let at = m - z * (g * 0.05) - y * (th * 0.5);
                    self.seam(k, frames[f], at, x, y, z, v((w - 0.12).clamp(0.12, 0.38), 0.15, 0.13), Kind::Weld, Line::None, room != NOROOM);
                }
                row.push(Some(k));
            }
            all.push(row);
        }
        all
    }
    /// A pressurised space between two z values. Lights it too.
    pub fn room(&mut self, name: &'static str, lo: V3, hi: V3, p: f32) -> u8 {
        self.rooms.push(Room { name, lo, hi, p });
        (self.rooms.len() - 1) as u8
    }
    pub fn lamp(&mut self, part: usize, pos: V3, dir: V3, col: V3, lo: V3, hi: V3) {
        let p = &self.parts[part];
        let at = p.rot.inv(pos - p.pos);
        self.lamps.push(Lamp { reach: 9.0, soft: 0.0, fill: 0.0, pos, dir, col, part, at, lo, hi });
    }
    pub fn role(&mut self, i: usize, r: Role) { self.parts[i].role = r; self.parts[i].on = matches!(r, Role::FuelValve | Role::Breaker | Role::Feed); if r == Role::Magnet { self.parts[i].on = true; } if r == Role::Tank || r == Role::Coil || r == Role::ColdTank || r == Role::Magnet || r == Role::Charge || r == Role::Bottle { self.parts[i].content = 1.0; } }
    pub fn label(&mut self, i: usize, s: &'static str) { self.parts[i].label = s; }
    /// Machinery, painted or bare.
    pub fn crate_(&mut self, name: &'static str, tint: V3, pos: V3, half: V3) -> usize { self.bx(name, Style::Crate, Bay::Vault, Mat::Paint, tint, pos, half) }

    pub fn finish(mut self, which: usize, start: V3) -> Ship {
        let sum: f32 = self.parts.iter().map(|p| p.value).sum();
        let k = info(which).worth / sum;
        for p in &mut self.parts { p.value *= k; p.load |= LOADED.contains(&p.name); }
        let reach = |f: fn(&Part) -> f32| self.parts.iter().map(f).fold(0.0, f32::max);
        let rear = reach(|p| p.prims.iter().map(|q| p.pos.z + p.rot.rot(q.pos).z + p.rot.rot(q.rot.rot(Z)).z.abs() * q.half.z + q.half.x.min(q.half.y)).fold(0.0, f32::max));
        let wide = reach(|p| p.prims.iter().map(|q| { let r = p.rot.mul(q.rot); (p.pos + p.rot.rot(q.pos)).x.abs() + r.rot(X).x.abs() * q.half.x + r.rot(Y).x.abs() * q.half.y + r.rot(Z).x.abs() * q.half.z }).fold(0.0, f32::max));
        for (n, s) in self.sections.iter_mut().enumerate() {
            let (mut lo, mut hi) = (v(1e9, 1e9, 1e9), v(-1e9, -1e9, -1e9));
            for p in self.parts.iter().filter(|p| p.sec as usize == n) { let b = crate::grid::part_box(p); lo = lo.min(b.0); hi = hi.max(b.1); }
            (s.lo, s.hi) = (lo, hi);
        }
        // the metal's worth starts in the vessels and moves with it into the castings
        let metal: f32 = self.melts.iter().filter(|m| m.kind == crate::melt::Hold::Mould).map(|m| std::mem::take(&mut self.parts[m.pig].value)).sum();
        let units: f32 = self.melts.iter().filter(|m| m.kind == crate::melt::Hold::Vessel).map(|m| m.amount).sum();
        for m in self.melts.iter_mut().filter(|m| m.kind == crate::melt::Hold::Vessel) { m.worth = metal / units; self.parts[m.part].value += m.worth * m.amount; }
        Ship { parts: self.parts, joints: self.joints, rooms: self.rooms, lamps: self.lamps, sections: self.sections, machines: self.machines, rotors: self.rotors, melts: self.melts, upright: self.upright, hinges: self.hinges, rear, wide, start }
    }
}

/// How many whole stories a capital ship has. The seed of a wreck picks one.
pub const STORIES: u8 = 3;
/// Seconds of work, over all shifts, that a capital ship is meant to take.
pub const BIG_PAR: f32 = 14400.0;
thread_local! { static SLIP: std::cell::RefCell<Option<(usize, u8, Ship)>> = const { std::cell::RefCell::new(None) }; }
thread_local! { static DOCK: std::cell::RefCell<Option<(usize, u8, Ship, crate::weld::Fit)>> = const { std::cell::RefCell::new(None) }; }
/// One short piece of the work on a giant, before anyone asks for it. False when there is nothing left to do.
pub fn prepare_big(which: usize, story: u8) -> bool {
    if SLIP.with_borrow(|y| y.as_ref().is_some_and(|y| (y.0, y.1) == (which, story))) { return false; }
    DOCK.with_borrow_mut(|d| {
        if d.as_ref().is_none_or(|d| (d.0, d.1) != (which, story)) { let s = giant::vigil(Builder::new(which), story); let f = crate::weld::Fit::new(&s); *d = Some((which, story, s, f)); return true; }
        let w = d.as_mut().unwrap();
        if w.3.step(&mut w.2, 300) { return true; }
        let w = d.take().unwrap();
        SLIP.set(Some((w.0, w.1, w.2)));
        false
    })
}
/// A capital ship, as one of its stories left it.
pub fn build_big(which: usize, story: u8) -> Ship {
    SLIP.with_borrow_mut(|y| {
        if y.as_ref().is_none_or(|y| (y.0, y.1) != (which, story)) { let mut s = giant::vigil(Builder::new(which), story); crate::weld::fit(&mut s); *y = Some((which, story, s)); }
        y.as_ref().unwrap().2.clone()
    })
}
thread_local! { static YARD: std::cell::RefCell<Vec<Option<Ship>>> = const { std::cell::RefCell::new(vec![]) }; }
/// A whole ship. Laying its seams takes a moment, so each is worked out once and copied from then on.
pub fn build(which: usize) -> Ship {
    YARD.with_borrow_mut(|y| { if y.len() <= which { y.resize_with(which + 1, || None); } y[which].get_or_insert_with(|| make(which)).clone() })
}
fn make(which: usize) -> Ship {
    let b = Builder::new(which);
    let mut s = match which { 0 => mudlark::build(b), 1 => heron::build(b), 2 => orchard::build(b), 3 => thunder::build(b), LINNET => linnet::build(b), BURDOCK => burdock::build(b), SHADE => shade::build(b), ALMANAC => almanac::build(b), HARROW => harrow::build(b), COURTESY => courtesy::build(b), AVALANCHE => avalanche::build(b), ROPEWALK => ropewalk::build(b), UNRUNG => unrung::build(b), CAREFUL => careful::build(b), _ => winter::build(b) };
    crate::weld::fit(&mut s);
    // a casting is not there until its mould is filled, but the seams that will hold it are laid with the rest
    for m in s.melts.iter().filter(|m| m.kind == crate::melt::Hold::Mould) { s.parts[m.pig].alive = false; for j in &mut s.joints { if j.a == m.pig || j.b == m.pig { j.alive = false; } } }
    s
}
