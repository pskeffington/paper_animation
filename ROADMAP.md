# Engineering roadmap

## Outcome

A reproducible, local-first paper-to-animation application that produces a scientifically faithful, accessible video package from a completed biological manuscript. No novel scientific investigation is required.

## Delivery gates

| ID | Pass | Dependency | Deliverable and acceptance | Status |
|---|---|---|---|---|
| E01 | Upstream evaluation | None | docs/DEPENDENCY_DECISION.md; pin candidate revisions, record licenses and transitive obligations, run documented smoke tests on target host(s), choose a minimal baseline. | READY |
| E02 | Manuscript ingestion | E01 | Extract a licensed PDF fixture into normalized text, figures, tables and page/section locators; verify fixture contents and source hashes. | NOT STARTED |
| E03 | Scene contract | E02 | Versioned storyboard JSON Schema, deterministic example and validator; reject missing references, unknown scene kinds and invalid timing. | NOT STARTED |
| E04 | 2D rendering | E03 | Render an annotated pathway, source-derived chart and text/figure scene; verify layout, source numbers and repeatable frame output. | NOT STARTED |
| E05 | Narration and composition | E03, E04 | Generate or accept narration, derive timeline and subtitles from measured audio; compose H.264 MP4 with FFmpeg; validate duration and alignment. | NOT STARTED |
| E06 | End-to-end CLI | E02-E05 | Produce a complete local video package from a licensed biomedical fixture, with source manifest, logs and editable storyboard; review actual output. | NOT STARTED |
| E07 | Molecular and cell rendering | E06 | Optional Blender adapter; use approved PDB/mmCIF assets; validate geometry, labels, motion provenance and documented fallback. | NOT STARTED |
| E08 | Desktop editor | E06 | Import, inspect source evidence, edit storyboard, preview, cancel and export; test on macOS and Linux. | NOT STARTED |
| E09 | Release qualification | E07, E08 | Document installation, lock dependencies, audit licenses and security, run cross-platform tests, inspect rendered audio/video and record release acceptance. | NOT STARTED |
| E10 | Distributed rendering | E09 | Optional queue and isolated render workers; test retry, idempotency, cancellation, artifact integrity and multi-host failure recovery. | DEFERRED |

## Active pass E01

Accountable role: engineering lead. Review roles: dependency/security reviewer, rendering engineer and QA reviewer. These are role assignments, not evidence of executed delegation.

1. Select two lightweight storyboard/2D candidates and one molecular candidate from docs/UPSTREAM.md.
2. Record exact upstream commits, install requirements and source/model/asset licenses. Inspect upstream code before executing it.
3. Use isolated environments with pinned dependencies and a non-sensitive, redistributable sample. Test local/offline behavior, renderer availability, FFmpeg encoders and failure paths on macOS and Linux as available.
4. Record commands, OS/CPU/GPU, dependency versions, runtime, exit codes, output hashes and visual review results in docs/DEPENDENCY_DECISION.md. Mark untested targets explicitly.
5. Select the baseline and fallback based on execution evidence, license compatibility, output fidelity and operational cost. Do not adopt a dependency solely because it has a popular repository or polished demo.

Acceptance: at least one working 2D path and one documented decision on the optional 3D adapter. Failed gates remain open; keep planning records and do not claim production readiness. No upstream code or model weights are vendored before review.

## Release scope decisions

- CLI and deterministic 2D first; 3D is an optional adapter, not a mandatory blocker for first end-to-end execution.
- No autonomous publication, no patient records in fixtures, no automatic submission or uploading to external model providers.
- Start with PDF. DOCX, LaTeX, R Markdown and Quarto input adapters follow after the normalized contract is stable.
- A human reviewer must check biological semantics, numerical fidelity and the final audio/video before release.
- Desktop and Kubernetes integration follow a validated local pipeline. No schedule, hardware benchmark or cost estimate has been established.
