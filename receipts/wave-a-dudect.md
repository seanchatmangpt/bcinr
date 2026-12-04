# wave-a-dudect receipt

Standing: UNVERIFIED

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
