# Fiabilidad de entregas de Newsletters

## Ruta

Ruta Direct inline RPI. Diseño aprobado por el usuario: eventos firmados de Resend reconcilian
entregas; rebotes permanentes y quejas generan supresión global para el Hub porque usa una sola
cuenta compartida. No agregar polling ni reintentos de entregas `uncertain`.

## Slices

- [x] **RPI-001** — Feedback de entrega completo: rebotes permanentes y quejas suprimen globalmente;
  tipos no permanentes terminan como `failed` sin supresión, altas manuales/públicas, entregas
  pendientes, aislamiento y tests.
- [x] **RPI-002** — Reconciliación completa: eventos verificados resuelven `uncertain`;
  deduplicación, orden de resultados, no degradación y no reenvío, con tests.
- [x] **RPI-003** — Actualizar RFC, validar el alcance completo, guardar evidencia y cerrar el Step
  5 del plan principal.
- [x] **RPI-004** — Extraer puertos de aplicación para correo saliente y decodificación de webhooks;
  mover Laravel Mail y Resend/Svix a adaptadores sin cambiar el contrato observable.

## Criterios de aceptación

- Resend/Svix verifica firma, antigüedad y tamaño antes de procesar eventos; `svix-id` deduplica
  reintentos.
- `email.bounced` con `bounce.type=Permanent` y `email.complained` suprimen la dirección en todos
  los workspaces que usan la cuenta compartida; la supresión sobrevive al workspace origen.
- `Temporary`, `Transient`, `Undetermined` o un tipo de rebote desconocido quedan como entrega
  `failed`, sin supresión global ni reintento automático.
- Una supresión bloquea altas manuales y públicas y entregas pendientes/futuras; no expone si hay
  suscripciones en otros workspaces.
- Eventos firmados `email.sent`, `email.delivered`, `email.bounced` y `email.complained` pueden
  reconciliar `uncertain`; eventos duplicados o atrasados no reducen un resultado más definitivo.
- Ninguna entrega incierta se reenvía automáticamente; una llamada ya iniciada no se puede cancelar
  retroactivamente.
- Las pruebas existentes de consentimiento, bajas, privacidad y entregas siguen pasando.
- La lógica de Newsletters recibe un puerto de correo con resultados normalizados y un puerto de
  decodificación que convierte webhooks autenticados en eventos internos.
- La lógica de aplicación no importa tipos, encabezados, firmas, tags ni payloads específicos de
  Laravel Mail, Resend o Svix.

## Evidencia

- Exploración: existe una implementación local sin publicar de webhook Resend, deduplicación,
  supresión por suscriptor/workspace y ledger de entregas; no se reemplaza ni se descarta.
- Línea base: `cargo test --test newsletter_webhooks` pasó 1/1 y `cargo test --test newsletters`
  pasó 4/4, ambos contra PostgreSQL.
- RED:
  `cargo test --test newsletter_webhooks permanent_bounce_suppresses_address_across_workspaces -- --exact`
  falla en la aserción de la segunda suscripción; PostgreSQL muestra `subscribed` para el workspace
  secundario y `unsubscribed` para el origen.
- GREEN: el test focalizado pasó 1/1 tras añadir la supresión global y actualizar
  suscripciones/entregas existentes en una transacción.
- Alta manual RED: la misma prueba devuelve `200 OK` al intentar crear la dirección suprimida en un
  workspace nuevo; el resultado esperado es `409 Conflict` sin crear otra fila.
- Alta manual GREEN: el test focalizado pasó 1/1 al comprobar la guarda genérica de `409 Conflict`.
- Rebote temporal RED:
  `cargo test --test newsletter_webhooks temporary_bounce_fails_delivery_without_global_suppression -- --exact`
  observó `state='suppressed'` y `provider_outcome='bounced'` en vez del `failed` esperado.
- Rebote temporal GREEN: el test pasó 1/1; comprueba el estado `failed`, la ausencia de supresión
  global, la suscripción intacta, el contador `campaigns.0.failed` y que `dispatch()` no reenvía.
- Suites finales de RPI-001: `cargo test --test newsletter_webhooks` pasó 4/4;
  `cargo test --test newsletters` pasó 5/5.
- Calidad: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `pnpm types:check` y
  `pnpm check` pasaron.
- Reconciliación por `email_id` sin etiqueta:
  `cargo test --test newsletter_webhooks provider_message_id_alone_reconciles_an_uncertain_delivery -- --exact`
  pasó 1/1; no se requirió cambio de lógica para RPI-002.
- La prueba existente `signed_events_reconcile_and_persist_suppression` cubre resolución de
  `uncertain`, replay idempotente y no degradación; `interrupted_deliveries_are_not_resent` confirma
  que no hay reenvío automático.
- Verificación final completa: `cargo test` pasó todos los unitarios, integración y doc-tests;
  suites focalizadas `newsletter_webhooks` 5/5 y `newsletters` 5/5.
- Verificación de frontend: `pnpm types:check` y `pnpm check` pasaron tras añadir el contador
  `failed`.
- El webhook de Resend describe `email.bounced` como rechazo permanente, pero incluye `bounce.type`
  (`Permanent`/`Temporary`); la guía de bounces además describe `Transient`/`Undetermined`. Solo
  `Permanent` suprime globalmente.
- El Hub configura una sola `RESEND_API_KEY`, por lo que la supresión de Resend tiene alcance de
  equipo y no de workspace.
- La supresión sobrevive al borrado del workspace origen; la prueba cubre quejas, rebote tardío,
  alta y entrega posterior. RPI-001 quedó completo.
- RPI-004: `campaign_delivery_uses_an_injected_mailer_and_persists_its_normalized_result` pasó 1/1;
  verifica inyección de un remitente alternativo, mensaje normalizado e ID persistido.
- Verificación final de RPI-004: `cargo test --test newsletters` pasó 6/6;
  `cargo test --test newsletter_webhooks` pasó 5/5; `cargo fmt --check` y
  `cargo clippy --all-targets -- -D warnings` pasaron.
- Revisión de límites: las referencias a Laravel Mail, Resend, Svix y encabezados `svix-*` están en
  infraestructura/configuración o en las pruebas HTTP; el procesador de eventos usa solo contratos
  internos.

## Estado

RPI-001 fue aprobada por el usuario; RPI-002 confirmó que la reconciliación existente cubre eventos
firmados, idempotencia, monotonicidad y no reenvío. RPI-004 está completo; los casos de uso consumen
`Mailer` y eventos internos, con Laravel Mail y Resend/Svix en adaptadores de infraestructura.

## Próximo paso

No queda trabajo local. No se ejecutó un smoke con Resend ni con un proveedor alternativo; requiere
credenciales aprobadas y destinatarios controlados.