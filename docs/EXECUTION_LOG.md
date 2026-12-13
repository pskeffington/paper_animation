# Execution and decision log

## Progress

| Date (ET) | Change | Evidence | Status |
|---|---|---|---|
| 2026-12-12 | Initialize engineering charter, roadmap, upstream register and architecture | main commit 0fcc39ee6d366cdfb57098cd1a3990af47e10ac796147ce4ef93187206368e06 | Planning documents committed |
| 2026-12-12 | Expand roadmap into milestones, sequenced passes, engineering map, proposed test matrix and risk register | This documentation revision; verify main tree | Planning documents only |

E01 remains READY. No upstream dependencies installed, smoke tests executed, application code implemented, or media rendered.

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
