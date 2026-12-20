//! Whether a normal attack lands: attacker speed against defender speed
//! (Evade doubles the defender's). A placeholder until the damage and
//! accuracy formulas are designed (docs/design/battle.md, open questions).
//! Spec: docs/spec/turn_order.md (Hit chance).

pub const BASE: f32 = 0.75;
/// Chance gained per point the attacker is faster.
pub const PER_SPEED: f32 = 0.03;
pub const MIN: f32 = 0.2;
pub const MAX: f32 = 0.95;

/// `clamp(BASE + PER_SPEED·(attacker − defender), MIN, MAX)`.
pub fn hit_chance(attacker_speed: f32, defender_speed: f32) -> f32 {
    (BASE + PER_SPEED * (attacker_speed - defender_speed)).clamp(MIN, MAX)
}

/// A roll in [0, 1) hits when it is below the chance.
pub fn lands(roll: f32, chance: f32) -> bool {
    roll < chance
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn faster_hits_more_and_evade_hurts() {
        assert!((hit_chance(10.0, 10.0) - 0.75).abs() < 1e-6);
        assert!((hit_chance(7.0, 14.0) - 0.54).abs() < 1e-5);
        assert_eq!(hit_chance(7.0, 28.0), MIN, "an evading ESE");
        assert_eq!(hit_chance(30.0, 1.0), MAX);
        assert!(lands(0.5, 0.54) && !lands(0.6, 0.54));
    }
}
