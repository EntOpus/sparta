CREATE TABLE bundle_components (
    id            UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    bundle_id     UUID NOT NULL REFERENCES spare_parts(id) ON DELETE CASCADE,
    component_id  UUID NOT NULL REFERENCES spare_parts(id) ON DELETE CASCADE,
    quantity      INTEGER NOT NULL DEFAULT 1 CHECK (quantity > 0),
    is_optional   BOOLEAN NOT NULL DEFAULT FALSE,
    notes         TEXT,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (bundle_id, component_id),
    CHECK (bundle_id != component_id)
);

-- Circular dependency check trigger (up to 100 levels deep)
CREATE OR REPLACE FUNCTION check_bundle_circular_dependency()
RETURNS TRIGGER AS $$
BEGIN
    IF EXISTS (
        WITH RECURSIVE component_tree AS (
            SELECT component_id, bundle_id, 1 AS depth
            FROM bundle_components
            WHERE bundle_id = NEW.component_id
            UNION ALL
            SELECT bc.component_id, bc.bundle_id, ct.depth + 1
            FROM bundle_components bc
            JOIN component_tree ct ON bc.bundle_id = ct.component_id
            WHERE ct.depth < 100
        )
        SELECT 1 FROM component_tree WHERE component_id = NEW.bundle_id
    ) THEN
        RAISE EXCEPTION 'Circular dependency detected: component % would create a cycle with bundle %',
            NEW.component_id, NEW.bundle_id;
    END IF;
    RETURN NEW;
END;
$$ LANGUAGE 'plpgsql';

CREATE TRIGGER check_circular_dependency
    BEFORE INSERT OR UPDATE ON bundle_components
    FOR EACH ROW EXECUTE FUNCTION check_bundle_circular_dependency();

CREATE INDEX idx_bundle_components_bundle ON bundle_components (bundle_id);
CREATE INDEX idx_bundle_components_component ON bundle_components (component_id);

CREATE TRIGGER update_bundle_components_updated_at
    BEFORE UPDATE ON bundle_components
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
