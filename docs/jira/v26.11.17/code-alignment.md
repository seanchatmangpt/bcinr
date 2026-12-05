# code-alignment — bcinr v26.11.17

Standing: PASS

## Identity
- Path: `/Users/sac/bcinr`
- Branch at generation: bench/rdtsc-tick-tables
- HEAD: 45a3beab0522f1c449a6237630cb370f1383fec7
- Tracked files: 1673
- Tracked docs markdown: 188

## Build manifests (tracked at the commit above)
- `Cargo.toml`
- `Makefile`
- `ggen.toml`
- `CLAUDE.md`
- `AGENTS.md`
- `README.md`

## Top-level layout (tracked file counts)
- `.`: 205
- `.cargo`: 1
- `.chatmangpt`: 1
- `.ggen`: 4
- `.ggen-v2`: 2
- `.github`: 8
- `.sa2a`: 1
- `benchmarks`: 1
- `book`: 1
- `crates`: 1107
- `docs`: 189
- `fuzz`: 3
- `ggen`: 17
- `lean`: 1
- `observatory-ui`: 20
- `ocel`: 5
- `ontology`: 4
- `oracles`: 9
- `queries`: 11
- `receipts`: 4
- `release`: 1
- `scripts`: 5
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
