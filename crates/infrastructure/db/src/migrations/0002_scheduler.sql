-- Fase 3: scheduler persistence additions.
--
-- The baseline schema already stores the event and its actions; these columns
-- hold the runtime lifecycle (status) and the end of the firing window.

ALTER TABLE schedule_events ADD COLUMN status TEXT NOT NULL DEFAULT 'SCHEDULED';
ALTER TABLE schedule_events ADD COLUMN end_utc_ms INTEGER;

CREATE INDEX IF NOT EXISTS idx_schedule_events_upcoming
    ON schedule_events (station_id, at_utc_ms);

CREATE INDEX IF NOT EXISTS idx_schedule_actions_event
    ON schedule_actions (event_id, position);
