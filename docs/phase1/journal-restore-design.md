# Journal y restore por método — diseño — BORRADOR (no aprobado)

**Estado:** borrador de diseño. **No habilita mutaciones.** La persistencia real, el nonce y el worker no están implementados. Fuentes: `rpc-contract.md` §§4–6, `mcp-tools.md` (recuperación), `requirements-matrix.md`, `security-and-authority.md` §5.

## 1. Principios

1. **Persistir antes de actuar.** Cada método mutante registra su `operation_id` y su hash de solicitud antes de cualquier efecto.
2. **Sin reintento ciego.** Ante timeout, desconexión o pérdida de respuesta, se consulta el estado del `operation_id` conocido; nunca se repite la mutación.
3. **Sin exactly-once prometido.** La garantía es "no duplicar el efecto conocido" y "dejar el recurso bloqueado si el estado es incierto".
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

## 3. Estados

`RECEIVED` → `AUTHORIZED` → `PREPARED` → `EFFECT_STARTED` → `VERIFYING` → `SUCCEEDED` | `SUCCEEDED_RECONCILED` | `FAILED` | `ABORTED_BEFORE_DISPATCH` | `UNKNOWN`

Transiciones obligatorias:

- `PREPARED` se registra **en la misma transacción** que el consumo del nonce.
- `EFFECT_STARTED` se persiste **antes** del despacho al PLC/API.
- Tras reinicio, toda operación en `EFFECT_STARTED` o `VERIFYING` sin resultado pasa a `UNKNOWN`.
- `UNKNOWN` solo sale por reconciliación o intervención autorizada, nunca por timeout.

## 4. Idempotencia por `operation_id`

- Mismo `operation_id` y mismo `request_sha256` → devolver el estado existente; no duplicar el efecto.
- Mismo `operation_id` y `request_sha256` distinto → rechazar (conflicto).

## 5. Restore por método

El restore **no** se expone genéricamente. Cada método mutante define su propio procedimiento:

| Método | Antes del efecto | Restore | Evidencia |
|---|---|---|---|
| `import_scl` | Hash de fuente y export/backup de la versión previa | Reimportar el backup exacto en proyecto descartable; verificar hash | Hash previo, hash posterior, comparación |
| `compile_project` | Revisión aprobada y backup del estado de compilación | Restaurar el backup del proyecto; recompilar y comparar | Mensajes por objeto, revisión |
| `start_simulation` / `stop_simulation` | Estado de instancia antes del control | Estado previo confirmado por lectura; no se "deshace" una simulación | Estado antes/después |
| `write_sim_signal` | Valor previo si es legible | Escribir el valor previo con aprobación nueva | Valor previo, valor aplicado, read-back |
| `restore_snapshot` | — | Procedimiento propio por tipo (proyecto, tarjeta virtual, VM) | Hash del snapshot y verificación |

Un restore es en sí mismo una **mutación** y requiere aprobación nueva y específica.

## 6. Recuperación tras pérdida de estado

- Si el journal no es confiable (rollback o restauración de respaldo), **bloquear mutaciones** y exigir reconciliación.
- La nueva época de autorización no debe depender solo del mismo snapshot restaurable (ver `security-and-authority.md` §4, perfil `OPENTIA-AUTH-1`).
- Tombstones de `operation_id` y nonce preservan unicidad durante la vida de la época.

## 7. Pendientes

1. Elegir el almacenamiento con commit verificable (la elección queda abierta en el plan, §9).
2. Definir terminalidad y reconciliación **por método** (hoy solo está definida a nivel general).
3. Modelo de bloqueo y fencing con propietario, heartbeat y generación.
4. Pruebas de recuperación: fallo tras `PREPARED`, tras `EFFECT_STARTED`, reinicio, duplicado, conflicto de hash, replay.
5. Revisión independiente y aprobación del propietario.
