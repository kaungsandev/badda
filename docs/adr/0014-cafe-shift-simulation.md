# ADR 0014 — Cafe shift: in-memory state simulated lazily on poll

- **Status:** accepted
- **Date:** 2026-11-16
- **Iteration:** IT-___ (pending — commit-gated)
- **Supersedes:** —

## Context

A cafe shift lasts ten minutes, admits customers at random 5–10 second
intervals, holds at most five waiting tickets and pays out when it ends. The
menu and the rules are pure, but the clock is not. The UI needs a countdown, the
queue and the result. No cafe data is persisted in this iteration.

A background task emitting one event per arrival would add a runtime task, a
timer, a teardown path and a push contract for state that is entirely in memory.

## Decision

1. Keep the shift in memory in `CafeService` behind one `Mutex`, anchored to a
   `std::time::Instant` owned by the service layer.
2. Simulate arrivals lazily: every command that touches the shift advances it to
   the current elapsed time before acting.
3. Expose no event. The UI reads `cafe.get_shift` and re-reads it after every
   command that returns a shift.
4. Pass only `std::time::Duration` into `domain/`; the domain never reads a
   clock.
5. The shift ends at ten minutes. `cafe.get_shift` keeps returning the finished
   snapshot until the next `cafe.start_shift`, which replaces it.
6. Run at most one shift. Starting while one is unfinished fails with
   `cafe.shift_already_running`.
7. Compute payout when the snapshot is read: one percent of the served revenue,
   floored, halved when fewer than fifty cups were served or the shift was left
   early.

## Consequences

**Positive**

- No timer, no background task, no event subscription and no teardown.
- Closing the window leaves no partial shift behind.
- The state is a pure function of the elapsed duration and the random choices
  taken so far.

**Negative**

- The queue advances only when a command runs; an idle screen shows stale state
  until its next poll.
- The finished snapshot stays resident until a new shift starts.

## Rules enforced

1. `features/cafe/domain/` imports no `tauri`, no `Instant` and no `SystemTime`.
2. `CafeService` owns the only `Instant`.
3. No `cafe:<event>` id exists and no event is emitted.
4. `cafe.get_shift` answers `null` until the first `cafe.start_shift`.
5. `cafe.start_shift` fails with `cafe.shift_already_running` while a shift is
   unfinished.
6. The first customer arrives at 0:00 and later arrivals follow at 5–10 second
   intervals.
7. Five waiting tickets is the cap; a further arrival is discarded without a
   penalty.
8. A shift closes at ten minutes, discarding waiting and active orders, and pays
   one percent of the revenue, halved below fifty served or on abandonment.

## Rejected alternatives

| Alternative | Why rejected |
| --- | --- |
| A background ticker emitting `cafe:order_arrived` | Adds a task, a timer and lifecycle for state the UI can poll |
| Storing the shift in SQLite | No persistence is assigned for this iteration |
| Wall-clock timestamps in the domain | Makes the rules non-deterministic and untestable |
