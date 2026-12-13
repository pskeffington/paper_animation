# Upstream dependency register

Initial GitHub inspection: 2026-12-12 (America/New_York). Candidate projects are not selected or installed. Licenses below were returned in GitHub repository metadata; they are not a completed license audit. Exact reviewed README blob IDs are included where available, not presented as commit pins.

| Candidate | Reported license | Engineering relevance | Initial decision |
|---|---|---|---|
| [alinadevkota/Paper2Video](https://github.com/alinadevkota/Paper2Video) | CC0-1.0 | PDF extraction, JSON storyboard, deterministic Matplotlib rendering, MP4/PPTX | Evaluate first for 2D baseline |
| [DjoFE2021/paper-motion-video](https://github.com/DjoFE2021/paper-motion-video) | MIT | Local narration, chart animation, captions, rendering and final QA | Evaluate first for composition and audio |
| [Lunamos/paper2video](https://github.com/Lunamos/paper2video) | MIT | Remotion storyboard/scene templates, voice and editing handoff | Alternative composition backend; inspect Remotion and asset terms |
| [AmadeusBio-ai/Molecular_Animation](https://github.com/AmadeusBio-ai/Molecular_Animation) | Apache-2.0 | Python/Blender structure-based scene generation and evidence labels | Optional 3D candidate; evaluate headless rendering and hardware requirements |
| [BradyAJohnston/MolecularNodes](https://github.com/BradyAJohnston/MolecularNodes) | GPL-3.0 | Blender molecular geometry and trajectories | Optional external adapter; review distribution obligations |
| [mesoscope/cellpack](https://github.com/mesoscope/cellpack) | MIT | Mesoscale cellular geometry | Defer until molecular rendering adapter works |
| [showlab/Paper2Video](https://github.com/showlab/Paper2Video) | MIT | Academic video presentation with slides and optional talking head | Reference architecture; not preferred for local MVP due to stated GPU requirements |
| [Technion-Kishony-lab/data-to-paper](https://github.com/Technion-Kishony-lab/data-to-paper) | MIT | Traceable data-to-manuscript architecture | Reference only; generating research manuscripts is outside MVP scope |

## Inspected README blobs

- Devkota Paper2Video: fbe7d4ed19a78929a34629eb31e57ade6636e906
- paper-motion-video: d7d61689b6ee496c16c625a86e91e2ca9f2305a7
- Lunamos paper2video: 4b21fa8686f37fbce687b267a14fe9815dfdaf94
- Molecular_Animation: 57ae082b42e7a37e275012b1e7171f98f7b4880f
- cellPACK: 2db8c1d511462488601da813b53af134bf7ed143
- Show Lab Paper2Video: 4a179238cea73aef857da14704da29ccd95a44ae

## E01 inspection requirements

Record exact upstream commits, dependency locks, installation commands, license files, transitive dependencies, asset/model terms, network requirements, resource consumption, working output and security review. Do not equate a README claim with a successful test. No upstream code has been copied into this project. Select the smallest working stack rather than integrating every candidate.
