# Sparta

## Description

Sparta is the spare parts tracking and management backend service for the enterprise software platform. The name is a portmanteau of **spa**re pa**rta** (spare parts + data). It provides a GraphQL API for cataloguing spare parts, managing lifecycle states, tracking model compatibility, enforcing software version requirements, handling bundle composition, and integrating with external ERP and PLM systems.

Sparta is one service in a larger [enterprise software platform](../README.md) that also includes Pactum (consent management), Adeptus (technical documentation), Artemis (software artifact distribution), and Genesis (unit lifecycle traceability). Each service operates independently but composes with the others when deployed together.

Other platform services interact with Sparta:

- **Genesis** stores as-built BOMs referencing Sparta part IDs, queries Sparta for compatible replacement parts filtered by hardware revision, and links service history part replacements back to the Sparta catalogue
- **Adeptus** manuals and service bulletins reference spare parts by ID or part number
- **Artemis** distributes software artifacts that Sparta's `software_requirements` reference
- **Pactum** gates access to media downloads (3D models, CAD files) via consent checks before Sparta serves them

## Features

### Spare Part Catalogue

- Multi-language names and descriptions stored as JSONB (`MultiLangText` = `HashMap<String, String>`)
- Internal part numbers with auto-generation (`SP-{CATEGORY}-{SEQUENCE}`)
- HS (Harmonized System) codes for international trade classification with regex validation (`^[0-9]{4}\.[0-9]{2}(\.[0-9]{2})?$|^[0-9]{6,10}$`)
- Physical properties: weight (grams), dimensions (JSONB)
- Free-form tags for categorisation (GIN-indexed `TEXT[]`)
- Extensible metadata as JSONB
- External system references stored as key-value pairs
- Soft-delete with restore capability

### Lifecycle Management

Parts progress through a strict state machine with validated transitions:

```
Development --> Active --> PhaseOut --> Obsolete --> Discontinued
                             |
                             +--> Active (reactivation)
```

| From | Allowed Transitions |
|------|-------------------|
| Development | Active |
| Active | PhaseOut, Obsolete, Discontinued |
| PhaseOut | Active, Obsolete, Discontinued |
| Obsolete | Discontinued |
| Discontinued | (terminal state) |

### Model Compatibility

- Models with manufacturer, category, model year, and extensible metadata
- Compatibility matrices linking spare parts to models with revision-specific notes
- Multi-language compatibility notes

### Software Version Requirements

Spare parts carry software requirements as JSONB. The `checkSoftwareCompatibility` query validates a spare part's requirements against an installed software environment and returns per-requirement results: compatible, incompatible (with current and required versions), or missing.

### Bundle Support

Spare parts can be bundles (composite parts) containing other spare parts:

- Each `BundleComponent` specifies a child spare part ID, quantity (must be > 0), optional flag, and multi-language notes
- Circular dependency detection at the database level via a `BEFORE INSERT OR UPDATE` trigger that walks up to 100 levels deep
- No self-referencing bundles (enforced by `CHECK (bundle_id != component_id)`)
- No duplicate components within a bundle (enforced by `UNIQUE (bundle_id, component_id)`)

### Media Management

- Media metadata stored per spare part supporting three asset types: images, videos, and 3D models
- MIME type and media type validation
- Dimensions (width, height) for images and videos, file size tracking
- Multi-language alt text for accessibility
- Primary media designation with a unique partial index (one primary per spare part)
- Sort ordering for display

### Full-Text Search

- **Meilisearch** (optional) provides fast, typo-tolerant full-text search. When configured, the `searchSpareParts` query hits Meilisearch first for relevance-ranked results
- **PostgreSQL TSVECTOR** serves as the fallback when Meilisearch is not configured or is unavailable. Search vectors are updated automatically by triggers on `spare_parts` inserts and updates
- Trigram indexes (`pg_trgm`) on spare part names and model names enable fuzzy/partial matching

### Audit Trail

- Every mutation (create, update, delete, restore, lifecycle change, compatibility, bundle, media) is recorded as an immutable audit log entry
- Entries include: entity type, entity ID, action, user ID (opaque identifier from Ory Kratos), changes (JSONB diff), and timestamp
- Queryable by entity type and entity ID with pagination

### Bulk Operations

- Bulk delete, restore, lifecycle transition, tag add, and tag remove across multiple spare parts in a single mutation
- Each bulk operation is tracked in a `bulk_operations` table with per-item success/failure counts and error details
- Single NATS event emitted per bulk operation

### External System Integration (Plugin System)

- Trait-based plugin system (`SyncPlugin`) for ERP and PLM integrations
- `PluginRegistry` manages registered plugins with health checks
- `SyncStatus` tracking per external system (pending, in_progress, success, failed, partial_success)
- Configurable retry policies with exponential backoff
- Ships with a `StubErpPlugin` as a reference implementation
- `triggerSync` mutation initiates synchronisation with a named external system

### Rate Limiting

- Powered by the `governor` crate
- Three tiers: global (10,000/min), per-user (1,000/min), per-IP (100/min)
- Configurable burst allowance (default 10)

## Architecture

### Project Structure

```
sparta/
+-- Cargo.toml                  # Package configuration
+-- Dockerfile                  # Multi-stage container build (scratch runtime)
+-- README.md                   # This file
+-- .env.example                # Environment variable template
+-- charts/sparta/              # Helm chart
|   +-- Chart.yaml
|   +-- values.yaml
|   +-- templates/
+-- migrations/                 # sqlx database migrations (001-009)
+-- config/
|   +-- default.toml            # Default configuration
+-- src/
    +-- main.rs                 # Server entrypoint
    +-- lib.rs                  # Crate root, AppState
    +-- config.rs               # Configuration structs
    +-- error.rs                # SpartaError enum, SpartaResult
    +-- models.rs               # Domain models (SparePart, Model, etc.)
    +-- types.rs                # Enums and shared types (Lifecycle, Pagination)
    +-- platform_events.rs      # PlatformEvent envelope for NATS
    +-- events.rs               # NATS JetStream EventPublisher
    +-- keto.rs                 # Ory Keto permission client
    +-- observability.rs        # OpenTelemetry, Prometheus, logging
    +-- search.rs               # Meilisearch client (optional, TSVECTOR fallback)
    +-- db/
    |   +-- mod.rs              # DatabaseManager, connection pool
    |   +-- models.rs           # sqlx row types and From impls
    |   +-- repositories/
    |       +-- mod.rs          # RepositoryManager
    |       +-- spare_part.rs   # CRUD, lifecycle, search, tags
    |       +-- model.rs        # CRUD, list
    |       +-- compatibility.rs
    |       +-- bundle.rs       # Add/remove with circular dep detection
    |       +-- media.rs        # Add/remove, set primary (transactional)
    |       +-- audit.rs        # Append-only audit log
    |       +-- bulk_operation.rs
    |       +-- sync_status.rs  # Upsert by system name
    +-- graphql/
    |   +-- mod.rs
    |   +-- schema.rs           # Schema builder, handlers
    |   +-- query.rs            # 10 query resolvers, GQL types
    |   +-- mutation.rs         # 22 mutation resolvers
    +-- handlers/
    |   +-- mod.rs
    |   +-- health.rs           # Health/readiness/liveness
    +-- middleware/
    |   +-- mod.rs
    |   +-- auth.rs             # Subject extraction from headers
    |   +-- rate_limit.rs       # Governor rate limiting
    +-- plugins/
        +-- mod.rs              # SyncPlugin trait, SyncResult
        +-- registry.rs         # PluginRegistry
        +-- stub.rs             # StubErpPlugin (reference implementation)
```

### Technology Stack

| Concern | Choice |
|---------|--------|
| **Language** | Rust 2024 Edition |
| **Web Framework** | Axum 0.8 with Tower middleware |
| **GraphQL** | async-graphql 7.2 |
| **Database** | PostgreSQL with sqlx (async, runtime-checked queries) |
| **Authentication** | Ory Oathkeeper (JWT validation) + Ory Kratos (identity) |
| **Authorisation** | Ory Keto (Zanzibar-style relation tuples) |
| **Event Streaming** | NATS JetStream (fire-and-forget, graceful degradation) |
| **Search** | Meilisearch (optional) with PostgreSQL TSVECTOR fallback |
| **Observability** | OpenTelemetry + Prometheus + tracing (structured logging) |
| **Rate Limiting** | governor (token-bucket with burst) |
| **Containerisation** | Docker (multi-stage, scratch runtime) + Helm |

### System Context

```
                                 +------------------+
                                 |  Ory Oathkeeper  |
                                 |  (API Gateway)   |
                                 +--------+---------+
                                          | Authenticated request
                                          | (subject ID in header)
                                          v
+--------------+  part query     +-------------------+  permission   +---------------+
|   Genesis    |<--------------->|      Sparta       |-------------->|   Ory Keto    |
| (unit life-  |                 |   (spare parts)   |               | (permissions) |
|  cycle)      |                 +-------------------+               +---------------+
+--------------+                   |    |    |    |
                                   |    |    |    +---> NATS JetStream
                  consent check    |    |    +--------> Meilisearch (optional)
                           +-------+    +-------------> PostgreSQL
                           v
                  +----------------+
                  |    Pactum      |
                  | (consent mgmt) |
                  +----------------+
```

### Data Flow

```
Client
  |
  |  HTTP (Bearer JWT)
  v
Ory Oathkeeper -- validates JWT, extracts subject ID
  |
  v
Axum Server (sparta, port 3001)
  |
  +---> /health, /ready, /live    Health endpoints
  +---> /metrics                  Prometheus metrics
  +---> /graphql                  GraphQL API (query + mutation)
  |
  +---> Ory Keto                  Permission checks (graceful degradation)
  +---> PostgreSQL                All data storage
  +---> Meilisearch               Search indexing (optional)
  +---> NATS JetStream            Event publishing (graceful degradation)
```

## Domain Model

### Core Entities

```
+-------------------+       +-------------------+
|    SparePart      |       |      Model        |
+-------------------+       +-------------------+
| id: UUID          |       | id: UUID          |
| part_number       |       | name              |
| name: MultiLang   |       | manufacturer      |
| description:      |       | revision          |
|   MultiLang       |       | category          |
| lifecycle         |       | metadata: JSONB   |
| category          |       | created_at        |
| subcategory       |       | updated_at        |
| is_bundle         |       +-------------------+
| weight_grams      |
| dimensions: JSONB |       +-------------------+
| hs_code           |       | MediaMetadata     |
| tags: Vec<String> |       +-------------------+
| software_         |       | id: UUID          |
|   requirements:   |       | spare_part_id     |
|   JSONB           |       | url               |
| metadata: JSONB   |       | alt_text: MLang   |
| created_at        |       | mime_type         |
| updated_at        |       | media_type        |
| deleted_at        |       | file_size         |
+-------------------+       | width, height     |
                            | duration_secs     |
+-------------------+       | is_primary        |
| Compatibility     |       | sort_order        |
+-------------------+       +-------------------+
| id: UUID          |
| spare_part_id     |       +-------------------+
| model_id          |       | BundleComponent   |
| revisions: TEXT[] |       +-------------------+
| notes: MultiLang  |       | id: UUID          |
| created_at        |       | bundle_id         |
| updated_at        |       | component_id      |
+-------------------+       | quantity (>0)     |
                            | is_optional       |
+-------------------+       | notes: MultiLang  |
| BulkOperation     |       +-------------------+
+-------------------+
| id: UUID          |       +-------------------+
| operation_type    |       |   SyncStatus      |
| parameters: JSONB |       +-------------------+
| total_count       |       | id: UUID          |
| success_count     |       | system_name (UQ)  |
| failure_count     |       | status            |
| errors: JSONB     |       | last_sync_at      |
| user_id           |       | error_message     |
| started_at        |       | records_synced    |
| completed_at      |       | records_failed    |
+-------------------+       +-------------------+
```

### Supporting Types

| Type | Purpose |
|------|---------|
| `MultiLangText` | `HashMap<String, String>` stored as JSONB |
| `Lifecycle` | Enum: `Development`, `Active`, `PhaseOut`, `Obsolete`, `Discontinued` with state machine validation |
| `MediaType` | Enum: `Image`, `Video`, `Model3d` |
| `AuditAction` | Enum: `Created`, `Updated`, `Deleted`, `Restored`, `BundleModified`, `MediaAdded`, `MediaRemoved`, `LifecycleChanged`, `CompatibilityAdded`, `CompatibilityRemoved`, `BulkOperation` |
| `SyncStatusState` | Enum: `Pending`, `InProgress`, `Success`, `Failed`, `PartialSuccess` |
| `BulkOperationType` | Enum: `Delete`, `Restore`, `LifecycleChange`, `AddTags`, `RemoveTags` |
| `Pagination` | Offset-based with configurable limit |
| `PaginatedResponse<T>` | Items + total count + has_more flag |
| `SparePartFilter` | Lifecycle, category, tags, search text, bundle-only, deleted |
| `ModelFilter` | Name, manufacturer, category |

## API Reference (GraphQL)

Sparta exposes a GraphQL API at `/graphql` with a playground available in development.

### Queries (10)

| Query | Arguments | Returns | Permission |
|-------|-----------|---------|------------|
| `spareParts` | `filter`, `pagination`, `sort` | `SparePartConnection` | `spare_part:*#read` |
| `sparePart` | `id: UUID!` | `SparePart` with relations | `spare_part:{id}#read` |
| `models` | `filter`, `pagination` | `ModelConnection` | -- |
| `model` | `id: UUID!` | `Model` | -- |
| `checkSoftwareCompatibility` | `sparePartId`, `environment` | `SoftwareCompatibilityCheck` | `spare_part:{id}#read` |
| `searchSpareParts` | `query`, `pagination` | `SparePartConnection` | `spare_part:*#read` |
| `auditLogs` | `entityType`, `entityId`, `pagination` | `AuditLogConnection` | `spare_part:*#manage` |
| `bulkOperation` | `id: UUID!` | `BulkOperation` | `spare_part:*#manage` |
| `syncStatuses` | -- | `[SyncStatus]` | `spare_part:*#manage` |
| `pluginHealth` | -- | `[PluginHealthResult]` | `spare_part:*#manage` |

### Mutations (22)

Each mutation follows the pattern: extract subject -> Keto permission check -> validate input -> repository write -> audit log (fire-and-forget) -> NATS event (fire-and-forget) -> return result.

**Spare Part CRUD (5):**

| Mutation | Permission | Event |
|----------|------------|-------|
| `createSparePart(input)` | `spare_part:*#manage` | `sparta.part.created` |
| `updateSparePart(input)` | `spare_part:{id}#edit` | `sparta.part.updated` |
| `deleteSparePart(id)` | `spare_part:{id}#edit` | `sparta.part.deleted` |
| `restoreSparePart(id)` | `spare_part:{id}#edit` | `sparta.part.restored` |
| `transitionLifecycle(id, lifecycle)` | `spare_part:{id}#edit` | `sparta.part.lifecycle_changed` |

**Compatibility (2):**

| Mutation | Permission | Event |
|----------|------------|-------|
| `addCompatibility(sparePartId, modelId, ...)` | `spare_part:{id}#edit` | `sparta.compatibility.added` |
| `removeCompatibility(id)` | `spare_part:*#manage` | `sparta.compatibility.removed` |

**Bundle Components (2):**

| Mutation | Permission | Event |
|----------|------------|-------|
| `addBundleComponent(bundleId, componentId, ...)` | `spare_part:{id}#edit` | `sparta.bundle.component_added` |
| `removeBundleComponent(id)` | `spare_part:*#manage` | `sparta.bundle.component_removed` |

**Media (3):**

| Mutation | Permission | Event |
|----------|------------|-------|
| `addMedia(sparePartId, url, ...)` | `spare_part:{id}#edit` | `sparta.media.added` |
| `removeMedia(id)` | `spare_part:*#manage` | `sparta.media.removed` |
| `setPrimaryMedia(id)` | `spare_part:*#manage` | `sparta.media.primary_changed` |

**Software / HS Code (2):**

| Mutation | Permission | Event |
|----------|------------|-------|
| `updateSoftwareRequirements(id, requirements)` | `spare_part:{id}#edit` | `sparta.part.software_requirements_updated` |
| `updateHsCode(id, hsCode)` | `spare_part:{id}#edit` | `sparta.part.hs_code_updated` |

**Model CRUD (2):**

| Mutation | Permission | Event |
|----------|------------|-------|
| `createModel(input)` | `product_model:*#manage` | `sparta.model.created` |
| `updateModel(input)` | `product_model:{id}#edit` | `sparta.model.updated` |

**Bulk Operations (5):**

| Mutation | Permission | Event |
|----------|------------|-------|
| `bulkDeleteSpareParts(ids)` | `spare_part:*#manage` | `sparta.bulk.delete` |
| `bulkRestoreSpareParts(ids)` | `spare_part:*#manage` | `sparta.bulk.restore` |
| `bulkTransitionLifecycle(ids, lifecycle)` | `spare_part:*#manage` | `sparta.bulk.lifecycle_change` |
| `bulkAddTags(ids, tags)` | `spare_part:*#manage` | `sparta.bulk.add_tags` |
| `bulkRemoveTags(ids, tags)` | `spare_part:*#manage` | `sparta.bulk.remove_tags` |

**Sync (1):**

| Mutation | Permission | Event |
|----------|------------|-------|
| `triggerSync(systemName)` | `spare_part:*#manage` | `sparta.sync.completed` |

### REST Endpoints

| Method | Path | Purpose |
|--------|------|---------|
| `GET` | `/health` | Health check with component status |
| `GET` | `/ready` | Kubernetes readiness probe |
| `GET` | `/live` | Kubernetes liveness probe |
| `GET` | `/metrics` | Prometheus metrics |
| `GET` | `/graphql` | GraphQL playground |
| `POST` | `/graphql` | GraphQL API |

## Database Schema

Sparta uses PostgreSQL with sqlx for the persistence layer. The schema is managed through 9 migration files that run automatically on startup.

### Extensions

- `pgcrypto` -- UUID generation (`gen_random_uuid()`)
- `pg_trgm` -- Trigram-based fuzzy matching

### Tables

#### `models`

| Column | Type | Notes |
|--------|------|-------|
| `id` | `UUID` | Primary key, auto-generated |
| `name` | `VARCHAR(255)` | Trigram index |
| `manufacturer` | `VARCHAR(255)` | Indexed |
| `revision` | `INTEGER` | Nullable |
| `category` | `VARCHAR(255)` | Nullable |
| `metadata` | `JSONB` | Default `{}` |
| `created_at` | `TIMESTAMPTZ` | |
| `updated_at` | `TIMESTAMPTZ` | Auto-updated by trigger |

#### `spare_parts`

| Column | Type | Notes |
|--------|------|-------|
| `id` | `UUID` | Primary key, auto-generated |
| `part_number` | `VARCHAR(100)` | Unique, auto-generated |
| `name` | `JSONB` | `MultiLangText` |
| `description` | `JSONB` | `MultiLangText` |
| `lifecycle` | `VARCHAR(50)` | CHECK constraint for valid values |
| `category` | `VARCHAR(255)` | Indexed |
| `subcategory` | `VARCHAR(255)` | Nullable |
| `is_bundle` | `BOOLEAN` | Default `false` |
| `weight_grams` | `INTEGER` | Nullable |
| `dimensions` | `JSONB` | Nullable |
| `hs_code` | `VARCHAR(20)` | Nullable, regex CHECK constraint |
| `tags` | `TEXT[]` | GIN index |
| `software_requirements` | `JSONB` | Default `{}` |
| `metadata` | `JSONB` | Default `{}` |
| `search_vector` | `TSVECTOR` | Auto-updated by trigger, GIN index |
| `created_at` | `TIMESTAMPTZ` | Indexed |
| `updated_at` | `TIMESTAMPTZ` | Indexed, auto-updated by trigger |
| `deleted_at` | `TIMESTAMPTZ` | Nullable, indexed (soft delete) |

#### `spare_part_compatibility`

| Column | Type | Notes |
|--------|------|-------|
| `id` | `UUID` | Primary key |
| `spare_part_id` | `UUID` | FK to `spare_parts` ON DELETE CASCADE |
| `model_id` | `UUID` | FK to `models` ON DELETE CASCADE |
| `revisions` | `TEXT[]` | Empty = all revisions |
| `notes` | `JSONB` | Nullable, `MultiLangText` |
| `created_at` | `TIMESTAMPTZ` | |
| `updated_at` | `TIMESTAMPTZ` | Auto-updated by trigger |

Unique constraint: `(spare_part_id, model_id)`.

#### `bundle_components`

| Column | Type | Notes |
|--------|------|-------|
| `id` | `UUID` | Primary key |
| `bundle_id` | `UUID` | FK to `spare_parts` ON DELETE CASCADE |
| `component_id` | `UUID` | FK to `spare_parts` ON DELETE CASCADE |
| `quantity` | `INTEGER` | CHECK `> 0` |
| `is_optional` | `BOOLEAN` | Default `false` |
| `notes` | `JSONB` | Nullable, `MultiLangText` |
| `created_at` | `TIMESTAMPTZ` | |
| `updated_at` | `TIMESTAMPTZ` | Auto-updated by trigger |

Constraints: `UNIQUE (bundle_id, component_id)`, `CHECK (bundle_id != component_id)`. Circular dependency prevention trigger.

#### `media_metadata`

| Column | Type | Notes |
|--------|------|-------|
| `id` | `UUID` | Primary key |
| `spare_part_id` | `UUID` | FK to `spare_parts` ON DELETE CASCADE |
| `url` | `VARCHAR(2048)` | |
| `alt_text` | `JSONB` | `MultiLangText` |
| `mime_type` | `VARCHAR(100)` | |
| `media_type` | `VARCHAR(50)` | CHECK: `image`, `video`, `model_3d` |
| `file_size` | `BIGINT` | Nullable |
| `width` | `INTEGER` | Nullable |
| `height` | `INTEGER` | Nullable |
| `duration_secs` | `DOUBLE PRECISION` | Nullable |
| `is_primary` | `BOOLEAN` | Default `false`, unique partial index |
| `sort_order` | `INTEGER` | Default `0` |
| `created_at` | `TIMESTAMPTZ` | |
| `updated_at` | `TIMESTAMPTZ` | Auto-updated by trigger |

#### `audit_logs`

| Column | Type | Notes |
|--------|------|-------|
| `id` | `UUID` | Primary key |
| `entity_type` | `VARCHAR(100)` | Indexed with `entity_id` |
| `entity_id` | `UUID` | |
| `action` | `VARCHAR(50)` | |
| `user_id` | `VARCHAR(255)` | Opaque subject ID |
| `changes` | `JSONB` | Default `{}` |
| `created_at` | `TIMESTAMPTZ` | Indexed |

Immutable -- no `updated_at` trigger.

#### `bulk_operations`

| Column | Type | Notes |
|--------|------|-------|
| `id` | `UUID` | Primary key |
| `operation_type` | `VARCHAR(50)` | Indexed |
| `parameters` | `JSONB` | Default `{}` |
| `total_count` | `INTEGER` | Default `0` |
| `success_count` | `INTEGER` | Default `0` |
| `failure_count` | `INTEGER` | Default `0` |
| `errors` | `JSONB` | Default `[]`, array of `{entity_id, error}` |
| `user_id` | `VARCHAR(255)` | Indexed |
| `started_at` | `TIMESTAMPTZ` | Indexed |
| `completed_at` | `TIMESTAMPTZ` | Nullable |

#### `sync_status`

| Column | Type | Notes |
|--------|------|-------|
| `id` | `UUID` | Primary key |
| `system_name` | `VARCHAR(255)` | Unique |
| `status` | `VARCHAR(50)` | CHECK: `pending`, `in_progress`, `success`, `failed`, `partial_success` |
| `last_sync_at` | `TIMESTAMPTZ` | Nullable |
| `error_message` | `TEXT` | Nullable |
| `records_synced` | `INTEGER` | Default `0` |
| `records_failed` | `INTEGER` | Default `0` |
| `created_at` | `TIMESTAMPTZ` | |
| `updated_at` | `TIMESTAMPTZ` | Auto-updated by trigger |

### Triggers

| Trigger | Table | Purpose |
|---------|-------|---------|
| `update_updated_at_column` | All major tables | Automatically sets `updated_at` to `NOW()` on update |
| `update_spare_part_search_vector` | `spare_parts` | Rebuilds the TSVECTOR `search_vector` after insert or update |
| `check_bundle_circular_dependency` | `bundle_components` | Prevents circular dependencies by walking up to 100 levels deep |

### Migrations

| Migration | Description |
|-----------|-------------|
| `001_initial_setup` | `pgcrypto` + `pg_trgm` extensions, `update_updated_at_column()` function |
| `002_create_models` | `models` table with trigram index |
| `003_create_spare_parts` | `spare_parts` with lifecycle CHECK, hs_code regex CHECK, TSVECTOR search_vector |
| `004_create_spare_part_compatibility` | Compatibility table with UNIQUE constraint |
| `005_create_bundle_components` | Bundles with circular dependency trigger |
| `006_create_media_metadata` | Media with unique partial index for `is_primary` |
| `007_create_audit_logs` | Append-only audit log |
| `008_create_bulk_operations` | Bulk operation tracking |
| `009_create_sync_status` | External system sync status |

## Authentication & Permissions

### Authentication Flow

1. Client authenticates via Ory Kratos and obtains an OAuth2 token from Ory Hydra
2. Requests pass through Ory Oathkeeper, which validates the JWT and sets the `X-User-Subject` header
3. Sparta's auth middleware extracts the subject ID from the header into `SubjectContext`
4. Mutations extract the subject for Keto permission checks and audit logging

### No PII Storage

Sparta stores only opaque subject identifiers from Ory Kratos. The `user_id` fields in audit logs and bulk operations are opaque strings, never names or email addresses.

### Permission Model (Ory Keto)

```
# Engineering team can read spare parts
spare_part:*#read@group:engineering#member

# Engineering team can edit spare parts
spare_part:{id}#edit@group:engineering#member

# Admin group can manage all spare parts (including bulk ops, audit, sync)
spare_part:*#manage@group:admin#member

# Admin group can manage product models
product_model:*#manage@group:admin#member
```

### Graceful Degradation

If Ory Keto is unreachable, permission checks fail open with a warning log. This prevents Keto downtime from causing a total service outage.

## Configuration

Configuration is resolved in layers (later sources override earlier ones):

1. Compiled defaults (`set_default` calls in `load_config`)
2. `config/default.toml`
3. `config/local.toml` (gitignored)
4. Environment variables with `SPARTA__` prefix and `__` separator

### Server

```toml
[server]
host = "0.0.0.0"
port = 3001
timeout_seconds = 30
```

### Database

```toml
[database]
url = "postgresql://sparta:password@localhost:5432/sparta"
max_connections = 20
min_connections = 5
run_migrations = true
```

### NATS

```toml
[nats]
url = "nats://localhost:4222"          # Optional -- omit to disable events
stream_name = "SPARTA_EVENTS"
max_age_days = 30
```

### Ory Keto

```toml
[keto]
read_url = "http://localhost:4466"     # Optional -- omit to disable permission checks
```

### Search (Meilisearch)

```toml
[search]
meilisearch_url = "http://localhost:7700"   # Optional -- omit for TSVECTOR-only search
meilisearch_api_key = ""
index_prefix = "sparta"
sync_on_startup = true
```

### Uploads

```toml
[uploads]
max_file_size = 10485760               # 10 MB
allowed_types = ["image/jpeg", "image/png", "image/webp"]
upload_dir = "uploads"
```

### External Systems

```toml
# Uncomment to enable ERP integration
# [external_systems.erp]
# name = "ERP System"
# base_url = "https://erp.example.com/api"
# api_key = ""
# timeout = 30
# sync_enabled = true
# sync_interval = 3600
# [external_systems.erp.retry]
# max_retries = 3
# initial_delay_ms = 1000
# max_delay_ms = 30000
# backoff_multiplier = 2.0
```

### Observability

```toml
[observability.logging]
level = "info"
format = "pretty"                      # "json" for production

[observability.tracing]
enabled = false
otlp_endpoint = "http://localhost:4317"
sampling_ratio = 0.1

[observability.metrics]
enabled = true
```

### Rate Limiting

```toml
[rate_limiting]
enabled = true
global_limit = 10000
per_user_limit = 1000
per_ip_limit = 100
burst_size = 10
```

### Environment Variables

```bash
SPARTA__SERVER__PORT=3001
SPARTA__DATABASE__URL=postgresql://sparta:password@host:5432/sparta
SPARTA__DATABASE__RUN_MIGRATIONS=true
SPARTA__NATS__URL=nats://nats:4222
SPARTA__KETO__READ_URL=http://keto:4466
SPARTA__SEARCH__MEILISEARCH_URL=http://meilisearch:7700
SPARTA__OBSERVABILITY__LOGGING__LEVEL=info
SPARTA__OBSERVABILITY__LOGGING__FORMAT=json
SPARTA__OBSERVABILITY__TRACING__ENABLED=true
SPARTA__OBSERVABILITY__TRACING__OTLP_ENDPOINT=http://otel-collector:4317
```

## Error Handling

All errors are represented by the `SpartaError` enum which maps to HTTP status codes via `IntoResponse`:

| Error | HTTP Status |
|-------|-------------|
| `SparePartNotFound`, `ModelNotFound`, `CompatibilityNotFound`, `BundleComponentNotFound`, `MediaNotFound`, `BulkOperationNotFound`, `SyncStatusNotFound`, `NotDeleted` | 404 |
| `InvalidLifecycleTransition`, `CircularDependency`, `NotABundle`, `AlreadyDeleted`, `DuplicateCompatibility`, `DuplicateBundleComponent` | 409 |
| `ValidationError` | 400 |
| `InsufficientPermissions` | 403 |
| `DatabaseError`, `Internal`, `SearchError` | 500 |

## Platform Integration

### Sibling Services

| Service | Relationship |
|---------|-------------|
| **Pactum** (consent) | Gates access to media downloads via consent checks |
| **Adeptus** (documentation) | Manuals and service bulletins reference spare parts by ID or part number |
| **Artemis** (software) | Distributes software artifacts referenced by `software_requirements` |
| **Genesis** (unit lifecycle) | Stores as-built BOMs referencing Sparta part IDs, queries for compatible replacements |

### Event Stream

All mutations publish events to the `SPARTA_EVENTS` NATS JetStream stream with subjects like `sparta.part.created`, `sparta.model.updated`, `sparta.bulk.delete`, etc. Events follow the `PlatformEvent` envelope format:

```json
{
  "id": "uuid",
  "source": "sparta",
  "event_type": "part.created",
  "resource": { "type": "spare_part", "id": "uuid" },
  "actor": "subject-id",
  "data": { ... },
  "timestamp": "2025-01-01T00:00:00Z"
}
```

## Deployment

### Prerequisites

- Rust 1.93+ (for building from source)
- PostgreSQL 18+
- Docker (for containerised deployment)

### Local Development

```bash
cd sparta
cp .env.example .env
# Edit .env with your database credentials

cargo run
# Server starts on http://0.0.0.0:3001
# GraphQL playground at /graphql
```

### Docker

The Dockerfile uses a multi-stage build with Alpine and a `scratch` runtime image:

```bash
docker build -t sparta:latest .

docker run -d \
  -p 3001:3001 \
  -e SPARTA__DATABASE__URL=postgresql://sparta:password@host:5432/sparta \
  sparta:latest
```

The container runs as UID 65534 (nobody) with no shell, no package manager, and only the static binary + CA certificates + config.

### Kubernetes (Helm)

```bash
helm install sparta charts/sparta/ \
  --set secrets.databaseUrl="postgresql://sparta:password@postgres:5432/sparta" \
  --set config.natsUrl="nats://nats:4222" \
  --set config.ketoReadUrl="http://keto:4466"

# Optional: enable Meilisearch
helm install sparta charts/sparta/ \
  --set config.meilisearchUrl="http://meilisearch:7700" \
  --set config.meilisearchApiKey="your-key"
```

The chart includes: Deployment (3 replicas, rolling update), Service (ClusterIP), Ingress (nginx with TLS), HPA (3-10 replicas, CPU/memory), PDB (min 2 available), ConfigMap, Secret, and ServiceAccount.

### Health Endpoints

```bash
curl http://localhost:3001/live    # 200 OK (always)
curl http://localhost:3001/ready   # 200 OK if database is up
curl http://localhost:3001/health  # JSON health report with component status
```

## Development

### Building

```bash
cargo build            # Debug build
cargo build --release  # Release build (LTO enabled)
cargo check            # Type-check without building
```

### Testing

```bash
cargo test             # Run all tests
cargo test lifecycle   # Run tests matching a pattern
cargo test -- --nocapture  # Run with output
```

### Code Quality

```bash
cargo fmt              # Format code
cargo clippy --all-targets  # Lint
```
