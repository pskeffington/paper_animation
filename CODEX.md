# Codex engineering directive

## Mission

Build and qualify paper_animation as a local-first application for converting completed scientific manuscripts into narrated animated videos. Biological and biomedical manuscripts are the first supported domain. The operator must be able to watch real workers and configured AI agents perform tasks, inspect their outputs and handoffs, edit and approve scientific content, and preview and export the resulting media.

This is a software engineering objective, not a new scientific investigation. Do not fabricate research findings, introduce unreported causal mechanisms, or generate publication-ready claims without evidence and approval.

## Canonical sources

- Repository: pskeffington/paper_animation; inspect current main and open pull requests before changing code.
- Baseline for this directive: 5041b49e0d1bb412fade875042031a3a761c7eb51cf35655aead62e4c588dd09.
- Read [AGENTS.md](AGENTS.md), [APP.md](APP.md), [ROADMAP.md](ROADMAP.md), [engineering map](docs/ENGINEERING_MAP.md), [architecture](docs/ARCHITECTURE.md), [upstream register](docs/UPSTREAM.md), [acceptance matrix](docs/ACCEPTANCE.md), [execution log](docs/EXECUTION_LOG.md), and the specifications below.
- Historical executable baseline at 5041b49: Python `app.py`, `web/index.html`, `tests/test_app.py`, `demo.txt` and `requirements.txt`; C01 reproduced it on macOS. Active target is Rust-only: `Cargo.toml`, `Cargo.lock`, `src/`, Rust tests, `web/index.html` and `demo.txt`. Preserve the demonstrated local workflow and acceptance behavior in Rust; do not retain Python fallback code.
- Prefer Mac Operations at /Volumes/Research.Databases/GitHub/paper_animation when available; verify the actual path and host. Qualify Linux separately. Never assume host, credentials, GPU or tool availability.

## Required specifications

| Record | Authority |
|---|---|
| [REQUIREMENTS.md](docs/REQUIREMENTS.md) | Product scope, functional and nonfunctional requirement IDs |
| [IO_CONTRACT.md](docs/IO_CONTRACT.md) | Versioned artifacts, validation, state machine, API/CLI contract |
| [AGENT_RUNTIME.md](docs/AGENT_RUNTIME.md) | Real agent orchestration, event stream, operator console, provider boundaries |
| [TEST_PLAN.md](docs/TEST_PLAN.md) | Unit/integration/E2E, QA, regression, security and release evidence |

These are implementation requirements, not statements of current functionality. Existing roadmap pass IDs and acceptance IDs remain canonical. New requirement/test IDs extend them. Resolve conflicts in a recorded engineering decision rather than silently changing acceptance gates.

## Execution protocol

1. Inspect current checkout, branch, changes, repository instructions, CI and open PRs. Record exact baseline and working-tree status. Do not discard existing user work.
2. Read the next READY pass and all prerequisites. Select one small deliverable. Create a scoped branch or use the explicitly authorized branch. Keep unrelated changes out.
3. Establish the baseline: inspect local tool versions and run the existing test suite on the actual host. Record any skipped media tests or unavailable tools as UNTESTED, not PASS. Inspect an actual rendered preview and compare known fixture excerpts.
4. Implement the scoped task, preserving the local operator workflow and explicit approval gate. Keep project runtime and tests in Rust. Keep external engines and model weights out of Git unless separately approved.
5. Add positive and negative tests mapped to requirement IDs. Execute targeted tests and the entire applicable regression suite. Validate output files, browser behavior, and media when affected. Do not loosen tests to pass an implementation.
6. Perform a separate security/license review and independent QA when resources exist. If independent reviewers are unavailable, record PENDING. Human biological and audio/video acceptance cannot be self-certified by the producing model.
7. Update requirements only through an explicit decision. Update ROADMAP.md and docs/EXECUTION_LOG.md with exact commands, host, revision, test counts including skips/failures, artifact hashes, defects, decision and next action. Never claim a test, subagent, deployment or review ran without evidence.
8. Stop at the current acceptance gate. Do not publish media, upload manuscripts, alter infrastructure or use paid/remote providers without operator authorization.

## Ordered tasking

E01 remains the current roadmap gate. Use these subpasses to coordinate implementation; they do not renumber the roadmap.

| Task | Parent | Scope and deliverable | Entry / acceptance |
|---|---|---|---|
| C01 | E01 | Reproduce historical prototype; inventory dependencies, exact upstream refs, licenses; establish the Rust-only baseline and report | COMPLETE on macOS; reproduce baseline and obtain actual renderer evidence; full E01 remains open |
| C02 | E01 | Persist regression evidence; fix baseline defects required for safe local testing | COMPLETE on macOS; Rust regressions pass; unresolved E01 gates documented |
| C03 | E02 | Implement normalized ingestion, source assets and claim ledger | E01 accepted; fixture truth and security tests |
| C04 | E03 | Implement schema validator, immutable revisions, editable storyboard and approval hash | E02 accepted; contract and approval tests |
| C05 | E03/E06 | Extract orchestration/job services and append-only event model; retain deterministic workers; persistence and replay | C04 stable; event/state and restart tests; E06 acceptance still requires E04-E05 |
| C06 | E03/E06 | Implement configured agent registry and real model adapter; deterministic and mock modes separately labeled | C05 stable; real authorized local invocation, typed handoffs and failure evidence |
| C07 | E04 | Implement 2D scene adapters for charts, pathways and original figures | E03 accepted; source fidelity, visual and repeatability gates |
| C08 | E05 | Implement measured audio/timing, captions, composition and media validation | E04 accepted; verified 1080p package and human review |
| C09 | E06 | Integrate observable console, CLI, approval/edit/cancel/resume, preview and artifacts | E02-E05 accepted; real end-to-end run, browser and restart tests |
| C10 | E07 | Integrate optional molecular/cellular Blender backend | E06 accepted; structure-based clip and independent biology review |
| C11 | E08 | Qualify desktop packaging and editing on macOS/Linux | E06 accepted; actual installed workflows |
| C12 | E09 | Release qualification, SBOM, security, platform tests, benchmark and sign-off | E07/E08 accepted; release gates passed |
| C13 | E10 | Distributed workers only if measured workload justifies them | E09 accepted and operator authorizes deployment |

C05-C06 may be developed as a bounded E03 interface/integration increment after C04. No autonomous agent, desktop, or distributed milestone is accepted by an isolated spike. Do not bypass the E01 dependency decision to add a new provider or renderer. E06 integrates the accepted E02-E05 components.

## Immediate commands

Run from the verified repository root with the project environment activated:

```sh
git status --short
git rev-parse HEAD
rustc --version
cargo --version
cargo fmt --check
cargo test --locked
ffmpeg -version
ffprobe -version
pdftotext -v
cargo run --locked
```

Check eSpeak or eSpeak NG availability and exact version. Review APP.md for installation. Do not invent success if an executable is missing. Open the local console at http://127.0.0.1:8765, upload demo.txt, inspect source and scenes, approve, verify actual playback/captions/exports, and record browser/platform evidence. The commands above are instructions, not an execution record for this directive.

## Definition of done

Every accepted task has a requirement ID, scoped diff, reproducible command, test evidence, output inspection if applicable, review result, unresolved limitations and next gate. Keep the Rust application launchable throughout. An app that displays fabricated status animations or only produces text slides does not satisfy the full biological animation objective.
