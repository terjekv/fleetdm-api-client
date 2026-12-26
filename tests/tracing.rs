#![cfg(feature = "tracing")]

use fleetdm_api_client::{FleetClient, FleetError};
use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};

#[tokio::test]
async fn tracing_keeps_server_content_and_query_values_private() {
    use std::sync::{Arc, Mutex};
    #[derive(Clone, Default)]
    struct Capture(Arc<Mutex<Vec<u8>>>);
    impl std::io::Write for Capture {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let server = MockServer::start().await;
    let client = FleetClient::builder(server.uri())
        .unwrap()
        .with_token("token-marker")
        .unwrap()
        .build();
    let output = Capture::default();
    let writer = output.clone();
    let subscriber = tracing_subscriber::fmt()
        .without_time()
        .with_max_level(tracing::Level::TRACE)
        .with_writer(move || writer.clone())
        .finish();
    // This test has its own process so parallel requests cannot race the callsite cache.
    tracing::subscriber::set_global_default(subscriber).unwrap();
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(500).set_body_string("body-marker"))
        .mount(&server)
        .await;
    let Err(FleetError::Api { message, .. }) = client
        .raw_api()
        .ep_get_api_v1_fleet_version(Some(&[("q", "query-marker")]))
        .await
    else {
        panic!("expected API error");
    };
    assert_eq!(message, "body-marker");
    let events = String::from_utf8(output.0.lock().unwrap().clone()).unwrap();
    let library_events = events
        .lines()
        .filter(|line| line.contains("fleetdm_api_client"))
        .collect::<String>();
    assert!(library_events.contains("Fleet request failed"));
    assert!(!library_events.contains("marker"));
}
