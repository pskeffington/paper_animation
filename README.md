# paper_animation

An engineering project for converting completed scientific manuscripts into narrated, editable, scientifically faithful animated videos, with biological and biomedical manuscripts as the first supported domain.

## Objective

Deliver a local-first application that ingests a paper, extracts its figures, tables, claims and biological entities, constructs a reviewable storyboard, renders animated diagrams and molecular scenes, and exports synchronized video and captions. The system explains supplied research; it does not conduct new research, invent results, or infer unreported mechanisms.

## Target workflow

```mermaid
flowchart TD
    A[Manuscript and supplied assets] --> B[Extraction and provenance]
    B --> C[Validated storyboard]
    C --> D[2D diagrams and statistical figures]
    C --> E[3D molecular and cellular scenes]
    C --> F[Narration and captions]
    D --> G[Timeline composition]
    E --> G
    F --> G
    G --> H[Automated checks and human review]
    H --> I[MP4, subtitles, editable project, evidence manifest]
```

## Delivery priorities

- First release: command-line workflow, local rendering, deterministic storyboard input, animated diagrams, narration and captions, and one complete biomedical example.
- Next: optional molecular/cellular rendering backends, additional manuscript formats, desktop preview and editing.
- Later: distributed rendering and additional disciplines.

Every factual scene must be traceable to supplied material or separately approved sources. Illustrations, structural predictions and observed measurements must be distinguishable.

## Project records

- [Engineering roadmap](ROADMAP.md)
- [Engineering map](docs/ENGINEERING_MAP.md)
- [Acceptance matrix](docs/ACCEPTANCE.md)
- [Execution and decision log](docs/EXECUTION_LOG.md)
- [Upstream dependency register](docs/UPSTREAM.md)
- [Architecture and interfaces](docs/ARCHITECTURE.md)
- [Agent instructions](AGENTS.md)

## Status

Engineering planning only. No application, dependency installation, tests, generated video, or release has been completed. The first implementation pass is E01.

## License

MIT for project-owned code. External dependencies, models, scientific structures and media retain their own terms.
