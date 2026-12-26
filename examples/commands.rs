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
    for command in commands.results() {
        println!("{} {}", command.command_uuid(), command.status());
    }
    Ok(())
}
