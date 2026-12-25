---
name: Profile Tailors
version: "3.1"
description: "Shared Profile Tailors brand and shadcn-vue design system for marketing and Hub."
---

# Profile Tailors — Design System

The approved v3.1 identity is authoritative for both `apps/marketing` and `apps/hub`.
Use the [brand guidelines](../../docs/brand/README.md), the [exact a5S8EIeu theme](../../docs/brand/theme-source.css), and the [messaging release rules](../../docs/brand/messaging-release.md).
Both frontends import the same runtime theme and locally hosted Inter, JetBrains Mono and Noto Serif Georgian fonts. Prefer semantic Tailwind utilities and the derived contrast-safe text roles over raw colors.

Use the approved P mark, module illustrations and The Stitch (Media → Social → Newsletter → Links). Maintain the accessible Lucide navigation, existing theme and language behavior, and auth layout without preference controls. The suite claim is “Tailored content. Everywhere it matters.” Do not imply availability of integrations still under validation. Preserve consent, legal copy, responsive layout and keyboard access.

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

Use the exact source palette in both modes. Primary and accent are red; sidebar accent remains neutral. Use the `brand-on-primary`, `brand-red-text`, `brand-muted-text`, and `brand-destructive-text` contrast roles where appropriate. Inter is the UI and display family; JetBrains Mono is the technical family; Noto Serif Georgian is the serif family. Keep the approved radius and shadow tokens.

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
- Bilingual EN/ES marketing copy lives in `apps/marketing/src/i18n/`; Hub uses its existing translation helper. Never hardcode user-facing untranslated strings
  and avoid fixed-width containers that truncate Spanish labels.

## Voice & Content

- **Action Naming:** `[Verb] + [Noun]` (e.g., `Connect channel`, `Delete post`).
- **Error Messages:** State what happened and what to do next.
- **Toasts:** Specific, concise, no trailing period, avoid filler words like "successfully".
