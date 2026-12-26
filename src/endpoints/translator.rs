use crate::client::FleetClient;
use crate::error::Result;
use crate::models::translator::{
    TranslateRequest, TranslateResponse, Translation, TranslationBatch,
};
use crate::paths;

pub struct TranslatorEndpoint<'a> {
    client: &'a FleetClient,
}

impl<'a> TranslatorEndpoint<'a> {
    pub(crate) fn new(client: &'a FleetClient) -> Self {
        Self { client }
    }

    /// Resolve host, user, label or team identifiers with POST /api/v1/fleet/translate.
    ///
    /// # Errors
    /// Empty batches or blank identifiers are rejected before sending.
    pub async fn resolve(&self, list: &[Translation]) -> Result<TranslateResponse> {
        if list.is_empty() || list.iter().any(|item| item.identifier().trim().is_empty()) {
            return Err(crate::FleetError::Validation(
                "nonempty identifiers are required".into(),
            ));
        }
        let request = self
            .client
            .request(reqwest::Method::POST, paths::TRANSLATOR)?
            .json(&TranslationBatch { list });
        crate::http::send_request(request, self.client.retry_policy()).await
    }

    /// Legacy query payload. Current Fleet supports [Self::resolve].
    ///
    /// # Errors
    /// Current Fleet can reject query requests. Use [`Self::resolve`] for identifier
    /// batches.
    #[deprecated(note = "use resolve for Fleet identifier lookups")]
    pub async fn translate(&self, request: &TranslateRequest) -> Result<TranslateResponse> {
        let request_builder = self
            .client
            .request(reqwest::Method::POST, paths::TRANSLATOR)?;
        crate::http::send_request(request_builder.json(request), self.client.retry_policy()).await
    }
}
