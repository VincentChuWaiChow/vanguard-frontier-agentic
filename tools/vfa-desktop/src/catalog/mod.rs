//! Catalog browse model: the six collections, their rows and stable selection.
//!
//! Every count, provider and row comes from the active snapshot's
//! `CatalogStore` (R2.6); relationships use the store's own lookups. Rows of
//! the five catalog files come from the engine's search result in the
//! engine's order (design D2): ranked for agents and skills, ID order for the
//! others.

pub mod details;
pub mod filters;
pub mod freshness;
pub mod search;

use vfa_engine::catalog::store::CatalogStore;
use vfa_engine::engine::catalog::EntityId;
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

    /// The engine collection searched for this view. Providers are derived
    /// by the Desktop from agents and are not an engine collection.
    pub fn kind(self) -> Option<CollectionKind> {
        match self {
            Self::Providers => None,
            other => Some(other.source()),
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

/// Every row of a collection, for counts and for the Providers view. Shown
/// rows of the catalog files come from search results instead.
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

/// The display title of one engine entity, if the active data holds it.
fn title(store: &CatalogStore, entity: &EntityId) -> Option<String> {
    let id = entity.id.as_str();
    let title = match entity.collection {
        CollectionKind::Agents => store.agent_by_id(id)?.name.as_str(),
        CollectionKind::Skills => store.skill_by_id(id)?.name.as_str(),
        CollectionKind::Roles => store.roles.get(id)?.label.as_str(),
        CollectionKind::McpReferences => store.mcp_refs.iter().find(|m| m.id == id)?.name.as_str(),
        CollectionKind::Rules => store.rules.iter().find(|r| r.id == id)?.name.as_str(),
        CollectionKind::Integrity => return None,
    };
    Some(details::inert(title))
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
    /// The shown rows wait for the engine's search result.
    pending: bool,
    /// The newest search sequence shown; an older one is never applied.
    shown_sequence: u64,
}

impl Default for CatalogBrowser {
    fn default() -> Self {
        Self {
            bound: None,
            collection: Collection::Agents,
            selected: None,
            rows: Vec::new(),
            pending: false,
            shown_sequence: 0,
        }
    }
}

impl CatalogBrowser {
    /// Bind to a published snapshot. A new context epoch starts over (R1.4).
    /// A new revision of the same context keeps the shown rows until the
    /// engine's search result for it arrives.
    pub fn sync(&mut self, snapshot: &CatalogSnapshot) {
        let bound = (snapshot.context().epoch(), snapshot.revision());
        if self.bound == Some(bound) {
            return;
        }
        if self.bound.map(|(epoch, _)| epoch) != Some(bound.0) {
            let shown_sequence = self.shown_sequence;
            *self = Self {
                shown_sequence,
                ..Self::default()
            };
        }
        self.bound = Some(bound);
        self.load_rows(snapshot);
    }

    pub fn clear(&mut self) {
        *self = Self {
            shown_sequence: self.shown_sequence,
            ..Self::default()
        };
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

    /// True while the shown rows wait for a search result.
    pub fn is_pending(&self) -> bool {
        self.pending
    }

    /// Show another collection. A selection belongs to the collection it was
    /// made in, so switching clears it rather than leaving stale details.
    pub fn show(&mut self, collection: Collection, snapshot: &CatalogSnapshot) {
        if collection != self.collection {
            self.selected = None;
            self.rows.clear();
        }
        self.collection = collection;
        self.load_rows(snapshot);
    }

    /// Providers are listed directly; the other views wait for a search.
    fn load_rows(&mut self, snapshot: &CatalogSnapshot) {
        if self.collection == Collection::Providers {
            self.rows = rows(snapshot.catalog(), Collection::Providers);
            self.pending = false;
            if self.selected.is_some() && self.selected_index().is_none() {
                self.selected = None;
            }
        } else {
            self.pending = true;
        }
    }

    /// Mark the shown rows as waiting for a new search result.
    pub fn await_search(&mut self) {
        if self.collection != Collection::Providers {
            self.pending = true;
        }
    }

    /// Apply the engine's newest accepted result for the shown collection.
    /// `collection` is the one the request searched. Returns false, changing
    /// nothing, for an older sequence or a result of another collection (an
    /// empty result names no collection of its own).
    pub fn publish(
        &mut self,
        snapshot: &CatalogSnapshot,
        sequence: u64,
        collection: CollectionKind,
        entities: &[EntityId],
        selection: Option<&EntityId>,
    ) -> bool {
        if self.collection.kind() != Some(collection)
            || sequence <= self.shown_sequence
            || entities.iter().any(|e| e.collection != collection)
        {
            return false;
        }
        self.shown_sequence = sequence;
        let store = snapshot.catalog();
        self.rows = entities
            .iter()
            .filter_map(|entity| {
                Some(Row {
                    title: title(store, entity)?,
                    id: entity.id.clone(),
                })
            })
            .collect();
        self.pending = false;
        self.set_selection(selection);
        true
    }

    /// Mirror the engine's selection; a selection of another collection or
    /// of no shown row is no selection. The Providers view keeps its own.
    pub fn set_selection(&mut self, selection: Option<&EntityId>) {
        if self.collection.kind().is_none() {
            return;
        }
        self.selected = selection
            .filter(|entity| Some(entity.collection) == self.collection.kind())
            .filter(|entity| self.rows.iter().any(|row| row.id == entity.id))
            .map(|entity| Selection {
                collection: self.collection,
                id: entity.id.clone(),
            });
    }

    /// The shown row index of the selection, if it is in this collection.
    pub fn selected_index(&self) -> Option<usize> {
        let selection = self.selected.as_ref()?;
        if selection.collection != self.collection {
            return None;
        }
        self.rows.iter().position(|row| row.id == selection.id)
    }

    /// The engine entity for a shown row, or `None` for the Providers view.
    pub fn entity(&self, id: &str) -> Option<EntityId> {
        let kind = self.collection.kind()?;
        self.rows.iter().any(|row| row.id == id).then(|| EntityId {
            collection: kind,
            id: id.to_string(),
        })
    }

    /// Select a provider of the Providers view; any other view selects
    /// through the engine.
    pub fn select_provider(&mut self, id: &str) {
        if self.collection == Collection::Providers {
            self.selected = self.rows.iter().any(|row| row.id == id).then(|| Selection {
                collection: Collection::Providers,
                id: id.to_string(),
            });
        }
    }
}
