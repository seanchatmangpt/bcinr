//! dudect-style leakage harness for `bcinr_logic::ct`: Welch t-test over CPU cycle counts
//! (aarch64 CNTVCT_EL0 / x86_64 RDTSC; no wall clock) on two input classes, cropped percentiles.
//! Flake guard: SAMPLES >= MIN_N is enforced; a failing target is re-measured once with a fresh
//! seed and fails only if BOTH runs exceed T_THRESHOLD with the same sign. Generated.
use bcinr_logic::ct::*;
use std::hint::black_box;

/// |t| above this is reported as leakage (dudect convention).
const T_THRESHOLD: f64 = 4.5;
/// Minimum samples per run; below this the t statistic is not trusted.
const MIN_N: usize = 100_000;
const SAMPLES: usize = 200_000;
const BATCH: usize = 64;
const _: () = assert!(SAMPLES >= MIN_N);

#[inline(always)]
fn cycles() -> u64 {
    #[cfg(target_arch = "aarch64")]
    {
        let v: u64;
        // SAFETY-free: reading the virtual counter is a plain register read.
        unsafe { std::arch::asm!("isb", "mrs {0}, cntvct_el0", out(reg) v, options(nostack)) };
        v
    }
    #[cfg(target_arch = "x86_64")]
    {
        unsafe { core::arch::x86_64::_rdtsc() }
    }
    #[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
    {
        compile_error!("ct_leakage requires a cycle counter (aarch64 or x86_64)");
    }
}

#[derive(Default)]
struct Welford {
    n: f64,
    mean: f64,
    m2: f64,
}
impl Welford {
    fn push(&mut self, x: f64) {
        self.n += 1.0;
        let d = x - self.mean;
        self.mean += d / self.n;
        self.m2 += d * (x - self.mean);
    }
    fn var(&self) -> f64 {
        self.m2 / (self.n - 1.0)
    }
}

fn welch_t(a: &Welford, b: &Welford) -> f64 {
    assert!(
        a.n as usize >= MIN_N / 4 && b.n as usize >= MIN_N / 4,
        "too few samples per class"
    );
    let se = (a.var() / a.n + b.var() / b.n).sqrt();
    if se == 0.0 {
        return 0.0;
    }
    (a.mean - b.mean) / se
}

struct Xs(u64);
impl Xs {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

/// Collect cycle counts for both classes (interleaved by random coin), crop the slowest 5%.
/// Both classes invoke the identical `op(c, r)` so class dispatch never creates I-cache skew.
fn measure_seeded(seed: u64, op: &mut impl FnMut(u64, u64) -> u64) -> f64 {
    let mut rng = Xs(seed);
    let mut ta = Vec::with_capacity(SAMPLES / 2 + BATCH);
    let mut tb = Vec::with_capacity(SAMPLES / 2 + BATCH);
    for _ in 0..SAMPLES {
        let class_b = rng.next() & 1 == 1;
        let c = black_box(class_b as u64);
        let r = rng.next();
        let s = cycles();
        let mut acc = 0u64;
        for i in 0..BATCH as u64 {
            acc ^= op(c, r ^ i);
        }
        black_box(acc);
        let dt = cycles().wrapping_sub(s) as f64;
        if class_b {
            tb.push(dt)
        } else {
            ta.push(dt)
        }
    }
    let (mut wa, mut wb) = (Welford::default(), Welford::default());
    for (v, w) in [(&mut ta, &mut wa), (&mut tb, &mut wb)] {
        v.sort_by(|x, y| x.total_cmp(y));
        let keep = v.len() * 95 / 100;
        for x in &v[..keep] {
            w.push(*x);
        }
    }
    welch_t(&wa, &wb)
}

/// Retry-once policy: returns (t1, t2). Second run only happens if the first exceeds threshold.
fn measure(mut op: impl FnMut(u64, u64) -> u64) -> (f64, f64) {
    let t1 = measure_seeded(0x9E37_79B9_7F4A_7C15, &mut op);
    if t1.abs() <= T_THRESHOLD {
        return (t1, t1);
    }
    let t2 = measure_seeded(0xD1B5_4A32_D192_ED03, &mut op);
    (t1, t2)
}

fn flagged(t: (f64, f64)) -> bool {
    t.0.abs() > T_THRESHOLD && t.1.abs() > T_THRESHOLD && t.0.signum() == t.1.signum()
}

/// Positive control: a deliberately data-dependent loop must be flagged, else the harness is vacuous.
#[test]
fn dudect_detects_leaky_control() {
    let t = measure(|c, r| {
        if c == 0 {
            black_box(r)
        } else {
            let mut x = r;
            for _ in 0..(r & 0x3f) + 64 {
                x = black_box(x.wrapping_mul(31).wrapping_add(1));
            }
            x
        }
    });
    assert!(flagged(t), "harness failed to flag leaky control, t={t:?}");
}

#[test]
fn dudect_ct_select_u8() {
    let t = measure(|c, r| u64::from(ct_select_u8(c as u8, r as u8, 0x55)));
    assert!(!flagged(t), "ct_select_u8 leaks: t={t:?}");
}

#[test]
fn dudect_ct_select_u32() {
    let t = measure(|c, r| u64::from(ct_select_u32(c as u32, r as u32, 0xBEEF)));
    assert!(!flagged(t), "ct_select_u32 leaks: t={t:?}");
}
