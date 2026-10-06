//! Where each definition of the effective catalogue comes from, DERIVED from data the store already
//! keeps (nothing new is persisted): the upstream baseline of the installed package (what the last
//! package said), and the embedded reference seed (what a first run installs).
//!
//! - `PACKAGE`: the installed package's baseline has it. `locally_modified` when the stored
//!   definition differs from that baseline (a future edit, or a conflict kept by an update).
//! - `SEED`: only the embedded seed has it. `locally_modified` when it differs from the seed.
//! - `LOCAL`: neither has it: content that exists only in this catalogue (custom content).
//!
//! Archived is not a provenance and is not represented yet: it arrives, with its own stored
//! marker, in the Archive milestone (see docs/39). Comparisons use the canonical JSON
//! (`catalogue_update::canonical_document`), the same rule package updates compare with.
use crate::{
    AppResult,
    catalogue::{CatalogueSnapshot, entry},
    catalogue_update::{canonical_document, canonical_value},
};
use domain::ContentId;
use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ContentOrigin {
    Package,
    Seed,
    Local,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ContentProvenance {
    pub id: ContentId,
    pub origin: ContentOrigin,
    /// The stored definition differs from the one its origin provided (always false for LOCAL).
    pub locally_modified: bool,
}

fn documents_by_id(contents: &Value) -> BTreeMap<String, Value> {
    contents
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|doc| {
            let mut doc = doc.clone();
            canonical_value(&mut doc);
            Some((doc.get("id")?.as_str()?.to_owned(), doc))
        })
        .collect()
}

/// The provenance of every definition of `snapshot`, in catalogue order. `baseline` is the
/// upstream snapshot of the installed package (`snapshot.info.id`), as the store keeps it.
pub fn content_provenance(
    snapshot: &CatalogueSnapshot,
    baseline: Option<&Value>,
    seed: Option<&CatalogueSnapshot>,
) -> AppResult<Vec<ContentProvenance>> {
    let from_package = baseline
        .map(|b| documents_by_id(&b["contents"]))
        .unwrap_or_default();
    let from_seed = seed
        .map(|s| -> AppResult<_> { Ok(documents_by_id(&serde_json::to_value(&s.contents)?)) })
        .transpose()?
        .unwrap_or_default();
    snapshot
        .contents
        .iter()
        .map(|content| {
            let id = entry(content).id;
            let current = canonical_document(content)?;
            let (origin, locally_modified) = if let Some(original) = from_package.get(&id.0) {
                (ContentOrigin::Package, original != &current)
            } else if let Some(original) = from_seed.get(&id.0) {
                (ContentOrigin::Seed, original != &current)
            } else {
                (ContentOrigin::Local, false)
            };
            Ok(ContentProvenance {
                id,
                origin,
                locally_modified,
            })
        })
        .collect()
}
