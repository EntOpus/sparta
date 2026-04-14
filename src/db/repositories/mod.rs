pub mod audit;
pub mod bulk_operation;
pub mod bundle;
pub mod compatibility;
pub mod media;
pub mod model;
pub mod spare_part;
pub mod sync_status;

pub use audit::AuditRepository;
pub use bulk_operation::BulkOperationRepository;
pub use bundle::BundleRepository;
pub use compatibility::CompatibilityRepository;
pub use media::MediaRepository;
pub use model::ModelRepository;
pub use spare_part::SparePartRepository;
pub use sync_status::SyncStatusRepository;

use sqlx::PgPool;

#[derive(Clone)]
pub struct RepositoryManager {
    pool: PgPool,
}

impl RepositoryManager {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub fn spare_parts(&self) -> SparePartRepository {
        SparePartRepository::new(self.pool.clone())
    }

    pub fn models(&self) -> ModelRepository {
        ModelRepository::new(self.pool.clone())
    }

    pub fn compatibility(&self) -> CompatibilityRepository {
        CompatibilityRepository::new(self.pool.clone())
    }

    pub fn bundles(&self) -> BundleRepository {
        BundleRepository::new(self.pool.clone())
    }

    pub fn media(&self) -> MediaRepository {
        MediaRepository::new(self.pool.clone())
    }

    pub fn audit(&self) -> AuditRepository {
        AuditRepository::new(self.pool.clone())
    }

    pub fn bulk_operations(&self) -> BulkOperationRepository {
        BulkOperationRepository::new(self.pool.clone())
    }

    pub fn sync_status(&self) -> SyncStatusRepository {
        SyncStatusRepository::new(self.pool.clone())
    }
}
