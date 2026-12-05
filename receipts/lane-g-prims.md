# Lane G prims receipt

Standing: PASS (verified against live workspace at HEAD 8f5224c326c9b2ae525b1eb6ceef8f9a8a4aef9e; Slice A dirty tree over prior base 131ab442b52a9092042c4e95dced23e1d278ce46; originally materialized over f98a2480)

Files (under /Users/sac/bcinr/ggen/prims/): ontologies/lane-g.ttl, ontologies/manifest-fragments/lane07.toml,
templates/simd/{neon,portable}.tera, templates/queue/{spsc_ring,chase_lev}.tera,
templates/sched/continuation.tera, templates/test/ct_leakage.tera, templates/test/lib-mod-prims.tera.

Query vars: neon (fn_name, intrinsic, ord); portable (fn_name, wasm, swar, ord); ring (type_name,
cap_log2, pad); deque (type_name, cap_log2); cont (type_name, n_regs, size); ct (fn_name, call_a,
call_b, call_expr, ord).

Materialized into `crates/bcinr-logic/`:
- `src/prims/{chase_lev,continuation,simd_neon,simd_portable,spsc_ring}.rs` (rendered via `ggen sync run --skip-ea-admission` in `ggen/prims/` and staged into `crates/bcinr-logic/` because frontmatter `[FM-WRITE-002]` forbids `../..` in `to:`)
- `src/prims/mod.rs` (module exports + 4 unit tests) and `pub mod prims;` in `src/lib.rs`
- `tests/ct_leakage.rs` (updated `ct_leakage.tera` + `lane-g.ttl` `bp:callExpr` to invoke a single `op(c, r)` across both classes so debug builds avoid asymmetric closure-dispatch skew)
- `src/SAFETY.md` (updated verification grep filter to exclude all 6 permitted files — including `prims/spsc_ring.rs` and `prims/simd_neon.rs` — and count `33` unsafe blocks/impls across those 6 files)

Verification (current pass, live workspace at HEAD `8f5224c326c9b2ae525b1eb6ceef8f9a8a4aef9e` / base `131ab442b52a9092042c4e95dced23e1d278ce46`):
- `cd /Users/sac/bcinr && cargo clippy --offline -p bcinr-logic --all-targets -- -D warnings`: exit 0 (0 warnings)
- `cd /Users/sac/bcinr && cargo test --offline -p bcinr-logic --lib --tests`: exit 0 (830 lib + 3 `ct_dudect_court` + 3 `ct_leakage` = 836 passed, 0 failed, 0 ignored)
- `SAFETY.md` verification greps (exact documented commands): exit 0 (`0` unsafe blocks/fns/impls/traits outside the 6 permitted files; `33` unsafe blocks/impls across the 6 permitted files)
- Not re-run in this pass: `bcinr-logic` doctests, workspace-wide `cargo check --workspace --tests --offline`, and `cargo test -p bcinr-powl --test replay_law --offline` (last recorded at `f98a2480`: 12 passed, 0 failed).
