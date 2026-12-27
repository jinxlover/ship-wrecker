//! Fuel burners under a furnace. A burner is a fuel line listed as the heat of a vessel (see `melt.rs`).
//!
//! One rule: a lit burner heats its furnace for as long as there is fuel in it, and with its supply shut it burns its own
//! pipe dry in a few seconds. So flame lit means a hot furnace and a full pipe; flame out means a safe pipe and metal that sets.
use crate::math::*;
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
    /// What closing or opening a valve means on a ship whose furnaces burn fuel.
    pub fn valve_note(&self, i: usize) -> Option<String> {
        let lit = (0..self.parts.len()).filter(|&k| self.flame(k)).count();
        if !self.parts.iter().enumerate().any(|(k, _)| self.burner(k)) { return None; }
        if self.parts[i].on { return Some("Valve open. The pipe is filling.".into()); }
        let tanks = self.parts.iter().any(|p| p.alive && p.role == Role::Tank && p.content > 0.0) && self.parts.iter().enumerate().any(|(k, p)| p.alive && p.role == Role::FuelLine && self.fed[k]);
        Some(match (self.parts[i].label, tanks) {
            (n, _) if !n.is_empty() => if lit > 0 { format!("Valve {n} shut. Its flame burns the pipe dry, then goes out.") } else { format!("Valve {n} shut.") },
            (_, true) => "Tank shut. The other one still feeds the pipes.".into(),
            _ if lit > 0 => "Both tanks shut. Any flame still lit burns its pipes dry, then goes out.".into(),
            _ => "Both tanks shut. No flame is left to empty the pipes. Use the purge port.".into(),
        })
    }
    /// The aim line for metal that would land on something full of fuel.
    pub fn fuel_ahead(&self, k: usize) -> Option<String> { if self.volatile(k) { Some(format!("Will set fire to {}", self.parts[k].name.to_lowercase())) } else { None } }
    /// Molten metal on something full of fuel.
    pub fn scald(&mut self, i: usize, at: V3) {
        if !self.volatile(i) || self.fires.iter().any(|f| f.part == i) { return; }
        self.slip("Poured metal on a full fuel pipe", 20);
        self.say("The metal set fire to a full fuel pipe. Shut a valve in its path.", 2);
        self.emit("ignite", at, 1.0);
        self.ignite(i, at);
    }
}
