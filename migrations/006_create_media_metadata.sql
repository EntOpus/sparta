CREATE TABLE media_metadata (
    id            UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    spare_part_id UUID NOT NULL REFERENCES spare_parts(id) ON DELETE CASCADE,
    media_type    VARCHAR(20) NOT NULL
                  CHECK (media_type IN ('image', 'video', 'model_3d')),
    url           TEXT NOT NULL,
    alt_text      JSONB,
    sort_order    INTEGER NOT NULL DEFAULT 0,
    is_primary    BOOLEAN NOT NULL DEFAULT FALSE,
    file_size     BIGINT,
    mime_type     VARCHAR(100),
    created_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Only one primary media per spare part
CREATE UNIQUE INDEX idx_media_primary_unique
    ON media_metadata (spare_part_id) WHERE is_primary = true;

CREATE INDEX idx_media_spare_part ON media_metadata (spare_part_id);
CREATE INDEX idx_media_type ON media_metadata (media_type);

CREATE TRIGGER update_media_metadata_updated_at
    BEFORE UPDATE ON media_metadata
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
