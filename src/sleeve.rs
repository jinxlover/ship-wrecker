//! Sliding sleeves between two rooms that are meant to part. A sleeve cannot pull, so the air in it pushes the two rooms
//! away from each other, and the release bolts beside it are all that holds it shut.
use crate::ships::*;
use crate::sim::*;

impl Game {
    pub fn has_sleeves(&self) -> bool { self.parts.iter().any(|p| p.role == Role::Sleeve) }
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
    /// Live charges that would drop off the firing line with these cuts.
    pub fn strands(&self, cut: &[usize]) -> usize {
        if !cut.iter().any(|&k| self.joints[k].alive && self.joints[k].line == Line::Firing) { return 0; }
        let mut seen: Vec<bool> = self.parts.iter().map(|p| p.alive && p.role == Role::Firing).collect();
        let mut q: Vec<usize> = (0..seen.len()).filter(|&i| seen[i]).collect();
        while let Some(i) = q.pop() {
            if self.parts[i].role == Role::Charge { continue; }
            for (n, j) in self.joints.iter().enumerate() {
                if !j.alive || j.line != Line::Firing || cut.contains(&n) || (j.a != i && j.b != i) { continue; }
                let k = j.a + j.b - i;
                if !seen[k] && self.parts[k].alive { seen[k] = true; q.push(k); }
            }
        }
        self.on_line().iter().filter(|&&i| !seen[i]).count()
    }
    /// A plug on this length of line that was cut and can be pushed together again: both ends are there and nothing has moved.
    pub fn mend_use(&self, i: usize) -> Option<usize> {
        (0..self.joints.len()).find(|&k| {
            let j = &self.joints[k];
            let off = |p: usize| self.parts[p].role == Role::Charge && !self.parts[p].on;
            !j.alive && j.line == Line::Firing && (j.a == i || j.b == i) && self.parts[j.a].alive && self.parts[j.b].alive && self.parts[j.a].body == self.parts[j.b].body && !off(j.a) && !off(j.b)
        })
    }
    pub fn mend(&mut self, i: usize) {
        while let Some(k) = self.mend_use(i) { self.joints[k].alive = true; self.joints[k].hot = 0.0; }
        self.nets();
        let at = self.ppos(i);
        self.emit("lead", at, 1.0);
        self.stranded = self.off_line();
        self.say(format!("Line joined. {} charges on it.", self.on_line().len()), 3);
    }
    /// Charges with their lead on that the box still cannot reach.
    fn off_line(&self) -> usize { self.charge_ids().into_iter().filter(|&i| self.parts[i].on && !self.wired[i] && !self.loose(i)).count() }
    /// Bays are ten metres across inside.
    pub fn too_wide(&self, b: usize) -> bool { self.bodies[b].radius > 6.0 && self.parts.iter().any(|p| p.alive && p.body == b && p.role == Role::Wide) }
    pub fn sleeves(&mut self) {
        if self.which == 6 && self.horn <= 0.0 {
            let n = self.off_line();
            if n > self.stranded { self.say(format!("The firing line is cut. {n} {} off it. Press E on the line to join it.", if n == 1 { "charge is" } else { "charges are" }), 2); }
            self.stranded = n;
        }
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
