# Paper Animation Operations Console

Local-first working prototype. Python HTTP server and browser UI with live task status, timestamped events, source review gate, actual local narration, 720p text-scene rendering, MP4 and subtitle exports. The workers are deterministic programs, not autonomous LLM agents. No external credentials are needed. The prototype does not complete E01-E06 release gates; figures, statistics, pathway scenes, 3D molecular rendering, model-backed agents, OCR and full editable storyboard are pending. Jobs are visible for the server session; artifacts remain on disk after shutdown, but the session index is not reloaded yet. Use only authorized, trusted manuscripts; this local prototype has not passed a hostile-document security audit. Do not expose the service to a network.

## Run

Requires Python 3.10+ (tested with 3.13.5), Pillow, FFmpeg/ffprobe (libx264 and AAC), Poppler pdftotext for PDF, and eSpeak or eSpeak NG. Linux (Debian/Ubuntu): install ffmpeg poppler-utils espeak with the package manager. On macOS, install ffmpeg poppler espeak via Homebrew (macOS execution is not verified).

```sh
python3 -m venv .venv
source .venv/bin/activate
pip install -r requirements.txt
python app.py
```

Open http://127.0.0.1:8765 in a local browser. Upload demo.txt, inspect the extracted source and draft scenes, approve excerpts, then observe rendering stages and play/download the preview. PDF, TXT and Markdown uploads are limited to 10 MiB. Excerpts use normalized whitespace and simple sentence selection, not scientific summarization. Set PAPER_ANIMATION_JOBS to change the private workspace (default ~/.paper_animation/jobs). Stop the server with Ctrl-C.

## Tests

```sh
python -m unittest discover -s tests -v
```

Observed in Linux container: 3/3 tests passed (invalid upload rejection, unusable excerpt failure, actual rendering after approval). Direct local HTTP integration verified upload, review gate, extracted text access, render, all eight worker states, video byte-range support and mutation-token rejection. Python compilation and JavaScript syntax check passed. Rendered a 23-second, 1280x720 H.264 narrated animatic from the synthetic fixture with three scenes; ffprobe and full decode passed. Browser automation was blocked by environment policy (ERR_BLOCKED_BY_ADMINISTRATOR), so browser playback and visual interface acceptance remain unverified. PDF extraction, macOS compatibility, independent scientific/audio review, full source accuracy and production security review remain pending. No autonomous publication.
