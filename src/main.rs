//! Punto de entrada del servidor MCP offline de OPENTIA.
//!
//! El protocolo MCP viaja por `stdout`; todos los logs van a `stderr` y nunca
//! contienen la fuente SCL ni identificadores de solicitud.

use rmcp::transport::async_rw::AsyncRwTransport;
use rmcp::{transport::stdio, ServiceExt};

use opentia_mcp::limits::MAX_ENVELOPE_BYTES;
use opentia_mcp::server::OpentiaServer;
use opentia_mcp::watch::OversizeWatch;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    eprintln!("opentia_mcp starting (offline, read-only)");

    // Límite de envelope del contrato (1 MiB) aplicado en el transporte: una
    // línea JSON-RPC que lo exceda se descarta sin acumularla en memoria.
    let (stdin, stdout) = stdio();
    // El observador solo registra en stderr (sin contenido); el descarte lo hace rmcp.
    let stdin = OversizeWatch::new(stdin, MAX_ENVELOPE_BYTES);
    let transport = AsyncRwTransport::new(stdin, stdout).with_max_line_length(MAX_ENVELOPE_BYTES);
    let service = OpentiaServer::new().serve(transport).await?;
    let waiting = service.waiting();

    #[cfg(unix)]
    {
        use tokio::signal;
        tokio::select! {
            res = waiting => {
                res?;
            }
            _ = signal::ctrl_c() => {
                eprintln!("opentia_mcp shutdown_requested");
            }
        }
    }
    #[cfg(not(unix))]
    waiting.await?;

    eprintln!("opentia_mcp stopped");
    Ok(())
}
