use fleetdm_api_client::{
    Timestamp,
    models::{Activity, ScriptExecutionResult, Software},
};
use serde_json::json;

#[test]
fn timestamps_preserve_nanoseconds_and_normalize_offsets_to_utc() {
    let activity: Activity = serde_json::from_value(json!({
        "id":1, "type":"user_logged_in", "details":{},
        "created_at":"2026-01-01T01:00:00.123456789+01:00"
    }))
    .unwrap();
    let time: jiff::Timestamp = activity.created_at();
    assert_eq!(time.as_second(), 1_767_225_600);
    let wire = serde_json::to_value(activity).unwrap();
    assert_eq!(wire["created_at"], "2026-01-01T00:00:00.123456789Z");
    let roundtrip: Activity = serde_json::from_value(wire).unwrap();
    assert_eq!(roundtrip.created_at(), time);
}

#[test]
fn software_treats_only_missing_null_and_empty_open_times_as_absent() {
    let mut value = json!({"id":1,"name":"app","version":"1","source":"apps","generated_cpe":""});
    let decode = |v| serde_json::from_value::<Software>(v);
    assert_eq!(decode(value.clone()).unwrap().last_opened_at(), None);
    for absent in [json!(null), json!("")] {
        value["last_opened_at"] = absent;
        assert_eq!(decode(value.clone()).unwrap().last_opened_at(), None);
    }
    value["last_opened_at"] = json!("1970-01-01T00:00:00Z");
    assert_eq!(
        decode(value.clone()).unwrap().last_opened_at(),
        Some(Timestamp::UNIX_EPOCH)
    );
    for invalid in ["bad", "2026-01-01T00:00:00", "2026-02-30T00:00:00Z"] {
        value["last_opened_at"] = json!(invalid);
        assert!(decode(value.clone()).is_err());
    }
}

#[test]
fn missing_script_receipt_time_keeps_the_legacy_epoch_projection() {
    let receipt: ScriptExecutionResult = serde_json::from_value(json!({
        "execution_id":"fixture", "host_id":1, "executed_at":null
    }))
    .unwrap();
    assert_eq!(receipt.created_at(), Timestamp::UNIX_EPOCH);
    assert_eq!(receipt.created_at_opt(), None);
    assert_eq!(receipt.executed_at(), None);
}
