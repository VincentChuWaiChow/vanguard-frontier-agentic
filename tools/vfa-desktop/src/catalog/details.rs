//! Entity details as labelled fields: catalog metadata plus relationships
//! resolved through the engine store. Absent optional metadata is shown as
//! unavailable, never filled in (R2.3). A relationship whose target
//! collection did not load is unavailable, not "none" or "missing" (R2.4).
//! All catalog text is inert (R15.6).

use std::fmt::Display;

use vfa_engine::catalog::store::CatalogStore;
use vfa_engine::engine::snapshot::CatalogSnapshot;

use super::{Collection, Selection, by_id, status};
use crate::checkout_picker::DataStatus;

pub const UNAVAILABLE: &str = "Unavailable (not in the catalog)";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Text(String),
    /// Optional metadata the catalog does not provide.
    Unavailable,
    /// A list that may legitimately be empty.
    List(Vec<String>),
    /// Referenced IDs resolved against `target`, whose status qualifies them.
    Relations {
        items: Vec<(String, bool)>,
        target: Collection,
        target_status: DataStatus,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    pub label: &'static str,
    pub value: Value,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Details {
    pub title: String,
    pub fields: Vec<Field>,
}

impl Value {
    pub fn is_unavailable(&self) -> bool {
        match self {
            Self::Unavailable => true,
            Self::Relations { target_status, .. } => *target_status == DataStatus::Unavailable,
            _ => false,
        }
    }

    /// Plain text for display and for the accessible name.
    pub fn display(&self) -> String {
        match self {
            Self::Text(text) => text.clone(),
            Self::Unavailable => UNAVAILABLE.into(),
            Self::List(items) if items.is_empty() => "None".into(),
            Self::List(items) => items.join(", "),
            Self::Relations {
                target,
                target_status: DataStatus::Unavailable,
                ..
            } => format!(
                "Unavailable ({} did not load from this checkout)",
                target.name()
            ),
            Self::Relations {
                items,
                target,
                target_status,
            } => {
                // A relation into incomplete data is not a fact about the catalog.
                let complete = matches!(target_status, DataStatus::Current | DataStatus::Empty);
                let mut text = if items.is_empty() {
                    "None".to_string()
                } else {
                    items
                        .iter()
                        .map(|(id, found)| match (found, complete) {
                            (true, _) => id.clone(),
                            (false, true) => format!("{id} (missing from the catalog)"),
                            (false, false) => format!("{id} (not found)"),
                        })
                        .collect::<Vec<_>>()
                        .join(", ")
                };
                if !complete {
                    text.push_str(&format!(" ({} is {})", target.name(), target_status.word()));
                }
                text
            }
        }
    }
}

/// Bidirectional and invisible format characters that can disguise text.
fn is_disguising_format(c: char) -> bool {
    matches!(
        c as u32,
        0x061C | 0x200B | 0x200E..=0x200F | 0x202A..=0x202E | 0x2060..=0x2064 | 0x2066..=0x2069 | 0xFEFF
    )
}

/// Catalog text is display data only. Tab, line feed and carriage return
/// pass, as the engine accepts them; every other control character and every
/// bidirectional or invisible format character is shown as a visible `\u{..}`
/// code. Links and markup stay plain text.
pub fn inert(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if (c.is_control() && !matches!(c, '\t' | '\n' | '\r')) || is_disguising_format(c) {
            out.push_str(&format!("\\u{{{:x}}}", c as u32));
        } else {
            out.push(c);
        }
    }
    out
}

/// The engine's own display name for a model enum value.
fn wire<T: Display>(value: &T) -> String {
    value.to_string()
}

fn text(label: &'static str, value: &str) -> Field {
    Field {
        label,
        value: Value::Text(inert(value)),
    }
}

fn optional(label: &'static str, value: Option<String>) -> Field {
    Field {
        label,
        value: value.map_or(Value::Unavailable, |v| Value::Text(inert(&v))),
    }
}

fn list<I: IntoIterator<Item = String>>(label: &'static str, items: I) -> Field {
    Field {
        label,
        value: Value::List(items.into_iter().map(|i| inert(&i)).collect()),
    }
}

fn optional_list(label: &'static str, items: Option<&Vec<String>>) -> Field {
    match items {
        Some(items) => list(label, items.iter().cloned()),
        None => Field {
            label,
            value: Value::Unavailable,
        },
    }
}

/// Free-form JSON metadata, shown compactly as inert text.
fn optional_json<T: Display>(label: &'static str, value: Option<&T>) -> Field {
    optional(label, value.map(|v| v.to_string()))
}

fn flag(value: bool) -> String {
    if value { "yes" } else { "no" }.to_string()
}

/// D2 order for derived lists: case-insensitive ID, then exact ID.
fn ordered(mut ids: Vec<String>) -> Vec<String> {
    ids.sort_by(|a, b| by_id(a, b));
    ids
}

struct Resolver<'a> {
    snapshot: &'a CatalogSnapshot,
    store: &'a CatalogStore,
}

impl Resolver<'_> {
    fn found(&self, target: Collection, id: &str) -> bool {
        match target {
            Collection::Agents => self.store.agent_by_id(id).is_some(),
            Collection::Skills => self.store.skill_by_id(id).is_some(),
            Collection::Roles => self.store.roles.contains_key(id),
            Collection::Providers => self.store.provider_names().iter().any(|p| p == id),
            Collection::McpReferences => self.store.mcp_refs.iter().any(|m| m.id == id),
            Collection::Rules => self.store.rules.iter().any(|r| r.id == id),
        }
    }

    fn relations(&self, label: &'static str, ids: &[String], target: Collection) -> Field {
        Field {
            label,
            value: Value::Relations {
                items: ids
                    .iter()
                    .map(|id| (inert(id), self.found(target, id)))
                    .collect(),
                target,
                target_status: status(self.snapshot, target).0,
            },
        }
    }

    fn optional_relations(
        &self,
        label: &'static str,
        ids: Option<&Vec<String>>,
        target: Collection,
    ) -> Field {
        match ids {
            Some(ids) => self.relations(label, ids, target),
            None => Field {
                label,
                value: Value::Unavailable,
            },
        }
    }

    /// A reverse lookup is computed from `source`: incomplete source data
    /// qualifies the result the same way as a forward reference.
    fn derived(&self, label: &'static str, ids: Vec<String>, source: Collection) -> Field {
        self.relations(label, &ordered(ids), source)
    }
}

/// Details for a selection in the active snapshot, or `None` when it no longer exists.
pub fn details(snapshot: &CatalogSnapshot, selection: &Selection) -> Option<Details> {
    let store = snapshot.catalog();
    let r = Resolver { snapshot, store };
    let id = selection.id.as_str();
    let (title, fields) = match selection.collection {
        Collection::Agents => {
            let a = store.agent_by_id(id)?;
            let roles = store
                .roles_containing_agent(id)
                .into_iter()
                .map(str::to_string)
                .collect();
            let mut variants: Vec<String> = a
                .harness_variants
                .iter()
                .map(|(h, v)| format!("{h}: {v}"))
                .collect();
            variants.sort();
            (
                &a.name,
                vec![
                    text("ID", &a.id),
                    text("Type", &wire(&a.entity_type)),
                    text("Provider", &wire(&a.provider)),
                    list("Harnesses", a.harnesses.iter().map(wire)),
                    text("Summary", &a.summary),
                    text("Source type", &wire(&a.source_type)),
                    list("Official docs", a.official_docs.iter().cloned()),
                    text("Security notes", &a.security_notes),
                    text("Last verified", &a.last_verified),
                    text("Path", &a.path),
                    optional("Execution tier", a.execution_tier.as_ref().map(wire)),
                    optional("Lifecycle", a.lifecycle.as_ref().map(wire)),
                    optional("Author", a.author.clone()),
                    optional("Version", a.version.clone()),
                    list("Harness variants", variants),
                    optional_json("Provider coverage", a.provider_coverage.as_ref()),
                    r.relations("Companion skills", &a.companion_skills, Collection::Skills),
                    r.derived("Install roles", roles, Collection::Roles),
                ],
            )
        }
        Collection::Skills => {
            let s = store.skill_by_id(id)?;
            let agents = store
                .agents_with_skill(id)
                .into_iter()
                .map(|a| a.id.clone())
                .collect();
            (
                &s.name,
                vec![
                    text("ID", &s.id),
                    text("Type", &wire(&s.entity_type)),
                    text("Provider", &wire(&s.provider)),
                    list("Harnesses", s.harnesses.iter().map(wire)),
                    text("Summary", &s.summary),
                    text("Source type", &wire(&s.source_type)),
                    list("Official docs", s.official_docs.iter().cloned()),
                    text("Security notes", &s.security_notes),
                    text("Last verified", &s.last_verified),
                    text("Path", &s.path),
                    optional("Category", s.category.clone()),
                    optional("Execution tier", s.execution_tier.clone()),
                    optional("Lifecycle", s.lifecycle.clone()),
                    optional("Author", s.author.clone()),
                    optional("Version", s.version.clone()),
                    optional("Source attribution", s.source_attribution.clone()),
                    optional("Verify before merge", s.verify_before_merge.clone()),
                    optional("Production allowed", s.production_allowed.map(flag)),
                    optional("Sandbox only", s.sandbox_only.map(flag)),
                    optional_json("Run-as permissions", s.run_as_permissions.as_ref()),
                    optional_list("MCP servers", s.mcp_servers.as_ref()),
                    optional_list("OAuth scopes", s.oauth_scopes.as_ref()),
                    optional_list("Certifications", s.certifications.as_ref()),
                    r.optional_relations(
                        "Companion agents",
                        s.companion_agents.as_ref(),
                        Collection::Agents,
                    ),
                    r.optional_relations(
                        "Companion skills",
                        s.companion_skills.as_ref(),
                        Collection::Skills,
                    ),
                    r.optional_relations(
                        "Companion review skills",
                        s.companion_review_skills.as_ref(),
                        Collection::Skills,
                    ),
                    r.optional_relations(
                        "Feeds skills",
                        s.feeds_skills.as_ref(),
                        Collection::Skills,
                    ),
                    r.derived("Agents using this skill", agents, Collection::Agents),
                ],
            )
        }
        Collection::Roles => {
            let role = store.roles.get(id)?;
            (
                &role.label,
                vec![
                    text("ID", id),
                    text("Description", &role.description),
                    r.relations("Agents", &role.agents, Collection::Agents),
                    r.relations("Skills", &role.skills, Collection::Skills),
                ],
            )
        }
        Collection::Providers => {
            if !r.found(Collection::Providers, id) {
                return None;
            }
            let agents = store
                .agents_by_provider(id)
                .into_iter()
                .map(|a| a.id.clone())
                .collect();
            let skills = store
                .skills
                .iter()
                .filter(|s| wire(&s.provider) == id)
                .map(|s| s.id.clone())
                .collect();
            return Some(Details {
                title: inert(id),
                fields: vec![
                    text("Provider", id),
                    r.derived("Agents", agents, Collection::Agents),
                    r.derived("Skills", skills, Collection::Skills),
                ],
            });
        }
        Collection::McpReferences => {
            let m = store.mcp_refs.iter().find(|m| m.id == id)?;
            let trust = m.trust_matrix.as_ref();
            (
                &m.name,
                vec![
                    text("ID", &m.id),
                    text("Type", &wire(&m.entity_type)),
                    text("Provider", &wire(&m.provider)),
                    list("Harnesses", m.harnesses.iter().map(wire)),
                    text("Summary", &m.summary),
                    text("Source type", &wire(&m.source_type)),
                    list("Official docs", m.official_docs.iter().cloned()),
                    text("Vendor", &m.vendor),
                    text("Official project", &m.official_project_url),
                    text("Auth model", &m.auth_model),
                    text("Install example", &m.install_example),
                    text("Unofficial warning", &m.unofficial_warning),
                    text("Security notes", &m.security_notes),
                    text("Last verified", &m.last_verified),
                    text("Path", &m.path),
                    optional("Mutation capable", trust.map(|t| flag(t.mutation_capable))),
                    optional("Requires egress", trust.map(|t| flag(t.requires_egress))),
                    optional(
                        "Requires credentials",
                        trust.map(|t| flag(t.requires_credentials)),
                    ),
                    optional("Signed release", trust.map(|t| wire(&t.signed_release))),
                    optional("Pin strategy", trust.map(|t| wire(&t.pin_strategy))),
                ],
            )
        }
        Collection::Rules => {
            let rule = store.rules.iter().find(|rule| rule.id == id)?;
            (
                &rule.name,
                vec![
                    text("ID", &rule.id),
                    text("Type", &wire(&rule.entity_type)),
                    text("Provider", &wire(&rule.provider)),
                    list("Harnesses", rule.harnesses.iter().map(wire)),
                    text("Summary", &rule.summary),
                    text("Source type", &wire(&rule.source_type)),
                    list("Official docs", rule.official_docs.iter().cloned()),
                    text("Security notes", &rule.security_notes),
                    text("Last verified", &rule.last_verified),
                    text("Path", &rule.path),
                    optional("Author", rule.author.clone()),
                ],
            )
        }
    };
    Some(Details {
        title: inert(title),
        fields,
    })
}
