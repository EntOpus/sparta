CREATE TABLE spare_part_compatibility (
    id                   UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    spare_part_id        UUID NOT NULL REFERENCES spare_parts(id) ON DELETE CASCADE,
    model_id             UUID NOT NULL REFERENCES models(id) ON DELETE CASCADE,
    applicable_revisions TEXT[],
    notes                TEXT,
    created_at           TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at           TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (spare_part_id, model_id)
);

CREATE INDEX idx_compatibility_spare_part ON spare_part_compatibility (spare_part_id);
CREATE INDEX idx_compatibility_model ON spare_part_compatibility (model_id);

CREATE TRIGGER update_compatibility_updated_at
    BEFORE UPDATE ON spare_part_compatibility
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
