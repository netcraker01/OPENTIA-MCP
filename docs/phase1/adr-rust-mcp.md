# ADR borrador — servidor MCP local en Rust

**Estado:** propuesta para revisión; no aprobada, no implementada ni autoriza Fase 2.  
**Contexto de referencia:** plan maestro §10 Fases 1–2 y §11; consulta Context7 a documentación actual de RMCP durante esta sesión.  
**Decisores:** propietario del proyecto; revisión independiente requerida.

## Contexto

El núcleo MCP debe poder ejecutarse localmente en Linux, sin dependencia obligatoria de TIA Portal, Windows, PLCSIM ni red real. La interfaz inicial prevista es MCP stdio; los contratos de integración con Windows son una superficie distinta y no se implementan en esta decisión. No se escoge aquí protocolo RPC Windows ni versión de protocolo MCP efectiva.

La documentación consultada describe RMCP como SDK Rust oficial de MCP y documenta handlers tipados mediante `Parameters<T>`, esquemas derivados y transporte stdio. El SDK expone macros de router/herramienta; los handlers async de esas macros tienen requisitos `Send`. La documentación del transporte `stdio()` advierte que una lectura pendiente de stdin no se cancela y puede afectar al cierre del runtime; cuando ambos streams son pipes en Linux, recomienda evaluar `stdio_pipes`.

## Decisión propuesta

1. Evaluar **RMCP** como primera opción para el servidor MCP, sujeto a verificación de versión, features y ejemplos compilables antes de implementación.
2. Usar transporte **stdio local** como único transporte de Fase 2; no abrir listener TCP, HTTP, gRPC ni socket de red.
3. Reservar `stdout` exclusivamente para mensajes del protocolo. Logs operativos y diagnósticos van a `stderr`, con redacción y límites; nunca incluir secretos.
4. Definir handlers tipados y schemas desde tipos del dominio. No duplicar manualmente schema JSON y validación de aplicación cuando puedan derivarse del mismo tipo; aplicar además límites explícitos antes de procesamiento costoso.
5. El servidor de Fase 2 solo anunciará herramientas offline aprobadas. Herramientas Windows/Siemens y mutaciones no se incluyen en el registro ni se vuelven accesibles por flags.
6. La versión exacta de crate, features habilitadas y versión MCP negociada se congelarán en el manifiesto/lockfile al abrir formalmente Fase 2, tras revisar la documentación vigente y compilar un ejemplo mínimo. No se fijan versiones a partir de este ADR.

## Alternativas

| Alternativa | Ventajas | Costes/riesgos | Evaluación |
|---|---|---|---|
| RMCP (SDK Rust MCP) | API especializada, handlers y schemas tipados, transportes MCP listos | Versiones/features y ciclo de compatibilidad deben verificarse; macro puede imponer límites `Send`; lifecycle de stdio merece prueba | Recomendada para evaluación |
| Implementar MCP/JSON-RPC manualmente | Control completo y menos abstracción | Alto riesgo de errores de framing, negociación, schemas, errores y compatibilidad; duplicación de protocolo | No recomendada |
| SDK MCP distinto | Puede ofrecer API o mantenimiento alternativo | Requiere evaluar madurez, interoperabilidad y soporte Rust de nuevo | No seleccionado |

## Consecuencias y controles

- Los tests de proceso deben comprobar framing stdio, inicialización, `tools/list`, `tools/call`, error de entrada/schema, cierre por EOF y que `stdout` no contiene logs.
- Un test de cierre debe cubrir EOF/cancelación del transporte elegido; no asumir que cancelar un future detiene una lectura de stdin ya pendiente.
- No habilitar parallelism ni compartir estado mutable solo por usar async; el backend inicial será determinista y local.
- Las herramientas no ejecutan contenido de proyectos ni shell, no consultan Windows y no abren conexiones de red.
- Cambiar SDK o transporte requiere ADR actualizado y re-review.

## Cierre documental antes de aprobación

- Registrar una versión candidata de MCP y compatibilidad mínima de cliente, o marcarlo explícitamente como condición de bloqueo para Fase 2; no escogerla por inferencia de SDK.
- Aprobar catálogo, schemas, políticas de salida y límites documentados en `mcp-schema.md`.
- Obtener revisión independiente y aprobación explícita del propietario.

## Verificación de implementación posterior

La verificación de una versión exacta publicada del crate, features, licencia/SBOM, ejemplo compilable, lifecycle EOF/cancelación y prueba de interoperabilidad con cliente local es aceptación de implementación, no evidencia documental. Se realiza solo después de abrir Fase 2 con aprobación explícita. Si por decisión del propietario alguna de estas pruebas se exige para cerrar Fase 1, se solicita autorización separada y se ejecuta en sandbox local sin red; este ADR no la concede implícitamente.

## Fuentes

- Context7, documentación RMCP consultada: [`Parameters<T>`](https://docs.rs/rmcp/latest/rmcp/handler/server/wrapper/struct.Parameters.html), [router y macros de tools](https://docs.rs/rmcp/latest/rmcp/handler/server/router/tool/index.html), [`#[tool]`](https://docs.rs/rmcp/latest/rmcp/attr.tool.html) y [`stdio()`](https://docs.rs/rmcp/latest/rmcp/transport/io/fn.stdio.html). La documentación indica extracción tipada/schema y transporte stdio; no se fijó versión concreta de crate.
- Plan maestro: §§10–11. La consulta de docs no demuestra compatibilidad de una versión concreta ni constituye prueba de implementación.
