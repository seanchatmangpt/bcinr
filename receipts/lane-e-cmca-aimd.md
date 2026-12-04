# Lane E: cmca AIMD

Standing: UNVERIFIED

Files: ggen/cmca-aimd/ontologies/cmca-aimd.ttl, templates/cmca/aimd.rs.tera,
ontologies/manifest-fragments/laneE.toml (all under /Users/sac/bcinr).
Query vars: alpha beta_q16 w_min w_max p99p50_max_q16 rho_max_q16 q_min q_max
ref_breach ref_q ref_rho ref_range.
Produces crates/bcinr-cmca/src/aimd.rs: aimd_step, aimd_allocate, check_q (q in [-2,2]
unconditional), kingman_rho_q16, p99_p50_ok. Consumes StabilityRefusal (mod.rs:362).
Not done: `pub mod aimd;` in lib.rs, sorted-latency precondition is caller's.
Validate: not run (coordinator).

## Superseded by wave 2

Mod wiring now has a template: lib-mod-aimd.tera exists. Whether `pub mod aimd;` landed in lib.rs is unverified.
