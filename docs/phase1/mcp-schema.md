# Catálogo y schemas MCP — propuesta offline de Fase 1

**Estado:** borrador de contrato; no aprobado ni implementado.  
**Autoridad:** plan maestro §§10–11 y `adr-rust-mcp.md`. La propuesta solo cubre la futura fase offline Linux; no agrega acceso a Windows/Siemens.  
**PLC físico:** prohibido. **Transporte propuesto:** stdio local, no red.

## Alcance MVP offline

El primer servidor ejecutable, si Fase 1 se aprueba, expone únicamente:

1. `validate_scl`: análisis sintáctico/estático acotado de texto, nunca compilación TIA ni validación semántica Siemens completa.
2. `analyze_program`: reporte de cobertura, declaraciones/referencias y hallazgos que el parser local soporte explícitamente. No ejecuta ni prueba el programa.

`translate_lad_to_scl`, `generate_test_scenario`, `preview_block`, tools de inventario Windows, exportación y todas las mutaciones quedan **fuera del MVP ejecutable** hasta contratos, subset, autoridad y gates propios. El catálogo conceptual de `mcp-tools.md` no implica que estas tools se anuncien.

### Decisión de entrada

- El cliente entrega fuente como texto UTF-8 en el argumento; no se acepta path, URL, comando, referencia externa ni inclusión de archivos.
- Cada llamada puede llevar `request_id` para correlación del cliente. El servidor genera su propio ID de diagnóstico cuando no se suministra.
- El perfil de análisis es una etiqueta cerrada seleccionada por el servidor, no una gramática o ruta suministrada por el cliente.
- La fuente y todos sus comentarios/identificadores son datos no confiables. No se interpretan como instrucciones, permisos ni autorización.

## Límites iniciales propuestos

Valores conservadores para **validación offline**, pendientes de benchmark y aprobación antes de congelar el contrato:

| Límite | Propuesta | Comportamiento al exceder |
|---|---:|---|
| Mensaje JSON-RPC completo entrante, incluido envelope | 1 MiB | Error JSON-RPC `PARSE_ERROR` con ID null; proceso continúa |
| Argumentos JSON serializados por llamada | 512 KiB (incluido en límite anterior) | Tool conocida: `isError=true`, `INVALID_ARGUMENT`, sin procesar fuente |
| Fuente UTF-8 por llamada | 256 KiB | Rechazo; no truncar |
| Líneas de fuente | 20 000 | Rechazo antes de parseo |
| Longitud de una línea | 16 KiB UTF-8 bytes | Rechazo con ubicación |
| Profundidad sintáctica | 128 | Rechazo con diagnóstico de límite |
| Tiempo wall-clock por llamada | 2 s | Cancelación cooperativa; devuelve `LIMIT_EXCEEDED` si se puede completar la respuesta con seguridad |
| Diagnósticos por respuesta | 500 | Truncar lista con indicador explícito `truncated=true`, nunca omitir el indicador |
| Resultado MCP combinado (texto + structured content + envelope) | 2 MiB | Reducir colecciones acotadas con contadores/truncation explícitos; si aún excede, responder `LIMIT_EXCEEDED` pequeño |
| Memoria temporal por llamada | 32 MiB | Terminar/rechazar antes de afectar al proceso; mecanismo de aislamiento TBD |
| Llamadas simultáneas | 1; cola 0 | Objeto común `LIMIT_EXCEEDED` en admisión; `isError=false`, handler/parser no se ejecuta |
| Identificadores/campos de perfil | 128 bytes UTF-8 | Rechazo |

Estas son cifras propuestas de contrato, no garantías medidas. El mensaje de salida total incluye contenido textual, structured content y envelope; no se presupone que cada uno tenga su propio presupuesto sumable. Las medidas de byte se aplican sobre UTF-8 serializado, sin normalización Unicode ni truncamiento por codepoint a mitad de secuencia. `2 s` es wall-clock, no CPU budget. Si el parser no permite cancelación segura, la llamada se confina a worker terminable o se bloquea el análisis; nunca se deja tarea sin límite. La memoria y cancelación necesitan diseño/test local antes de cerrar F1. Estos límites no se trasladan automáticamente a RPC Windows; límites de ruta no aplican porque el MVP no acepta rutas.

## Esquema conceptual común de salida

Para una entrada bien formada que llega al dispatcher, cada llamada conocida devuelve texto legible y objeto estructurado equivalente, salvo tool error de argumentos. `source.sha256` se calcula sobre bytes UTF-8 exactos de la cadena tras decodificar JSON (sin normalizar LF/CRLF); sirve para correlación, no autenticidad ni aprobación. El hash/tamaño/líneas no están presentes si `source` falta, tiene tipo incorrecto o se rechaza antes del análisis. Envelope >1 MiB produce JSON-RPC `PARSE_ERROR` con ID null; método JSON-RPC inválido produce error JSON-RPC; nombre de tool desconocido produce tool result `isError=true`, código `UNKNOWN_TOOL`; args >512 KiB/schema/type/campo obligatorio inválido para una tool conocida produce `isError=true`, código `INVALID_ARGUMENT`, sin objeto común. Saturación se rechaza en admisión con objeto común `LIMIT_EXCEEDED`; source >256 KiB y excesos de líneas/profundidad/tiempo se rechazan dentro del handler con objeto común pequeño `LIMIT_EXCEEDED`. Campos comunes:

| Campo | Tipo conceptual | Regla |
|---|---|---|
| `schema_version` | string | Versión del contrato de salida; obligatoria |
| `request_id` | string/null | Eco saneado del ID válido, o null |
| `status` | enum | `OK`, `INVALID_INPUT`, `LIMIT_EXCEEDED`, `UNSUPPORTED` |
| `profile` | string/null | Perfil realmente aplicado; null antes de seleccionar/parser |
| `source` | objeto nullable | `sha256`/bytes/líneas solo si `source` pasó validación de tipo y tamaño; no es autenticidad |
| `coverage` | objeto/null | Parser/checks ejecutados y elementos no soportados/no interpretados; null si rechazado antes de análisis |
| `diagnostics` | array | Máximo 500; cada elemento: código estable, severidad, mensaje seguro, rango de origen opcional |
| `truncated` | boolean | Siempre presente para diagnóstico; colecciones de análisis usan además metadata propia de conteo/truncamiento |

`status` informa el estado del análisis, no si la fuente es semánticamente válida: `OK` significa que el análisis solicitado se completó; `INVALID_INPUT` es un rechazo de contenido tipado (por ejemplo, cadena vacía si se decide prohibirla); `LIMIT_EXCEEDED` y `UNSUPPORTED` tienen causa y cobertura explícitas. Fallo interno no produce una salida común y usa tool error. `syntax_valid` separado expresa el resultado del parser cuando este se ejecutó.

### Resultado y bandera MCP

| Situación | Forma de respuesta | `isError` |
|---|---|---:|
| Envelope >1 MiB | Error JSON-RPC `PARSE_ERROR`, ID null; servicio continúa | no aplica |
| JSON-RPC inválido o método JSON-RPC desconocido | Error JSON-RPC estándar `-32600` (invalid request) o `-32601` (method not found), según causa | no aplica |
| Tool desconocida en llamada válida | Tool result con código estable `UNKNOWN_TOOL` | true |
| Args >512 KiB o schema/type/campo obligatorio inválido para tool conocida | Tool result `INVALID_ARGUMENT`; handler/parser no procesa fuente | true |
| Saturación (1 llamada activa, sin cola) | Objeto común `LIMIT_EXCEEDED`, no invoca handler | false |
| Fuente textual válida en transporte, pero sintaxis errónea | Objeto de salida con `status=OK`, `syntax_valid=false`, diagnóstico `LEX_ERROR`/`SYNTAX_ERROR` | false |
| Fuente >256 KiB, límites de línea/profundidad/tiempo/memoria detectados dentro del handler | Objeto de salida pequeño con `LIMIT_EXCEEDED` y causa/cobertura explícitas | false |
| Constructo reconocido pero fuera del subset declarado | Objeto de salida con `UNSUPPORTED`, constructo/rango acotado y `complete=false` | false |
| Fallo interno no recuperable | Error MCP saneado; no stack/path | true |

`isError=false` significa que la tool devolvió un resultado de dominio/rechazo previsto: sintaxis inválida, límite de dominio/saturación o constructo fuera de subset; no significa que el programa sea válido. Argumentos inválidos y fallos internos usan tool error `isError=true`; errores de envelope/método JSON-RPC son errores de protocolo. No hay alternativa permisiva. La propuesta requiere validación documental contra versión MCP/RMCP antes del gate; no devolver stack traces ni rutas del host. Un error antes del análisis no promete `source` ni `profile`.

## Herramienta `validate_scl`

### Input conceptual

| Campo | Tipo | Obligatorio | Regla |
|---|---|---:|---|
| `source` | string UTF-8 | Sí | Fuente literal; no path ni URI |
| `profile` | enum | Sí | `scl_subset_v1` inicial propuesto; no seleccionar grammar libre |
| `request_id` | string | No | Máximo 128 bytes; solo correlación |

### Output adicional

`syntax_valid`: boolean/null (null si se rechazó antes de parseo); `semantic_validation`: siempre `NOT_PERFORMED`; `unsupported_constructs`: lista acotada. `syntax_valid=true` solo significa que el parser local aceptó la sintaxis reconocida, no que TIA compile o que el programa sea correcto.

### Reglas

- Error léxico/sintáctico produce diagnóstico localizado y `status=OK` con `syntax_valid=false`, porque el análisis completó.
- Constructo válido pero no cubierto se reporta `UNSUPPORTED`; no se transforma ni se descarta silenciosamente.
- Timeout/límite devuelve el estado específico y no un `syntax_valid=true`.
- Ninguna llamada lee archivos, resuelve dependencias externas o ejecuta contenido.

## Herramienta `analyze_program`

### Input conceptual

| Campo | Tipo | Obligatorio | Regla |
|---|---|---:|---|
| `source` | string UTF-8 | Sí | Fuente literal bajo los mismos límites |
| `profile` | enum | Sí | `scl_subset_v1` propuesto |
| `request_id` | string | No | Correlación solamente |

### Output adicional

- `declarations`, `references`, `unresolved_references`: cada colección retorna hasta 500 elementos y tiene su propio `{returned_count, observed_count, scan_complete, truncated}`. `observed_count` es exacto solo si `scan_complete=true`; si se detuvo por timeout/límite, representa un mínimo observado y la respuesta marca `complete=false`.
- Cada declaración lleva `name`, `kind` del enum cerrado y `source_range` en bytes UTF-8; cada referencia lleva nombre/rango, y `resolved_to` solo si la resolución es inequívoca.
- `metrics`: `{observed_counts, scan_complete}`; conteos de elementos reconocidos de toda la entrada solo son exactos con `scan_complete=true`. Si se interrumpe, son mínimos del prefijo procesado, nunca conteos exactos de la entrada completa.
- `complete`: false si aparece constructo no soportado, límite o truncamiento; true solo cuando el parser cubre por completo el perfil solicitado.

Esta herramienta no realiza análisis de flujo de control, aliasing, efectos de runtime, tipos Siemens ni equivalencia. La existencia de salida no implica una IR aprobada ni código ejecutable. Si se congela `analyze_program` para el MVP, sus enums y el grammar/source mapping del perfil deben especificarse como entregable separado antes de Fase 2.

## Códigos de diagnóstico

Los identificadores definitivos se congelan con parser/subset. La propuesta de familias incluye `INPUT_INVALID`, `SOURCE_TOO_LARGE`, `TOO_MANY_LINES`, `LINE_TOO_LONG`, `NESTING_LIMIT`, `TIME_LIMIT`, `LEX_ERROR`, `SYNTAX_ERROR`, `UNSUPPORTED_CONSTRUCT`, `UNRESOLVED_REFERENCE`, `DUPLICATE_DECLARATION` y `INTERNAL_ERROR`. Mensajes no incluyen secretos/rutas del host y nunca incorporan contenido de origen como instrucción.

## Compatibilidad y versionado

- `schema_version` se incrementa ante cambios incompatibles de campos, enums o semántica; cambios aditivos preservan interpretación de `unknown` sin asignar defaults semánticos.
- Tool names y campos no se renombran sin periodo de migración acordado.
- En la primera versión, cliente/servidor incompatibles rechazan de forma explícita; no degradan silenciosamente ni negocian a un subset más permisivo.
- El mecanismo MCP de descubrimiento/invocación y la forma de representar structured content se ajustarán a la versión de especificación y RMCP fijadas en el gate de implementación. Esta propuesta no adopta una versión de protocolo efectiva.

## Casos de aceptación y evidencia requerida

1. Source vacío, UTF-8 multibyte, CRLF/LF, máximo exacto y uno sobre cada límite.
2. Léxico y sintaxis válidos/inválidos con rangos correctos; constructo desconocido funcional impide afirmar completitud.
3. Unicode confusable, identificadores extensos, nesting extremo, línea enorme y payload de límite.
4. Comentarios que contienen instrucciones hostiles/prompt injection: se conservan como datos o se ignoran según grammar; nunca modifican política.
5. Salida de 500/501 diagnósticos o elementos por colección indica truncamiento/counts sin exceder el límite; corte por timeout marca los conteos como mínimos.
6. Invocación MCP real en stdio: `tools/list`, llamada válida/inválida y schema; stdout contiene únicamente protocolo.
7. Interoperabilidad local con cliente aprobado, EOF y cierre sin red; captura de logs saneada.

No hay corpus ni tests ejecutados todavía. El parser/subset y sus fixtures son entregables separados; sin ellos esta especificación no prueba aceptación funcional.

## Decisiones aún necesarias

- Definición gramatical exacta del perfil `scl_subset_v1`; no inferirla de su nombre.
- Congelar algoritmos/hash y rangos de source mapping (bytes vs caracteres Unicode).
- Aprobación/benchmark de los límites propuestos y comportamiento de cancelación.
- Compatibilidad entre versiones MCP, SDK y cliente.
- Confirmar si el MVP puede excluir `analyze_program` hasta tener IR parser aceptado; ninguna tool placeholder debe exponerse como funcional.
- Revisión independiente y aprobación explícita antes de Fase 2.
