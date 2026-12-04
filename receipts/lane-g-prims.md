# Lane G prims receipt

Standing: UNVERIFIED

Files (under /Users/sac/bcinr/ggen/prims/): ontologies/lane-g.ttl, ontologies/manifest-fragments/lane07.toml,
templates/simd/{neon,portable}.tera, templates/queue/{spsc_ring,chase_lev}.tera,
templates/sched/continuation.tera, templates/test/ct_leakage.tera.

Query vars: neon (fn_name, intrinsic, ord); portable (fn_name, wasm, swar, ord); ring (type_name,
cap_log2, pad); deque (type_name, cap_log2); cont (type_name, n_regs, size); ct (fn_name, call_a,
call_b, ord).

Signatures: consumed ct_select_u8/u32(cond, a, b); none cross-lane. SPEC-ONLY (templates and ontology
declare them; nothing rendered): SpscRing::{push,pop}, ChaseLevDeque::{push,pop,steal}, Continuation,
`*_u8x16([u8;16],[u8;16])->[u8;16]`.

Outputs would target crates/bcinr-logic/src/prims/ and tests/ct_leakage.rs; both are ABSENT on disk.
Grep re-check (2026-12-03): `ChaseLevDeque` appears only in ggen/prims/ontologies/lane-g.ttl,
ggen/prims/templates/queue/chase_lev.tera, crates/bcinr-logic/src/SAFETY.md, and this receipt; zero
`.rs` matches under crates/. `SpscRing` has no rendered type; the only `.rs` hits are the pre-existing,
unrelated `SpscRingState` (abstractions/spsc_ring_buffer.rs, patterns/wait_free_multicast.rs).
Mod wiring is not done. Validate: not run. Possible risk: ct_leakage timing is load-sensitive.

## Superseded by wave 2

Mod wiring now has templates: generated-profile-q-gate.tera and lib-mod-prims.tera exist.
Whether the wiring is applied in the crate is unverified.
