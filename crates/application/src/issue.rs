//! The one shape every catalogue check reports in: what the Audit lists today and what a Draft
//! will be validated with. Existing validators keep returning their error strings; adapters in
//! `catalogue_audit` and `content_issues` turn them into issues without changing what they accept.
//! Only `Error` blocks: a warning or an info never makes valid content invalid.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Severity {
    /// The catalogue (or the draft) would be refused, or a part of it cannot work at all.
    Error,
    /// Valid, but probably not what was meant: unknown vocabulary, dangling references, missing
    /// images or texts. Never blocking.
    Warning,
    /// Facts worth knowing: coverage, provenance, user data that no longer resolves.
    Info,
}

/// What an issue is about, so that a list can be grouped and filtered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum IssueScope {
    Catalogue,
    Ninja,
    Equipment,
    Accessory,
    Asset,
    UserData,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValidationIssue {
    pub severity: Severity,
    /// Stable, SCREAMING_SNAKE_CASE; never reworded once published.
    pub code: String,
    pub scope: IssueScope,
    /// The thing the issue is about: a definition, a piece, an asset, a saved record.
    pub entity_id: Option<String>,
    pub entity_name: Option<String>,
    /// The catalogue entry (Library) that holds `entity_id`, when there is one: a piece's set.
    pub content_id: Option<String>,
    /// Where inside it: a JSON pointer into the definition (`/skills/0/effects/2/trigger`) or a
    /// media path.
    pub path: Option<String>,
    pub message: String,
    /// Supporting content quoted from the data itself (for example the text of each pending
    /// editorial note), one entry each; empty when the message says everything.
    #[serde(default)]
    pub details: Vec<String>,
    /// The recorded entries the issue is about, exactly as the data holds them (each with its JSON
    /// pointer), for a reader to see every field: for example each pending editorial note.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub records: Vec<RecordedEntry>,
}
/// One entry of the data, untouched: where it is and its value.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecordedEntry {
    /// JSON pointer inside the definition.
    pub path: String,
    pub value: serde_json::Value,
}
impl ValidationIssue {
    pub fn new(
        severity: Severity,
        code: &str,
        scope: IssueScope,
        message: impl Into<String>,
    ) -> Self {
        Self {
            severity,
            code: code.into(),
            scope,
            entity_id: None,
            entity_name: None,
            content_id: None,
            path: None,
            message: message.into(),
            details: Vec::new(),
            records: Vec::new(),
        }
    }
    pub fn error(code: &str, scope: IssueScope, message: impl Into<String>) -> Self {
        Self::new(Severity::Error, code, scope, message)
    }
    pub fn warning(code: &str, scope: IssueScope, message: impl Into<String>) -> Self {
        Self::new(Severity::Warning, code, scope, message)
    }
    pub fn info(code: &str, scope: IssueScope, message: impl Into<String>) -> Self {
        Self::new(Severity::Info, code, scope, message)
    }
    /// An issue built from an existing validator's error message.
    pub fn from_error(code: &str, scope: IssueScope, error: impl std::fmt::Display) -> Self {
        Self::error(code, scope, error.to_string())
    }
    pub fn entity(mut self, id: impl Into<String>) -> Self {
        self.entity_id = Some(id.into());
        self
    }
    pub fn named(mut self, name: impl Into<String>) -> Self {
        self.entity_name = Some(name.into());
        self
    }
    pub fn content(mut self, id: impl Into<String>) -> Self {
        self.content_id = Some(id.into());
        self
    }
    pub fn at(mut self, path: impl Into<String>) -> Self {
        self.path = Some(path.into());
        self
    }
    pub fn with_details(mut self, details: impl IntoIterator<Item = String>) -> Self {
        self.details.extend(details);
        self
    }
    pub fn with_records(mut self, records: impl IntoIterator<Item = RecordedEntry>) -> Self {
        self.records.extend(records);
        self
    }
    pub fn blocking(&self) -> bool {
        self.severity == Severity::Error
    }
}
/// Whether any issue would stop the content from being accepted.
pub fn has_errors(issues: &[ValidationIssue]) -> bool {
    issues.iter().any(ValidationIssue::blocking)
}
