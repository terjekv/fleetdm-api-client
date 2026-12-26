//! MDM commands endpoint tests

use crate::{live_client, live_fixture};
use fleetdm_api_client::FleetClient;
use fleetdm_api_client::Result;

#[tokio::test]
async fn list_commands() -> Result<()> {
    let client: FleetClient = live_client!();

    let host = client.hosts().get(live_fixture!().host_id).await?;
    let result = client
        .commands()
        .list()
        .host_identifier(host.host().uuid())
        .per_page(10)
        .send_detailed()
        .await;
    match result {
        Ok(commands) => {
            assert!(
                commands.results().len() <= 10,
                "should respect per_page limit"
            );
            for cmd in commands.results() {
                assert!(!cmd.command_uuid().is_empty(), "command should have uuid");
                assert!(
                    !cmd.request_type().is_empty(),
                    "command should have request_type"
                );
                assert!(!cmd.status().is_empty(), "command should have status");
                assert!(
                    !cmd.host_uuid().is_empty(),
                    "command should have a host UUID"
                );
            }
        }
        Err(error) if crate::live::common::is_mdm_unavailable(&error) => {
            // MDM not configured — acceptable
        }
        Err(error) => return Err(error),
    }

    Ok(())
}

#[tokio::test]
async fn list_commands_with_filters() -> Result<()> {
    let client: FleetClient = live_client!();

    // Filter by a nonexistent host — should return empty or error if MDM not configured
    let result = client
        .commands()
        .list()
        .host_identifier("nonexistent-host-identifier-xyz")
        .per_page(10)
        .send_detailed()
        .await;

    match result {
        Ok(filtered) => {
            assert!(
                filtered.results().is_empty(),
                "filtering by bogus host_identifier should return no commands"
            );
        }
        Err(error) if crate::live::common::is_mdm_unavailable(&error) => {
            // MDM not configured — acceptable
        }
        Err(error) => return Err(error),
    }

    // Filter by request_type
    let host = client.hosts().get(live_fixture!().host_id).await?;
    let result = client
        .commands()
        .list()
        .host_identifier(host.host().uuid())
        .request_type("DeviceLock")
        .per_page(10)
        .send_detailed()
        .await;

    match result {
        Ok(by_type) => {
            for cmd in by_type.results() {
                assert_eq!(
                    cmd.request_type(),
                    "DeviceLock",
                    "filtered commands should match request_type"
                );
            }
        }
        Err(error) if crate::live::common::is_mdm_unavailable(&error) => {
            // MDM not configured — acceptable
        }
        Err(error) => return Err(error),
    }

    Ok(())
}
