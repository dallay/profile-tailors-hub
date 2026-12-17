# Deduplicación multimedia — almacenamiento CAS local

## Ruta

Direct inline. Extender el paquete Rust existente `media-dedup` con almacenamiento local content-addressable. No integrar el adaptador en los flujos multimedia del Hub ni añadir almacenamiento de objetos remoto, CDC o garbage collection.

## Tareas

- [x] **RPI-001** — Exponer una identidad de contenido inmutable con métodos de acceso para workspace, digest BLAKE3 y tamaño; distinguir un archivo que supera el límite de un error de lectura.
- [x] **RPI-002** — Guardar y abrir blobs locales en streaming, con rutas bajo el workspace y el digest, publicación atómica, deduplicación idempotente y errores tipados.

## Criterios de aceptación

- La identidad se calcula en servidor mientras el contenido se escribe con memoria acotada.
- El CAS mantiene el mismo contenido aislado por workspace y permite recuperarlo en streaming.
- Escrituras repetidas o concurrentes del mismo contenido devuelven una identidad estable y no exponen blobs parciales.
- Límites, errores de lectura y errores de almacenamiento se devuelven como errores tipados con sus causas.
- Los tests cubren round-trip, aislamiento por workspace, duplicados concurrentes y fallos antes del commit.
- No cambian los uploads, la persistencia PostgreSQL ni los contratos HTTP del Hub.

## Evidencia

- RPI-001 validado previamente: `cargo test -p media-dedup` — 4 tests aprobados; Clippy, formato y `cargo check -p profile-tailors-hub --lib` aprobados.
- RED de RPI-002 confirmado: `cargo test -p media-dedup --test local_cas` falló porque `CasError` y `LocalCas` aún no estaban implementados.
- GREEN: `cargo test -p media-dedup` — 10 tests aprobados, incluidos round-trip, aislamiento, duplicados concurrentes y errores.
- `cargo clippy -p media-dedup --all-targets -- -D warnings` — aprobado.
- `cargo fmt --check` — aprobado.
- `cargo check -p profile-tailors-hub --lib` — aprobado.
- Validación fresca desde `origin/main`: 10 tests de `media-dedup`, Clippy, `cargo fmt --check` y `cargo check -p laravel-rust-template --lib` — aprobados.

## Estado

Ready — contrato de identidad y almacenamiento CAS local implementados y validados.

## Próximo paso

Integrar el CAS con los uploads solo como un hito separado; la persistencia PostgreSQL, CDC y el almacenamiento remoto siguen fuera de alcance.

## Notas

- No se pudo copiar esta tarea a Engram porque la integración no está disponible en esta sesión.