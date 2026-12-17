//! Límites iniciales propuestos en `docs/phase1/mcp-schema.md`.
//!
//! Son cifras de contrato a verificar con tests locales, no garantías medidas.
//! Se aplican de forma conservadora: sobre UTF-8 serializado, sin normalizar.

/// Mensaje JSON-RPC completo entrante, incluido envelope (1 MiB).
pub const MAX_ENVELOPE_BYTES: usize = 1024 * 1024;

/// Argumentos JSON serializados por llamada (512 KiB).
pub const MAX_ARGS_BYTES: usize = 512 * 1024;

/// Fuente UTF-8 por llamada (256 KiB). Rechazo, sin truncar.
pub const MAX_SOURCE_BYTES: usize = 256 * 1024;

/// Líneas de fuente (20 000). Rechazo antes de parsear.
pub const MAX_LINES: usize = 20_000;

/// Longitud de una línea en bytes UTF-8 (16 KiB).
pub const MAX_LINE_BYTES: usize = 16 * 1024;

/// Profundidad sintáctica (128).
pub const MAX_DEPTH: usize = 128;

/// Tiempo wall-clock por llamada (2 s), cancelación cooperativa.
pub const MAX_WALL_CLOCK_MS: u128 = 2_000;

/// Diagnósticos por respuesta (500). Truncar con indicador explícito.
pub const MAX_DIAGNOSTICS: usize = 500;

/// Elementos por colección de análisis (500).
pub const MAX_COLLECTION_ITEMS: usize = 500;

/// Identificadores/campos de perfil (128 bytes UTF-8).
pub const MAX_IDENTIFIER_BYTES: usize = 128;

/// Versión del esquema de salida (cambia ante cambios incompatibles).
pub const SCHEMA_VERSION: &str = "1.0";

/// Perfil cerrado soportado por el parser local.
pub const PROFILE_SCL_SUBSET_V1: &str = "scl_subset_v1";
