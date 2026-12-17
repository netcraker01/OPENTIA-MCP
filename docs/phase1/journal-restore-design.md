# Journal y restore por método — DISEÑO DOCUMENTAL APROBADO

**Estado:** el propietario aprobó el 2026-12-17 congelar esta propuesta como diseño documental. La revisión independiente y los gates técnicos siguen pendientes. **No habilita mutaciones.** La persistencia real, el nonce y el worker no están implementados. Fuentes: `rpc-contract.md` §§4–6, `mcp-tools.md` (recuperación), `requirements-matrix.md`, `security-and-authority.md` §5 y `PLAN_MCP_RUST_TIA_PORTAL.md` §§8–9.

## 1. Principios

1. **Persistir antes de actuar.** Cada método mutante registra su `operation_id` y su hash de solicitud antes de cualquier efecto.
2. **Sin reintento ciego.** Ante timeout, desconexión o pérdida de respuesta, se consulta el estado del `operation_id` conocido; nunca se repite la mutación.
3. **Sin exactly-once prometido.** Puede haber incertidumbre entre persistir el intento y observar el resultado externo; no duplicar por reintento y dejar el recurso bloqueado si no se conoce el estado.
4. **UNKNOWN bloquea.** Un recurso con estado `UNKNOWN` queda bloqueado hasta reconciliación o intervención autorizada.
5. **Sin compensación automática** si el paso puede causar efectos o destruir evidencia.

## 2. Registro del journal

Campos por operación (según `rpc-contract.md`):

| Campo | Contenido |
|---|---|
| `operation_id` | Identificador único generado por el cliente antes del envío |
| `principal` | Principal solicitante (ver `roles-acl-matrix.md`) |
| `target` | Proyecto, CPU o instancia exacta |
| `request_sha256` | Digest canónico de la solicitud completa |
| `approval_ref` | Referencia al permiso firmado (no el secreto) |
| `state` | Estado actual (§3) |
| `timestamps` | Creación y cada transición |
| `result` / `evidence` | Resultado saneado y evidencia |
| `generation` | Generación del worker que posee la operación |

El formato físico, cifrado, retención, control de acceso, integridad/auditoría, política de backups y mecanismo que pruebe un commit durable siguen sin elegirse. No registrar secretos ni payloads que no sean necesarios para reconciliar. La clave lógica de exclusión debe identificar el recurso exacto afectado; la forma de esa clave y el tratamiento de operaciones sobre varios recursos requieren definición por método.

## 3. Estados

`RECEIVED` → `AUTHORIZED` → `PREPARED` → `EFFECT_STARTED` → `VERIFYING` → `SUCCEEDED` | `SUCCEEDED_RECONCILED` | `FAILED` | `ABORTED_BEFORE_DISPATCH` | `UNKNOWN`

Transiciones obligatorias:

- `PREPARED` se registra **en la misma transacción** que el consumo del nonce.
- `EFFECT_STARTED` se persiste **antes** del despacho al PLC/API.
- Tras reinicio, toda operación en `EFFECT_STARTED` o `VERIFYING` sin resultado pasa a `UNKNOWN`.
- `UNKNOWN` solo sale por reconciliación o intervención autorizada, nunca por timeout.
- Desde `PREPARED`, solo puede marcarse `ABORTED_BEFORE_DISPATCH` si se demuestra que ningún worker/época anterior sigue vivo ni puede despachar, y tras releer bajo lock/transacción el registro durable para confirmar `PREPARED` y la generación esperada. Si falla cualquier prueba, pasar a `UNKNOWN` y conservar el lock.
- Al inicio, reconstruir locks de operaciones no terminales antes de aceptar mutaciones. No transferir el lock hasta demostrar fencing/terminación y reconciliar; generación y heartbeat no son por sí solos fencing de una llamada externa ya iniciada.

## 4. Idempotencia por `operation_id`

- Mismo `operation_id` y mismo `request_sha256` → devolver el estado existente; no duplicar el efecto.
- Mismo `operation_id` y `request_sha256` distinto → rechazar (conflicto).

## 5. Restore por método

El restore **no** se expone genéricamente. La tabla es una propuesta de protección/reconciliación, no una afirmación de que TIA/PLCSIM ofrezcan esas capacidades. Los términos «backup» y «restore» requieren validar consistencia, alcance y mecanismo de la versión objetivo antes de cualquier integración. Si no puede probarse la protección o restauración, el método permanece bloqueado; no se sustituye por un procedimiento genérico.

| Método | Protección/precondición previa | Reconciliación/restore propuesto | No compensar automáticamente / bloqueo |
|---|---|---|---|
| `import_scl` | Hash de fuente; proyecto/revisión exactos; identificar y respaldar cada objeto afectado mediante export consistente validado. | Primero reconciliar inventario y hashes. Solo restaurar/exportar en copia descartable hasta que se apruebe y pruebe una restauración sobre el objeto original. | No reimportar automáticamente. Si falta export consistente, objetos cambiaron o el resultado es incierto: `UNKNOWN`, bloquear proyecto y conservar artefactos/evidencia. |
| `compile_project` | Proyecto/CPU/revisión exactos; capturar estado y outputs que la compilación pueda modificar; validar si la compilación altera proyecto/artefactos. | Comparar revisión, outputs y diagnósticos. Restaurar solo desde snapshot/export validado y como operación nueva aprobada; recompilar no es una verificación neutra si cambia estado. | No afirmar que compilar es reversible. Si no se conoce el delta o la restauración, bloquear y requerir intervención. |
| `start_simulation` / `stop_simulation` | Instancia PLCSIM verificada; estado previo observado y estado esperado explícito. | Consultar estado de instancia y reconciliar con journal; volver al estado previo es una operación de control nueva, no rollback automático. | Si instancia/estado no puede identificarse o hay worker vivo, `UNKNOWN` y bloquear esa instancia. |
| `write_sim_signal` | Instancia, señal, tipo/rango y valor solicitados exactos; guardar valor previo y confirmar que es legible y vigente. | Read-back del valor aplicado. Reescribir el valor previo requiere autorización nueva, comprobación de vigencia y operación separada. | Si valor previo no es legible, cambió externamente o el write-back es incierto, no hay compensación segura: `UNKNOWN`, bloquear instancia y preservar evidencia. |
| `run_simulation_scenario` | Desglosar como saga de pasos tipados; por cada paso registrar target, estado, aprobación, protección y evidencia. | Detener en el primer fallo/`UNKNOWN`; reconciliar cada paso por separado. Cualquier compensación es una nueva mutación aprobada. | Nunca continuar pasos ni revertir automáticamente si puede alterar evidencia o producir efectos adicionales. |
| `restore_snapshot` | No hay contrato genérico. Identificar tipo exacto de objeto, origen, destino, versión, consistencia y alcance. | Proyecto, tarjeta virtual PLCSIM y VM requieren procedimientos y verificación distintos; especificar un contrato separado antes de habilitar cada uno. | Denegado en este perfil; no se acepta un snapshot como rollback universal. |

Toda restauración o compensación es en sí misma una **mutación** y requiere aprobación nueva y específica. La evidencia mínima propuesta incluye hashes/revisiones antes y después, identidad del target, resultado de cada paso y razón de reconciliación; no registrar datos sensibles innecesarios.

## 6. Recuperación tras caída, pérdida o rollback del journal

- Si el journal no es confiable (rollback o restauración de respaldo), **bloquear mutaciones** y exigir reconciliación.
- La nueva época de autorización no debe depender solo del mismo snapshot restaurable (ver `security-and-authority.md` §4, perfil `OPENTIA-AUTH-1`).
- Tombstones de `operation_id` y nonce preservan unicidad durante la vida de la época.
- Al reiniciar, clasificar cada registro por estado y generación antes de habilitar operaciones. En `PREPARED`, aplicar las pruebas de fencing y relectura durable de §3; en `EFFECT_STARTED`/`VERIFYING`, nunca redispatch y reconciliar mediante lectura documentada; cualquier resultado parcial, worker vivo o incertidumbre conserva `UNKNOWN` y el lock.
- Si la comprobación de integridad, monotonicidad, commit o época falla, no reparar silenciosamente ni reconstruir autoridad desde una copia potencialmente antigua. Mantener el servicio en modo que deniega mutaciones hasta procedimiento aprobado y evidencia auditada.

## 7. Pruebas de fallo requeridas antes de cualquier habilitación

La matriz de pruebas debe inyectar fallo en cada frontera de escritura/efecto, comprobar el estado durable observado desde un proceso nuevo y verificar que no hay despacho duplicado ni liberación prematura del lock. Como mínimo:

1. Caída antes/durante/después del commit conjunto `PREPARED` + consumo de nonce.
2. Caída entre `PREPARED`, fencing/relectura durable, `EFFECT_STARTED`, despacho externo, respuesta y persistencia de resultado.
3. Reinicio con worker previo vivo, terminado, aislado o estado de vida no demostrable; verificar que la generación nueva no toma el lock indebidamente.
4. Reenvío mismo `operation_id`/mismo hash, mismo ID/hash distinto, nonce repetido, permiso expirado y replay tras rollback/restauración.
5. Resultado externo completo, ausente, parcial y no observable para cada método; resultado `UNKNOWN` debe bloquear y persistir.
6. Cambios externos de target/revisión/valor antes y durante la operación; restauración/compensación solo con autorización nueva.

## 8. Decisiones técnicas y gates pendientes

1. Revisión independiente de este diseño; los cambios sustantivos requieren nueva revisión y aprobación del propietario. La aprobación documental actual no implementa persistencia ni worker.
2. Elegir almacenamiento durable con commit verificable, integridad, ACL, backup, retención y auditoría (el plan §9 deja la tecnología abierta).
3. Definir terminalidad, recursos bloqueados, exclusión, fencing y reconciliación **por método**, incluyendo evidencia consultable real.
4. Definir protección/restauración exacta de objetos y límites de compensación por método; los procedimientos de la tabla son candidatos sujetos a prueba, no instrucciones operativas.
5. Definir época anti-rollback y autoridad para reconciliar/desbloquear; un heartbeat o timeout no es prueba de terminación.
6. Implementar y pasar las pruebas de §7 en backend de prueba antes de cualquier gate de mutación. Hasta entonces, todas las mutaciones permanecen bloqueadas.
