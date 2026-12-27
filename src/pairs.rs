//! Quick Linnet's stays pull in pairs, one forward and one aft on each jet arm, so an arm is always held evenly.
//! Free one and its partner has the whole load. It holds for a few seconds. Cut it in that time and nothing is harmed;
//! wait too long and it tears loose by itself and bends the arm with its jet.
use crate::math::V3;
use crate::sim::*;

/// How long a stay holds alone, in seconds.
pub const HOLD: f32 = 10.0;
/// The share of an arm's and its turn jet's worth that is lost when the arm bends.
const BENT: f32 = 0.5;

impl Game {
    fn arm_of(&self, i: usize) -> Option<usize> {
        self.joints.iter().filter(|j| j.a == i || j.b == i).map(|j| if j.a == i { j.b } else { j.a }).find(|&o| self.parts[o].name == "Jet arm")
    }
    /// The other stay on the same arm, while it still pulls on it.
    pub fn partner(&self, i: usize) -> Option<usize> {
        let arm = self.arm_of(i)?;
        if !self.parts[arm].alive { return None; }
        self.joints.iter().filter(|j| j.alive && (j.a == arm || j.b == arm)).map(|j| if j.a == arm { j.b } else { j.a }).find(|&o| o != i && self.parts[o].load && self.parts[o].name == "Stay")
    }
    /// Where to cut a stay that holds alone: its seam on the arm.
    pub fn strained(&self, i: usize) -> V3 {
        if let Some(k) = self.hangs_by(i) { return self.seam_at(k, 0.0); }
        let arm = self.arm_of(i);
        self.joints.iter().position(|j| j.alive && (j.a == i && Some(j.b) == arm || j.b == i && Some(j.a) == arm)).map_or(self.ppos(i), |k| self.seam_at(k, 0.0))
    }
    /// A stay has sprung loose: whatever balanced it now carries double.
    pub(crate) fn unpaired(&mut self, i: usize) {
        if self.parts[i].name != "Stay" { return; }
        self.strain.retain(|s| s.0 != i);
        let Some(o) = self.partner(i) else { return };
        if self.strain.iter().any(|s| s.0 == o) { return; }
        self.strain.push((o, HOLD));
        let at = self.ppos(o);
        self.emit("creak", at, 1.0);
        self.say(format!("Wire stay {} has the whole load now. Cut it before it tears.", self.parts[o].label), 1);
    }
    pub(crate) fn pairs(&mut self) {
        for n in (0..self.strain.len()).rev() {
            let (i, was) = self.strain[n];
            if self.parts[i].role == crate::ships::Role::Mirror { continue; } // hanging glass keeps its own time
            // cut in time, or taken off together with its arm
            if !self.parts[i].alive || !self.parts[i].load || self.arm_of(i).is_none_or(|a| !self.joints.iter().any(|j| j.alive && (j.a == i && j.b == a || j.b == i && j.a == a))) { self.strain.swap_remove(n); continue; }
            let t = was - DT;
            self.strain[n].1 = t;
            let at = self.ppos(i);
            // it creaks faster as it gives
            let every = 0.3 + 0.12 * t.max(0.0);
            if (t / every).floor() != (was / every).floor() { self.emit("creak", at, 1.0 - 0.6 * t / HOLD); }
            if t > 0.0 { continue; }
            self.strain.swap_remove(n);
            let arm = self.arm_of(i).unwrap();
            self.slip("Let a stay tear loose", 10);
            self.say(format!("Wire stay {} tore loose and bent the jet arm. Free the two stays of an arm close together.", self.parts[i].label), 2);
            // the whip goes through the arm and the jet at its tip
            for p in 0..self.parts.len() {
                if p != arm && !(self.parts[p].name == "Turn jet" && self.joints.iter().any(|j| j.alive && (j.a == p && j.b == arm || j.a == arm && j.b == p))) { continue; }
                let l = self.parts[p].value * BENT;
                self.parts[p].value -= l;
                self.lost += l;
            }
            self.shake = self.shake.max(0.4);
            for k in 0..self.joints.len() { if self.joints[k].alive && (self.joints[k].a == i || self.joints[k].b == i) { self.cut_joint(k); } }
        }
    }
}
