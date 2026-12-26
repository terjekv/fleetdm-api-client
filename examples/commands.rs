use fleetdm_api_client::FleetClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = FleetClient::builder(std::env::var("FLEET_URL")?)?
        .with_token(std::env::var("FLEET_TOKEN")?)?
        .build();
    let commands = client
        .commands()
        .list()
        .host_identifier(std::env::var("FLEET_HOST_IDENTIFIER")?)
        .per_page(10)
        .send_detailed()
        .await?;
    let pending = commands
        .results()
        .iter()
        .filter(|command| command.status().eq_ignore_ascii_case("pending"))
        .count();
    println!(
        "Pending commands on this page: {pending} of {}",
        commands.results().len()
    );
    Ok(())
}
