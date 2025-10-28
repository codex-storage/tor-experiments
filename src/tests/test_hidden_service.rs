
#[cfg(test)]
mod tests {
    use crate::tests::get_request_tests::tests::TEST_ONION_PATH;
    use anyhow::Result;
    use arti_client::TorClient;
    use crate::hidden_service::{get_service_router, launch_hidden_service};
    use crate::tor_client_builder::{ fetch_with_client, make_tor_client_config};

    // we will use this as the output of the hidden service
    const HELLO_WORLD: &str = "Hello, world!";

    /// Test: launch a `hello_world` hidden service
    /// This test may take a little while to run
    /// Warning: this will not terminate.
    #[tokio::test(flavor = "multi_thread")]
    async fn test_launch_hidden_service() -> Result<()> {
        let config = make_tor_client_config();

        let tor_client = TorClient::create_bootstrapped(config).await.unwrap();

        let router = get_service_router(HELLO_WORLD.to_string());
        launch_hidden_service(tor_client, router).await;

        Ok(())
    }

    /// Test: send get request to onion address over Tor using the tor client.
    /// again this is http and no tls
    /// warning: this will print out an entire html page
    async fn fetches_onion_url_over_tor_client(onion_url: &str) -> Result<()> {
        let config = make_tor_client_config();

        let tor_client = TorClient::builder()
            .config(config)
            .create_unbootstrapped()?;

        let body = fetch_with_client(tor_client, onion_url, TEST_ONION_PATH).await?;
        //sanity check:
        assert!(!body.trim().is_empty(), "empty body from {}", onion_url);
        Ok(())
    }

}