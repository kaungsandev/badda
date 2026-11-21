# ADR 0019 — Menu vocabulary: cafe drink base ids live in `core`

- **Status:** accepted
- **Date:** 2026-11-20
- **Iteration:** IT-___ (pending — commit-gated)
- **Supersedes:** —

## Context

The market catalogue states which cafe drinks each brewing device can brew, and
those eleven base ids are written as string literals inside
`src-tauri/src/features/cafe/domain/menu.rs`.

§4.2 forbids the market importing that module: deleting the cafe must not break
another feature. Keeping a second copy of the same eleven strings would drift
silently — a rename in the cafe would leave the market claiming to brew a drink
that no longer exists, and nothing would fail at build time, because the market
list is only read as data.

The kernel already owns identifiers that more than one feature needs:
`core::events` holds the event ids cafe and wallet share. The drink ids are the
same kind of artifact.

## Decision

1. `core::menu` declares one constant per cafe base id — `ID_BREW`,
   `ID_BLACK_COFFEE`, `ID_ESPRESSO`, `ID_AMERICANO`, `ID_CAPPUCCINO`,
   `ID_LATTE`, `ID_MOCHA`, `ID_FLAT_WHITE`, `ID_PICCOLO`, `ID_COLD_BREW`,
   `ID_SIGNATURE_ICED_COFFEE` — plus `BASE_IDS: [&str; 11]`.
2. `cafe/domain/menu.rs` builds `BASES` from those constants. Display names,
   prices, `milk_default` and `always_iced` stay in the cafe feature.
3. `market/data/catalogue.rs` references the same constants in `brews`.
4. The kernel owns names only. It defines no price, no display name, no order
   and no availability.
5. No other cafe vocabulary moves. Component ids, sizes, temperatures, milks,
   flavours, extras and sugar stay in the cafe feature.
6. Adding a base later means one constant in `core::menu`, one `BaseOption` in
   `cafe/domain/menu.rs`, and that id added to the devices that can brew it in
   the market catalogue.
7. `core::menu` may hold an id only when two or more features read it.

## Consequences

**Positive**

- A rename is one edit and both features stop compiling until they agree, so
  drift is impossible.
- No duplicated string list exists.
- The market names cafe drinks without importing the cafe feature.

**Negative**

- The kernel knows a cafe-specific vocabulary before any other business exists.
- This decision edits an existing feature, so it is a separate responsibility
  from adding the market.
- `core::menu` is a tempting place to put every string; rule 7 has to be
  enforced by review.

## Rules enforced

1. `src-tauri/src/features/market/` imports no `features::cafe` module.
2. `features::cafe` and `features::market` reference base ids through
   `core::menu` constants, never as bare literals.
3. `src-tauri/src/core/menu.rs` declares constants and arrays only: no price, no
   display name, no function.
4. `core::menu::BASE_IDS` and `cafe::domain::menu::BASES` carry the same ids in
   the same order and the same count.
5. No size, temperature, milk, flavour, extra, sugar or component id appears in
   `core::menu`.

## Rejected alternatives

| Alternative | Why rejected |
| --- | --- |
| The market keeps its own copy of the ids | Two lists drift on a rename with no compile error |
| The market imports `cafe::domain::menu` | Cross-feature import; deleting the cafe would break the market (§4.2) |
| A `MenuPort` trait in the kernel implemented by the cafe | Runtime indirection and state wiring for compile-time constants |
| Moving the whole `menu.rs` into the kernel | Prices and generation rules are cafe behaviour, not shared vocabulary |
| Leaving the ids as literals in both files | The drift is silent; nothing checks it |
