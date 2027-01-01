# Profile Tailors Hub brand v3.3

The approved master claim is **Tailored content. Everywhere it matters.** / **Contenido a medida. Allí donde importa.**
The Social-specific claim and LinkedIn-first availability boundary are in [Messaging](messaging-release.md).

- The design source is [theme-source.css](theme-source.css). The shared
  runtime file removes only its first Tailwind import; each app owns its Tailwind entry point.
- Shared canonical vectors, badges, module visuals, stitch assets, OG PNGs, font sources and exact design tokens live in
  the shared assets brand directory. The web and Hub public copies are verified against these originals.
- Use the refined P as the master mark. The 16–32px micro version has a heavier stroke and no terminal node. The native
  app packaging assets are out of scope; the web favicon, Apple touch and PWA assets are updated.
- The four editorial module surfaces are Media (slate), Social (primary red), Newsletter (paper) and Links (dark with
  red outline). The stitch connects Media → Social → Newsletter → Links as an illustration, not a workflow restriction;
  keep Lucide for interactive UI navigation.
- Inter, JetBrains Mono and Noto Serif Georgian use locally hosted unmodified OFL WOFF2 subsets; no remote font
  stylesheet is needed.
- v3.2 recolors the a5S8EIeu base for usability: surfaces, accent, ring and borders are neutral, and red is
  reserved for the mark and the primary call to action. The primary red carries white text at WCAG AA (5.3:1 light,
  4.6:1 dark). Use `brand-red-text` for small red text on neutral surfaces, and the distinct destructive variant with an
  accessible label and icon; never rely on red alone.
- Keep `border` and `sidebar-border` as quiet hairlines (at most 2:1). They draw dividers and card edges, which WCAG
  1.4.11 does not require to reach 3:1; raising them outlines every surface. `input` and `ring` identify form fields and
  focus, so those do stay at 3:1 or more.
- v3.3 recolors the mark to match: `#CD1F2A` (`oklch(0.545 0.205 25)`, the light primary) on light surfaces and
  `#F75D59` (`oklch(0.68 0.19 25)`) on dark ones, 5.6:1 on the dark background and 5.2:1 on dark cards (light mark: 5.3:1 on the light background). Buttons
  keep the v3.2 primary. The adaptive vectors (`isotype.svg`, `favicon.svg`, `app-icon.svg`) switch colour with
  `prefers-color-scheme`, which inside an `<img>` follows the page's `color-scheme`, so set it with the theme. Below
  32px the isotype switches to the micro mark.
- Actual OG covers are PNG 1200×630 in EN and ES, with 1280×640 GitHub preview assets. No source map or SVG cover is
  published.
- The Hub manifest describes installable icons; it does not add offline functionality, a service worker or change
  authentication. Legal, consent, routing and availability semantics are unchanged.
