# ADR 0006 — Color system: five families, tokens only

- **Status:** accepted
- **Date:** 2026-11-15
- **Iteration:** IT-003
- **Supersedes:** —

## Context

The User fixed five brand colors and required that the application use **only** those colors, expanded to a full Tailwind-compatible 50–950 scale. Three colors are dark (ink, pine, blood), one is a warm mid-tone (stone), one is near-white (paper). shadcn/ui components ship with their own neutral palette and Tailwind ships sixteen default families, so without a rule the app would drift into colors nobody chose.

## Decision

1. **Five families, eleven shades each, 55 values total.** `ink` (Dark), `pine` (Pine Needle), `blood` (Bloodlust), `stone` (Stone Guardians), `paper` (Open Book).
2. **Each supplied hex is preserved as a shade of its own family**, at the step its lightness dictates: ink 900, pine 800, blood 800, stone 300, paper 50.
3. **Shades are generated in OKLCH** from the family's hue and chroma: fixed lightness ladder for the eleven steps, chroma scaled down toward the extremes and gamut-clamped. One hue per family, no hue drift.
4. **One file holds literal color values:** `src/styles/palette.css`. Everything else references variables.
5. **Semantic tokens are mandatory in components.** `background`, `foreground`, `primary`, `secondary`, `muted`, `accent`, `destructive`, `border`, `input`, `ring`, plus card/popover/chart/sidebar. They are mapped in `src/styles/theme.css` for light (`:root`) and dark (`.dark`).
6. **`blood` is reserved** for destructive and danger. It is not a decorative accent.
7. **Family naming:** `ink` instead of `dark` (collision with the `dark:` variant), `blood` instead of `bloodlust` (utility legibility). Original names are documented in `docs/THEME.md` §1 and are never used in code.
8. **Tailwind default colors, `white`, `black` and arbitrary color values are forbidden**, including inside generated shadcn components.

## Consequences

**Positive**

- One source of truth for color; a theme change edits one file.
- Light/dark switching is a token remap, not a component change.
- Every color in the UI can be traced to a User-supplied decision.
- Static grep can prove conformance without running anything.

**Negative**

- Five families are tight: some states (info, warning, success) must share `pine`/`stone` rather than get their own hue.
- Generated shadcn components require manual color rewrites before use.
- `stone` collides by name with a Tailwind default family; only our scale may exist.
- Contrast ratios are not asserted here; the User verifies readability.

## Rules enforced

1. `#[0-9a-f]{3,8}`, `rgb(`, `hsl(`, `oklch(` appear only in `src/styles/palette.css` inside `src/**` and `src-tauri/**`.
2. No utility from a Tailwind default palette (`bg-red-500`, `text-slate-700`, `bg-white`, …).
3. No arbitrary color values (`bg-[#…]`, `text-[rgb(…)]`).
4. Components consume semantic tokens; palette shades are allowed only when no semantic token expresses the intent.
5. Opacity modifiers are allowed on palette and semantic colors.
6. A new color requires a new ADR and the User's approval.

## Rejected alternatives

| Alternative | Why rejected |
| --- | --- |
| Keep Tailwind defaults and only brand the primary | Violates "only these colors" |
| Hardcode the five hexes without scales | No hover/disabled/dark variants; the User asked for 50–950 |
| Generate shades by mixing with pure black/white | Introduces a sixth and seventh color (`#000`/`#fff`) and flattens hue |
| HSL interpolation | Unreliable mid-tone saturation and hue drift |
| Generate shades at build time from the base hex | Adds a build step and hides the values from review |
