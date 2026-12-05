// UNVERIFIED: not compiled or run (cargo fetch blocked). Times bcinr_logic::ct::ct_eq_u64
// (production) via a 4-word fold; no 32-byte production primitive exists. Timing courts are load-sensitive:
// a pass/fail here is only meaningful on a quiet machine; the negative control must flag first.
#![forbid(unsafe_code)]

use std::hint::black_box;
use std::time::Instant;

const SAMPLES_PER_CLASS: usize = 50_000;
const MAX_ABS_T_PASS: f64 = 4.5;
const MIN_ABS_T_POISON_DETECT: f64 = 8.0;

#[derive(Default, Clone, Copy)]
struct WelfordStats {
    n: f64,
    mean: f64,
    m2: f64,
}

impl WelfordStats {
    #[inline]
    fn push(&mut self, x: f64) {
        self.n += 1.0;
        let delta = x - self.mean;
        self.mean += delta / self.n;
        let delta2 = x - self.mean;
        self.m2 += delta * delta2;
    }

    fn variance(&self) -> f64 {
        if self.n < 2.0 {
            0.0
        } else {
            self.m2 / (self.n - 1.0)
        }
    }
}

fn welch_t_abs(class_fixed: &WelfordStats, class_random: &WelfordStats) -> f64 {
    let v0 = class_fixed.variance() / class_fixed.n;
    let v1 = class_random.variance() / class_random.n;
    let denom = (v0 + v1).sqrt();
    if denom == 0.0 {
        0.0
    } else {
        ((class_fixed.mean - class_random.mean) / denom).abs()
    }
}

/// Where a class draws its probe buffer from. Buffers are built before timing.
#[derive(Clone, Copy)]
enum ProbeSource {
    Constant([u8; 32]),
    Random,
}

#[inline]
fn xorshift(prng: &mut u64) -> u64 {
    *prng ^= *prng << 13;
    *prng ^= *prng >> 7;
    *prng ^= *prng << 17;
    *prng
}

fn build_probe(src: ProbeSource, prng: &mut u64) -> [u8; 32] {
    match src {
        ProbeSource::Constant(buf) => buf,
        ProbeSource::Random => {
            let mut buf = [0u8; 32];
            for chunk in buf.chunks_exact_mut(8) {
                chunk.copy_from_slice(&xorshift(prng).to_le_bytes());
            }
            buf
        }
    }
}

/// Both classes execute the identical timed work: one call of `op` on a pre-built probe.
fn measure_welch_t<F>(fixed_src: ProbeSource, random_src: ProbeSource, mut op: F) -> f64
where
    F: FnMut(&[u8; 32]) -> u8,
{
    let mut raw_fixed = Vec::with_capacity(SAMPLES_PER_CLASS);
    let mut raw_rand = Vec::with_capacity(SAMPLES_PER_CLASS);
    let mut prng: u64 = 0x9E37_79B9_7F4A_7C15;

    // Precompute class labels and probe buffers outside the timed region.
    let mut plan: Vec<(bool, [u8; 32])> = Vec::with_capacity(SAMPLES_PER_CLASS * 2);
    for _ in 0..(SAMPLES_PER_CLASS * 2) {
        let is_random_class = (xorshift(&mut prng) & 1) == 1;
        let src = if is_random_class {
            random_src
        } else {
            fixed_src
        };
        plan.push((is_random_class, build_probe(src, &mut prng)));
    }

    for (is_random_class, probe) in &plan {
        let probe: &[u8; 32] = probe;
        let t0 = Instant::now();
        let out = op(black_box(probe));
        let elapsed_ns = t0.elapsed().as_nanos() as f64;
        black_box(out);
        let is_random_class = *is_random_class;

        if is_random_class {
            raw_rand.push(elapsed_ns);
        } else {
            raw_fixed.push(elapsed_ns);
        }
    }

    let mut pooled = raw_fixed.clone();
    pooled.extend_from_slice(&raw_rand);
    pooled.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let crop_ceiling = pooled[(pooled.len() * 95) / 100];

    let mut s_fixed = WelfordStats::default();
    let mut s_rand = WelfordStats::default();
    for &x in &raw_fixed {
        if x <= crop_ceiling {
            s_fixed.push(x);
        }
    }
    for &x in &raw_rand {
        if x <= crop_ceiling {
            s_rand.push(x);
        }
    }

    welch_t_abs(&s_fixed, &s_rand)
}

#[inline(never)]
fn intentionally_leaky_compare(a: &[u8; 32], b: &[u8; 32]) -> u8 {
    for i in 0..32 {
        if black_box(a[i]) != black_box(b[i]) {
            return 0;
        }
        let mut spin = 0u64;
        for k in 0..32 {
            spin = spin.wrapping_add(black_box(k));
        }
        black_box(spin);
    }
    0xFF
}

/// Times the production `bcinr_logic::ct::ct_eq_u64` primitive: the 32-byte probe is
/// folded as four u64 words, AND-ing the primitive's 0/1 results (branch-free glue only).
#[inline(never)]
fn production_ct_eq_32(a: &[u8; 32], b: &[u8; 32]) -> u8 {
    let mut acc = 1u64;
    for i in 0..4 {
        let wa = u64::from_le_bytes(black_box(a[i * 8..i * 8 + 8].try_into().unwrap()));
        let wb = u64::from_le_bytes(black_box(b[i * 8..i * 8 + 8].try_into().unwrap()));
        acc &= bcinr_logic::ct::ct_eq_u64(wa, wb);
    }
    acc as u8
}

#[test]
fn negative_control_leaky_branch_must_be_caught() {
    let secret = [0xA5u8; 32];
    let t_poison = measure_welch_t(
        ProbeSource::Constant(secret),
        ProbeSource::Random,
        |probe| intentionally_leaky_compare(&secret, probe),
    );

    assert!(
        t_poison >= MIN_ABS_T_POISON_DETECT,
        "VACUOUS CT HARNESS: leaky negative-control only scored |t| = {t_poison:.2} (expected >= {MIN_ABS_T_POISON_DETECT})"
    );
}

#[test]
fn production_ct_primitives_stay_below_welch_threshold() {
    let secret = [0x5Au8; 32];
    let t_ct = measure_welch_t(
        ProbeSource::Constant(secret),
        ProbeSource::Random,
        |probe| production_ct_eq_32(&secret, probe),
    );

    assert!(
        t_ct <= MAX_ABS_T_PASS,
        "SIDE-CHANNEL LEAK REFUSED: production_ct_eq_32 scored |t| = {t_ct:.2} > {MAX_ABS_T_PASS}"
    );
}

#[test]
fn identical_classes_score_below_threshold() {
    // Both classes draw from the same random distribution through the same CT function:
    // any |t| above threshold is harness noise, not a leak.
    let secret = [0x5Au8; 32];
    let t_same = measure_welch_t(ProbeSource::Random, ProbeSource::Random, |probe| {
        production_ct_eq_32(&secret, probe)
    });

    assert!(
        t_same <= MAX_ABS_T_PASS,
        "HARNESS NOISE EXCEEDS THRESHOLD: identical classes scored |t| = {t_same:.2} > {MAX_ABS_T_PASS}"
    );
}
