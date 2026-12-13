# Engineering requirements

Status: normative targets for implementation; not yet accepted. Baseline: 5041b49e0d1bb412fade875042031a3a761c7eb51cf35655aead62e4c588dd09. See ROADMAP.md and TEST_PLAN.md for gates. MUST denotes a release requirement for the indicated pass, not an assertion that it exists.

## 1. Product and baseline

The system transforms an authorized completed manuscript and optional data/structure assets into a scientifically faithful, narrated, reviewable animated film. It is a real application with a visible worker/agent operations console, not merely an animation generator or a mock dashboard.

Historical Python baseline (C01, commit `5041b49`) used a loopback HTTP server, PDF/TXT/Markdown uploads up to 10 MiB, `pdftotext` or UTF-8 extraction, source excerpt selection, explicit approval, eSpeak narration, 720p H.264/AAC text animatic, SRT/VTT and full decode. Its behavior was reproduced on macOS and documented in `docs/EXECUTION_LOG.md`. The active implementation is Rust-only (`src/main.rs`, pinned `Cargo.toml`/`Cargo.lock`) and preserves this local workflow using Rust text rasterization and external FFmpeg/eSpeak/Poppler tools. The browser UI polls session jobs each second. Job files persist but session jobs are not reloaded. Rust tests currently cover invalid uploads, unusable excerpts and real preview-after-approval; the E01 acceptance matrix remains broader than this prototype.

Known gaps: no genuine LLM invocation or inter-agent handoff, immutable approval revision, persistent index/recovery, cancellation, bounded scheduling, full figure/table extraction, chart/pathway animation, 3D rendering, browser acceptance, or full security/release qualification. Prototype is local only. Preserve its verified workflow while replacing internals incrementally.

## 2. Functional requirements

| ID | Requirement | Gate |
|---|---|---|
| FR-01 | Import authorized PDF and local supplementary assets. Preserve TXT/Markdown support; unsupported formats fail explicitly. Add DOCX/LaTeX/R Markdown adapters after normalized PDF contract. | E02 |
| FR-02 | Extract ordered pages/sections, figure/panel/caption and table references, original values, units, uncertainty and citations. Preserve input bytes and SHA-256. Flag OCR, unreadable tables and missing data without inventing content. | E02 |
| FR-03 | Construct source-linked claim/evidence ledger. Separate reported results, established reported mechanisms, predictions, illustrations and hypotheses. Retain population, comparison, denominator, effect and uncertainty when applicable. | E02-E03 |
| FR-04 | Build versioned typed storyboard from approved evidence. Support deterministic/manual planning and optional genuine model-backed planning. Reject arbitrary generated executable code, missing links and unsupported scene types. | E03 |
| FR-05 | Operator can inspect source passages/figures, edit scene order, labels, narration and approved claims; approval is bound to an immutable content hash. Changed evidence/storyboard invalidates affected approval and downstream cache. No render on stale approval. | E03/E06 |
| FR-06 | Render animated source figure highlights, pathway/cell schematic, and statistical chart scenes from source data. Use meaningful motion to explain relationships, not only slide transitions. Preserve values, axes, labels and uncertainty. | E04 |
| FR-07 | Generate or import narration, use measured audio durations, provide aligned editable captions and subtitle export. Support local synthesis without cloud credentials. Provide accessible playback controls. | E05 |
| FR-08 | Compose 1080p H.264 MP4 with audio and SRT/VTT. Retain 720p preview mode. Export editable project, input/asset/evidence hashes, timeline, renderer versions, QA and logs. | E05-E06 |
| FR-09 | Display actual agent and deterministic worker identity, task/dependencies, attempts, status, elapsed time, progress derived from work units, events, handoff artifact links, errors and review gates. No simulated activity in a real run. | E03/E06 |
| FR-10 | Register role/model/provider capabilities, enforce explicit provider selection and permissions, dispatch typed tasks, validate and inspect outputs. Real-model execution is distinguished from mocks and deterministic stages. | E03/E06 |
| FR-11 | Run bounded local jobs, persist state and event history, allow cancel/resume/retry, recover safely after restart, protect prior accepted output; downstream stages must not run without valid dependencies. | E06 |
| FR-12 | Provide CLI and browser console backed by the same orchestrator and job contract. Expose job selection, source review, storyboard editing, worker activity, preview and artifact export. Do not create two production pipelines. | E06 |
| FR-13 | Render approved molecular structures, chains, ligands, conformational states and cellular environments via separate adapter. Distinguish illustrative motion from actual measured/computed trajectories. 2D fallback remains functional. | E07 |
| FR-14 | Package desktop application for macOS and Linux; preserve keyboard navigation, reduced motion, caption controls and job persistence. | E08 |
| FR-15 | Independent release checks, install/runbook, pinned dependencies, license notices, SBOM, platform verification and operator authorization. No auto-publishing. | E09 |
| FR-16 | Optional distributed render workers using immutable job/asset manifests, access controls and idempotent retry; only after measured need. | E10 |

## 3. Nonfunctional requirements

| ID | Requirement | Gate |
|---|---|---|
| NFR-01 | Local by default. No external manuscript/asset/model request without explicit per-job authorization, destination and rights check. No required cloud account for deterministic mode. | E01-E09 |
| NFR-02 | Validate all incoming data, schema, MIME/signature, size, page/asset and processing budgets. Treat manuscript text, model outputs and assets as untrusted data, never instructions. Use fixed allowlisted subprocess commands with no shell interpolation. | E02-E06 |
| NFR-03 | Isolate private job roots, reject traversal/symlinks escaping root, restrict process permissions and egress, redact secrets and sensitive payloads from events/logs. Loopback binding remains default; nonlocal deployment requires explicit authentication/authorization design and approval. | E02-E09 |
| NFR-04 | Bound concurrent jobs, task retries, extraction size, runtime, subprocess output, disk use, model context/tokens and rendering resources. Defaults are measured at E01/E06, configurable and fail with explicit errors. Preserve 10 MiB upload default until intentionally revised. | E01/E06 |
| NFR-05 | Persist authoritative event and job state atomically with stable IDs and monotonic sequence. Terminal state cannot be overwritten by a stale attempt. Recover interrupted work without duplicating successful side effects. | E06 |
| NFR-06 | Reproducibility: exact dependency versions, renderer/model identifiers, seed/settings where meaningful, source and artifact hashes. Same-host deterministic frames must match or meet documented justified tolerance. Never claim cross-platform byte identity without evidence. | E01-E09 |
| NFR-07 | Operator visibility: live state changes and reconnect/replay, accurate completion counts, accessible textual statuses, clear offline/error/stale indicator. Do not expose internal private model reasoning; show task actions and evidence. | E06 |
| NFR-08 | Preserve original manuscript and approved versions; edits create revisions. Atomic package completion after checks; preview, automated QA and human acceptance are distinct. | E03/E06 |
| NFR-09 | Scientific fidelity: no invented data, citations, mechanism, efficacy, causal inference or unreported significance. Explicit labels for illustrative and predicted content. Domain review is mandatory before scientific release. | E02-E09 |
| NFR-10 | Accessibility: keyboard-operable workflow, visible focus, accessible control names, legible captions and labels, reduced-motion support, no state conveyed by color alone, transcript/subtitles. | E06/E08 |
| NFR-11 | Maintainability: typed versioned schemas, small adapters, explicit error codes, testable dependency boundaries, no unnecessary provider/framework coupling. | E03-E09 |
| NFR-12 | License and privacy: record code, model, dataset, structure, font and media rights separately; preserve MIT project license; no private inputs, secrets or unapproved generated assets in Git/CI artifacts. | E01-E09 |
| NFR-13 | Measure time-to-first-preview, per-stage wall time, memory/disk and failures on representative fixed fixtures and hardware; report median/range and configuration. Do not promise throughput before baseline. | E01/E06/E10 |

## 4. Release scope

MVP (E01-E06): observable local 2D production pipeline with real authorized model-backed planning option and deterministic fallback, source/evidence approval, playable reviewed 1080p video, captions, editable storyboard, artifact manifest and actual browser/CLI acceptance. A text animatic alone is an intermediate regression baseline, not MVP acceptance.

Full initial release (E07-E09): approved biological 3D scene, desktop workflow and qualified macOS/Linux installation. No clinical diagnosis, wet-lab research, synthetic study findings, autonomous publication, paid provider use by default, or distributed orchestration before need is demonstrated.

## 5. Acceptance authority

Engineering lead decides implementation tradeoffs, QA independently verifies outputs, security/license reviewer qualifies third-party reuse, human domain reviewer approves scientific representation, and operator authorizes release. A producing agent cannot approve its own factual output or release. Use TEST_PLAN.md and ACCEPTANCE.md for evidence.
