//! Sliding sleeves between two rooms that are meant to part. A sleeve cannot pull, so the air in it pushes the two rooms
//! away from each other, and the release bolts beside it are all that holds it shut.
use crate::ships::*;
use crate::sim::*;

impl Game {
    fn full(&self, i: usize) -> bool { self.parts[i].alive && self.parts[i].role == Role::Sleeve && !self.loose(i) && self.rooms[self.parts[i].rooms[0] as usize].p > 0.25 }
    /// Would firing the bolts now burst something?
    pub fn sleeves_full(&self) -> bool { (0..self.parts.len()).any(|i| self.full(i)) }
    /// Air in a sleeve that these cuts would set free, because they take the last bolt off it.
    pub fn sleeve_air(&self, cut: &[usize]) -> f32 {
        if cut.is_empty() { return 0.0; }
        (0..self.parts.len()).filter(|&i| self.full(i) && self.sleeve_held(i, &[]) && !self.sleeve_held(i, cut)).map(|i| self.rooms[self.parts[i].rooms[0] as usize].p).fold(0.0, f32::max)
    }
    /// Does any bolt still join both sides of this sleeve? `param` is its first bolt and how many there are.
    pub fn sleeve_held(&self, i: usize, cut: &[usize]) -> bool {
        let p = self.parts[i].param;
        (p[0] as usize..(p[0] + p[1]) as usize).any(|k| self.parts[k].alive && self.joints.iter().enumerate().filter(|(n, j)| j.alive && !cut.contains(n) && j.line == Line::None && (j.a == k || j.b == k)).count() > 1)
    }
    /// Bays are ten metres across inside.
    pub fn too_wide(&self, b: usize) -> bool { self.bodies[b].radius > 6.0 && self.parts.iter().any(|p| p.alive && p.body == b && p.role == Role::Wide) }
    pub fn sleeves(&mut self) {
        for i in 0..self.parts.len() {
            if self.parts[i].role != Role::Sleeve || !self.parts[i].alive || self.loose(i) { continue; }
            if self.rooms[self.parts[i].rooms[0] as usize].p < 0.25 || self.sleeve_held(i, &[]) { continue; }
            let (b, at) = (self.parts[i].body, self.ppos(i));
            for j in &mut self.joints { if j.a == i || j.b == i { j.alive = false; j.hot = 1.0; } }
            self.nets();
            self.rebuild(b, at);
        }
    }
}
