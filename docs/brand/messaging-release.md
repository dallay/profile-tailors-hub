# Messaging release contract (v3.1)

## Master brand (frozen)

EN: Tailored content. Everywhere it matters.
ES: Contenido a medida. Allí donde importa.

The claim is a vision of relevant distribution and deliberately does not promise universal social-channel support.
Independent creators and small content teams are the working audience hypothesis.

## Social-specific positioning

EN: Schedule smarter. Post everywhere.
ES: Programa mejor. Publica en todas partes.

Launch positioning is LinkedIn-first. The landing must pair the suite promise with a precise, independently verified
availability statement. Suggested launch copy, subject to acceptance of the factual availability test:

- EN: Starting with LinkedIn. Discover the channels currently available in your workspace.
- ES: Empezamos por LinkedIn. Consulta los canales disponibles en tu espacio de trabajo.

Do not label a provider as live, supported or production-ready based on a UI icon, roadmap, OAuth screen, test fixture,
or implementation branch. For each advertised provider, verify authorization, permitted operations, end-to-end
publishing and failure/retry behavior in the live or intended release environment. If the criteria are not met, use
“planned” or omit the provider entirely. Avoid universal “all channels” promises.

The stitch is an illustration, not a workflow requirement: Media → Social → Newsletter → Links. No module is a
prerequisite for accessing another.

## Integration release checklist

- Keep the exact approved CSS and master mark, use brand-only semantic aliases only where appropriate.
- Use the supplied favicon/PWA, light-dark lockups and actual PNG OG assets; do not publish source maps.
- Check responsive desktop and mobile, ES/EN and dark/light, before/after screenshots.
- Use explicit destructive labels and icons, proper confirmation/undo behavior, and test keyboard/focus states. The
  decorative primary red is not an error indicator.
- Verify current channel availability and precise copy before publishing. No release or production change is included in
  this asset kit.
