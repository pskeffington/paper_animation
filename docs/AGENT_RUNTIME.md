# Observable worker and AI agent runtime

Target implementation: E03 interfaces and E06 operational integration. The Rust application currently has eight deterministic stage workers and a one-second polling dashboard; no autonomous LLM agents. This specification governs real execution, not a simulation.

## 1. Roles and dispatch graph

| Role / task | Mode | Consumes | Emits | Dependency |
|---|---|---|---|---|
| Orchestrator | deterministic | job config, capability registry | task graph, events, leases | validated input |
| Ingestion worker | deterministic | source and assets | document, assets | import |
| Evidence agent | optional model + deterministic verifier | normalized document | candidate claim ledger, source references | ingestion |
| Scientific reviewer | human / separate reviewer | evidence ledger, original source | accept/reject findings | evidence |
| Storyboard agent | optional model + deterministic fallback | approved claims, render capabilities | typed scene plan and narration | evidence approval |
| Operator | human | storyboard and sources | revision-bound approval | validator |
| Scene rendering workers | deterministic adapters | approved scenes/assets | clips, frame metadata | approval |
| Narration worker | deterministic or approved TTS model | approved text | measured audio and cues | approval |
| Composition worker | deterministic | validated clips and audio | MP4, captions, manifest | clips/audio |
| QA worker | deterministic checks | all outputs | qa.json, contact sheets | composition |
| Domain/media reviewer | human | complete preview and evidence | independent review record | QA |
| Release operator | human | reviewed package | release decision | all required gates |

Do not conflate engineering Codex roles (developers/reviewers) with application production agents (document/scene processing). Actual agent identity, model and attempt must be persisted. Parallel scene render/audio only after approval, bounded by available resources; no task self-approves or schedules arbitrary execution.

## 2. Registry and adapter boundary

A registry entry defines agent_id, role, mode (deterministic/model/human/mock), provider_id, model_id/version where applicable, adapter capabilities, input/output schema, allowed tools/actions, allowed data scopes, resource/time/token budgets and retry policy. Record capabilities discovered from actual runtime, not claimed by model. Provider adapter consumes only authorized scoped task input and emits typed response plus observable tool usage/result/error. No default arbitrary shell/network access, credential exposure or mutation of source material.

First real adapter: evaluate an available local model endpoint during E01 (operator selects endpoint/model; do not assume a particular vendor or installed model). Prefer a narrow provider-neutral HTTP interface. Remote API mode is optional, explicitly configured per job, with destination and privacy approval before content leaves machine. Support deterministic/manual fallback without network. Tests may use fake provider fixtures but label them MOCK. A mock invocation cannot satisfy real agent acceptance.

Agent output is untrusted: validate structure, claims/source locators, quantities, evidence class and requested scene capability. Failure routes to review/retry or blocked state, not directly to rendering. Agent messages, task intents, tool requests and output artifact refs are inspectable; do not expose hidden model reasoning or log raw credentials/private prompt contents. Use minimal safe summaries and operator-visible artifacts.

## 3. Handoff and event envelope

Every task has stable task_id, job_id, revision, stage, agent_id, depends_on, attempt number, execution mode, status, input artifact IDs/hashes, expected output schema, deadline/lease, resource budget and output artifacts. Handoff records identify sender, recipient, task, referenced artifact/version, validation result and time. Downstream reads immutable validated outputs, not mutable conversation text.

Append-only events.jsonl: version, job_id, revision, seq (monotonically increasing per job), event_id, timestamp_utc, task_id, agent_id, role, mode, attempt, event_type, state, message, artifact_refs, parent/correlation IDs where applicable, optional progress{completed,total,unit}, optional safe error{code,message,retryable}. Model identifiers and execution settings belong in sanitized task metadata. Each progress value derives from an actual bounded work unit. Unknown totals use indeterminate status rather than fabricated percentages.

Event types: job_created, task_queued, task_started, tool_started, tool_finished, artifact_written, handoff_validated, review_requested, review_decided, progress, task_succeeded, task_failed, cancel_requested, task_canceled, task_interrupted, retry_queued, preview_ready, release_reviewed. Only events supported by actual actions are emitted. A real-model task records provider invocation and response outcome; failed provider calls remain visible.

Persist before notifying clients. Use sequence/cursor replay with duplicate suppression; if stream unavailable, poll bounded pages. Clients reconcile snapshot + events after reconnect; stale connection is visibly marked. Do not invent heartbeat tasks. A task runner's lease prevents stale attempts from publishing terminal outputs. Redact sensitive content; never send unbounded source/secret payloads in events.

## 4. Operator application

Keep the existing local browser UI functional during migration. Target workspace:
- Job sidebar: import, history, active/blocked/completed count, mode, provider configuration and explicit limitations.
- Execution graph: agent/worker cards, dependency edges, actual state and attempt, queued/active/blocked/failed indication, measured elapsed time and artifact links. Inspect node without interrupting running work.
- Task inspector: input/output artifact refs, safe execution logs, model identifier/mode, errors, retry eligibility, handoffs and validation findings.
- Manuscript/storyboard editor: side-by-side source page/figure, claim and narration, evidence classification, scene order, revision history, approval/diff.
- Media workspace: preview, captions, timeline and clip/scene inspection, rendering progress, export artifacts.
- Operator controls: approve/reject, cancel, retry eligible task, revise/re-render affected scenes. Disabled controls reflect backend state; server enforces all rules.

No animated agent status without authoritative running state. Use actual completed tasks/known work units, not timer-based fake progress. Show deterministic workers, genuine model agents, human gates and test mocks with distinct text labels. On reconnect restore selected job, event order and current approval. Keyboard, focus, text status, reduced motion and caption accessibility are required.

## 5. Resource and fault handling

Use bounded queue, task deadlines, worker limits and per-job storage caps measured in E01/E06. Capture controlled subprocess failures and terminate process group on cancel/timeout. Reap child processes; never mark cancel complete while controlled render processes remain active. Retry only classified transient errors with bounded attempts; permanent schema, license, source or approval failures require correction. No retry may change approved content silently. Restore persisted state after restart; mark expired in-flight attempts interrupted, then reconcile verified artifacts. Never rerun a paid/remote side effect automatically without idempotency and authorization.

## 6. Acceptance

AGT-01 real authorized local model invocation emits identity, mode, task, response outcome and validated artifact, with deterministic fallback separately exercised.
AGT-02 typed handoff and dependency graph are enforced; malformed output and stale approval prevent downstream rendering.
AGT-03 UI observes actual events, reconnects without gaps/duplicates, supports task inspection and shows genuine errors. Mock/demo mode labeled.
AGT-04 cancellation, retry and restart recovery preserve validated outputs, reject stale attempts and respect budgets.
AGT-05 separate reviewer and operator decisions recorded; no unauthorized egress, tool execution or publication.
See TEST_PLAN.md for associated test evidence.
