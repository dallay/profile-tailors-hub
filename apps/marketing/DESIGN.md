---
name: Profile Tailors
version: "3.2"
description: "Shared Profile Tailors brand and shadcn-vue design system for marketing and Hub."

preset:
  provider: "shadcn-vue"
  code: "a5S8EIeu"
  font: "Inter"
  iconLibrary: "lucide"

colors:
  light:
    background: "oklch(0.9900 0 0)"
    foreground: "oklch(0.1800 0 0)"
    card: "oklch(1.0000 0 0)"
    card-foreground: "oklch(0.1800 0 0)"
    popover: "oklch(1.0000 0 0)"
    popover-foreground: "oklch(0.1800 0 0)"
    primary: "oklch(0.5450 0.2050 25.0000)"
    primary-foreground: "oklch(0.9850 0 0)"
    secondary: "oklch(0.9600 0 0)"
    secondary-foreground: "oklch(0.2100 0 0)"
    muted: "oklch(0.9650 0 0)"
    muted-foreground: "oklch(0.5200 0 0)"
    accent: "oklch(0.9550 0 0)"
    accent-foreground: "oklch(0.2100 0 0)"
    destructive: "oklch(0.5500 0.2200 27.0000)"
    destructive-foreground: "oklch(0.9850 0 0)"
    border: "oklch(0.9150 0 0)"
    input: "oklch(0.5900 0 0)"
    ring: "oklch(0.5200 0 0)"
    chart-1: "oklch(0.5450 0.2050 25.0000)"
    chart-2: "oklch(0.6000 0.1300 185.0000)"
    chart-3: "oklch(0.5500 0.1500 255.0000)"
    chart-4: "oklch(0.7500 0.1500 75.0000)"
    chart-5: "oklch(0.5500 0.1500 300.0000)"
    sidebar: "oklch(0.9750 0 0)"
    sidebar-foreground: "oklch(0.1800 0 0)"
    sidebar-primary: "oklch(0.5450 0.2050 25.0000)"
    sidebar-primary-foreground: "oklch(0.9850 0 0)"
    sidebar-accent: "oklch(0.9300 0 0)"
    sidebar-accent-foreground: "oklch(0.1800 0 0)"
    sidebar-border: "oklch(0.9150 0 0)"
    sidebar-ring: "oklch(0.5200 0 0)"
    shadow-color: "oklch(0 0 0)"
  dark:
    background: "oklch(0.2150 0 0)"
    foreground: "oklch(0.9600 0 0)"
    card: "oklch(0.2450 0 0)"
    card-foreground: "oklch(0.9600 0 0)"
    popover: "oklch(0.2650 0 0)"
    popover-foreground: "oklch(0.9600 0 0)"
    primary: "oklch(0.5750 0.2000 25.0000)"
    primary-foreground: "oklch(0.9850 0 0)"
    secondary: "oklch(0.2900 0 0)"
    secondary-foreground: "oklch(0.9600 0 0)"
    muted: "oklch(0.2800 0 0)"
    muted-foreground: "oklch(0.7200 0 0)"
    accent: "oklch(0.3000 0 0)"
    accent-foreground: "oklch(0.9600 0 0)"
    destructive: "oklch(0.7040 0.1910 22.2160)"
    destructive-foreground: "oklch(0.1800 0 0)"
    border: "oklch(0.3200 0 0)"
    input: "oklch(0.6100 0 0)"
    ring: "oklch(0.6400 0 0)"
    chart-1: "oklch(0.6500 0.1900 25.0000)"
    chart-2: "oklch(0.7000 0.1200 185.0000)"
    chart-3: "oklch(0.6800 0.1400 255.0000)"
    chart-4: "oklch(0.8000 0.1400 75.0000)"
    chart-5: "oklch(0.6800 0.1400 300.0000)"
    sidebar: "oklch(0.1950 0 0)"
    sidebar-foreground: "oklch(0.9600 0 0)"
    sidebar-primary: "oklch(0.5750 0.2000 25.0000)"
    sidebar-primary-foreground: "oklch(0.9850 0 0)"
    sidebar-accent: "oklch(0.2800 0 0)"
    sidebar-accent-foreground: "oklch(0.9600 0 0)"
    sidebar-border: "oklch(0.2900 0 0)"
    sidebar-ring: "oklch(0.6400 0 0)"
    shadow-color: "oklch(0 0 0)"

typography:
  sans: "Inter, ui-sans-serif, sans-serif, system-ui"
  heading: "var(--font-sans)"
  mono: "JetBrains Mono, ui-monospace, monospace"
  serif: "Noto Serif Georgian, ui-serif, serif"

radius:
  base: "0.5rem"
  sm: "calc(var(--radius) - 4px)"
  md: "calc(var(--radius) - 2px)"
  lg: "var(--radius)"
  xl: "calc(var(--radius) + 4px)"
  2xl: "calc(var(--radius) + 8px)"
  3xl: "calc(var(--radius) + 12px)"
  4xl: "calc(var(--radius) + 16px)"
---

# Profile Tailors — Design System

The v3.3 identity is authoritative for both `apps/marketing` and `apps/hub`.
Use the [brand guidelines](https://github.com/dallay/profile-tailors-hub/blob/main/docs/brand/README.md),
the [v3.2 theme (a5S8EIeu base, recolored)](https://github.com/dallay/profile-tailors-hub/blob/main/docs/brand/theme-source.css), and
the [messaging release rules](https://github.com/dallay/profile-tailors-hub/blob/main/docs/brand/messaging-release.md).
Both frontends import the same runtime theme and locally hosted Inter, JetBrains Mono and Noto Serif Georgian fonts.
Prefer semantic Tailwind utilities and the derived contrast-safe text roles over raw colors.

Use the approved P mark, module illustrations and The Stitch (Media → Social → Newsletter → Links). Maintain the
accessible Lucide navigation, existing theme and language behavior, and auth layout without preference controls. The
suite claim is “Tailored content. Everywhere it matters.” Do not imply availability of integrations still under
validation. Preserve consent, legal copy, responsive layout and keyboard access.

## Philosophy

1. **Minimalist, functional clarity:** Favor quiet neutral surfaces, crisp borders, and clear
   visual hierarchy over decorative chrome.
2. **Compose shadcn-vue primitives:** Use `DropdownMenu`, `Alert`, `AlertDialog`, `Sonner`,
   `Dialog`, `Card`, `Badge`, `Separator`, and `Button` with built-in variants instead of
   hand-rolled overlays or custom styled boxes.
3. **Semantic tokens everywhere:** Always reference semantic Tailwind classes (`bg-background`,
   `bg-popover`, `text-foreground`, `text-muted-foreground`, `border-border`, `bg-primary`) rather
   than raw hex values or manual `dark:` overrides.
4. **Both modes are first-class:** Light (`:root`) and Dark (`.dark`) modes are defined with OKLCH
   tokens in `shared/assets/brand/theme.css` and toggled on `document.documentElement`.

## Color and typography

Surfaces, accent, ring and borders are neutral in both modes; red is reserved for the brand mark and the primary
call to action (`bg-primary text-primary-foreground`, white text at WCAG AA). Hover, selection and focus states use the
neutral `accent`/`ring` tokens, never red. Destructive actions use the `destructive` variant plus an explicit label and
icon. Use `brand-red-text` only for small red text on neutral surfaces (it lightens in dark mode).
The mark is `#CD1F2A` on light surfaces and `#F75D59` on dark ones (v3.3); use the shared adaptive SVGs and keep the
page `color-scheme` in step with the theme so they pick the right one.
Inter is the UI and display family; JetBrains Mono is the technical family; Noto Serif Georgian is the serif family.
Keep the approved radius and shadow tokens.

## Component Conventions

- **Menus & Popovers:** Use shadcn-vue `DropdownMenu` with compact icon + label rows,
  `DropdownMenuSub` for nested settings (theme, language), `DropdownMenuSeparator`, and subtle
  `DropdownMenuLabel` sections. Keep overlays lightweight and scannable (Linear-inspired density).
- **Feedback & Interrupts:**
    - Use `vue-sonner` (`<Toaster />` from `@/components/ui/sonner` + `vue-sonner/style.css`) for
      transient notifications.
    - Use `Alert` for persistent inline status or prerequisite callouts (e.g., no channels connected).
    - Use `AlertDialog` for blocking prerequisites or destructive confirmations with a clear primary
      action (`[Verb] + [Noun]`).
- **Icons:** `@lucide/vue`, inheriting text color; let shadcn-vue component CSS manage icon sizing.
- **Spacing & Layout:** Prefer `flex` + `gap-*` over `space-y-*` / `space-x-*`, and `size-*` for
  equal dimensions.

## Motion & Accessibility

- WCAG 2.2 Level AA floor across all interactive states, contrast, keyboard navigation, and focus
  rings (`outline-ring/50`).
- Respect `prefers-reduced-motion: reduce`.
- Interactive buttons and `[role="button"]` use `cursor: pointer` (`pointer: true`).
- Bilingual EN/ES marketing copy lives in `apps/marketing/src/i18n/`; Hub uses its existing translation helper. Never
  hardcode user-facing untranslated strings
  and avoid fixed-width containers that truncate Spanish labels.

## Voice & Content

- **Action Naming:** `[Verb] + [Noun]` (e.g., `Connect channel`, `Delete post`).
- **Error Messages:** State what happened and what to do next.
- **Toasts:** Specific, concise, no trailing period, avoid filler words like "successfully".
