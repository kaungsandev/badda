# ADR 0013 — Randomness: the `rand` crate behind a domain port

- **Status:** accepted
- **Date:** 2026-11-16
- **Iteration:** IT-___ (pending — commit-gated)
- **Supersedes:** —

## Context

The cafe shift generates every order at runtime: it picks a size, a base, a
temperature, a milk, a flavour, an extra and a sugar from the catalogue, and it
picks the gap between two arrivals. The rules that constrain those choices live
in `domain/`. The Rust side has no random-number dependency, and `domain/` may
not depend on a specific generator, a timer or an OS API.

## Decision

1. Add `rand = "0.10"` with default features to `src-tauri/Cargo.toml`. It is
   the only randomness dependency.
2. Declare `RandomSource` in
   `src-tauri/src/features/cafe/domain/ports.rs` with two operations: a uniform
   index in `0..upper`, and a uniform whole number of seconds in an inclusive
   range.
3. Implement `ThreadRandomSource` in
   `src-tauri/src/features/cafe/infrastructure/rand_source.rs` over
   `rand::rng()`. The feature composition root is its only constructor.
4. Pass `&dyn RandomSource` into domain functions. `domain/` never imports
   `rand`.
5. Use the crate's thread-local generator unseeded: a shift is in memory and
   never resumed, so no seed is stored (ADR 0014).

## Consequences

**Positive**

- The rules remain testable with a fixed `RandomSource` and carry no crate
  dependency.
- One dependency at the workspace edge can be replaced without touching the
  rules.

**Negative**

- Each pick crosses a trait-object call instead of calling the generator
  directly.
- A fixed test source has to be written separately when tests are assigned.

## Rules enforced

1. `rand` appears only in `Cargo.toml` and
   `features/cafe/infrastructure/rand_source.rs`.
2. No file under `features/cafe/domain/` contains `use rand`.
3. Only `features/cafe/mod.rs` constructs `ThreadRandomSource`.
4. `RandomSource::index` is never called with `0`.

## Rejected alternatives

| Alternative | Why rejected |
| --- | --- |
| Call `rand` directly from the generator | Couples the rules to a crate and removes the seam a fixture needs |
| Seed and store a `StdRng` per shift | The shift is never resumed, so the seed has no consumer |
| A global mutable RNG singleton | Hidden shared state outside the feature's service (ADR 0004) |
