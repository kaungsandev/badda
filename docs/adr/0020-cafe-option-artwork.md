# ADR 0020 — Cafe option artwork: static SVG assets

- **Status:** accepted
- **Date:** 2026-11-21
- **Iteration:** IT-___ (pending — commit-gated)
- **Supersedes:** ADR-0008 (Cafe option artwork only)

## Context

The cafe menu options use distinct artwork supplied for each catalogue option.
The existing Lucide glyphs do not represent those individual choices. The SVGs
contain fixed colors and therefore do not belong under `src/`, where the color
policy limits literal values to `src/styles/palette.css`. Other application
icons continue to use Lucide.

## Decision

1. Serve Cafe menu option artwork as static SVG files from
   `public/cafe/icons/<category>/<option-id>.svg`.
2. Use the menu option id as the SVG filename. Map each build step to its
   category directory in the Cafe option renderer.
3. Use the supplied artwork only for selectable Cafe menu options. Keep Lucide
   for Cafe step indicators and all other application icons.
4. Render option artwork as decorative images with empty alternative text and
   `aria-hidden="true"`. Do not recolor or modify the supplied SVGs.

## Consequences

**Positive**
- Each menu option has dedicated artwork, and the Cafe keeps its option assets
  under one static path.
- The other application icons retain the Lucide source and behavior.

**Negative**
- The option renderer and the static files must keep the menu ids and category
  directories aligned.
- Static Cafe artwork uses fixed colors rather than inheriting the surrounding
  text color.

## Rules enforced

1. Cafe option SVG files live under `public/cafe/icons/` and are named for
   their menu option ids.
2. The Cafe option renderer builds the image URL from the option's build step
   and id; it does not substitute a Lucide icon for a menu option.
3. Cafe step indicators, actions, and all icons outside the menu options
   continue to use `lucide-react`.
4. Every option image is decorative and has empty alternative text and
   `aria-hidden="true"`.

## Rejected alternatives

| Alternative | Why rejected |
| --- | --- |
| Lucide glyphs for each Cafe menu option | They do not identify the individual menu choices. |
| Store the supplied SVG files under `src/` | Their literal colors conflict with the source color policy. |
| Add another icon package | The provided static artwork needs no additional package. |
