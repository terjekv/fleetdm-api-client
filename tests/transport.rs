use fleetdm_api_client::{FleetClient, FleetError, RetryPolicy, models::FileUpload};
use std::time::Duration;
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{body_string_contains, header, method, path, query_param},
};

mod support;

fn policy(max_retries: u32) -> RetryPolicy {
    RetryPolicy {
        max_retries,
        base_delay: Duration::ZERO,
        max_delay: Duration::ZERO,
        use_jitter: false,
        respect_retry_after: true,
    }
}

#[tokio::test]
async fn label_retry_policy_is_resolved_once() {
    let server = MockServer::start().await;
    let client = FleetClient::builder(server.uri())
        .unwrap()
        .with_retry_policy(policy(1))
        .with_token("mock")
        .unwrap()
        .build();
    let labels = client.labels();
    for (builder, count) in [
        (labels.list().no_retry(), 1),
        (labels.list(), 2),
        (labels.list().with_retry(policy(2)), 3),
    ] {
        Mock::given(method("GET"))
            .and(path("/api/v1/fleet/labels"))
            .respond_with(ResponseTemplate::new(429))
            .mount(&server)
            .await;
        assert!(matches!(
            builder.send().await,
            Err(FleetError::RateLimit { .. })
        ));
        assert_eq!(server.received_requests().await.unwrap().len(), count);
        server.reset().await;
    }
}

#[tokio::test]
async fn invalid_segments_fail_locally_in_both_surfaces() {
    let server = MockServer::start().await;
    let client = FleetClient::builder(server.uri())
        .unwrap()
        .with_token("mock")
        .unwrap()
        .build();
    for segment in ["", "  ", ".", ".."] {
        assert!(matches!(
            client
                .raw_api()
                .ep_get_api_v1_fleet_hosts_by_id(segment, None)
                .await,
            Err(FleetError::Validation(_))
        ));
        assert!(matches!(
            client.hosts().get_by_identifier(segment).await,
            Err(FleetError::Validation(_))
        ));
        assert!(matches!(
            client.reports().delete_by_name(segment, None).await,
            Err(FleetError::Validation(_))
        ));
    }
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn encoding_preserves_repeated_keys_and_dotted_names() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200))
        .expect(1)
        .mount(&server)
        .await;
    let client = FleetClient::builder(server.uri())
        .unwrap()
        .with_token("mock")
        .unwrap()
        .build();
    client
        .raw_api()
        .ep_get_api_v1_fleet_hosts_by_id(
            "a.b/Æ%2e",
            Some(&[("x/+=", "?%&# "), ("a", ""), ("a", "b")]),
        )
        .await
        .unwrap();
    let requests = server.received_requests().await.unwrap();
    assert_eq!(
        requests[0].url.path(),
        "/api/v1/fleet/hosts/a.b%2F%C3%86%252e"
    );
    assert_eq!(
        requests[0].url.query(),
        Some("x%2F%2B%3D=%3F%25%26%23%20&a=&a=b")
    );
}

#[tokio::test]
async fn explicit_timeout_keeps_custom_client_before_and_after_login() {
    let server = MockServer::start().await;
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert(
        "x-fixture",
        reqwest::header::HeaderValue::from_static("custom"),
    );
    let custom = reqwest::Client::builder()
        .default_headers(headers)
        .build()
        .unwrap();
    Mock::given(method("POST"))
        .and(header("x-fixture", "custom"))
        .and(path("/api/v1/fleet/login"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"token":"mock"})))
        .expect(2)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(header("x-fixture", "custom"))
        .and(header("authorization", "Bearer mock"))
        .and(query_param("q", "query-marker"))
        .respond_with(ResponseTemplate::new(200).set_delay(Duration::from_secs(3)))
        .expect(2)
        .mount(&server)
        .await;
    for timeout_last in [true, false] {
        let builder = FleetClient::builder(server.uri()).unwrap();
        let limit = Duration::from_millis(300);
        let builder = if timeout_last {
            builder.http_client(custom.clone()).timeout(limit).unwrap()
        } else {
            builder.timeout(limit).unwrap().http_client(custom.clone())
        };
        let client = builder
            .login("test@example.test", support::fixture_password().unwrap())
            .await
            .unwrap()
            .build();
        let Err(FleetError::Timeout(message)) = client
            .raw_api()
            .ep_get_api_v1_fleet_hosts_by_id("path-marker", Some(&[("q", "query-marker")]))
            .await
        else {
            panic!("expected a timeout");
        };
        assert!(!message.contains("marker"));
    }
}

#[tokio::test]
async fn retries_rebuild_the_same_multipart_payload() {
    let server = MockServer::start().await;
    let client = FleetClient::builder(server.uri())
        .unwrap()
        .with_retry_policy(policy(1))
        .with_token("mock")
        .unwrap()
        .build();
    for status in [429, 204] {
        Mock::given(method("POST"))
            .and(path("/api/v1/fleet/setup_experience/eula"))
            .and(body_string_contains("terms.pdf"))
            .and(body_string_contains("fixture-content"))
            .respond_with(ResponseTemplate::new(status))
            .up_to_n_times(1)
            .expect(1)
            .mount(&server)
            .await;
    }
    client
        .setup_experience()
        .create_eula(FileUpload::new("terms.pdf", b"fixture-content").unwrap())
        .await
        .unwrap();
}

#[tokio::test]
async fn file_package_upload_reopens_for_retries_and_never_sends_empty_files() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("installer.pkg");
    let server = MockServer::start().await;
    let client = FleetClient::builder(server.uri())
        .unwrap()
        .with_retry_policy(policy(1))
        .with_token("mock")
        .unwrap()
        .build();
    let options = fleetdm_api_client::models::SoftwarePackageOptions {
        fleet_id: Some(7),
        ..Default::default()
    };
    std::fs::write(&file, []).unwrap();
    assert!(matches!(
        client.software().upload_package_file(&file, &options).await,
        Err(FleetError::Validation(_))
    ));
    assert!(server.received_requests().await.unwrap().is_empty());
    std::fs::write(&file, b"package-contents").unwrap();
    for response in [
        ResponseTemplate::new(429),
        ResponseTemplate::new(200).set_body_json(serde_json::json!({"software_package":{
            "fleet_id":7,"title_id":42,"name":"installer.pkg","platform":"darwin","version":"1"
        }})),
    ] {
        Mock::given(method("POST"))
            .and(path("/api/v1/fleet/software/package"))
            .and(body_string_contains("installer.pkg"))
            .and(body_string_contains("package-contents"))
            .and(body_string_contains("fleet_id"))
            .respond_with(response)
            .up_to_n_times(1)
            .expect(1)
            .mount(&server)
            .await;
    }
    let uploaded = client
        .software()
        .upload_package_file(&file, &options)
        .await
        .unwrap();
    assert_eq!(uploaded.software_package().title_id(), 42);
    Mock::given(method("GET"))
        .and(path("/api/v1/fleet/software/titles/42/package"))
        .respond_with(ResponseTemplate::new(200).set_body_bytes(b"package-contents".as_slice()))
        .mount(&server)
        .await;
    let mut stream = client.software().download_package(42, 7).await.unwrap();
    let mut downloaded = Vec::new();
    while let Some(chunk) = stream.next_bytes().await.unwrap() {
        downloaded.extend_from_slice(&chunk);
    }
    assert_eq!(downloaded, b"package-contents");
}
