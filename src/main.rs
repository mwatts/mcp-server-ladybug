mod database;
mod error;
mod prompts;
mod server;

use std::sync::Arc;

use clap::Parser;
use rmcp::ServiceExt;
use rmcp::transport::streamable_http_server::{
    session::local::LocalSessionManager, StreamableHttpService, StreamableHttpServerConfig,
};
use tracing::info;
use tracing_subscriber::{fmt, EnvFilter};

use crate::server::LadybugServer;

#[derive(Parser)]
#[command(name = "mcp-server-ladybug")]
#[command(about = "LadybugDB MCP Server - Query your LadybugDB graph database with AI assistants")]
struct Cli {
    /// Transport type
    #[arg(long, default_value = "stdio", value_parser = ["stdio", "sse"])]
    transport: String,

    /// Port for SSE server (only used with sse transport)
    #[arg(long, default_value_t = 3000)]
    port: u16,

    /// Path to `LadybugDB` database file
    #[arg(long, default_value_t = default_db_path())]
    db_path: String,

    /// Maximum number of rows to return from queries
    #[arg(long, default_value_t = 1024)]
    max_rows: usize,

    /// Maximum number of characters in query results
    #[arg(long, default_value_t = 50000)]
    max_chars: usize,
}

fn default_db_path() -> String {
    dirs::home_dir().map_or_else(|| ":memory:".to_string(), |h| h.join(".ladybug").join("mcp.ldbdb").to_string_lossy().into_owned())
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .with_writer(std::io::stderr)
        .init();

    let cli = Cli::parse();

    // Ensure parent directory exists for the database
    if cli.db_path != ":memory:"
        && let Some(parent) = std::path::Path::new(&cli.db_path).parent() {
            std::fs::create_dir_all(parent)?;
        }

    info!(
        "Starting LadybugDB MCP Server v{}",
        env!("CARGO_PKG_VERSION")
    );
    info!("Transport: {}", cli.transport);
    info!("Database: {}", cli.db_path);
    info!("Max rows: {}, Max chars: {}", cli.max_rows, cli.max_chars);

    match cli.transport.as_str() {
        "stdio" => run_stdio(&cli).await?,
        "sse" => run_sse(&cli).await?,
        _ => unreachable!(),
    }

    Ok(())
}

async fn run_stdio(cli: &Cli) -> anyhow::Result<()> {
    let server = LadybugServer::new(&cli.db_path, cli.max_rows, cli.max_chars)?;
    let transport = rmcp::transport::io::stdio();
    let service = server.serve(transport).await?;
    service.waiting().await?;
    Ok(())
}

async fn run_sse(cli: &Cli) -> anyhow::Result<()> {
    let db_path = cli.db_path.clone();
    let max_rows = cli.max_rows;
    let max_chars = cli.max_chars;
    let port = cli.port;

    let config = StreamableHttpServerConfig::default();
    let session_manager = Arc::new(LocalSessionManager::default());

    let service = StreamableHttpService::new(
        move || {
            LadybugServer::new(&db_path, max_rows, max_chars)
                .map_err(std::io::Error::other)
        },
        session_manager,
        config,
    );

    let app = axum::Router::new().nest_service("/", service);

    let addr = format!("0.0.0.0:{port}");
    info!("Starting SSE server on {addr}");

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
