# Engineering delivery roadmap

## Objective and scope

Build paper_animation: a reproducible local-first application that converts completed biological and biomedical manuscripts into narrated, editable, scientifically faithful animated video. Deliver engineering capabilities; do not conduct new scientific investigations. Support other disciplines through adapters after the biological workflow is accepted.

The initial release is PDF -> reviewable storyboard -> 2D animation + narration -> 1080p MP4, captions and provenance. The next release adds 3D biological scenes and desktop editing. Distributed rendering is a later deployment option.

## Operator-console prototype

A working early local dashboard now demonstrates observable deterministic processing workers, operator approval, narration and 720p text preview. See [APP.md](APP.md). It is a vertical integration spike, not acceptance of E01-E06. Preserve this working path while executing upstream qualification and replacing text-only adapters with validated scientific scene rendering. Extend the console with genuine model-backed agents and event adapters only after provider permissions, task contracts and source-review controls are established.

## Codex implementation contracts

[CODEX.md](CODEX.md) defines C01-C13 implementation subpasses mapped to the existing E01-E10 gates. [Requirements](docs/REQUIREMENTS.md), [I/O contract](docs/IO_CONTRACT.md), [agent runtime](docs/AGENT_RUNTIME.md) and [test plan](docs/TEST_PLAN.md) specify observable agent operation and release acceptance. C01 reproduced the historical Python baseline and Rust replacement render path on macOS; Ubuntu 24.04.5 x86_64/Rust 1.88.0 qualification passed formatting, all 15 tests, Clippy and pinned RustSec audit on current head in run [49071693670](https://github.com/pskeffington/paper_animation/actions/runs/49071693670). E01 remains IN PROGRESS pending independent dependency/security review, adversarial PDF review and complete asset/model terms. No acceptance gate is promoted by specification changes. Real authorized model-backed planning, event replay and operator task controls are E03/E06 work; deterministic fallback remains required. The active application is Rust-only per the operator's instruction; Python source and manifests were removed after C01 evidence was recorded.

## Milestones

| Milestone | Outcome checkpoint | Passes | Accountable role | Acceptance evidence | Status |
|---|---|---|---|---|---|
| M01 | Reproducible development baseline | E01 | Engineering lead | Pinned candidates, license/security decisions and smoke-test evidence | IN PROGRESS |
| M02 | Manuscript becomes a validated scene plan | E02-E03 | Ingestion and scene lead | Fixture extraction report, validated claims and storyboard, negative tests | NOT STARTED |
| M03 | Working local 2D video application | E04-E06 | Integration lead | Actual narrated 1080p video package, source audit, CLI integration tests and review | NOT STARTED |
| M04 | Biological animation and desktop workflow | E07-E08 | Rendering/desktop lead | Actual structure-based clips, editable timeline, Mac and Linux user-flow evidence | NOT STARTED |
| M05 | Qualified release | E09 | Release lead | Reproducible install, CI, independent security, science and media acceptance | NOT STARTED |
| M06 | Distributed renderer | E10 | Platform lead | Multi-worker execution, cancellation and failure recovery evidence | DEFERRED |

Milestones are accepted only after their constituent gates pass. Roles are functional assignments, not claims of agents being active. The [engineering map](docs/ENGINEERING_MAP.md) defines interfaces and ownership. The [acceptance matrix](docs/ACCEPTANCE.md) defines proposed test thresholds. No dates or throughput estimates are committed before baseline measurement.

## Pass register

| Pass | Purpose | Prerequisites | Deliverable / gate | Status |
|---|---|---|---|---|
| E01 | Evaluate upstream dependencies | None | docs/DEPENDENCY_DECISION.md; pinned revisions, licenses, isolated smoke tests, baseline choice | IN PROGRESS |
| E02 | Ingest manuscript and evidence | E01 | src/paper_animation/ingest, evidence, fixture and extraction report; verify source locators and hashes | NOT STARTED |
| E03 | Construct scene contract | E02 | schemas, planner, validator, deterministic storyboard fixture; reject invalid inputs | NOT STARTED |
| E04 | Render 2D animated scenes | E03 | render2d adapter; biological diagram, source-derived chart and paper figure scene | NOT STARTED |
| E05 | Synchronize audio and video | E03, E04 | audio, compose modules; measured timeline, SRT/VTT, H.264 MP4 | NOT STARTED |
| E06 | Integrate local CLI | E02-E05 | installable CLI, one complete biomedical demo, QA report, reproducible runbook | NOT STARTED |
| E07 | Integrate 3D biology | E06 | render3d adapter, structure provenance, molecular scene, fallback; cell scenes after molecular gate | NOT STARTED |
| E08 | Add desktop workflow | E06 | desktop adapter, storyboard editor, source inspection, preview/cancel/export on macOS and Linux | NOT STARTED |
| E09 | Qualify release | E07, E08 | cross-platform builds, CI, dependency/security report, reviewed media and release checklist | NOT STARTED |
| E10 | Scale rendering | E09 | optional queue, workers, isolated jobs, artifact store, retry/cancel/recovery tests | DEFERRED |

Latest E01 subpass: the two-page synthetic PDF fixture passes actual Poppler extraction and source/page-locator checks on macOS and Linux. PDF extraction is bounded at 8 MiB and 500 pages, and page splitting caps allocations at 501 records before rejecting excess separators. A Poppler integration test builds 500 pages from the synthetic fixture, accepts Poppler's trailing form feed, then rejects a 501st page; it passes on macOS and Ubuntu 24.04/Rust 1.88.0 in run [49072750879](https://github.com/pskeffington/paper_animation/actions/runs/49072750879). Malformed and encrypted PDFs fail before review or artifacts on both hosts; an image-only PDF explicitly fails as unsupported OCR on both. The unbounded `tiny_http` parser was removed and replaced by a Rust standard-library loopback transport with a 16 KiB header ceiling, 64-header cap, 10 MiB body ceiling, strict content-length framing, a total 10-second read deadline from socket acceptance, eight request workers and a 16-connection bounded queue. Parser and real-socket regressions cover these bounds; the full suite passes 16/16 on macOS and Linux. Formatting, Clippy, and pinned audit passed on both; the audit reports zero vulnerabilities plus the existing `ttf-parser` maintenance warning. A live custom-port run uploaded `demo.txt`, reached explicit review, rendered after approval, passed media decode, served H.264 1280x720 output at SHA-256 `ab06811377509ab76a20b519c96af214a2b0815edacfd424b15e935d6740772a`, and returned HTTP 206 for a byte range; browser inspection showed the draft preview playing. The 67-package license-expression and asset/runtime-tool provenance snapshot is in [THIRD_PARTY_INVENTORY.md](docs/THIRD_PARTY_INVENTORY.md); it is not a legal review or release SBOM. E01 remains open pending independent security/license review, adversarial PDF review and full asset/model terms; do not start E02/C03 or deploy.

CI run [49073072187](https://github.com/pskeffington/paper_animation/actions/runs/49073072187) exposed a transient failure-publication race: the job became `failed` before its Ingestion stage changed from `running`. `fail()` now persists terminal job status, stage status and event together under one lock. The fix passed all 16 tests, formatting, Clippy and pinned audit locally and in Ubuntu run [49073265450](https://github.com/pskeffington/paper_animation/actions/runs/49073265450). The earlier failed run remains recorded in [docs/EXECUTION_LOG.md](docs/EXECUTION_LOG.md).

## Execution cards

Each pass owns one verifiable outcome. On failure, retain logs, do not promote the gate, and revert or quarantine only the failed change. Re-run its acceptance tests before promotion. Record actual commands, versions, host, commit, artifacts and reviewer in [execution log](docs/EXECUTION_LOG.md).

### E01 — Dependency evaluation (active; IN PROGRESS)

Owner: engineering lead. Independent reviewers: dependency/security and QA.

- E01.1 Inspect exact upstream commits, entry points, dependencies, license files and model/media terms. Compare Devkota Paper2Video and paper-motion-video first; assess AmadeusBio separately for 3D. Check the minimal native Rust/FFmpeg path.
- E01.2 Create isolated reproducible environments on available macOS and Linux targets; inspect dependencies and commands before execution. Use a project-authored, non-sensitive, redistributable fixture; verify FFmpeg encoders and local/offline behavior.
- E01.3 Execute smoke tests for storyboard/2D rendering and audio/composition; log runtime, CPU/GPU, memory and outputs. Assess feasibility of Blender without making it an MVP blocker.
- E01.4 Write docs/DEPENDENCY_DECISION.md with exact revision pins, license obligations, selected baseline, fallback and unresolved targets.

Gate: at least one actual working 2D path with inspected output, documented optional 3D decision, and no unresolved release-blocking license/security issue for selected baseline. Mark unavailable platforms untested. Do not vendor upstream code or weights before review.

### C01 baseline record — completed on macOS; E01 continues

C01 reproduced the historical Python baseline from revision `37f14d3a1cc135d46daedd47a6353f410c1b7f4a4fe62b6a86b8b649a1abdb6e` with all three existing tests passing after eSpeak NG was built under `/private/tmp`. A Rust-only app and replacement tests preserve the local upload/review/approval/render/preview/export workflow; its tests passed and browser playback advanced successfully. Details, exact commands, versions, artifact hashes and open gates are in [docs/DEPENDENCY_DECISION.md](docs/DEPENDENCY_DECISION.md) and [docs/EXECUTION_LOG.md](docs/EXECUTION_LOG.md). C01 does not accept E01.

### C02 regression and safe-local-testing follow-through — completed on macOS

Five Rust tests pass with no skips: invalid/oversize uploads, unusable excerpts, real preview only after approval, host/token checks and bounded single byte ranges. `cargo fmt --check` and Clippy with warnings denied pass. A server smoke on custom port 8766 returned 200 for a matching Host and 403 for a mismatched Host. C02 is complete on macOS; E01 remains IN PROGRESS pending independent dependency/security review, Linux qualification, PDF truth-fixture validation and full audio/scientific review.

### E01 dependency advisory remediation — completed on macOS; gate remains open

`cargo-audit` found three newly published vulnerabilities in `serde_json` 1.0.149. The project now pins patched 1.0.157 and replaces unmaintained `chrono` with `time` 0.3.55 while preserving readable event timestamps. Six Rust tests, formatting and Clippy pass; the updated audit reports zero known vulnerabilities and one unmaintained `ttf-parser` warning through `ab_glyph`. Host FFmpeg is GPL-enabled with `libx264`, and Poppler's installed tree includes GPL license texts, so a future Kubernetes image requires a separate packaging/license review. A hosted Ubuntu 24.04.5 x86_64 run now passes Rust 1.88 formatting, all six media/unit tests and Clippy; independent review and other E01 acceptance evidence remain pending. See [dependency decision](docs/DEPENDENCY_DECISION.md) and [execution log](docs/EXECUTION_LOG.md).

### E01 Linux qualification workflow — first successful smoke completed

The read-only Ubuntu 24.04 GitHub Actions run `49060972815` passed on image `ubuntu-24.04` version `20261129.29.1`, OS 24.04.5 x86_64, Rust 1.88.0, FFmpeg/ffprobe 6.1.1-3ubuntu5, Poppler 24.02.0 and eSpeak NG 1.51. Formatting passed, all six tests passed with zero ignored (including a real preview render/decode), and Clippy passed with warnings denied. This qualifies one Linux media/runtime environment; no Linux browser test, PDF truth fixture, persisted artifact hash or human visual/audio review was produced. Failed setup attempts and fixes are retained in the execution log.

### E01 font parser replacement trial — rejected for layout regression

A temporary macOS trial replaced `ab_glyph`/`ttf-parser` with Skrifa 0.50.0 and Zeno 0.3.3. It removed `ttf-parser` from the dependency graph and passed six Rust tests, Clippy and the local advisory scan. Frame inspection showed larger text and different line wrapping from the established preview. The trial was discarded to preserve the working render. A second candidate, fontdue 0.9.5, was rejected after `cargo tree` showed it still depends on the same `ttf-parser` 0.25.1. Keep the current pinned renderer and its maintenance warning pending independent review or a replacement that demonstrates equivalent layout and removes the warning. Detailed evidence is in [execution log](docs/EXECUTION_LOG.md).

### E01 locked dependency license inventory — enumerated; independent review pending

`cargo metadata --locked` enumerated 73 resolved package records with no missing license expressions. The inventory records permissive SPDX variants plus Zlib-only `zlib-rs` and a target-specific LGPL alternative for `r-efi`; this metadata check does not substitute for reviewing license texts, notices or compatibility. `cargo audit` on the current lock reports zero vulnerabilities and one unmaintained `ttf-parser` warning. GitHub Actions run `49061969374` passed format, all six tests including preview render/decode, and Clippy on Ubuntu 24.04 / Rust 1.88.0. E01 remains IN PROGRESS pending independent review. See [dependency decision](docs/DEPENDENCY_DECISION.md) and [execution log](docs/EXECUTION_LOG.md).

### E01 local subprocess output bounds — implemented on macOS

Local subprocess stdout and stderr capture now stops at 32 MiB per stream and terminates an over-limit child. Job admission is capped at two active jobs and 100 retained UUID job folders, including folders from earlier server runs. Regressions exercise real subprocess overflow, active admission and retained-folder limits; all eight Rust tests, formatting, Clippy with warnings denied, and the current advisory scan pass. GitHub Actions run `49062768744` passed the same eight tests plus format and Clippy on Ubuntu 24.04 / Rust 1.88.0. These controls reduce local resource exhaustion paths for PDF extraction and media tools; performance measurement and independent security review remain open. See [test plan](docs/TEST_PLAN.md) and [execution log](docs/EXECUTION_LOG.md).

### E01 synthetic preview timing — measured once; resource profile incomplete

On macOS 27.2.1 arm64, the local demo upload reached source review in 0.025 s and the approved render/QA reached preview in 1.814 s (1.839 s upload-to-preview). The retained synthetic job directory used 3,264 KiB; output matched the prior H.264/AAC 1280x720 preview hash. `/usr/bin/time` on the focused integration test reported 2.01 s wall, 4.68 s user and 0.36 s system. Peak memory and hardware model could not be collected because process-list and sysctl probes were denied by the host. This is one smoke measurement, not a performance qualification; performance, resource and repeat-run evidence remain pending. See [execution log](docs/EXECUTION_LOG.md).

### E01 CI advisory scan — workflow step added; hosted run pending

The Ubuntu qualification workflow now installs `cargo-audit` 0.23.0 using Rust 1.88.0 and audits the committed `Cargo.lock` on each qualifying push. The tool is pinned and not an application dependency. The first hosted run on this change must pass and report current advisories before this subpass is complete. The existing `ttf-parser` maintenance warning remains visible and E01 remains IN PROGRESS.

### E02 — Document ingestion and evidence

Owner: ingestion lead. Entry: E01 accepted. Implement PDF first. E02.1 normalize text, page locators, figures and captions; E02.2 preserve tables, numeric units, source IDs and warnings; E02.3 validate malformed/scanned PDFs, missing assets and path traversal; E02.4 emit document bundle and claim ledger from supplied content. Do not invent values for inaccessible tables. OCR, DOCX and LaTeX adapters follow the normalized contract.

Gate: expected fixture claims, numbers, figures and locators match the authored reference; extraction errors are explicit. Evidence: fixture manifest, unit tests, extraction report.

### E03 — Storyboard and planning

Owner: scene lead. Entry: E02 accepted. E03.1 specify versioned JSON schemas and stable IDs; E03.2 implement deterministic template planner and optional local-model planner behind a narrow interface; E03.3 allow only predefined scene kinds and validated data, not arbitrary model-generated code; E03.4 expose human approval/edit of claims and scenes before rendering.

Gate: valid reference storyboard passes; bad source IDs, unsupported scene kind, missing evidence class, inconsistent timing and unapproved factual claim fail. Evidence: schemas, golden fixture and tests.

### E04 — 2D rendering engine

Owner: rendering lead. Entry: E03 accepted. E04.1 implement text and source-figure scenes; E04.2 animate pathway/cell schematic primitives with explicit illustrative labels; E04.3 animate source-backed charts and tables with unchanged values and units; E04.4 produce contact sheets, clip timing and renderer manifest.

Gate: actual clips for figure, quantitative chart and biological pathway; repeat render under identical environment yields equivalent scene frames; no clipping, broken fonts or unmarked invented biology. Evidence: clips, frame hashes, contact sheets and reviewer record.

### E05 — Narration and composition

Owner: audio/media lead. Entry: E03 and E04 accepted. E05.1 support operator-provided audio first and optional local TTS after model-license review; E05.2 measure audio and derive caption/timeline timestamps; E05.3 compose clips with FFmpeg into MP4 and export SRT/VTT; E05.4 check sync, legibility, spoken scientific terminology and audio quality.

Gate: playable output with audio and video, verified cue ordering and duration, full narration and caption coverage, inspected sample. Evidence: ffprobe JSON, QA report, audio/video.

### E06 — CLI and complete 2D application

Owner: integration lead. Entry: E02-E05 accepted. E06.1 implement doctor/ingest/plan/validate/render/package commands; E06.2 add per-job workspaces, cache keys, resumability, cancellation and useful errors; E06.3 run end-to-end on a licensed or project-authored biological manuscript fixture; E06.4 document install, input rights, commands and review steps.

Gate: independently reproduced local job produces reviewed 1080p MP4, captions, editable storyboard, claims, manifest and QA report. Missing required assets must fail clearly; partial output cannot be marked complete. Evidence: runbook, clean environment logs, artifacts and sign-off.

### E07 — Molecular and cellular 3D

Owner: biological rendering lead. Entry: E06 accepted. E07.1 implement subprocess adapter for approved Blender-based tooling; E07.2 import approved structure assets with PDB/mmCIF IDs, chains and revision provenance; E07.3 render camera moves, binding/interaction diagrams and conformational transitions only when source-supported; E07.4 introduce membrane/cellular environments via separately reviewed assets. Distinguish static structures, predictions, illustrative motion and actual trajectories.

Gate: at least one actual inspected molecular clip, with verified structure identity, evidence labels and render parameters. Cell scene expansion must pass the same review. If no 3D backend is available, keep 2D usable and record a blocked 3D gate.

### E08 — Desktop editor

Owner: application lead. Entry: E06 accepted; can proceed independently of E07 against stable adapter contracts. E08.1 choose UI toolkit only after portability spike; E08.2 implement import, source evidence inspection, storyboard and caption edits; E08.3 implement preview, render progress, cancellation and export; E08.4 verify macOS/Linux user flows and accessibility.

Gate: installed application opens authorized fixture, edits scene, previews, cancels job and exports successfully on target hosts. Evidence: build logs, end-to-end tests and observed UI workflow. No toolkit commitment before evaluation.

### E09 — Release qualification

Owner: release lead. Entry: E07/E08 accepted for full release. E09.1 dependency locks, SBOM/license notices, packaging and clean install; E09.2 CI unit/integration/negative/security tests and regression fixtures; E09.3 platform acceptance, media accessibility, scientific content review and benchmark report; E09.4 release notes and explicit publication approval.

Gate: all release-critical acceptance checks pass; no unresolved high-impact security, licensing or scientific fidelity issue; independent reviewer and operator acceptance. E06 may be delivered as an internal 2D milestone, not claimed as full release.

### E10 — Distributed deployment (DEFERRED)

Owner: platform lead. Entry: E09 accepted and a measured workload justifies scale. E10.1 job manifest and content-addressed artifact contract; E10.2 isolated render workers and queue; E10.3 retry/idempotency/cancel and failed-node recovery; E10.4 benchmark against local execution. Evaluate Kubernetes only after actual workload measurements.

Gate: same approved job completes across worker configurations, results are validated and partial jobs safely recover; no private manuscript or credential leakage. Evidence: multi-host execution logs and throughput/resource measurements.

Operator target: deploy the future Rust application as a workload on Kubernetes. The cluster/context is not yet identified. The current service binds only to loopback and is not safe to expose as a cluster service; do not deploy or widen its network binding before the E09/E10 security and deployment gates and explicit cluster selection.

## Critical path and constraints

E01 -> E02 -> E03 -> E04 -> E05 -> E06 (first useful end-to-end deliverable).
E06 -> E07 and E08 (parallel after contracts stabilize) -> E09 -> E10 (conditional).

No external model calls without opt-in and appropriate data rights. No autonomous publication. No patient records in fixtures. Preserve MIT for project-owned code; third-party terms apply separately. The project is local-first, PDF-first and 2D-first; 3D, desktop and multi-node capability are staged rather than prerequisites to initial integration.
