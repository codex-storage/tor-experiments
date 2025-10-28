use anyhow::{Context, Result};
use arti_client::config::BoolOrAuto;
use arti_client::StreamPrefs;
use arti_ureq::ureq;
use futures::io::{AsyncReadExt, AsyncWriteExt};

/// Create a Tor client
pub fn make_tor_client() -> Result<arti_client::TorClient<tor_rtcompat::PreferredRuntime>> {
    let rt = tor_rtcompat::PreferredRuntime::create()
        .context("Failed to create runtime.")?;

    let tor_client = arti_client::TorClient::with_runtime(rt)
        .config(make_tor_client_config())
        .create_unbootstrapped()
        .context("Error creating Tor Client.")?;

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

/// Fetch a URL via the provided tor client, returning the body as String.
pub async fn fetch_with_client(mut tor_client: arti_client::TorClient<tor_rtcompat::PreferredRuntime>, url: &str, path: &str) -> Result<String> {
    // set `connect_to_onion_services` to `true` so we can send onion urls to the tor client
    let mut sp = StreamPrefs::default();
    sp.connect_to_onion_services(BoolOrAuto::Explicit(true));
    tor_client.set_stream_prefs(sp);

    println!("[+] Making connection to: {}", url);

    let mut stream = tor_client.connect((url,80)).await?;

    let req = format!(
        "GET {} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n\r\n",
        path,
        url,
    );

    stream.write_all(req.as_bytes()).await?;
    stream.flush().await?;

    let mut buf = Vec::new();
    stream.read_to_end(&mut buf).await?;

    let response = String::from_utf8_lossy(&buf).into_owned();
    println!("{}", String::from_utf8_lossy(&buf));

    println!("Response: {response}");

    Ok(response)
}