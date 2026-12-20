//! Deterministic randomness for map generation: a seeded RNG, seed mixing
//! (so a sub-map's seed comes from its parent's), and tileable value noise.
//! Spec: docs/spec/world.md (Randomness).

/// SplitMix64 step: mixes any 64-bit value into a well-spread one.
pub const fn mix(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// A seed derived from a parent seed and a label (e.g. a door number).
pub const fn derive(seed: u64, label: u64) -> u64 {
    mix(seed ^ mix(label.wrapping_add(0x5155_4e56_4c49_434b)))
}

/// xorshift64* RNG.
#[derive(Debug, Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(mix(seed) | 1)
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }

    /// Uniform in [0, 1).
    pub fn f32(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }

    /// Uniform integer in [lo, hi] (inclusive). `hi < lo` returns `lo`.
    pub fn range(&mut self, lo: i32, hi: i32) -> i32 {
        if hi <= lo {
            return lo;
        }
        lo + (self.next_u64() % (hi - lo + 1) as u64) as i32
    }

    pub fn chance(&mut self, p: f32) -> bool {
        self.f32() < p
    }

    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.range(0, items.len() as i32 - 1) as usize]
    }

    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            let j = self.range(0, i as i32) as usize;
            items.swap(i, j);
        }
    }
}

/// Hash of an integer lattice point to [0, 1).
fn lattice(seed: u64, x: i64, y: i64) -> f32 {
    let h = mix(seed ^ mix((x as u64).wrapping_mul(0x9e37_79b9) ^ (y as u64).wrapping_mul(0x85eb_ca6b).rotate_left(17)));
    (h >> 40) as f32 / (1u64 << 24) as f32
}

/// Value noise in [0, 1) with lattice spacing `cell`, smoothly interpolated.
/// With `period` = (px, py) lattice points the noise repeats every
/// px·cell × py·cell, so a wrapping map's seams join (0 = no wrap on that axis).
pub fn value_noise(seed: u64, x: f32, y: f32, cell: f32, period: (i64, i64)) -> f32 {
    let (fx, fy) = (x / cell, y / cell);
    let (x0, y0) = (fx.floor() as i64, fy.floor() as i64);
    let (tx, ty) = (fx - x0 as f32, fy - y0 as f32);
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let wrap = |v: i64, p: i64| if p > 0 { v.rem_euclid(p) } else { v };
    let at = |dx: i64, dy: i64| lattice(seed, wrap(x0 + dx, period.0), wrap(y0 + dy, period.1));
    let top = at(0, 0) + (at(1, 0) - at(0, 0)) * s(tx);
    let bottom = at(0, 1) + (at(1, 1) - at(0, 1)) * s(tx);
    top + (bottom - top) * s(ty)
}

/// Fractal noise: `octaves` layers of value noise, each half the cell size
/// and half the weight of the last, normalized to [0, 1). `wrap` = map size in
/// cells per axis to tile over (0 = no wrap); each octave's period follows it.
pub fn fbm(seed: u64, x: f32, y: f32, cell: f32, octaves: u32, wrap: (i32, i32)) -> f32 {
    let (mut sum, mut weight, mut total, mut c) = (0.0, 1.0, 0.0, cell);
    for o in 0..octaves {
        let period = |w: i32| if w > 0 { ((w as f32 / c).round() as i64).max(1) } else { 0 };
        // Snap the cell so the period divides the map exactly.
        let cx = if wrap.0 > 0 { wrap.0 as f32 / period(wrap.0) as f32 } else { c };
        let cy = if wrap.1 > 0 { wrap.1 as f32 / period(wrap.1) as f32 } else { c };
        let px = period(wrap.0);
        let py = period(wrap.1);
        // Non-square cells: scale y into x's lattice.
        let v = value_noise(seed.wrapping_add(o as u64 * 7919), x, y * cx / cy, cx, (px, py));
        sum += v * weight;
        total += weight;
        weight *= 0.5;
        c *= 0.5;
    }
    sum / total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rng_is_deterministic_and_in_range() {
        let mut a = Rng::new(7);
        let mut b = Rng::new(7);
        for _ in 0..1000 {
            assert_eq!(a.next_u64(), b.next_u64());
            let r = a.range(-3, 5);
            b.range(-3, 5);
            assert!((-3..=5).contains(&r));
            let f = a.f32();
            b.f32();
            assert!((0.0..1.0).contains(&f));
        }
        assert_ne!(derive(1, 2), derive(1, 3));
        assert_ne!(derive(1, 2), derive(2, 2));
    }

    #[test]
    fn wrapped_noise_tiles() {
        for &(w, h) in &[(96, 72), (80, 64)] {
            for y in 0..h {
                let a = fbm(3, 0.0, y as f32, 12.0, 3, (w, h));
                let b = fbm(3, w as f32, y as f32, 12.0, 3, (w, h));
                assert!((a - b).abs() < 1e-4, "x seam at y {y}: {a} vs {b}");
            }
            for x in 0..w {
                let a = fbm(3, x as f32, 0.0, 12.0, 3, (w, h));
                let b = fbm(3, x as f32, h as f32, 12.0, 3, (w, h));
                assert!((a - b).abs() < 1e-4, "y seam at x {x}");
            }
        }
    }
}
