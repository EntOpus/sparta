use axum::http::StatusCode;
use serde::Serialize;

pub type SpartaResult<T> = Result<T, SpartaError>;

#[derive(Debug, Clone, Serialize, thiserror::Error)]
#[serde(tag = "error_type")]
pub enum SpartaError {
    #[error("Spare part not found: {id}")]
    SparePartNotFound { id: String },

    #[error("Model not found: {id}")]
    ModelNotFound { id: String },

    #[error("Compatibility not found: {id}")]
    CompatibilityNotFound { id: String },

    #[error("Bundle component not found: {id}")]
    BundleComponentNotFound { id: String },

    #[error("Media not found: {id}")]
    MediaNotFound { id: String },

    #[error("Entity not deleted: {id}")]
    NotDeleted { id: String },

    #[error("Bulk operation not found: {id}")]
    BulkOperationNotFound { id: String },

    #[error("Sync status not found: {system_name}")]
    SyncStatusNotFound { system_name: String },

    #[error("Invalid lifecycle transition from {from} to {to}")]
    InvalidLifecycleTransition { from: String, to: String },

    #[error("Circular dependency detected for bundle {bundle_id}")]
    CircularDependency { bundle_id: String },

    #[error("Spare part {id} is not a bundle")]
    NotABundle { id: String },

    #[error("Spare part {id} is already deleted")]
    AlreadyDeleted { id: String },

    #[error("Compatibility already exists between spare part {spare_part_id} and model {model_id}")]
    DuplicateCompatibility {
        spare_part_id: String,
        model_id: String,
    },

    #[error("Bundle component already exists: bundle {bundle_id}, component {component_id}")]
    DuplicateBundleComponent {
        bundle_id: String,
        component_id: String,
    },

    #[error("Validation error: {message}")]
    ValidationError { message: String },

    #[error("Insufficient permissions: {required}")]
    InsufficientPermissions { required: String },

    #[error("Database error: {message}")]
    DatabaseError { message: String },

    #[error("Search error: {message}")]
    SearchError { message: String },

    #[error("Internal error: {message}")]
    Internal { message: String },
}

impl SpartaError {
    pub fn status_code(&self) -> StatusCode {
        match self {
            SpartaError::SparePartNotFound { .. }
            | SpartaError::ModelNotFound { .. }
            | SpartaError::CompatibilityNotFound { .. }
            | SpartaError::BundleComponentNotFound { .. }
            | SpartaError::MediaNotFound { .. }
            | SpartaError::NotDeleted { .. }
            | SpartaError::BulkOperationNotFound { .. }
            | SpartaError::SyncStatusNotFound { .. } => StatusCode::NOT_FOUND,

            SpartaError::InvalidLifecycleTransition { .. }
            | SpartaError::CircularDependency { .. }
            | SpartaError::NotABundle { .. }
            | SpartaError::AlreadyDeleted { .. }
            | SpartaError::DuplicateCompatibility { .. }
            | SpartaError::DuplicateBundleComponent { .. } => StatusCode::CONFLICT,

            SpartaError::ValidationError { .. } => StatusCode::BAD_REQUEST,

            SpartaError::InsufficientPermissions { .. } => StatusCode::FORBIDDEN,

            SpartaError::DatabaseError { .. }
            | SpartaError::SearchError { .. }
            | SpartaError::Internal { .. } => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    pub fn is_retriable(&self) -> bool {
        matches!(
            self,
            SpartaError::DatabaseError { .. } | SpartaError::SearchError { .. }
        )
    }

    pub fn is_client_error(&self) -> bool {
        self.status_code().is_client_error()
    }
}

impl From<anyhow::Error> for SpartaError {
    fn from(err: anyhow::Error) -> Self {
        SpartaError::Internal {
            message: err.to_string(),
        }
    }
}

impl From<serde_json::Error> for SpartaError {
    fn from(err: serde_json::Error) -> Self {
        SpartaError::Internal {
            message: format!("Serialization error: {}", err),
        }
    }
}

impl From<sqlx::Error> for SpartaError {
    fn from(err: sqlx::Error) -> Self {
        match err {
            sqlx::Error::RowNotFound => SpartaError::SparePartNotFound {
                id: "unknown".to_string(),
            },
            _ => SpartaError::DatabaseError {
                message: err.to_string(),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_not_found_status_codes() {
        assert_eq!(
            SpartaError::SparePartNotFound { id: "x".into() }.status_code(),
            StatusCode::NOT_FOUND
        );
        assert_eq!(
            SpartaError::ModelNotFound { id: "x".into() }.status_code(),
            StatusCode::NOT_FOUND
        );
        assert_eq!(
            SpartaError::CompatibilityNotFound { id: "x".into() }.status_code(),
            StatusCode::NOT_FOUND
        );
        assert_eq!(
            SpartaError::BundleComponentNotFound { id: "x".into() }.status_code(),
            StatusCode::NOT_FOUND
        );
        assert_eq!(
            SpartaError::MediaNotFound { id: "x".into() }.status_code(),
            StatusCode::NOT_FOUND
        );
        assert_eq!(
            SpartaError::NotDeleted { id: "x".into() }.status_code(),
            StatusCode::NOT_FOUND
        );
        assert_eq!(
            SpartaError::BulkOperationNotFound { id: "x".into() }.status_code(),
            StatusCode::NOT_FOUND
        );
        assert_eq!(
            SpartaError::SyncStatusNotFound {
                system_name: "x".into()
            }
            .status_code(),
            StatusCode::NOT_FOUND
        );
    }

    #[test]
    fn test_conflict_status_codes() {
        assert_eq!(
            SpartaError::InvalidLifecycleTransition {
                from: "a".into(),
                to: "b".into()
            }
            .status_code(),
            StatusCode::CONFLICT
        );
        assert_eq!(
            SpartaError::CircularDependency {
                bundle_id: "x".into()
            }
            .status_code(),
            StatusCode::CONFLICT
        );
        assert_eq!(
            SpartaError::NotABundle { id: "x".into() }.status_code(),
            StatusCode::CONFLICT
        );
        assert_eq!(
            SpartaError::AlreadyDeleted { id: "x".into() }.status_code(),
            StatusCode::CONFLICT
        );
        assert_eq!(
            SpartaError::DuplicateCompatibility {
                spare_part_id: "x".into(),
                model_id: "y".into()
            }
            .status_code(),
            StatusCode::CONFLICT
        );
        assert_eq!(
            SpartaError::DuplicateBundleComponent {
                bundle_id: "x".into(),
                component_id: "y".into()
            }
            .status_code(),
            StatusCode::CONFLICT
        );
    }

    #[test]
    fn test_client_error_status_codes() {
        assert_eq!(
            SpartaError::ValidationError {
                message: "x".into()
            }
            .status_code(),
            StatusCode::BAD_REQUEST
        );
        assert_eq!(
            SpartaError::InsufficientPermissions {
                required: "x".into()
            }
            .status_code(),
            StatusCode::FORBIDDEN
        );
    }

    #[test]
    fn test_server_error_status_codes() {
        assert_eq!(
            SpartaError::DatabaseError {
                message: "x".into()
            }
            .status_code(),
            StatusCode::INTERNAL_SERVER_ERROR
        );
        assert_eq!(
            SpartaError::SearchError {
                message: "x".into()
            }
            .status_code(),
            StatusCode::INTERNAL_SERVER_ERROR
        );
        assert_eq!(
            SpartaError::Internal {
                message: "x".into()
            }
            .status_code(),
            StatusCode::INTERNAL_SERVER_ERROR
        );
    }

    #[test]
    fn test_is_retriable() {
        assert!(SpartaError::DatabaseError {
            message: "x".into()
        }
        .is_retriable());
        assert!(SpartaError::SearchError {
            message: "x".into()
        }
        .is_retriable());
        assert!(!SpartaError::Internal {
            message: "x".into()
        }
        .is_retriable());
        assert!(!SpartaError::SparePartNotFound { id: "x".into() }.is_retriable());
    }

    #[test]
    fn test_is_client_error() {
        assert!(SpartaError::SparePartNotFound { id: "x".into() }.is_client_error());
        assert!(SpartaError::ValidationError {
            message: "x".into()
        }
        .is_client_error());
        assert!(!SpartaError::DatabaseError {
            message: "x".into()
        }
        .is_client_error());
        assert!(!SpartaError::Internal {
            message: "x".into()
        }
        .is_client_error());
    }

    #[test]
    fn test_from_anyhow() {
        let err: SpartaError = anyhow::anyhow!("boom").into();
        assert!(matches!(err, SpartaError::Internal { .. }));
        assert!(err.to_string().contains("boom"));
    }

    #[test]
    fn test_from_serde_json() {
        let json_err = serde_json::from_str::<String>("not-json").unwrap_err();
        let err: SpartaError = json_err.into();
        assert!(matches!(err, SpartaError::Internal { .. }));
        assert!(err.to_string().contains("Serialization error"));
    }

    #[test]
    fn test_display() {
        assert_eq!(
            SpartaError::SparePartNotFound {
                id: "abc".into()
            }
            .to_string(),
            "Spare part not found: abc"
        );
        assert_eq!(
            SpartaError::InvalidLifecycleTransition {
                from: "active".into(),
                to: "development".into()
            }
            .to_string(),
            "Invalid lifecycle transition from active to development"
        );
        assert_eq!(
            SpartaError::CircularDependency {
                bundle_id: "xyz".into()
            }
            .to_string(),
            "Circular dependency detected for bundle xyz"
        );
    }
}
