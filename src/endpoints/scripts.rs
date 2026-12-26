use crate::client::FleetClient;
use crate::error::Result;
use crate::http::handle_response;
use crate::models::script::*;

const MAX_SCRIPT_SIZE: usize = 1536 * 1024;

/// Endpoint for script-related operations
pub struct ScriptsEndpoint {
    client: FleetClient,
}

impl ScriptsEndpoint {
    pub(crate) fn new(client: FleetClient) -> Self {
        Self { client }
    }

    /// List scripts with optional filters
    pub fn list(&self) -> ListScriptsBuilder<'_> {
        ListScriptsBuilder {
            client: &self.client,
            query: ListScriptsQuery::new(),
        }
    }

    /// Get a specific script by ID
    pub async fn get(&self, script_id: u64) -> Result<GetScriptResponse> {
        let path = crate::paths::script(script_id);
        let request = self.client.request(reqwest::Method::GET, &path)?;
        crate::http::send_request(request, self.client.retry_policy()).await
    }

    /// Create/upload a new script
    pub async fn create(&self, req: CreateScriptRequest) -> Result<CreateScriptResponse> {
        crate::models::common::validate_upload_filename(&req.name)?;
        if req.script_contents.is_empty() {
            return Err(crate::FleetError::Validation(
                "script contents must not be empty".into(),
            ));
        }
        if req.script_contents.len() > MAX_SCRIPT_SIZE {
            return Err(crate::FleetError::Validation(format!(
                "script exceeds Fleet's {MAX_SCRIPT_SIZE}-byte upload limit"
            )));
        }
        let path = crate::paths::SCRIPTS;

        let contents = bytes::Bytes::from(req.script_contents);
        let response = crate::http::send_rebuildable_request(
            || {
                let mut form = reqwest::multipart::Form::new();
                let part = reqwest::multipart::Part::stream_with_length(
                    contents.clone(),
                    contents.len() as u64,
                )
                .file_name(req.name.clone());
                form = form.part("script", part);

                if let Some(fleet_id) = req.team_id {
                    form = form.text("fleet_id", fleet_id.to_string());
                }

                Ok(self
                    .client
                    .request(reqwest::Method::POST, path)?
                    .multipart(form))
            },
            self.client.retry_policy(),
        )
        .await?;
        handle_response(response).await
    }

    /// Replace an existing script's contents.
    pub async fn update(
        &self,
        script_id: u64,
        script: crate::models::common::FileUpload,
    ) -> Result<GetScriptResponse> {
        if script_id == 0 {
            return Err(crate::FleetError::Validation(
                "script_id must be greater than zero".into(),
            ));
        }
        if script.bytes().len() > MAX_SCRIPT_SIZE {
            return Err(crate::FleetError::Validation(format!(
                "script exceeds Fleet's {MAX_SCRIPT_SIZE}-byte upload limit"
            )));
        }
        let path = crate::paths::script(script_id);
        let response = crate::http::send_rebuildable_request(
            || {
                let form = reqwest::multipart::Form::new().part("script", script.to_part()?);
                Ok(self
                    .client
                    .request(reqwest::Method::PATCH, &path)?
                    .multipart(form))
            },
            self.client.retry_policy(),
        )
        .await?;
        handle_response(response).await
    }

    /// Delete a script by ID
    ///
    /// # Errors
    /// Fleet may report a missing script or deny access. Verify the script state
    /// after a timeout before repeating the deletion.
    pub async fn delete(&self, script_id: u64) -> Result<()> {
        let path = crate::paths::script(script_id);
        let request = self.client.request(reqwest::Method::DELETE, &path)?;
        crate::http::send_empty_request(request, self.client.retry_policy()).await
    }

    /// Submit a script and return only the 202 receipt. Poll with [Self::get_result].
    ///
    /// # Errors
    /// Rejects zero IDs. A timeout may follow acceptance, so verify the execution
    /// before repeating a failed submission.
    pub async fn submit(&self, req: RunScriptRequest) -> Result<ScriptReceipt> {
        self.run_request(&req).await
    }

    /// Submit a script, preserving additional fields from older servers.
    /// Prefer [Self::submit] for an acknowledgement. Check optional fields on receipts.
    ///
    /// # Errors
    /// As for [Self::submit]. No polling or resubmission on a decoding error.
    pub async fn run(&self, req: RunScriptRequest) -> Result<ScriptExecutionResult> {
        let mut result: ScriptExecutionResult = self.run_request(&req).await?;
        result.script_id.get_or_insert(req.script_id);
        Ok(result)
    }

    async fn run_request<T: serde::de::DeserializeOwned>(
        &self,
        req: &RunScriptRequest,
    ) -> Result<T> {
        if req.host_id == 0 || req.script_id == 0 {
            return Err(crate::FleetError::Validation(
                "host_id and script_id must be greater than zero".into(),
            ));
        }
        let path = crate::paths::SCRIPTS_RUN;
        let request = self.client.request(reqwest::Method::POST, path)?;
        crate::http::send_request(request.json(req), self.client.retry_policy()).await
    }

    /// Poll an execution. The exit code can be absent while the host is offline.
    ///
    /// # Errors
    /// Rejects invalid execution IDs locally. A missing result can return a
    /// not-found error. Poll again without resubmitting the script.
    pub async fn get_result(&self, execution_id: &str) -> Result<ScriptExecutionResult> {
        if execution_id.trim().is_empty() {
            return Err(crate::FleetError::Validation(
                "execution_id must not be empty".into(),
            ));
        }
        let path = crate::paths::script_results(execution_id)?;
        let request = self.client.request(reqwest::Method::GET, &path)?;
        crate::http::send_request(request, self.client.retry_policy()).await
    }
}

/// Builder for constructing list scripts queries
#[must_use]
pub struct ListScriptsBuilder<'a> {
    client: &'a FleetClient,
    query: ListScriptsQuery,
}

impl<'a> ListScriptsBuilder<'a> {
    pub fn page(mut self, page: u32) -> Self {
        self.query = self.query.page(page);
        self
    }

    pub fn per_page(mut self, per_page: u32) -> Self {
        self.query = self.query.per_page(per_page);
        self
    }

    pub fn team_id(mut self, team_id: u64) -> Self {
        self.query = self.query.team_id(team_id);
        self
    }

    pub fn fleet_id(mut self, fleet_id: u64) -> Self {
        self.query = self.query.fleet_id(fleet_id);
        self
    }

    pub fn after(mut self, after: impl Into<String>) -> Self {
        self.query = self.query.after(after);
        self
    }

    /// Execute the list scripts query
    pub async fn send(self) -> Result<ListScriptsResponse> {
        self.query.validate()?;
        let params = self.query.to_query_params();
        let path = crate::http::append_query_params(crate::paths::SCRIPTS, &params);

        let request = self.client.request(reqwest::Method::GET, &path)?;
        crate::http::send_request(request, self.client.retry_policy()).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_list_scripts_query_builder() {
        let query = ListScriptsQuery::new().page(1).per_page(25).team_id(5);

        let params = query.to_query_params();

        assert!(params.contains(&("page".to_string(), "1".to_string())));
        assert!(params.contains(&("per_page".to_string(), "25".to_string())));
        assert!(params.contains(&("team_id".to_string(), "5".to_string())));
    }
}
