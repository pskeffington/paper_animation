# Execution and decision log

## Progress

| Date (ET) | Change | Evidence | Status |
|---|---|---|---|
| 2026-12-12 | Initialize engineering charter, roadmap, upstream register and architecture | main commit 0fcc39ee6d366cdfb57098cd1a3990af47e10ac796147ce4ef93187206368e06 | Planning documents committed |
| 2026-12-12 | Expand roadmap into milestones, sequenced passes, engineering map, proposed test matrix and risk register | This documentation revision; verify main tree | Planning documents only |

E01 is IN PROGRESS. C01 reproduced the historical prototype and established a Rust-only app/test baseline on macOS; the dependency/security gate remains open. See [APP.md](../APP.md) and [DEPENDENCY_DECISION.md](DEPENDENCY_DECISION.md) for current capabilities and exact evidence.

## Decision and risk register

| ID | Type | Decision / risk | Accountable role | Mitigation / next action | Status |
|---|---|---|---|---|---|
| D01 | Scope | Engineering delivery, not new research | Engineering lead | Keep manuscript generation optional; explain supplied evidence | Recorded |
| D02 | Scope | PDF/CLI/2D first; 3D and desktop next | Engineering lead | Reduce first integration dependencies; keep stable adapter contracts | Proposed baseline |
| D03 | Architecture | Rust orchestration and deterministic scene contract | Engineering lead | Lock dependencies at E01; schema at E03 | Operator-directed implementation target |
| D04 | Language | Rust-only application; no Python fallback or source files | Engineering lead | Preserve the local operator workflow and replace tests in Rust; historical Python measurements remain evidence only | Recorded 2026-12-12 per operator instruction |
| R01 | License | Public code, models and media may have incompatible terms | License reviewer | Pin exact refs and audit before reuse/distribution | Open E01 |
| R02 | Platform | Blender and GPU/CPU availability differ between hosts | Rendering lead | Separate process, optional adapter, smoke tests and 2D fallback | Open E01/E07 |
| R03 | Integrity | PDF extraction or AI planning may alter numerical claims | Ingestion/scene lead | Truth fixture, provenance, schema and human review | Open E02/E03 |
| R04 | Biological fidelity | Animation may imply unsupported molecular motion or causality | Biological rendering lead | Classify evidence, label illustration, review actual output | Open E04/E07 |
| R05 | Confidentiality | Manuscripts may contain private material or adversarial instructions | Security reviewer | Local default, isolated jobs, explicit remote opt-in, input validation | Open E01-E09 |
| R06 | Media quality | Timing/legibility/pronunciation failures | Audio and QA leads | Measured cues, contact sheets, playback and human review | Open E05/E06 |
| R07 | Performance | Runtime and memory not measured | Integration lead | Benchmark E01 and E06; no scale promises before workload evidence | Open |
| R08 | Integration | Too many upstream engines increase operational complexity | Engineering lead | Select smallest tested baseline, defer alternative renderers | Open E01 |

## Next ready action

Next: C02/E01 regression and safe-local-testing follow-through in Rust. Independent dependency/security review, Linux qualification and complete asset/model term review remain required before E01 acceptance. The operator selected a future Rust app workload on Kubernetes; target cluster/context is unresolved, and no deployment or network exposure is authorized by this record.

## Operator console prototype

2026-12-12 ET: app.py, web/index.html, requirements.txt, demo.txt, tests/test_app.py and APP.md implement local observable deterministic workers, a source-review gate, narration, 720p excerpt animatics and exports. Linux/Python 3.13.5: 3/3 unit/integration tests passed; direct HTTP job flow and byte-range serving verified; missing mutation-token rejected; Python and JavaScript syntax checked. Demo media decoded successfully, 23.208008 seconds, SHA-256 e8ef935bdad0da30db09c6c6023c1d385fbadff7da6dd27e242e40a8238be159. Browser automation blocked by environment policy; PDF extraction, macOS, scientific/audio and visual browser acceptance pending. This prototype is not an accepted E01-E06 release or autonomous agent runtime.

## Codex engineering specification pass

2026-12-12 ET: inspected baseline 5041b49e0d1bb412fade875042031a3a761c7eb51cf35655aead62e4c588dd09, app.py, web/index.html, tests/test_app.py, requirements.txt, APP.md, AGENTS.md and existing roadmap/architecture/acceptance records. Added CODEX.md, docs/REQUIREMENTS.md, docs/IO_CONTRACT.md, docs/AGENT_RUNTIME.md and docs/TEST_PLAN.md; linked them into canonical planning records. No executable source or test code changed. Existing implementation supports deterministic stage telemetry, not model agents. Proposed v1 contracts, local model interface and additive migration require implementation. Prior runtime results remain historical; no fresh tests or independent reviewer run were performed for this documentation pass. E01 remains READY. Next task C01/E01.1: reproduce baseline and inspect/pin upstream dependencies.

## C01 reproduction and Rust-only baseline — 2026-12-12 ET

- Checkout: clean `main` at `37f14d3a1cc135d46daedd47a6353f410c1b7f4a4fe62b6a86b8b649a1abdb6e`; repository is `pskeffington/paper_animation`; no open PRs were returned by the connected GitHub search. The mounted checkout path rejected `.git` creation, so an isolated clone was used at `/private/tmp/paper_animation-c01`. Mac Operations path `/Volumes/Research.Databases/GitHub/paper_animation` was absent.
- Host/toolchain: macOS 27.2.1 arm64; Python 3.15.2 for historical baseline reproduction; Rust/Cargo 1.99.1; FFmpeg/ffprobe 9.0.2 (libx264 and AAC present); Poppler 26.09.0; eSpeak NG 1.53.0 built at source commit `5790a03d44774e3dcc7f6c4bff81ed2e663cece4` under `/private/tmp`. The first historical test attempt without eSpeak was 2 passed/1 skipped; after local build all 3 passed with 0 skipped. Python was then removed from the active repository per operator instruction.
- Historical baseline commands: `python3 -m venv .venv`; `.venv/bin/python -m pip install -r requirements.txt`; `.venv/bin/python -m pip check`; `.venv/bin/python -m compileall -q app.py tests`; `PATH="/private/tmp/espeak-ng-install/bin:$PATH" .venv/bin/python -m unittest discover -s tests -v`. All exited 0 in the final complete baseline run.
- Historical preview: synthetic `demo.txt` SHA-256 `d89b4030ecf9b18622cc85ef7fb769f8d78cc50c13dabd8ce799a895c0b2a215`; actual MP4 at `/private/tmp/paper_animation-c01-output/e5d40c9c059a41fdb9388defe655626c/video.mp4`, H.264/AAC 1280x720, 23.149615 seconds, SHA-256 `4de307f3af682684b71c1dc49cd283a3e83219dcdd6040bacc797c6cde0c3352`. All eight stages completed; QA full decode passed; PNG frame visually inspected.
- Rust-only implementation: pinned direct crate set and full lock in `Cargo.toml`/`Cargo.lock`; tests now in Rust; removed `app.py`, `requirements.txt`, `tests/test_app.py` and Python cache ignore rules. `cargo fmt --check`, `PATH="/private/tmp/espeak-ng-install/bin:$PATH" CARGO_HOME=/private/tmp/paper-animation-cargo-home cargo test --locked -- --nocapture` (5 passed/0 failed/0 ignored), and `CARGO_HOME=/private/tmp/paper-animation-cargo-home cargo clippy --locked --all-targets -- -D warnings` all exited 0. Browser console flow produced a real preview and playback advanced to 5.986842 seconds. A final custom-port server smoke returned 200 for matching Host and 403 for mismatched Host. Rust output `/private/tmp/paper_animation-rust-jobs/3decdc6629a14a508469b4e64e61cff0/video.mp4`, H.264/AAC 1280x720, 23.149615 seconds, SHA-256 `ab06811377509ab76a20b519c96af214a2b0815edacfd424b15e935d6740772a`; full decode passed.
- Upstream exact refs and root license text checks are recorded in [DEPENDENCY_DECISION.md](DEPENDENCY_DECISION.md). No candidate code/assets/models were copied. Independent security/license review, Linux, PDF truth fixture, full audio listening and scientific review remain PENDING/UNTESTED. C01 is complete; E01 remains IN PROGRESS.

## C02 Rust regression and safe-local-testing follow-through — 2026-12-12 ET

- Revision after C01: `a66c75eb3784241bd9d178f078e702a0520294dbbbd382bd86e37386e95cff16` (Rust-only implementation). This C02 follow-through adds edge-case coverage and fixes custom-port host validation and token comparison length handling.
- Commands: `cargo fmt --check`; `PATH="/private/tmp/espeak-ng-install/bin:$PATH" CARGO_HOME=/private/tmp/paper-animation-cargo-home cargo test --locked -- --nocapture`; `CARGO_HOME=/private/tmp/paper-animation-cargo-home cargo clippy --locked --all-targets -- -D warnings`. All exit 0. Rust test count: 5 passed, 0 failed, 0 ignored/skipped. Cases include invalid/oversize uploads, unusable excerpts, approval-gated real preview/decode, host/token mismatch including long padded token, and valid/invalid/suffix/multi-range byte requests.
- HTTP smoke: `cargo run --locked -- --port 8766`; matching `Host: 127.0.0.1:8766` returned 200; mismatched `Host: 127.0.0.1:8765` returned 403.
- Result: C02 complete on macOS. No media regression observed. Independent license/security review, Linux, PDF truth-fixture extraction and human audio/scientific review remain pending; E01 remains IN PROGRESS. Next: finish E01 dependency and reviewer gates before E02/C03. Kubernetes target is a future Rust app workload; cluster identity is unknown and current loopback-only service was not deployed or exposed.

## E01 dependency advisory remediation — 2026-12-12 ET

- Revision: C02 commit `61b5c7fa6b5650d2cb78b4b310715c05cc6cca25bcc96c737cb8267d5c762d80`; dependency-remediation changes are the current working diff. Host: macOS 27.2.1 arm64; Rust/Cargo 1.99.1.
- Audit tool: `cargo-audit` 0.23.0 installed under `/private/tmp/cargo-audit-install`; RustSec advisory DB loaded 1,641 advisories. Initial command `PATH="/private/tmp/cargo-audit-install/bin:$PATH" CARGO_HOME=/private/tmp/paper-animation-cargo-home cargo audit` found RUSTSEC-2026-0649, -0650 and -0659 in `serde_json` 1.0.149. It also warned that `chrono` and `ttf-parser` are unmaintained.
- Changes: pin `serde_json` 1.0.157 (patched for all three findings); replace `chrono` 0.4.41 with `time` 0.3.55; keep event timestamps in `HH:MM:SS` using local time with UTC fallback. Add a timestamp-format regression. `Cargo.lock` now resolves 73 packages instead of 82.
- Verification: `cargo fmt --check`; `PATH="/private/tmp/espeak-ng-install/bin:$PATH" CARGO_HOME=/private/tmp/paper-animation-cargo-home cargo test --locked -- --nocapture` (6 passed, 0 failed, 0 ignored); `CARGO_HOME=/private/tmp/paper-animation-cargo-home cargo clippy --locked --all-targets -- -D warnings` (exit 0); repeat `cargo audit` reports zero vulnerabilities and one unmaintained warning, `ttf-parser` 0.25.1 / RUSTSEC-2026-0192, transitively pulled by `ab_glyph`. `cargo metadata --locked` confirms every resolved package declares a license expression. `git diff --check` passed; tracked and workspace searches found no Python source, bytecode or dependency manifests.
- Linux check: `docker info` cannot connect to `/Users/null/.docker/run/docker.sock`; `open -a Docker` returned “Unable to find application named 'Docker'.” Linux render/install therefore remains UNTESTED. `kubectl config current-context` returned `docker-desktop`; this is only the current local context, not confirmed as the intended target, and no cluster operation was attempted.
- Host tool/license check: `ffmpeg -L` reports GPL-3.0-or-later; `ffmpeg -buildconf` includes `--enable-gpl --enable-libx264`. Installed Poppler 26.09.0 carries `COPYING` (GPL v2) and `COPYING3`. Neither tool is bundled by the application today. Any future container image requires a separate full component/notice/source and codec-term review.
- Result: this advisory-remediation subpass is complete on macOS. E01 remains IN PROGRESS pending resolution/review of the remaining parser maintenance warning, independent dependency/security review, Linux qualification, PDF truth-fixture/security review, human audio and scientific review, and complete asset/model term review. Do not advance to E02/C03 or deploy.

## E01 Linux qualification workflow — 2026-12-12 ET (smoke completed)

- Baseline: GitHub repository uses Git SHA-256 object format (`git rev-parse --show-object-format` returned `sha256`). No CI workflow existed. Added `.github/workflows/linux-qualification.yml`: `ubuntu-24.04`, declared MSRV Rust 1.88.0, read-only `contents` permission, no third-party actions. It initializes Git with SHA-256 and fetches the exact triggering commit. Installs FFmpeg, eSpeak NG, Poppler and DejaVu fonts; records tool/encoder versions; runs formatting, all test/media targets and Clippy.
- Hosted setup attempts: run `49060603467` failed fetching the triggering SHA; run `49060709817` exposed SHA-1/SHA-256 mismatch; run `49060868512` fetched and installed correctly but stopped because `rg` was absent. The job was corrected to initialize SHA-256 and use standard `grep`; no Rust tests ran in those attempts.
- Successful run: Actions run `49060972815`, workflow commit `1445a9bc441a7b9fec94ce9a08d1d814002410b521f382e1cb080489e5c21f05`, image `ubuntu-24.04` version `20261129.29.1`, Ubuntu 24.04.5 x86_64 on Azure. Rust 1.88.0 (`6b00bc388`), Cargo 1.88.0 (`873a06493`), FFmpeg/ffprobe 6.1.1-3ubuntu5, Poppler 24.02.0, eSpeak NG 1.51+dfsg-12build1; DejaVu fonts 2.37-8. H.264 `libx264` and AAC encoders were present.
- Results: SHA-256 source fetch passed; apt/toolchain installation passed; `cargo +1.88.0 fmt --check --all` passed; `cargo +1.88.0 test --locked --all-targets -- --nocapture` passed 6, failed 0, ignored 0, including the actual preview render/full-decode test; `cargo +1.88.0 clippy --locked --all-targets -- -D warnings` passed. Run logs are the evidence; test output/video are ephemeral on the hosted runner, and no Linux artifact hash or visual/human review was captured.
- Result: Linux Rust/media install/render smoke is qualified for this Ubuntu runner only. This does not cover other Linux distributions, browser workflow, PDF truth fixtures, audio/scientific acceptance or complete E01 dependency/security acceptance. E01 remains IN PROGRESS; do not advance to E02/C03 or deploy.
