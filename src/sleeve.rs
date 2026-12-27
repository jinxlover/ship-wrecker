//! Sliding sleeves between two rooms that are meant to part. A sleeve cannot pull, so the air in it pushes the two rooms
//! away from each other, and the release bolts beside it are all that holds it shut. With the air out it only slides free.
use crate::ships::*;
use crate::math::V3;
use crate::sim::*;

impl Game {
    fn full(&self, i: usize) -> bool { self.parts[i].alive && self.parts[i].role == Role::Sleeve && !self.loose(i) && self.rooms[self.parts[i].rooms[0] as usize].p > 0.25 }
    /// Would firing this box now burst something? It would if every bolt still in beside a full sleeve is on its line.
    pub fn sleeves_full(&self, b: usize) -> bool {
        let on = self.on_box(b);
        (0..self.parts.len()).any(|i| self.full(i) && { let p = self.parts[i].param; (p[0] as usize..(p[0] + p[1]) as usize).all(|k| on.contains(&k) || !self.parts[k].alive || !self.seated(k)) })
    }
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
    /// Inside a sleeve the air is that of the room it opens on.
    pub fn in_sleeve(&self, e: V3) -> Option<usize> {
        let i = (0..self.parts.len()).find(|&i| { let p = &self.parts[i]; p.alive && p.role == Role::Sleeve && !self.loose(i) && { let l = self.local(i, e); l.x.abs() < p.half.x && l.y.abs() < p.half.y && l.z.abs() < p.half.z } })?;
        Some(self.parts[i].rooms[0] as usize)
    }
    /// Bays are ten metres across inside.
    pub fn too_wide(&self, b: usize) -> bool { self.parts.iter().any(|p| p.alive && p.body == b && p.role == Role::Wide && self.bodies[b].radius > 5.5f32.max(p.radius + 0.3)) }
    pub fn sleeves(&mut self) {
        for i in 0..self.parts.len() {
            if self.parts[i].role != Role::Sleeve || !self.parts[i].alive || self.loose(i) { continue; }
            if self.sleeve_held(i, &[]) { continue; }
            let (b, at) = (self.parts[i].body, self.ppos(i));
            for j in &mut self.joints { if j.a == i || j.b == i { j.alive = false; j.hot = 1.0; } }
            self.nets();
            self.rebuild(b, at);
            self.emit("slide", at, 1.0);
        }
    }
    /// Machines that still hum: a pump, a fan and a cooler, each only while it stands in air, and only as loud as that air.
    pub fn hums(&self) -> impl Iterator<Item = (V3, f32)> + '_ {
        (0..self.parts.len()).filter(|&i| self.which == 6 && self.parts[i].alive && !self.loose(i)).filter_map(|i| {
            let k = ["Water pump", "Air plant", "Seed bank"].iter().position(|n| *n == self.parts[i].name)?;
            let p = self.ppos(i);
            Some((p, k as f32 + self.room_at(p).map_or(0.0, |r| self.rooms[r].p) * 0.9))
        })
    }
}
