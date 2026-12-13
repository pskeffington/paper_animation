# E01 dependency decision

## State

E01 is **IN PROGRESS**. C01's historical baseline reproduction and the Rust local render path ran on macOS; the Linux Rust/media smoke also passed on one Ubuntu 24.04.5 x86_64 hosted runner. Synthetic PDF truth-fixture handling and bounded HTTP request parsing now pass locally; independent dependency/security review, adversarial PDF handling, full audio/scientific review and complete upstream asset/model terms remain pending. This is an engineering record, not release acceptance.

## Implementation direction

Per the operator's 2026-12-12 instruction, the active application is Rust-only. The Python prototype at commit `5041b49e0d1bb412fade875042031a3a761c7eb51cf35655aead62e4c588dd09` was reproduced before its source, test and dependency manifest were removed. The local browser workflow, explicit source approval, deterministic worker labels, narrated 720p preview, captions and exports are implemented in Rust. No Python fallback is retained.

## Selected local 2D baseline

The current project implementation uses a small Rust application with pinned direct crates in `Cargo.toml` and exact resolution in `Cargo.lock`; no upstream animation application code or model weights are copied.

| Dependency | Pin | Purpose | Declared license |
|---|---:|---|---|
| `std::net` (Rust standard library) | toolchain | Bounded loopback HTTP transport implemented in project code | Rust standard library |
| `serde` | 1.0.228 | Persisted records | MIT OR Apache-2.0 |
| `serde_json` | 1.0.157 | JSON contracts and state | MIT OR Apache-2.0 |
| `sha2` | 0.10.9 | Input and media hashes | MIT OR Apache-2.0 |
| `time` | 0.3.55 | Local event clock formatting | MIT OR Apache-2.0 |
| `uuid` | 1.19.0 | Job and request tokens | Apache-2.0 OR MIT |
| `image` | 0.25.10 | PNG scene output | MIT OR Apache-2.0 |
| `ab_glyph` | 0.2.33 | System-font glyph rasterization | Apache-2.0 |

License inventory (2026-12-13 ET): `CARGO_HOME=/private/tmp/paper-animation-cargo-home cargo metadata --locked --format-version 1` enumerated 68 locked package records including the workspace crate; all 68 declare license expressions. The application-owned HTTP parser replaced `tiny_http` after source review found unbounded request-line/header buffering and no total request deadline. Reported expressions include MIT, Apache-2.0, BSD-3-Clause, 0BSD, Unlicense, Zlib, Unicode-3.0 and LLVM-exception variants. `zlib-rs` 0.6.9 declares Zlib; target-specific `r-efi` 5.3.0 declares `MIT OR Apache-2.0 OR LGPL-2.1-or-later`. This is package metadata, not verification of bundled license texts, notices, or legal compatibility, and remains pending independent review. `ab_glyph` depends on `ttf-parser` 0.25.1, which RustSec marks unmaintained (RUSTSEC-2026-0192) with no fixed version. It reads only fixed, administrator-installed system font paths; the app does not accept font files from uploads. This narrows exposure but does not resolve the maintenance concern; independent security review remains pending.

The full locked registry-package/license-expression snapshot and a repository asset/runtime-tool inventory are in [THIRD_PARTY_INVENTORY.md](THIRD_PARTY_INVENTORY.md). The snapshot distinguishes declared crate metadata from legal review and does not stand in for release notices or an SBOM.

External local tools required by the current path:

- FFmpeg and ffprobe with `libx264` and AAC encoders for composition and decode checks.
- Poppler `pdftotext` for PDF input; TXT/Markdown are read as UTF-8.
- eSpeak NG or eSpeak for local narration. eSpeak NG is GPL-3.0; it is invoked as a separate installed executable and is not bundled or linked by this repository.
- A system font selected from macOS Arial/SF or Linux DejaVu/Liberation paths. Font files are not copied into the repository.

Host license evidence: `ffmpeg -L` identifies the installed FFmpeg 9.0.2 as GPL-3.0-or-later, and `ffmpeg -buildconf` reports `--enable-gpl --enable-libx264`. Poppler 26.09.0's installed tree contains GPL v2 and v3 license texts. This is a host-tool observation, not a complete binary/component or codec patent review. These engines remain separately installed and are not distributed by the repository. A future Kubernetes image would package these tools or require a separate runtime service; image contents, required notices/source materials, eSpeak data and codec terms need explicit packaging/license review before image publication or deployment.

No external model, cloud API, GPU, Blender or distributed service is used for this baseline. Optional 3D is deferred. The current local resource controls cap active jobs at 2, retained UUID job folders at 100, child-process stdout/stderr at 32 MiB per stream, PDF extraction output at 8 MiB per stream and 500 pages, HTTP headers at 16 KiB/64 fields, HTTP bodies at 10 MiB, request reads at a total 10 seconds, request workers at 8 and queued sockets at 16. Parser and socket regressions cover request bounds; the HTTP transport is application-owned `std::net` code. Performance and saturation behavior have not been benchmarked. The app binds to loopback and must not be exposed as a network service in its current state.

## Upstream candidates inspected

`git ls-remote` was run on 2026-12-12 ET. These are exact observed HEAD revisions, not long-term dependency pins:

| Repository | Observed HEAD | Root license evidence | Decision |
|---|---|---|---|
| [alinadevkota/Paper2Video](https://github.com/alinadevkota/Paper2Video) | `caa1bd1d7c01d4768f1b097e997c82a79dfdab87` | CC0-1.0 license text fetched | Not adopted; no code/assets copied |
| [DjoFE2021/paper-motion-video](https://github.com/DjoFE2021/paper-motion-video) | `34845a2bf4d1697bddb67714d6ab23a6daf5f47b` | MIT license text fetched | Not adopted; no code/assets copied |
| [AmadeusBio-ai/Molecular_Animation](https://github.com/AmadeusBio-ai/Molecular_Animation) | `14bf9e49026446aa850ca190d4bf5c69a3f2b43a` | Apache-2.0 license text fetched | Optional 3D candidate only; not adopted |

These checks confirm repository-level license files and current refs only. Candidate dependency graphs, model/asset provenance, and all content terms were not audited. No upstream candidate is required for the selected 2D path.

## Reproduction evidence

- Source checkout revision: `37f14d3a1cc135d46daedd47a6353f410c1b7f4a4fe62b6a86b8b649a1abdb6e`, clean before Rust edits. The mounted project directory rejected `.git` creation; checkout and build were performed in `/private/tmp/paper_animation-c01`.
- Host: macOS 27.2.1, arm64; Rust/Cargo 1.99.1; FFmpeg/ffprobe 9.0.2; Poppler 26.09.0; eSpeak NG 1.53.0 locally built at source revision `5790a03d44774e3dcc7f6c4bff81ed2e663cece4` under `/private/tmp`.
- Historical Python baseline: `python3 -m venv .venv`; `.venv/bin/python -m pip install -r requirements.txt`; `.venv/bin/python -m pip check`; `.venv/bin/python -m compileall -q app.py tests`; `.venv/bin/python -m unittest discover -s tests -v`. Initial run was 2 passed/1 skipped without eSpeak. With locally built eSpeak NG on PATH, 3 passed/0 failed/0 skipped. Actual Python demo preview: H.264/AAC 1280x720, 23.149615 seconds, SHA-256 `4de307f3af682684b71c1dc49cd283a3e83219dcdd6040bacc797c6cde0c3352`.
- Rust regression suite after E01 dependency remediation: `cargo fmt --check`; `PATH="/private/tmp/espeak-ng-install/bin:$PATH" CARGO_HOME=/private/tmp/paper-animation-cargo-home cargo test --locked -- --nocapture`: 6 passed/0 failed/0 ignored; `CARGO_HOME=/private/tmp/paper-animation-cargo-home cargo clippy --locked --all-targets -- -D warnings`: exit 0. Additional cases cover upload limits, host/token mismatches, readable event-clock format and byte ranges. A run initially found the host FFmpeg lacks the `drawtext` filter; scene typography was moved into the Rust PNG renderer and the complete media test then passed.
- Security advisory scan: installed `cargo-audit` 0.23.0 under `/private/tmp` and ran against the current lockfile using the RustSec advisory DB (1,641 advisories). Initial scan found three vulnerabilities in `serde_json` 1.0.149 (RUSTSEC-2026-0649, -0650, -0659) and unmaintained notices for `chrono` and `ttf-parser`. Updated `serde_json` to 1.0.157, replaced `chrono` with `time` 0.3.55, and preserved the event clock format with a regression test. Re-scan: zero vulnerabilities; one unmaintained warning remains for transitive `ttf-parser` 0.25.1 (RUSTSEC-2026-0192). This is not independent security acceptance.
- Browser console: actual synthetic `demo.txt` upload -> source review -> approval -> all 8/8 stages -> video, captions, storyboard, claims and QA links. Browser metadata showed a 23.149615-second media element, readyState 4; clicking play advanced currentTime to 5.986842 seconds. The Rust-rendered frame was visually inspected and matched the established card layout. No full listening or scientific review was performed.
- Recompiled server on custom port: `cargo run --locked -- --port 8766`; `curl` to `127.0.0.1:8766` with the matching Host returned 200, and the same request with stale `Host: 127.0.0.1:8765` returned 403.
- Rust preview output outside Git: `/private/tmp/paper_animation-rust-jobs/3decdc6629a14a508469b4e64e61cff0/video.mp4`; SHA-256 `ab06811377509ab76a20b519c96af214a2b0815edacfd424b15e935d6740772a`. `ffprobe` reported H.264 1280x720 and AAC 44.1 kHz mono; application full-decode check passed.

## Open gates and next action

- Independent dependency/license/security review: **PENDING**.
- Linux Rust/media install and render smoke: **PASS** on Ubuntu 24.04.5 x86_64, Rust 1.88.0, run `49060972815`; all six tests passed, including preview render/decode. Other Linux distributions, browser flow and PDF truth-fixture handling remain **UNTESTED**.
- PDF extraction truth fixture: **PASS** for a project-authored two-page synthetic PDF on macOS and Ubuntu 24.04/Rust 1.88.0; source hash and page 1/2 locators are asserted in Rust. A Poppler integration test now constructs a 500-page PDF from the synthetic truth fixture, accepts the trailing form feed, then combines a 501st page and rejects it. Malformed-body and encrypted-PDF-without-password regressions fail before review and create no document/video artifacts; an image-only raster fixture reaches explicit “OCR is not implemented” failure and creates no artifacts. Hosted runs [49068187410](https://github.com/pskeffington/paper_animation/actions/runs/49068187410) and [49069824977](https://github.com/pskeffington/paper_animation/actions/runs/49069824977) pass Linux tests including earlier cases; this new boundary integration test awaits Linux CI. Adversarial PDF security review and broader section/table/figure truth coverage remain **PENDING**.
- Bounded HTTP transport: local parser and real-socket tests pass request/header byte and count ceilings, duplicate/transfer-encoding rejection, body size, and incomplete header/body timeouts. End-to-end custom-port upload, review, approval, preview generation, range response and browser playback pass locally. Hosted Linux run [49071693670](https://github.com/pskeffington/paper_animation/actions/runs/49071693670) on current head `445bab449909380004d020b34b22f446b5ca097e6a12f8bf88bcb480528e2640` passed formatting, 15/15 tests, Clippy and pinned audit on Ubuntu 24.04.5 x86_64/Rust 1.88.0. Independent review and load/saturation profile remain **PENDING**.
- Full audio listening, pronunciation and caption QA: **PENDING**.
- Kubernetes: operator selected the future Rust app as a workload. The observed current kubectl context is `docker-desktop`, but it has not been confirmed as the intended target; the app remains loopback-only. Do not deploy or open network access before E09/E10 security and deployment gates plus explicit cluster selection.
- Local Docker is unavailable on the macOS authoring host (`docker info` cannot connect to `/Users/null/.docker/run/docker.sock`); the Linux pass was executed on the hosted Ubuntu runner instead. Cross-distribution qualification is still untested.
- Tool packaging/license: current macOS FFmpeg build is GPL-enabled and Poppler's installed licenses include GPL texts; the future Kubernetes image has not been built or reviewed. Keep deployment behind E09/E10 and packaging/license review.

Font parser replacement trials (2026-12-12 ET): in an isolated temporary worktree, replaced `ab_glyph` 0.2.33 with `skrifa` 0.50.0 and `zeno` 0.3.3. `cargo test --locked` passed 6/6 (actual approval-gated preview render/decode included), Clippy passed with warnings denied, `cargo tree -i ttf-parser` confirmed the parser was absent, and the RustSec audit completed without advisory findings. Manual inspection of the generated 1280x720 frame showed materially larger glyphs and different line wrapping than the accepted preview; preserving the established workflow takes priority, so the trial was discarded. A second candidate, `fontdue` 0.9.5 (MIT OR Apache-2.0 OR Zlib), compiled in a temporary worktree but `cargo tree -i ttf-parser` showed it still depended on `ttf-parser` 0.25.1, so it cannot remediate the maintenance warning. Neither trial is an accepted dependency change; their code/artifacts were removed.

The Linux qualification workflow now installs pinned `cargo-audit` 0.23.0 with Rust 1.88.0 and scans `Cargo.lock` on each qualifying push. Hosted run [49063776085](https://github.com/pskeffington/paper_animation/actions/runs/49063776085) passed the pinned scan and all preceding Linux qualification steps. The current `ttf-parser` unmaintained warning is intentionally reported, not suppressed; independent review is still required.

Next: obtain independent review of the current dependency/license/security set and remaining `ttf-parser` maintenance warning, review hostile PDF handling, and complete full asset/model term review before E01 acceptance and E02/C03. C01 and C02 are complete on macOS; Linux transport qualification is complete on the Ubuntu runner; E01 remains IN PROGRESS.
