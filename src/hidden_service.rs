use axum::Router;
use axum::routing::get;
use arti_client::TorClient;
use arti_ureq::ureq::http::Request;
use futures::StreamExt;
use hyper::body::Incoming;
use hyper_util::rt::{TokioExecutor, TokioIo};
use hyper_util::server;
use tor_hsservice::config::OnionServiceConfigBuilder;
use tor_proto::client::stream::IncomingStreamRequest;
use safelog::{DisplayRedacted as _, sensitive};
use tor_cell::relaycell::msg::Connected;
use tor_hsservice::StreamRequest;
use tower::Service;

/// returns the axum router for the hidden service
/// The router will serve the given string as a response to any GET request on the root path
pub fn get_service_router(msg: String) -> Router {
    let router = Router::new().route("/", get(|| async { msg }));
    router
}

/// launch the hidden service following the arti instructions.
/// The function uses both hyper and axum to serve.
/// this function launches the hidden service using the given client and router
/// then waits for requests.
pub async fn launch_hidden_service(tor_client: TorClient<tor_rtcompat::PreferredRuntime>, router: Router){
    let svc_cfg = OnionServiceConfigBuilder::default()
        .nickname("hello-world-8273649267405".parse().unwrap())
        .build()
        .unwrap();

    let (service, request_stream) = tor_client.launch_onion_service(svc_cfg).unwrap();
    println!("service is running on: {}", service.onion_address().unwrap().display_unredacted());

    eprintln!("waiting for service to become fully reachable");
    while let Some(status) = service.status_events().next().await {
        if status.state().is_fully_reachable() {
            break;
        }
    }

    let stream_requests = tor_hsservice::handle_rend_requests(request_stream);
    tokio::pin!(stream_requests);
    eprintln!("ready to serve connections");

    while let Some(stream_request) = stream_requests.next().await {
        let router = router.clone();

        tokio::spawn(async move {
            let request = stream_request.request().clone();
            if let Err(err) = handle_requests(stream_request, router).await {
                eprintln!("error serving connection {:?}: {}", sensitive(request), err);
            };
        });
    }

    drop(service);
    eprintln!("onion service exited cleanly");
}

/// this function serves the incoming requests to the hidden service using the given stream and router
async fn handle_requests(stream_request: StreamRequest, router: Router) -> anyhow::Result<()> {
    match stream_request.request() {
        IncomingStreamRequest::Begin(begin) if begin.port() == 80 => {
            let onion_service_stream = stream_request.accept(Connected::new_empty()).await?;
            let io = TokioIo::new(onion_service_stream);

            let hyper_service = hyper::service::service_fn(move |request: Request<Incoming>| {
                router.clone().call(request)
            });

            server::conn::auto::Builder::new(TokioExecutor::new())
                .serve_connection(io, hyper_service)
                .await
                .map_err(|x| anyhow::anyhow!(x))?;
        }
        _ => {
            stream_request.shutdown_circuit()?;
        }
    }

    Ok(())
}
