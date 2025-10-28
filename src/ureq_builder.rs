use anyhow::{Context, Result};
use arti_ureq::ureq;
use arti_ureq::ureq::tls::RootCerts;

/// Build a Connector from the Tor client and chosen TLS provider.
/// This is a ureq connector, and here we are giving it out already created tor client + tls
pub fn make_connector(
    tor_client: arti_client::TorClient<arti_ureq::tor_rtcompat::PreferredRuntime>,
    tls_provider: ureq::tls::TlsProvider,
) -> Result<arti_ureq::Connector<arti_ureq::tor_rtcompat::PreferredRuntime>> {
    let builder = arti_ureq::Connector::<arti_ureq::tor_rtcompat::PreferredRuntime>::builder()
        .context("Failed to create ConnectorBuilder")?
        .tor_client(tor_client)
        .tls_provider(tls_provider);

    Ok(builder.build().context("Failed to build Connector")?)
}

/// Build a `ureq::Agent`
pub fn make_ureq_agent(
    connector: arti_ureq::Connector<arti_ureq::tor_rtcompat::PreferredRuntime>,
    tls_provider: ureq::tls::TlsProvider,
) -> Result<ureq::Agent> {
    // Build ureq TLS config
    let ureq_tls_config = ureq::tls::TlsConfig::builder()
        .root_certs(RootCerts::PlatformVerifier)
        .provider(tls_provider)
        .build();

    // Build ureq config.
    let ureq_config = ureq::config::Config::builder()
        .user_agent("arti-ureq-custom-user-agent")
        .tls_config(ureq_tls_config)
        .build();

    connector
        .agent_with_ureq_config(ureq_config)
        .context("Failed to create ureq agent.")
}

/// Fetch a URL via the provided ureq agent, returning the body as String.
pub fn fetch_with_agent(agent: &ureq::Agent, url: &str) -> Result<String> {
    println!("[+] Making request to: {}", url);

    let mut request = agent
        .get(url)
        .call()
        .context("Failed to make request.")?;

    println!("[+] Response status: {}", request.status());

    let response = request
        .body_mut()
        .read_to_string()
        .context("Failed to read body.")?;

    println!("Response: {response}");

    Ok(response)
}