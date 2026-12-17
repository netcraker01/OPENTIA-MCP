# Fase 1 — borradores (aprobados con capacidades diferidas)

**Estado (2026-12-17):** el propietario aprobó Fase 1 conforme a `PLAN_MCP_RUST_TIA_PORTAL.md` v1.9.0 §22, con los temas abiertos tratados como capacidades diferidas/bloqueadas. Se autorizó únicamente la implementación offline de Fase 2. Lo siguiente sigue siendo documentación de diseño, no integración ni mutaciones:

- `mcp-tools.md` — catálogo y comportamiento previsto de tools MCP.
- `rpc-contract.md` — contrato conceptual del Windows Agent.
- `domain-ir.md` — modelo conceptual de la representación intermedia PLC.
- `security-and-authority.md` — identidad, autorización, aprobación humana y recuperación.
- `artifact-model.md` — tipos, procedencia, almacenamiento y restauración de artefactos.
- `adr-plcsim-bridge.md` — evaluación del bridge de simulación.
- `adr-rust-mcp.md` — propuesta de SDK/transporte MCP local.
- `mcp-schema.md` — catálogo y esquemas conceptuales de herramientas offline MCP.
- `agent-v1.proto` — schema conceptual/versionado del servicio read-only Windows Agent; borrador, sin stubs.
- `requirements-matrix.md` — trazabilidad de requisitos, permisos, pruebas y evidencia.
- `scl-subset-v1-grammar.md` — gramática del parser SCL local, aprobada por el propietario; no equivale a gramática/semántica Siemens.
- `roles-acl-matrix.md` y `journal-restore-design.md` — diseños documentales aprobados por el propietario el 2026-12-17; revisión independiente y gates técnicos pendientes. No habilitan ACL productivas ni mutaciones.

Las autorizaciones del propietario registradas en el plan v1.8.0–v1.8.2 permitieron preparar borradores Fase 1 y la prueba local, aislada y sintética del broker de §21. La enmienda v1.9.0 (§22) aprueba Fase 1 y autoriza código Fase 2 **solo offline**. No autoriza conexión/integración Windows/Siemens, mutaciones, broker de producción ni red real. Cualquier capacidad no confirmada permanece `TBD`/bloqueada; PLC físico sigue prohibido.

`adr-plcsim-bridge.md` y otros artefactos pueden permanecer como decisión bloqueada si dependen de capacidades/versiones que solo se verifican en la VM; esto impide únicamente las fases/capacidades Siemens afectadas. No se confunde un bloqueo de integración con aprobación.

Fase 1 fue aprobada por el propietario (§22) con los entregables de §10 disponibles y los temas abiertos marcados explícitamente como diferidos/bloqueados. La prueba local de separación autorizada por §21 está ejecutada en alcance sintético; no concede por sí misma aprobación F1 ni capacidades de producción. El código de Fase 2 queda autorizado únicamente en su vertiente offline (núcleo MCP stdio, mocks, logging y tests locales); la integración Siemens, las mutaciones y el broker de producción siguen sujetos a gates propios y a autorización específica.

Validaciones realizadas: `protoc` 36.1 aceptó la sintaxis de `agent-v1.proto` y generó descriptor temporal local; no se generaron stubs ni se probó runtime/interoperabilidad. `python3 tools/phase1_broker_proof.py` pasó en user/network namespaces con rangos delegados validados, IDs y clave sintéticos; incluye denegaciones de acceso y casos de framing exacto, fragmentado y malformado. No prueba broker productivo ni confirmación humana real; véase el alcance y las limitaciones en `security-and-authority.md`. Las demás pruebas referidas en matrices son propuestas pendientes.
