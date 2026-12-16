---
version: alpha
name: Codex Manager
description: Monochrome desktop vault and local OpenAI-compatible routing proxy design system combining Raycast obsidian surface discipline with Vercel hairline typography.
colors:
  primary: "#FAFAFA"
  on-primary: "#09090B"
  accent: "#10B981"
  accent-text-dark: "#34D399"
  accent-text-light: "#047857"
  dark:
    canvas: "#09090B"
    surface: "#111114"
    surface-elevated: "#18181D"
    ink: "#F4F4F6"
    body: "#B8B8C2"
    mute: "#82828D"
    hairline: "#232329"
    hairline-strong: "#34343D"
  light:
    canvas: "#FAFAFA"
    surface: "#FFFFFF"
    surface-elevated: "#F2F2F5"
    ink: "#111114"
    body: "#4A4A52"
    mute: "#6B6B76"
    hairline: "#E4E4E8"
    hairline-strong: "#C9C9D2"
    primary: "#111114"
    on-primary: "#FFFFFF"
  semantic:
    ok: "#10B981"
    warn: "#F59E0B"
    warn-text-light: "#B45309"
    error: "#EF4444"
typography:
  display-hero:
    fontFamily: "IBM Plex Sans, ui-sans-serif, system-ui, -apple-system, sans-serif"
    fontSize: 48px
    fontWeight: 600
    lineHeight: 1.08
    letterSpacing: -0.035em
  heading-section:
    fontFamily: "IBM Plex Sans, ui-sans-serif, system-ui, -apple-system, sans-serif"
    fontSize: 20px
    fontWeight: 600
    lineHeight: 1.3
    letterSpacing: -0.02em
  body-md:
    fontFamily: "IBM Plex Sans, ui-sans-serif, system-ui, -apple-system, sans-serif"
    fontSize: 16px
    fontWeight: 400
    lineHeight: 1.6
  body-sm:
    fontFamily: "IBM Plex Sans, ui-sans-serif, system-ui, -apple-system, sans-serif"
    fontSize: 14px
    fontWeight: 400
    lineHeight: 1.5
  mono-code:
    fontFamily: "JetBrains Mono, ui-monospace, SFMono-Regular, Menlo, monospace"
    fontSize: 14px
    fontWeight: 400
    lineHeight: 1.55
spacing:
  xs: 4px
  sm: 8px
  md: 16px
  lg: 24px
  xl: 32px
  2xl: 48px
  section: 80px
rounded:
  none: 0px
  sm: 6px
  md: 8px
  lg: 12px
  full: 9999px
motion:
  state-change:
    duration: 160ms
    delay: 0ms
    timingFunction: cubic-bezier(0.22, 1, 0.36, 1)
  surface-enter:
    duration: 280ms
    delay: 0ms
    timingFunction: cubic-bezier(0.22, 1, 0.36, 1)
  surface-exit:
    duration: 180ms
    delay: 0ms
    timingFunction: cubic-bezier(0.4, 0, 1, 1)
components:
  nav-bar:
    backgroundColor: "{colors.dark.canvas}"
    textColor: "{colors.dark.ink}"
    height: 60px
    padding: "0px {spacing.lg}"
  button-primary:
    backgroundColor: "{colors.primary}"
    textColor: "{colors.on-primary}"
    typography: "{typography.body-sm}"
    rounded: "{rounded.sm}"
    padding: "{spacing.sm} {spacing.md}"
  button-secondary:
    backgroundColor: "{colors.dark.surface}"
    textColor: "{colors.dark.ink}"
    typography: "{typography.body-sm}"
    rounded: "{rounded.sm}"
    padding: "{spacing.sm} {spacing.md}"
  workbench-panel:
    backgroundColor: "{colors.dark.surface}"
    textColor: "{colors.dark.ink}"
    rounded: "{rounded.lg}"
    padding: "{spacing.lg}"
  code-panel:
    backgroundColor: "{colors.dark.surface-elevated}"
    textColor: "{colors.dark.ink}"
    typography: "{typography.mono-code}"
    rounded: "{rounded.md}"
    padding: "{spacing.md}"
---

# Codex Manager Design System

## Overview

Codex Manager is a local desktop vault (Tauri v2 + Rust + React 19) that encrypts OpenAI API keys with AES-256-GCM and exposes an OpenAI-compatible HTTP proxy on `127.0.0.1:8080/v1`. The visual language pairs Raycast's matte obsidian surface ladder with Vercel's stark hairline discipline and tabular precision.

- **Material:** Matte anodized obsidian (`{colors.dark.canvas}`) in dark mode and crisp archival alabaster (`{colors.light.canvas}`) in light mode, framed strictly by `1px` hairlines.
- **Focal restraint:** No purple-indigo gradients, no ambient blurs, no warm beige `#F6F4EE` paper, no `Inter` webfont, and no inline badge bars.

## Colors

Monochrome structural neutrals carry 95% of every screen. A single operational emerald signal (`{colors.accent}`) marks active proxy dispatch and healthy vault state.

- **Primary CTA:** High-contrast monochrome (`{colors.primary}` on dark, `{colors.light.primary}` on light).
- **Text hierarchy:** Three steps only (`ink`, `body`, `mute`), meeting WCAG AA >= 4.5:1 across both modes.
- **Semantic status:** `{colors.semantic.ok}` for available accounts, `{colors.semantic.warn}` for low quota or open cooldown, `{colors.semantic.error}` for disabled or tripped breakers.

## Typography

Two families only: **IBM Plex Sans** (weights `400`, `500`, `600`, weight ceiling `600`) for narrative and UI controls, and **JetBrains Mono** (weights `400`, `500`) for proxy routes, masked keys (`sk-****`), module names, and `tabular-nums` latency benchmarks.

Below the hero `<h1>` and header wordmark, body typography is strictly locked to three steps: `{typography.heading-section}` (20px), `{typography.body-md}` (16px), and `{typography.body-sm}` (14px). Paragraphs and lists share the same `16px` body size.

## Layout

- **Max container width:** `1160px` centered with `24px` desktop gutters and `16px` mobile gutters on a `4px` / `8px` spacing scale.
- **Asymmetric flow:** Left-anchored hero headline and interactive proxy/vault workbench above the fold, followed by an asymmetric architecture ledger, tabular Rust benchmark table, and two-column quickstart/status split.
- **No cookie-cutter grids:** Avoid symmetrical 3-card feature rows and avoid bottom hero KPI strips.

## Elevation & Depth

Depth comes strictly from the three-step surface ladder (`canvas` -> `surface` -> `surface-elevated`) and `1px` structural borders (`{colors.dark.hairline}` / `{colors.light.hairline}`), never from heavy blurred drop shadows or colored glows.

## Shapes

Architectural crispness across every control:

- `{rounded.sm}` (`6px`) for buttons, segmented strategy controls, keycaps, and inline code blocks.
- `{rounded.md}` (`8px`) for terminal mockups and table wrappers.
- `{rounded.lg}` (`12px`) for the interactive workbench frame.

## Motion & Micro-interaction

Interactive controls transition explicit properties (`background-color`, `border-color`, `color`, `opacity`) over `160ms` using `cubic-bezier(0.22, 1, 0.36, 1)`. Zero looping pulses, zero `transition: all`, and full `@media (prefers-reduced-motion: reduce)` compliance.

## Voice & Content Strategy

- **Tone:** Direct, empirical, transparent engineering prose.
- **Case & punctuation:** Sentence case everywhere (no `ALL CAPS` kickers, no `01 / 02` decorative numbering, no exclamation marks, no unverified claims).
- **Honesty:** Document clearly that the Rust backend and React UI are tested independently while Tauri `invoke()` wiring remains in progress.

## Components

- **Top navigation (`{component.nav-bar}`):** Single-line sticky bar with geometric vault mark, wordmark, concise section links, theme switch, and one monochrome CTA.
- **Proxy & Vault Workbench (`{component.workbench-panel}`):** Interactive strategy selector (`least_utilized`, `round_robin`, `priority`, `sticky`) demonstrating account eligibility, masked key selection, and `91.5 ns` dispatch behavior.
- **Benchmark Table:** Native semantic `<table>` with `<caption>`, `<th scope="col">`, and tabular-aligned before/after nanoseconds.
- **Quiet Footer:** Single hairline top rule with MIT attribution and plain text links to creator portfolio, Buy Me a Coffee support, source, and security policy.

## Do's and Don'ts

- **Do** use `1px` hairlines and surface-ladder contrast steps to separate regions.
- **Do** keep every benchmark figure in `tabular-nums` monospace matching verified `bench_proxy_hotpath` output.
- **Don't** load `Inter` from external CDNs in the desktop app or docs page.
- **Don't** add decorative status pills, shields.io badge dumps, purple glows, or gradient text clips.
