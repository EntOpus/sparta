CREATE TABLE spare_parts (
    id                    UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    part_number           VARCHAR(50) NOT NULL UNIQUE,
    name                  JSONB NOT NULL DEFAULT '{}',
    description           JSONB NOT NULL DEFAULT '{}',
    category              VARCHAR(100) NOT NULL,
    subcategory           VARCHAR(100),
    lifecycle             VARCHAR(20) NOT NULL DEFAULT 'development'
                          CHECK (lifecycle IN ('development', 'active', 'phase_out', 'obsolete', 'discontinued')),
    is_bundle             BOOLEAN NOT NULL DEFAULT FALSE,
    weight_grams          INTEGER,
    dimensions            JSONB,
    hs_code               VARCHAR(20)
                          CHECK (hs_code IS NULL OR hs_code ~ '^\d{4}(\.\d{2}(\.\d{2,4})?)?$'),
    tags                  TEXT[] NOT NULL DEFAULT '{}',
    software_requirements JSONB,
    metadata              JSONB NOT NULL DEFAULT '{}',
    created_by            VARCHAR(255) NOT NULL,
    updated_by            VARCHAR(255) NOT NULL,
    deleted_at            TIMESTAMPTZ,
    created_at            TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at            TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    search_vector         TSVECTOR
);

-- Auto-update search_vector on insert/update
CREATE OR REPLACE FUNCTION update_spare_parts_search_vector()
RETURNS TRIGGER AS $$
BEGIN
    NEW.search_vector :=
        setweight(to_tsvector('english', COALESCE(NEW.name->>'en', '')), 'A') ||
        setweight(to_tsvector('english', COALESCE(NEW.description->>'en', '')), 'B') ||
        setweight(to_tsvector('english', COALESCE(NEW.part_number, '')), 'A') ||
        setweight(to_tsvector('english', COALESCE(NEW.category, '')), 'C') ||
        setweight(to_tsvector('english', COALESCE(NEW.subcategory, '')), 'C') ||
        setweight(to_tsvector('english', COALESCE(array_to_string(NEW.tags, ' '), '')), 'C');
    RETURN NEW;
END;
$$ LANGUAGE 'plpgsql';

CREATE TRIGGER update_spare_parts_search
    BEFORE INSERT OR UPDATE ON spare_parts
    FOR EACH ROW EXECUTE FUNCTION update_spare_parts_search_vector();

-- Indexes
CREATE INDEX idx_spare_parts_search_vector ON spare_parts USING gin (search_vector);
CREATE INDEX idx_spare_parts_name_trgm ON spare_parts USING gin ((name->>'en') gin_trgm_ops);
CREATE INDEX idx_spare_parts_category ON spare_parts (category);
CREATE INDEX idx_spare_parts_lifecycle ON spare_parts (lifecycle);
CREATE INDEX idx_spare_parts_tags ON spare_parts USING gin (tags);
CREATE INDEX idx_spare_parts_deleted_at ON spare_parts (deleted_at);
CREATE INDEX idx_spare_parts_part_number ON spare_parts (part_number);

CREATE TRIGGER update_spare_parts_updated_at
    BEFORE UPDATE ON spare_parts
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
