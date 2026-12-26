//! Shared by the fixture manager and tests that need a disposable password.
use fleetdm_api_client::{FleetError, Result};

pub fn fixture_password() -> Result<String> {
    let mut random = [0; 16];
    getrandom::fill(&mut random)
        .map_err(|_| FleetError::Config("cannot generate a fixture password".into()))?;
    Ok(format!("Fixture-{:032x}-Aa1!", u128::from_ne_bytes(random)))
}
