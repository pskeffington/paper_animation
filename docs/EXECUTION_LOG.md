# Execution and decision log

## Progress

| Date (ET) | Change | Evidence | Status |
|---|---|---|---|
| 2026-12-12 | Initialize engineering charter, roadmap, upstream register and architecture | main commit 0fcc39ee6d366cdfb57098cd1a3990af47e10ac796147ce4ef93187206368e06 | Planning documents committed |
| 2026-12-12 | Expand roadmap into milestones, sequenced passes, engineering map, proposed test matrix and risk register | This documentation revision; verify main tree | Planning documents only |

E01 remains READY. Upstream dependency qualification is still pending. A separate operator-console prototype was implemented and tested locally on 2026-12-12 ET. See [APP.md](../APP.md) for exact prototype capabilities, test commands and limitations.

## Decision and risk register

| ID | Type | Decision / risk | Accountable role | Mitigation / next action | Status |
|---|---|---|---|---|---|
| D01 | Scope | Engineering delivery, not new research | Engineering lead | Keep manuscript generation optional; explain supplied evidence | Recorded |
| D02 | Scope | PDF/CLI/2D first; 3D and desktop next | Engineering lead | Reduce first integration dependencies; keep stable adapter contracts | Proposed baseline |
| D03 | Architecture | Python orchestration and deterministic scene contract | Engineering lead | Validate dependency choices at E01, schema at E03 | Proposed baseline |
| R01 | License | Public code, models and media may have incompatible terms | License reviewer | Pin exact refs and audit before reuse/distribution | Open E01 |
| R02 | Platform | Blender and GPU/CPU availability differ between hosts | Rendering lead | Separate process, optional adapter, smoke tests and 2D fallback | Open E01/E07 |
| R03 | Integrity | PDF extraction or AI planning may alter numerical claims | Ingestion/scene lead | Truth fixture, provenance, schema and human review | Open E02/E03 |
| R04 | Biological fidelity | Animation may imply unsupported molecular motion or causality | Biological rendering lead | Classify evidence, label illustration, review actual output | Open E04/E07 |
| R05 | Confidentiality | Manuscripts may contain private material or adversarial instructions | Security reviewer | Local default, isolated jobs, explicit remote opt-in, input validation | Open E01-E09 |
| R06 | Media quality | Timing/legibility/pronunciation failures | Audio and QA leads | Measured cues, contact sheets, playback and human review | Open E05/E06 |
| R07 | Performance | Runtime and memory not measured | Integration lead | Benchmark E01 and E06; no scale promises before workload evidence | Open |
| R08 | Integration | Too many upstream engines increase operational complexity | Engineering lead | Select smallest tested baseline, defer alternative renderers | Open E01 |

## Next ready action

E01.1: inspect candidate upstream commits, entry points and licenses. Then E01.2-E01.4. Keep pass blocked from acceptance until actual smoke-test output is recorded.

## Operator console prototype

2026-12-12 ET: app.py, web/index.html, requirements.txt, demo.txt, tests/test_app.py and APP.md implement local observable deterministic workers, a source-review gate, narration, 720p excerpt animatics and exports. Linux/Python 3.13.5: 3/3 unit/integration tests passed; direct HTTP job flow and byte-range serving verified; missing mutation-token rejected; Python and JavaScript syntax checked. Demo media decoded successfully, 23.208008 seconds, SHA-256 e8ef935bdad0da30db09c6c6023c1d385fbadff7da6dd27e242e40a8238be159. Browser automation blocked by environment policy; PDF extraction, macOS, scientific/audio and visual browser acceptance pending. This prototype is not an accepted E01-E06 release or autonomous agent runtime.

## Codex engineering specification pass

2026-12-12 ET: inspected baseline 5041b49e0d1bb412fade875042031a3a761c7eb51cf35655aead62e4c588dd09, app.py, web/index.html, tests/test_app.py, requirements.txt, APP.md, AGENTS.md and existing roadmap/architecture/acceptance records. Added CODEX.md, docs/REQUIREMENTS.md, docs/IO_CONTRACT.md, docs/AGENT_RUNTIME.md and docs/TEST_PLAN.md; linked them into canonical planning records. No executable source or test code changed. Existing implementation supports deterministic stage telemetry, not model agents. Proposed v1 contracts, local model interface and additive migration require implementation. Prior runtime results remain historical; no fresh tests or independent reviewer run were performed for this documentation pass. E01 remains READY. Next task C01/E01.1: reproduce baseline and inspect/pin upstream dependencies.
