use std::{net::SocketAddr, path::PathBuf, sync::Arc, time::Duration};

use axum::{extract::Request, http::StatusCode, response::IntoResponse, routing};
use tokio::signal;
use tower_http::services::ServeDir;

mod middleware;

const DATABASE_PATH: &str = "REMOTEHIRO_DATABASE_PATH";
const WAREHOUSE_DATABASE_PATH: &str = "REMOTEHIRO_WAREHOUSE_DATABASE_PATH";
const CURRENCY_EXCHANGE_DATABASE_PATH: &str = "REMOTEHIRO_CURRENCY_EXCHANGE_DATABASE_PATH";
const STATIC_ASSETS_PATH: &str = "REMOTEHIRO_SERVER_STATIC_ASSETS_PATH";
const COMMIT_HASH: &str = "REMOTEHIRO_SERVER_COMMIT_HASH";
const VERSION: &str = "REMOTEHIRO_SERVER_VERSION";
const NIX_PATH: &str = "REMOTEHIRO_SERVER_NIX_PATH";
const SERVER_PORT: &str = "REMOTEHIRO_SERVER_PORT";

#[derive(Clone, Debug)]
pub struct ServerConfig {
    pub static_assets_path: PathBuf,
    pub build_info: model::server::BuildInfo,
    pub port: u16,
}

#[derive(Debug)]
pub enum ServerConfigError<'k> {
    Var {
        key: &'k str,
        source: std::env::VarError,
    },
    PaddleEnvironment,
}

impl std::fmt::Display for ServerConfigError<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ServerConfigError::Var {
                key,
                source: std::env::VarError::NotPresent,
            } => write!(f, "{key} is not present"),
            ServerConfigError::Var {
                key,
                source: std::env::VarError::NotUnicode(_),
            } => write!(f, "{key} must be a valid unicode"),
            ServerConfigError::PaddleEnvironment => write!(
                f,
                "invalid paddle environment value. must be sandbox, or production"
            ),
        }
    }
}

impl std::error::Error for ServerConfigError<'_> {}

impl ServerConfig {
    pub fn from_env<'k>() -> Result<Self, ServerConfigError<'k>> {
        let static_assets_path =
            PathBuf::from(std::env::var(STATIC_ASSETS_PATH).map_err(|error| {
                ServerConfigError::Var {
                    key: STATIC_ASSETS_PATH,
                    source: error,
                }
            })?);

        let nix_path = std::env::var(NIX_PATH).ok().map(PathBuf::from);
        let commit_hash = std::env::var(COMMIT_HASH).ok();
        let version = std::env::var(VERSION).ok().unwrap_or("dev".to_string());
        let port = std::env::var(SERVER_PORT)
            .ok()
            .and_then(|port| port.parse::<u16>().ok())
            .unwrap_or(3000_u16);

        let config = Self {
            static_assets_path,
            build_info: model::server::BuildInfo {
                nix_path,
                commit_hash,
                version,
            },
            port,
        };
        Ok(config)
    }
}

#[derive(Debug)]
pub enum ServerError<'k> {
    Io(std::io::Error),
    Config(ServerConfigError<'k>),
    SqliteHandle(su_sqlite::handle::CreateHandleError),
}

impl std::error::Error for ServerError<'_> {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        None
    }

    fn cause(&self) -> Option<&dyn std::error::Error> {
        self.source()
    }
}

impl From<std::io::Error> for ServerError<'_> {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}

impl<'k> From<ServerConfigError<'k>> for ServerError<'k> {
    fn from(value: ServerConfigError<'k>) -> ServerError<'k> {
        Self::Config(value)
    }
}

impl From<su_sqlite::handle::CreateHandleError> for ServerError<'_> {
    fn from(err: su_sqlite::handle::CreateHandleError) -> Self {
        Self::SqliteHandle(err)
    }
}

impl std::fmt::Display for ServerError<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ServerError::Io(error) => write!(f, "{error}"),
            ServerError::Config(config_error) => write!(f, "{config_error}"),
            ServerError::SqliteHandle(create_handle_error) => write!(f, "{create_handle_error}"),
        }
    }
}

#[derive(Debug)]
pub enum SitemapError {
    Repo(job::service::RepoError),
}

impl std::error::Error for SitemapError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        None
    }

    fn cause(&self) -> Option<&dyn std::error::Error> {
        self.source()
    }
}

impl From<job::service::RepoError> for SitemapError {
    fn from(value: job::service::RepoError) -> Self {
        Self::Repo(value)
    }
}

impl std::fmt::Display for SitemapError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SitemapError::Repo(repo_error) => write!(f, "{repo_error}"),
        }
    }
}

impl IntoResponse for SitemapError {
    fn into_response(self) -> axum::response::Response {
        tracing::error!("failed to get_index. reason: {:#?}", self);
        (StatusCode::INTERNAL_SERVER_ERROR, "Something went wrong").into_response()
    }
}

pub async fn run<'k>() -> Result<(), ServerError<'k>> {
    // Server configuration
    let server_config = ServerConfig::from_env()?;

    tracing::info!("Server config: {:?}", server_config);

    // Database handle
    let database_path =
        PathBuf::from(
            std::env::var(DATABASE_PATH).map_err(|err| ServerConfigError::Var {
                key: DATABASE_PATH,
                source: err,
            })?,
        );

    let mut db_handle = su_sqlite::handle::Handle::builder(database_path.clone());

    db_handle.set_read_post_create(Some(|conn| {
        database::json_concat_array(conn)?;
        database::json_array_intersect(conn)?;
        Ok(())
    }));

    db_handle.set_write_post_create(Some(|conn| {
        database::json_concat_array(conn)?;
        database::json_array_intersect(conn)?;
        Ok(())
    }));

    let db_handle = db_handle.build()?;
    let db_handle = Arc::new(db_handle);

    // Warehouse database handle
    let warehouse_db_path =
        PathBuf::from(std::env::var(WAREHOUSE_DATABASE_PATH).map_err(|err| {
            ServerConfigError::Var {
                key: WAREHOUSE_DATABASE_PATH,
                source: err,
            }
        })?);

    let warehouse_db_handle =
        su_sqlite::handle::Handle::builder(warehouse_db_path.clone()).build()?;
    let warehouse_db_handle = Arc::new(warehouse_db_handle);

    // Currency exchange DB
    let currency_exchange_db_path = PathBuf::from(
        std::env::var(CURRENCY_EXCHANGE_DATABASE_PATH).map_err(|err| ServerConfigError::Var {
            key: CURRENCY_EXCHANGE_DATABASE_PATH,
            source: err,
        })?,
    );

    let addr = SocketAddr::from(([0, 0, 0, 0], server_config.port));
    let listener = tokio::net::TcpListener::bind(addr).await?;
    let job_env = job::HandlerEnv::new(
        db_handle.clone(),
        server_config.build_info.clone(),
        currency_exchange_db_path.clone(),
        warehouse_db_path.clone(),
    );

    let warehouse_env = warehouse::HandlerEnv::new(
        warehouse_db_handle.clone(),
        database_path.clone(),
        currency_exchange_db_path,
    );

    let app = axum::Router::new()
        .merge(job_env.routes())
        .merge(warehouse_env.routes())
        // TODO: Move somewhere when this can be grouped with other things maybe.
        .route(
            "/sitemap.xml",
            routing::get(async move || -> Result<String, SitemapError> {
                let jobs = job::service::list_jobs(
                    &db_handle,
                    model::job::IndexFilters {
                        query: None,
                        min_salary: None,
                        tags: None,
                        employment_types: None,
                        regions: None,
                        subregions: None,
                        countries: None,
                        categories: None,
                        currency: None,
                        job_type: None,
                    },
                    warehouse_db_path,
                )
                .await?;

                Ok(job::view::render_sitemap(&jobs))
            }),
        )
        .route(
            "/robots.txt",
            routing::get(|| async {
                "User-agent: *\nAllow: /\n\nSitemap: https://www.remotehiro.com/sitemap.xml\n"
            }),
        )
        .layer(
            tower_http::trace::TraceLayer::new_for_http().make_span_with(|request: &Request<_>| {
                tracing::info_span!(
                    "request",
                    method = %request.method(),
                    uri = %request.uri(),
                    headers = ?request.headers(),
                    version = ?request.version(),
                )
            }),
        )
        .layer(tower_http::compression::CompressionLayer::new())
        .layer(tower_http::timeout::TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            Duration::from_secs(10),
        ))
        .layer(axum::middleware::from_fn(middleware::add_security_headers))
        .nest_service(
            "/assets",
            ServeDir::new(server_config.static_assets_path.as_path())
                .precompressed_br()
                .precompressed_gzip()
                .precompressed_zstd(),
        );

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await;

    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = std::pin::pin!(async {
        signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    });

    #[cfg(unix)]
    let terminate = std::pin::pin!(async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await;
    });

    #[cfg(not(unix))]
    let terminate = std::pin::pin!(std::future::pending::<()>());

    futures_util::future::select(ctrl_c, terminate).await;
}
