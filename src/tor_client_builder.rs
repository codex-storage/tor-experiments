use anyhow::Context;
use arti_ureq::ureq;

/// Create a Tor client
pub fn make_tor_client() -> anyhow::Result<arti_client::TorClient<arti_ureq::tor_rtcompat::PreferredRuntime>> {
    let rt = arti_ureq::tor_rtcompat::PreferredRuntime::create()
        .context("Failed to create runtime.")?;

    let tor_client = arti_client::TorClient::with_runtime(rt)
        .config(make_tor_client_config())
        .create_unbootstrapped()
        .context("Error creating Tor Client.")?;

    // let tor_client = arti_client::TorClient::builder()
    //     .bootstrap_behavior(BootstrapBehavior::OnDemand)
    //     .create_unbootstrapped()?;

    Ok(tor_client)
}

/// Build a default Tor client config.
/// For our purposes, we can use the default now.
pub fn make_tor_client_config() -> arti_client::config::TorClientConfig {
    let config = arti_client::config::TorClientConfig::default();
    config
}

/// returns TLS provider to use, default for now
pub fn choose_tls_provider() -> ureq::tls::TlsProvider {
    arti_ureq::get_default_tls_provider()
}
