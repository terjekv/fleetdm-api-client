//! Exercise session deletion only on the run's dedicated user.
use crate::{live_client, live_fixture};
use fleetdm_api_client::{FleetClient, FleetError, Result, RetryPolicy};
use serde::Deserialize;
use std::collections::BTreeSet;

#[derive(Deserialize)]
struct Session {
    session_id: u64,
}
#[derive(Deserialize)]
struct Sessions {
    #[serde(deserialize_with = "Option::deserialize")]
    sessions: Option<Vec<Session>>,
}

async fn ids(client: &FleetClient, user: u64) -> Result<BTreeSet<u64>> {
    let sessions: Sessions = client
        .raw_api()
        .ep_get_api_v1_fleet_users_by_id_sessions(user.to_string(), None)
        .await?
        .json()?;
    Ok(sessions
        .sessions
        .unwrap_or_default()
        .into_iter()
        .map(|s| s.session_id)
        .collect())
}

#[tokio::test]
async fn delete_session() -> Result<()> {
    let client = live_client!();
    let fixture = live_fixture!();
    let before = ids(&client, fixture.user_id).await?;
    // Fleet may require a password change before this new user can call /me.
    // Identify the session by its appearance on this user only, via the admin.
    let disposable = FleetClient::builder(crate::live::common::credentials()?.0)?
        .with_retry_policy(RetryPolicy::aggressive())
        .login(
            format!("{}@example.test", fixture.run_id),
            &fixture.user_password,
        )
        .await?
        .build();
    let after_login = ids(&client, fixture.user_id).await?;
    let added: Vec<_> = after_login.difference(&before).copied().collect();
    let [id] = added.as_slice() else {
        return Err(FleetError::Config(
            "cannot identify the new fixture session".into(),
        ));
    };
    client.sessions().delete(*id).await?;
    assert_eq!(ids(&client, fixture.user_id).await?, before);
    assert!(matches!(
        disposable.auth().me().await,
        Err(FleetError::Authentication(_))
    ));
    client.auth().me().await?;
    Ok(())
}
