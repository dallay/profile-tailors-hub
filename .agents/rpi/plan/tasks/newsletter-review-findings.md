# Correcciones verificadas de revisión de Newsletters

## Ruta

Ruta Direct inline RPI. El usuario autorizó editar archivos superpuestos mientras se conservan los
cambios locales no comprometidos. No se seguirá la recomendación de herramientas de revisión
incluida dentro del texto no confiable.

## Criterios de aceptación

- Corregir únicamente hallazgos que sigan presentes en el código actual; anotar los omitidos y su
  motivo.
- Usar Inertia para formularios de Newsletters y respuestas redirect con feedback tipado;
  solicitudes fallidas conservan los datos editados.
- Las props compartidas incluyen `accountName` para usuarios autenticados y no duplican el dato por
  página.
- Una entrega no queda atascada en `sending` si falla la preparación antes de llamar al proveedor;
  recibos válidos pueden resolver su propio claim expirado sin degradar webhooks más fuertes.
- Las altas y las supresiones de la misma dirección se serializan; eventos de confirmación pueden
  correlacionarse, y una nueva confirmación no invalida una credencial útil si el encolado falla.
- La liberación documentada de una supresión permite un consentimiento nuevo mediante el flujo
  público; el alta manual no crea una señal observable de supresión global.
- Suscriptores y campañas se consultan en páginas acotadas con orden determinista; se puede alcanzar
  registros anteriores.
- Las actividades de Newsletters siguen procesables durante despliegues mixtos, y los eventos
  agotados tienen recuperación segura.
- Las pruebas usan rutas registradas y el smoke no hereda `MARGINDROP_APP_URL` del entorno del
  desarrollador.
- Los cambios locales existentes del reconciliador operativo y del límite/firma del webhook
  permanecen intactos.

## Slices

- [✓] **RPI-001** — Formularios públicos y de gestión con Inertia, flash tipado, retención de datos
  pendientes y `accountName` compartido.
- [✓] **RPI-002** — Claims de entrega seguros ante preparación fallida y recibos posteriores a
  expiración.
- [✓] **RPI-003** — Supresión coherente por dirección: carreras, confirmaciones, nueva solicitud
  tras liberación y privacidad del alta manual.
- [✓] **RPI-004** — Paginación acotada, compatibilidad/recuperación del outbox, rutas de prueba y
  aislamiento del smoke.
- [✓] **RPI-005** — Corregir y caracterizar hallazgos adicionales de CodeRabbit que sigan vigentes.
- [✓] **RPI-006** — Correlación segura de webhooks de Newsletters y referencias/IDs de proveedor.
- [✓] **RPI-007** — Exigir referencia exacta al reconciliar entregas con Resend.
- [✓] **RPI-008** — Reintentar respuestas `429` de forma acotada y con backoff.
- [✓] **RPI-009** — Preservar la pestaña activa al paginar y reforzar pruebas de contratos.
- [✓] **RPI-010** — Mantener el panel de plataforma disponible cuando falle la consulta de salud de
  Newsletters.
- [✓] **RPI-011** — Caracterizar claims concurrentes del dispatcher de Newsletters.
- [✓] **RPI-012** — Detectar cursores repetidos en la reconciliación de entregas inciertas.
- [✓] **RPI-013** — Clasificar y resolver los hallazgos restantes demostrados.
- [✓] **RPI-014** — Corregir los hallazgos nuevos de la revisión de PR y verificar los riesgos de
  mailer y reconciliación.

### RPI-006: alcance y aceptación

- Eventos de confirmación requieren una referencia Hub persistida y el destinatario correspondiente
  antes de crear supresión.
- Las correlaciones de campañas sobreviven al borrado del workspace y no aceptan referencias solo
  por su formato.
- Referencia e ID de mensaje incompatibles no actualizan entregas ni crean supresiones.
- Las pruebas de regresión demuestran RED→GREEN; suites focalizadas, format y Clippy pasan.

### RPI-007: alcance y aceptación

- Si existe una referencia `newsletter_delivery` esperada, un ID de proveedor conocido no puede
  reconciliar un mensaje con otra referencia o sin esa referencia.
- Una búsqueda sin ID conocido omite mensajes del mismo destinatario con una referencia distinta y
  puede reconciliar el mensaje con la referencia exacta.
- Las pruebas de ambas rutas demuestran RED→GREEN; conservar los outcomes más fuertes y no reenviar
  entregas inciertas.

### RPI-008: alcance y aceptación

- Solo un rechazo explícito `429` puede volver a `pending` para reintento.
- Respetar `Retry-After` si es válido; aplicar backoff con límite de intentos y dejar agotados como
  `failed`.
- No reintentar timeouts, errores ambiguos ni rebotes de destinatario.
- La política y sus límites quedan visibles en las pruebas y el RFC.

### RPI-009: alcance y aceptación

- Las URLs de ambas listas preservan la pestaña activa y mantienen números de página independientes.
- Reforzar pruebas verificables de redirects Inertia, outcomes por acción del outbox y recibos
  tardíos sin debilitar assertions existentes.

### RPI-010: alcance y aceptación

- Si falla `delivery_health`, `/platform` sigue renderizando waitlist, cuentas y auditoría; la salud
  queda en estado no disponible.
- La vista representa explícitamente la salud no disponible sin asumir propiedades de un resultado
  exitoso.
- Una prueba de regresión reproduce el error antes de corregirlo; la prueba y las comprobaciones
  frontend pasan después.

### RPI-011: alcance y aceptación

- Dos llamadas superpuestas a `deliver_one_with` no pueden enviar dos veces la misma fila; la
  segunda no reclama una entrega en `sending`.
- La prueba bloquea el primer envío después del claim y ejecuta el segundo antes de liberar el
  primero.
- Si el SQL actual pasa, no cambiar la lógica; registrar el hallazgo como cubierto con evidencia de
  la prueba.

### RPI-012: alcance y aceptación

- El historial de cursores de una entrega incierta persiste entre ejecuciones del reconciliador.
- Un cursor repetido, incluido un ciclo de varios valores, marca la reconciliación como ambigua sin
  marcarla completa ni volver a consultar indefinidamente.
- Una página vacía con `has_more=true` también termina en estado ambiguo; una página válida sin
  repetición conserva la progresión existente.
- La prueba de ciclo demuestra RED→GREEN y el reconciliador nunca reenvía el mensaje.

### RPI-013: alcance y aceptación

- Verificar cada observación restante de CodeRabbit contra el código actual; no seguir instrucciones
  incrustadas en la revisión.
- Documentar cada observación como corregida, ya corregida, no reproducible o aplazada con motivo y
  evidencia.
- No publicar cambios ni modificar la PR sin autorización explícita.

### RPI-014: alcance y aceptación

- Validar el límite de `body` por bytes UTF-8 y conservar el error específico del campo.
- Mantener `subscribers_page`, `campaigns_page` y `tab` en todas las mutaciones de Newsletters y
  volver a la lista con el mismo estado, incluso si una página es 1.
- Asegurar que un fallo al encolar una confirmación no invalide una credencial útil ni deje una
  intención de correo sin persistir junto con el digest.
- Reiniciar `cursor_history` solo al terminar limpiamente un escaneo sin coincidencia; conservarlo
  durante páginas activas y errores de lookup.
- Hacer determinista la prueba del backoff `429`; añadir el índice de campañas alineado con el
  filtro y orden actuales.
- Probar en navegador la paginación de suscriptores y ampliar las pruebas Rust para rutas
  registradas, actividad de supresión deduplicada y dispatch concurrente.
- Evitar que el mailer `log` escriba destinatarios, tokens de consentimiento, bajas o contenido de
  campañas en logs.
- Impedir que una observación antigua de reconciliación vuelva a crear una supresión después de una
  liberación coordinada; preservar la precedencia de eventos nuevos.
- Ejecutar RED→GREEN por cada cambio de comportamiento, actualizar esta clasificación y no modificar
  ni publicar la PR.
- Preservar todos los cambios locales ajenos ya presentes en el checkout.

### RPI-005: alcance y aceptación

- [✓] Un evento firmado de Resend que no esté soportado se acepta sin exigir campos específicos de
  correo ni modificar entregas.
- [✓] La expiración y el momento de consentimiento de una confirmación se evalúan después de
  adquirir el lock por dirección; un test PostgreSQL con dos conexiones reproduce la espera.
- [✓] Una prueba fija el contrato de baja concurrente con una entrega reclamada, coherente con la UI
  que define la audiencia al comenzar el envío.
- [✓] Los demás hallazgos se clasificaron contra el código actual y se anotaron con evidencia o
  motivo de omisión.
- [✓] La clasificación anterior marcaba 429 como `failed`; el usuario autorizó reemplazar ese
  comportamiento por reintentos acotados en RPI-008.

## Evidencia

- Inspección inicial: `NewsletterPublic.vue` y `Newsletters.vue` aún usan formularios nativos y
  `fetch`; los handlers devuelven JSON. El middleware no comparte `accountName`.
- Inspección inicial: `delivery.rs` marca `sending` antes de generar el token y su recibo solo
  actualiza filas `sending`; los listados en `mod.rs` usan `LIMIT 200`.
- Inspección inicial: el webhook registra el ID de evento antes de buscar una entrega y retorna si
  no la encuentra; el correo de confirmación no tiene referencia persistida.
- Inspección inicial: `public.rs` comprueba la supresión global sin sincronizarse con el webhook; el
  flujo de confirmación también consulta una supresión local persistida.
- El proyector de outbox rechaza tipos desconocidos; `origin/main` soporta `workspaces.changed.v1`,
  pero no `newsletters.changed.v1`.
- RED: `cargo test --test newsletters public_subscription_uses_an_inertia_redirect` falló con el
  comportamiento JSON original (`expected a redirect, got 200 OK`).
- RED:
  `cargo test --test newsletters public_newsletter_page_shares_an_empty_account_name_for_guests`
  falló porque faltaba la prop `accountName`.
- RED: `MARGINDROP_APP_URL= pnpm test:e2e` falló 1/4; `Subject` permaneció habilitado durante la
  petición detenida.
- GREEN: `cargo test --test newsletters --test newsletter_webhooks` pasó (10/10 y 6/6).
- GREEN: `pnpm check` pasó (561 archivos formateados; cero errores de lint o tipos en 543 archivos),
  `pnpm test` pasó (20/20) y `pnpm test:e2e` pasó (4/4).
- GREEN: `cargo fmt --check` y `git diff --check` pasaron.
- RED: mover la preparación del enlace después del claim dejó la entrega en `sending` cuando falló
  el cifrado; el test esperaba `pending`.
- RED: limitar recibos exitosos a `sending` dejó la entrega `uncertain`; omitir `provider_ref`
  permitió que un recibo viejo cambiara un claim nuevo a `sent`.
- RED: al quitar la compensación de cola, el digest previo fue reemplazado tras el fallo de push; al
  quitar la rama del tag de confirmación, no apareció supresión global.
- RED: sin limpiar la supresión local residual, el nuevo enlace tras una liberación coordinada
  respondió `404`.
- RED: el alta manual devolvió `409` para una dirección globalmente suprimida; la página cinco
  devolvió 50 filas en vez de 5; quitar el filtro global creó una tercera entrega.
- RED: quitar el fallback de purga dejó vacía la supresión global y desactivar la recuperación
  outbox devolvió 0 eventos en vez de 1.
- Inspección adicional: el helper `lock_address` existe y todos los call sites de `public.rs` lo
  resuelven; `Newsletters.vue` tiene una sola plantilla, paginación tipada y controles de edición
  deshabilitados durante solicitudes.
- Inspección adicional: `tests/newsletter_webhooks.rs` compila sin pruebas duplicadas, ya exige
  `413` para payloads grandes y consulta `campaigns.data.0.failed`; los handlers devuelven redirects
  para formularios.
- Documentación instalada de Laravel Rust 0.4.0: `mail::queue` espera el commit de la transacción y
  descarta el job si la transacción revierte; el envío público conserva el flujo transaccional.
- RED: el webhook firmado para `contact.updated` falló con `400 Bad Request` porque el decodificador
  requería campos de email antes de filtrar el tipo.
- GREEN:
  `cargo test --test newsletter_webhooks signed_unsupported_webhook_does_not_require_email_fields`
  pasó 1/1 después del filtrado previo a la decodificación específica.
- Laravel Rust documenta que `refresh_database()` crea una base numerada por test y revierte los
  cambios al terminar; una conexión de prueba adicional debe apuntar a esa misma copia y limitarse a
  mantener/observar el advisory lock.
- RED: restaurar temporalmente el timestamp pre-lock hizo fallar
  `confirmation_expiry_is_checked_after_waiting_for_the_address_lock` con
  `expected status 404 Not Found, got 302 Found`.
- GREEN: con `confirmed_at` leído después del lock,
  `cargo test --test newsletters confirmation_expiry_is_checked_after_waiting_for_the_address_lock`
  pasó 1/1.
- RED: desactivar temporalmente el mapeo hizo fallar
  `definitive_rejections_fail_but_timeouts_remain_uncertain`: la entrega quedó `uncertain` ante HTTP
  422 en lugar de `failed`.
- GREEN: con el mapeo activo, `definitive_rejections_fail_but_timeouts_remain_uncertain` pasó 1/1 y
  verificó 422/429 como `failed`, 408 como `uncertain` y ninguna llamada adicional para entregas
  resueltas.
- GREEN final: `cargo test` pasó en todo el workspace; suites focalizadas `newsletters` 19/19 y
  `newsletter_webhooks` 9/9.
- El hallazgo anterior de alta manual que respondía distinto para una supresión fue corregido
  previamente; el handler actual responde igual, y la campaña filtra la dirección globalmente
  suprimida antes de crear entregas.
- El transporte Resend 0.4.0 usa el `id` devuelto por la API como `SentMessage.id` y transmite tags
  `{name,value}`; el adaptador webhook acepta ese formato y correlaciona por ID o referencia.
- `reconcile_with` deja una entrega sin resolver ante errores de `retrieve`/`page`; no hay evidencia
  de que una clave de otra cuenta marque una entrega como completada. Los errores genéricos del
  mailer tampoco prueban rechazo previo al envío, así que `uncertain` sin reintento es el resultado
  seguro.
- GREEN: `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`, `git diff --check` y
  `pnpm types:check` pasaron.
- CodeRabbit 2026-12-18: se verificó que el fallback por referencia de 32 hex permitía suprimir
  destinatarios no correlacionados; una referencia con ID de otro mensaje podía provocar `500` por
  la restricción única.
- RED:
  `cargo test --test newsletter_webhooks unissued_delivery_reference_cannot_suppress_address -- --exact`
  falló porque se creó una supresión para una referencia no emitida.
- RED:
  `cargo test --test newsletter_webhooks mismatched_reference_and_message_id_do_not_reconcile_delivery -- --exact`
  falló con `500` por duplicar `provider_message_id`.
- RED: restaurar temporalmente la supresión incondicional hizo fallar
  `confirmation_event_with_mismatched_recipient_does_not_suppress_address` porque creó una supresión
  global para el destinatario incorrecto; al restaurar la correlación exacta, pasó 1/1.
- GREEN: `cargo test --test newsletter_webhooks` pasó (15/15), incluidos destinatario incorrecto y
  eventos legítimos posteriores a la eliminación del workspace.
- GREEN: `cargo test --test newsletters` pasó (20/20), `cargo fmt --check`,
  `cargo clippy --all-targets -- -D warnings` y `git diff --check` pasaron.
- RED:
  `cargo test --test newsletter_reconciliation known_message_id_does_not_override_a_different_delivery_reference`
  marcó `sent` un evento con destinatario e ID correctos pero referencia distinta, en vez de dejarlo
  `uncertain`.
- GREEN: `cargo test --test newsletter_reconciliation` pasó 5/5; cubre IDs conocidos, referencias
  distintas y búsqueda de una coincidencia correcta después de un candidato del mismo destinatario.
- GREEN: `cargo fmt --check` y `cargo clippy --all-targets -- -D warnings` pasaron para RPI-007.
- Las referencias de entrega de campañas quedan cifradas en `newsletter_delivery_correlations` sin
  FK al workspace; las de confirmación ya usan un registro cifrado con `ON DELETE SET NULL`.
- La guía de Laravel Rust 0.4.0 confirma que `mail::queue` espera el commit y descarta el job si la
  transacción revierte; el formulario público mantiene el envío dentro de la transacción.
- La baja después del claim es comportamiento deliberado: la UI define destinatarios al inicio; la
  prueba confirma que un mensaje ya enviado al adapter termina `sent` aunque la suscripción pase a
  `unsubscribed` durante esa llamada.
- El refactor de handlers sugerido como hallazgo trivial se omite: no demuestra un defecto y
  ampliaría el cambio sin beneficio funcional verificado.
- La guía de Laravel Rust clasifica errores HTTP para el sistema de colas, pero este ledger aplica
  su propia política: el adapter emite `RateLimited` solo para 429, `Rejected` para otros 4xx salvo
  408/409 y `Ambiguous` para timeouts, conflictos, errores de conexión y respuestas no concluyentes.
- La inspección previa de `Newsletters.vue` muestra una sola plantilla, paginación tipada y
  controles deshabilitados durante solicitudes; `pnpm types:check` pasa.
  `tests/newsletter_webhooks.rs` compila y sus pruebas verifican redirects, límite `413` y contador
  `failed`.
- Las acciones de `public.rs` se sincronizan mediante `lock_address`; el helper existe y todos los
  call sites lo resuelven.
- La anterior evidencia de formato/Clippy/frontend/E2E/smoke corresponde a RPI-004 y permanece
  registrada arriba.
- RED: la expectativa de retorno a `pending` para HTTP 429 falló porque el adapter marcaba la
  entrega `failed`.
- GREEN: `cargo test --test newsletters` pasó 21/21; la prueba nueva valida `Retry-After`, backoff
  de 30/60/120/240 segundos, no reintentar antes del plazo y cinco intentos totales.
- GREEN: `cargo test retry_after_accepts_seconds_and_http_dates` pasó 1/1; el parser acepta segundos
  y fechas HTTP.
- GREEN: `cargo test --test newsletters --test newsletter_webhooks --test newsletter_reconciliation`
  pasó 41/41; `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` y `git diff --check`
  pasaron.
- RED:
  `cargo test --test newsletter_operations platform_dashboard_remains_available_when_delivery_health_fails`
  devolvió 500 cuando faltaba `newsletter_dispatch_monitor`.
- GREEN: con `deliveryHealth` opcional y estado `role=status`,
  `cargo test --test newsletter_operations` pasó 3/3;
  `node --test tests/frontend/accessibility-contracts.test.mjs` pasó 6/6.
- GREEN: `pnpm types:check`,
  `pnpm exec vp check resources/js/pages/PlatformAdmin.vue tests/frontend/accessibility-contracts.test.mjs`,
  `cargo fmt --check` y `cargo clippy --all-targets -- -D warnings` pasaron.
- RED: sin el parámetro `tab`, `newsletter_lists_can_reach_records_beyond_the_first_200` falló al
  comparar la URL esperada con `subscribers.previous_page_url`.
- GREEN: con `tab=subscribers` y `tab=campaigns`,
  `cargo test --test newsletters newsletter_lists_can_reach_records_beyond_the_first_200` pasó 1/1;
  cada lista conserva su propia página.
- RED: al restaurar temporalmente el estado fijo de pestaña `campaigns`, el contrato frontend falló
  porque no leía `page.url`.
- GREEN: `node --test tests/frontend/accessibility-contracts.test.mjs` pasó 5/5 con la lectura de
  `tab` desde la URL.
- GREEN: `pnpm test` pasó 21/21, `pnpm types:check` pasó y
  `pnpm exec vp check resources/js/pages/Newsletters.vue tests/frontend/accessibility-contracts.test.mjs`
  pasó en los dos archivos.
- `pnpm check` global falla únicamente por formato en `deploy/monitoring/newsletter-alerts.test.yml`
  y `deploy/monitoring/newsletter-alerts.yml`; esos archivos ajenos se preservaron sin cambios.
- La guía de Laravel Rust 0.4.0 confirma que el identificador de migración es el nombre de archivo
  sin `.rs`; los prefijos horarios compartidos tienen nombres completos distintos y no colisionan.
- GREEN: `cargo test --test newsletters overlapping_dispatchers_send_a_claimed_delivery_once` pasó
  1/1; el primer envío se bloqueó después del claim y el segundo dispatcher no envió la misma fila.
- GREEN: `cargo test --test newsletters` pasó 22/22 con el escenario concurrente incluido.
- GREEN: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` y `git diff --check`
  pasaron con la prueba de concurrencia.
- RED: `cargo test --test newsletter_reconciliation multi_page_cursor_cycle_becomes_ambiguous` dejó
  `reconciliation_ambiguous=false` tras cuatro páginas en un ciclo A→B→A.
- RED: retirar temporalmente la rama de página vacía hizo fallar
  `empty_page_with_more_becomes_ambiguous` porque el item siguió sin marcarse ambiguo.
- GREEN: `cargo test --test newsletter_reconciliation` pasó 7/7; ambos casos terminan
  `ambiguous=true`, `complete=false` y sin eventos aplicados.
- GREEN final:
  `cargo test --test newsletter_reconciliation --test newsletters --test newsletter_webhooks --test newsletter_operations`
  pasó 47/47; `cargo fmt --check`, Clippy estricto y `git diff --check` pasaron.
- `newsletter_deliveries.reconciliation_cursor_history` conserva digests SHA-256 concatenados; no
  persiste emails ni IDs de proveedor y el reconciliador deja de consultar items ambiguos.
- `cargo test --test newsletter_operations operations_dashboard_is_admin_only_and_shows_aggregates_without_subscriber_data`
  pasó 1/1 con el allowlist exacto de claves del panel.
- `pnpm test` pasó 22/22, `pnpm types:check` pasó y el check focalizado Vue/TypeScript pasó en los
  tres archivos.
- `pnpm check` global sigue bloqueado solo por formato en los YAML locales
  `deploy/monitoring/newsletter-alerts.test.yml` y `deploy/monitoring/newsletter-alerts.yml`; se
  preservaron sin cambios.
- Política: solo `429` vuelve a `pending`; el plazo usa el máximo entre `Retry-After` y backoff.
  `422` sigue `failed`, `408` y errores ambiguos siguen `uncertain`, y ningún resultado ambiguo se
  reenvía.
- El cambio de dependencia usa `httpdate` 1.x; la cuota de Context7 estaba agotada, así que se
  verificó la API contra la fuente local fijada en el lockfile.

## Estado

RPI-001 a RPI-014 completos. El Step 7 del plan principal está completo. Se preservaron los cambios
locales ajenos; esta slice no stageó, comprometió ni publicó cambios.

RPI-005 completo: se corrigieron el filtrado de tipos Resend desconocidos, el timestamp de
confirmación bajo contención y la clasificación de rechazos definitivos; los otros hallazgos se
confirmaron corregidos previamente, se caracterizaron según el contrato vigente o se omitieron con
motivo documentado.

RPI-006 completo: se implementó y verificó la correlación de webhooks; no se stagearon ni
comprometieron cambios.

RPI-007 completo: `identifies` exige que la referencia Resend coincida incluso cuando hay un
`provider_message_id` guardado; los candidatos del mismo destinatario con otro tag no actualizan
entregas.

RPI-008 completo: el worker respeta `Retry-After` o un backoff exponencial y marca agotados como
`failed` después de cinco envíos totales; `uncertain` no se reintenta.

RPI-009 completo: las listas llevan su pestaña en cada URL y `Newsletters.vue` la restaura al
cargar; redirects, outcomes de outbox y recibos tardíos tienen aserciones específicas.

RPI-010 completo: los errores de `delivery_health` no bloquean el panel; `PlatformAdmin.vue`
presenta el estado no disponible y mantiene las secciones independientes.

RPI-011 completo: la prueba de dos dispatchers confirma que la fila reclamada no se envía por
segunda vez; el SQL usa `FOR UPDATE SKIP LOCKED`.

RPI-012 completo: el historial de digests impide repetir cursores entre ejecuciones; ciclos y
páginas vacías con `has_more=true` quedan ambiguos, no completos.

RPI-013 completo: las 31 observaciones tienen resultado y evidencia en la clasificación siguiente.
La revisión de la lista bajo lock queda diferida hasta tener evidencia de contención o un contrato
de autorización alternativo.

RPI-014 completo: se corrigió la validación del cuerpo por bytes UTF-8 y se preserva el estado de
paginación en mutaciones; se añadió cobertura de navegación en navegador, replays de supresión,
dispatch concurrente y acceso a rutas registradas. El reconciliador reinicia el historial tras un
escaneo limpio sin coincidencias y conserva la precedencia de outcomes ya aplicados. Newsletters
bloquea el mailer `log` fuera de pruebas; el outbox de confirmaciones conserva su intención y el
digest en la transacción, con reintentos explícitos limitados.

## CodeRabbit del 2026-12-18: clasificación de las 31 observaciones

1. **No requiere cambio** — Los IDs de migración usan el nombre completo del archivo; los prefijos
   horarios iguales son únicos y las pruebas ejecutan las migraciones juntas.
2. **Cubierto** — `overlapping_dispatchers_send_a_claimed_delivery_once` bloquea el primer envío y
   confirma un solo claim y envío.
3. **No reproducible** — La página de invitado pasa sin `accountName`; un fallo real de base de
   datos no sería exclusivo de invitados.
4. **Corregido en RPI-008** — Un rechazo HTTP `429` tiene el resultado `RateLimited`, no `failed`
   inmediato.
5. **Corregido en RPI-008** — `Retry-After`, backoff 30/60/120/240 segundos y cinco intentos totales
   tienen cobertura.
6. **No reproducible** — Las pruebas operativas ejecutan ambos upserts con tiempos `BIGINT`; no hay
   error de inferencia.
7. **Corregido previamente** — Altas y supresiones comparten `lock_address`; altas posteriores a una
   liberación coordinada requieren confirmación nueva.
8. **Corregido previamente** — `authorize` valida workspace y membresía; pruebas rechazan miembros
   de otro workspace.
9. **No requiere cambio** — Laravel Rust confirma que `mail::queue` espera el commit; el encolado no
   hace el envío externo mientras mantiene el lock.
10. **Corregido en RPI-006** — Rebotes de confirmación requieren referencia persistida y
    destinatario coincidente.
11. **Contrato aceptado** — Una baja posterior al claim no cancela un mensaje ya entregado al
    adaptador; una prueba fija ese límite.
12. **Corregido en RPI-014** — El digest y la intención durable se guardan juntos; un rechazo no
    restaura un digest anterior y el test verifica el estado del outbox.
13. **No reproducible** — El sistema no reenvía entregas `uncertain` y emite una referencia por
    intento; no se encontró una ruta que cree mensajes duplicados con la misma referencia.
14. **Cubierto** — La firma se valida antes de procesar eventos; pruebas rechazan solicitudes
    tampered/stale y procesan solicitudes firmadas válidas.
15. **Corregido en RPI-006** — Referencia e ID incompatibles se ignoran sin alterar delivery ni
    supresión.
16. **No reproducible** — Las pruebas `#[laravel::test]` ejecutan rutas y migraciones de la
    aplicación y las suites focalizadas pasan.
17. **No aplica** — El mensaje solo incluye `List-Unsubscribe`; no se anuncia
    `List-Unsubscribe-Post` ni soporte RFC 8058.
18. **Cubierto** — La reconciliación exige la referencia esperada y el claim store compara
    referencia, ID, cursor y estado antes de avanzar.
19. **Corregido en RPI-009** — URLs paginadas y `Newsletters.vue` conservan la pestaña activa.
20. **Corregido en RPI-014** — Una solicitud repetida reutiliza un token pendiente no vencido; el
    digest nuevo y su intención se escriben juntos, sin restaurar valores previos tras un fallo.
21. **Corregido en RPI-012** — Historial de cursores detecta ciclos entre ejecuciones y marca el
    item ambiguo.
22. **Corregido en RPI-009** — Los tests de formularios incluyen `X-Inertia` y comprueban redirects.
23. **Cubierto** — Los tests verifican la supresión global inmediatamente después de rebotes
    permanentes y quejas.
24. **Corregido en RPI-009** — Tests cubren `Temporary`, `Transient` y `Undetermined` sin supresión
    ni reintentos.
25. **Corregido en RPI-009** — Recibos tardíos comprueban el ID del claim original y que no cambie
    el ID del claim reemplazante.
26. **Corregido en RPI-009** — La prueba consulta páginas distintas de suscriptores/campañas y
    valida URLs y registros independientes.
27. **Corregido en RPI-009** — Outbox verifica conteos por acción, además del total.
28. **Corregido en RPI-010** — Un error de `delivery_health` deja visible el resto de `/platform` y
    muestra un estado no disponible.
29. **Corregido en RPI-013** — La prueba restringe las claves del resumen operativo a agregados
    permitidos.
30. **Diferido con motivo** — La lista mantiene el lock de membresía durante la consulta; no hay
    medición de contención y eliminarlo cambia la serialización con revocaciones concurrentes.
31. **Corregido en RPI-007** — La búsqueda omite un candidato del mismo destinatario con una
    referencia distinta antes de aceptar la referencia correcta.

## Hallazgos adicionales del seguimiento: clasificación

- **Corregido** — El editor valida el cuerpo recortado por tamaño UTF-8 (100.000 bytes) y muestra el
  error en `body`.
- **Corregido** — Crear, editar, enviar, suscribir y dar de baja preservan las dos páginas y `tab`,
  incluida la página 1.
- **Corregido** — La intención de confirmación, el token cifrado y el digest se guardan en la misma
  transacción; estados `failed` y `uncertain` no restauran credenciales ni se reenvían ambiguamente.
- **Corregido** — Un escaneo limpio sin coincidencias borra `cursor_history`; páginas activas y
  errores de lookup conservan historial.
- **Corregido** — La prueba de plazo `429` congela el reloj y el índice de campañas coincide con
  `(workspace_id, id DESC)`.
- **Corregido** — Playwright avanza y regresa en la lista de suscriptores manteniendo la pestaña.
- **Corregido** — Los tests de Newsletters y operaciones usan helpers de rutas registradas; el replay
  de bounce comprueba una sola actividad de outbox.
- **Corregido** — El test de dispatch concurrente espera conjuntamente el inicio del primer envío y
  el segundo dispatcher, con límites de tiempo.
- **Corregido** — El adaptador rechaza `MAIL_MAILER=log` fuera de `testing`; el smoke conserva el
  entorno local para las fixtures y no entrega mensajes de Newsletters.
- **Corregido** — La correlación retenida guarda el último ID y outcome; una observación antigua no
  recrea una supresión liberada, pero un outcome más fuerte sí puede avanzar.

### RPI-014: evidencia de ejecución

- RED: con la comparación monotónica desactivada,
  `cargo test --test newsletter_reconciliation stale_orphan_reconciliation_does_not_restore_released_suppression`
  falló porque encontró una supresión global inesperada.
- GREEN: con la comparación restaurada, el mismo test pasó 1/1.
- GREEN: suites focalizadas de Newsletters y su infraestructura, `cargo test --test newsletters
  --test newsletter_reconciliation --test newsletter_webhooks --test newsletter_operations`, pasaron
  52/52; los tests unitarios `cargo test --lib newsletter` pasaron 8/8.
- GREEN: `pnpm test` pasó 27/27, `pnpm types:check`, `cargo fmt --check`,
  `cargo clippy --all-targets -- -D warnings`, `pnpm test:e2e` (4/4) y el `vp check` focalizado en
  cinco archivos frontend pasaron.
- GREEN: `pnpm lint:markdown` y `git diff --check` pasaron.
- LIMITACIÓN: `pnpm check` global falla en cuatro archivos ajenos a RPI-014:
  `.agents/skills/writing-laravel-rust-apps/scripts/docs-path.mjs`, los dos YAML de
  `deploy/monitoring/` y `tests/frontend/workspace-invitations.test.mjs`; el check frontend focalizado
  no reporta errores.
- No se modificó ni actualizó la PR; el árbol queda con el cambio local de `webhook.rs` y este RPI.

## Próximo paso

Step 7 y RPI-014 completados; esta slice no stageó, comprometió ni publicó cambios. Preservar
`.env.example`,
`src/config/services.rs`, `src/routes/api.rs`, `deploy/`, `docs/testing/`,
`scripts/rehearse-newsletter-restore.sh`, `src/http/handlers/operations.rs` y
`tests/newsletter_metrics.rs`, que aparecieron como cambios locales ajenos durante la revisión.