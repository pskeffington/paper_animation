# Engineering map

All paths, interfaces and role assignments are proposed until implemented and tested. See [roadmap](../ROADMAP.md) for sequencing and [architecture](ARCHITECTURE.md) for common security and provenance rules.

## Data and control plane

```mermaid
flowchart TD
    U[Operator: manuscript and permitted assets] --> C[CLI / desktop adapter]
    C --> J[Job orchestrator and isolated workspace]
    J --> I[Ingest: extraction and normalization]
    I --> E[Evidence ledger and entity references]
    E --> P[Storyboard planner and editor]
    P --> V[Schema and source validator]
    V --> R[Operator approval]
    R --> D[Scene dispatcher]
    D --> S[2D scene adapter]
    D --> B[Optional 3D Blender adapter]
    R --> A[Audio adapter and cue generator]
    S --> T[Timeline and FFmpeg composer]
    B --> T
    A --> T
    T --> Q[Automated media and provenance QA]
    Q --> H[Human scientific and media review]
    H --> O[Video, captions, editable project and evidence]
    Q -->|Failure| P
    H -->|Revision required| P
```

## Workstreams and repository paths

| Workstream / role | Proposed code location | Inputs -> outputs | Pass | Independent gate |
|---|---|---|---|---|
| Dependency & security | docs/DEPENDENCY_DECISION.md, dependency locks | candidate refs -> approved baseline | E01 | License and isolated smoke-test review |
| Ingestion engineering | src/paper_animation/ingest/ | PDF/assets -> document bundle | E02 | Fixture reference comparison |
| Evidence engineering | src/paper_animation/evidence/ | bundle -> claims/assets ledger | E02 | Source locator and quantity checks |
| Scene planning | src/paper_animation/planner/, schemas/ | approved claims -> storyboard | E03 | Contract and hostile input tests |
| 2D graphics | src/paper_animation/render2d/ | scene/data -> scene clip | E04 | Golden frame and quantitative review |
| Audio & timing | src/paper_animation/audio/ | narration -> measured audio/cues | E05 | Timing and pronunciation review |
| Media composition | src/paper_animation/compose/ | clips/cues -> video/subtitles | E05 | Decode and playback inspection |
| Integration | src/paper_animation/cli/, jobs/ | job spec -> complete package | E06 | Clean environment E2E |
| Biological 3D | src/paper_animation/render3d/ | scene + structures -> clip | E07 | Structure identity and motion evidence |
| Application/UI | desktop/ | job and scene state -> operator controls | E08 | macOS/Linux workflow and accessibility |
| Quality and release | tests/, docs/ACCEPTANCE.md, .github/workflows/ | artifacts -> QA / acceptance record | E01-E09 | Independent review; no self-approval |
| Distributed workers | deploy/ (deferred) | queued immutable jobs -> artifacts | E10 | Recovery and isolation tests |

The engineering lead owns cross-module contracts and integrates approved work. The QA reviewer verifies implementation independently. The human domain reviewer approves biological depictions and factual narration. The operator is release authority. Roles are not assigned to named people without authorization.

## Scene compiler: biological primitives

| Kind | Rendering action | Required evidence | Pass |
|---|---|---|---|
| title_text | Introduce title, question and takeaway | manuscript locator | E04 |
| source_figure | Pan, highlight, reveal an authorized original figure | asset hash and figure/panel locator | E04 |
| data_chart | Animate line, bar, scatter, distribution or survival plot | source data/values, units, denominator and uncertainty where supplied | E04 |
| pathway_2d | Animate nodes and directed interactions | source-backed relation or explicit illustrative classification | E04 |
| cell_schematic_2d | Annotate tissue/cell/compartment arrangement | source or clearly labeled illustrative representation | E04 |
| molecular_3d | Render structure, chains, ligands and labels | approved PDB/mmCIF/other structure ID and asset rights | E07 |
| conformational_3d | Show state transitions or trajectory | matched source states, explicit motion class or trajectory | E07 |
| cellular_3d | Compose membrane, organelle or molecular environment | approved models, spatial assumptions and illustrative labels | E07 |
| limitations | Present uncertainty, conditions and competing interpretation | source locator | E04 |

No invented numerical interpolation from an inaccessible figure. A static structure does not establish dynamics, causality or binding kinetics. Animated transitions must not misrepresent study evidence.

## Job and interface contracts

Contract versions start at v1 after E03 approval. Each stage consumes and emits inspectable files; only validated data crosses subprocess boundaries.

| Artifact | Producer | Essential fields |
|---|---|---|
| document.json | ingest | schema_version, document_id, input_sha256, sections, page locators, extraction warnings |
| assets.json | ingest | asset_id, hash, path relative to job, source locator, rights, media type |
| claims.json | evidence | claim_id, text, source locator, quantities/units, evidence class, approval |
| storyboard.json | planner/editor | scene_id, kind, claim_ids, asset_ids, narration, duration, typed render parameters |
| timeline.json | audio/compose | scene_id, start/end, audio duration, cue IDs, frame rate |
| manifest.json | orchestrator | job ID, input and artifact hashes, dependency/renderer versions, configuration, status |
| qa.json | validate | check ID, result, evidence, severity, unresolved findings and review status |

Scene kinds map to allowlisted renderer adapters. Invalid data never invokes a renderer. External APIs, if configured by operator, are adapter boundaries, not required dependencies of the deterministic path.

## Runtime and storage

Use an isolated per-job workspace outside the source repository, with read-only original inputs, derived assets, per-scene clips, cache, logs and final package. Store only authorized small fixtures and source code in Git. Use content-addressed cache keys including input hash, scene parameters and renderer version. Changes invalidate affected scenes, not unrelated accepted outputs. Prevent collisions and path traversal; atomic completion marker written only after package checks. Keep previews distinct from final deliverables.

## Implementation strategy

- Use Rust for application orchestration and renderer adapters; lock exact dependencies after E01.
- Choose deterministic Matplotlib or another tested minimal 2D adapter, with FFmpeg composition; consider Remotion only if measured requirements justify it.
- Prefer project-owned schemas and small interoperability adapters over copying entire upstream applications.
- Optional local TTS/model planning behind stable interfaces. Always retain editable deterministic/manual inputs.
- Run local CPU-compatible MVP where possible; 3D uses separate Blender worker process with CPU/GPU availability checks. No assumed GPU throughput.
- Desktop reuses CLI/job contracts; does not fork the rendering logic. Distributed mode reuses immutable job and output contracts.

## Deployment topology

```mermaid
flowchart LR
    UI[Mac or Linux operator] --> CLI[Local orchestrator]
    CLI --> FS[Local job workspace]
    CLI --> CPU[2D / audio / FFmpeg]
    CLI --> GPU[Optional Blender process]
    CPU --> FS
    GPU --> FS
    FS --> OUT[Reviewed output package]
```

Future distributed topology: operator -> authenticated queue -> isolated render workers -> authorized artifact store -> QA/composition. Deferred until E10; local mode remains supported.

## Observable orchestration contract

Implement the task registry, actual execution event stream, revision-bound approval, persistent job state, operator controls and typed agent handoffs described in [AGENT_RUNTIME.md](AGENT_RUNTIME.md) and [IO_CONTRACT.md](IO_CONTRACT.md). The existing console is the regression baseline; these specifications govern proposed interfaces and do not imply that the agents or v1 endpoints already exist.
