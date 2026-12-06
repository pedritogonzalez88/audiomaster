# Fase 3 — automatización: scheduler, rotación y tráfico

Estado: **en progreso** (primer incremento).

## Incremento 1 — modelo y runtime del scheduler

- `domain/src/scheduler.rs`: `ScheduleEventKind` (At/Recurring/Dtmf/Manual/Api),
  `ScheduleActionKind`, `ScheduleStatus` (Scheduled/Armed/Fired/Done/Missed/Skipped),
  `ScheduleEvent`, `Recurrence`, `Daypart` con validaciones y tests.
- `application/src/scheduler.rs`: `SchedulerRuntime` con `evaluate(now_ms)` que arma
  eventos en la ventana de lookahead (30 s), dispara los vencidos, marca
  `Missed` y permite `mark_done`. Tests de firing, arming, missed, idempotencia
  y done.

## Pendiente para cerrar Fase 3

1. Persistencia: repositorio SQLite para schedule_events/actions + runner.
2. Motor de rotación: filtros, cuotas, pesos, separación, anti-repetición.
3. Generador de playlists por plantilla.
4. Tráfico: campañas, spots, vigencia, compilación de tandas, `ad_airings`.
5. HTH, modo AUTO/ASISTIDO, recuperación, UI de calendario, reportes.

## Incremento 2 — persistencia y runtime del scheduler

- Migración `0002_scheduler.sql`: columnas `status` y `end_utc_ms` + índices.
- `application::SchedulerRepository` (insert/list/update_status).
- `infra-db`: implementación SQLite (evento + `schedule_actions`, payload JSON).
- Shell: carga eventos al arrancar, evalúa cada 500 ms en el ticker, encola los
  assets disparados y marca `Done` en DB/runtime.
- IPC: `schedule_list`, `schedule_create`.
- UI: tipos + `api.scheduleList/scheduleCreate` + mock (panel de calendario
  pendiente).

## Incremento 3 — motor de rotación

- `application/src/rotation.rs`: `RotationRule` (categorías, rango de BPM, peso,
  separación, máximo por hora) y `RotationEngine` con selección ponderada
  determinista (LCG con semilla), exclusión por separación y tope horario.
- Tests: filtros, separación, max/hora, sin elegibles y determinismo con semilla.

## Incremento 4 — tráfico (campañas y compilación de tandas)

- `domain/src/traffic.rs`: `AdCampaign` (vigencia, prioridad, topes hora/día) y
  `AdSpot`.
- `application/src/traffic.rs`: `TrafficPlanner::compile_break` (campañas
  elegibles, topes, prioridad, máximo de spots) + tests.

## Incremento 5 — generador de playlists por plantilla

- `domain/src/template.rs`: `SlotKind`, `TemplateSlot` (music/jingle/ad/generated)
  y `PlaylistTemplate`.
- `application/src/template.rs`: `TemplateGenerator::generate` materializa los
  slots con el motor de rotación, evita duplicados dentro de la plantilla y
  reporta los segmentos generados.

## Validación

- `cargo test --workspace`: 78 tests, 0 fallos.
- `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all --check`: OK.
- `npm run typecheck`, `npm run lint`, `npm run format:check`, `npm run build`: OK.