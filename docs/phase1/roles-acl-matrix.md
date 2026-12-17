# Roles y ACL — matriz principal → método → recurso — DISEÑO DOCUMENTAL APROBADO

**Estado:** el propietario aprobó el 2026-12-17 congelar esta propuesta como diseño documental. Los nombres de rol no son nombres de protocolo y **no conceden derechos**. La revisión independiente y los gates técnicos siguen pendientes. Esta aprobación no implementa ACL, no altera permisos y no habilita integración ni mutaciones. Fuentes: `security-and-authority.md` §3, `rpc-contract.md`, `requirements-matrix.md`, `mcp-tools.md`.

**Regla base:** todo acceso remoto va autenticado (mTLS) y autorizado por principal, método y recurso, incluido el solo lectura. No hay health anónimo. Las filas siguientes son permisos propuestos, no grants vigentes. No existe herencia implícita de permisos («superior»); `owner` no es bypass. Todas las mutaciones están deshabilitadas por defecto.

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

## 2. Permisos propuestos de lectura (primera superficie)

La autorización debe resolver una identidad mTLS a permisos explícitos para el método y recurso. El rol por sí solo no amplía el conjunto de recursos. La cuenta `mcp-service` no hereda los permisos del modelo ni del operador; cómo propagar o limitar el usuario final sigue abierto (véase §7). En ausencia de una asignación explícita, se deniega.

`operation-reader` y `log-reader` en la tabla son etiquetas de permisos acotados, no identidades ni roles globales nuevos.

| Método RPC | Principal/permiso propuesto | Recurso autorizado | Restricción propuesta |
|---|---|---|---|
| `Health` | `reader` | estado del Agent | mTLS obligatorio; no revelar detalles internos no necesarios. |
| `EnvironmentPreflight` | `reader` | entorno designado | Sin secretos ni datos fuera del alcance concedido. |
| `GetInstalledVersions` | `reader` | inventario designado | Solo componentes autorizados. |
| `GetAgentCapabilities` | `reader` | Agent designado | Capacidades declaradas no son concesiones. |
| `GetTiaStatus` | `reader` | instancia TIA designada | Solo lectura; no adjuntar ni seleccionar procesos. |
| `ListOpenProjects` | `reader` | instancia TIA designada | Inventario no público; IDs opacos y campos permitidos. |
| `ListPlcSimInstances` | `reader` | instancias PLCSIM designadas | Enumerar no autoriza control ni mutación. |
| `GetOperationStatus` | `operation-reader` asignado explícitamente | operación visible para ese principal | No inferir visibilidad por conocer el ID. Principal no autorizado e ID inexistente deben ser indistinguibles. |
| `GetLogs` | `log-reader` asignado explícitamente | servicio/periodo/categoría permitidos | Paginados, redactados y limitados; no equivale a acceso al sistema de archivos. |

`owner` solo recibe acceso de lectura cuando se le asigna explícitamente el permiso correspondiente. `requester` no recibe acceso general de lectura ni a logs; solo podrá consultar una operación concreta si se le asigna `operation-reader` para ella. No se usa un permiso global «reader o superior».

## 3. Métodos de mutación (sin grants; todos deshabilitados)

| Método | Prerrequisitos futuros mínimos; no constituyen grants | Estado en este perfil |
|---|---|---|
| `import_scl` | método/target/revisión exactos; protección de objetos afectados; permiso humano de un uso ligado a digest | Denegado |
| `compile_project` | proyecto/CPU/revisión exactos; registro de cambios/outputs; permiso humano separado | Denegado |
| `start_simulation` / `stop_simulation` | instancia PLCSIM verificada; estado esperado; permiso humano por operación | Denegado |
| `write_sim_signal` | instancia/tag/tipo/rango exactos; lectura previa verificable; permiso humano por efecto | Denegado |
| `run_simulation_scenario` | saga tipada con aprobación, protección y evidencia por paso | Denegado |
| `restore_snapshot` | contrato distinto para cada objeto; nunca target genérico | No se expone; denegado |

Ningún principal, ni siquiera `owner`, habilita mutaciones por esta matriz. La futura elegibilidad de un método requiere gates, pruebas, revisión y decisión separada; la aprobación de política no es aprobación de una operación (§22).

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

## 6. Pendientes para revisión independiente y cualquier habilitación

1. Revisión independiente de §§1–5; cambios sustantivos requieren nueva revisión y aprobación del propietario.
2. Responsable de seguridad: mapear identidades/certificados concretos a permisos y definir asignación, revocación y auditoría.
3. Decidir si se propaga identidad de usuario final o si el Agent autoriza únicamente la cuenta de servicio; definir cómo evitar que el modelo amplíe su autoridad.
4. Definir alcance exacto de recurso/campo, visibilidad de operaciones compartidas, límites numéricos, paginación, frecuencia y retención de logs.
5. Pruebas negativas de ACL en la plataforma objetivo (no solo convención), incluyendo principal no autorizado, recurso oculto, certificado revocado, cambio de asignación y no autoaprobación.
6. Hasta completar estos puntos y gates específicos, este diseño no cambia permisos existentes ni habilita acceso productivo.
