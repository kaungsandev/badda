# ADR 0008 — Icon source: `lucide-react`

- **Status:** superseded by ADR-0020
- **Date:** 2026-11-15
- **Iteration:** IT-___ (pending — commit-gated)
- **Supersedes:** —

## Context

The shell needs a sidebar toggle, an icon per navigation link and a trailing affordance on the account rows of the start page. Without a decision each of those becomes a hand-written `<svg>` with its own `viewBox`, stroke width, corner radius and padding, and the shapes drift the moment two screens are edited by different hands.

`docs/PROJECT_SPECIFICATION.md` fixes the framework (D2), the styling (D3) and the colour authority (D25–D26), but not where icon geometry comes from. Adding a package is a dependency decision, so it is recorded here rather than chosen at a call site.

The User approved adding `lucide-react` when this iteration was assigned.

## Decision

1. **`lucide-react` is the only icon source.** No other icon package is added, and no icon is copied into the repository as a raw `<svg>`.
2. Icons are imported by name from `lucide-react` inside the component that renders them; there is no central re-export layer.
3. **Colour is inherited.** Icons are never given `color`, `stroke` or `fill` props. They render in the surrounding text colour, so the palette stays the only place a value is written (D25).
4. **Size follows the control.** The button variants already size descendant `svg` elements, so an icon inside `Button` carries no size prop; outside a button, size comes from a Tailwind utility class such as `size-4`.
5. **Decorative icons are hidden from assistive technology.** An icon that only repeats an adjacent label carries `aria-hidden="true"`; an icon-only control carries an `aria-label` naming the action.
6. Adding another icon package, or an icon font, requires a new ADR.

## Consequences

**Positive**

- One stroke language and one optical size across the shell and every screen.
- Icons are tree-shaken per named import, so only the used glyphs ship.
- Colour and size stay on tokens and utility classes instead of per-icon markup.

**Negative**

- One more runtime dependency in `package.json`, and its version becomes part of the UI surface.
- Glyph names change across major versions (`Home` → `House`), so an upgrade can break imports.
- The set reflects Lucide's design choices; a bespoke glyph would have to be drawn as a local component, which rule 1 forbids without a new ADR.

## Rules enforced

1. `lucide-react` is the only entry in `package.json` whose purpose is icons.
2. No `.tsx` file under `src/` contains an inline `<svg>` element.
3. No icon element carries a `stroke`, `fill` or `color` attribute or a literal colour class.
4. Every icon-only control has an `aria-label`; every decorative icon has `aria-hidden="true"`.
5. Icon size is expressed with a utility class or inherited from `Button`; no `size` prop is passed to a Lucide component.

## Rejected alternatives

| Alternative | Why rejected |
| --- | --- |
| Hand-written SVG components in `src/components/ui/icons/` | No dependency, but every glyph is maintained here and drifts once more than one screen draws it. |
| Inline SVG at each call site | Duplicates path data, and nothing stops a colour literal appearing inside an `<svg>`. |
| `@radix-ui/react-icons` | The project already depends on Radix primitives, but that package carries no navigation or profile glyphs. |
| An icon font | Requires a font asset and CSS, cannot be tree-shaken, and scales worse than inline SVG. |
| Copying Lucide paths into local components | Keeps the licence notice problem and the maintenance, without the versioned source. |
