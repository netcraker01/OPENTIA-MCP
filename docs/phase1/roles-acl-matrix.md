# Roles y ACL — matriz principal → método → recurso — BORRADOR (no aprobado)

**Estado:** borrador para revisión. Los nombres de rol no son nombres de protocolo y **no conceden derechos**. La matriz se aprueba solo por el propietario y tras revisión independiente. Fuentes: `security-and-authority.md` §3, `rpc-contract.md`, `requirements-matrix.md`, `mcp-tools.md`.

**Regla base:** todo acceso remoto va autenticado (mTLS) y autorizado por principal, método y recurso, incluido el solo lectura. No hay health anónimo. Todas las mutaciones están deshabilitadas por defecto.

## 1. Principales

| Principal | Qué es | Autoridad mínima |
|---|---|---|
| `model` | Modelo de OpenCode / contenido de proyecto | Proponer solicitudes tipadas; leer resultados saneados. **Sin** aprobar, sin signer, sin claves, sin canal de confirmación. |
| `mcp-service` | Cuenta de servicio del MCP / cliente RPC | Pedir métodos autorizados vía mTLS; persistir `operation_id` antes del envío. **Sin** autoaprobación ni shell. |
| `reader` | Lector autenticado | Solo los métodos de lectura de §2, en recursos autorizados. |
| `requester` | Solicitante de mutación | Proponer solo métodos habilitados por fase. Un rol **no basta** para mutar: exige aprobación humana separada. |
| `operator` | Operador humano allowlisted | Seleccionar la pendiente y confirmar el digest en sesión local verificada, vía broker. **No** habilita PLC físico. |
| `approval-broker` | Proceso bajo identidad SO distinta | Verificar principal y confirmación humana; firmar permisos efímeros. Clave legible solo por el broker. |
| `supervisor` | Windows Agent | Verificar permisos, journal, nonce y locks; despachar y reconciliar. No inventa aprobaciones. |
| `recovery-operator` | Operador de recuperación | Ejecutar procedimientos aprobados de reconciliación/fencing/restore con evidencia. |
| `owner` | Propietario / administrador de confianza | Aprobar políticas, asignar identidades, provisionar claves públicas. La administración no es bypass operativo. |

## 2. Métodos de lectura (primera superficie)

Acceso según la tabla del plan. Todos requieren `reader` o superior, en recursos autorizados, con límites de tamaño, paginación y redacción.

| Método | Principales | Recurso | Notas |
|---|---|---|---|
| `Health` | `reader`, `owner` | servicio | Requiere mTLS también (sin anónimo). |
| `EnvironmentPreflight` | `reader`, `owner` | entorno designado | Sin revelar secretos. |
| `GetInstalledVersions` | `reader`, `owner` | entorno designado | |
| `GetAgentCapabilities` | `reader`, `owner` | agente | Capacidades declaradas, no concesiones. |
| `GetTiaStatus` | `reader`, `owner` | instancia TIA designada | Solo lectura. |
| `ListOpenProjects` | `reader`, `owner` | instancia TIA designada | Inventario no público. |
| `ListPlcSimInstances` | `reader`, `owner` | instancias PLCSIM designadas | No sustituye a un target de mutación. |
| `GetOperationStatus` | `reader`, `requester`, `owner` | solo el `operation_id` propio | ID desconocido o no visible → no revelar existencia. |
| `GetLogs` | `reader`, `owner` | logs del servicio | Paginados, redactados, dentro de periodo y límite. |

## 3. Métodos de mutación (todos deshabilitados)

| Método | Requiere además | Denegación por defecto |
|---|---|---|
| `import_scl` | aprobación ligada a hash y target; proyecto de laboratorio allowlisted | Siempre denegado en esta fase |
| `compile_project` | revisión aprobada; proyecto/CPU allowlisted | Siempre denegado |
| `start_simulation` / `stop_simulation` | instancia PLCSIM exacta verificada en Windows | Siempre denegado |
| `write_sim_signal` | target/tag/rango exactos; aprobación por efecto | Siempre denegado |
| `restore_snapshot` | no se expone genéricamente | Siempre denegado |

Ningún principal, ni siquiera `owner`, habilita mutaciones por esta matriz. Eso requiere una decisión separada con sus gates (§22).

## 4. Matriz de denegación explícita

| Acción | Denegar a | Motivo |
|---|---|---|
| Leer o usar la clave privada de aprobación | `model`, `mcp-service`, `operator`, `reader`, `requester` | Solo `approval-broker`. |
| Ejecutar el signer o conectar al endpoint de confirmación | `mcp-service`, `model` | Canal inaccesible desde la cuenta MCP. |
| Aprobar una solicitud | `model`, `mcp-service`, `requester` | La aprobación es humana y separada. |
| Modificar journal, nonce o locks | `model`, `mcp-service`, `reader` | Solo `supervisor`. |
| Usar el forwarding de agente SSH | todos | Prohibido salvo necesidad explícita y aprobación. |
| Target libre o endpoint arbitrario | todos | Prohibido, no configurable. |
| PLC físico | todos | Prohibido, no configurable. |

## 5. Separación de identidades: estado

- La separación **normativa** entre modelo/MCP y operador/broker está definida.
- Una prueba **sintética rootless** (`tools/phase1_broker_proof.py`) valida denegaciones de MCP al socket y a la clave, en un entorno aislado con IDs sintéticos.
- **No demostrado:** ACL y custodia reales en Windows, políticas de despliegue, rotación y revocación de claves, y pruebas de no autoaprobación en el sistema real.
- Si el modelo comparte identidad SO con el operador y no se impone separación técnica, las mutaciones permanecen **deshabilitadas**.

## 6. Pendientes para aprobar

1. Propietario: aprobar nombres de roles y la matriz §§2–4.
2. Responsable de seguridad: asignar cuentas nominales y dueños.
3. Definir límites numéricos por método (tamaños, periodos, frecuencias).
4. Pruebas negativas de ACL en la plataforma objetivo (no solo convención).
5. Revisión independiente antes de cerrar Fase 1.
