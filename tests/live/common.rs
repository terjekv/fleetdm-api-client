//! Common utilities for live integration tests

use fleetdm_api_client::{FleetClient, Result, RetryPolicy};
use serde::{Deserialize, de::DeserializeOwned};
use std::env;
use std::fs;
use std::sync::LazyLock;
use tokio::sync::OnceCell;

// Keep the token across test runtimes, but construct a fresh HTTP client in each.
static AUTH_TOKEN: OnceCell<String> = OnceCell::const_new();
static LIVE_FIXTURE: LazyLock<Result<Option<LiveFixture>>> =
    LazyLock::new(|| read_manifest("FLEET_FIXTURE_FILE"));

/// Short numeric suffix for resources created during a live run.
pub fn fixture_suffix() -> i64 {
    fleetdm_api_client::Timestamp::now().as_microsecond()
}

/// Only an explicit license failure indicates an unavailable premium feature.
pub fn is_optional_feature_error(error: &fleetdm_api_client::FleetError) -> bool {
    matches!(
        error,
        fleetdm_api_client::FleetError::PremiumRequired { .. }
    )
}

/// An unconfigured MDM preview cannot serve device or profile requests.
pub fn is_mdm_unavailable(error: &fleetdm_api_client::FleetError) -> bool {
    is_optional_feature_error(error)
        || matches!(error,
        fleetdm_api_client::FleetError::BadRequest(message)
        if message.starts_with("MDM features aren't turned on in Fleet."))
}

#[derive(Deserialize)]
pub struct LiveFixture {
    token: String,
    pub user_password: String,
    pub run_id: String,
    pub host_id: u64,
    #[serde(rename = "original_fleet_id")]
    pub _original_fleet_id: u64,
    pub fleet_id: Option<u64>,
    pub report_id: u64,
    pub label_id: u64,
    pub policy_id: u64,
    pub script_id: u64,
    pub user_id: u64,
}

#[derive(Deserialize)]
struct SharedToken {
    token: String,
}

fn read_manifest<T: DeserializeOwned>(variable: &str) -> Result<Option<T>> {
    let Some(path) = env::var_os(variable).filter(|path| !path.is_empty()) else {
        return Ok(None);
    };
    let bytes = fs::read(path).map_err(|error| {
        fleetdm_api_client::FleetError::Config(format!("could not read {variable}: {error}"))
    })?;
    serde_json::from_slice(&bytes)
        .map(Some)
        .map_err(|_| fleetdm_api_client::FleetError::Config(format!("invalid {variable} manifest")))
}

pub fn fixture() -> Result<Option<&'static LiveFixture>> {
    LIVE_FIXTURE
        .as_ref()
        .map(Option::as_ref)
        .map_err(Clone::clone)
}

pub fn credentials() -> Result<(String, String, String)> {
    live_config().ok_or_else(|| {
        fleetdm_api_client::FleetError::Config(
            "Use scripts/live-test.sh to opt in to live tests".into(),
        )
    })
}

pub fn live_config() -> Option<(String, String, String)> {
    if env::var("FLEET_LIVE").ok().as_deref() != Some("1") {
        return None;
    }

    let url = env::var("FLEET_URL").ok()?;
    let email = env::var("FLEET_EMAIL").ok()?;
    let password = env::var("FLEET_PASSWORD").ok()?;
    Some((url, email, password))
}

pub async fn authenticated_client() -> Result<Option<FleetClient>> {
    let Some((url, email, password)) = live_config() else {
        return Ok(None);
    };

    let token = AUTH_TOKEN
        .get_or_try_init(|| async {
            if let Some(data) = fixture()? {
                return Ok::<_, fleetdm_api_client::FleetError>(data.token.clone());
            }
            if let Some(data) = read_manifest::<SharedToken>("FLEET_TOKEN_FILE")? {
                return Ok(data.token);
            }
            let client = FleetClient::builder(&url)?
                .with_retry_policy(RetryPolicy::aggressive())
                .login(email, password)
                .await?
                .build();
            Ok(client.token().to_owned())
        })
        .await?;

    let client = FleetClient::builder(&url)?
        .with_retry_policy(RetryPolicy::aggressive())
        .with_token(token)?
        .build_for_server()
        .await?;

    Ok(Some(client))
}
