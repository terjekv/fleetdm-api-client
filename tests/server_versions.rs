//! Contract tests for the curated routes that differ between Fleet 4 and 5.
use fleetdm_api_client::{FleetClient, FleetError, Result, models::CreatePolicyRequest};
use serde_json::json;
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{body_json, header, method, path, query_param},
};

async fn connect(server: &MockServer, version: &str) -> Result<FleetClient> {
    Mock::given(method("GET"))
        .and(path("/api/v1/fleet/version"))
        .and(header("Authorization", "Bearer fixture"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "version":version, "branch":"main", "revision":"test",
            "go_version":"go", "build_date":"", "build_user":""
        })))
        .expect(1)
        .mount(server)
        .await;
    FleetClient::builder(server.uri())?
        .with_token("fixture")?
        .build_for_server()
        .await
}

#[tokio::test]
async fn the_version_probe_selects_routes_before_dispatch() -> Result<()> {
    for (version, policies, scope, report, host, tokens) in [
        (
            "v4.96.0",
            "global/policies",
            "team_id",
            "reports/id/42",
            "hosts/identifier/test%20host",
            "abm_tokens",
        ),
        (
            "5.0.1",
            "policies",
            "fleet_id",
            "reports/42",
            "hosts/test%20host",
            "ab_tokens",
        ),
    ] {
        let server = MockServer::start().await;
        let client = connect(&server, version).await?;
        Mock::given(method("GET"))
            .and(path(format!("/api/v1/fleet/{policies}")))
            .and(query_param(scope, "8"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"policies":[]})))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path(format!("/api/v1/fleet/{policies}/delete")))
            .and(body_json(json!({"ids":[7]})))
            .respond_with(ResponseTemplate::new(204))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("DELETE"))
            .and(path(format!("/api/v1/fleet/{report}")))
            .respond_with(ResponseTemplate::new(204))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path(format!("/api/v1/fleet/{host}")))
            .respond_with(ResponseTemplate::new(404))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path(format!("/api/v1/fleet/{tokens}")))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({(tokens):[]})))
            .expect(1)
            .mount(&server)
            .await;

        assert!(
            client
                .policies()
                .list()
                .team_id(8)
                .send()
                .await?
                .policies()
                .is_empty()
        );
        client.policies().delete(7).await?;
        client.clone().reports().delete(42).await?;
        assert!(matches!(
            client.hosts().get_by_identifier("test host").await,
            Err(FleetError::NotFound(_))
        ));
        assert!(
            client
                .integrations()
                .list_abm_tokens()
                .await?
                .abm_tokens()
                .is_empty()
        );
        assert_eq!(server.received_requests().await.unwrap().len(), 6);
    }
    Ok(())
}

#[tokio::test]
async fn numeric_report_names_require_confirmed_fleet_4() -> Result<()> {
    let server = MockServer::start().await;
    let pinned = FleetClient::builder(server.uri())?
        .with_token("fixture")?
        .build();
    assert!(matches!(
        pinned.reports().delete_by_name("42", None).await,
        Err(FleetError::Validation(_))
    ));
    assert!(server.received_requests().await.unwrap().is_empty());

    let client = connect(&server, "4.96.0").await?;
    Mock::given(method("DELETE"))
        .and(path("/api/v1/fleet/reports/42"))
        .respond_with(ResponseTemplate::new(204))
        .expect(1)
        .mount(&server)
        .await;
    client.reports().delete_by_name("42", None).await
}

#[tokio::test]
async fn fleet_5_rejects_incompatible_operations_before_sending() -> Result<()> {
    let server = MockServer::start().await;
    let client = connect(&server, "5.0.1").await?;
    for name in ["42", "unrelated"] {
        assert!(matches!(
            client.reports().delete_by_name(name, None).await,
            Err(FleetError::Validation(_))
        ));
    }
    assert!(matches!(
        client.commands().list().send_detailed().await,
        Err(FleetError::Validation(_))
    ));
    let policy = CreatePolicyRequest {
        name: "policy".into(),
        query: "SELECT 1".into(),
        description: String::new(),
        resolution: None,
        team_id: None,
        platform: None,
        critical: None,
        conditional_access_enabled: Some(false),
    };
    assert!(matches!(
        client.policies().create(policy).await,
        Err(FleetError::Validation(_))
    ));
    assert_eq!(server.received_requests().await.unwrap().len(), 1);
    Ok(())
}

#[tokio::test]
async fn unknown_servers_do_not_default_to_a_mutation_route() {
    for version in ["", "4.invalid", "6.0.0"] {
        let server = MockServer::start().await;
        assert!(matches!(
            connect(&server, version).await,
            Err(FleetError::Config(_))
        ));
        assert_eq!(server.received_requests().await.unwrap().len(), 1);
    }
}
