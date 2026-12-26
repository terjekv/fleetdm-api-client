//! Response contracts for the pinned examples and Fleet 4 and 5 previews.
use fleetdm_api_client::{FleetClient, FleetError, models::*};
use serde_json::json;
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{body_bytes, body_json, method, path, query_param},
};

fn client(server: &MockServer) -> FleetClient {
    FleetClient::builder(server.uri())
        .unwrap()
        .with_token("fixture")
        .unwrap()
        .build()
}

#[tokio::test]
async fn device_actions_use_path_ids_and_redact_pins() {
    let server = MockServer::start().await;
    let client = client(&server);
    for action in ["lock", "unlock", "wipe"] {
        Mock::given(method("POST"))
            .and(path(format!("/api/v1/fleet/hosts/42/{action}")))
            .and(body_bytes(Vec::<u8>::new()))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "device_status":"unlocked", "pending_action":action, "unlock_pin":"private-marker"
            })))
            .expect(1)
            .mount(&server)
            .await;
    }
    let lock = client.hosts().lock(42).await.unwrap();
    assert_eq!(lock.host_id(), 42);
    assert_eq!(lock.unlock_pin(), Some("private-marker"));
    assert!(!format!("{lock:?}").contains("private-marker"));
    let unlock = client.hosts().request_unlock(42).await.unwrap();
    assert_eq!(unlock.host_id(), 42);
    assert_eq!(unlock.unlock_pin(), Some("private-marker"));
    assert!(!format!("{unlock:?}").contains("private-marker"));
    let wipe = client.hosts().wipe(42).await.unwrap();
    assert_eq!(wipe.host_id(), 42);
    assert_eq!(wipe.pending_action(), Some("wipe"));
    assert_eq!(wipe.device_status(), Some("unlocked"));
}

#[tokio::test]
async fn device_actions_accept_legacy_response_and_reject_zero_ids() {
    let server = MockServer::start().await;
    let client = client(&server);
    assert!(matches!(
        client.hosts().wipe(0).await,
        Err(FleetError::Validation(_))
    ));
    assert!(server.received_requests().await.unwrap().is_empty());
    Mock::given(method("POST"))
        .and(path("/api/v1/fleet/hosts/9/unlock"))
        .and(body_json(json!({"pin":"fixture"})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"host_id":9})))
        .expect(1)
        .mount(&server)
        .await;
    assert_eq!(
        client
            .hosts()
            .unlock(
                9,
                UnlockHostRequest {
                    pin: "fixture".into()
                }
            )
            .await
            .unwrap()
            .host_id(),
        9
    );
}

#[tokio::test]
async fn ambiguous_device_acknowledgements_do_not_trigger_resubmission() {
    let server = MockServer::start().await;
    let client = client(&server);
    for (path_suffix, body) in [
        ("hosts/9/wipe", json!({"host_id":10})),
        ("hosts/9/lock", json!({})),
        ("commands/run", json!({})),
    ] {
        Mock::given(method("POST"))
            .and(path(format!("/api/v1/fleet/{path_suffix}")))
            .respond_with(ResponseTemplate::new(200).set_body_json(body))
            .expect(1)
            .mount(&server)
            .await;
    }
    assert!(matches!(
        client.hosts().wipe(9).await,
        Err(FleetError::Serialization(_))
    ));
    assert!(matches!(
        client.hosts().lock(9).await,
        Err(FleetError::Serialization(_))
    ));
    assert!(matches!(
        client
            .commands()
            .enqueue(b"<plist/>", &["device".into()])
            .await,
        Err(FleetError::Serialization(_))
    ));
}

#[tokio::test]
async fn submission_receipt_does_not_imply_script_completion() {
    let server = MockServer::start().await;
    let client = client(&server);
    Mock::given(method("POST"))
        .and(path("/api/v1/fleet/scripts/run"))
        .and(body_json(json!({"host_id":42,"script_id":7})))
        .respond_with(
            ResponseTemplate::new(202)
                .set_body_json(json!({"host_id":42,"execution_id":"pending"})),
        )
        .expect(1)
        .mount(&server)
        .await;
    let receipt = client
        .scripts()
        .submit(RunScriptRequest {
            host_id: 42,
            script_id: 7,
        })
        .await
        .unwrap();
    assert_eq!(receipt.host_id(), 42);
    assert_eq!(receipt.execution_id(), "pending");
    assert_eq!(server.received_requests().await.unwrap().len(), 1);
    Mock::given(method("GET"))
        .and(path("/api/v1/fleet/scripts/results/pending"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "host_id":42,"execution_id":"pending","script_id":null,"exit_code":null,
            "created_at":"2026-10-10T10:11:12.123+01:00","message":"waiting","host_timeout":false
        })))
        .expect(1)
        .mount(&server)
        .await;
    let poll = client
        .scripts()
        .get_result(receipt.execution_id())
        .await
        .unwrap();
    assert_eq!(poll.script_id_opt(), None);
    assert_eq!(poll.exit_code(), None);
    assert_eq!(poll.host_timeout(), Some(false));
    assert_eq!(poll.message(), Some("waiting"));
    assert_eq!(
        serde_json::to_value(poll.created_at_opt()).unwrap(),
        "2026-10-10T09:11:12.123Z"
    );
}

#[tokio::test]
async fn legacy_run_accepts_a_202_without_fabricating_completion_fields() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/fleet/scripts/run"))
        .respond_with(
            ResponseTemplate::new(202)
                .set_body_json(json!({"host_id":42,"execution_id":"accepted"})),
        )
        .expect(1)
        .mount(&server)
        .await;
    let receipt = client(&server)
        .scripts()
        .run(RunScriptRequest {
            host_id: 42,
            script_id: 7,
        })
        .await
        .unwrap();
    assert_eq!(receipt.script_id_opt(), Some(7));
    assert_eq!(receipt.created_at_opt(), None);
    assert_eq!(receipt.execution_status(), "");
    assert_eq!(receipt.exit_code(), None);
}

#[tokio::test]
async fn enrollment_reads_nested_and_flat_specs_and_rejects_missing_data() {
    let server = MockServer::start().await;
    let client = client(&server);
    for body in [
        json!({"spec":{"secrets":[{"secret":"fixture"}]}}),
        json!({"secrets":[{"secret":"fixture"}]}),
    ] {
        Mock::given(method("GET"))
            .and(path("/api/v1/fleet/spec/enroll_secret"))
            .respond_with(ResponseTemplate::new(200).set_body_json(body))
            .expect(1)
            .mount(&server)
            .await;
        let response = client.config().get_enroll_secrets().await.unwrap();
        assert_eq!(response.secrets().unwrap()[0].secret(), "fixture");
        server.reset().await;
    }
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"spec":{}})))
        .mount(&server)
        .await;
    assert!(matches!(
        client.config().get_enroll_secrets().await,
        Err(FleetError::Serialization(_))
    ));
}

#[tokio::test]
async fn replacement_and_explicit_clear_use_exact_envelopes() {
    let server = MockServer::start().await;
    let client = client(&server);
    for secrets in [json!([{"name":"new","secret":"fixture"}]), json!([])] {
        Mock::given(method("POST"))
            .and(path("/api/v1/fleet/spec/enroll_secret"))
            .and(body_json(json!({"spec":{"secrets":secrets}})))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({})))
            .expect(1)
            .mount(&server)
            .await;
    }
    let request = ModifyEnrollSecretsRequest {
        secrets: vec![EnrollSecretRequest {
            name: Some("new".into()),
            secret: "fixture".into(),
        }],
    };
    let ack = client
        .config()
        .modify_enroll_secrets(&request)
        .await
        .unwrap();
    assert!(ack.secrets().is_none());
    client.config().clear_enroll_secrets().await.unwrap();
    Mock::given(method("PATCH"))
        .and(path("/api/v1/fleet/fleets/1/secrets"))
        .and(body_json(json!({"secrets":[]})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"secrets":null})))
        .expect(1)
        .mount(&server)
        .await;
    assert!(
        client
            .fleets()
            .update_secrets(1, UpdateFleetSecretsRequest { secrets: vec![] })
            .await
            .unwrap()
            .secrets()
            .is_empty()
    );
}

#[tokio::test]
async fn mdm_enqueue_uses_encoded_bytes_and_uuid_targets() {
    let server = MockServer::start().await;
    let targets = vec!["device-a".to_owned(), "device-b".to_owned()];
    Mock::given(method("POST"))
        .and(path("/api/v1/fleet/commands/run"))
        .and(body_json(json!({"command":"e30=","host_uuids":targets})))
        .respond_with(ResponseTemplate::new(200).set_body_json(
            json!({"command_uuid":"cmd","request_type":"ProfileList","failed_uuids":["device-b"]}),
        ))
        .expect(1)
        .mount(&server)
        .await;
    let receipt = client(&server)
        .commands()
        .enqueue(b"{}", &targets)
        .await
        .unwrap();
    assert_eq!(receipt.command_uuid(), Some("cmd"));
    assert_eq!(receipt.failed_uuids(), ["device-b"]);
    let req = command::RunCommandRequest {
        command: "secret-marker".into(),
        host_ids: vec![1],
    };
    assert!(!format!("{req:?}").contains("secret-marker"));
}

#[tokio::test]
async fn invalid_command_and_translation_inputs_send_nothing() {
    let server = MockServer::start().await;
    let client = client(&server);
    assert!(matches!(
        client.commands().enqueue(b"{}", &[]).await,
        Err(FleetError::Validation(_))
    ));
    assert!(matches!(
        client
            .commands()
            .enqueue(&vec![0; 2 * 1024 * 1024], &["id".into()])
            .await,
        Err(FleetError::Validation(_))
    ));
    assert!(matches!(
        client
            .commands()
            .list()
            .command_status("pending")
            .send_detailed()
            .await,
        Err(FleetError::Validation(_))
    ));
    assert!(matches!(
        client
            .translator()
            .resolve(&[Translation::new(IdentifierKind::Host, " ")])
            .await,
        Err(FleetError::Validation(_))
    ));
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn mdm_lists_and_result_queries_preserve_uuid_and_payload() {
    let server = MockServer::start().await;
    let client = client(&server);
    let records = json!({"results": [{
        "host_uuid": "a", "hostname": "device", "command_uuid": "cmd",
        "request_type": "ProfileList", "status": "Acknowledged",
        "updated_at": "2026-12-01", "result": "e30=", "payload": "YQ=="
    }]});
    Mock::given(method("GET"))
        .and(path("/api/v1/fleet/commands"))
        .and(query_param("host_identifier", "device"))
        .and(query_param("command_status", "ran"))
        .respond_with(ResponseTemplate::new(200).set_body_json(&records))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/v1/fleet/commands/results"))
        .and(query_param("command_uuid", "cmd"))
        .respond_with(ResponseTemplate::new(200).set_body_json(&records))
        .expect(1)
        .mount(&server)
        .await;
    let page = client
        .commands()
        .list()
        .host_identifier("device")
        .command_status("ran")
        .send_detailed()
        .await
        .unwrap();
    assert_eq!(page.results()[0].host_uuid(), "a");
    let response = client.commands().command_results("cmd").await.unwrap();
    assert_eq!(response.results()[0].result(), Some("e30="));
    assert_eq!(response.results()[0].payload(), Some("YQ=="));
    let legacy: command::CommandResultsResponse = serde_json::from_value(records).unwrap();
    assert_eq!(legacy.results()[0].result().unwrap().data, "e30=");
}

#[tokio::test]
async fn translator_preserves_types_and_unresolved_ids() {
    let server = MockServer::start().await;
    Mock::given(method("POST")).and(path("/api/v1/fleet/translate"))
        .and(body_json(json!({"list":[{"type":"host","payload":{"identifier":"mac"}},{"type":"label","payload":{"identifier":"unknown"}}]})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"list":[
            {"type":"host","payload":{"identifier":"mac","id":9}},{"type":"label","payload":{"identifier":"unknown"}}]})))
        .expect(1).mount(&server).await;
    let response = client(&server)
        .translator()
        .resolve(&[
            Translation::new(IdentifierKind::Host, "mac"),
            Translation::new(IdentifierKind::Label, "unknown"),
        ])
        .await
        .unwrap();
    assert_eq!(response.list()[0].id(), Some(9));
    assert_eq!(response.list()[1].id(), None);
    assert_eq!(response.list()[1].kind(), IdentifierKind::Label);
}

#[tokio::test]
async fn carve_data_is_redacted_and_block_id_comes_from_the_url() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/v1/fleet/carves/5/block/8"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data":"private-marker"})))
        .expect(1)
        .mount(&server)
        .await;
    let block = client(&server).carves().get_block(5, 8).await.unwrap();
    assert_eq!(block.block_id(), 8);
    assert_eq!(block.data(), "private-marker");
    assert!(!format!("{block:?}").contains("private-marker"));
}

#[tokio::test]
async fn public_certificate_chain_does_not_require_a_private_key() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/v1/fleet/config/certificate"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"certificate_chain":"public"})),
        )
        .expect(1)
        .mount(&server)
        .await;
    let cert = client(&server)
        .certificates()
        .certificate_chain()
        .await
        .unwrap();
    assert_eq!(cert.certificate_chain(), "public");
    assert_eq!(cert.private_key_opt(), None);
}

#[test]
fn template_ids_support_numeric_and_decimal_forms_only() {
    for value in [json!("2"), json!(2), json!("-2"), json!("not a number")] {
        let template = serde_json::from_value::<CertificateTemplate>(json!({
            "id": 1, "name": "vpn", "certificate_authority_id": value,
            "certificate_authority_name": "ca", "subject_name": "vpn", "created_at": "today"
        }));
        if value == json!("2") || value == json!(2) {
            assert_eq!(template.unwrap().certificate_authority_id(), 2);
        } else {
            assert!(template.is_err());
        }
    }
}

#[test]
fn both_profile_formats_retain_targeting_and_string_paths() {
    let settings = json!({"custom_settings":["a",{"path":"b","labels":["macs"]}]});
    let mac: MacOsSettings = serde_json::from_value(settings.clone()).unwrap();
    let win: WindowsSettings = serde_json::from_value(settings.clone()).unwrap();
    assert_eq!(mac.custom_settings().unwrap(), ["a", "b"]);
    assert_eq!(win.custom_settings().unwrap(), ["a", "b"]);
    assert_eq!(serde_json::to_value(mac).unwrap(), settings);
    assert!(
        matches!(&win.profiles().unwrap()[1],CustomProfile::Profile{labels,..} if labels==&["macs"])
    );
}

#[test]
fn vpp_prefers_fleet_assignments_and_accepts_legacy_teams() {
    let mut body = json!({"id":1,"org_name":"Org","location":"here","renew_date":"later","teams":[{"team_id":3,"name":"legacy"}]});
    let token: VppToken = serde_json::from_value(body.clone()).unwrap();
    assert_eq!(token.teams()[0].id(), 3);
    body["fleets"] = json!([{"fleet_id":4,"team_id":5,"name":"fleet"}]);
    let token: VppToken = serde_json::from_value(body.clone()).unwrap();
    assert_eq!(token.teams()[0].id(), 4);
    body["fleets"] = json!([]);
    assert!(
        serde_json::from_value::<VppToken>(body)
            .unwrap()
            .teams()
            .is_empty()
    );
}

#[test]
fn maintained_app_version_can_be_absent() {
    let app: FleetMaintainedApp =
        serde_json::from_value(json!({"id":1,"name":"App","slug":"app","platform":"darwin"}))
            .unwrap();
    assert_eq!(app.version_opt(), None);
}

#[test]
fn install_results_accept_nullable_title_and_current_and_legacy_envelopes() {
    let result = json!({
        "install_uuid": "x", "software_title": "App", "software_title_id": null,
        "software_package": "a.pkg", "host_id": 1, "status": "pending"
    });
    for body in [result.clone(), json!({"results":result})] {
        let install: SoftwareInstallResult = serde_json::from_value(body).unwrap();
        assert_eq!(install.install_uuid(), "x");
        assert_eq!(install.software_title_id_opt(), None);
        assert_eq!(install.status(), "pending");
    }
}

#[test]
fn prefer_report_if_both_names_are_returned() {
    let mut body = json!({"query":{"id":1,"name":"old"}});
    assert_eq!(
        serde_json::from_value::<GetReportResponse>(body.clone())
            .unwrap()
            .report()
            .id(),
        1
    );
    body["report"] = json!({"id":2,"name":"current"});
    assert_eq!(
        serde_json::from_value::<GetReportResponse>(body)
            .unwrap()
            .report()
            .id(),
        2
    );
    assert!(serde_json::from_value::<GetReportResponse>(json!({})).is_err());
}

#[test]
fn user_flags_distinguish_absence_and_false_with_compact_fleet_roles() {
    let mut body = json!({
        "id": 1, "email": "a@example.test", "name": "A", "sso_enabled": true,
        "force_password_reset": false, "gravatar_url": "",
        "created_at": "2025-01-01T00:00:00Z", "updated_at": "2025-01-01T00:00:00Z",
        "fleets": [{"id": 2, "role": "observer"}]
    });
    let user: User = serde_json::from_value(body.clone()).unwrap();
    assert_eq!(user.enabled_flag(), None);
    assert!(user.enabled());
    assert!(user.fleets().unwrap()[0].fleet_name().is_none());
    body["enabled"] = json!(false);
    assert!(!serde_json::from_value::<User>(body).unwrap().enabled());
}

const SPEC: &str = include_str!("../docs/fleet-rest-api-main.md");

fn configuration_examples(spec: &str) -> (&str, &str) {
    let (_, section) = spec.split_once("### Get configuration").unwrap();
    let (section, _) = section.split_once("### Update configuration").unwrap();
    let mut examples = section
        .split("```json")
        .skip(1)
        .map(|block| block.split_once("```").unwrap().0.trim());
    (examples.next().unwrap(), examples.next().unwrap())
}

#[test]
fn configuration_examples_support_both_checkout_line_endings() {
    for ending in ["\n", "\r\n"] {
        let source = [
            "### Get configuration",
            "```json",
            "{}",
            "```",
            "```json",
            r#"{"logging":{}}"#,
            "```",
            "### Update configuration",
        ]
        .join(ending);
        assert_eq!(configuration_examples(&source), ("{}", r#"{"logging":{}}"#));
    }
}

#[test]
fn documented_logging_destinations_decode_in_the_full_configuration() {
    let (example, alternative) = configuration_examples(SPEC);
    // Parse the original bytes first. A Value would silently collapse duplicate keys.
    let response: GetConfigResponse = serde_json::from_str(example).unwrap();
    let log = response.logging().unwrap();
    assert_eq!(log.result().plugin(), "firehose");
    assert_eq!(log.result().config()["region"], "us-east-1");
    assert_eq!(log.status().plugin(), "filesystem");

    let mut body: serde_json::Value = serde_json::from_str(example).unwrap();
    let mut replacement: serde_json::Value = serde_json::from_str(alternative).unwrap();
    body["logging"] = replacement["logging"].take();
    let response: GetConfigResponse = serde_json::from_value(body).unwrap();
    let log = response.logging().unwrap();
    assert_eq!(log.result().plugin(), "filesystem");
    assert_eq!(log.result().config()["enable_log_rotation"], false);
}

#[test]
fn conflicting_logging_settings_are_rejected() {
    let (example, alternative) = configuration_examples(SPEC);
    let conflict = format!(
        "{},{}",
        example.trim_end_matches('}'),
        alternative.trim_start_matches('{')
    );
    let Err(error) = serde_json::from_str::<GetConfigResponse>(&conflict) else {
        panic!("accepted conflicting logging settings");
    };
    assert!(error.to_string().contains("duplicate field `logging`"));
}

#[test]
fn logging_destination_accepts_a_null_config() {
    let destination: LoggingDestination =
        serde_json::from_value(json!({"plugin":"filesystem","config":null})).unwrap();
    assert!(destination.config().is_empty());
}

#[test]
fn current_config_fields_work_alone_or_alongside_legacy_keys() {
    let mut settings = json!({
        "server_url":"https://fleet.example.test",
        "live_reporting_disabled":true, "discard_reports_data":false
    });
    let mut org = json!({"org_name":"Test", "org_logo_url_dark_mode":"dark", "org_logo_url_light_mode":"light"});
    for legacy in [false, true] {
        if legacy {
            settings["live_query_disabled"] = json!(false);
            settings["query_reports_disabled"] = json!(true);
            org["org_logo_url"] = json!("old-dark");
            org["org_logo_url_light_background"] = json!("old-light");
        }
        let server: ServerSettings = serde_json::from_value(settings.clone()).unwrap();
        assert!(server.live_query_disabled());
        assert_eq!(server.query_reports_disabled(), Some(false));
        let info: OrgInfo = serde_json::from_value(org.clone()).unwrap();
        assert_eq!(info.org_logo_url(), "dark");
        assert_eq!(info.org_logo_url_light_background(), Some("light"));
    }
    assert!(serde_json::from_value::<ServerSettings>(json!({"server_url":""})).is_err());
}

#[test]
fn apple_business_tokens_preserve_fleet_assignments_without_double_counting() {
    let mut token = json!({
        "id":1, "apple_id":"user@example.test","org_name":"Example",
        "mdm_server_url":"https://fleet.example.test","renew_date":"", "terms_expired":false,
        "macos_fleet":{"fleet_id":42,"name":"Devices"}
    });
    let mut body = json!({"ab_tokens":[token]});
    token["macos_team"] = json!({"id":42,"name":"Devices"});
    body["abm_tokens"] = json!([token]);
    let response: AbmTokenListResponse = serde_json::from_value(body).unwrap();
    assert_eq!(response.abm_tokens().len(), 1);
    assert_eq!(response.abm_tokens()[0].macos_team().unwrap().id(), 42);
    assert!(serde_json::from_value::<AbmTokenListResponse>(json!({})).is_err());
}

#[test]
fn os_versions_accept_both_detailed_and_id_only_vulnerabilities() {
    let os: OperatingSystemVersion = serde_json::from_value(json!({
        "os_version_id":42,"os_name":"Test OS","os_version":"1","hosts_count":2,
        "platform":"linux","vulnerabilities":["CVE-2026-1000", {"cve":"CVE-2026-1001","details_link":"detail"}]
    })).unwrap();
    assert_eq!(
        (os.name(), os.name_only(), os.version()),
        ("Test OS", "Test OS", "1")
    );
    assert_eq!(os.vulnerabilities()[0].cve(), "CVE-2026-1000");
    assert_eq!(os.vulnerabilities()[0].details_link(), None);
    assert_eq!(os.vulnerabilities()[1].details_link(), Some("detail"));
}

#[test]
fn host_summary_uses_the_thirty_day_count_if_mia_is_absent() {
    let mut body = json!({
        "totals_hosts_count":12, "online_count":5, "offline_count":7, "new_count":0,
        "missing_30_days_count":4
    });
    let current: HostSummaryResponse = serde_json::from_value(body.clone()).unwrap();
    assert_eq!(current.mia_count(), 4);
    body["mia_count"] = json!(0);
    let legacy: HostSummaryResponse = serde_json::from_value(body).unwrap();
    assert_eq!(legacy.mia_count(), 0);
}
