CREATE TABLE sync_status (
    id             UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    system_name    VARCHAR(255) NOT NULL UNIQUE,
    status         VARCHAR(50) NOT NULL DEFAULT 'pending'
                   CHECK (status IN ('pending', 'in_progress', 'success', 'failed', 'partial_success')),
    last_sync_at   TIMESTAMPTZ,
    error_message  TEXT,
    records_synced INTEGER NOT NULL DEFAULT 0,
    records_failed INTEGER NOT NULL DEFAULT 0,
    created_at     TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at     TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_sync_status_system_name ON sync_status (system_name);
CREATE INDEX idx_sync_status_last_sync ON sync_status (last_sync_at);

CREATE TRIGGER update_sync_status_updated_at
    BEFORE UPDATE ON sync_status
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
