//! Config endpoint tests

use crate::live_client;
use fleetdm_api_client::FleetClient;
use fleetdm_api_client::Result;

#[tokio::test]
async fn get_config() -> Result<()> {
    let client: FleetClient = live_client!();

    let config = client.config().get().await?;
    assert!(
        !config.org_info().org_name().is_empty(),
        "org name should not be empty"
    );

    Ok(())
}

#[tokio::test]
async fn get_enroll_secrets() -> Result<()> {
    let client: FleetClient = live_client!();

    let secrets = client.config().get_enroll_secrets().await?;

    let list = secrets.secrets().expect("missing enrollment spec");
    assert!(list.iter().all(|secret| !secret.secret().is_empty()));

    Ok(())
}
