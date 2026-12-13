# Engineering acceptance matrix

These are proposed acceptance targets, not test results. Actual thresholds may be refined using E01 baselines with an explicit decision record. All checks start PENDING. For fixture-level comparisons use project-authored or redistributable inputs with a known truth manifest.

| Gate | Test ID | Observable check |
|---|---|---|
| E01 | DEP-01 | Exact upstream refs, license/notice obligations, package/model/asset terms and environment recorded; selected baseline runnable in isolation. |
| E01 | PDF-SEC-01 | A PDF with a valid signature but malformed body fails ingestion before review and produces no document or video artifact. |
| E01 | PDF-SEC-02 | An encrypted PDF without an explicitly supplied password fails ingestion before review and produces no document or video artifact. |
| E01 | PDF-SEC-03 | An image-only PDF with no extractable text fails with an explicit OCR-not-implemented message before review and produces no document or video artifact. |
| E01 | PDF-SEC-04 | Excess page separators are rejected after collecting at most 501 page strings, while exactly 500 pages with Poppler’s trailing form feed remain accepted. |
| E01 | HTTP-SEC-02 | Loopback HTTP parsing enforces a 16 KiB header ceiling, 64-header count, 10 MiB body ceiling, rejects ambiguous framing, expires incomplete requests within a total deadline, and bounds active request workers and queued sockets. |
| E02 | ING-01 | Expected document hash, section order, page locators and fixture figures/captions match truth manifest. |
| E02 | ING-02 | All expected fixture numeric values and units preserved; missing/ambiguous extraction flagged, not invented. |
| E02 | SEC-01 | Malformed files, excessive size, traversal and embedded document instructions cannot escape job boundary or trigger execution. |
| E03 | SCH-01 | Valid fixture passes versioned schemas; broken links, invalid scene kinds and timing rejected. |
| E03 | EVD-01 | Every factual claim and scene references valid approved source evidence; illustrative/predicted/hypothetical labels present where required. |
| E04 | VIS-01 | Figure, chart and pathway clips decode; no unreadable labels, clipped elements or changed quantities in reviewed frames. |
| E04 | REP-01 | Two renders of deterministic fixture on pinned same-host configuration match decoded frame hashes, or documented equivalent comparison with justified tolerance. |
| E05 | AV-01 | ffprobe reports H.264, 1920x1080, declared frame rate and audio stream for narrated fixture; decode succeeds. |
| E05 | AV-02 | Audio/video duration difference <= 100 ms (initial target); caption cues monotonic, within duration, non-overlapping per track and cover approved narration. |
| E05 | ACC-01 | Captions legible, source values readable; human listens to narration and checks terminology, timing and absence of clipping. |
| E06 | E2E-01 | One authorized biomedical fixture goes from PDF to MP4 + SRT/VTT + editable storyboard + evidence and QA manifests via documented CLI. |
| E06 | JOB-01 | Interrupted, missing-asset and invalid-schema jobs do not mark outputs complete; rerun preserves valid cached work. |
| E07 | BIO-01 | At least one approved molecular asset imported and rendered; structure ID, chain, source/license and renderer settings traceable. |
| E07 | BIO-02 | Motion classification and mechanism claims reviewed by human; predicted/illustrative scenes distinguished from measured trajectory. |
| E08 | UI-01 | On each target host, import, inspect evidence, edit, preview, cancel and export actual project; keyboard and captions reviewed. |
| E09 | REL-01 | Clean macOS and Linux installation, pinned build, independent tests, license notices/SBOM and security review; no unresolved release-critical issue. |
| E09 | REL-02 | Human review of complete audio/video and biological accuracy; operator authorizes release. |
| E10 | DIST-01 | Multi-worker artifact integrity, retry, cancellation, failed-worker recovery and access isolation validated; local baseline benchmark recorded. |

## Evidence and promotion

For each run record source commit, exact command, dependency/OS/CPU/GPU versions, fixture and output hashes, exit code, logs, test result and visual/audio review record. Label unrun checks PENDING; failed checks FAIL; unavailable platforms UNTESTED. A source change or a successful Git commit does not constitute runtime validation.

MVP: E01-E06. Full initial release: E01-E09. No autonomous publication. Require explicit operator approval for external publication and human domain review for factual biological depiction. Tests should include both positive and negative fixtures. No real patient data in public tests. Do not weaken checks to promote a blocked pass.

## Observable application and agent acceptance extension

The [engineering requirements](REQUIREMENTS.md), [I/O contract](IO_CONTRACT.md), [agent runtime](AGENT_RUNTIME.md) and [test plan](TEST_PLAN.md) extend this matrix with APR-01, AGT-01 through AGT-05, API-01, UI-02, SEC-02, PERF-01 and REG-01. These are additional required checks at their mapped gates; they do not replace any existing acceptance criteria. All added checks are PENDING until executed. A deterministic worker or mock provider cannot satisfy real-model execution acceptance. A local prototype preview is not scientific release acceptance.
