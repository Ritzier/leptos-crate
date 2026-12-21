use tokio_util::sync::CancellationToken;

use crate::{Error, TaskSupervisor};

use super::axum_server::AxumServer;
use super::errors::ServerError;

pub struct Server {
    axum_server: AxumServer,
    shutdown: CancellationToken,
}

impl Server {
    pub async fn new(shutdown: CancellationToken) -> Result<Self, ServerError> {
        let axum_server = AxumServer::new(shutdown.clone()).await?;

        Ok(Self {
            axum_server,
            shutdown,
        })
    }

    pub async fn serve(self) -> Result<(), Error> {
        self.run_server(|| async {}).await.map_err(Into::into)
    }

    async fn run_server<F, Fut>(self, before_select: F) -> Result<(), ServerError>
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = ()>,
    {
        let Self {
            axum_server,
            shutdown,
        } = self;

        let mut supervisor = TaskSupervisor::<ServerError>::new();

        supervisor.spawn(axum_server.serve());

        // hook (e.g. cucumber read signal)
        before_select().await;

        tokio::select! {
            _ = shutdown.cancelled() => {
                tracing::info!("shutting down");
            }

            Some(result) = supervisor.join_next() => {
                shutdown.cancel();
                TaskSupervisor::handle_result(result);
            }
        }

        supervisor.drain().await;

        Ok(())
    }
}
