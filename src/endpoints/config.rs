use crate::client::FleetClient;
use crate::error::Result;
use crate::models::config::{
    EnrollEnvelope, EnrollSecretsResponse, EnrollUpdate, GetConfigResponse,
    ModifyEnrollSecretsRequest,
};
use crate::paths;

pub struct ConfigEndpoint<'a> {
    client: &'a FleetClient,
}

impl<'a> ConfigEndpoint<'a> {
    pub(crate) fn new(client: &'a FleetClient) -> Self {
        Self { client }
    }

    /// Get the Fleet configuration
    pub async fn get(&self) -> Result<GetConfigResponse> {
        let request = self.client.request(reqwest::Method::GET, paths::CONFIG)?;
        crate::http::send_request(request, self.client.retry_policy()).await
    }

    /// Update the Fleet configuration
    ///
    /// # Errors
    /// Rejects empty or non-object updates locally. After a timeout re-read the
    /// configuration before resubmitting.
    pub async fn update(&self, config: &serde_json::Value) -> Result<GetConfigResponse> {
        if config.as_object().is_none_or(serde_json::Map::is_empty) {
            return Err(crate::FleetError::Validation(
                "configuration update must be a non-empty JSON object".into(),
            ));
        }
        let request = self.client.request(reqwest::Method::PATCH, paths::CONFIG)?;
        crate::http::send_request(request.json(config), self.client.retry_policy()).await
    }

    /// Get enroll secrets
    ///
    /// # Errors
    /// Rejects responses missing both the current and legacy secrets fields. A null
    /// list represents an empty set.
    pub async fn get_enroll_secrets(&self) -> Result<EnrollSecretsResponse> {
        let request = self
            .client
            .request(reqwest::Method::GET, paths::ENROLL_SECRETS_SPEC)?;
        let response: EnrollEnvelope =
            crate::http::send_request(request, self.client.retry_policy()).await?;
        Ok(response.into())
    }

    /// Replace all global enrollment secrets. A successful acknowledgement can
    /// omit the secrets. Call get_enroll_secrets to read the resulting list.
    ///
    /// # Errors
    /// Rejects empty lists and blank values before sending. Check the current
    /// secrets before repeating a replacement after a transport error.
    pub async fn modify_enroll_secrets(
        &self,
        request_data: &ModifyEnrollSecretsRequest,
    ) -> Result<EnrollSecretsResponse> {
        request_data.validate()?;
        self.replace_secrets(request_data).await
    }

    /// Delete every global enrollment secret. Existing agents remain enrolled.
    ///
    /// # Errors
    /// Returns an error if Fleet rejects the replacement or the request fails.
    pub async fn clear_enroll_secrets(&self) -> Result<()> {
        self.replace_secrets(&ModifyEnrollSecretsRequest {
            secrets: Vec::new(),
        })
        .await?;
        Ok(())
    }

    async fn replace_secrets(
        &self,
        request_data: &ModifyEnrollSecretsRequest,
    ) -> Result<EnrollSecretsResponse> {
        let request = self
            .client
            .request(reqwest::Method::POST, paths::ENROLL_SECRETS_SPEC)?;
        crate::http::send_request(
            request.json(&EnrollUpdate { spec: request_data }),
            self.client.retry_policy(),
        )
        .await
    }
}
