# Paper Animation Operations Console

Rust local-first application with a browser UI, eight observable deterministic worker stages, a source review gate, local narration, 720p text-scene preview, MP4 composition, and SRT/VTT exports. These workers are deterministic programs, not autonomous LLM agents. No external credentials are required. This prototype does not complete E01-E06 release gates; figure, statistics, pathway scenes, 3D molecular rendering, model-backed agents, OCR and a fully editable storyboard remain pending. Jobs appear for the server session; artifacts remain on disk after shutdown, but the session index is not reloaded yet. Use only authorized, trusted manuscripts; hostile-document security review remains pending. The server binds to loopback; do not expose it to a network.

## Requirements

- Rust toolchain 1.88 or newer
- FFmpeg and ffprobe with libx264 and AAC encoders
- Poppler `pdftotext` for PDF input
- eSpeak NG or eSpeak for local narration
- A supported system font (macOS Arial/SF system font or Linux DejaVu Sans/Liberation Sans)

## Run

```sh
cargo run --locked
```

Open http://127.0.0.1:8765 in a local browser. Upload `demo.txt`, inspect extracted source and draft scenes, approve excerpts, then observe rendering and play/download the preview. PDF, TXT and Markdown uploads are limited to 10 MiB. Excerpts use normalized whitespace and sentence selection, not scientific summarization. Set `PAPER_ANIMATION_JOBS` to change the private workspace (default `~/.paper_animation/jobs`). Stop the server with Ctrl-C.

## Tests

```sh
cargo fmt --check
cargo test --locked
```

On macOS 27.2.1 arm64 with Rust 1.99.1, Cargo 1.99.1, Rust runtime dependencies locked in `Cargo.lock`, FFmpeg/ffprobe 9.0.2, Poppler 26.09.0 and locally built eSpeak NG 1.53.0, all six Rust tests passed. The synthetic demo completed all eight stages and produced an H.264/AAC 1280x720 preview, 23.149615 seconds, SHA-256 `ab06811377509ab76a20b519c96af214a2b0815edacfd424b15e935d6740772a`. `ffprobe` metadata and full decode passed. Browser upload, source review, approval, stage display, export links and video playback were observed. Rendered artifacts remain outside Git at `/private/tmp/paper_animation-rust-jobs/3decdc6629a14a508469b4e64e61cff0`; human scientific and full audio review remain pending. A separate Ubuntu 24.04.5 x86_64/Rust 1.88.0 hosted run passed the same six tests, formatting and Clippy. Linux browser flow, PDF truth fixture, hostile-document review and Kubernetes deployment remain untested.
