//! Catalog browse model: the six collections, their rows and stable selection.
//!
//! Every count, provider and row comes from the active snapshot's
//! `CatalogStore` (R2.6); relationships use the store's own lookups.

pub mod details;

use vfa_engine::catalog::store::CatalogStore;
use vfa_engine::engine::snapshot::{CatalogSnapshot, CollectionKind, CollectionStatus};

use crate::checkout_picker::DataStatus;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Collection {
    Agents,
    Skills,
    Roles,
    Providers,
    McpReferences,
    Rules,
}

impl Collection {
    pub const ALL: [Collection; 6] = [
        Self::Agents,
        Self::Skills,
        Self::Roles,
        Self::Providers,
        Self::McpReferences,
        Self::Rules,
    ];

    /// Stable fragment for element IDs.
    pub fn key(self) -> &'static str {
        match self {
            Self::Agents => "agents",
            Self::Skills => "skills",
            Self::Roles => "roles",
            Self::Providers => "providers",
            Self::McpReferences => "mcp",
            Self::Rules => "rules",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Agents => "Agents",
            Self::Skills => "Skills",
            Self::Roles => "Install roles",
            Self::Providers => "Providers",
            Self::McpReferences => "MCP references",
            Self::Rules => "Rules",
        }
    }

    /// The catalog file the collection is read from. Providers are the
    /// distinct providers of agents, so they share the agents file's status.
    fn source(self) -> CollectionKind {
        match self {
            Self::Agents | Self::Providers => CollectionKind::Agents,
            Self::Skills => CollectionKind::Skills,
            Self::Roles => CollectionKind::Roles,
            Self::McpReferences => CollectionKind::McpReferences,
            Self::Rules => CollectionKind::Rules,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub id: String,
    pub title: String,
}

/// Rows in case-insensitive ID order, then exact ID, as design D2 orders the
/// unranked collections. Display text passes through `details::inert`.
pub fn rows(store: &CatalogStore, collection: Collection) -> Vec<Row> {
    let row = |id: &str, title: &str| Row {
        id: id.to_string(),
        title: details::inert(title),
    };
    let mut rows: Vec<Row> = match collection {
        Collection::Agents => store.agents.iter().map(|a| row(&a.id, &a.name)).collect(),
        Collection::Skills => store.skills.iter().map(|s| row(&s.id, &s.name)).collect(),
        Collection::Roles => store
            .roles
            .iter()
            .map(|(id, role)| row(id, &role.label))
            .collect(),
        Collection::Providers => store.provider_names().iter().map(|p| row(p, p)).collect(),
        Collection::McpReferences => store.mcp_refs.iter().map(|m| row(&m.id, &m.name)).collect(),
        Collection::Rules => store.rules.iter().map(|r| row(&r.id, &r.name)).collect(),
    };
    rows.sort_by(|a, b| by_id(&a.id, &b.id));
    rows
}

/// Design D2's order: case-insensitive ID, then exact ID.
pub(crate) fn by_id(a: &str, b: &str) -> std::cmp::Ordering {
    a.to_lowercase()
        .cmp(&b.to_lowercase())
        .then_with(|| a.cmp(b))
}

/// The collection's status and its record count in the active data.
pub fn status(snapshot: &CatalogSnapshot, collection: Collection) -> (DataStatus, usize) {
    let state = snapshot.collection(collection.source());
    let count = rows(snapshot.catalog(), collection).len();
    let status = match (collection, state.status) {
        // No agents loaded means no providers can be derived either.
        (Collection::Providers, CollectionStatus::Current) if count == 0 => DataStatus::Empty,
        (_, status) => status.into(),
    };
    (status, count)
}

/// Selection is `(collection, stable ID)`, never a list index (design D2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selection {
    pub collection: Collection,
    pub id: String,
}

/// Browse state bound to one context epoch and content revision.
#[derive(Debug)]
pub struct CatalogBrowser {
    bound: Option<(u64, u64)>,
    collection: Collection,
    selected: Option<Selection>,
    rows: Vec<Row>,
}

impl Default for CatalogBrowser {
    fn default() -> Self {
        Self {
            bound: None,
            collection: Collection::Agents,
            selected: None,
            rows: Vec::new(),
        }
    }
}

impl CatalogBrowser {
    /// Bind to a published snapshot. A new context epoch starts over (R1.4);
    /// a new revision of the same context keeps a selection that still exists.
    pub fn sync(&mut self, snapshot: &CatalogSnapshot) {
        let bound = (snapshot.context().epoch(), snapshot.revision());
        if self.bound == Some(bound) {
            return;
        }
        if self.bound.map(|(epoch, _)| epoch) != Some(bound.0) {
            *self = Self::default();
        }
        self.bound = Some(bound);
        self.rows = rows(snapshot.catalog(), self.collection);
        self.drop_missing_selection();
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn collection(&self) -> Collection {
        self.collection
    }

    pub fn rows(&self) -> &[Row] {
        &self.rows
    }

    pub fn selected(&self) -> Option<&Selection> {
        self.selected.as_ref()
    }

    /// Show another collection. A selection belongs to the collection it was
    /// made in, so switching clears it rather than leaving stale details.
    pub fn show(&mut self, collection: Collection, snapshot: &CatalogSnapshot) {
        if collection != self.collection {
            self.selected = None;
        }
        self.collection = collection;
        self.rows = rows(snapshot.catalog(), collection);
    }

    /// The shown row index of the selection, if it is in this collection.
    pub fn selected_index(&self) -> Option<usize> {
        let selection = self.selected.as_ref()?;
        if selection.collection != self.collection {
            return None;
        }
        self.rows.iter().position(|row| row.id == selection.id)
    }

    /// Select an ID of the shown collection; an unknown ID selects nothing.
    pub fn select(&mut self, id: &str) {
        self.selected = self.rows.iter().any(|row| row.id == id).then(|| Selection {
            collection: self.collection,
            id: id.to_string(),
        });
    }

    fn drop_missing_selection(&mut self) {
        if self.selected.is_some() && self.selected_index().is_none() {
            self.selected = None;
        }
    }
}
