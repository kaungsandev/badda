# THEME — color system

Normative. The application uses **five color families and nothing else**. Every visible color in the app resolves to one of the 55 palette values below.

- Version: `1.0` — Iteration 3
- Tokens: `src/styles/palette.css` (raw values), `src/styles/theme.css` (semantic mapping)
- Decision record: `docs/adr/0006-color-system.md`

---

## 1. The five families

| Family | Token prefix | Original name | Base hex | Anchor step | Role |
| --- | --- | --- | --- | --- | --- |
| ink | `--color-ink-*` | Dark | `#1a2634` | `900` | Structure, text, dark surfaces |
| pine | `--color-pine-*` | Pine Needle | `#2d4a3e` | `800` | Primary: actions, success, growth |
| blood | `--color-blood-*` | Bloodlust | `#6b1c2a` | `800` | Destructive and danger only |
| stone | `--color-stone-*` | Stone Guardians | `#c9b896` | `300` | Secondary surfaces, borders, muted accents |
| paper | `--color-paper-*` | Open Book | `#f5f0e6` | `50` | Light surfaces, text on dark fills |

Each base hex **is** a shade of its family — the value the User supplied is not lost. All other shades are derived from the same hue in OKLCH, so a family stays one color at every lightness.

Naming note: `dark` as a family name would collide with Tailwind's `dark:` variant, so the family is called `ink`. The original name is documented above and never used in code.

---

## 2. Palette

### ink — Dark

| Step | Hex | Step | Hex |
| --- | --- | --- | --- |
| 50 | `#eff5fd` | 600 | `#627081` |
| 100 | `#e2eaf4` | 700 | `#4c5a6a` |
| 200 | `#ced9e5` | 800 | `#394656` |
| 300 | `#b4c1cf` | **900** | **`#1a2634`** |
| 400 | `#96a4b4` | 950 | `#151f2a` |
| 500 | `#7b899b` |  |  |

### pine — Pine Needle

| Step | Hex | Step | Hex |
| --- | --- | --- | --- |
| 50 | `#ebf8f2` | 600 | `#587769` |
| 100 | `#deeee6` | 700 | `#426053` |
| 200 | `#c8ddd3` | **800** | **`#2d4a3e`** |
| 300 | `#acc6bb` | 900 | `#1c372c` |
| 400 | `#8daa9d` | 950 | `#0c231a` |
| 500 | `#719082` |  |  |

### blood — Bloodlust

| Step | Hex | Step | Hex |
| --- | --- | --- | --- |
| 50 | `#fff0f1` | 600 | `#a5515a` |
| 100 | `#ffe1e2` | 700 | `#8c3a45` |
| 200 | `#ffc7ca` | **800** | **`#6b1c2a`** |
| 300 | `#f3a8ad` | 900 | `#5a0f1f` |
| 400 | `#da878e` | 950 | `#40000f` |
| 500 | `#c16a72` |  |  |

### stone — Stone Guardians

| Step | Hex | Step | Hex |
| --- | --- | --- | --- |
| 50 | `#faf4e6` | 600 | `#7c6d4d` |
| 100 | `#f1e9d7` | 700 | `#665738` |
| 200 | `#e2d6c0` | 800 | `#524324` |
| **300** | **`#c9b896`** | 900 | `#3b2e12` |
| 400 | `#b0a082` | 950 | `#271c04` |
| 500 | `#968665` |  |  |

### paper — Open Book

| Step | Hex | Step | Hex |
| --- | --- | --- | --- |
| **50** | **`#f5f0e6`** | 600 | `#736e65` |
| 100 | `#ece9e4` | 700 | `#5c5850` |
| 200 | `#dad7d1` | 800 | `#49453c` |
| 300 | `#c3bfb7` | 900 | `#333029` |
| 400 | `#a6a299` | 950 | `#211e18` |
| 500 | `#8c877e` |  |  |

---

## 3. Semantic tokens

Components never reference a shade directly; they reference a semantic token. That is what makes light/dark switching a one-line change.

### Light (`:root`)

| Token | Palette | Token | Palette |
| --- | --- | --- | --- |
| `--background` | paper 50 | `--primary` | pine 800 |
| `--foreground` | ink 900 | `--primary-foreground` | paper 50 |
| `--card` | paper 50 | `--secondary` | stone 200 |
| `--card-foreground` | ink 900 | `--secondary-foreground` | ink 900 |
| `--popover` | paper 50 | `--muted` | stone 100 |
| `--popover-foreground` | ink 900 | `--muted-foreground` | ink 600 |
| `--accent` | stone 300 | `--destructive` | blood 800 |
| `--accent-foreground` | ink 900 | `--destructive-foreground` | paper 50 |
| `--border` | stone 200 | `--ring` | pine 600 |
| `--input` | stone 200 | `--chart-1…5` | pine 700, blood 700, stone 500, ink 600, paper 300 |
| `--sidebar` | stone 100 | `--sidebar-accent` | stone 300 |
| `--sidebar-foreground` | ink 900 | `--sidebar-accent-foreground` | ink 900 |
| `--sidebar-primary` | pine 800 | `--sidebar-border` | stone 200 |

### Dark (`.dark`)

| Token | Palette | Token | Palette |
| --- | --- | --- | --- |
| `--background` | ink 950 | `--primary` | pine 500 |
| `--foreground` | paper 50 | `--primary-foreground` | paper 50 |
| `--card` | ink 900 | `--secondary` | ink 800 |
| `--card-foreground` | paper 50 | `--secondary-foreground` | paper 50 |
| `--popover` | ink 900 | `--muted` | ink 800 |
| `--popover-foreground` | paper 50 | `--muted-foreground` | ink 300 |
| `--accent` | ink 700 | `--destructive` | blood 600 |
| `--accent-foreground` | paper 50 | `--destructive-foreground` | paper 50 |
| `--border` | ink 700 | `--ring` | pine 400 |
| `--input` | ink 700 | `--chart-1…5` | pine 400, blood 500, stone 400, ink 300, paper 300 |
| `--sidebar` | ink 900 | `--sidebar-accent` | ink 800 |
| `--sidebar-foreground` | paper 50 | `--sidebar-accent-foreground` | paper 50 |
| `--sidebar-primary` | pine 500 | `--sidebar-border` | ink 700 |

---

## 4. Usage rules

### Allowed

- Semantic utilities: `bg-background`, `text-foreground`, `bg-primary`, `text-primary-foreground`, `border-border`, `ring-ring`, `bg-card`, `bg-muted`, `text-muted-foreground`, `bg-destructive`, …
- Palette utilities from the five families: `bg-ink-900`, `text-paper-50`, `border-stone-200`, `bg-pine-700`.
- Opacity modifiers on a palette or semantic color: `bg-ink-950/60`, `text-paper-50/80`.
- CSS variables from `theme.css` inside component CSS, when a utility is impossible.

### Forbidden

| Forbidden | Use instead |
| --- | --- |
| Any hex, `rgb()`, `hsl()`, `oklch()` literal in source code outside `src/styles/palette.css` | a palette or semantic token |
| Tailwind default colors: `bg-red-500`, `text-slate-700`, `bg-emerald-400` | the nearest family shade |
| `white`, `black`, `bg-white`, `text-black` | `paper-50` / `ink-950` or a semantic token |
| Arbitrary color values: `bg-[#123456]`, `text-[rgb(0_0_0)]` | a palette token |
| Inline `style={{ color: … }}` with a color literal | a class using a token |
| A 6th hue, gradients between non-palette colors, images used as color | the five families |
| Third-party component CSS that ships its own colors | override it to tokens, or do not use the component |

### Semantic assignment

| Intent | Token |
| --- | --- |
| Page surface | `background` |
| Body text | `foreground` |
| Primary action, positive state | `primary` |
| Destructive action, error, danger | `destructive` |
| Neutral surface, disabled, grouping | `secondary` / `muted` |
| Hover/focus tint on a neutral surface | `accent` |
| Hairlines, dividers, inputs | `border` / `input` |
| Focus indicator | `ring` |

`blood` is reserved for destructive and danger. It is not an accent, not a highlight, not a decoration.

---

## 5. Integration

Wired. The UI toolchain (`package.json`, Vite, TypeScript, Tailwind v4) and `components.json` exist; `src/styles/globals.css` imports the two token files in this fixed order:

```css
@import "tailwindcss";
@import "./palette.css";
@import "./theme.css";

@custom-variant dark (&:is(.dark *));
```

Notes:

1. **shadcn/ui init overwrites the theme.** `shadcn init` writes its own neutral `:root`/`.dark` variables into `globals.css`. Those blocks must be deleted; `theme.css` is the only source of semantic tokens.
2. Dark mode is the `.dark` class on `<html>`. `color-scheme` is set per mode so native controls match.
3. `--radius` and other non-color tokens are intentionally **not** defined in the token files; the primitives use Tailwind's built-in radius scale (`rounded-md`, `rounded-xl`).
4. Generated shadcn components may contain default color classes (`bg-white`, `text-neutral-900`). They must be rewritten to tokens before use.

---

## 6. Static enforcement (no tooling required)

| Check | Expectation |
| --- | --- |
| `#[0-9a-f]{3,8}` in `src/**` or `src-tauri/**` outside `palette.css` | no match |
| `(bg\|text\|border\|from\|to\|via\|ring\|fill\|stroke)-(slate\|gray\|zinc\|neutral\|stone\b\|red\|green\|blue\|amber\|emerald\|…)` | no match except `stone-*` from this palette |
| `bg-white`, `text-black`, `bg-black`, `text-white` | no match |
| `bg-[#`, `text-[rgb`, `style={{.*(color\|background)` | no match |

`stone` is a Tailwind default name **and** one of our families. Only `stone-50 … stone-950` from `palette.css` exist in this project, so the class name is legal; do not import Tailwind's own stone scale.

---

## 7. Change log

| Iteration | Change |
| --- | --- |
| 3 | Created. Five families, 11 shades each, 55 values. Semantic tokens for light and dark. |
| — | `src/styles/globals.css` wired to the token files; primitives use the token utilities and Tailwind's default radius scale. |
