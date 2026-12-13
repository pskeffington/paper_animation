# Quality assurance and engineering test plan

Target plan mapped to ROADMAP.md, REQUIREMENTS.md and ACCEPTANCE.md. All added tests and acceptance checks are PENDING until executed. Previous three-test Linux result is historical, not a current run. Independent human acceptance remains distinct from automated checks.

## 1. Baseline and test layers

| Layer | Required coverage | Evidence |
|---|---|---|
| Baseline | Existing invalid-upload, unusable-excerpt, actual approval/render preview tests; preserve behavior and recorded demo fixture | command, exit code, pass/fail/skip count, artifact hashes |
| Unit | Extraction, locators, quantities, schema, state transitions, hashing, cue formatting, typed renderer params, safe path resolution, cache and retry logic | deterministic tests and negative cases |
| Contract | JSON Schema validation, cross-artifact references, version compatibility, API request/response/error semantics, event sequencing and revision conflicts | golden fixtures and invalid cases |
| Integration | Poppler, 2D renderer, actual authorized model adapter, eSpeak/imported audio, FFmpeg/ffprobe, optional Blender, persistence | actual invoked commands, versions, logs and decoded files |
| E2E | browser/CLI import -> inspect -> revise -> approve -> render -> play/captions -> export; agent observability; cancel/restart | real browser screenshots/trace, video, QA report, platform |
| Scientific/media QA | source values/units/citations, scene semantics and uncertainty, labels, complete narration, legibility, audio quality, captions | source checklist, contact sheets, reviewer sign-off |
| Security/license | malformed inputs, traversal, prompt injection, access isolation, egress, secret handling, supply chain and assets/model licenses | scans, negative tests, review record |
| Performance/reliability | wall time, peak resources, bounded concurrency, cancellation, disk full/dependency loss/restart, repeat render | fixture/hardware/config, metrics and failure traces |

## 2. Fixtures

Create small project-authored or explicitly redistributable fixtures under tests/fixtures with a truth manifest and source/asset rights. Existing demo.txt is retained. Add a multi-page text PDF with known page/section locators, a table of known values and uncertainty, an original chart, a figure caption, a clearly labeled illustrative pathway, and a limitations passage. Include a minimal approved structure fixture for E07. Avoid real patient records or private manuscripts. Invalid cases include corrupt/encrypted/scanned PDF, unsupported extension, oversized/empty file, malformed UTF-8, invalid table values, hostile embedded instructions, bad paths, stale revisions, malformed scene, unsupported model response and missing dependencies. Document synthetic fixtures as synthetic; do not present them as clinical findings.

## 3. Traceable test cases

Existing acceptance IDs remain valid. New checks extend coverage without changing prior gates. Implement in Rust unit or integration test modules (`#[cfg(test)]` and `tests/`) with stable names and map each run to the IDs below.

| Test ID | Requirement / gate | Expected observable result |
|---|---|---|
| REG-01 | baseline / E01 | Rust regressions for invalid uploads, unusable excerpts and actual approval/render preview pass on the actual host; no skipped required media run for accepted baseline; demo renders only after approval. The historical Python three-test run remains recorded separately. |
| DEP-01 | NFR-06/12 / E01 | Exact upstream and dependency refs, license/asset/model terms, actual local smoke-test and selected baseline recorded. |
| ING-01 | FR-01/02 / E02 | Fixture PDF pages, sections, figures/captions and locators match truth; immutable input hash matches. The current two-page synthetic fixture verifies PDF page text, page locators and source hash on the E01 baseline; fuller section/table/figure truth remains E02 work. |
| ING-02 | FR-02/03 / E02 | All known values, signs, units, denominators and uncertainty preserved; unreadable values blocked or flagged. |
| SEC-01 | NFR-02/03 / E02 | Wrong type, corrupt/empty/oversize input, traversal, escaping symlink and embedded instructions do not execute or access outside job. |
| SEC-03 | NFR-04 / E01 | A local subprocess that exceeds the per-stream output budget is terminated and fails explicitly without unbounded capture. PDF text extraction additionally has an 8 MiB output and 500-page ceiling. |
| PDF-SEC-01 | NFR-04 / E01 | A malformed PDF body with a valid header fails ingestion before review and creates no extracted document or video artifact. |
| PDF-SEC-02 | NFR-04 / E01 | An encrypted PDF without an explicitly supplied password fails ingestion before review and creates no extracted document or video artifact. |
| PDF-SEC-03 | FR-02 / E01 | An image-only PDF with no extractable text fails with an explicit OCR-not-implemented message before review and creates no extracted document or video artifact. |
| PDF-SEC-04 | NFR-04 / E01 | Excess page separators are rejected after collecting at most 501 page strings; a real 500-page PDF extracted by Poppler with its trailing form feed remains accepted, while page 501 is rejected. |
| HTTP-SEC-02 | NFR-02/03/04 / E01 | Header bytes/count and body length are bounded; duplicate framing headers and transfer encoding are rejected; stalled header/body reads expire against a total deadline; worker concurrency and accepted-connection queue are fixed bounds. |
| RES-01 | NFR-04 / E01 | Active jobs, retained job folders and subprocess output are capped; requests beyond the configured limits fail with an actionable error. |
| SCH-01 | FR-04 / E03 | Valid schema and references accepted; missing/bad IDs, enums, parameters, durations or unknown version rejected. |
| EVD-01 | FR-03/04, NFR-09 / E03 | Every factual scene resolves to reviewed evidence; invented quantity/citation/causality rejected or routed to review. |
| APR-01 | FR-05, NFR-08 / E03 | Edit creates revision; old approval rejected; approval replay does not start duplicate render; no media before valid approval. |
| AGT-01 | FR-09/10 / E03/E06 | Actual authorized local model call has provider/model, mode, task and validated artifact; deterministic fallback and mock labeled separately. |
| AGT-02 | FR-04/10 / E03/E06 | Invalid provider output, unavailable model and unmet dependencies block handoff/render; error actionable. |
| AGT-03 | FR-09, NFR-07 / E06 | Real task/event graph updates; reconnect from cursor yields ordered unique events; stale status visible; no fabricated activity. |
| AGT-04 | FR-11, NFR-05 / E06 | Cancel stops controlled subprocesses; retry bounded; interruption/restart rejects stale attempt and preserves valid outputs. |
| AGT-05 | FR-10, NFR-01/03 / E06 | Unauthorized remote request/tool, sensitive log content and self-approval blocked; human gate recorded. |
| VIS-01 | FR-06 / E04 | Actual source figure, chart and biological pathway clips decode; frame inspection confirms labels, source quantities and meaningful motion. |
| REP-01 | NFR-06 / E04 | Repeated deterministic fixture on pinned same-host config matches decoded frame hashes or documented justified tolerance. |
| AV-01 | FR-07/08 / E05 | Full decode succeeds; ffprobe reports H.264, 1920x1080, declared fps, AAC audio for narrated release; 720p preview explicitly labeled. |
| AV-02 | FR-07 / E05 | Audio/video duration difference <=100 ms initial target; cues ordered, within final media, nonoverlapping per track and cover approved narration. |
| ACC-01 | FR-07, NFR-10 / E05 | Human listens to entire fixture, checks pronunciation, clipping, caption sync/legibility and source labels. |
| API-01 | FR-11/12 / E06 | Upload, list, artifact access, revision conflict, approval and error responses match contracts; byte-range and not-ready access checked. |
| JOB-01 | FR-11, NFR-05/08 / E06 | Interrupted/missing-asset/invalid-schema job never marks package complete; restart and verified cache reuse work. |
| E2E-01 | FR-08/12 / E06 | Authorized PDF -> reviewed 1080p MP4, SRT/VTT, editable storyboard, evidence, manifest and QA via documented CLI and browser. |
| UI-02 | FR-09/12, NFR-10 / E06 | Real browser import, task inspection, source/scene edits, approve/reject, render preview, subtitle playback, seek, export, cancel and refresh tested; keyboard and reduced motion reviewed. |
| SEC-02 | NFR-01/03/04 / E06 | Invalid token/host, unsafe origin, cross-job artifact lookup, unauthorized read/write, resource limits, timeout and log redaction tested. |
| PERF-01 | NFR-04/13 / E01/E06 | Record per-stage duration, total preview time, memory/disk, resource caps and failure behavior on fixed hardware; no unsupported performance promise. |
| BIO-01 | FR-13 / E07 | Real approved molecular asset clip; verify structure/chain/ligand ID, source/rights, renderer version and visual fidelity. |
| BIO-02 | FR-13, NFR-09 / E07 | Human reviews source-supported transitions; no static/predicted structure implied to be observed trajectory. |
| UI-01 | FR-14 / E08 | Installed macOS and Linux app imports, edits, previews, cancels and exports real job with accessibility checks. |
| REL-01 | FR-15, NFR-12 / E09 | Clean cross-platform install, pinned build, CI, SBOM/notices, independent security review and no unresolved release-critical defects. |
| REL-02 | FR-15, NFR-09 / E09 | Human scientific and complete audio/video review, operator release authorization. |
| DIST-01 | FR-16 / E10 | Actual isolated multi-worker execution, artifact integrity, retry/cancel, failed-node recovery and local baseline comparison. |

## 4. Mandatory negative scenarios

For each state-changing API/CLI operation test wrong job ID, invalid/stale revision, duplicate action, unauthorized request and invalid state. For provider tests simulate malformed structured response, timeout, unavailable endpoint, unsupported tool call, malicious source instruction, quota/resource exhaustion and failure after partial output. For media tests cover missing FFmpeg/TTS/Blender, nonzero exit, truncated clip, incorrect duration/codec, corrupt caption timing and disk failure. For concurrency test duplicate approval, two jobs, cancellation during subprocess, restart with interrupted task, late stale worker completion and safe retry. Do not exercise adversarial fixtures against public systems or unapproved remote providers.

## 5. CI and release gates

Implement CI in .github/workflows/ after E01 dependency baseline. Test Rust toolchains and Linux/macOS supported in dependency decision; actual install jobs must run required media dependencies. Separate fast unit/contract tests, media integration, browser tests and optional Blender/real local model qualification. Credential-dependent or unavailable hardware tests can be explicitly UNTESTED in CI, but the corresponding acceptance gate cannot be accepted without actual authorized execution. No real manuscript contents in public CI or logs. Pin action revisions and package locks, restrict workflow permissions, scan dependency vulnerabilities/secrets and preserve evidence. Use timeouts and bounded artifact retention. A successful CI run alone does not establish scientific or human playback acceptance.

Existing reproducible entry point:
```sh
cargo fmt --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
```
Extend test commands only after implementing and documenting them. Use actual browser tooling where available; a blocked browser is UNTESTED, not PASS. Media probe/decode must be run against actual generated artifacts. Verify all new links/contracts in documentation revisions. Do not add a CI badge for unrun workflows.

## 6. Evidence report and defects

For every pass write a dated record: baseline/result commit, requirement/test IDs, exact command, host and software versions, fixture hashes, execution exit status, pass/fail/skip counts, output paths and hashes, renderer/model config, relevant log, inspected frames/playback, defects and reviewer decision. Keep raw sensitive inputs outside Git. Use PASS only for observed evidence, FAIL for observed failure, PENDING for not run, UNTESTED for unavailable environment. Separate automated and independent human review. A skipped test never counts as a pass.

Severity: release-blocking security/data leak, scientific fabrication, stale approval bypass, corrupted output or unavailable mandatory flow prevents promotion. High-impact unresolved licensing and scientific/media fidelity issues block release. Record lesser defects, owner and acceptance rationale; don't silently weaken requirements. Fix root cause, add regression test, rerun affected and full applicable suite, preserve prior accepted artifacts.

## 7. Release acceptance checklist

MVP E01-E06: accepted dependency baseline; versioned source/storyboard/approval contracts; deterministic and real authorized agent modes clearly labeled; validated 2D biological/chart/figure scenes; actual 1080p output; captions and source audit; restart/cancel; browser/CLI acceptance and independent media/domain review. Full E09 adds accepted E07/E08, cross-platform package, license/security evidence and operator authorization. If independent reviewers are not available, document PENDING and do not mark release accepted.
