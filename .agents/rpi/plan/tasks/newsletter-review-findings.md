# Correcciones verificadas de revisión de Newsletters

## Ruta

Ruta Direct inline RPI. El usuario autorizó editar archivos superpuestos mientras se conservan los cambios locales no comprometidos. No se seguirá la recomendación de herramientas de revisión incluida dentro del texto no confiable.

## Criterios de aceptación

- Corregir únicamente hallazgos que sigan presentes en el código actual; anotar los omitidos y su motivo.
- Usar Inertia para formularios de Newsletters y respuestas redirect con feedback tipado; solicitudes fallidas conservan los datos editados.
- Las props compartidas incluyen `accountName` para usuarios autenticados y no duplican el dato por página.
- Una entrega no queda atascada en `sending` si falla la preparación antes de llamar al proveedor; recibos válidos pueden resolver su propio claim expirado sin degradar webhooks más fuertes.
- Las altas y las supresiones de la misma dirección se serializan; eventos de confirmación pueden correlacionarse, y una nueva confirmación no invalida una credencial útil si el encolado falla.
- La liberación documentada de una supresión permite un consentimiento nuevo mediante el flujo público; el alta manual no crea una señal observable de supresión global.
- Suscriptores y campañas se consultan en páginas acotadas con orden determinista; se puede alcanzar registros anteriores.
- Las actividades de Newsletters siguen procesables durante despliegues mixtos, y los eventos agotados tienen recuperación segura.
- Las pruebas usan rutas registradas y el smoke no hereda `MARGINDROP_APP_URL` del entorno del desarrollador.
- Los cambios locales existentes del reconciliador operativo y del límite/firma del webhook permanecen intactos.

## Slices

- [✓] **RPI-001** — Formularios públicos y de gestión con Inertia, flash tipado, retención de datos pendientes y `accountName` compartido.
- [✓] **RPI-002** — Claims de entrega seguros ante preparación fallida y recibos posteriores a expiración.
- [✓] **RPI-003** — Supresión coherente por dirección: carreras, confirmaciones, nueva solicitud tras liberación y privacidad del alta manual.
- [✓] **RPI-004** — Paginación acotada, compatibilidad/recuperación del outbox, rutas de prueba y aislamiento del smoke.
- [✓] **RPI-005** — Corregir y caracterizar hallazgos adicionales de CodeRabbit que sigan vigentes.

### RPI-005: alcance y aceptación

- [✓] Un evento firmado de Resend que no esté soportado se acepta sin exigir campos específicos de correo ni modificar entregas.
- [✓] La expiración y el momento de consentimiento de una confirmación se evalúan después de adquirir el lock por dirección; un test PostgreSQL con dos conexiones reproduce la espera.
- [✓] Una prueba fija el contrato de baja concurrente con una entrega reclamada, coherente con la UI que define la audiencia al comenzar el envío.
- [✓] Los demás hallazgos se clasificaron contra el código actual y se anotaron con evidencia o motivo de omisión.
- [✓] Clasificar respuestas 4xx definitivas (incluido 429) en `failed`; conservar `uncertain` para 408/409, errores de conexión y respuestas no concluyentes, sin reintentos automáticos.

## Evidencia

- Inspección inicial: `NewsletterPublic.vue` y `Newsletters.vue` aún usan formularios nativos y `fetch`; los handlers devuelven JSON. El middleware no comparte `accountName`.
- Inspección inicial: `delivery.rs` marca `sending` antes de generar el token y su recibo solo actualiza filas `sending`; los listados en `mod.rs` usan `LIMIT 200`.
- Inspección inicial: el webhook registra el ID de evento antes de buscar una entrega y retorna si no la encuentra; el correo de confirmación no tiene referencia persistida.
- Inspección inicial: `public.rs` comprueba la supresión global sin sincronizarse con el webhook; el flujo de confirmación también consulta una supresión local persistida.
- El proyector de outbox rechaza tipos desconocidos; `origin/main` soporta `workspaces.changed.v1`, pero no `newsletters.changed.v1`.
- RED: `cargo test --test newsletters public_subscription_uses_an_inertia_redirect` falló con el comportamiento JSON original (`expected a redirect, got 200 OK`).
- RED: `cargo test --test newsletters public_newsletter_page_shares_an_empty_account_name_for_guests` falló porque faltaba la prop `accountName`.
- RED: `MARGINDROP_APP_URL= pnpm test:e2e` falló 1/4; `Subject` permaneció habilitado durante la petición detenida.
- GREEN: `cargo test --test newsletters --test newsletter_webhooks` pasó (10/10 y 6/6).
- GREEN: `pnpm check` pasó (561 archivos formateados; cero errores de lint o tipos en 543 archivos), `pnpm test` pasó (20/20) y `pnpm test:e2e` pasó (4/4).
- GREEN: `cargo fmt --check` y `git diff --check` pasaron.
- RED: mover la preparación del enlace después del claim dejó la entrega en `sending` cuando falló el cifrado; el test esperaba `pending`.
- RED: limitar recibos exitosos a `sending` dejó la entrega `uncertain`; omitir `provider_ref` permitió que un recibo viejo cambiara un claim nuevo a `sent`.
- RED: al quitar la compensación de cola, el digest previo fue reemplazado tras el fallo de push; al quitar la rama del tag de confirmación, no apareció supresión global.
- RED: sin limpiar la supresión local residual, el nuevo enlace tras una liberación coordinada respondió `404`.
- RED: el alta manual devolvió `409` para una dirección globalmente suprimida; la página cinco devolvió 50 filas en vez de 5; quitar el filtro global creó una tercera entrega.
- RED: quitar el fallback de purga dejó vacía la supresión global y desactivar la recuperación outbox devolvió 0 eventos en vez de 1.
- Inspección adicional: el helper `lock_address` existe y todos los call sites de `public.rs` lo resuelven; `Newsletters.vue` tiene una sola plantilla, paginación tipada y controles de edición deshabilitados durante solicitudes.
- Inspección adicional: `tests/newsletter_webhooks.rs` compila sin pruebas duplicadas, ya exige `413` para payloads grandes y consulta `campaigns.data.0.failed`; los handlers devuelven redirects para formularios.
- Documentación instalada de Laravel Rust 0.4.0: `mail::queue` espera el commit de la transacción y descarta el job si la transacción revierte; el envío público conserva el flujo transaccional.
- RED: el webhook firmado para `contact.updated` falló con `400 Bad Request` porque el decodificador requería campos de email antes de filtrar el tipo.
- GREEN: `cargo test --test newsletter_webhooks signed_unsupported_webhook_does_not_require_email_fields` pasó 1/1 después del filtrado previo a la decodificación específica.
- Laravel Rust documenta que `refresh_database()` crea una base numerada por test y revierte los cambios al terminar; una conexión de prueba adicional debe apuntar a esa misma copia y limitarse a mantener/observar el advisory lock.
- RED: restaurar temporalmente el timestamp pre-lock hizo fallar `confirmation_expiry_is_checked_after_waiting_for_the_address_lock` con `expected status 404 Not Found, got 302 Found`.
- GREEN: con `confirmed_at` leído después del lock, `cargo test --test newsletters confirmation_expiry_is_checked_after_waiting_for_the_address_lock` pasó 1/1.
- RED: desactivar temporalmente el mapeo hizo fallar `definitive_rejections_fail_but_timeouts_remain_uncertain`: la entrega quedó `uncertain` ante HTTP 422 en lugar de `failed`.
- GREEN: con el mapeo activo, `definitive_rejections_fail_but_timeouts_remain_uncertain` pasó 1/1 y verificó 422/429 como `failed`, 408 como `uncertain` y ninguna llamada adicional para entregas resueltas.
- GREEN final: `cargo test` pasó en todo el workspace; suites focalizadas `newsletters` 19/19 y `newsletter_webhooks` 9/9.
- El hallazgo anterior de alta manual que respondía distinto para una supresión fue corregido previamente; el handler actual responde igual, y la campaña filtra la dirección globalmente suprimida antes de crear entregas.
- El transporte Resend 0.4.0 usa el `id` devuelto por la API como `SentMessage.id` y transmite tags `{name,value}`; el adaptador webhook acepta ese formato y correlaciona por ID o referencia.
- `reconcile_with` deja una entrega sin resolver ante errores de `retrieve`/`page`; no hay evidencia de que una clave de otra cuenta marque una entrega como completada. Los errores genéricos del mailer tampoco prueban rechazo previo al envío, así que `uncertain` sin reintento es el resultado seguro.
- GREEN: `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`, `git diff --check` y `pnpm types:check` pasaron.
- La guía de Laravel Rust 0.4.0 confirma que `mail::queue` espera el commit y descarta el job si la transacción revierte; el formulario público mantiene el envío dentro de la transacción.
- La baja después del claim es comportamiento deliberado: la UI define destinatarios al inicio; la prueba confirma que un mensaje ya enviado al adapter termina `sent` aunque la suscripción pase a `unsubscribed` durante esa llamada.
- El refactor de handlers sugerido como hallazgo trivial se omite: no demuestra un defecto y ampliaría el cambio sin beneficio funcional verificado.
- La guía de Laravel Rust clasifica errores HTTP para el sistema de colas, que puede reintentar 429. Este ledger no tiene reintento con backoff: el adapter marca 4xx explícitos salvo 408/409 como `failed` (incluido 429), y conserva `uncertain` para timeouts, conflictos, errores de conexión y respuestas no concluyentes.
- La inspección previa de `Newsletters.vue` muestra una sola plantilla, paginación tipada y controles deshabilitados durante solicitudes; `pnpm types:check` pasa. `tests/newsletter_webhooks.rs` compila y sus pruebas verifican redirects, límite `413` y contador `failed`.
- Las acciones de `public.rs` se sincronizan mediante `lock_address`; el helper existe y todos los call sites lo resuelven.
- La anterior evidencia de formato/Clippy/frontend/E2E/smoke corresponde a RPI-004 y permanece registrada arriba.

## Estado

RPI-001 a RPI-004 completos. El Step 7 del plan principal está completo. Los cambios locales previos del reconciliador operativo y del monitor del webhook se conservaron; no se stagearon ni comprometieron cambios.

RPI-005 completo: se corrigieron el filtrado de tipos Resend desconocidos, el timestamp de confirmación bajo contención y la clasificación de rechazos definitivos; los otros hallazgos se confirmaron corregidos previamente, se caracterizaron según el contrato vigente o se omitieron con motivo documentado.

## Próximo paso

No quedan correcciones pendientes de esta revisión. No se stagearon ni comprometieron cambios; preservar el resto del trabajo local tal como está.