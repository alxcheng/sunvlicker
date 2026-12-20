//! Turn order by action value (AV). Every fighter waits `BASE / speed` AV for
//! a turn; the lowest AV acts and that much is taken off everyone. A charging
//! fighter has no turn of its own: a charge marker sits on the timeline
//! instead and fires when it comes up. Spec: docs/spec/turn_order.md.

/// AV of one turn at speed 1.
pub const BASE: f32 = 10000.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Side {
    Party,
    Enemy,
}

/// A fighter: its side and its place on that side.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Who {
    pub side: Side,
    pub slot: usize,
}

impl Who {
    pub fn party(slot: usize) -> Self {
        Self { side: Side::Party, slot }
    }

    pub fn enemy(slot: usize) -> Self {
        Self { side: Side::Enemy, slot }
    }
}

/// A charging ability: fires when its `av` reaches the front.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Charge {
    pub ability: usize,
    pub target: Who,
    pub av: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Unit {
    pub who: Who,
    pub speed: f32,
    /// AV left until this fighter's next turn (unused while charging).
    pub av: f32,
    pub alive: bool,
    pub charge: Option<Charge>,
    /// DEF ×2 until this fighter's next turn starts.
    pub defending: bool,
    /// SPD ×2 (for hit chance) until this fighter's next turn starts.
    pub evading: bool,
}

/// One entry of the timeline.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Turn {
    /// A fighter chooses an action.
    Act(Who),
    /// A charge marker fires.
    Fire(Who, Charge),
}

impl Turn {
    pub fn who(&self) -> Who {
        match *self {
            Turn::Act(w) | Turn::Fire(w, _) => w,
        }
    }
}

/// What the acting fighter did, for setting its next wait.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Plan {
    /// Attack, Item, a Special without charge: wait `BASE / speed`.
    Normal,
    /// Same wait, DEF ×2 until the next turn.
    Defend,
    /// Half the wait (`BASE / (2·speed)`), SPD ×2 until the next turn.
    Evade,
    /// Charge an ability: a marker fires `av` from now.
    Charge(Charge),
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Timeline {
    pub units: Vec<Unit>,
}

/// Wait after a normal action.
pub fn wait(speed: f32) -> f32 {
    BASE / speed.max(0.01)
}

impl Timeline {
    /// Fighters from (who, speed); everyone starts one full wait away.
    pub fn new(fighters: &[(Who, f32)]) -> Self {
        let units = fighters
            .iter()
            .map(|&(who, speed)| Unit { who, speed, av: wait(speed), alive: true, charge: None, defending: false, evading: false })
            .collect();
        Self { units }
    }

    pub fn unit(&self, who: Who) -> Option<&Unit> {
        self.units.iter().find(|u| u.who == who)
    }

    pub fn unit_mut(&mut self, who: Who) -> Option<&mut Unit> {
        self.units.iter_mut().find(|u| u.who == who)
    }

    /// AV until a unit's entry comes up, and its sort key: lowest AV first;
    /// on a tie charge markers, then the party, then enemies, then the lower slot.
    fn key(u: &Unit) -> (f32, u8, Side, usize) {
        match u.charge {
            Some(c) => (c.av, 0, u.who.side, u.who.slot),
            None => (u.av, 1, u.who.side, u.who.slot),
        }
    }

    /// The entry that comes up next, without changing anything.
    pub fn peek(&self) -> Option<Turn> {
        self.units
            .iter()
            .filter(|u| u.alive)
            .min_by(|a, b| Self::key(a).partial_cmp(&Self::key(b)).unwrap_or(std::cmp::Ordering::Equal))
            .map(|u| match u.charge {
                Some(c) => Turn::Fire(u.who, c),
                None => Turn::Act(u.who),
            })
    }

    /// Takes the next entry: subtracts its AV from everyone and clears the
    /// fighter's Defend/Evade (they last until its next turn starts).
    pub fn next(&mut self) -> Option<Turn> {
        let turn = self.peek()?;
        let who = turn.who();
        let elapsed = self.unit(who).map(|u| Self::key(u).0).unwrap_or(0.0);
        for u in self.units.iter_mut().filter(|u| u.alive) {
            u.av = (u.av - elapsed).max(0.0);
            if let Some(c) = u.charge.as_mut() {
                c.av = (c.av - elapsed).max(0.0);
            }
        }
        let u = self.unit_mut(who)?;
        u.defending = false;
        u.evading = false;
        // Reported after the time passed (a firing marker has av 0).
        Some(match u.charge {
            Some(c) if matches!(turn, Turn::Fire(..)) => Turn::Fire(who, c),
            _ => turn,
        })
    }

    /// Sets the next wait of a fighter that just acted.
    pub fn finish(&mut self, who: Who, plan: Plan) {
        let Some(u) = self.unit_mut(who) else { return };
        match plan {
            Plan::Normal => u.av = wait(u.speed),
            Plan::Defend => {
                u.av = wait(u.speed);
                u.defending = true;
            }
            Plan::Evade => {
                u.av = wait(u.speed * 2.0);
                u.evading = true;
            }
            Plan::Charge(c) => u.charge = Some(c),
        }
    }

    /// After a charge marker fires: the caster waits a normal turn.
    pub fn finish_fire(&mut self, who: Who) {
        if let Some(u) = self.unit_mut(who) {
            u.charge = None;
            u.av = wait(u.speed);
        }
    }

    /// Cancels a charge (heavy hit or stun); the caster waits a normal turn.
    /// Returns whether there was a charge.
    pub fn interrupt(&mut self, who: Who) -> bool {
        match self.unit_mut(who) {
            Some(u) if u.charge.is_some() => {
                u.charge = None;
                u.av = wait(u.speed);
                true
            }
            _ => false,
        }
    }

    pub fn kill(&mut self, who: Who) {
        if let Some(u) = self.unit_mut(who) {
            u.alive = false;
            u.charge = None;
        }
    }

    /// The next `n` entries, assuming every future action is `Normal`
    /// (and every marker fires). Changes nothing.
    pub fn forecast(&self, n: usize) -> Vec<Turn> {
        let mut t = self.clone();
        let mut out = Vec::with_capacity(n);
        while out.len() < n {
            let Some(turn) = t.next() else { break };
            match turn {
                Turn::Act(w) => t.finish(w, Plan::Normal),
                Turn::Fire(w, _) => t.finish_fire(w),
            }
            out.push(turn);
        }
        out
    }

    /// The forecast if `actor` (whose turn it is now) chose `plan`.
    pub fn forecast_if(&self, actor: Who, plan: Plan, n: usize) -> Vec<Turn> {
        let mut t = self.clone();
        t.finish(actor, plan);
        t.forecast(n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn three() -> Timeline {
        // Speeds 10, 20, 5: waits 1000, 500, 2000.
        Timeline::new(&[(Who::party(0), 10.0), (Who::party(1), 20.0), (Who::enemy(0), 5.0)])
    }

    fn acts(turns: &[Turn]) -> Vec<Who> {
        turns.iter().map(Turn::who).collect()
    }

    #[test]
    fn faster_fighters_act_more_often() {
        // Times: p1 at 500, 1000, 1500, 2000; p0 at 1000, 2000; e0 at 2000.
        let f = three().forecast(7);
        assert_eq!(acts(&f), vec![Who::party(1), Who::party(0), Who::party(1), Who::party(1), Who::party(0), Who::party(1), Who::enemy(0)]);
    }

    #[test]
    fn ties_go_to_markers_then_party_then_lower_slot() {
        let mut t = Timeline::new(&[(Who::enemy(0), 10.0), (Who::party(1), 10.0), (Who::party(0), 10.0)]);
        assert_eq!(t.peek(), Some(Turn::Act(Who::party(0))));
        let c = Charge { ability: 0, target: Who::party(0), av: 1000.0 };
        t.unit_mut(Who::enemy(0)).unwrap().charge = Some(c);
        assert_eq!(t.peek(), Some(Turn::Fire(Who::enemy(0), c)));
    }

    #[test]
    fn next_subtracts_the_elapsed_av() {
        let mut t = three();
        assert_eq!(t.next(), Some(Turn::Act(Who::party(1))));
        assert_eq!(t.unit(Who::party(0)).unwrap().av, 500.0);
        assert_eq!(t.unit(Who::enemy(0)).unwrap().av, 1500.0);
        assert_eq!(t.unit(Who::party(1)).unwrap().av, 0.0);
    }

    #[test]
    fn evade_halves_the_wait_and_defend_does_not() {
        let mut t = three();
        t.next();
        t.finish(Who::party(1), Plan::Evade);
        let u = t.unit(Who::party(1)).unwrap();
        assert_eq!((u.av, u.evading), (250.0, true));
        t.finish(Who::party(1), Plan::Defend);
        let u = t.unit(Who::party(1)).unwrap();
        assert_eq!((u.av, u.defending), (500.0, true));
    }

    #[test]
    fn flags_last_until_the_next_turn_starts() {
        let mut t = three();
        t.next();
        t.finish(Who::party(1), Plan::Defend);
        assert!(t.unit(Who::party(1)).unwrap().defending);
        // p0 acts at 500, then p1 at 500.
        assert_eq!(t.next(), Some(Turn::Act(Who::party(0))));
        assert!(t.unit(Who::party(1)).unwrap().defending);
        t.finish(Who::party(0), Plan::Normal);
        assert_eq!(t.next(), Some(Turn::Act(Who::party(1))));
        assert!(!t.unit(Who::party(1)).unwrap().defending);
    }

    #[test]
    fn a_charging_caster_is_skipped_until_its_marker_fires() {
        let mut t = three();
        t.next(); // p1 acts
        let c = Charge { ability: 3, target: Who::enemy(0), av: 1200.0 };
        t.finish(Who::party(1), Plan::Charge(c));
        let f = t.forecast(4);
        // p0 at 500, p0 at 1500, marker at 1200 comes between, e0 at 1500 (tie: party first).
        assert_eq!(f[0], Turn::Act(Who::party(0)));
        assert_eq!(f[1], Turn::Fire(Who::party(1), Charge { av: 0.0, ..c }));
        assert!(!f.iter().any(|x| *x == Turn::Act(Who::party(1))) || f.iter().position(|x| matches!(x, Turn::Fire(..))) < f.iter().position(|x| *x == Turn::Act(Who::party(1))));
    }

    #[test]
    fn interrupt_drops_the_marker() {
        let mut t = three();
        t.next();
        t.finish(Who::party(1), Plan::Charge(Charge { ability: 0, target: Who::enemy(0), av: 3000.0 }));
        assert!(t.interrupt(Who::party(1)));
        let u = t.unit(Who::party(1)).unwrap();
        assert_eq!((u.charge, u.av), (None, 500.0));
        assert!(!t.interrupt(Who::party(1)));
    }

    #[test]
    fn forecast_changes_nothing_and_matches_real_turns() {
        let mut t = three();
        let before = t.clone();
        let f = t.forecast(10);
        assert_eq!(t, before);
        for want in f {
            let got = t.next().unwrap();
            assert_eq!(got.who(), want.who());
            match got {
                Turn::Act(w) => t.finish(w, Plan::Normal),
                Turn::Fire(w, _) => t.finish_fire(w),
            }
        }
    }

    #[test]
    fn forecast_if_shows_where_the_actor_lands() {
        let mut t = three();
        t.next(); // p1 now; p0 500 away, e0 1500
        let normal = t.forecast_if(Who::party(1), Plan::Normal, 3);
        let evade = t.forecast_if(Who::party(1), Plan::Evade, 3);
        // Normal: p1 lands at 500, tied with p0 (same side, lower slot first);
        // then p1 again at 1000, before p0 at 1500.
        assert_eq!(acts(&normal), vec![Who::party(0), Who::party(1), Who::party(1)]);
        // Evade: p1 lands at 250, before p0.
        assert_eq!(acts(&evade), vec![Who::party(1), Who::party(0), Who::party(1)]);
    }
}
