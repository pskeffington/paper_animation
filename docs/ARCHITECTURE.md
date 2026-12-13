# Architecture and interfaces

Proposed contracts; implementation and compatibility are not yet validated.

## Local pipeline

1. Ingest an authorized manuscript and optional original figure data and structure files.
2. Normalize input into a document bundle: document hash, text sections, page locators, assets, citations and extraction warnings.
3. Produce a claim ledger with source locators, original quantities/units, evidence type, and review status.
4. Compile an editable storyboard from approved claims. The planner cannot run arbitrary code or shell commands supplied by a document.
5. Dispatch each scene to an explicit allowlisted renderer adapter. The first adapter targets deterministic 2D diagrams and plots. Molecular/cellular rendering is optional.
6. Generate or import narration, measure actual audio duration, align captions, compose video.
7. Validate the package, generate a contact sheet and provenance manifest, obtain human review.

## Module boundaries

| Module | Contract |
|---|---|
| ingest | Input document/assets -> normalized bundle |
| evidence | Bundle -> source-linked claim records |
| planner | Approved claims -> versioned storyboard |
| render2d | Validated scene -> frame sequence or video clip |
| render3d | Validated scene + approved structures -> clip, geometry provenance |
| audio | Approved narration -> audio and timing cues |
| compose | Clips + timings -> MP4 and subtitle files |
| validate | Bundle + storyboard + outputs -> machine-readable QA report |
| cli | Explicit commands, per-job workspace, exit codes and logs |

Proposed storyboard keys: schema_version, document_id, scenes[].id, kind, claim_ids, asset_ids, narration, evidence_class, duration, render_parameters. Use stable IDs, explicit units and schema validation. Timing authority is measured narration audio where present. Evidence classes include measured, reported mechanism, predicted structure, illustrative, and hypothesis; the reviewer checks each class.

## Output contract

- video.mp4 (initial target 1920 x 1080, H.264)
- captions.srt and captions.vtt
- storyboard.json, claims.json and manifest.json
- asset references with hashes, license/source locators, renderer versions and job parameters
- qa.json, render log and preview/contact sheet

The initial target is a single local job. Pin tools, record environment and seeds where applicable, and avoid promising byte-identical video across hardware. Repeated scene outputs should be checked under the same environment; record expected platform variation.

## Security and data governance

Treat documents and upstream assets as untrusted input. Validate paths and file sizes, restrict network and subprocess execution, isolate rendering jobs, prevent path traversal and arbitrary generated scripts, and do not expose credentials. Keep source manuscripts private unless they are redistributable and authorized for inclusion. Optional remote model calls require explicit operator configuration and permission for the supplied content.

Never substitute synthetic values for missing chart data. Use a permitted original figure, a clearly marked illustration, or a review blocker. Do not imply molecular dynamics from static structures. Audit external media, model and dataset terms separately from source-code licenses.
