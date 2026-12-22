//! Query text and provider/harness filters for the shown collection
//! (task 6.3, R3.2-R3.4, R3.7). Matching and intersection stay in the engine;
//! this module only states what the operator chose and says it back.

use vfa_engine::catalog::store::CatalogStore;
use vfa_engine::engine::catalog::SearchQuery;
use vfa_engine::engine::snapshot::CollectionKind;

use super::Collection;
use super::details::inert;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Filters {
    /// Kept exactly as typed, Unicode included (R3.7).
    pub text: String,
    pub provider: Option<String>,
    pub harness: Option<String>,
}

impl Filters {
    pub fn query(&self, collection: CollectionKind) -> SearchQuery {
        SearchQuery {
            collection,
            text: self.text.clone(),
            provider: self.provider.clone(),
            harness: self.harness.clone(),
        }
    }

    /// A provider or harness choice is active.
    pub fn narrows(&self) -> bool {
        self.provider.is_some() || self.harness.is_some()
    }

    pub fn is_empty(&self) -> bool {
        self.text.is_empty() && !self.narrows()
    }

    /// Drop a chosen value the active data no longer offers, so a reload
    /// never leaves a filter that cannot be seen or changed. Returns a
    /// sentence for each dropped value.
    pub fn retain_offered(&mut self, options: &Options) -> Vec<String> {
        let mut dropped = Vec::new();
        if let Some(provider) = &self.provider
            && !options.providers.contains(provider)
        {
            dropped.push(format!(
                "Provider filter {} was cleared: this data has no such provider.",
                inert(provider)
            ));
            self.provider = None;
        }
        if let Some(harness) = &self.harness
            && !options.harnesses.contains(harness)
        {
            dropped.push(format!(
                "Harness filter {} was cleared: this data has no such harness.",
                inert(harness)
            ));
            self.harness = None;
        }
        dropped
    }

    /// Plain words for the active criteria, for no-match text.
    fn criteria(&self) -> String {
        let mut parts = Vec::new();
        if !self.text.is_empty() {
            parts.push(format!("\"{}\"", inert(&self.text)));
        }
        if let Some(provider) = &self.provider {
            parts.push(format!("provider {}", inert(provider)));
        }
        if let Some(harness) = &self.harness {
            parts.push(format!("harness {}", inert(harness)));
        }
        parts.join(" and ")
    }
}

/// Choices offered for the filters, from the active data (R2.6). The engine
/// derives them from agents only; see the 6.3 decision record.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Options {
    pub providers: Vec<String>,
    pub harnesses: Vec<String>,
}

impl Options {
    pub fn from_store(store: &CatalogStore) -> Self {
        Self {
            providers: store.provider_names(),
            harnesses: store.harness_names(),
        }
    }
}

/// The explicit state for a search that matched nothing (R3.4). The query
/// stays editable; this only says why the list is empty.
pub fn no_match(collection: Collection, filters: &Filters) -> String {
    let name = collection.name();
    if collection == Collection::Roles && filters.narrows() {
        return format!(
            "NO MATCH: {name} have no provider or harness, so a provider or harness \
             filter excludes every role. Clear those filters to see them."
        );
    }
    format!(
        "NO MATCH: no {} match {}. Change the search or clear the filters.",
        name.to_lowercase(),
        filters.criteria()
    )
}
