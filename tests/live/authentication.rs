//! Authentication endpoint tests

use crate::live::common::credentials;
use crate::live_client;
use crate::support::fixture_password;
use fleetdm_api_client::models::ApiRequestBody;
use fleetdm_api_client::models::user::CreateUserRequest;
use fleetdm_api_client::{FleetClient, FleetError, Result, RetryPolicy};

/// Test login with email/password via FleetClient::builder().login()
#[tokio::test]
async fn login_with_credentials() -> Result<()> {
    // This test uses the raw login method instead of the cached client
    let (url, email, password) = credentials()?;

    // Test login
    let client = FleetClient::builder(&url)?
        .with_retry_policy(RetryPolicy::aggressive())
        .login(email, password)
        .await?
        .build();

    // Verify we can make authenticated requests
    let me = client.auth().me().await?;
    assert!(me.user().id() > 0, "authenticated user should have an id");
    assert!(
        !me.user().email().is_empty(),
        "authenticated user should have an email"
    );

    Ok(())
}

/// Test login with invalid credentials should fail
#[tokio::test]
async fn login_with_invalid_credentials() -> Result<()> {
    let (url, _, _) = credentials()?;

    // Test login with invalid credentials
    let result = FleetClient::builder(&url)?
        .with_retry_policy(RetryPolicy::aggressive())
        .login("invalid@example.test", fixture_password()?)
        .await;

    assert!(
        result.is_err(),
        "login with invalid credentials should fail"
    );

    match result {
        Err(FleetError::Authentication(message)) => {
            assert!(
                !message.trim().is_empty(),
                "authentication error should retain Fleet's response context"
            );
        }
        Err(error) => panic!("expected authentication error, got {error:?}"),
        Ok(_) => panic!("invalid credentials unexpectedly authenticated"),
    }

    Ok(())
}

/// Test GET /api/v1/fleet/me - Get current user info
#[tokio::test]
async fn get_me() -> Result<()> {
    let client: FleetClient = live_client!();

    let me = client.auth().me().await?;

    // Validate response structure
    assert!(me.user().id() > 0, "user should have a valid id");
    assert!(!me.user().email().is_empty(), "user should have an email");
    assert!(!me.user().name().is_empty(), "user should have a name");
    assert!(
        me.user().global_role().is_some() || !me.user().teams().is_empty(),
        "user should have either global_role or team memberships"
    );

    // Validate available_teams (may be empty)
    let _available_teams = me.available_teams();

    Ok(())
}

/// Test POST /api/v1/fleet/logout - Logout current user
#[tokio::test]
async fn logout() -> Result<()> {
    // Create a fresh client for this test since logout invalidates the token
    let (url, email, password) = credentials()?;

    let client = FleetClient::builder(&url)?
        .with_retry_policy(RetryPolicy::aggressive())
        .login(email, password)
        .await?
        .build();

    // Verify we're authenticated
    let me_before = client.auth().me().await?;
    assert!(me_before.user().id() > 0);

    client.auth().logout().await?;
    assert!(matches!(
        client.auth().me().await,
        Err(FleetError::Authentication(_))
    ));
    Ok(())
}

#[derive(PartialEq)]
enum PasswordCase {
    Change,
    RejectWrongPassword,
    RequiredReset,
}

// Only exercise password changes on accounts created by this test. Capture errors
// before cleanup so an API failure does not strand the account.
async fn exercise_password(client: &FleetClient, case: PasswordCase) -> Result<()> {
    let url = credentials()?.0;
    let email = format!(
        "password-{}@example.test",
        crate::live::common::fixture_suffix()
    );
    let initial = fixture_password()?;
    let replacement = fixture_password()?;
    let created = client
        .users()
        .create(CreateUserRequest {
            name: "Password fixture".into(),
            email: email.clone(),
            password: Some(initial.clone()),
            global_role: Some("observer".into()),
            sso_enabled: Some(false),
            api_only: Some(false),
            teams: None,
        })
        .await?;
    let user_id = created.user().id();
    let result = async {
        let required = case == PasswordCase::RequiredReset;
        if created.user().force_password_reset() != required {
            let body = ApiRequestBody::json(serde_json::json!({"require": required}));
            client
                .raw_api()
                .ep_post_api_v1_fleet_users_by_id_require_password_reset(
                    user_id.to_string(),
                    None,
                    Some(&body),
                )
                .await?;
        }
        let user = FleetClient::builder(&url)?
            .with_retry_policy(RetryPolicy::aggressive())
            .login(&email, initial.clone())
            .await?
            .build();
        match case {
            PasswordCase::Change => {
                user.auth().change_password(initial, &replacement).await?;
            }
            PasswordCase::RequiredReset => {
                user.auth()
                    .perform_required_password_reset(&replacement)
                    .await?;
            }
            PasswordCase::RejectWrongPassword => {
                return match user
                    .auth()
                    .change_password(fixture_password()?, replacement)
                    .await
                {
                    Err(FleetError::Validation(message))
                        if message.contains("old_password") || message.contains("old password") =>
                    {
                        Ok(())
                    }
                    Err(error) => Err(error),
                    Ok(_) => Err(FleetError::Config("wrong password was accepted".into())),
                };
            }
        }
        let authenticated = FleetClient::builder(&url)?
            .with_retry_policy(RetryPolicy::aggressive())
            .login(email, replacement)
            .await?
            .build();
        let me = authenticated.auth().me().await?;
        if me.user().id() != user_id || me.user().force_password_reset() {
            return Err(FleetError::Config(
                "password change was not confirmed".into(),
            ));
        }
        Ok(())
    }
    .await;
    client.users().delete(user_id).await?;
    result
}

#[tokio::test]
async fn change_password() -> Result<()> {
    exercise_password(&live_client!(), PasswordCase::Change).await
}

#[tokio::test]
async fn change_password_wrong_old_password() -> Result<()> {
    exercise_password(&live_client!(), PasswordCase::RejectWrongPassword).await
}

#[tokio::test]
async fn perform_required_password_reset() -> Result<()> {
    exercise_password(&live_client!(), PasswordCase::RequiredReset).await
}

/// Test POST /api/v1/fleet/forgot_password - Send password reset email
#[tokio::test]
async fn forgot_password() -> Result<()> {
    let client: FleetClient = live_client!();

    // Create a test user
    let timestamp = crate::live::common::fixture_suffix();
    let test_email = format!("forgot-{}@example.test", timestamp);

    let create_req = CreateUserRequest {
        name: "Forgot Password Test".to_string(),
        email: test_email.clone(),
        password: Some(fixture_password()?),
        global_role: Some("observer".to_string()),
        sso_enabled: Some(false),
        api_only: Some(false),
        teams: None,
    };

    let created = client.users().create(create_req).await?;

    // Request password reset
    // This may fail if email is not configured on the server
    let public_builder = FleetClient::builder(credentials()?.0)?;
    let result = public_builder.auth().forgot_password(&test_email).await;

    // Clean up
    client.users().delete(created.user().id()).await?;

    match result {
        Ok(_) => Ok(()),
        Err(FleetError::Api {
            status: 500,
            message,
            response,
            ..
        }) if message
            == "Cannot send password reset. Requires that SMTP or SES (email) is configured."
            || response
                .errors
                .iter()
                .any(|e| e.reason.contains("email not configured")) =>
        {
            Ok(())
        }
        Err(error) => Err(error),
    }
}

/// Test POST /api/v1/fleet/reset_password
/// Note: This test cannot be fully executed without a real password reset token from email
#[tokio::test]
async fn reset_password_invalid_token() -> Result<()> {
    // Test with invalid token - should fail
    let public_builder = FleetClient::builder(credentials()?.0)?;
    let new_password = fixture_password()?;
    let result = public_builder
        .auth()
        .reset_password(&new_password, &new_password, fixture_password()?)
        .await;
    assert!(matches!(
        result,
        Err(FleetError::Validation(_) | FleetError::BadRequest(_) | FleetError::Authentication(_))
    ));
    Ok(())
}

/// Test GET /api/v1/fleet/sso - Get SSO configuration
#[tokio::test]
async fn get_sso_config() -> Result<()> {
    let public_builder = FleetClient::builder(credentials()?.0)?;
    let sso_config = public_builder.auth().sso_config().await?;

    // SSO may or may not be configured
    if let Some(settings) = sso_config.settings {
        // idp_name can be empty if SSO is not configured
        // sso_enabled may be true or false
        let _sso_enabled = settings.sso_enabled;
        let _idp_name = settings.idp_name;
    }

    Ok(())
}

/// Test POST /api/v1/fleet/sso - Initiate SSO
#[tokio::test]
async fn initiate_sso() -> Result<()> {
    // Try to initiate SSO
    let public_builder = FleetClient::builder(credentials()?.0)?;
    let result = public_builder.auth().initiate_sso("/hosts/manage").await;

    match result {
        Ok(response) => {
            // SSO is configured
            assert!(!response.url.is_empty(), "SSO URL should not be empty");
        }
        Err(FleetError::Api { ref message, .. })
            if message.contains("SSO")
                || message.contains("sso")
                || message.contains("not configured") => {}
        Err(FleetError::BadRequest(_)) => {
            // SSO not configured - this is acceptable
            return Ok(());
        }
        Err(error) => return Err(error),
    }

    Ok(())
}

/// Test POST /api/v1/fleet/sso/callback
/// Note: This requires a valid SAML response which we cannot generate in tests
#[tokio::test]
async fn sso_callback_invalid() -> Result<()> {
    // Test with invalid SAML response - should fail
    let public_builder = FleetClient::builder(credentials()?.0)?;
    let result = public_builder
        .auth()
        .sso_callback("InvalidSAMLResponse", None)
        .await;

    assert!(
        result.is_err(),
        "SSO callback with invalid SAML response should fail"
    );

    Ok(())
}

/// Test full authentication flow: login, me, logout
#[tokio::test]
async fn full_auth_flow() -> Result<()> {
    let (url, email, password) = credentials()?;

    // 1. Login
    let client = FleetClient::builder(&url)?
        .with_retry_policy(RetryPolicy::aggressive())
        .login(email, password)
        .await?
        .build();

    // 2. Get current user info
    let me = client.auth().me().await?;
    assert!(me.user().id() > 0);
    let user_email = me.user().email();
    assert!(!user_email.is_empty());

    // 3. Verify token is working
    let token = client.token();
    assert!(!token.is_empty());

    // 4. Logout
    client.auth().logout().await?;

    Ok(())
}

/// Test that authenticated requests work
#[tokio::test]
async fn authenticated_requests() -> Result<()> {
    let client: FleetClient = live_client!();

    // Test multiple authenticated endpoints
    let me = client.auth().me().await?;
    assert!(me.user().id() > 0);

    client.version().get().await?;

    // Test other endpoints to verify token works across the board
    let hosts = client.hosts().list().per_page(1).send().await?;
    let _host_list = hosts.hosts();

    Ok(())
}

/// Verify model field accessors
#[tokio::test]
async fn test_user_model_accessors() -> Result<()> {
    let client: FleetClient = live_client!();

    let me = client.auth().me().await?;
    let user = me.user();

    // Test all accessor methods
    let _id = user.id();
    let _email = user.email();
    let _name = user.name();
    let _enabled = user.enabled();
    let _force_password_reset = user.force_password_reset();
    let _gravatar_url = user.gravatar_url();
    let _gravatar_url_dark = user.gravatar_url_dark();
    let _sso_enabled = user.sso_enabled();
    let _global_role = user.global_role();
    let _teams = user.teams();
    let _api_only = user.api_only();

    // Test MeResponse accessors
    let _available_teams = me.available_teams();

    assert!(user.id() > 0);
    assert!(!user.email().is_empty());

    Ok(())
}

/// Test creating and deleting an SSO user
#[tokio::test]
async fn create_and_delete_sso_user() -> Result<()> {
    let client: FleetClient = live_client!();

    let timestamp = crate::live::common::fixture_suffix();
    let test_email = format!("sso-user-{}@example.com", timestamp);

    // Create an SSO user (no password required when SSO is enabled)
    let create_req = CreateUserRequest {
        name: "SSO Test User".to_string(),
        email: test_email.clone(),
        password: None, // SSO users don't have passwords
        global_role: Some("observer".to_string()),
        sso_enabled: Some(true), // Enable SSO for this user
        api_only: Some(false),
        teams: None,
    };

    let created = client.users().create(create_req).await?;
    assert!(
        created.user().id() > 0,
        "created SSO user should have a valid id"
    );
    assert_eq!(
        created.user().email(),
        test_email,
        "created SSO user email should match"
    );
    assert!(
        created.user().sso_enabled(),
        "created user should have SSO enabled"
    );

    // Verify we can read the SSO user
    let fetched = client.users().get(created.user().id()).await?;
    assert_eq!(
        fetched.user().id(),
        created.user().id(),
        "fetched SSO user id should match"
    );
    assert!(
        fetched.user().sso_enabled(),
        "fetched user should have SSO enabled"
    );

    // Delete the SSO user
    client.users().delete(created.user().id()).await?;

    // Verify the user is deleted
    let get_result = client.users().get(created.user().id()).await;
    assert!(matches!(
        get_result,
        Err(fleetdm_api_client::FleetError::NotFound(_))
    ));

    Ok(())
}
