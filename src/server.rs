//! Implementación manual de `ServerHandler` para controlar admisión, límites,
//! `isError` y códigos de error según `mcp-schema.md`.
//!
//! Solo se anuncian `validate_scl` y `analyze_program`. No hay mutaciones,
//! rutas, URLs ni target Siemens. Toutes les entrées sont des données.

use std::sync::atomic::{AtomicBool, Ordering};

use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ListToolsResult, ServerCapabilities,
    ServerConfig, Tool,
};
use rmcp::service::RequestContext;
use rmcp::{ErrorData as McpError, RoleServer, ServerHandler};
use serde_json::{json, Value};

use crate::engine::{Engine, EngineOutput, Rejection};

/// Número máximo de llamadas simultáneas: 1, sin cola.
static ADMISSION: AtomicBool = AtomicBool::new(false);

/// Guarda que libera la admisión al terminar, incluso ante error/pánico.
struct AdmissionGuard;

impl Drop for AdmissionGuard {
    fn drop(&mut self) {
        ADMISSION.store(false, Ordering::SeqCst);
    }
}

/// Servidor MCP offline. Sin estado mutable aparte de la admisión global.
#[derive(Clone, Default)]
pub struct OpentiaServer {
    engine: Engine,
}

impl OpentiaServer {
    pub fn new() -> Self {
        Self {
            engine: Engine::new(),
        }
    }

    fn schemas() -> Value {
        // Esquemas cerrados: source literal, profile enum, request_id opcional.
        json!({
            "type": "object",
            "additionalProperties": false,
            "required": ["source", "profile"],
            "properties": {
                "source": {
                    "type": "string",
                    "description": "Fuente SCL literal UTF-8; no se aceptan rutas, URL ni inclusiones"
                },
                "profile": {
                    "type": "string",
                    "enum": ["scl_subset_v1"]
                },
                "request_id": {
                    "type": "string",
                    "maxLength": 128,
                    "description": "Solo correlación; no autoriza ninguna acción"
                }
            }
        })
    }

    fn tool_list() -> Vec<Tool> {
        let schema = Self::schemas();
        let obj = schema.as_object().cloned().unwrap_or_default();
        let v = vec![
            Tool::new(
                "validate_scl",
                "Analiza sintaxis acotada de SCL; no compila TIA ni valida semántica Siemens",
                obj.clone(),
            ),
            Tool::new(
                "analyze_program",
                "Reporta declaraciones y referencias reconocidas por el parser local; no ejecuta el programa",
                obj,
            ),
        ];
        v
    }

    fn to_call_result(out: &EngineOutput) -> CallToolResponse {
        let result = if out.is_error {
            CallToolResult::structured_error(out.json.clone())
        } else {
            CallToolResult::structured(out.json.clone())
        };
        result.into()
    }

    fn log_call(name: &str, status: &str, is_error: bool) {
        // stderr: solo metadatos. Nunca se registra la fuente ni request_id crudo.
        eprintln!(
            "opentia_mcp tool={} status={} is_error={}",
            name, status, is_error
        );
    }
}

impl ServerHandler for OpentiaServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
    }

    async fn list_tools(
        &self,
        _request: Option<rmcp::model::PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, McpError> {
        Ok(ListToolsResult::with_all_items(Self::tool_list()))
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, McpError> {
        // Admisión: una sola llamada activa, cola 0.
        if ADMISSION
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            let out = Rejection::Saturated.to_output();
            Self::log_call(&request.name, "LIMIT_EXCEEDED", false);
            return Ok(Self::to_call_result(&out));
        }
        let _guard = AdmissionGuard;

        let name = request.name.as_ref();
        if name != "validate_scl" && name != "analyze_program" {
            let out = Rejection::UnknownTool.to_output();
            Self::log_call(name, "UNKNOWN_TOOL", true);
            return Ok(Self::to_call_result(&out));
        }

        let arguments = request.arguments.as_ref().map(|m| Value::Object(m.clone()));
        let value = arguments.clone().unwrap_or(Value::Null);
        if let Err(rej) = Engine::check_args_bytes(&value) {
            let out = rej.to_output();
            Self::log_call(name, "INVALID_ARGUMENT", true);
            return Ok(Self::to_call_result(&out));
        }

        let out = self.engine.run(name, arguments.as_ref());
        let status = out
            .json
            .get("status")
            .and_then(Value::as_str)
            .unwrap_or("TOOL_ERROR")
            .to_string();
        Self::log_call(name, &status, out.is_error);
        Ok(Self::to_call_result(&out))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_two_tools_are_advertised() {
        let tools = OpentiaServer::tool_list();
        let names: Vec<&str> = tools.iter().map(|t| t.name.as_ref()).collect();
        assert_eq!(names, vec!["validate_scl", "analyze_program"]);
    }

    #[test]
    fn schemas_are_closed() {
        let s = OpentiaServer::schemas();
        assert_eq!(s["additionalProperties"], false);
        assert_eq!(s["properties"]["profile"]["enum"][0], "scl_subset_v1");
        assert_eq!(s["properties"]["source"]["type"], "string");
    }
}
