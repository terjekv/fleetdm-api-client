use crate::client::FleetClient;
use crate::error::Result;
use crate::http::encode_path_segment;
use crate::models::{ApiQuery, ApiRequestBody, ApiResponse};

/// Generated authenticated transport wrappers for routes in docs/fleet-rest-api-main.md.
///
/// Successful responses preserve status, headers, and bytes. For pre-login
/// operations use the unauthenticated builder's auth accessor.
///
/// # Errors
/// Invalid path components and multipart fields fail before sending.
/// Transport failures, HTTP errors and bodies above 64 MiB return
/// [FleetError](crate::FleetError). Only HTTP 429 is eligible for retry.
pub struct RawApiEndpoint<'a> {
    client: &'a FleetClient,
}

impl<'a> RawApiEndpoint<'a> {
    pub(crate) fn new(client: &'a FleetClient) -> Self {
        Self { client }
    }

    async fn send(
        &self,
        method: reqwest::Method,
        path: &str,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        crate::http::send_raw(self.client, method, path, query, body).await
    }

    /// `DELETE /api/v1/fleet/android_enterprise`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_delete_api_v1_fleet_android_enterprise(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::DELETE,
            "/api/v1/fleet/android_enterprise",
            query,
            body,
        )
        .await
    }

    /// `DELETE /api/v1/fleet/assets/:asset_uuid`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_delete_api_v1_fleet_assets_by_asset_uuid(
        &self,
        asset_uuid: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/assets/{}",
            encode_path_segment(asset_uuid.as_ref())?
        );
        self.send(reqwest::Method::DELETE, &path, query, body).await
    }

    /// `DELETE /api/v1/fleet/bootstrap/:fleet_id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_delete_api_v1_fleet_bootstrap_by_fleet_id(
        &self,
        fleet_id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/bootstrap/{}",
            encode_path_segment(fleet_id.as_ref())?
        );
        self.send(reqwest::Method::DELETE, &path, query, body).await
    }

    /// `DELETE /api/v1/fleet/certificate_authorities/:id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_delete_api_v1_fleet_certificate_authorities_by_id(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/certificate_authorities/{}",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::DELETE, &path, query, body).await
    }

    /// `DELETE /api/v1/fleet/certificates/:id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_delete_api_v1_fleet_certificates_by_id(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/certificates/{}",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::DELETE, &path, query, body).await
    }

    /// `DELETE /api/v1/fleet/conditional-access/microsoft`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_delete_api_v1_fleet_conditional_access_microsoft(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::DELETE,
            "/api/v1/fleet/conditional-access/microsoft",
            query,
            body,
        )
        .await
    }

    /// `DELETE /api/v1/fleet/configuration_profiles/:profile_uuid`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_delete_api_v1_fleet_configuration_profiles_by_profile_uuid(
        &self,
        profile_uuid: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/configuration_profiles/{}",
            encode_path_segment(profile_uuid.as_ref())?
        );
        self.send(reqwest::Method::DELETE, &path, query, body).await
    }

    /// `DELETE /api/v1/fleet/custom_host_vitals/:id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_delete_api_v1_fleet_custom_host_vitals_by_id(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/custom_host_vitals/{}",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::DELETE, &path, query, body).await
    }

    /// `DELETE /api/v1/fleet/custom_variables/:id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_delete_api_v1_fleet_custom_variables_by_id(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/custom_variables/{}",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::DELETE, &path, query, body).await
    }

    /// `DELETE /api/v1/fleet/enrollment_profiles/automatic`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_delete_api_v1_fleet_enrollment_profiles_automatic(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::DELETE,
            "/api/v1/fleet/enrollment_profiles/automatic",
            query,
            body,
        )
        .await
    }

    /// `DELETE /api/v1/fleet/fleets/:id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_delete_api_v1_fleet_fleets_by_id(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!("/api/v1/fleet/fleets/{}", encode_path_segment(id.as_ref())?);
        self.send(reqwest::Method::DELETE, &path, query, body).await
    }

    /// `DELETE /api/v1/fleet/hosts/:id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_delete_api_v1_fleet_hosts_by_id(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!("/api/v1/fleet/hosts/{}", encode_path_segment(id.as_ref())?);
        self.send(reqwest::Method::DELETE, &path, query, body).await
    }

    /// `DELETE /api/v1/fleet/hosts/:id/activities/upcoming/:activity_id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_delete_api_v1_fleet_hosts_by_id_activities_upcoming_by_activity_id(
        &self,
        id: impl AsRef<str>,
        activity_id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/hosts/{}/activities/upcoming/{}",
            encode_path_segment(id.as_ref())?,
            encode_path_segment(activity_id.as_ref())?
        );
        self.send(reqwest::Method::DELETE, &path, query, body).await
    }

    /// `DELETE /api/v1/fleet/hosts/:id/commands/:command_uuid`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_delete_api_v1_fleet_hosts_by_id_commands_by_command_uuid(
        &self,
        id: impl AsRef<str>,
        command_uuid: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/hosts/{}/commands/{}",
            encode_path_segment(id.as_ref())?,
            encode_path_segment(command_uuid.as_ref())?
        );
        self.send(reqwest::Method::DELETE, &path, query, body).await
    }

    /// `DELETE /api/v1/fleet/hosts/:id/labels`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_delete_api_v1_fleet_hosts_by_id_labels(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/hosts/{}/labels",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::DELETE, &path, query, body).await
    }

    /// `DELETE /api/v1/fleet/hosts/:id/mdm`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_delete_api_v1_fleet_hosts_by_id_mdm(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/hosts/{}/mdm",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::DELETE, &path, query, body).await
    }

    /// `DELETE /api/v1/fleet/invites/:id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_delete_api_v1_fleet_invites_by_id(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/invites/{}",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::DELETE, &path, query, body).await
    }

    /// `DELETE /api/v1/fleet/labels/:name`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_delete_api_v1_fleet_labels_by_name(
        &self,
        name: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/labels/{}",
            encode_path_segment(name.as_ref())?
        );
        self.send(reqwest::Method::DELETE, &path, query, body).await
    }

    /// `DELETE /api/v1/fleet/labels/id/:id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_delete_api_v1_fleet_labels_id_by_id(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/labels/id/{}",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::DELETE, &path, query, body).await
    }

    /// `DELETE /api/v1/fleet/logo`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_delete_api_v1_fleet_logo(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(reqwest::Method::DELETE, "/api/v1/fleet/logo", query, body)
            .await
    }

    /// `DELETE /api/v1/fleet/reports/:name`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_delete_api_v1_fleet_reports_by_name(
        &self,
        name: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/reports/{}",
            encode_path_segment(name.as_ref())?
        );
        self.send(reqwest::Method::DELETE, &path, query, body).await
    }

    /// `DELETE /api/v1/fleet/reports/id/:id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_delete_api_v1_fleet_reports_id_by_id(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/reports/id/{}",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::DELETE, &path, query, body).await
    }

    /// `DELETE /api/v1/fleet/scim/Groups/:id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_delete_api_v1_fleet_scim_groups_by_id(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/scim/Groups/{}",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::DELETE, &path, query, body).await
    }

    /// `DELETE /api/v1/fleet/scim/Users/:id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_delete_api_v1_fleet_scim_users_by_id(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/scim/Users/{}",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::DELETE, &path, query, body).await
    }

    /// `DELETE /api/v1/fleet/scripts/:id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_delete_api_v1_fleet_scripts_by_id(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/scripts/{}",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::DELETE, &path, query, body).await
    }

    /// `DELETE /api/v1/fleet/sessions/:id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_delete_api_v1_fleet_sessions_by_id(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/sessions/{}",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::DELETE, &path, query, body).await
    }

    /// `DELETE /api/v1/fleet/setup_experience/eula/:token`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_delete_api_v1_fleet_setup_experience_eula_by_token(
        &self,
        token: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/setup_experience/eula/{}",
            encode_path_segment(token.as_ref())?
        );
        self.send(reqwest::Method::DELETE, &path, query, body).await
    }

    /// `DELETE /api/v1/fleet/setup_experience/script`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_delete_api_v1_fleet_setup_experience_script(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::DELETE,
            "/api/v1/fleet/setup_experience/script",
            query,
            body,
        )
        .await
    }

    /// `DELETE /api/v1/fleet/software/self_service_categories/:id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_delete_api_v1_fleet_software_self_service_categories_by_id(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/software/self_service_categories/{}",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::DELETE, &path, query, body).await
    }

    /// `DELETE /api/v1/fleet/software/titles/:id/icon`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_delete_api_v1_fleet_software_titles_by_id_icon(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/software/titles/{}/icon",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::DELETE, &path, query, body).await
    }

    /// `DELETE /api/v1/fleet/software/titles/:software_title_id/available_for_install`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_delete_api_v1_fleet_software_titles_by_software_title_id_available_for_install(
        &self,
        software_title_id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/software/titles/{}/available_for_install",
            encode_path_segment(software_title_id.as_ref())?
        );
        self.send(reqwest::Method::DELETE, &path, query, body).await
    }

    /// `DELETE /api/v1/fleet/users/:id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_delete_api_v1_fleet_users_by_id(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!("/api/v1/fleet/users/{}", encode_path_segment(id.as_ref())?);
        self.send(reqwest::Method::DELETE, &path, query, body).await
    }

    /// `DELETE /api/v1/fleet/users/:id/sessions`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_delete_api_v1_fleet_users_by_id_sessions(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/users/{}/sessions",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::DELETE, &path, query, body).await
    }

    /// `GET /api/v1/fleet/ab_tokens`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_ab_tokens(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(reqwest::Method::GET, "/api/v1/fleet/ab_tokens", query, None)
            .await
    }

    /// `GET /api/v1/fleet/activities`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_activities(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::GET,
            "/api/v1/fleet/activities",
            query,
            None,
        )
        .await
    }

    /// `GET /api/v1/fleet/android_enterprise`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_android_enterprise(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::GET,
            "/api/v1/fleet/android_enterprise",
            query,
            None,
        )
        .await
    }

    /// `GET /api/v1/fleet/apns`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_apns(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(reqwest::Method::GET, "/api/v1/fleet/apns", query, None)
            .await
    }

    /// `GET /api/v1/fleet/assets`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_assets(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(reqwest::Method::GET, "/api/v1/fleet/assets", query, None)
            .await
    }

    /// `GET /api/v1/fleet/assets/:asset_uuid`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_assets_by_asset_uuid(
        &self,
        asset_uuid: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/assets/{}",
            encode_path_segment(asset_uuid.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/bootstrap`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_bootstrap(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(reqwest::Method::GET, "/api/v1/fleet/bootstrap", query, None)
            .await
    }

    /// `GET /api/v1/fleet/bootstrap/:fleet_id/metadata`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_bootstrap_by_fleet_id_metadata(
        &self,
        fleet_id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/bootstrap/{}/metadata",
            encode_path_segment(fleet_id.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/bootstrap/summary`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_bootstrap_summary(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::GET,
            "/api/v1/fleet/bootstrap/summary",
            query,
            None,
        )
        .await
    }

    /// `GET /api/v1/fleet/carves`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_carves(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(reqwest::Method::GET, "/api/v1/fleet/carves", query, None)
            .await
    }

    /// `GET /api/v1/fleet/carves/:id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_carves_by_id(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!("/api/v1/fleet/carves/{}", encode_path_segment(id.as_ref())?);
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/carves/:id/block/:block_id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_carves_by_id_block_by_block_id(
        &self,
        id: impl AsRef<str>,
        block_id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/carves/{}/block/{}",
            encode_path_segment(id.as_ref())?,
            encode_path_segment(block_id.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/certificate_authorities`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_certificate_authorities(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::GET,
            "/api/v1/fleet/certificate_authorities",
            query,
            None,
        )
        .await
    }

    /// `GET /api/v1/fleet/certificate_authorities/:id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_certificate_authorities_by_id(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/certificate_authorities/{}",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/certificates`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_certificates(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::GET,
            "/api/v1/fleet/certificates",
            query,
            None,
        )
        .await
    }

    /// `GET /api/v1/fleet/certificates/:id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_certificates_by_id(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/certificates/{}",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/charts/:metric`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_charts_by_metric(
        &self,
        metric: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/charts/{}",
            encode_path_segment(metric.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/commands`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_commands(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(reqwest::Method::GET, "/api/v1/fleet/commands", query, None)
            .await
    }

    /// `GET /api/v1/fleet/commands/results`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_commands_results(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::GET,
            "/api/v1/fleet/commands/results",
            query,
            None,
        )
        .await
    }

    /// `GET /api/v1/fleet/conditional_access/idp/apple/profile`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_conditional_access_idp_apple_profile(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::GET,
            "/api/v1/fleet/conditional_access/idp/apple/profile",
            query,
            None,
        )
        .await
    }

    /// `GET /api/v1/fleet/conditional_access/idp/signing_cert`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_conditional_access_idp_signing_cert(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::GET,
            "/api/v1/fleet/conditional_access/idp/signing_cert",
            query,
            None,
        )
        .await
    }

    /// `GET /api/v1/fleet/config`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_config(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(reqwest::Method::GET, "/api/v1/fleet/config", query, None)
            .await
    }

    /// `GET /api/v1/fleet/config/certificate`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_config_certificate(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::GET,
            "/api/v1/fleet/config/certificate",
            query,
            None,
        )
        .await
    }

    /// `GET /api/v1/fleet/configuration_profiles`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_configuration_profiles(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::GET,
            "/api/v1/fleet/configuration_profiles",
            query,
            None,
        )
        .await
    }

    /// `GET /api/v1/fleet/configuration_profiles/:profile_uuid`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_configuration_profiles_by_profile_uuid(
        &self,
        profile_uuid: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/configuration_profiles/{}",
            encode_path_segment(profile_uuid.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/configuration_profiles/:profile_uuid/status`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_configuration_profiles_by_profile_uuid_status(
        &self,
        profile_uuid: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/configuration_profiles/{}/status",
            encode_path_segment(profile_uuid.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/configuration_profiles/summary`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_configuration_profiles_summary(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::GET,
            "/api/v1/fleet/configuration_profiles/summary",
            query,
            None,
        )
        .await
    }

    /// `GET /api/v1/fleet/custom_host_vitals`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_custom_host_vitals(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::GET,
            "/api/v1/fleet/custom_host_vitals",
            query,
            None,
        )
        .await
    }

    /// `GET /api/v1/fleet/custom_variables`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_custom_variables(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::GET,
            "/api/v1/fleet/custom_variables",
            query,
            None,
        )
        .await
    }

    /// `GET /api/v1/fleet/device/:token`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_device_by_token(
        &self,
        token: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/device/{}",
            encode_path_segment(token.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/device/:token/software`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_device_by_token_software(
        &self,
        token: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/device/{}/software",
            encode_path_segment(token.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/disk_encryption`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_disk_encryption(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::GET,
            "/api/v1/fleet/disk_encryption",
            query,
            None,
        )
        .await
    }

    /// `GET /api/v1/fleet/enrollment_profiles/automatic`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_enrollment_profiles_automatic(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::GET,
            "/api/v1/fleet/enrollment_profiles/automatic",
            query,
            None,
        )
        .await
    }

    /// `GET /api/v1/fleet/enrollment_profiles/automatic/default`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_enrollment_profiles_automatic_default(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::GET,
            "/api/v1/fleet/enrollment_profiles/automatic/default",
            query,
            None,
        )
        .await
    }

    /// `GET /api/v1/fleet/enrollment_profiles/manual`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_enrollment_profiles_manual(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::GET,
            "/api/v1/fleet/enrollment_profiles/manual",
            query,
            None,
        )
        .await
    }

    /// `GET /api/v1/fleet/enrollment_profiles/ota`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_enrollment_profiles_ota(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::GET,
            "/api/v1/fleet/enrollment_profiles/ota",
            query,
            None,
        )
        .await
    }

    /// `GET /api/v1/fleet/fleets`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_fleets(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(reqwest::Method::GET, "/api/v1/fleet/fleets", query, None)
            .await
    }

    /// `GET /api/v1/fleet/fleets/:fleet_id/policies/:policy_id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_fleets_by_fleet_id_policies_by_policy_id(
        &self,
        fleet_id: impl AsRef<str>,
        policy_id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/fleets/{}/policies/{}",
            encode_path_segment(fleet_id.as_ref())?,
            encode_path_segment(policy_id.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/fleets/:fleet_id/policies/count`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_fleets_by_fleet_id_policies_count(
        &self,
        fleet_id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/fleets/{}/policies/count",
            encode_path_segment(fleet_id.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/fleets/:id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_fleets_by_id(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!("/api/v1/fleet/fleets/{}", encode_path_segment(id.as_ref())?);
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/fleets/:id/policies`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_fleets_by_id_policies(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/fleets/{}/policies",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/fleets/:id/secrets`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_fleets_by_id_secrets(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/fleets/{}/secrets",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/global/policies`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_global_policies(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::GET,
            "/api/v1/fleet/global/policies",
            query,
            None,
        )
        .await
    }

    /// `GET /api/v1/fleet/global/policies/:id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_global_policies_by_id(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/global/policies/{}",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/host_summary`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_host_summary(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::GET,
            "/api/v1/fleet/host_summary",
            query,
            None,
        )
        .await
    }

    /// `GET /api/v1/fleet/hosts`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_hosts(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(reqwest::Method::GET, "/api/v1/fleet/hosts", query, None)
            .await
    }

    /// `GET /api/v1/fleet/hosts/:id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_hosts_by_id(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!("/api/v1/fleet/hosts/{}", encode_path_segment(id.as_ref())?);
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/hosts/:id/activities`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_hosts_by_id_activities(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/hosts/{}/activities",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/hosts/:id/activities/upcoming`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_hosts_by_id_activities_upcoming(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/hosts/{}/activities/upcoming",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/hosts/:id/certificates`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_hosts_by_id_certificates(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/hosts/{}/certificates",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/hosts/:id/configuration_profiles`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_hosts_by_id_configuration_profiles(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/hosts/{}/configuration_profiles",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/hosts/:id/device_url`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_hosts_by_id_device_url(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/hosts/{}/device_url",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/hosts/:id/encryption_key`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_hosts_by_id_encryption_key(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/hosts/{}/encryption_key",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/hosts/:id/health`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_hosts_by_id_health(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/hosts/{}/health",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/hosts/:id/macadmins`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_hosts_by_id_macadmins(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/hosts/{}/macadmins",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/hosts/:id/managed_account_password`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_hosts_by_id_managed_account_password(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/hosts/{}/managed_account_password",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/hosts/:id/mdm`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_hosts_by_id_mdm(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/hosts/{}/mdm",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/hosts/:id/recovery_lock_password`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_hosts_by_id_recovery_lock_password(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/hosts/{}/recovery_lock_password",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/hosts/:id/reports`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_hosts_by_id_reports(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/hosts/{}/reports",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/hosts/:id/reports/:report_id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_hosts_by_id_reports_by_report_id(
        &self,
        id: impl AsRef<str>,
        report_id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/hosts/{}/reports/{}",
            encode_path_segment(id.as_ref())?,
            encode_path_segment(report_id.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/hosts/:id/scripts`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_hosts_by_id_scripts(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/hosts/{}/scripts",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/hosts/:id/software`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_hosts_by_id_software(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/hosts/{}/software",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/hosts/count`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_hosts_count(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::GET,
            "/api/v1/fleet/hosts/count",
            query,
            None,
        )
        .await
    }

    /// `GET /api/v1/fleet/hosts/identifier/:identifier`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_hosts_identifier_by_identifier(
        &self,
        identifier: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/hosts/identifier/{}",
            encode_path_segment(identifier.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/hosts/report`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_hosts_report(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::GET,
            "/api/v1/fleet/hosts/report",
            query,
            None,
        )
        .await
    }

    /// `GET /api/v1/fleet/hosts/summary/mdm`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_hosts_summary_mdm(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::GET,
            "/api/v1/fleet/hosts/summary/mdm",
            query,
            None,
        )
        .await
    }

    /// `GET /api/v1/fleet/invites`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_invites(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(reqwest::Method::GET, "/api/v1/fleet/invites", query, None)
            .await
    }

    /// `GET /api/v1/fleet/invites/:token`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_invites_by_token(
        &self,
        token: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/invites/{}",
            encode_path_segment(token.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/labels`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_labels(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(reqwest::Method::GET, "/api/v1/fleet/labels", query, None)
            .await
    }

    /// `GET /api/v1/fleet/labels/:id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_labels_by_id(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!("/api/v1/fleet/labels/{}", encode_path_segment(id.as_ref())?);
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/labels/:id/hosts`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_labels_by_id_hosts(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/labels/{}/hosts",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/labels/summary`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_labels_summary(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::GET,
            "/api/v1/fleet/labels/summary",
            query,
            None,
        )
        .await
    }

    /// `GET /api/v1/fleet/macadmins`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_macadmins(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(reqwest::Method::GET, "/api/v1/fleet/macadmins", query, None)
            .await
    }

    /// `GET /api/v1/fleet/me`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_me(&self, query: Option<ApiQuery<'_>>) -> Result<ApiResponse> {
        self.send(reqwest::Method::GET, "/api/v1/fleet/me", query, None)
            .await
    }

    /// `GET /api/v1/fleet/microsoft_graph_credentials`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_microsoft_graph_credentials(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::GET,
            "/api/v1/fleet/microsoft_graph_credentials",
            query,
            None,
        )
        .await
    }

    /// `GET /api/v1/fleet/os_versions`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_os_versions(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::GET,
            "/api/v1/fleet/os_versions",
            query,
            None,
        )
        .await
    }

    /// `GET /api/v1/fleet/os_versions/:id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_os_versions_by_id(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/os_versions/{}",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/policies/:id/automation_activities`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_policies_by_id_automation_activities(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/policies/{}/automation_activities",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/policies/count`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_policies_count(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::GET,
            "/api/v1/fleet/policies/count",
            query,
            None,
        )
        .await
    }

    /// `GET /api/v1/fleet/reports`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_reports(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(reqwest::Method::GET, "/api/v1/fleet/reports", query, None)
            .await
    }

    /// `GET /api/v1/fleet/reports/:id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_reports_by_id(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/reports/{}",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/reports/:id/report`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_reports_by_id_report(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/reports/{}/report",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/rest_api`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_rest_api(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(reqwest::Method::GET, "/api/v1/fleet/rest_api", query, None)
            .await
    }

    /// `GET /api/v1/fleet/scim/Groups`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_scim_groups(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::GET,
            "/api/v1/fleet/scim/Groups",
            query,
            None,
        )
        .await
    }

    /// `GET /api/v1/fleet/scim/Groups/:id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_scim_groups_by_id(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/scim/Groups/{}",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/scim/ResourceTypes`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_scim_resourcetypes(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::GET,
            "/api/v1/fleet/scim/ResourceTypes",
            query,
            None,
        )
        .await
    }

    /// `GET /api/v1/fleet/scim/Schemas`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_scim_schemas(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::GET,
            "/api/v1/fleet/scim/Schemas",
            query,
            None,
        )
        .await
    }

    /// `GET /api/v1/fleet/scim/ServiceProviderConfig`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_scim_serviceproviderconfig(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::GET,
            "/api/v1/fleet/scim/ServiceProviderConfig",
            query,
            None,
        )
        .await
    }

    /// `GET /api/v1/fleet/scim/Users`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_scim_users(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::GET,
            "/api/v1/fleet/scim/Users",
            query,
            None,
        )
        .await
    }

    /// `GET /api/v1/fleet/scim/Users/:id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_scim_users_by_id(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/scim/Users/{}",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/scim/details`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_scim_details(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::GET,
            "/api/v1/fleet/scim/details",
            query,
            None,
        )
        .await
    }

    /// `GET /api/v1/fleet/scripts`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_scripts(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(reqwest::Method::GET, "/api/v1/fleet/scripts", query, None)
            .await
    }

    /// `GET /api/v1/fleet/scripts/:id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_scripts_by_id(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/scripts/{}",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/scripts/batch`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_scripts_batch(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::GET,
            "/api/v1/fleet/scripts/batch",
            query,
            None,
        )
        .await
    }

    /// `GET /api/v1/fleet/scripts/batch/:batch_execution_id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_scripts_batch_by_batch_execution_id(
        &self,
        batch_execution_id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/scripts/batch/{}",
            encode_path_segment(batch_execution_id.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/scripts/batch/:batch_execution_id/host_results`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_scripts_batch_by_batch_execution_id_host_results(
        &self,
        batch_execution_id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/scripts/batch/{}/host_results",
            encode_path_segment(batch_execution_id.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/scripts/results/:execution_id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_scripts_results_by_execution_id(
        &self,
        execution_id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/scripts/results/{}",
            encode_path_segment(execution_id.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/sessions/:id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_sessions_by_id(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/sessions/{}",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/setup_experience/eula/:token`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_setup_experience_eula_by_token(
        &self,
        token: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/setup_experience/eula/{}",
            encode_path_segment(token.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/setup_experience/eula/metadata`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_setup_experience_eula_metadata(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::GET,
            "/api/v1/fleet/setup_experience/eula/metadata",
            query,
            None,
        )
        .await
    }

    /// `GET /api/v1/fleet/setup_experience/script`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_setup_experience_script(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::GET,
            "/api/v1/fleet/setup_experience/script",
            query,
            None,
        )
        .await
    }

    /// `GET /api/v1/fleet/setup_experience/software`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_setup_experience_software(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::GET,
            "/api/v1/fleet/setup_experience/software",
            query,
            None,
        )
        .await
    }

    /// `GET /api/v1/fleet/software/app_store_apps`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_software_app_store_apps(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::GET,
            "/api/v1/fleet/software/app_store_apps",
            query,
            None,
        )
        .await
    }

    /// `GET /api/v1/fleet/software/fleet_maintained_apps`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_software_fleet_maintained_apps(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::GET,
            "/api/v1/fleet/software/fleet_maintained_apps",
            query,
            None,
        )
        .await
    }

    /// `GET /api/v1/fleet/software/fleet_maintained_apps/:id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_software_fleet_maintained_apps_by_id(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/software/fleet_maintained_apps/{}",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/software/install/:install_uuid/results`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_software_install_by_install_uuid_results(
        &self,
        install_uuid: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/software/install/{}/results",
            encode_path_segment(install_uuid.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/software/self_service_categories`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_software_self_service_categories(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::GET,
            "/api/v1/fleet/software/self_service_categories",
            query,
            None,
        )
        .await
    }

    /// `GET /api/v1/fleet/software/titles`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_software_titles(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::GET,
            "/api/v1/fleet/software/titles",
            query,
            None,
        )
        .await
    }

    /// `GET /api/v1/fleet/software/titles/:id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_software_titles_by_id(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/software/titles/{}",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/software/titles/:id/icon`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_software_titles_by_id_icon(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/software/titles/{}/icon",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/software/titles/:id/package`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_software_titles_by_id_package(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/software/titles/{}/package",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/software/versions`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_software_versions(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::GET,
            "/api/v1/fleet/software/versions",
            query,
            None,
        )
        .await
    }

    /// `GET /api/v1/fleet/software/versions/:id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_software_versions_by_id(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/software/versions/{}",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/spec/enroll_secret`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_spec_enroll_secret(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::GET,
            "/api/v1/fleet/spec/enroll_secret",
            query,
            None,
        )
        .await
    }

    /// `GET /api/v1/fleet/sso`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_sso(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(reqwest::Method::GET, "/api/v1/fleet/sso", query, None)
            .await
    }

    /// `GET /api/v1/fleet/users`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_users(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(reqwest::Method::GET, "/api/v1/fleet/users", query, None)
            .await
    }

    /// `GET /api/v1/fleet/users/:id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_users_by_id(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!("/api/v1/fleet/users/{}", encode_path_segment(id.as_ref())?);
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/users/:id/sessions`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_users_by_id_sessions(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/users/{}/sessions",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `GET /api/v1/fleet/version`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_version(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(reqwest::Method::GET, "/api/v1/fleet/version", query, None)
            .await
    }

    /// `GET /api/v1/fleet/vpp_tokens`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_vpp_tokens(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::GET,
            "/api/v1/fleet/vpp_tokens",
            query,
            None,
        )
        .await
    }

    /// `GET /api/v1/fleet/vulnerabilities`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_vulnerabilities(
        &self,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::GET,
            "/api/v1/fleet/vulnerabilities",
            query,
            None,
        )
        .await
    }

    /// `GET /api/v1/fleet/vulnerabilities/:cve`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_get_api_v1_fleet_vulnerabilities_by_cve(
        &self,
        cve: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/vulnerabilities/{}",
            encode_path_segment(cve.as_ref())?
        );
        self.send(reqwest::Method::GET, &path, query, None).await
    }

    /// `PATCH /api/v1/fleet/certificate_authorities/:id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_patch_api_v1_fleet_certificate_authorities_by_id(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/certificate_authorities/{}",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::PATCH, &path, query, body).await
    }

    /// `PATCH /api/v1/fleet/config`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_patch_api_v1_fleet_config(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(reqwest::Method::PATCH, "/api/v1/fleet/config", query, body)
            .await
    }

    /// `PATCH /api/v1/fleet/configuration_profiles/:profile_uuid`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_patch_api_v1_fleet_configuration_profiles_by_profile_uuid(
        &self,
        profile_uuid: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/configuration_profiles/{}",
            encode_path_segment(profile_uuid.as_ref())?
        );
        self.send(reqwest::Method::PATCH, &path, query, body).await
    }

    /// `PATCH /api/v1/fleet/custom_host_vitals/:id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_patch_api_v1_fleet_custom_host_vitals_by_id(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/custom_host_vitals/{}",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::PATCH, &path, query, body).await
    }

    /// `PATCH /api/v1/fleet/fleets/:fleet_id/policies/:policy_id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_patch_api_v1_fleet_fleets_by_fleet_id_policies_by_policy_id(
        &self,
        fleet_id: impl AsRef<str>,
        policy_id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/fleets/{}/policies/{}",
            encode_path_segment(fleet_id.as_ref())?,
            encode_path_segment(policy_id.as_ref())?
        );
        self.send(reqwest::Method::PATCH, &path, query, body).await
    }

    /// `PATCH /api/v1/fleet/fleets/:id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_patch_api_v1_fleet_fleets_by_id(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!("/api/v1/fleet/fleets/{}", encode_path_segment(id.as_ref())?);
        self.send(reqwest::Method::PATCH, &path, query, body).await
    }

    /// `PATCH /api/v1/fleet/fleets/:id/secrets`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_patch_api_v1_fleet_fleets_by_id_secrets(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/fleets/{}/secrets",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::PATCH, &path, query, body).await
    }

    /// `PATCH /api/v1/fleet/fleets/:id/users`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_patch_api_v1_fleet_fleets_by_id_users(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/fleets/{}/users",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::PATCH, &path, query, body).await
    }

    /// `PATCH /api/v1/fleet/global/policies/:id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_patch_api_v1_fleet_global_policies_by_id(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/global/policies/{}",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::PATCH, &path, query, body).await
    }

    /// `PATCH /api/v1/fleet/invites/:id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_patch_api_v1_fleet_invites_by_id(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/invites/{}",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::PATCH, &path, query, body).await
    }

    /// `PATCH /api/v1/fleet/labels/:id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_patch_api_v1_fleet_labels_by_id(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!("/api/v1/fleet/labels/{}", encode_path_segment(id.as_ref())?);
        self.send(reqwest::Method::PATCH, &path, query, body).await
    }

    /// `PATCH /api/v1/fleet/reports/:id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_patch_api_v1_fleet_reports_by_id(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/reports/{}",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::PATCH, &path, query, body).await
    }

    /// `PATCH /api/v1/fleet/scim/Groups/:id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_patch_api_v1_fleet_scim_groups_by_id(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/scim/Groups/{}",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::PATCH, &path, query, body).await
    }

    /// `PATCH /api/v1/fleet/scim/Users/:id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_patch_api_v1_fleet_scim_users_by_id(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/scim/Users/{}",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::PATCH, &path, query, body).await
    }

    /// `PATCH /api/v1/fleet/scripts/:id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_patch_api_v1_fleet_scripts_by_id(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/scripts/{}",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::PATCH, &path, query, body).await
    }

    /// `PATCH /api/v1/fleet/setup_experience`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_patch_api_v1_fleet_setup_experience(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::PATCH,
            "/api/v1/fleet/setup_experience",
            query,
            body,
        )
        .await
    }

    /// `PATCH /api/v1/fleet/software/self_service_categories/:id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_patch_api_v1_fleet_software_self_service_categories_by_id(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/software/self_service_categories/{}",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::PATCH, &path, query, body).await
    }

    /// `PATCH /api/v1/fleet/software/titles/:id/package`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_patch_api_v1_fleet_software_titles_by_id_package(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/software/titles/{}/package",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::PATCH, &path, query, body).await
    }

    /// `PATCH /api/v1/fleet/software/titles/:title_id/app_store_app`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_patch_api_v1_fleet_software_titles_by_title_id_app_store_app(
        &self,
        title_id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/software/titles/{}/app_store_app",
            encode_path_segment(title_id.as_ref())?
        );
        self.send(reqwest::Method::PATCH, &path, query, body).await
    }

    /// `PATCH /api/v1/fleet/users/:id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_patch_api_v1_fleet_users_by_id(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!("/api/v1/fleet/users/{}", encode_path_segment(id.as_ref())?);
        self.send(reqwest::Method::PATCH, &path, query, body).await
    }

    /// `POST /api/v1/fleet/assets`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_assets(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(reqwest::Method::POST, "/api/v1/fleet/assets", query, body)
            .await
    }

    /// `POST /api/v1/fleet/automations/reset`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_automations_reset(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::POST,
            "/api/v1/fleet/automations/reset",
            query,
            body,
        )
        .await
    }

    /// `POST /api/v1/fleet/bootstrap`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_bootstrap(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::POST,
            "/api/v1/fleet/bootstrap",
            query,
            body,
        )
        .await
    }

    /// `POST /api/v1/fleet/certificate_authorities`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_certificate_authorities(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::POST,
            "/api/v1/fleet/certificate_authorities",
            query,
            body,
        )
        .await
    }

    /// `POST /api/v1/fleet/certificate_authorities/:id/request_certificate`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_certificate_authorities_by_id_request_certificate(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/certificate_authorities/{}/request_certificate",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::POST, &path, query, body).await
    }

    /// `POST /api/v1/fleet/certificates`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_certificates(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::POST,
            "/api/v1/fleet/certificates",
            query,
            body,
        )
        .await
    }

    /// `POST /api/v1/fleet/change_password`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_change_password(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::POST,
            "/api/v1/fleet/change_password",
            query,
            body,
        )
        .await
    }

    /// `POST /api/v1/fleet/commands/run`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_commands_run(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::POST,
            "/api/v1/fleet/commands/run",
            query,
            body,
        )
        .await
    }

    /// `POST /api/v1/fleet/configuration_profiles`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_configuration_profiles(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::POST,
            "/api/v1/fleet/configuration_profiles",
            query,
            body,
        )
        .await
    }

    /// `POST /api/v1/fleet/configuration_profiles/batch`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_configuration_profiles_batch(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::POST,
            "/api/v1/fleet/configuration_profiles/batch",
            query,
            body,
        )
        .await
    }

    /// `POST /api/v1/fleet/configuration_profiles/resend/batch`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_configuration_profiles_resend_batch(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::POST,
            "/api/v1/fleet/configuration_profiles/resend/batch",
            query,
            body,
        )
        .await
    }

    /// `POST /api/v1/fleet/custom_host_vitals`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_custom_host_vitals(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::POST,
            "/api/v1/fleet/custom_host_vitals",
            query,
            body,
        )
        .await
    }

    /// `POST /api/v1/fleet/custom_variables`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_custom_variables(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::POST,
            "/api/v1/fleet/custom_variables",
            query,
            body,
        )
        .await
    }

    /// `POST /api/v1/fleet/device/:token/bypass_conditional_access`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_device_by_token_bypass_conditional_access(
        &self,
        token: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/device/{}/bypass_conditional_access",
            encode_path_segment(token.as_ref())?
        );
        self.send(reqwest::Method::POST, &path, query, body).await
    }

    /// `POST /api/v1/fleet/device/:token/configuration_profiles/:profile_uuid/resend`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_device_by_token_configuration_profiles_by_profile_uuid_resend(
        &self,
        token: impl AsRef<str>,
        profile_uuid: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/device/{}/configuration_profiles/{}/resend",
            encode_path_segment(token.as_ref())?,
            encode_path_segment(profile_uuid.as_ref())?
        );
        self.send(reqwest::Method::POST, &path, query, body).await
    }

    /// `POST /api/v1/fleet/device/:token/refetch`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_device_by_token_refetch(
        &self,
        token: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/device/{}/refetch",
            encode_path_segment(token.as_ref())?
        );
        self.send(reqwest::Method::POST, &path, query, body).await
    }

    /// `POST /api/v1/fleet/device/:token/software/install/:software_title_id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_device_by_token_software_install_by_software_title_id(
        &self,
        token: impl AsRef<str>,
        software_title_id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/device/{}/software/install/{}",
            encode_path_segment(token.as_ref())?,
            encode_path_segment(software_title_id.as_ref())?
        );
        self.send(reqwest::Method::POST, &path, query, body).await
    }

    /// `POST /api/v1/fleet/disk_encryption`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_disk_encryption(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::POST,
            "/api/v1/fleet/disk_encryption",
            query,
            body,
        )
        .await
    }

    /// `POST /api/v1/fleet/enrollment_profiles/automatic`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_enrollment_profiles_automatic(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::POST,
            "/api/v1/fleet/enrollment_profiles/automatic",
            query,
            body,
        )
        .await
    }

    /// `POST /api/v1/fleet/fleets`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_fleets(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(reqwest::Method::POST, "/api/v1/fleet/fleets", query, body)
            .await
    }

    /// `POST /api/v1/fleet/fleets/:fleet_id/policies/delete`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_fleets_by_fleet_id_policies_delete(
        &self,
        fleet_id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/fleets/{}/policies/delete",
            encode_path_segment(fleet_id.as_ref())?
        );
        self.send(reqwest::Method::POST, &path, query, body).await
    }

    /// `POST /api/v1/fleet/fleets/:id/agent_options`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_fleets_by_id_agent_options(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/fleets/{}/agent_options",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::POST, &path, query, body).await
    }

    /// `POST /api/v1/fleet/fleets/:id/policies`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_fleets_by_id_policies(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/fleets/{}/policies",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::POST, &path, query, body).await
    }

    /// `POST /api/v1/fleet/forgot_password`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_forgot_password(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::POST,
            "/api/v1/fleet/forgot_password",
            query,
            body,
        )
        .await
    }

    /// `POST /api/v1/fleet/global/policies`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_global_policies(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::POST,
            "/api/v1/fleet/global/policies",
            query,
            body,
        )
        .await
    }

    /// `POST /api/v1/fleet/global/policies/delete`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_global_policies_delete(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::POST,
            "/api/v1/fleet/global/policies/delete",
            query,
            body,
        )
        .await
    }

    /// `POST /api/v1/fleet/host_name_template`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_host_name_template(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::POST,
            "/api/v1/fleet/host_name_template",
            query,
            body,
        )
        .await
    }

    /// `POST /api/v1/fleet/hosts/:id/apns_ping`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_hosts_by_id_apns_ping(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/hosts/{}/apns_ping",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::POST, &path, query, body).await
    }

    /// `POST /api/v1/fleet/hosts/:id/certificates/:certificate_template_id/resend`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_hosts_by_id_certificates_by_certificate_template_id_resend(
        &self,
        id: impl AsRef<str>,
        certificate_template_id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/hosts/{}/certificates/{}/resend",
            encode_path_segment(id.as_ref())?,
            encode_path_segment(certificate_template_id.as_ref())?
        );
        self.send(reqwest::Method::POST, &path, query, body).await
    }

    /// `POST /api/v1/fleet/hosts/:id/clear_passcode`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_hosts_by_id_clear_passcode(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/hosts/{}/clear_passcode",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::POST, &path, query, body).await
    }

    /// `POST /api/v1/fleet/hosts/:id/configuration_profiles/:profile_uuid/resend`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_hosts_by_id_configuration_profiles_by_profile_uuid_resend(
        &self,
        id: impl AsRef<str>,
        profile_uuid: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/hosts/{}/configuration_profiles/{}/resend",
            encode_path_segment(id.as_ref())?,
            encode_path_segment(profile_uuid.as_ref())?
        );
        self.send(reqwest::Method::POST, &path, query, body).await
    }

    /// `POST /api/v1/fleet/hosts/:id/labels`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_hosts_by_id_labels(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/hosts/{}/labels",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::POST, &path, query, body).await
    }

    /// `POST /api/v1/fleet/hosts/:id/lock`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_hosts_by_id_lock(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/hosts/{}/lock",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::POST, &path, query, body).await
    }

    /// `POST /api/v1/fleet/hosts/:id/managed_account_password/rotate`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_hosts_by_id_managed_account_password_rotate(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/hosts/{}/managed_account_password/rotate",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::POST, &path, query, body).await
    }

    /// `POST /api/v1/fleet/hosts/:id/name_template/resend`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_hosts_by_id_name_template_resend(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/hosts/{}/name_template/resend",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::POST, &path, query, body).await
    }

    /// `POST /api/v1/fleet/hosts/:id/query`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_hosts_by_id_query(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/hosts/{}/query",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::POST, &path, query, body).await
    }

    /// `POST /api/v1/fleet/hosts/:id/recovery_lock_password/rotate`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_hosts_by_id_recovery_lock_password_rotate(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/hosts/{}/recovery_lock_password/rotate",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::POST, &path, query, body).await
    }

    /// `POST /api/v1/fleet/hosts/:id/refetch`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_hosts_by_id_refetch(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/hosts/{}/refetch",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::POST, &path, query, body).await
    }

    /// `POST /api/v1/fleet/hosts/:id/software/:software_title_id/install`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_hosts_by_id_software_by_software_title_id_install(
        &self,
        id: impl AsRef<str>,
        software_title_id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/hosts/{}/software/{}/install",
            encode_path_segment(id.as_ref())?,
            encode_path_segment(software_title_id.as_ref())?
        );
        self.send(reqwest::Method::POST, &path, query, body).await
    }

    /// `POST /api/v1/fleet/hosts/:id/software/:software_title_id/uninstall`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_hosts_by_id_software_by_software_title_id_uninstall(
        &self,
        id: impl AsRef<str>,
        software_title_id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/hosts/{}/software/{}/uninstall",
            encode_path_segment(id.as_ref())?,
            encode_path_segment(software_title_id.as_ref())?
        );
        self.send(reqwest::Method::POST, &path, query, body).await
    }

    /// `POST /api/v1/fleet/hosts/:id/unlock`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_hosts_by_id_unlock(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/hosts/{}/unlock",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::POST, &path, query, body).await
    }

    /// `POST /api/v1/fleet/hosts/:id/wipe`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_hosts_by_id_wipe(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/hosts/{}/wipe",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::POST, &path, query, body).await
    }

    /// `POST /api/v1/fleet/hosts/delete`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_hosts_delete(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::POST,
            "/api/v1/fleet/hosts/delete",
            query,
            body,
        )
        .await
    }

    /// `POST /api/v1/fleet/hosts/identifier/:identifier/query`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_hosts_identifier_by_identifier_query(
        &self,
        identifier: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/hosts/identifier/{}/query",
            encode_path_segment(identifier.as_ref())?
        );
        self.send(reqwest::Method::POST, &path, query, body).await
    }

    /// `POST /api/v1/fleet/hosts/release_ab`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_hosts_release_ab(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::POST,
            "/api/v1/fleet/hosts/release_ab",
            query,
            body,
        )
        .await
    }

    /// `POST /api/v1/fleet/hosts/transfer`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_hosts_transfer(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::POST,
            "/api/v1/fleet/hosts/transfer",
            query,
            body,
        )
        .await
    }

    /// `POST /api/v1/fleet/hosts/transfer/filter`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_hosts_transfer_filter(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::POST,
            "/api/v1/fleet/hosts/transfer/filter",
            query,
            body,
        )
        .await
    }

    /// `POST /api/v1/fleet/invites`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_invites(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(reqwest::Method::POST, "/api/v1/fleet/invites", query, body)
            .await
    }

    /// `POST /api/v1/fleet/labels`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_labels(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(reqwest::Method::POST, "/api/v1/fleet/labels", query, body)
            .await
    }

    /// `POST /api/v1/fleet/login`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_login(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(reqwest::Method::POST, "/api/v1/fleet/login", query, body)
            .await
    }

    /// `POST /api/v1/fleet/logout`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_logout(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(reqwest::Method::POST, "/api/v1/fleet/logout", query, body)
            .await
    }

    /// `POST /api/v1/fleet/managed_local_account`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_managed_local_account(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::POST,
            "/api/v1/fleet/managed_local_account",
            query,
            body,
        )
        .await
    }

    /// `POST /api/v1/fleet/perform_required_password_reset`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_perform_required_password_reset(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::POST,
            "/api/v1/fleet/perform_required_password_reset",
            query,
            body,
        )
        .await
    }

    /// `POST /api/v1/fleet/policies/:policy_id/reset`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_policies_by_policy_id_reset(
        &self,
        policy_id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/policies/{}/reset",
            encode_path_segment(policy_id.as_ref())?
        );
        self.send(reqwest::Method::POST, &path, query, body).await
    }

    /// `POST /api/v1/fleet/queries/run`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_queries_run(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::POST,
            "/api/v1/fleet/queries/run",
            query,
            body,
        )
        .await
    }

    /// `POST /api/v1/fleet/queries/run_by_identifiers`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_queries_run_by_identifiers(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::POST,
            "/api/v1/fleet/queries/run_by_identifiers",
            query,
            body,
        )
        .await
    }

    /// `POST /api/v1/fleet/reports`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_reports(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(reqwest::Method::POST, "/api/v1/fleet/reports", query, body)
            .await
    }

    /// `POST /api/v1/fleet/reports/:id/run`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_reports_by_id_run(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/reports/{}/run",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::POST, &path, query, body).await
    }

    /// `POST /api/v1/fleet/reports/delete`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_reports_delete(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::POST,
            "/api/v1/fleet/reports/delete",
            query,
            body,
        )
        .await
    }

    /// `POST /api/v1/fleet/reset_password`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_reset_password(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::POST,
            "/api/v1/fleet/reset_password",
            query,
            body,
        )
        .await
    }

    /// `POST /api/v1/fleet/scim/Groups`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_scim_groups(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::POST,
            "/api/v1/fleet/scim/Groups",
            query,
            body,
        )
        .await
    }

    /// `POST /api/v1/fleet/scim/Users`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_scim_users(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::POST,
            "/api/v1/fleet/scim/Users",
            query,
            body,
        )
        .await
    }

    /// `POST /api/v1/fleet/scripts`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_scripts(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(reqwest::Method::POST, "/api/v1/fleet/scripts", query, body)
            .await
    }

    /// `POST /api/v1/fleet/scripts/batch/:batch_execution_id/cancel`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_scripts_batch_by_batch_execution_id_cancel(
        &self,
        batch_execution_id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/scripts/batch/{}/cancel",
            encode_path_segment(batch_execution_id.as_ref())?
        );
        self.send(reqwest::Method::POST, &path, query, body).await
    }

    /// `POST /api/v1/fleet/scripts/run`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_scripts_run(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::POST,
            "/api/v1/fleet/scripts/run",
            query,
            body,
        )
        .await
    }

    /// `POST /api/v1/fleet/scripts/run/batch`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_scripts_run_batch(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::POST,
            "/api/v1/fleet/scripts/run/batch",
            query,
            body,
        )
        .await
    }

    /// `POST /api/v1/fleet/setup_experience/eula`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_setup_experience_eula(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::POST,
            "/api/v1/fleet/setup_experience/eula",
            query,
            body,
        )
        .await
    }

    /// `POST /api/v1/fleet/setup_experience/script`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_setup_experience_script(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::POST,
            "/api/v1/fleet/setup_experience/script",
            query,
            body,
        )
        .await
    }

    /// `POST /api/v1/fleet/software/app_store_apps`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_software_app_store_apps(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::POST,
            "/api/v1/fleet/software/app_store_apps",
            query,
            body,
        )
        .await
    }

    /// `POST /api/v1/fleet/software/fleet_maintained_apps`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_software_fleet_maintained_apps(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::POST,
            "/api/v1/fleet/software/fleet_maintained_apps",
            query,
            body,
        )
        .await
    }

    /// `POST /api/v1/fleet/software/package`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_software_package(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::POST,
            "/api/v1/fleet/software/package",
            query,
            body,
        )
        .await
    }

    /// `POST /api/v1/fleet/software/self_service_categories`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_software_self_service_categories(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::POST,
            "/api/v1/fleet/software/self_service_categories",
            query,
            body,
        )
        .await
    }

    /// `POST /api/v1/fleet/software/web_apps`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_software_web_apps(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::POST,
            "/api/v1/fleet/software/web_apps",
            query,
            body,
        )
        .await
    }

    /// `POST /api/v1/fleet/spec/enroll_secret`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_spec_enroll_secret(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::POST,
            "/api/v1/fleet/spec/enroll_secret",
            query,
            body,
        )
        .await
    }

    /// `POST /api/v1/fleet/sso`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_sso(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(reqwest::Method::POST, "/api/v1/fleet/sso", query, body)
            .await
    }

    /// `POST /api/v1/fleet/sso/callback`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_sso_callback(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::POST,
            "/api/v1/fleet/sso/callback",
            query,
            body,
        )
        .await
    }

    /// `POST /api/v1/fleet/targets`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_targets(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(reqwest::Method::POST, "/api/v1/fleet/targets", query, body)
            .await
    }

    /// `POST /api/v1/fleet/translate`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_translate(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::POST,
            "/api/v1/fleet/translate",
            query,
            body,
        )
        .await
    }

    /// `POST /api/v1/fleet/users`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_users(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(reqwest::Method::POST, "/api/v1/fleet/users", query, body)
            .await
    }

    /// `POST /api/v1/fleet/users/:id/require_password_reset`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_users_by_id_require_password_reset(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/users/{}/require_password_reset",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::POST, &path, query, body).await
    }

    /// `POST /api/v1/fleet/users/admin`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_users_admin(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::POST,
            "/api/v1/fleet/users/admin",
            query,
            body,
        )
        .await
    }

    /// `POST /api/v1/fleet/users/api_only`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_post_api_v1_fleet_users_api_only(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::POST,
            "/api/v1/fleet/users/api_only",
            query,
            body,
        )
        .await
    }

    /// `PUT /api/v1/fleet/hosts/:host_id/custom_host_vitals/:id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_put_api_v1_fleet_hosts_by_host_id_custom_host_vitals_by_id(
        &self,
        host_id: impl AsRef<str>,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/hosts/{}/custom_host_vitals/{}",
            encode_path_segment(host_id.as_ref())?,
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::PUT, &path, query, body).await
    }

    /// `PUT /api/v1/fleet/hosts/:id/device_mapping`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_put_api_v1_fleet_hosts_by_id_device_mapping(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/hosts/{}/device_mapping",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::PUT, &path, query, body).await
    }

    /// `PUT /api/v1/fleet/logo`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_put_api_v1_fleet_logo(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(reqwest::Method::PUT, "/api/v1/fleet/logo", query, body)
            .await
    }

    /// `PUT /api/v1/fleet/microsoft_graph_credentials`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_put_api_v1_fleet_microsoft_graph_credentials(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::PUT,
            "/api/v1/fleet/microsoft_graph_credentials",
            query,
            body,
        )
        .await
    }

    /// `PUT /api/v1/fleet/scim/Groups/:id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_put_api_v1_fleet_scim_groups_by_id(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/scim/Groups/{}",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::PUT, &path, query, body).await
    }

    /// `PUT /api/v1/fleet/scim/Users/:id`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_put_api_v1_fleet_scim_users_by_id(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/scim/Users/{}",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::PUT, &path, query, body).await
    }

    /// `PUT /api/v1/fleet/setup_experience/software`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_put_api_v1_fleet_setup_experience_software(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::PUT,
            "/api/v1/fleet/setup_experience/software",
            query,
            body,
        )
        .await
    }

    /// `PUT /api/v1/fleet/software/titles/:id/icon`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_put_api_v1_fleet_software_titles_by_id_icon(
        &self,
        id: impl AsRef<str>,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        let path = format!(
            "/api/v1/fleet/software/titles/{}/icon",
            encode_path_segment(id.as_ref())?
        );
        self.send(reqwest::Method::PUT, &path, query, body).await
    }

    /// `PUT /api/v1/fleet/spec/custom_host_vitals`
    ///
    /// # Errors
    /// See [raw request errors](RawApiEndpoint#errors).
    pub async fn ep_put_api_v1_fleet_spec_custom_host_vitals(
        &self,
        query: Option<ApiQuery<'_>>,
        body: Option<&ApiRequestBody>,
    ) -> Result<ApiResponse> {
        self.send(
            reqwest::Method::PUT,
            "/api/v1/fleet/spec/custom_host_vitals",
            query,
            body,
        )
        .await
    }
}
