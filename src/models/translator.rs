use serde::{Deserialize, Serialize};
use strum::Display;

#[derive(Debug, Clone, Serialize)]
pub struct TranslateRequest {
    pub payload: TranslatePayload,
}

#[derive(Debug, Clone, Serialize, Deserialize, Display)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum TranslatePayload {
    Label { payload: LabelPayload },
    Query { payload: QueryPayload },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LabelPayload {
    pub label_id: u64,
    pub label_membership: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryPayload {
    pub query: String,
}

/// Kinds of identifiers supported by Fleet's translation service.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum IdentifierKind {
    /// User email address.
    User,
    /// Label name.
    Label,
    /// Fleet name, sent as the legacy team identifier type.
    Team,
    /// Hostname, serial number or UUID.
    Host,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct IdentifierPayload {
    identifier: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<u64>,
}

/// An identifier and the numeric ID, if found by Fleet.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Translation {
    #[serde(rename = "type")]
    kind: IdentifierKind,
    payload: IdentifierPayload,
}

impl Translation {
    /// Build a lookup. The numeric ID is returned by the server.
    pub fn new(kind: IdentifierKind, identifier: impl Into<String>) -> Self {
        Self {
            kind,
            payload: IdentifierPayload {
                identifier: identifier.into(),
                id: None,
            },
        }
    }
    /// Kind of resource being looked up.
    pub fn kind(&self) -> IdentifierKind {
        self.kind
    }
    /// Identifier supplied in the request.
    pub fn identifier(&self) -> &str {
        &self.payload.identifier
    }
    /// Resolved resource ID. Missing or zero IDs indicate no match.
    pub fn id(&self) -> Option<u64> {
        self.payload.id.filter(|id| *id != 0)
    }
}

#[derive(Serialize)]
pub(crate) struct TranslationBatch<'a> {
    pub list: &'a [Translation],
}

/// The identifier list returned by Fleet, or a legacy query translation.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(transparent)]
pub struct TranslateResponse(TranslationBody);

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
enum TranslationBody {
    Identifiers { list: Vec<Translation> },
    Query { translated_query: String },
}

impl TranslateResponse {
    /// Legacy query result, empty for identifier responses.
    pub fn translated_query(&self) -> &str {
        match &self.0 {
            TranslationBody::Query { translated_query } => translated_query,
            TranslationBody::Identifiers { .. } => "",
        }
    }

    /// Resolved identifiers in response order.
    pub fn list(&self) -> &[Translation] {
        match &self.0 {
            TranslationBody::Identifiers { list } => list,
            TranslationBody::Query { .. } => &[],
        }
    }
}
