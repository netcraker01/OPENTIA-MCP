//! Núcleo MCP offline de OPENTIA (Fase 2).
//!
//! Este crate implementa únicamente capacidades offline sobre texto suministrado
//! por el cliente: `validate_scl` y `analyze_program` con un subconjunto SCL
//! acotado y declarado. No contacta Windows, TIA Portal, Openness, PLCSIM,
//! Talk2m ni red. No implementa mutaciones, broker, RPC ni aprobación humana.
//!
//! Autorización: PLAN_MCP_RUST_TIA_PORTAL.md v1.9.0 §22.

pub mod engine;
pub mod limits;
pub mod model;
pub mod scl;
pub mod server;
pub mod watch;

pub use engine::{Engine, EngineOutput, Rejection};
pub use model::{AnalyzeArgs, Profile, ValidateArgs};
pub use server::OpentiaServer;
