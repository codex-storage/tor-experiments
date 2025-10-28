#[cfg(test)]
mod tests {
    use anyhow::Result;
    use crate::ureq_builder::*;
    use arti_ureq::ureq::Agent;
    use crate::tor_client_builder::{choose_tls_provider, make_tor_client};
    const TEST_URL: &str = "https://check.torproject.org/api/ip";
    const TEST_ONION: &str = "http://2gzyxa5ihm7nsggfxnu52rck2vv4rvmdlkiu3zzui5du4xyclen53wid.onion";

    /// Builds all components
    fn builds_ureq_agent() -> Result<Agent> {
        let tls = choose_tls_provider();
        let tor = make_tor_client()?;
        let connector = make_connector(tor, tls)?;
        let agent = make_ureq_agent(connector, tls)?;
        Ok(agent)
    }

    /// Test: send get request to url over Tor.
    /// This test may take a little while on the first run
    #[test]
    fn fetches_url_over_tor() -> Result<()> {
        let agent = builds_ureq_agent()?;

        let body = fetch_with_agent(&agent, TEST_URL)?;
        //sanity check:
        assert!(!body.trim().is_empty(), "empty body from {}", TEST_URL);
        Ok(())
    }

    // /// Test: send get request to .onion over Tor.
    // /// This test may take a little while on the first run
    // #[test]
    // fn fetches_onion_over_tor() -> Result<()> {
    //     let tls = choose_tls_provider();
    //     let tor = make_tor_client()?;
    //     let connector = make_connector(tor, tls)?;
    //     let agent = make_ureq_agent(connector, tls)?;
    //
    //     let body = fetch_with_agent(&agent, TEST_ONION)?;
    //     //sanity check:
    //     assert!(!body.trim().is_empty(), "empty body from {}", TEST_ONION);
    //     eprintln!("Response: {}", body);
    //     Ok(())
    // }
}