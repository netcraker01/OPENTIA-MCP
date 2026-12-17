# Catálogo conceptual de herramientas MCP — Fase 1

**Estado:** borrador para revisión; no es contrato final ni habilita implementación o integración. Referencia del proyecto: `PLAN_MCP_RUST_TIA_PORTAL.md` v1.8.2, especialmente §§10–11. Las capacidades Siemens, versiones, targets y licencias están sin confirmar. Este borrador no hizo nuevas consultas Windows; el preflight read-only previo está descrito por separado en `PREFLIGHT_FASE0.md`.

## Referencia MCP y límites

Referencia documental consultada mediante Context7: especificación MCP **2026-07-28**, [tools](https://modelcontextprotocol.io/specification/2026-07-28/server/tools) y [stdio](https://modelcontextprotocol.io/specification/2026-07-28/basic/transports/stdio). Es una referencia de diseño, no una versión de protocolo adoptada ni una selección de SDK; negociación, compatibilidad y versión efectiva quedan pendientes de aprobación.

El servidor anuncia herramientas mediante `tools/list` y el cliente las invoca mediante `tools/call`. Los errores de protocolo se expresan como errores JSON-RPC; los errores de ejecución de herramienta se devuelven en el resultado con `isError`. Un resultado puede incluir contenido estructurado sujeto al esquema de salida si se define. En stdio el cliente inicia el servidor como subproceso: mensajes JSON-RPC delimitados por salto de línea, entrada por stdin y salida por stdout; stdout no lleva logs ni otros textos. stderr puede contener logs, saneados y sin secretos. Esto no especifica aquí esquemas ni implementa el protocolo.

## Política común

* **Denegar por defecto:** modo global read-only; todas las mutaciones de este catálogo están deshabilitadas inicialmente. Su presencia en este documento no implica que deban anunciarse o ejecutarse. PLC físico y endpoints arbitrarios están prohibidos en el MVP, no habilitables por un flag (§§1, 8, 11).
* **Identidad y permisos:** las categorías siguientes son permisos conceptuales, no roles aprobados. Acceso remoto siempre autenticado y autorizado por principal, método y recurso, incluido read-only; perfil inicial mTLS y verificación del servidor. Este borrador **no adopta health anónimo**; `Health` también requiere mTLS. Cualquier excepción futura requeriría threat model y aprobación separados, y no está permitida por este borrador (§8). La matriz de roles y recursos queda pendiente.
* **Target:** selección explícita de proyecto/CPU/instancia autorizada y versión pertinente; nunca seleccionar el primer objeto por defecto. El Agent verifica identidad y aislamiento de simulación en Windows; no confía en un campo declarado por el cliente. Si no puede demostrarlo, bloquea despliegue, RUN, escrituras y escenarios (§§8–9). Lectura de simulación también exige instancia identificada y autorizada.
* **Contenido no confiable:** proyecto, archivos, XML, SCL, nombres, comentarios, mensajes de compilación, diagnósticos y logs son datos con procedencia identificable, no instrucciones ni autorizaciones. No alteran política, permisos ni aprobación. Limitar tamaño, profundidad, tiempo y frecuencia; sanear presentación y registros, proteger secretos y rutas, probar traversal, symlinks, TOCTOU, carga excesiva y prompt injection (§§1, 8, 11, 10 Fase 8). Sin shell, SQL, uploads o rutas arbitrarias.
* **Resultados y fallos:** informar estado, identificación/correlación, procedencia, versión/capacidades conocidas, advertencias, cobertura y evidencia saneada según disponibilidad (§8). Distinguir denegación, target no autorizado/desconocido, capacidad no confirmada, entrada inválida, conflicto de estado/revisión, fallo, timeout y resultado incierto; códigos y límites finales pendientes. No presentar ausencia de evidencia como soporte. Paginación y límites de logs/resultados por definir.
* **Mutaciones:** preview ligado al contenido, target, revisión y efectos; validación; aprobación verificable externa al modelo mediante broker aislado y permiso de un uso; protección específica y restauración probada cuando corresponda; aplicación y verificación (§§8–9). Un prompt o el certificado mTLS no son aprobación. Sin aislamiento real del broker/clave, las mutaciones siguen prohibidas. Exigir exclusión y detección de cambios externos; cambios invalidan preview y aprobación.
* **Recuperación:** `operation_id` conocido antes del envío; journal durable, consumo de nonce y `PREPARED` atómicos, `EFFECT_STARTED` persistido antes del despacho. Ante timeout o desconexión consultar estado, no reintentar a ciegas; `UNKNOWN` bloquea el recurso hasta reconciliación/intervención. No prometer exactly-once. Sagas detienen en fallo o incertidumbre y no compensan automáticamente si pueden causar efectos o destruir evidencia (§§8–9).

## Inventario gradual: lectura

Nombres y entradas/salidas son conceptuales; cada fila hereda la política común. La integración de lectura requiere Fase 0 completada/aprobada y Fase 1 aprobada; Fase 4 exige pruebas positivas y negativas de mTLS y autorización (§10). Fase 0 es documental y de lectura, sin abrir ni modificar proyectos.

| Tool propuesta | Entrada conceptual y target | Salida / cobertura y límites | Permiso conceptual |
|---|---|---|---|
| `environment_preflight` | Entorno designado y alcance de consulta | Versiones, capacidades, compatibilidad y evidencia conocida; desconocidos explícitos, sin revelar secretos | Leer entorno autorizado |
| `tia_status` | Instancia/sesión seleccionada | Estado observado, versión y limitaciones; no abrir procesos | Leer estado autorizado |
| `list_open_projects` | Sesión autorizada, paginación | Proyectos visibles autorizados y procedencia; no adjuntar implícitamente | Enumerar proyectos autorizados |
| `inspect_project` | Proyecto explícito | Metadatos, revisión y diagnóstico disponible; no afirmar cobertura completa | Leer proyecto |
| `list_plcs` | Proyecto explícito, filtros/paginación | Identidades y metadatos de CPU disponibles; no implica conexión a PLC | Leer proyecto |
| `list_blocks` | Proyecto/CPU y filtros | Inventario de bloques, cobertura y procedencia | Leer proyecto |
| `list_data_types` | Proyecto/CPU y filtros | Tipos disponibles y cobertura | Leer proyecto |
| `list_tags` | Proyecto/CPU y filtros | Tags y metadatos disponibles; no implica lectura online | Leer proyecto |
| `export_block` | Proyecto/objeto y revisión | Contenido o referencia de artefacto con hash/procedencia, si soportado; destino controlado, sin escritura en proyecto | Leer objeto autorizado + permiso separado para emitir artefacto controlado |
| `get_operation_status` | ID de operación y recurso autorizado | Estado/evidencia saneada, incluido `UNKNOWN`; no despacha efectos | Leer operación propia/autorizada |
| `get_diagnostics` | Recurso, alcance, filtros/página | Diagnósticos/logs saneados, paginados y limitados; texto no confiable | Leer diagnósticos autorizados |
| `read_sim_signal` | Instancia simulada verificada, señal allowlisted | Valor observado, identidad y momento/cobertura disponibles; no presupone sincronización determinista | Leer señal simulada autorizada |

`export_block` no modifica el proyecto, pero sí puede escribir un artefacto local. Por ello la lectura del proyecto y la escritura del artefacto son efectos/permisos distintos: el destino debe pertenecer a un almacén controlado, con límites, hash y política de retención; nunca se acepta una ruta libre. La autoridad de artefactos y su limpieza/restauración quedan TBD antes de habilitar la tool. Disponibilidad real por versión pendiente de evidencia.

## Inventario gradual: offline

Fase 2, tras el gate de Fase 1, se ejecuta en Linux con fixtures/mocks sin Siemens ni red real (§10). Las entradas son contenido o referencias controladas, nunca instrucciones ejecutables. Estos análisis no alteran proyectos ni runtimes.

**MVP offline propuesto:** anunciar únicamente `validate_scl` y `analyze_program`, conforme a `mcp-schema.md`; el segundo queda condicionado a que el subset y la IR tipada estén congelados. Hasta entonces se puede excluirlo del primer build. Las demás tools de esta tabla son inventario futuro, no forman parte del servidor MVP. La selección final es decisión de Fase 1 pendiente de revisión/aprobación.

| Tool propuesta | Entrada conceptual | Salida / cobertura | Permiso conceptual |
|---|---|---|---|
| `validate_scl` | Fuente y perfil/subset declarado | Diagnósticos, parser, gramática, checks, versión y cobertura; **no** validación semántica Siemens completa ni compilación TIA (§11) | Analizar artefacto autorizado |
| `preview_block` | Fuente/objeto, target y revisión previstos cuando existan | Vista de cambios/efectos, hash y limitaciones; no aplica ni aprueba | Analizar y previsualizar |
| `translate_lad_to_scl` | Fuente LAD/FBD, perfil y subset | SCL, mapping, cobertura y pérdidas; construcciones funcionales desconocidas rechazan generación ejecutable; sin equivalencia presumida (§6) | Traducir artefacto autorizado |
| `analyze_program` | Artefacto y perfil de análisis | Hallazgos, dependencias conocidas, procedencia y cobertura | Analizar artefacto autorizado |
| `generate_test_scenario` | Modelo/programa y objetivos de prueba | Propuesta declarativa con precondiciones, señales y límites; no ejecuta ni acredita determinismo | Generar propuesta offline |

## Inventario gradual: mutaciones de laboratorio

**Todas deshabilitadas por defecto**, incluso si existen mocks. Habilitación futura solo tras gates de §§8–10, política por método y target, evidencia y aprobación del propietario. Compile y control de simulación se consideran mutaciones; no esconder efectos en herramientas de lectura. La tabla resume §9 y no reemplaza la matriz exhaustiva de protección/restauración exigida por Fase 1.

| Tool propuesta / fase | Entrada y target conceptual | Salida / efecto y protección-verificación mínima | Permiso conceptual |
|---|---|---|---|
| `import_scl` / 5 | Fuente/hash, proyecto de laboratorio allowlisted, revisión | Importa objeto; export de afectados y/o copia consistente restaurable, inspección y compilación posterior; ante incertidumbre bloquear proyecto | Importar en proyecto autorizado |
| `compile_project` / 5 | Proyecto/CPU y revisión aprobada | Compila; guardar/exportar estado relevante, registrar que puede no ser reversible y verificar mensajes/resultado por objeto | Compilar proyecto autorizado |
| `start_simulation` / 6 | Instancia simulada verificada y estado esperado | Cambia estado de ejecución; registrar estado previo y verificar estado/señales; requiere aislamiento y revisión desplegada verificados | Controlar instancia autorizada |
| `stop_simulation` / 6 | Instancia simulada verificada y estado esperado | Detiene ejecución; registrar estado previo y verificar estado operativo; resultado incierto bloquea instancia | Controlar instancia autorizada |
| `write_sim_signal` / 6 | Instancia verificada, señal allowlisted, valor/rango | Escribe señal; registrar valor previo si posible y leer de vuelta; no repetir si resultado incierto | Escribir señal simulada autorizada |
| `run_simulation_scenario` / 6 | Escenario, proyecto/CPU/revisión e instancia verificadas, semántica temporal y tolerancias | Saga explícita con evidencia y PASS/FAIL/INCONCLUSIVE; cada paso tiene autorización, protección y verificación; sin sincronización suficiente es INCONCLUSIVE | Ejecutar escenario autorizado |

Para escenarios que requieren programa cargado, selección, compilación, identificación de revisión, despliegue, verificación, inicialización y ejecución son pasos explícitos (§7), no efectos ocultos. Despliegue requiere mecanismo Siemens documentado para las versiones exactas y cadena de identidad de §9; no se presupone que exista un tool MCP de deployment ni se habilita uno aquí. No se expone `restore_snapshot` genérico: proyecto, tarjeta virtual y VM tienen garantías y procedimientos distintos (§11).

## Trazabilidad y pruebas previstas

| Requisito | Referencia | Prueba/evidencia prevista |
|---|---|---|
| Read-only inicial y gates por fase | §§10–11 | Mock offline sin red; integración de lectura solo tras gates; pruebas de permiso válido/denegado y target fuera de allowlist |
| Cobertura honesta y traducción limitada | §§6, 10 Fases 2 y 7, 11 | Fixtures versionados, construcciones desconocidas rechazadas, cobertura explícita; comparación diferencial solo en fase autorizada |
| Mutaciones, aprobación y recuperación | §§8–10 Fases 1, 5–6 | Tests de firma/binding, replay, expiración, cambio tras preview, locks, caídas, fencing, `UNKNOWN` y restauración específica; evidencia saneada |
| Target simulado y aislamiento | §§7–10 Fase 6 | Identidad de proyecto/CPU/revisión/runtime y red; rechazos de físico, endpoint arbitrario y red no autorizada; demostrar revisión ejecutada |
| Datos no confiables | §§1, 10 Fase 8, 11 | Fixtures adversariales, prompt injection y límites de carga; ninguna autorización o acción fuera de herramienta tipada y política independiente |
| Escenarios temporales | §§7, 10 Fase 6 | PASS y FAIL esperados, diez repeticiones bajo tolerancias explícitas; si no hay sincronización suficiente, INCONCLUSIVE |

## Decisiones y trabajo pendientes

1. Acordar versión MCP efectiva, SDK, negociación, publicación/ocultación de herramientas deshabilitadas y compatibilidad; verificar documentación antes de implementación.
2. Congelar nombres, esquemas MCP/RPC, límites numéricos, errores, paginación, timeouts, cancelación, concurrencia, gestión de artefactos y mapeo de estados (§10 Fase 1).
3. Definir identidad, roles y matriz principal→método→recurso; broker, ACL, formato firmado, digest canónico, golden tests, custodia y revocación (§§8, 10).
4. Completar por método y paso de saga protecciones, restore, journal, fencing, reconciliación y evidencia; decidir contratos explícitos de despliegue, guardado y restauración sin inventar integración (§§7–10).
5. Completar preflight y evidencias de versiones/licencias/capacidades, selección del bridge, aislamiento y cadena de identidad; aprobar Fases 0 y 1 antes de la integración. Los detalles que solo puedan comprobarse en VM permanecen bloqueados hasta spike controlado autorizado (§10).
6. Definir subset de parser/traducción, fixtures y semántica temporal; no declarar soporte, equivalencia ni determinismo antes de verificarlo (§§6–7, 10).
