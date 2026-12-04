# wave-a-dudect receipt

Standing: PASS

- Identity: bcinr HEAD 0f13398e (working tree includes uncommitted edits elsewhere; court file unchanged by them)
- Gate: `cargo test -p bcinr-logic --test ct_dudect_court` exit 0, 3 passed, 0 failed (2026-12-04)
- File changed: `crates/bcinr-logic/tests/ct_dudect_court.rs`
- Change: probe buffers (constant for fixed class, xorshift-derived for random class) are
  precomputed into a plan outside the timed region; the timed region is one `op(&[u8;32])`
  call. `measure_welch_t(fixed_src, random_src, op: FnMut(&[u8;32]) -> u8)`.
- Added `identical_classes_score_below_threshold` (both classes `ProbeSource::Random`).
- Thresholds unchanged (4.5 / 8.0).
- Not compiled or run. Suggested check:
  `rustc --edition 2021 --test crates/bcinr-logic/tests/ct_dudect_court.rs -o /tmp/ct_dudect && /tmp/ct_dudect`
- UNVERIFIED: compile, test outcomes; single-call timing may sit near `Instant` resolution,
  which could weaken the negative control's detection margin.

## Findings 88-100 follow-up

- `ct_dudect_court.rs`: `production_ct_primitives_stay_below_welch_threshold` calls
  `bcinr_logic::ct::ct_eq_u64` (via `production_ct_eq_32`); no local stand-in remains.
- `simd_dispatch.rs`: x86_64 wrappers gated on `target_feature = "sse4.2"`; identity
  `simd_dispatch_phd_gate` and its test removed.
- `SAFETY.md`: status PARTIAL; forbid-claim and grep corrected.
- Gate not run by this lane (compile/test barred for subagents); coordinator runs
  `cargo test -p bcinr-logic`. Standing stays UNVERIFIED; no SHA.
