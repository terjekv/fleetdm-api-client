use fleetdm_api_client::error::FleetError;
use fleetdm_api_client::models::fleet::CreateFleetRequest;
use fleetdm_api_client::models::label::CreateLabelRequest;
use fleetdm_api_client::models::policy::CreatePolicyRequest;
use fleetdm_api_client::models::report::CreateReportRequest;
use fleetdm_api_client::models::script::CreateScriptRequest;
use fleetdm_api_client::models::user::CreateUserRequest;
use fleetdm_api_client::{FleetClient, RetryPolicy};
use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::path::Path;

#[path = "../tests/support/mod.rs"]
mod support;

#[derive(Serialize, Deserialize)]
struct PendingFixture {
    token: String,
    user_password: String,
    run_id: String,
    host_id: u64,
    original_fleet_id: u64,
    fleet_id: Option<u64>,
    report_id: Option<u64>,
    label_id: Option<u64>,
    policy_id: Option<u64>,
    script_id: Option<u64>,
    user_id: Option<u64>,
}

fn write_manifest(path: &Path, value: &impl Serialize) -> Result<(), Box<dyn std::error::Error>> {
    let directory = path.parent().ok_or("missing manifest directory")?;
    let mut temporary = tempfile::NamedTempFile::new_in(directory)?;
    serde_json::to_writer(&mut temporary, value)?;
    temporary.persist_noclobber(path)?;
    Ok(())
}

async fn client() -> Result<FleetClient, Box<dyn std::error::Error>> {
    let url = env::var("FLEET_URL")?;
    let email = env::var("FLEET_EMAIL")?;
    let password = env::var("FLEET_PASSWORD")?;
    Ok(FleetClient::builder(url)?
        .with_retry_policy(RetryPolicy::aggressive())
        .login(email, password)
        .await?
        .build_for_server()
        .await?)
}

async fn setup(path: &Path, preview: bool) -> Result<(), Box<dyn std::error::Error>> {
    let client = client().await?;
    let hosts = client.hosts().list().per_page(1).send().await?;
    let host = hosts
        .hosts()
        .first()
        .ok_or("Fleet preview did not contain a host to use as a fixture")?;
    let run_id = format!(
        "api-client-{}-{}",
        std::process::id(),
        fleetdm_api_client::Timestamp::now().as_microsecond()
    );
    let mut fixture = PendingFixture {
        token: client.token().to_string(),
        user_password: support::fixture_password()?,
        run_id: run_id.clone(),
        host_id: host.id(),
        original_fleet_id: host.team_id().unwrap_or(0),
        fleet_id: None,
        report_id: None,
        label_id: None,
        policy_id: None,
        script_id: None,
        user_id: None,
    };

    let result: Result<(), Box<dyn std::error::Error>> = async {
        fixture.report_id = Some(
            client
                .reports()
                .create(CreateReportRequest {
                    name: format!("{run_id}-report"),
                    query: "SELECT * FROM osquery_info".to_string(),
                    description: Some("Deterministic API client live fixture".to_string()),
                    interval: Some(0),
                    discard_data: Some(false),
                    ..Default::default()
                })
                .await?
                .report()
                .id(),
        );

        fixture.label_id = Some(
            client
                .labels()
                .create(CreateLabelRequest {
                    name: format!("{run_id}-label"),
                    description: "Deterministic API client live fixture".to_string(),
                    query: "SELECT 1".to_string(),
                    platform: None,
                })
                .await?
                .label()
                .id(),
        );

        fixture.policy_id = Some(
            client
                .policies()
                .create(CreatePolicyRequest {
                    name: format!("{run_id}-policy"),
                    query: "SELECT 1 FROM osquery_info WHERE version != ''".to_string(),
                    description: "Deterministic API client live fixture".to_string(),
                    resolution: Some("No action required; this is a test fixture".to_string()),
                    team_id: None,
                    platform: None,
                    critical: Some(false),
                    conditional_access_enabled: None,
                })
                .await?
                .policy()
                .id(),
        );

        fixture.script_id = Some(
            client
                .scripts()
                .create(CreateScriptRequest::new(
                    format!("{run_id}.sh"),
                    "#!/bin/sh\necho fleet-api-client-fixture\n",
                ))
                .await?
                .script_id(),
        );

        fixture.user_id = Some(
            client
                .users()
                .create(CreateUserRequest {
                    name: format!("Live Fixture {run_id}"),
                    email: format!("{run_id}@example.test"),
                    password: Some(fixture.user_password.clone()),
                    global_role: Some("observer".to_string()),
                    sso_enabled: Some(false),
                    api_only: Some(false),
                    teams: None,
                })
                .await?
                .user()
                .id(),
        );

        if preview {
            match client
                .fleets()
                .create(CreateFleetRequest {
                    name: format!("{run_id}-fleet"),
                })
                .await
            {
                Ok(created) => {
                    let fleet_id = created.fleet().id();
                    fixture.fleet_id = Some(fleet_id);
                    client
                        .hosts()
                        .transfer(fleet_id, vec![fixture.host_id])
                        .await?;
                }
                Err(FleetError::PremiumRequired { .. }) => {}
                Err(error) => return Err(error.into()),
            }
        }
        write_manifest(path, &fixture)
    }
    .await;

    if let Err(error) = result {
        if let Err(cleanup) = cleanup_pending(&client, &fixture).await {
            return Err(format!("fixture setup failed ({error}), {cleanup}").into());
        }
        return Err(error);
    }

    println!(
        "seeded live fixture {} (fleet: {})",
        fixture.run_id,
        fixture
            .fleet_id
            .map_or_else(|| "not created".to_string(), |id| id.to_string())
    );
    Ok(())
}

async fn cleanup_pending(
    client: &FleetClient,
    fixture: &PendingFixture,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut failures = Vec::new();
    if let Some(id) = fixture.fleet_id {
        if client
            .hosts()
            .transfer(fixture.original_fleet_id, vec![fixture.host_id])
            .await
            .is_err()
        {
            failures.push(format!("restore host {} from fleet {id}", fixture.host_id));
        } else if client.fleets().delete(id).await.is_err() {
            failures.push(format!("delete fleet {id}"));
        }
    }
    if let Some(id) = fixture.user_id
        && client.users().delete(id).await.is_err()
    {
        failures.push(format!("delete user {id}"));
    }
    if let Some(id) = fixture.script_id
        && client.scripts().delete(id).await.is_err()
    {
        failures.push(format!("delete script {id}"));
    }
    if let Some(id) = fixture.policy_id
        && client.policies().delete(id).await.is_err()
    {
        failures.push(format!("delete policy {id}"));
    }
    if let Some(id) = fixture.report_id
        && client.reports().delete(id).await.is_err()
    {
        failures.push(format!("delete report {id}"));
    }
    if let Some(id) = fixture.label_id
        && client.labels().delete(id).await.is_err()
    {
        failures.push(format!("delete label {id}"));
    }
    if !failures.is_empty() {
        return Err(format!("fixture cleanup failed to {}", failures.join(", ")).into());
    }
    Ok(())
}

async fn cleanup(path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let fixture: PendingFixture = serde_json::from_slice(&fs::read(path)?)?;
    let client = FleetClient::builder(env::var("FLEET_URL")?)?
        .with_retry_policy(RetryPolicy::aggressive())
        .with_token(&fixture.token)?
        .build_for_server()
        .await?;
    cleanup_pending(&client, &fixture).await?;
    println!("cleaned live fixture {}", fixture.run_id);
    Ok(())
}

async fn authenticate(path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let client = client().await?;
    write_manifest(path, &serde_json::json!({ "token": client.token() }))?;
    println!("wrote shared live-test token");
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let command = args
        .next()
        .ok_or("expected setup, cleanup, or authenticate command")?;
    let path = args.next().ok_or("expected fixture manifest path")?;
    if args.next().is_some() {
        return Err("unexpected extra arguments".into());
    }
    match command.as_str() {
        "setup" => setup(Path::new(&path), true).await,
        "setup-external" => setup(Path::new(&path), false).await,
        "cleanup" => cleanup(Path::new(&path)).await,
        "authenticate" => authenticate(Path::new(&path)).await,
        _ => Err(format!("unknown command: {command}").into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wiremock::{
        Mock, MockServer, ResponseTemplate,
        matchers::{method, path},
    };

    #[test]
    fn failed_publish_preserves_existing_manifest_and_leaves_no_temporary_credentials() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("fixture.json");
        write_manifest(&file, &"original").unwrap();
        assert!(write_manifest(&file, &"replacement").is_err());
        assert_eq!(fs::read_to_string(file).unwrap(), r#""original""#);
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    #[tokio::test]
    async fn failed_restore_keeps_the_fleet_but_continues_independent_cleanup() {
        let server = MockServer::start().await;
        let client = FleetClient::builder(server.uri())
            .unwrap()
            .with_token("fixture")
            .unwrap()
            .build();
        Mock::given(method("POST"))
            .and(path("/api/v1/fleet/hosts/transfer"))
            .respond_with(ResponseTemplate::new(500))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("DELETE"))
            .and(path("/api/v1/fleet/users/3"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({})))
            .expect(1)
            .mount(&server)
            .await;
        let fixture = PendingFixture {
            token: String::new(),
            user_password: String::new(),
            run_id: "test".into(),
            host_id: 1,
            original_fleet_id: 0,
            fleet_id: Some(2),
            user_id: Some(3),
            report_id: None,
            label_id: None,
            policy_id: None,
            script_id: None,
        };
        let err = cleanup_pending(&client, &fixture).await.unwrap_err();
        assert!(err.to_string().contains("restore host 1"));
        assert_eq!(server.received_requests().await.unwrap().len(), 2);
    }
}
