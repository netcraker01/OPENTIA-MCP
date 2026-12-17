# Borrador de contrato RPC del Windows Agent — Fase 1

**Estado:** propuesta documental, no aprobada ni implementada. Deriva de las secciones 8–10 de `PLAN_MCP_RUST_TIA_PORTAL.md`; no certifica el entorno ni capacidades Siemens. No autoriza acceso a Windows, integración ni mutaciones. Existe un archivo `.proto` **borrador** en `agent-v1.proto`; no es contrato aprobado, código generado ni selección final de transporte/biblioteca. Fase 0 puede seguir pendiente durante esta preparación; sus gates siguen vigentes.

## Alcance y reglas comunes

La primera superficie solo ofrece las nueve lecturas siguientes. Una lectura no abre, adjunta, cierra, guarda, compila, descarga ni ejecuta proyectos, procesos o simulaciones. Si para obtener un dato fuera necesario alguno de esos efectos, se devuelve como no disponible; no se induce el efecto. El Agent aplica `read_only` global por defecto, fuerza la política `simulation_only` y bloquea PLC físico de forma no configurable. No acepta endpoints PLC arbitrarios; cualquier selección futura se limita a instancias PLCSIM verificadas. Estos controles los decide Windows, nunca los flags declarados por el cliente.

**En cada solicitud:** versión de protocolo aceptada por el cliente; `request_id` único por intento, generado por cliente; `correlation_id` para agrupar intentos relacionados; deadline de transporte y parámetros específicos. En la propuesta gRPC, el deadline es metadata/contexto del transporte, no un campo del mensaje: máximo 30 s; default 10 s cuando el cliente no envía uno; el servidor rechaza/limita uno superior y registra expiración saneada. Expirar no demuestra que una llamada nativa haya terminado. El principal proviene del certificado validado, no de un campo suministrado. Para `GetOperationStatus`, `operation_id` identifica la operación ya existente, no esta consulta. Para futuras operaciones mutantes el cliente crea y persiste el `operation_id` antes del envío; no se necesita crearlo para cada lectura.

**En cada respuesta de aplicación:** versión efectiva, `request_id` y `correlation_id`, resultado, estado de sesión cuando sea conocido, timestamp de observación, warnings, cobertura y evidencia saneada cuando existan. Un dato no observado se representa explícitamente como desconocido/no disponible, no como falso, cero o lista vacía. Una lista vacía significa observación completa y exitosa de cero elementos dentro del alcance autorizado; si es parcial, indicarlo junto con su causa y continuación cuando corresponda. Cada método es `is_mutating=false`; `target_kind` describe el ámbito consultado y `simulation_only` informa la política efectiva verificada, no una afirmación del cliente sobre un target.

El schema Protobuf conceptual se encuentra en [`agent-v1.proto`](agent-v1.proto). `protoc` 36.1 aceptó la sintaxis y emitió descriptor local; no se generaron stubs ni se validó frente a implementación/runtime/interoperabilidad. Campos requeridos, límites, enums/versionado, precisión temporal, tipos de error, auth interceptor y compatibilidad permanecen sujetos a cierre de Fase 1.

Estados de resultado conceptuales: `OK` lectura completada; `REJECTED` no admitida por validación, autorización, estado o política; `FAILED` fallo conocido; `TIMEOUT` plazo vencido; `IN_PROGRESS` operación consultada aún no terminal; `UNKNOWN` resultado o estado no determinable. El estado de transporte y el resultado de aplicación son distintos: ante fallo de transporte puede no existir respuesta ni conocerse el resultado. No inferir éxito o fracaso a partir de una desconexión.

## Métodos iniciales

Todos requieren autenticación y permiso explícito por método y recurso. Los campos específicos son conceptuales, opcionales salvo indicación contraria y sujetos a disponibilidad comprobada. La devolución omite o redacta recursos y campos no autorizados; no revela su existencia por diferencias innecesarias de error.

| Método / ámbito | Entrada específica | Salida específica y límites de cobertura |
|---|---|---|
| `Health` / Agent | Ninguna | Disponibilidad del propio Agent y estado conocido; no implica que Siemens, licencia o simulación funcionen. También exige mTLS. |
| `EnvironmentPreflight` / entorno autorizado | Categorías de comprobación permitidas, sin comandos ni rutas arbitrarias | Comprobaciones observadas, estado `SUPPORTED`, `UNSUPPORTED` o `UNCONFIRMED`, fuente/evidencia saneada y timestamp. Red, aislamiento, versiones y licencias solo se informan si son comprobables y autorizados; no se presume aislamiento por una respuesta satisfactoria parcial. |
| `GetInstalledVersions` / inventario autorizado | Filtro de componentes permitido | Componentes y versiones/build observados, fuente y estado de confirmación; ausente o no detectable no significa no instalado. |
| `GetAgentCapabilities` / Agent | Ninguna | Versión de protocolo, métodos y permisos efectivos consultables, estado `AVAILABLE`, `UNAVAILABLE` o `UNCONFIRMED` por capacidad, restricciones y razón saneada. Es una declaración del Agent, no prueba de una API Siemens. |
| `GetTiaStatus` / procesos autorizados | Filtro por identificador opaco autorizado, si existe | Estado observado, identificadores permitidos y cobertura; no inicia ni selecciona procesos automáticamente. No se presupone que los detalles sean consultables. |
| `ListOpenProjects` / proyectos autorizados | Filtros permitidos, tamaño de página y cursor | Elementos observados con identificador opaco, metadatos autorizados y revisión si puede comprobarse; cursor siguiente, completitud y timestamp. No expone rutas sin permiso ni abre proyectos. |
| `ListPlcSimInstances` / instancias autorizadas | Filtros permitidos, tamaño de página y cursor | Identificadores opacos, estado y metadatos comprobables; identidad simulada solo cuando esté verificada, además de cursor, completitud y timestamp. La enumeración y cada campo dependen de la versión y API validadas; no se infiere identidad segura por el nombre. |
| `GetOperationStatus` / operación autorizada | `operation_id` obligatorio | Estado durable conocido, resultado/evidencia saneados y timestamps disponibles; `IN_PROGRESS` o `UNKNOWN` cuando corresponda. No cancela, reintenta ni reconcilia implícitamente. Si no existe o no es visible, responder sin filtrar existencia. |
| `GetLogs` / logs autorizados | Ventana temporal acotada, filtros permitidos, tamaño de página y cursor | Entradas redactadas, timestamps, severidad, correlación autorizada, cursor y cobertura/truncamiento. Nunca secretos, credenciales ni contenido sin autorización; no acepta rutas de archivo. |

Paginación propuesta: cursor opaco, limitado en tiempo y ligado al principal, método y filtros. Default `page_size=50`, máximo 100; ausencia de `page_size` usa default. Cada página debe reautorizarse. Si cambian los datos, no se promete snapshot consistente: indicarlo en `completeness` y `incomplete_reason_code`; cursor inválido o expirado produce rechazo sin revelar información. Evitar duplicados u omisiones requiere estrategia de snapshot aún por acordar. `GetLogs`: `since_utc` y `until_utc` se proporcionan ambos o ninguno; si ambos ausentes, ventana default últimos 15 min según reloj Agent; intervalo inicio inclusivo/fin exclusivo y máximo 24 h. Rango parcial, invertido o fuera de límite se rechaza.

## Estados, errores y recuperación

Estados de sesión del plan: `Disconnected`, `Preflight`, `Connected`, `ProjectAttached`, `SimulationReady`, `Busy`, `Recovering`, `Failed`. Son distintos del resultado de una llamada y no implican que todas las transiciones ya estén implementadas. Rechazar transiciones inválidas; ninguna lectura las corrige implícitamente. Deben especificarse precondiciones y transiciones por método antes de aprobar el esquema.

Un error de aplicación contiene clase/código estable, mensaje saneado, `request_id`, `correlation_id` y `retryable` solo cuando reintentar la misma lectura sea conocido como seguro. La versión proto no transporta detalles arbitrarios; solo códigos enum cerrados, razones/códigos estables y un mensaje saneado limitado. Clases propuestas: entrada inválida; versión incompatible; no autenticado; permiso denegado/recurso no visible; estado inválido; capacidad no confirmada/no soportada; límite excedido; deadline/cancelación; dependencia no disponible; fallo interno; conflicto de ID/hash; resultado desconocido. El mapeo exacto entre errores de transporte y aplicación queda abierto. No mostrar stacks, rutas sensibles ni secretos.

El journal futuro conserva `operation_id`, principal, target, hash de solicitud, aprobación, estado, timestamps, resultado/evidencia y generación. Para mutaciones: mismo ID y hash devuelve el estado existente, sin duplicar efecto; mismo ID con hash distinto se rechaza. Los estados de journal son `RECEIVED`, `AUTHORIZED`, `PREPARED`, `EFFECT_STARTED`, `VERIFYING`, `SUCCEEDED`, `SUCCEEDED_RECONCILED`, `FAILED`, `ABORTED_BEFORE_DISPATCH`, `UNKNOWN`; falta definir por método su terminalidad y reconciliación. Ante conexión perdida se consulta el ID ya conocido; nunca repetir mutaciones ciegamente. Tras reinicio, `UNKNOWN` mantiene bloqueado el recurso hasta reconciliación o intervención autorizada. No se promete exactly-once sobre Siemens.

## Tiempo, cancelación y concurrencia

El cliente suministra deadline; el Agent aplica además un máximo local y rechaza o acota plazos según la política aprobada. Expirar o cancelar una llamada no demuestra que haya terminado el trabajo ya iniciado ni una llamada nativa: detener el trabajo cooperativo cuando sea seguro, conservar evidencia y no liberar locks si persiste incertidumbre. No existe en esta superficie un RPC de cancelación de operaciones durables. Para mutaciones futuras se consulta el `operation_id`; no se supone que cancelar el transporte deshaga efectos.

Propuesta inicial conservadora **pendiente de aprobación y pruebas**, no capacidad observada:

| Límite | Valor propuesto |
|---|---:|
| Solicitud / respuesta serializada | 1 MiB / 4 MiB |
| Profundidad máxima de estructura | 16 niveles |
| Deadline por defecto / máximo | 10 s / 30 s |
| Elementos por página por defecto / máximo | 50 / 100 |
| Cursor: vigencia máxima / tamaño | 5 min / 1 KiB |
| Tamaño máximo de entrada de log tras redacción | 4 KiB |
| Lecturas activas por Agent / por principal | 1 / 1 |
| Solicitudes por principal | 60 por minuto |
| Identificadores y filtros de texto | 128 bytes por campo |

Se rechaza lo que supera límites antes de procesamiento costoso; no truncar silenciosamente. Propuesta de límites restantes: 1 MiB request total y 4 MiB response total incluyendo envelope; rutas no aplican a los RPC iniciales, pues no aceptan paths. Metadatos, filtros y logs quedan incluidos en el total, con un log entry máximo 4 KiB tras redacción. Una lectura activa por Agent y una por principal; cola de espera cero (rechazo de saturación). Una lectura serializada es la opción inicial: paralelismo solo tras demostrar seguridad de la API concreta. Para mutaciones futuras: una activa por proyecto y una de control por instancia, salvo seguridad expresamente demostrada; locks con propietario, heartbeat y generación. No transferir un recurso mientras una llamada anterior pueda seguir activa; fencing, reconciliación y liberación siguen §9. Los límites son propuestas para revisión y prueba, no capacidad medida.

## Seguridad, rutas y artefactos

Todos los RPC, incluido `Health`, requieren mTLS y autorización por principal, método y recurso, con denegación por defecto; no se adopta una excepción anónima. Cliente Linux valida identidad del servidor y Agent valida identidad del cliente. El perfil debe especificar provisión, almacenamiento, rotación, revocación y validación de certificados. La identidad mTLS no equivale a aprobación humana.

Agent escucha solo en interfaz privada y firewall limita acceso a IP del host Linux; validar topología, rutas y ausencia de acceso a redes industriales, además de egress restringido. No confiar solo en host-only. Aislamiento no demostrado bloquea operaciones futuras de deployment, RUN, escritura y escenarios.

Las rutas internas Windows se limitan a raíces allowlisted, con canonicalización y comprobación de contención antes de acceso; rechazar traversal y escapes mediante enlaces o puntos de reanálisis, y evitar carreras de sustitución. No aceptar paths arbitrarios desde los métodos iniciales. Exponer rutas solo si está autorizado y es necesario; preferir identificadores opacos. No hay shell genérico ni uploads arbitrarios. Los secretos permanecen en almacenamiento seguro local, nunca en logs ni respuestas.

Si en fases posteriores se reportan hashes o referencias de artefactos, deben incluir algoritmo, digest, tipo y alcance, y una referencia opaca autorizada; no implican upload ni verificación automática de revisión. Warning, evidencia y límites de cobertura deben distinguir datos observados de inferencias.

## Versionado y fuentes técnicas

El plan prevé protobuf o alternativa justificada antes de implementación; gRPC es aquí contexto de diseño, no selección cerrada de biblioteca o transporte. Si se adopta protobuf, la compatibilidad binaria no garantiza compatibilidad semántica: definir presencia explícita para distinguir desconocido de valor por defecto, reservar números retirados y probar clientes de versiones diferentes. Los campos desconocidos pueden perderse al convertir a JSON o copiar campo por campo; no basar autorización ni preservación de datos críticos en una suposición de round-trip. Versión incompatible se rechaza de forma segura; negociación y evolución concretas quedan abiertas.

La documentación de gRPC indica que al vencer el deadline se cancela la llamada en el servidor, pero la aplicación sigue siendo responsable de detener las actividades que haya iniciado; esto no acredita cancelación de una API externa. TLS puede autenticar servidor y cliente mediante certificados; la autorización por recurso es una obligación adicional de este diseño.

- Context7, documentación oficial protobuf: [evolución y campos desconocidos](https://github.com/protocolbuffers/protocolbuffers.github.io/blob/main/content/programming-guides/proto3.md).
- Context7, documentación oficial gRPC: [deadlines](https://github.com/grpc/grpc.io/blob/main/content/en/docs/guides/deadlines.md), [errores](https://github.com/grpc/grpc.io/blob/main/content/en/docs/guides/error.md) y [autenticación](https://github.com/grpc/grpc.io/blob/main/content/en/docs/guides/auth.md).

## OPEN QUESTIONS

1. ¿Formato, unicidad, retención y reglas de correlación de IDs, y alcance de consulta entre principales?
2. ¿Versión de esquema, negociación, presencia, compatibilidad y mapeo exacto de errores/transporte?
3. ¿Valores numéricos definitivos, colas, límites de metadatos y rutas, frecuencia y tratamiento de saturación?
4. ¿Matriz principal → método → recurso/campo, redacción, auditoría y política de no divulgación?
5. ¿Definición de estados/transiciones por método, consistencia de paginación y semántica de observación parcial?
6. ¿Qué datos de TIA y PLCSIM son realmente accesibles de forma read-only y segura en las versiones aprobadas, con fuentes Siemens y evidencia reproducible?
7. ¿Gestión de certificados, identidad esperada, revocación y recuperación ante indisponibilidad de la infraestructura?
8. ¿Diseño durable de journal, bloqueo/fencing, estados terminales, almacenamiento y pruebas de recuperación? ¿Qué lecturas pueden ser paralelas?
9. ¿Modelo de artefactos, hashes, rutas y verificaciones de identidad para fases futuras?

## Gates de aprobación

- **Fase 0:** inventario y evidencia de versiones, soporte, licencias, identidad VM, red, aislamiento y recuperación; aprobación antes de acceso funcional/integración Windows/Siemens. Un inventario SSH de Fase 0, si está explícitamente autorizado y no suspendido, es distinto del RPC funcional. El preflight actual registra Talk2m-eCatcher/ruta por defecto y detuvo nuevas consultas; este borrador no levanta esa suspensión ni autoriza más acceso remoto. Una investigación read-only no confirmada requiere autorización separada y nunca convierte la combinación en soportada.
- **Contrato Fase 1:** completar schemas/versionado, límites definitivos, permisos y precondiciones por método, modelo de identidad, threat model, matriz requisito → RPC → permiso → prueba → evidencia y revisión/aprobación explícita del propietario. Cerrar hallazgos aplicables; los diferidos bloquean la capacidad afectada.
- **Antes de Fase 2 o integración Siemens:** cumplir todos los entregables y gates aplicables de §10; las capacidades que requieran prueba en VM permanecen no confirmadas hasta un spike controlado autorizado.
- **Antes de cualquier mutación futura:** approval broker aislado del modelo a nivel de cuenta y ACL, digest canónico y pruebas, journal transaccional y fencing, matriz específica de backup/restore y reconciliación, identidad verificable del target y aislamiento demostrados. Si falta un eslabón, bloquear; este borrador no habilita ninguna mutación.
