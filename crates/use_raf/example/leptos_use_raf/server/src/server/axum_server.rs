use std::net::SocketAddr;

use app::{App, shell};
use axum::Router;
use leptos::prelude::*;
use leptos_axum::{LeptosRoutes, generate_route_list};
use tokio::net::TcpListener;
use tokio_util::sync::CancellationToken;

use super::errors::ServerError;

pub struct AxumServer {
    listener: TcpListener,
    app: Router,
    addr: SocketAddr,
    shutdown: CancellationToken,
}

impl AxumServer {
    pub async fn new(shutdown: CancellationToken) -> Result<Self, ServerError> {
        let conf = get_configuration(None)?;
        let addr = conf.leptos_options.site_addr;
        let leptos_options = conf.leptos_options;

        // build `router`
        let app = Self::build_router(leptos_options)?;

        let listener = tokio::net::TcpListener::bind(&addr)
            .await
            .map_err(|e| ServerError::AdressUsed { addr, source: e })?;

        Ok(Self {
            listener,
            app,
            addr,
            shutdown,
        })
    }

    fn build_router(leptos_options: LeptosOptions) -> Result<Router, ServerError> {
        let routes = generate_route_list(App);

        let router = Router::new()
            .leptos_routes(&leptos_options, routes, {
                let leptos_options = leptos_options.clone();
                move || shell(leptos_options.clone())
            })
            .fallback(leptos_axum::file_and_error_handler(shell))
            .with_state(leptos_options);

        Ok(router)
    }

    pub async fn serve(self) -> Result<(), ServerError> {
        let Self {
            listener,
            app,
            addr,
            shutdown,
        } = self;

        axum::serve(listener, app.into_make_service())
            .with_graceful_shutdown(async move {
                shutdown.cancelled().await;
                tracing::info!("Axum shutting down");
            })
            .await
            .map_err(|e| ServerError::AdressUsed { addr, source: e })
    }
}
