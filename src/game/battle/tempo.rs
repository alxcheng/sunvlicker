//! Battle music speed from the party's health: it starts at 0.8× and the
//! more HP the party has lost, the faster it gets, up to 1.3× at none left
//! (T030). Spec:
//! docs/spec/turn_order.md (Music).

/// Speed at full HP.
pub const MIN_SPEED: f32 = 0.8;
/// Fastest speed (all party HP lost).
pub const MAX_SPEED: f32 = 1.3;
/// Speeds come in steps this size, so only a few versions of the track load.
pub const STEP: f32 = 0.05;

/// `MIN_SPEED + (MAX_SPEED − MIN_SPEED) × lost`, where `lost = 1 − Σhp / Σmax_hp` over the
/// party (HP below 0 counts as 0), rounded down to a multiple of `STEP`.
pub fn music_speed(party: &[(i32, i32)]) -> f32 {
    let (hp, max) = party.iter().fold((0, 0), |(h, m), &(hp, max)| (h + hp.clamp(0, max), m + max.max(0)));
    let lost = if max <= 0 { 0.0 } else { 1.0 - hp as f32 / max as f32 };
    let raw = MIN_SPEED + (MAX_SPEED - MIN_SPEED) * lost;
    ((raw / STEP + 1e-4).floor() * STEP * 100.0).round() / 100.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speed_rises_with_lost_hp_in_steps() {
        assert_eq!(music_speed(&[(100, 100), (50, 50)]), 0.8);
        assert_eq!(music_speed(&[(0, 100), (0, 50)]), 1.3);
        assert_eq!(music_speed(&[(50, 100), (50, 100)]), 1.05);
        // 10% lost → 0.85; 19% lost → 0.895 → step 0.85.
        assert_eq!(music_speed(&[(90, 100)]), 0.85);
        assert_eq!(music_speed(&[(81, 100)]), 0.85);
        assert_eq!(music_speed(&[]), 0.8);
    }
}
