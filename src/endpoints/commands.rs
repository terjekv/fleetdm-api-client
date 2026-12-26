use crate::client::FleetClient;
use crate::error::Result;
use crate::models::command::*;
use crate::paths;

/// MDM commands endpoint for managing device commands
pub struct CommandsEndpoint<'a> {
    client: &'a FleetClient,
}

impl<'a> CommandsEndpoint<'a> {
    pub(crate) fn new(client: &'a FleetClient) -> Self {
        Self { client }
    }

    /// Queue a platform payload for host UUIDs. Supply raw XML or JSON bytes.
    /// Fleet expects standard Base64 and limits the complete JSON body to 2 MiB.
    /// Check the receipt for failed targets before polling [Self::command_results].
    ///
    /// # Errors
    /// Empty targets, blank identifiers and oversized inputs fail before sending.
    /// A timeout can occur after acceptance. Check command history before retrying.
    pub async fn enqueue(&self, payload: &[u8], host_uuids: &[String]) -> Result<CommandReceipt> {
        use base64::Engine;
        const LIMIT: usize = 2 * 1024 * 1024;
        if payload.is_empty()
            || host_uuids.is_empty()
            || host_uuids.iter().any(|id| id.trim().is_empty())
        {
            return Err(crate::FleetError::Validation(
                "command payload and host UUIDs are required".into(),
            ));
        }
        if payload.len() > LIMIT * 3 / 4 {
            return Err(crate::FleetError::Validation(
                "MDM command exceeds 2 MiB".into(),
            ));
        }
        let body = serde_json::to_vec(&EnqueueCommand {
            command: base64::engine::general_purpose::STANDARD.encode(payload),
            host_uuids,
        })?;
        if body.len() > LIMIT {
            return Err(crate::FleetError::Validation(
                "MDM command exceeds 2 MiB".into(),
            ));
        }
        let request = self
            .client
            .request(reqwest::Method::POST, paths::COMMANDS_RUN)?
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .body(body);
        let receipt: CommandReceipt =
            crate::http::send_request(request, self.client.retry_policy()).await?;
        if receipt.command_uuid().is_none_or(|id| id.trim().is_empty())
            && receipt.failed_uuids().is_empty()
        {
            return Err(crate::FleetError::Serialization(
                "command response omitted both the command UUID and failed targets".into(),
            ));
        }
        Ok(receipt)
    }

    /// Legacy numeric-ID request. Use [Self::enqueue] for Fleet's UUID-based API.
    ///
    /// # Errors
    /// Rejects blank commands and empty target lists. Current Fleet can reject the
    /// numeric-ID format.
    #[deprecated(note = "use enqueue with a raw payload and host UUIDs")]
    pub async fn run(
        &self,
        command: impl Into<String>,
        host_ids: Vec<u64>,
    ) -> Result<RunCommandResponse> {
        let command = command.into();
        if command.trim().is_empty() {
            return Err(crate::FleetError::Validation(
                "command must not be empty".into(),
            ));
        }
        if host_ids.is_empty() {
            return Err(crate::FleetError::Validation(
                "host IDs must not be empty".into(),
            ));
        }
        let req_body = RunCommandRequest { command, host_ids };
        let request = self
            .client
            .request(reqwest::Method::POST, paths::COMMANDS_RUN)?
            .json(&req_body);
        crate::http::send_request(request, self.client.retry_policy()).await
    }

    /// Retrieve device results including host UUIDs and Base64-encoded data.
    ///
    /// # Errors
    /// A blank UUID fails locally. Transport and API failures are propagated.
    pub async fn command_results(&self, command_uuid: &str) -> Result<MdmCommands> {
        self.fetch_results(command_uuid).await
    }

    /// Legacy projection. Use [Self::command_results] to retain host UUIDs.
    ///
    /// # Errors
    /// See [`Self::command_results`].
    pub async fn results(&self, command_uuid: impl AsRef<str>) -> Result<CommandResultsResponse> {
        self.fetch_results(command_uuid.as_ref()).await
    }

    async fn fetch_results<T: serde::de::DeserializeOwned>(&self, command_uuid: &str) -> Result<T> {
        if command_uuid.trim().is_empty() {
            return Err(crate::FleetError::Validation(
                "command UUID must not be empty".into(),
            ));
        }
        let params = [("command_uuid", command_uuid)];
        let path = crate::http::append_query(&paths::command_results(), Some(&params));
        let request = self.client.request(reqwest::Method::GET, &path)?;
        crate::http::send_request(request, self.client.retry_policy()).await
    }

    /// List all MDM commands with optional filtering
    ///
    /// # Example
    /// ```no_run
    /// # use fleetdm_api_client::FleetClient;
    /// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FleetClient::builder("https://fleet.example.com")?
    ///     .with_token("token")?
    ///     .build();
    ///
    /// let commands = client.commands().list()
    ///     .per_page(10)
    ///     .host_identifier("host.example.test")
    ///     .send_detailed()
    ///     .await?;
    /// for cmd in commands.results() {
    ///     println!("{}: {} on {}", cmd.command_uuid(), cmd.request_type(), cmd.hostname());
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(&self) -> ListCommandsBuilder<'_> {
        ListCommandsBuilder {
            client: self.client,
            page: None,
            per_page: None,
            order_key: None,
            order_direction: None,
            host_identifier: None,
            request_type: None,
            command_status: None,
            after: None,
        }
    }
}

/// Builder for constructing list commands queries
#[must_use]
pub struct ListCommandsBuilder<'a> {
    client: &'a FleetClient,
    page: Option<u32>,
    per_page: Option<u32>,
    order_key: Option<String>,
    order_direction: Option<String>,
    host_identifier: Option<String>,
    request_type: Option<String>,
    command_status: Option<String>,
    after: Option<String>,
}

impl<'a> ListCommandsBuilder<'a> {
    pub fn page(mut self, page: u32) -> Self {
        self.page = Some(page);
        self
    }

    pub fn per_page(mut self, per_page: u32) -> Self {
        self.per_page = Some(per_page);
        self
    }

    pub fn order_key(mut self, key: impl Into<String>) -> Self {
        self.order_key = Some(key.into());
        self
    }

    pub fn order_direction(mut self, direction: crate::models::common::OrderDirection) -> Self {
        self.order_direction = Some(direction.to_string());
        self
    }

    /// Filter commands by host identifier (hostname, UUID, or serial number)
    pub fn host_identifier(mut self, identifier: impl Into<String>) -> Self {
        self.host_identifier = Some(identifier.into());
        self
    }

    /// Filter commands by request type (e.g., "RestartDevice", "DeviceLock")
    pub fn request_type(mut self, request_type: impl Into<String>) -> Self {
        self.request_type = Some(request_type.into());
        self
    }

    /// Filter commands by status
    pub fn command_status(mut self, status: impl Into<String>) -> Self {
        self.command_status = Some(status.into());
        self
    }

    pub fn after(mut self, after: impl Into<String>) -> Self {
        self.after = Some(after.into());
        self
    }

    /// Execute the list query retaining each device's UUID and command status.
    ///
    /// # Errors
    /// Invalid pagination fails before sending. A host identifier is required
    /// with a command status filter or when connected to Fleet 5 via
    /// [`build_for_server`](crate::FleetClientBuilder::build_for_server).
    pub async fn send_detailed(self) -> Result<MdmCommands> {
        self.fetch().await
    }

    /// Legacy projection. Prefer [Self::send_detailed] on UUID-based servers.
    ///
    /// # Errors
    /// See [`Self::send_detailed`] for filter validation.
    pub async fn send(self) -> Result<ListCommandsResponse> {
        self.fetch().await
    }

    async fn fetch<T: serde::de::DeserializeOwned>(self) -> Result<T> {
        if self
            .host_identifier
            .as_ref()
            .is_some_and(|id| id.trim().is_empty())
            || ((self.command_status.is_some()
                || self.client.routes == crate::paths::Routes::Fleet5)
                && self.host_identifier.is_none())
        {
            return Err(crate::FleetError::Validation(
                "this command query requires a nonempty host_identifier".into(),
            ));
        }
        crate::models::common::validate_list_options(
            self.per_page,
            self.order_key.is_some(),
            self.order_direction.is_some(),
            self.after.is_some(),
        )?;
        let query_params: Vec<_> = [
            ("page", self.page.map(|p| p.to_string())),
            ("per_page", self.per_page.map(|p| p.to_string())),
            ("order_key", self.order_key),
            ("order_direction", self.order_direction),
            ("host_identifier", self.host_identifier),
            ("request_type", self.request_type),
            ("command_status", self.command_status),
            ("after", self.after),
        ]
        .into_iter()
        .filter_map(|(key, value)| value.map(|v| (key, v)))
        .collect();

        let path = crate::http::append_query_params(paths::COMMANDS, &query_params);

        let request = self.client.request(reqwest::Method::GET, &path)?;
        crate::http::send_request(request, self.client.retry_policy()).await
    }
}
