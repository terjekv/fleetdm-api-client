//! Resolve a known account without making changes.
use crate::live_client;
use fleetdm_api_client::{
    Result,
    models::{IdentifierKind, Translation},
};

#[tokio::test]
async fn translate_user() -> Result<()> {
    let client = live_client!();
    let me = client.auth().me().await?;
    let lookup = Translation::new(IdentifierKind::User, me.user().email());
    let response = client.translator().resolve(&[lookup]).await?;
    assert_eq!(response.list().len(), 1);
    assert_eq!(response.list()[0].id(), Some(me.user().id()));
    Ok(())
}
