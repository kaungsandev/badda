# ADR 0012 — Ding built-in sound behavior

- **Status:** accepted
- **Date:** 2026-11-15
- **Iteration:** IT-___ (pending — commit-gated)
- **Supersedes:** ADR 0011

## Context

ADR 0011 selects Ding as the notification source and enables its built-in sound.
The package's built-in sound behavior does not play a cue for loading toasts;
status-result toasts use their built-in cues. The accepted ADR describes sound
as playing for every toast, which does not match that behavior.

## Decision

1. Retain `@yusufceng1z/ding-react` as the shared notification source and retain
   the scope and toast feedback rules in ADR 0011.
2. Keep Ding's built-in sound enabled globally.
3. Use Ding's built-in sound behavior without a custom sound callback: loading
   toasts are silent, while supported result-status toasts use their built-in
   cues.
4. Do not add a separate sound implementation or sound asset.

## Consequences

**Positive**
- Notification sounds use the selected package's built-in behavior.
- No custom audio implementation or additional sound asset is needed.

**Negative**
- Loading notifications are silent even though sound is enabled globally.
- Sound behavior follows Ding's built-in status mapping.

## Rules enforced

1. The application configures Ding with `sound: true`.
2. The application does not pass a custom sound callback or add a sound asset.
3. Loading notifications use Ding's silent loading status.
4. Result notifications use Ding's built-in status sound behavior.

## Rejected alternatives

| Alternative | Why rejected |
| --- | --- |
| Add a custom loading cue | The User selected Ding's built-in sound behavior. |
| Disable sound globally | The User requested sound enabled for notifications. |
