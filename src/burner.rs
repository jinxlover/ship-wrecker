//! Fuel burners under a furnace. A burner is a fuel line listed as the heat of a vessel (see `melt.rs`).
//!
//! One rule: a lit burner heats its furnace for as long as there is fuel in it, and with its supply shut it burns its own
//! pipe dry in a few seconds. So flame lit means a hot furnace and a full pipe; flame out means a safe pipe and metal that sets.
use crate::math::*;
use crate::melt::Hold;
use crate::ships::*;
use crate::sim::*;

/// Pipe-fulls a second that a burner takes from a pipe with nothing behind it.
const DRAW: f32 = 0.25;

impl Game {
    fn burner(&self, i: usize) -> bool { self.parts[i].role == Role::FuelLine && self.melts.iter().any(|m| m.heat.contains(&i)) }
    /// Is this a burner with a flame on it?
    pub fn flame(&self, i: usize) -> bool { let p = &self.parts[i]; p.alive && p.role == Role::FuelLine && p.content > 0.05 && !self.loose(i) && self.burner(i) }
    /// Everything on the same stretch of pipe as `i`: through open valves, up to but not into a tank.
    fn stretch(&self, i: usize) -> Vec<usize> {
        let (mut seen, mut at) = (vec![i], 0);
        while at < seen.len() {
            let k = seen[at];
            at += 1;
            if self.parts[k].role == Role::FuelValve && !self.parts[k].on { continue; }
            for j in self.joints.iter().filter(|j| j.alive && j.line == Line::Fuel) {
                let n = if j.a == k { j.b } else if j.b == k { j.a } else { continue };
                if self.parts[n].alive && self.parts[n].role != Role::Tank && !seen.contains(&n) { seen.push(n); }
            }
        }
        seen
    }
    pub fn burners(&mut self) {
        for i in 0..self.parts.len() {
            if !self.flame(i) || self.fed[i] { continue; }
            let pipe: Vec<usize> = self.stretch(i).into_iter().filter(|&k| self.parts[k].role == Role::FuelLine).collect();
            // two flames on one stretch do not empty it twice as fast, so the wait is always the same
            if pipe.iter().any(|&k| k < i && self.flame(k)) { continue; }
            for &k in &pipe { let p = &mut self.parts[k]; p.content = (p.content - DRAW * DT).max(0.0); if p.content <= 0.05 { p.content = 0.0; } }
            if self.parts[i].content > 0.0 { continue; }
            let out: Vec<usize> = pipe.iter().copied().filter(|&k| self.burner(k)).collect();
            for &k in &out { let p = self.ppos(k); self.emit("flameout", p, 1.0); }
            let full = self.melts.iter().any(|m| m.amount > 0.5 && m.set < 1.0 && m.heat.iter().any(|h| out.contains(h)));
            let who = if out.len() > 1 { "The flames are out and their pipes are empty.".to_string() } else { format!("{} is out. Its pipe is empty.", self.parts[i].name) };
            self.say(if full { format!("{who} The metal starts to set.") } else { format!("{who} Safe to cut.") }, if full { 1 } else { 3 });
        }
    }
    /// Does this ship heat its furnaces with fuel?
    pub fn burns(&self) -> bool { self.melts.iter().any(|m| m.heat.iter().any(|&h| self.parts[h].role == Role::FuelLine)) }
    /// The whole system a part belongs to, through shut valves too, but not into a tank.
    pub fn net(&self, i: usize) -> Vec<usize> {
        let (mut seen, mut at) = (vec![i], 0);
        while at < seen.len() { for (_, n) in self.links(seen[at], Line::Fuel) { if self.parts[n].role != Role::Tank && self.parts[n].role != Role::Plain && !seen.contains(&n) { seen.push(n); } } at += 1; }
        seen
    }
    /// Is there a burner on this system, so that a flame can empty it?
    fn warm(&self, i: usize) -> bool { self.net(i).iter().any(|&k| self.burner(k)) }
    /// A few drops off something that drifts through a pour cost nothing: up to about a seventh of a tap.
    pub fn dripping(&self, s: &crate::melt::Stream) -> bool { self.burns() && !s.flood && s.drip <= 0.15 * crate::melt::TAP }
    /// The fuel pipes on the far side of a shut valve: everything it is joined to that no tank feeds.
    fn beyond(&self, valve: usize) -> Vec<usize> {
        let mut all = vec![];
        for (_, n) in self.links(valve, Line::Fuel) { if self.parts[n].role != Role::Tank && !self.fed[n] { for k in self.stretch(n) { if self.parts[k].role == Role::FuelLine && !all.contains(&k) { all.push(k); } } } }
        all
    }
    /// What closing or opening a valve means on a ship whose furnaces burn fuel.
    pub fn valve_note(&self, i: usize) -> Option<String> {
        if !self.burns() { return None; }
        if !self.warm(i) {
            let name = self.parts[i].name;
            return Some(if self.parts[i].on { format!("{name} open. The pipe is filling.") } else if self.beyond(i).iter().any(|&k| self.volatile(k)) { format!("{name} shut. No flame empties this pipe, so purge it.") } else { format!("{name} shut.") });
        }
        let n = self.parts[i].label;
        if self.parts[i].on {
            let next: Vec<usize> = self.stretch(i);
            return Some(match next.iter().find(|&&k| self.parts[k].open > 0.5 && self.parts[k].name.ends_with(n)) {
                Some(&k) if !n.is_empty() => format!("Valve {n} open, but the {} is burnt through. It stays empty.", self.parts[k].name.to_lowercase()),
                _ if n.is_empty() => "Tank open. The pipes are filling.".into(),
                _ => format!("Valve {n} open. Its pipe is filling."),
            });
        }
        if n.is_empty() && self.parts.iter().enumerate().any(|(k, p)| p.alive && p.role == Role::FuelLine && self.fed[k]) { return Some("Tank shut. The other one still feeds the pipes.".into()); }
        let (pipe, who) = (self.beyond(i), if n.is_empty() { "Both tanks shut.".to_string() } else { format!("Valve {n} shut.") });
        Some(if pipe.iter().any(|&k| self.flame(k)) { format!("{who} The flame burns the pipe dry, then goes out.") }
            else if !pipe.iter().any(|&k| self.volatile(k)) { format!("{who} Its pipe is empty.") }
            else if n.is_empty() { format!("{who} No flame is left to empty the pipes. Use the purge port.") }
            else { format!("{who} Its pipe is full and has no flame to empty it. Shut both tanks, open valve {n}, then purge.") })
    }
    /// Why the purge port will not run, on a ship with burners.
    pub fn purge_note(&self, i: usize) -> Option<String> { if self.burns() { Some(if !self.warm(i) { "A tank still feeds this pipe. Shut its valve first.".into() } else { "The tanks still feed this pipe. Shut both tank valves. A lit burner then empties it for you.".into() }) } else { None } }
    /// A pipe the purge could not reach, because a shut valve cut it off.
    pub fn missed(&self, port: usize) -> Option<String> {
        if !self.burns() { return None; }
        let k = self.net(port).into_iter().find(|&k| self.parts[k].role == Role::FuelLine && self.volatile(k))?;
        Some(format!("{} is still full. Open its valve and purge again.", self.parts[k].name))
    }
    /// What to do about a full pipe before cutting it, in words that name the pipe.
    pub fn advice(&self, i: usize) -> Option<String> {
        if !self.burns() { return None; }
        if self.parts[i].role == Role::Tank { return Some(format!("{} is full. Shut its valve before you cut near it", self.parts[i].name)); }
        if self.parts[i].role == Role::FuelValve {
            let n = self.parts[i].label;
            return Some(if !self.warm(i) { "Fuel in this valve. Shut it, then purge the pipe".into() } else if n.is_empty() { "Fuel in this valve. Shut both tank valves while a burner is lit".into() } else { "Fuel in this valve. Shut it and let the flame go out".into() });
        }
        let (name, n) = (self.parts[i].name, self.parts[i].name.chars().last().filter(|c| c.is_ascii_digit()));
        if !self.warm(i) { return Some(if self.fed[i] { format!("{name} is full. Shut its valve, then purge it") } else { format!("{name} is full. Purge it first") }); }
        let lit = self.stretch(i).iter().any(|&k| self.flame(k));
        Some(match (self.fed[i], n) {
            (true, Some(n)) => format!("{name} is full. Shut valve {n} and let the flame go out"),
            (true, None) => format!("{name} is full. Shut both tank valves while a burner is lit"),
            (false, _) if lit => format!("{name} is still emptying. Wait for the flame to go out"),
            (false, Some(n)) => format!("{name} is full. Shut both tanks, open valve {n}, then purge"),
            (false, None) => format!("{name} is full. Use the purge port"),
        })
    }
    /// A part's name with the number painted on it, if it has one.
    pub fn title(&self, i: usize) -> String { let p = &self.parts[i]; if p.role == Role::Vessel { format!("{} {}", p.name, p.label).trim_end().to_string() } else { p.name.to_string() } }
    /// What shutting a burner's valve costs, said before it is shut.
    pub fn valve_cost(&self, i: usize) -> Option<String> {
        let (p, n) = (&self.parts[i], self.parts[i].label);
        if !self.burns() || p.role != Role::FuelValve || !p.on || !n.starts_with(|c: char| c.is_ascii_digit()) { return None; }
        let m = self.melts.iter().find(|m| m.kind == Hold::Vessel && self.parts[m.part].label == n && m.liquid() > 0.5 && m.heat.iter().any(|&h| self.flame(h)))?;
        Some(format!("Puts out flame {n}. {} starts to set", self.title(m.part)))
    }
    /// The valve that stops a fire where it is burning now.
    pub fn stop_fire(&self, i: usize) -> Option<String> {
        if !self.burns() || self.parts[i].role == Role::Tank { return None; }
        if !self.fed[i] { return Some("Nothing feeds it. Stay clear".into()); }
        Some(match self.parts[i].label { "E" => "Shut the engine valve".into(), "S" => "Shut the satellite valve".into(), "" => "Shut both tank valves".to_string(), n => format!("Shut valve {n}") })
    }
    /// Pipes that still hold fuel, one name for each system.
    pub fn full_pipes(&self) -> Vec<String> {
        let mut out: Vec<String> = vec![];
        if self.burns() { for i in 0..self.parts.len() { if self.parts[i].alive && self.parts[i].role == Role::FuelLine && self.volatile(i) { let n = match self.parts[i].label { "E" => "engine pipe".into(), "S" => "drain pipe".into(), "" => "riser".to_string(), n => format!("pipe {n}") }; if !out.contains(&n) { out.push(n); } } } }
        out
    }
    /// The part to blame when the blade would cut into something full, worst first.
    pub fn culprit(&self) -> Option<String> {
        if !self.burns() { return None; }
        for &k in self.marked.iter().filter(|&&k| self.joints[k].alive) { if self.wet_seam(k) { let j = &self.joints[k]; let i = if self.liquid(j.a) > 0.3 { j.a } else { j.b }; return Some(if self.parts[i].role == Role::Casting { format!("{} is still liquid. Leave it to set", self.parts[i].name) } else { format!("{} is still liquid. Drain it or let it set", self.title(i)) }); } }
        self.marked.iter().filter(|&&k| self.joints[k].alive).flat_map(|&k| self.cut_state(k).fuel).find_map(|i| self.advice(i))
    }
    /// A mould only takes metal while it is held still, or a player could carry the empty ones to whichever line is clear.
    pub fn steady(&self, mould: usize) -> bool { !self.loose(mould) || !self.burns() }
    /// The aim line for metal that would land on something full of fuel.
    pub fn fuel_ahead(&self, k: usize) -> Option<String> { if self.parts[k].role != Role::FuelLine && !self.steady(k) && self.melts.iter().any(|m| m.part == k && m.open()) { Some(format!("The {} is loose. Metal would bounce off", self.parts[k].name.to_lowercase())) } else if self.burns() && self.parts[k].role == Role::Mould { Some(format!("Will splash off the side of the {}", self.parts[k].name.to_lowercase())) } else if self.volatile(k) { Some(format!("Will set fire to {}", self.parts[k].name.to_lowercase())) } else { None } }
    /// Molten metal on something full of fuel.
    pub fn scald(&mut self, i: usize, at: V3) {
        if !self.volatile(i) || self.fires.iter().any(|f| f.part == i) { return; }
        self.slip("Poured metal on a full fuel pipe", 20);
        let stop = self.stop_fire(i).unwrap_or_default();
        self.say(format!("The metal set fire to a full fuel pipe. {stop}."), 2);
        self.emit("ignite", at, 1.0);
        self.ignite(i, at);
    }
}
