# code-alignment — bcinr v26.11.17

Standing: PASS

## Identity
- Path: `/Users/sac/bcinr`
- Branch at generation: bench/rdtsc-tick-tables
- HEAD: a24f3c00719760995d57479f30d30283600e86ef
- Tracked files: 1519
- Tracked docs markdown: 189

## Build manifests (tracked at the commit above)
- `Cargo.toml`
- `Makefile`
- `ggen.toml`
- `CLAUDE.md`
- `AGENTS.md`
- `README.md`

## Top-level layout (tracked file counts)
- `.`: 75
- `.cargo`: 1
- `.chatmangpt`: 1
- `.ggen`: 4
- `.ggen-v2`: 2
- `.github`: 7
- `.sa2a`: 1
- `benchmarks`: 1
- `book`: 1
- `crates`: 1107
- `docs`: 190
- `ggen`: 17
- `lean`: 1
- `ocel`: 5
- `ontology`: 4
- `oracles`: 9
- `queries`: 11
- `receipts`: 4
- `release`: 1
- `scripts`: 4
- `templates`: 8
- `tools`: 38
- `web`: 27

## Prior doc waves
- `docs/jira/v26.9.16`
- `docs/jira/v26.9.19`
- `docs/jira/v26.11.16`

## Falsifiers
- Any tracked path above absent at HEAD, or a count differing from `git ls-files`.
- HEAD sha not equal to or an ancestor of the live HEAD.

## Acceptance
```bash
python3 ~/zcode-cli/scripts/docs_v261117.py validate /Users/sac/bcinr
```
Expected: exit 0 and `PASS`.

## See Also
- `~/zcode-cli/scripts/docs_v261117.py`
