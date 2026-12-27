//! Sliding sleeves between two rooms that are meant to part. A sleeve cannot pull, so the air in it pushes the two rooms
//! away from each other, and the release bolts beside it are all that holds it shut.
use crate::ships::*;
use crate::sim::*;

impl Game {
    /// Does any bolt still join both sides of this sleeve? `param` is its first bolt and how many there are.
    pub fn sleeve_held(&self, i: usize) -> bool {
        let p = self.parts[i].param;
        (p[0] as usize..(p[0] + p[1]) as usize).any(|k| self.parts[k].alive && self.joints.iter().filter(|j| j.alive && j.line == Line::None && (j.a == k || j.b == k)).count() > 1)
    }
    pub fn sleeves(&mut self) {
        for i in 0..self.parts.len() {
            if self.parts[i].role != Role::Sleeve || !self.parts[i].alive || self.loose(i) { continue; }
            if self.rooms[self.parts[i].rooms[0] as usize].p < 0.25 || self.sleeve_held(i) { continue; }
            let (b, at) = (self.parts[i].body, self.ppos(i));
            for j in &mut self.joints { if j.a == i || j.b == i { j.alive = false; j.hot = 1.0; } }
            self.nets();
            self.rebuild(b, at);
        }
    }
}
