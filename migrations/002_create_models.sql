CREATE TABLE models (
    id           UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name         VARCHAR(255) NOT NULL,
    manufacturer VARCHAR(255) NOT NULL,
    revision     INTEGER,
    category     VARCHAR(100),
    metadata     JSONB NOT NULL DEFAULT '{}',
    created_at   TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at   TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_models_name_trgm ON models USING gin (name gin_trgm_ops);
CREATE INDEX idx_models_manufacturer ON models (manufacturer);
CREATE INDEX idx_models_category ON models (category);

CREATE TRIGGER update_models_updated_at
    BEFORE UPDATE ON models
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
