//! Modelo de datos del MVP offline: entrada tipada y salida común.
//!
//! Ver `docs/phase1/mcp-schema.md` para la semántica conceptual. Los valores
//! aquí son la materialización Rust de ese contrato propuesto.

use serde::{Deserialize, Serialize};

/// Perfil de análisis: etiqueta cerrada seleccionada por el servidor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Profile {
    /// Subconjunto SCL acotado e implementado localmente. No es validación
    /// semántica Siemens ni compilación TIA.
    SclSubsetV1,
}

impl Profile {
    pub fn as_str(&self) -> &'static str {
        match self {
            Profile::SclSubsetV1 => crate::limits::PROFILE_SCL_SUBSET_V1,
        }
    }
}

/// Entrada de `validate_scl` / `analyze_program`.
///
/// La fuente es texto literal UTF-8. No se aceptan rutas, URL, comandos ni
/// inclusiones externas. `request_id` es solo correlación saneada del cliente.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ValidateArgs {
    pub source: String,
    pub profile: Profile,
    #[serde(default)]
    pub request_id: Option<String>,
}

pub type AnalyzeArgs = ValidateArgs;

/// Estado del análisis, no validez semántica del programa.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Status {
    /// El análisis solicitado se completó (puede tener syntax_valid=false).
    Ok,
    /// Rechazo de contenido tipado (p. ej. fuente vacía).
    InvalidInput,
    /// Límite de dominio o saturación en admisión; causa/cobertura explícitas.
    LimitExceeded,
    /// Constructo reconocido pero fuera del subset declarado.
    Unsupported,
}

/// Severidad estable de un diagnóstico.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Error,
    Warning,
    Info,
}

/// Rango en bytes UTF-8 sobre la fuente exacta (inclusive start, exclusive end).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SourceRange {
    pub start: usize,
    pub end: usize,
}

/// Un diagnóstico local con código estable y mensaje seguro.
#[derive(Debug, Clone, Serialize)]
pub struct Diagnostic {
    pub code: &'static str,
    pub severity: Severity,
    /// Mensaje seguro: sin secretos, rutas del host ni contenido de la fuente
    /// interpretado como instrucción.
    pub message: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub range: Option<SourceRange>,
}

impl Diagnostic {
    pub fn new(code: &'static str, severity: Severity, message: &'static str) -> Self {
        Self {
            code,
            severity,
            message,
            range: None,
        }
    }

    pub fn with_range(mut self, start: usize, end: usize) -> Self {
        self.range = Some(SourceRange { start, end });
        self
    }
}

/// Metadatos de cobertura del parser y los checks ejecutados.
#[derive(Debug, Clone, Serialize)]
pub struct Coverage {
    pub parser: &'static str,
    pub checks: Vec<&'static str>,
    pub complete: bool,
}

/// Huella de la fuente para correlación, no autenticidad ni aprobación.
#[derive(Debug, Clone, Serialize)]
pub struct SourceInfo {
    pub sha256: String,
    pub bytes: usize,
    pub lines: usize,
}

/// Salida común compartida por ambas herramientas (serializada como JSON).
#[derive(Debug, Clone, Serialize)]
pub struct CommonOutput {
    pub schema_version: &'static str,
    pub request_id: Option<String>,
    pub status: Status,
    pub profile: Option<&'static str>,
    pub source: Option<SourceInfo>,
    pub coverage: Option<Coverage>,
    pub diagnostics: Vec<Diagnostic>,
    pub truncated: bool,
}

impl CommonOutput {
    pub fn base(status: Status) -> Self {
        Self {
            schema_version: crate::limits::SCHEMA_VERSION,
            request_id: None,
            status,
            profile: None,
            source: None,
            coverage: None,
            diagnostics: Vec::new(),
            truncated: false,
        }
    }
}

/// Metadatos de una colección acotada de análisis.
#[derive(Debug, Clone, Serialize)]
pub struct CollectionMeta {
    pub returned_count: usize,
    pub observed_count: usize,
    pub scan_complete: bool,
    pub truncated: bool,
}

/// Declaración reconocida por el parser local.
#[derive(Debug, Clone, Serialize)]
pub struct Declaration {
    pub name: String,
    /// Categoría declarada en la fuente (p. ej. `var_input`).
    pub kind: String,
    #[serde(rename = "type")]
    pub type_name: String,
    pub source_range: SourceRange,
}

/// Referencia a un identificador en la fuente.
#[derive(Debug, Clone, Serialize)]
pub struct Reference {
    pub name: String,
    pub source_range: SourceRange,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolved_to: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_round_trip() {
        let p: Profile = serde_json::from_str("\"scl_subset_v1\"").unwrap();
        assert_eq!(p, Profile::SclSubsetV1);
        assert_eq!(serde_json::to_string(&p).unwrap(), "\"scl_subset_v1\"");
    }

    #[test]
    fn unknown_profile_is_rejected() {
        assert!(serde_json::from_str::<Profile>("\"free_grammar\"").is_err());
    }

    #[test]
    fn unknown_field_is_rejected() {
        let j = r#"{"source":"x","profile":"scl_subset_v1","grammar":"/etc/passwd"}"#;
        assert!(serde_json::from_str::<ValidateArgs>(j).is_err());
    }
}
