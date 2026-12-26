use fleetdm_api_client::{
    FleetClient,
    models::user::{CreateUserRequest, UpdateUserRequest, User},
};
use ldap3::{LdapConnAsync, LdapConnSettings, Scope, SearchEntry};
use std::collections::HashMap;
use std::env;
use std::error::Error;
use std::io::{Error as IoError, ErrorKind};
use std::time::Duration;

#[derive(Debug, Clone)]
struct GroupRoleMapping {
    group_dn: String,
    role: String,
}

struct LdapConfig {
    settings: LdapConnSettings,
    url: String,
    bind_dn: String,
    bind_password: String,
    group_member_attribute: String,
    group_role_mappings: Vec<GroupRoleMapping>,
    user_dn_template: Option<String>,
    user_search_base_dn: Option<String>,
    user_lookup_filter_template: Option<String>,
    user_email_attribute: String,
}

struct SyncConfig {
    fleet_url: String,
    fleet_token: String,
    cleanup_unmapped_sso: bool,
    fleet_users_per_page: u32,
    sync_interval_seconds: Option<u64>,
}

fn invalid_input(message: impl Into<String>) -> Box<dyn Error> {
    Box::new(IoError::new(ErrorKind::InvalidInput, message.into()))
}

fn normalize_email(email: &str) -> String {
    email.trim().to_ascii_lowercase()
}

fn role_rank(role: &str) -> u8 {
    match role {
        "admin" => 3,
        "maintainer" => 2,
        "observer" => 1,
        _ => 0,
    }
}

fn display_name_from_email(email: &str) -> String {
    let local_part = email.split('@').next().unwrap_or("LDAP User");
    let mut words = Vec::new();

    for part in local_part.split(['.', '_', '-']) {
        if part.is_empty() {
            continue;
        }

        let mut chars = part.chars();
        let Some(first) = chars.next() else {
            continue;
        };
        let mut word = first.to_uppercase().collect::<String>();
        word.push_str(chars.as_str());
        words.push(word);
    }

    if words.is_empty() {
        "LDAP User".to_string()
    } else {
        words.join(" ")
    }
}

fn env_flag(name: &str) -> bool {
    env::var(name)
        .map(|value| {
            let normalized = value.trim().to_ascii_lowercase();
            matches!(normalized.as_str(), "1" | "true" | "yes" | "y" | "on")
        })
        .unwrap_or(false)
}

fn required_env(name: &str) -> Result<String, Box<dyn Error>> {
    env::var(name)
        .ok()
        .filter(|v| !v.trim().is_empty())
        .ok_or_else(|| invalid_input(format!("{name} must be set and nonempty")))
}

fn parse_optional_u64_env(name: &str) -> Result<Option<u64>, Box<dyn Error>> {
    match env::var(name) {
        Ok(value) => {
            let parsed = value.trim().parse::<u64>().map_err(|error| {
                invalid_input(format!("{name} must be a positive integer: {error}"))
            })?;
            if parsed == 0 {
                return Err(invalid_input(format!("{name} must be greater than 0")));
            }
            Ok(Some(parsed))
        }
        Err(_) => Ok(None),
    }
}

fn parse_u32_env_with_default(name: &str, default: u32) -> Result<u32, Box<dyn Error>> {
    match env::var(name) {
        Ok(value) => {
            let parsed = value.trim().parse::<u32>().map_err(|error| {
                invalid_input(format!("{name} must be a positive integer: {error}"))
            })?;
            if parsed == 0 {
                return Err(invalid_input(format!("{name} must be greater than 0")));
            }
            Ok(parsed)
        }
        Err(_) => Ok(default),
    }
}

fn template_username(template: &str, username: &str) -> String {
    template.replace("{username}", username)
}

fn escape_ldap_filter_value(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for character in value.chars() {
        match character {
            '\0' => escaped.push_str("\\00"),
            '(' => escaped.push_str("\\28"),
            ')' => escaped.push_str("\\29"),
            '*' => escaped.push_str("\\2a"),
            '\\' => escaped.push_str("\\5c"),
            _ => escaped.push(character),
        }
    }
    escaped
}

fn escape_ldap_dn_value(value: &str) -> String {
    let characters: Vec<char> = value.chars().collect();
    let mut escaped = String::with_capacity(value.len());
    for (index, character) in characters.iter().copied().enumerate() {
        if character == '\0' {
            escaped.push_str("\\00");
            continue;
        }

        let at_start = index == 0;
        let at_end = index + 1 == characters.len();
        let requires_escape = matches!(character, ',' | '+' | '"' | '\\' | '<' | '>' | ';' | '=')
            || (at_start && matches!(character, ' ' | '#'))
            || (at_end && character == ' ');
        if requires_escape {
            escaped.push('\\');
        }
        escaped.push(character);
    }
    escaped
}

fn parse_group_dns_env(name: &str) -> Result<Vec<String>, Box<dyn Error>> {
    match env::var(name) {
        Ok(value) => {
            let trimmed = value.trim();
            if trimmed.starts_with('[') {
                let parsed: Vec<String> = serde_json::from_str(trimmed).map_err(|error| {
                    invalid_input(format!(
                        "{name} must be a valid JSON array of strings: {error}"
                    ))
                })?;
                return Ok(parsed
                    .into_iter()
                    .map(|group_dn| group_dn.trim().to_string())
                    .filter(|group_dn| !group_dn.is_empty())
                    .collect());
            }

            Ok(trimmed
                .split(',')
                .map(|raw| raw.trim().to_string())
                .filter(|group_dn| !group_dn.is_empty())
                .collect())
        }
        Err(env::VarError::NotPresent) => Ok(Vec::new()),
        Err(error) => Err(invalid_input(format!("failed reading {name}: {error}"))),
    }
}

fn load_group_role_mappings() -> Result<Vec<GroupRoleMapping>, Box<dyn Error>> {
    let mut group_role_mappings = Vec::new();
    for (role, env_key) in [
        ("admin", "LDAP_GROUPS_FOR_ADMIN"),
        ("maintainer", "LDAP_GROUPS_FOR_MAINTAINER"),
        ("observer", "LDAP_GROUPS_FOR_OBSERVER"),
    ] {
        let group_dns = parse_group_dns_env(env_key)?;
        for group_dn in group_dns {
            group_role_mappings.push(GroupRoleMapping {
                group_dn,
                role: role.to_string(),
            });
        }
    }

    if group_role_mappings.is_empty() {
        return Err(invalid_input(
            "set one or more of LDAP_GROUPS_FOR_ADMIN, LDAP_GROUPS_FOR_MAINTAINER, LDAP_GROUPS_FOR_OBSERVER",
        ));
    }

    Ok(group_role_mappings)
}

fn load_sync_config() -> Result<SyncConfig, Box<dyn Error>> {
    Ok(SyncConfig {
        fleet_url: required_env("FLEET_URL")?,
        fleet_token: required_env("FLEET_TOKEN")?,
        cleanup_unmapped_sso: env_flag("LDAP_SYNC_CLEANUP_SSO"),
        fleet_users_per_page: parse_u32_env_with_default("FLEET_USERS_PER_PAGE", 500)?,
        sync_interval_seconds: parse_optional_u64_env("SYNC_INTERVAL_SECONDS")?,
    })
}

fn load_ldap_config() -> Result<LdapConfig, Box<dyn Error>> {
    let group_role_mappings = load_group_role_mappings()?;

    let user_dn_template = env::var("LDAP_USER_DN_TEMPLATE").ok();
    let user_search_base_dn = env::var("LDAP_USER_SEARCH_BASE_DN").ok();
    let user_lookup_filter_template = env::var("LDAP_USER_LOOKUP_FILTER_TEMPLATE").ok();

    if user_dn_template.is_none() && user_search_base_dn.is_none() {
        return Err(invalid_input(
            "set LDAP_USER_DN_TEMPLATE or LDAP_USER_SEARCH_BASE_DN for user lookup",
        ));
    }
    if user_dn_template.is_none() && user_lookup_filter_template.is_none() {
        return Err(invalid_input(
            "LDAP_USER_LOOKUP_FILTER_TEMPLATE must be set when LDAP_USER_DN_TEMPLATE is not set",
        ));
    }

    let url = required_env("LDAP_URL")?;
    let parsed = url::Url::parse(&url)?;
    if parsed.scheme() != "ldaps"
        || parsed.host_str().is_none()
        || !parsed.username().is_empty()
        || parsed.password().is_some()
    {
        return Err(invalid_input(
            "LDAP_URL must use ldaps:// without embedded credentials",
        ));
    }
    if user_dn_template
        .as_ref()
        .or(user_lookup_filter_template.as_ref())
        .is_none_or(|t| !t.contains("{username}"))
    {
        return Err(invalid_input("LDAP user lookup must contain {username}"));
    }
    Ok(LdapConfig {
        settings: LdapConnSettings::new(),
        url,
        bind_dn: required_env("LDAP_BIND_DN")?,
        bind_password: required_env("LDAP_BIND_PASSWORD")?,
        group_member_attribute: required_env("LDAP_GROUP_MEMBER_ATTRIBUTE")?,
        group_role_mappings,
        user_dn_template,
        user_search_base_dn,
        user_lookup_filter_template,
        user_email_attribute: required_env("LDAP_USER_EMAIL_ATTRIBUTE")?,
    })
}

fn attribute_values(
    entries: impl IntoIterator<Item = SearchEntry>,
    attribute: &str,
) -> Result<Vec<String>, Box<dyn Error>> {
    let mut entries = entries.into_iter();
    let Some(mut entry) = entries.next() else {
        return Err(invalid_input("LDAP lookup returned no entry"));
    };
    if entries.next().is_some() {
        return Err(invalid_input("LDAP lookup returned multiple entries"));
    }
    entry
        .attrs
        .remove(attribute)
        .filter(|values| !values.is_empty() && values.iter().all(|v| !v.trim().is_empty()))
        .ok_or_else(|| invalid_input(format!("missing or incomplete LDAP {attribute} attribute")))
}

async fn fetch_group_usernames(
    ldap: &mut ldap3::Ldap,
    group_dn: &str,
    member_attribute: &str,
) -> Result<Vec<String>, Box<dyn Error>> {
    let (entries, _result) = ldap
        .search(
            group_dn,
            Scope::Base,
            "(objectClass=*)",
            vec![member_attribute],
        )
        .await?
        .success()?;

    attribute_values(
        entries.into_iter().map(SearchEntry::construct),
        member_attribute,
    )
}

async fn lookup_email_for_username(
    ldap: &mut ldap3::Ldap,
    ldap_config: &LdapConfig,
    username: &str,
) -> Result<String, Box<dyn Error>> {
    let (entries, _result) = if let Some(dn_template) = &ldap_config.user_dn_template {
        let user_dn = template_username(dn_template, &escape_ldap_dn_value(username));
        ldap.search(
            &user_dn,
            Scope::Base,
            "(objectClass=*)",
            vec![ldap_config.user_email_attribute.as_str()],
        )
        .await?
        .success()?
    } else {
        let search_base = ldap_config.user_search_base_dn.as_deref().ok_or_else(|| {
            invalid_input(
                "LDAP_USER_SEARCH_BASE_DN must be set when LDAP_USER_DN_TEMPLATE is not set",
            )
        })?;
        let filter_template = ldap_config
            .user_lookup_filter_template
            .as_deref()
            .ok_or_else(|| {
                invalid_input(
                    "LDAP_USER_LOOKUP_FILTER_TEMPLATE must be set when LDAP_USER_DN_TEMPLATE is not set",
                )
            })?;
        let filter = template_username(filter_template, &escape_ldap_filter_value(username));
        ldap.search(
            search_base,
            Scope::Subtree,
            &filter,
            vec![ldap_config.user_email_attribute.as_str()],
        )
        .await?
        .success()?
    };

    let values = attribute_values(
        entries.into_iter().map(SearchEntry::construct),
        &ldap_config.user_email_attribute,
    )?;
    let [email] = values.as_slice() else {
        return Err(invalid_input("ambiguous LDAP email address"));
    };
    let email = normalize_email(email);
    if !email.split_once('@').is_some_and(|(local, domain)| {
        !local.is_empty() && !domain.is_empty() && !domain.contains('@')
    }) || email.contains(char::is_whitespace)
    {
        return Err(invalid_input("invalid LDAP email address"));
    }
    Ok(email)
}

async fn desired_users_from_ldap(
    ldap: &mut ldap3::Ldap,
    ldap_config: &LdapConfig,
) -> Result<HashMap<String, String>, Box<dyn Error>> {
    let mut desired: HashMap<String, String> = HashMap::new();
    let mut username_to_email_cache: HashMap<String, String> = HashMap::new();

    let mut email_owners = HashMap::new();
    for mapping in &ldap_config.group_role_mappings {
        println!(
            "LDAP group {} => Fleet role {}",
            mapping.group_dn, mapping.role
        );
        let usernames =
            fetch_group_usernames(ldap, &mapping.group_dn, &ldap_config.group_member_attribute)
                .await?;

        for raw_username in usernames {
            let username = raw_username.trim().to_string();
            let email = if let Some(cached) = username_to_email_cache.get(&username) {
                cached.clone()
            } else {
                let looked_up = lookup_email_for_username(ldap, ldap_config, &username).await?;
                username_to_email_cache.insert(username.clone(), looked_up.clone());
                looked_up
            };

            if let Some(previous) = email_owners.insert(email.clone(), username.clone())
                && previous != username
            {
                return Err(invalid_input(
                    "multiple LDAP identities share a Fleet email",
                ));
            }

            let should_replace = desired
                .get(&email)
                .map(|existing_role| role_rank(&mapping.role) > role_rank(existing_role))
                .unwrap_or(true);

            if should_replace {
                desired.insert(email, mapping.role.clone());
            }
        }
    }

    Ok(desired)
}

async fn fetch_all_fleet_users(
    client: &FleetClient,
    per_page: u32,
) -> Result<Vec<User>, Box<dyn Error>> {
    let mut users = Vec::new();
    let mut page = 0u32;

    loop {
        let response = client
            .users()
            .list()
            .order_key(fleetdm_api_client::models::UserOrderKey::Email)
            .page(page)
            .per_page(per_page)
            .send()
            .await?;
        let current_page_users = response.users();
        if current_page_users.is_empty() {
            break;
        }

        users.extend(current_page_users.iter().cloned());
        if current_page_users.len() < per_page as usize {
            break;
        }

        page += 1;
    }

    Ok(users)
}

struct SyncPlan {
    create: Vec<(String, String)>,
    update: Vec<(u64, String)>,
    delete: Vec<u64>,
}

fn plan_changes(
    users: &[User],
    mut desired: HashMap<String, String>,
    cleanup: bool,
) -> Result<SyncPlan, Box<dyn Error>> {
    if desired.is_empty() {
        return Err(invalid_input("refusing to sync an empty LDAP snapshot"));
    }
    let mut seen = std::collections::HashSet::new();
    let mut update = Vec::new();
    let mut delete = Vec::new();
    for user in users {
        let email = normalize_email(user.email());
        if email.is_empty() || !seen.insert(email.clone()) {
            return Err(invalid_input("missing or duplicate Fleet user email"));
        }
        match desired.remove(&email) {
            Some(_) if !user.sso_enabled() => {
                return Err(invalid_input(
                    "LDAP identity conflicts with a local Fleet account",
                ));
            }
            Some(role) if user.global_role() != Some(role.as_str()) => {
                update.push((user.id(), role))
            }
            None if cleanup && user.sso_enabled() => delete.push(user.id()),
            _ => {}
        }
    }
    Ok(SyncPlan {
        create: desired.into_iter().collect(),
        update,
        delete,
    })
}

async fn run_sync_once(
    sync_config: &SyncConfig,
    ldap_config: &LdapConfig,
) -> Result<(), Box<dyn Error>> {
    let client = FleetClient::builder(&sync_config.fleet_url)?
        .with_token(&sync_config.fleet_token)?
        .build();

    let (conn, mut ldap) =
        LdapConnAsync::with_settings(ldap_config.settings.clone(), &ldap_config.url).await?;
    ldap3::drive!(conn);
    ldap.simple_bind(&ldap_config.bind_dn, &ldap_config.bind_password)
        .await?
        .success()?;

    println!("=== LDAP Group User Pre-population Sync ===\n");

    let desired_roles = desired_users_from_ldap(&mut ldap, ldap_config).await?;
    println!(
        "\nResolved {} LDAP users with valid email addresses.",
        desired_roles.len()
    );

    ldap.unbind().await?;
    let users = fetch_all_fleet_users(&client, sync_config.fleet_users_per_page).await?;
    let plan = plan_changes(&users, desired_roles, sync_config.cleanup_unmapped_sso)?;
    let counts = (plan.create.len(), plan.update.len(), plan.delete.len());
    for (email, role) in plan.create {
        client
            .users()
            .create(CreateUserRequest {
                name: display_name_from_email(&email),
                email,
                password: None,
                global_role: Some(role),
                sso_enabled: Some(true),
                api_only: Some(false),
                teams: None,
            })
            .await?;
    }
    for (id, role) in plan.update {
        client
            .users()
            .update(
                id,
                UpdateUserRequest {
                    name: None,
                    email: None,
                    enabled: None,
                    global_role: Some(role),
                    teams: None,
                },
            )
            .await?;
    }
    for id in plan.delete {
        client.users().delete(id).await?;
    }
    println!(
        "Sync complete. Created {}, updated {}, deleted {}.",
        counts.0, counts.1, counts.2
    );
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let sync_config = load_sync_config()?;
    let ldap_config = load_ldap_config()?;

    if let Some(interval_seconds) = sync_config.sync_interval_seconds {
        loop {
            if let Err(error) = run_sync_once(&sync_config, &ldap_config).await {
                eprintln!("Sync failed: {error}");
            }
            println!("Sleeping {} seconds until next sync...", interval_seconds);
            tokio::time::sleep(Duration::from_secs(interval_seconds)).await;
        }
    }

    run_sync_once(&sync_config, &ldap_config).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wiremock::{
        Mock, MockServer, ResponseTemplate,
        matchers::{method, path, query_param},
    };

    fn user(id: u64, sso: bool) -> serde_json::Value {
        json!({"id":id,"name":"Fixture","email":format!("user{id}@example.test"),"sso_enabled":sso,
            "global_role":"observer","force_password_reset":false,"gravatar_url":"",
            "created_at":"2026-01-01T00:00:00Z","updated_at":"2026-01-01T00:00:00Z"})
    }

    #[tokio::test]
    #[ignore = "scripts/test-ldap-sync.py starts a private LDAPS server"]
    async fn local_ldaps_sync() -> Result<(), Box<dyn Error>> {
        let server = MockServer::start().await;
        let sync = SyncConfig {
            fleet_url: server.uri(),
            fleet_token: "fixture".into(),
            cleanup_unmapped_sso: true,
            fleet_users_per_page: 10,
            sync_interval_seconds: None,
        };
        let port: u16 = required_env("TEST_LDAPS_PORT")?.parse()?;
        let mut ldap = LdapConfig {
            settings: LdapConnSettings::new(),
            url: format!("ldaps://127.0.0.1:{port}"),
            bind_dn: "cn=admin,dc=example,dc=test".into(),
            bind_password: required_env("TEST_LDAPS_PASSWORD")?,
            group_member_attribute: "memberUid".into(),
            group_role_mappings: vec![GroupRoleMapping {
                group_dn: "cn=admins,dc=example,dc=test".into(),
                role: "admin".into(),
            }],
            user_dn_template: Some("uid={username},dc=example,dc=test".into()),
            user_search_base_dn: Some("dc=example,dc=test".into()),
            user_lookup_filter_template: Some("(uid={username})".into()),
            user_email_attribute: "mail".into(),
        };
        // Trust the ephemeral certificate only for this connection.
        assert!(run_sync_once(&sync, &ldap).await.is_err());
        let pem = std::fs::read(required_env("TEST_LDAPS_CERT")?)?;
        let tls = native_tls::TlsConnector::builder()
            .add_root_certificate(native_tls::Certificate::from_pem(&pem)?)
            .build()?;
        ldap.settings = ldap.settings.set_connector(tls);

        ldap.group_role_mappings.push(GroupRoleMapping {
            group_dn: "cn=missing,dc=example,dc=test".into(),
            role: "observer".into(),
        });
        assert!(run_sync_once(&sync, &ldap).await.is_err());
        assert!(server.received_requests().await.unwrap().is_empty());
        ldap.group_role_mappings.pop();

        Mock::given(method("GET"))
            .and(path("/api/v1/fleet/users"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "users": [user(1,true),user(2,false),user(3,true)]
            })))
            .expect(2)
            .mount(&server)
            .await;
        Mock::given(method("PATCH"))
            .and(path("/api/v1/fleet/users/1"))
            .and(wiremock::matchers::body_json(
                json!({"global_role":"admin"}),
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"user":user(1,true)})))
            .expect(2)
            .mount(&server)
            .await;
        Mock::given(method("DELETE"))
            .and(path("/api/v1/fleet/users/3"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({})))
            .expect(2)
            .mount(&server)
            .await;

        run_sync_once(&sync, &ldap).await?;
        ldap.user_dn_template = None;
        run_sync_once(&sync, &ldap).await?;
        Ok(())
    }

    #[test]
    fn incomplete_and_ambiguous_lookups_fail() {
        let entry = || SearchEntry {
            dn: String::new(),
            attrs: HashMap::new(),
            bin_attrs: HashMap::new(),
        };
        assert!(attribute_values([], "member").is_err());
        assert!(attribute_values([entry()], "member").is_err());
        assert!(attribute_values([entry(), entry()], "mail").is_err());
        assert!(attribute_values([entry()], "mail").is_err());
    }

    #[test]
    fn protect_local_users_and_reject_empty_snapshots() {
        let local: User = serde_json::from_value(user(1, false)).unwrap();
        let users = [local];
        let desired = HashMap::from([("user1@example.test".into(), "admin".into())]);
        assert!(plan_changes(&users, desired, true).is_err());
        assert!(plan_changes(&users, HashMap::new(), true).is_err());
    }

    #[tokio::test]
    async fn reconcile_from_page_zero_and_delete_only_unmapped_sso_users() {
        let server = MockServer::start().await;
        for (page, users) in [
            ("0", vec![user(1, true), user(2, false)]),
            ("1", vec![user(3, true)]),
        ] {
            Mock::given(method("GET"))
                .and(path("/api/v1/fleet/users"))
                .and(query_param("page", page))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!({"users":users})))
                .expect(1)
                .mount(&server)
                .await;
        }
        let client = FleetClient::builder(server.uri())
            .unwrap()
            .with_token("test")
            .unwrap()
            .build();
        let users = fetch_all_fleet_users(&client, 2).await.unwrap();
        for cleanup in [true, false] {
            let plan = plan_changes(
                &users,
                HashMap::from([("user1@example.test".into(), "admin".into())]),
                cleanup,
            )
            .unwrap();
            assert!(plan.create.is_empty());
            assert_eq!(plan.update, [(1, "admin".into())]);
            assert_eq!(plan.delete, if cleanup { vec![3] } else { vec![] });
        }
    }

    #[test]
    fn escapes_usernames_inserted_into_ldap_filters() {
        assert_eq!(
            escape_ldap_filter_value("alice*)(uid=*)"),
            "alice\\2a\\29\\28uid=\\2a\\29"
        );
        assert_eq!(escape_ldap_filter_value("a\\b\0"), "a\\5cb\\00");
    }

    #[test]
    fn escapes_usernames_inserted_into_ldap_distinguished_names() {
        assert_eq!(escape_ldap_dn_value("#admin"), "\\#admin");
        assert_eq!(escape_ldap_dn_value("Doe, John "), "Doe\\, John\\ ");
        assert_eq!(escape_ldap_dn_value("a\\b\0"), "a\\\\b\\00");
    }
}
