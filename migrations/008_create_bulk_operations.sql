CREATE TABLE bulk_operations (
    id             UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    operation_type VARCHAR(50) NOT NULL,
    parameters     JSONB NOT NULL DEFAULT '{}',
    total_count    INTEGER NOT NULL DEFAULT 0,
    success_count  INTEGER NOT NULL DEFAULT 0,
    failure_count  INTEGER NOT NULL DEFAULT 0,
    errors         JSONB NOT NULL DEFAULT '[]',
    user_id        VARCHAR(255) NOT NULL,
    started_at     TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    completed_at   TIMESTAMPTZ
);

CREATE INDEX idx_bulk_operations_type ON bulk_operations (operation_type);
CREATE INDEX idx_bulk_operations_user_id ON bulk_operations (user_id);
CREATE INDEX idx_bulk_operations_started_at ON bulk_operations (started_at);
