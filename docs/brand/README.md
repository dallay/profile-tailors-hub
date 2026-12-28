# Profile Tailors Hub brand v3.1

The approved master claim is **Tailored content. Everywhere it matters.** / **Contenido a medida. Allí donde importa.**
The Social-specific claim and LinkedIn-first availability boundary are in [Messaging](messaging-release.md).

- The approved design source is [theme-source.css](theme-source.css), unchanged from the supplied preset. The shared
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
- The approved source primary foreground is preserved, but near-white on red is only 3.65:1. Use the explicit accessible
  brand-on-primary utility for small text on solid primary, accent and sidebar-primary fills, and brand-red-text for
  small red text on neutral surfaces. Use the distinct destructive variant, accessible label and icon; never rely on red
  alone.
- Actual OG covers are PNG 1200×630 in EN and ES, with 1280×640 GitHub preview assets. No source map or SVG cover is
  published.
- The Hub manifest describes installable icons; it does not add offline functionality, a service worker or change
  authentication. Legal, consent, routing and availability semantics are unchanged.
