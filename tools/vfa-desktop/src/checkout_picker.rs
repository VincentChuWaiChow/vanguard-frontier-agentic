//! Checkout picker state over the shared engine session: presentation only.
//!
//! Identity, marker validation, loading and the nonterminal-operation guard
//! live in `vfa_engine::engine::session`. This module maps their results to
//! the fixed status words and keeps the picker's own request bookkeeping.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use vfa_engine::engine::session::SessionError;
use vfa_engine::engine::snapshot::{CatalogSnapshot, CollectionKind, CollectionStatus};
use vfa_engine::persistence::operations::OperationStatus;

/// The approved data status vocabulary (requirements.md, Glossary).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataStatus {
    Loading,
    Current,
    Empty,
    Partial,
    Stale,
    Unavailable,
    NotConfigured,
}

impl DataStatus {
    pub fn word(self) -> &'static str {
        match self {
            Self::Loading => "LOADING",
            Self::Current => "CURRENT",
            Self::Empty => "EMPTY",
            Self::Partial => "PARTIAL",
            Self::Stale => "STALE",
            Self::Unavailable => "UNAVAILABLE",
            Self::NotConfigured => "NOT_CONFIGURED",
        }
    }
}

impl From<CollectionStatus> for DataStatus {
    fn from(status: CollectionStatus) -> Self {
        match status {
            CollectionStatus::Current => Self::Current,
            CollectionStatus::Empty => Self::Empty,
            CollectionStatus::Partial => Self::Partial,
            CollectionStatus::Unavailable => Self::Unavailable,
            CollectionStatus::Stale => Self::Stale,
        }
    }
}

/// Every collection the snapshot reports, in display order.
pub const COLLECTIONS: [(CollectionKind, &str, &str); 6] = [
    (CollectionKind::Agents, "agents", "Agents"),
    (CollectionKind::Skills, "skills", "Skills"),
    (CollectionKind::Roles, "roles", "Roles"),
    (CollectionKind::McpReferences, "mcp", "MCP references"),
    (CollectionKind::Rules, "rules", "Rules"),
    (CollectionKind::Integrity, "integrity", "Integrity entries"),
];

/// One word for the whole loaded context. Retained stale data wins, then the
/// engine's own freshness guard; anything else that loaded is partial.
pub fn context_status(snapshot: &CatalogSnapshot) -> DataStatus {
    let statuses: Vec<CollectionStatus> = COLLECTIONS
        .iter()
        .map(|(kind, _, _)| snapshot.collection(*kind).status)
        .collect();
    if statuses.contains(&CollectionStatus::Stale) {
        DataStatus::Stale
    } else if snapshot.is_current_data() {
        if statuses.iter().all(|s| *s == CollectionStatus::Empty) {
            DataStatus::Empty
        } else {
            DataStatus::Current
        }
    } else if statuses.iter().all(|s| *s == CollectionStatus::Unavailable) {
        DataStatus::Unavailable
    } else {
        DataStatus::Partial
    }
}

pub fn is_nonterminal(status: OperationStatus) -> bool {
    matches!(
        status,
        OperationStatus::Queued | OperationStatus::Running | OperationStatus::Cancelling
    )
}

/// What the context bar shows. A failed change keeps the context the engine
/// still holds, because a refused select never replaces it.
#[derive(Debug, Clone)]
pub enum PickerState {
    NotConfigured,
    Loading {
        path: PathBuf,
        previous: Option<Arc<CatalogSnapshot>>,
    },
    Loaded(Arc<CatalogSnapshot>),
    Unavailable {
        path: PathBuf,
        reason: String,
        previous: Option<Arc<CatalogSnapshot>>,
    },
}

impl PickerState {
    pub fn status(&self) -> DataStatus {
        match self {
            Self::NotConfigured => DataStatus::NotConfigured,
            Self::Loading { .. } => DataStatus::Loading,
            Self::Loaded(snapshot) => context_status(snapshot),
            Self::Unavailable { .. } => DataStatus::Unavailable,
        }
    }

    /// The context the engine session currently holds, if any.
    pub fn loaded(&self) -> Option<&Arc<CatalogSnapshot>> {
        match self {
            Self::Loaded(snapshot) => Some(snapshot),
            Self::Loading { previous, .. } | Self::Unavailable { previous, .. } => {
                previous.as_ref()
            }
            Self::NotConfigured => None,
        }
    }

    pub fn is_loading(&self) -> bool {
        matches!(self, Self::Loading { .. })
    }
}

/// Plain, factual text for a refused or failed selection.
pub fn failure_text(path: &Path, error: &SessionError) -> String {
    match error {
        SessionError::AbsolutePathRequired => format!(
            "{} is not an absolute path. Enter the full folder path; the launch folder is never used.",
            path.display()
        ),
        other => format!("{other}."),
    }
}
