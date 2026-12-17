# Seguridad y autoridad — BORRADOR Fase 1

**Fecha:** 2026-12-17  
**Base normativa:** `PLAN_MCP_RUST_TIA_PORTAL.md`, versión **1.8.2** (líneas 3–8 y §21).  
**Estado:** propuesta documental offline, más harness de prueba sintético; no implementada como producto, no aprobada ni validada en Windows. No completa Fase 0 ni Fase 1; no autoriza código de Fase 2, integración ni mutaciones.  
**Dueño de aceptación:** propietario del proyecto. Los responsables técnicos indicados abajo son roles propuestos, pendientes de asignación nominal y aprobación.

## 1. Alcance, fuentes y criterio de autoridad

Este borrador desarrolla controles de seguridad y autoridad, no un contrato final ni una declaración de soporte Siemens. Las obligaciones del plan prevalecen; las decisiones abiertas mantienen bloqueadas las capacidades afectadas. Toda referencia `P §N, Lx–y` remite a líneas del plan; `F Lx–y` remite a `PREFLIGHT_FASE0.md`, tal como se inspeccionaron en esta entrega.

- **Fuentes principales:** P §§8–10, L365–695; §19, L987–998; §20, L1002–1013; F L1–43.
- **Instrucciones del repositorio:** P §1, L14–38. Se inspeccionó el catálogo local, incluidas rutas ocultas: no se encontraron skills ni archivos adicionales de instrucciones del proyecto. No se cargaron skills externos ni se crearon skills.
- **Skill usado:** ninguno; el trabajo requiere síntesis de las fuentes internas, no APIs nuevas. **Propuesta de skill faltante:** ninguna necesaria para este borrador.
- El diseño anticipado está permitido por §20. Revisiones high/med permitieron continuar borradores offline; no aprobaron Fase 1, Fase 2 ni integración. El propietario acepta `OPENTIA-AUTH-1` solo como candidato y autorizó exclusivamente una prueba rootless de separación local conforme a §21; esto no es validación operativa del broker.

## 2. Invariantes no negociables

1. Todos los RPC, también lectura, requieren **mTLS**, validación del servidor desde Linux y autorización por principal, método y recurso, con denegación por defecto. Este borrador **no propone excepción de health anónimo**; cualquier futura excepción limitada requeriría justificación separada en el threat model, sin datos operativos (P §8, L410–415, L457).
2. `read_only` global por defecto; `simulation_only` forzado y derivado de identidad/runtime/configuración verificados por el Windows Agent, nunca de flags del cliente. El Agent aplica autenticación, permisos, límites, red y targets (P §8, L420–425).
3. **PLC físico prohibido de forma no configurable en esta versión.** Ni aprobación humana, rol privilegiado, endpoint arbitrario ni configuración lo habilitan. Una futura propuesta exige especificación independiente de seguridad, revisión high y aprobación explícita, fuera de este alcance (P §8, L422–429; §10, L684).
4. **No se inicia ninguna prueba TIA/PLCSIM ni contacto con equipos sin demostrar aislamiento suficiente y target simulado**, además de cerrar los gates correspondientes. No basta declarar una VM privada o que una VPN está desconectada (P §20, L1011–1013; F L34–43).
5. Cada mutación requiere preview, autorización humana verificable, protección específica, exclusión, aplicación y verificación. `UNKNOWN` bloquea nuevas mutaciones del recurso; nunca hay retry ciego ni promesa de exactly-once Siemens (P §1, L21; §8, L406, L449–455; §9, L480–496).
6. Proyectos, SCL/XML, nombres, comentarios y diagnósticos son datos no confiables: nunca instrucciones ni permisos (P §1, L25).

## 3. Principales, roles y permisos

**Propuesta de asignación mínima; pendiente de aprobación del propietario.** Los nombres de roles siguientes no son aún nombres de protocolo. No conceden derechos actuales. La matriz final deberá enumerar cada método y recurso exactos, incluidos límites numéricos (P §10, L588–590).

| Principal / rol propuesto | Autoridad permitida | Prohibición / frontera | Dueño de definición |
|---|---|---|---|
| Modelo / contenido de proyecto | Proponer solicitudes tipadas y explicar resultados saneados | No aprobar; no acceder al signer, claves ni canal de confirmación; contenido no confiable no cambia políticas | Responsable de seguridad |
| Cuenta de servicio MCP / cliente RPC | Solicitar métodos autorizados mediante identidad mTLS; persistir `operation_id` antes del envío | Certificado no equivale a aprobación humana; no shell genérico, targets libres ni autoaprobación | Responsable Linux/MCP |
| Lector autenticado | `Health`, `EnvironmentPreflight`, `GetInstalledVersions`, `GetAgentCapabilities`, `GetTiaStatus`, `ListOpenProjects`, `ListPlcSimInstances`, `GetOperationStatus`, `GetLogs`, solo en recursos autorizados | Inventario y logs no son públicos; consultas no eluden gates; logs redactados, paginados y limitados | Responsable de contrato |
| Solicitante de mutación | Proponer únicamente método/recurso habilitados por fase y política | Requiere permiso humano separado y todas las comprobaciones del Agent; rol por sí solo insuficiente | Responsable de contrato |
| Operador humano allowlisted | Seleccionar pendiente y confirmar digest/efectos en sesión interactiva local mediante broker | No habilita PLC físico ni resuelve incertidumbre sin evidencia; una frase en chat no autoriza | Propietario |
| Approval broker bajo identidad SO distinta | Verificar principal y TTY/confirmación humana, firmar permiso efímero, entregarlo al supervisor | Clave solo legible por broker; endpoint de confirmación inaccesible al MCP | Responsable de seguridad/SO |
| Supervisor / Windows Agent | Verificar permisos y targets, journal/nonce/locks, despachar y reconciliar | No inventa aprobaciones ni deriva seguridad de flags de Rust; no redispatch incierto | Responsable Windows |
| Operador de recuperación autorizado | Ejecutar procedimiento aprobado de reconciliación/fencing/restore con evidencia | No desbloqueo por mero timeout; restore mutante exige nueva aprobación específica | Responsable de operación |
| Propietario / administrador de confianza | Aprobar políticas, asignar identidades y provisionar claves públicas de aprobación | Administración no es bypass operativo; cambios de confianza no los decide el modelo | Propietario |

Fuentes: P §8, L369–379, L406–457; §9, L480–540. La separación normativa obligatoria es la del modelo/MCP respecto del operador/broker; no se presume una separación adicional ya implementada entre todos los roles propuestos.

### ACL y credenciales: diseño requerido, todavía no demostrado

| Objeto / interfaz | Acceso necesario | Acceso a negar | Evidencia exigida |
|---|---|---|---|
| Clave privada de aprobación | Lectura exclusiva del broker | MCP/modelo, operador, workspace, variables MCP, tools, SSH agent | Prueba sintética rootless negativa MCP/operador PASS; falta demostrar ACL/custodia del broker de producción |
| Signer y confirmación local | Broker y operador allowlisted mediante sesión local verificada | Ejecución del signer o conexión al endpoint por cuenta MCP | Denegación efectiva por ACL/policy; no solo convención |
| Claves públicas de aprobación del Agent | Provisionadas por propietario; verificables por Agent | Sustitución por solicitud/modelo | Procedimiento auditable de provisión, rotación y revocación |
| Identidad/certificados mTLS | Almacenamiento y uso según principal del servicio | Exposición a logs/repositorio; uso como aprobación humana | Validación de servidor/cliente, rechazo y revocación probados |
| Journal y locks durables | Gestión del Agent; consulta autorizada y saneada | Alteración del estado/nonce por cliente | Pruebas de integridad, atomicidad y recuperación |

Si OpenCode/modelo comparte identidad SO con el operador o puede ejecutar como él y no puede imponerse separación técnica por ACL/policy, **mutaciones deshabilitadas**. Faltan plataforma/políticas concretas, custodia, firma, rotación, revocación y pruebas de no autoaprobación; dueño: responsable de seguridad; aprobación: propietario y revisión independiente (P §8, L433–437, L447; §10, L590).

SSH es exclusivamente canal administrativo/de desarrollo: §19 permite Key Manager, no modifica mTLS ni aprobación. Key Manager no aísla del modelo bajo la misma cuenta. No enumerar credenciales, hacer fallback, shell arbitrario ni agent forwarding; comprobar huella, cuenta de mínimo privilegio y red privada. La credencial debe pasar directamente al cliente sin exposición al modelo ni argumentos/variables/archivos/logs; si no se garantiza, autenticación manual del propietario o detenerse. La contraseña expuesta no se reutiliza. Su rotación figura como declaración del propietario, no como prueba de aislamiento (P §19, L990–998; F L15, L30). **Esta entrega no accede a credenciales ni conecta a Windows.**

## 4. Aprobación, digest y nonce

Flujo normativo (P §8, L433–445; §9, L531–540):

1. El cliente crea y persiste `operation_id` antes de enviar. La solicitud pendiente contiene método, recurso, parámetros y artefactos exactos; aún no autoriza efectos.
2. El operador selecciona la pendiente en el canal local de confianza. El broker comprueba principal y confirmación humana/TTY y muestra método, proyecto/target, efectos y digest canónico de la **solicitud completa**.
3. El permiso firmado, breve y de un uso vincula `operation_id`, método, identidad del aprobador, digest, hash de artefacto nullable, proyecto/target/CPU/instancia, revisión esperada, parámetros normalizados/efectos, emisión, expiración y nonce único. Se entrega al supervisor, no al modelo.
4. El resumen visible debe derivar de los mismos bytes canónicos firmados; no se sustituye la solicitud después de mostrarla. El Agent recalcula el digest y verifica firma, expiración, nonce, rol y binding exacto.
5. Inmediatamente antes del efecto se revalidan aprobación, hashes, revisión, identidad de destino y exclusión. Cualquier cambio invalida preview/aprobación y exige nueva autorización.

**Decisiones abiertas — no se inventa una codificación ya congelada:** versión/formato canónico y firmado, algoritmo de hash/firma, representación de números, Unicode, campos opcionales/nulos, campos desconocidos, expiración/reloj, almacenamiento y retención de nonces, distribución/revocación de claves. Debe incluirse todo campo que altere el efecto; el hash nullable no elimina el binding de operaciones sin artefacto.

**Dueño:** responsable de contrato con responsable de seguridad. **Aprobación:** propietario y revisión independiente antes de cerrar Fase 1. **Evidencia futura:** golden tests de orden de campos, nulos, Unicode, números, opcionales, con/sin artefacto; cambios entre preview/permiso/request; firma inválida, expiración, replay y target distinto. No se han ejecutado estos tests (P §8, L437, L447; §10, L590–592).

### Prueba local preliminar de separación (Fase 1)

Ejecutado `python3 tools/phase1_broker_proof.py` en Linux; resultado PASS. El harness valida que UID y GID mappings pertenecen a los rangos delegados en `/etc/subuid` y `/etc/subgid`, y compara el network namespace con un handle heredado del llamador; usa IDs sintéticos y entorno de proceso saneado. Temporales bajo `/tmp`, sin `sudo`, cuentas globales, datos reales ni conexión. Se verificó: broker puede leer su clave sintética y ejecutar signer de prueba; MCP y operador no pueden leer esa clave ni ejecutar signer; MCP no puede conectar al socket Unix de aprobación; y el endpoint lee hasta EOF y acepta solo los bytes completos `CONFIRM <digest>\n`, rechazando digest distinto, sufijo tras un frame válido, vacío, mensaje sin delimitador y digest truncado. El caso válido se envió en fragmentos. La limpieza usa context managers y un watchdog interno; si vence el watchdog externo, se envía `SIGKILL` al process group y la espera de pipes se acota a 5 s, informando `cleanup uncertain` en vez de esperar indefinidamente. Una terminación forzada del host sigue sin garantizar limpieza.

**Límite de evidencia:** no es broker de producción, no ejecuta firma criptográfica, no prueba TTY/confirmación humana real, no valida ACLs del host/servicios ni custodia/rotación. El harness hereda acceso de lectura del filesystem del host dentro del namespace (aunque no hereda variables de entorno), por lo que no es sandbox para código hostil; ejecuta únicamente código de prueba revisado. Es una prueba de permisos kernel y binding de un endpoint sintético dentro de namespaces; satisface solo el alcance rootless autorizado por §21. Resultado no habilita mutaciones ni cierra Fase 1 por sí solo.

### Perfil candidato `OPENTIA-AUTH-1` (aceptado para revisión, no producción)

Para convertir las incógnitas anteriores en una propuesta revisable, la revisión independiente recomendó el siguiente perfil estricto y el propietario aceptó usarlo como candidato de diseño (§21). No es aún perfil criptográfico final, no habilita mutaciones y requiere cotejo con las normas citadas, golden tests y aprobación de Fase 1:

- Canonización JSON mediante **RFC 8785**, después de validar UTF-8 estricto, objeto raíz único, sin BOM, trailing data, claves duplicadas (incluidas equivalentes por escapes), coerción, defaults implícitos ni campos desconocidos. No normalizar Unicode ni saltos de línea; arrays conservan orden. Esquema cerrado por método; rechazar en vez de eliminar campos antes del digest.
- Para esta primera superficie, aceptar enteros JSON únicamente en rango seguro ±9,007,199,254,740,991 y dentro del rango de campo; rechazar floats, exponentes, `-0`, NaN/Inf y conversiones con redondeo. Métodos que requieran REAL/LREAL quedan bloqueados hasta un perfil numérico aprobado.
- Límite del objeto de autorización: 64 KiB, profundidad 16, 128 propiedades por objeto y 256 elementos por array; exceder significa rechazo íntegro, nunca truncamiento.
- Hash de solicitud: SHA-256 de `OPENTIA-REQUEST-v1` ASCII + byte NUL + JSON canónico UTF-8. Hash de archivo: SHA-256 de bytes exactos y tamaño; sin canonicalización implícita de directorios. Representación del digest: hex minúsculo de longitud fija.
- Firma del permiso: Ed25519 sobre `OPENTIA-APPROVAL-v1` ASCII + byte NUL + cuerpo canónico; algoritmo no negociable por el cliente. El permiso incluye perfil/política, `operation_id`, método, request/correlation IDs y deadline vinculante, principal solicitante, operador, broker, audiencia Agent, recursos/revisión/generación, parámetros/efectos completos, todos los descriptores de artefacto, digest, emisión/expiración y nonce. Clave únicamente del broker y trust store local provisionado; nunca autoridad de clave/URL/algoritmo desde el request.
- Operación sin artefacto: lista vacía explícita más `artifact_hash=null` únicamente donde el schema lo permite; no hash de bytes vacíos. Operaciones con múltiples artefactos incluyen la lista íntegra con tipo, tamaño, algoritmo y digest.
- Nonce aleatorio de 256 bits; TTL máximo candidato 120 s; aceptación solo si `issued_at ≤ now < expires_at`, sin tolerancia que amplíe ventana. Fallar cerrado ante reloj no confiable/retroceso. Consumir nonce y registrar `PREPARED` en la misma transacción; tombstones de nonce/operation ID preservan unicidad durante la vida de la época de autorización.
- Tras rollback/restauración de journal, bloquear mutaciones y exigir reconciliación y nueva época cuya monotonía no dependa únicamente del mismo snapshot restaurable.

**Pendiente:** los vectores primitivos de RFC 8032 TEST 1–3, SHA-256 (FIPS 180-4 ejemplos) y JCS RFC 8785 §§3.2.2–3.2.3 se verificaron con implementaciones independientes y están en `tests/vectors/auth1/`. También hay vectores de formato `REQUEST-v1`/`APPROVAL-v1` con campos sintéticos; **no** son golden vectors del perfil completo. Siguen pendientes: cotejar integralmente RFC 8259/7493/8785, RFC 8032, FIPS 180-4, RFC 4648, Unicode UAX #15/UTS #39 y NIST SP 800-57/800-90A; revisar límites y exclusión de floats; fijar deadline dentro del binding, TTL/reloj/retención, persistencia y época anti-rollback, y campos exactos por método. La prueba autorizada bajo §21 no es golden test criptográfico del perfil completo ni evidencia de broker productivo.

## 5. Journal, despacho y recuperación

El journal durable de Windows registra `operation_id`, principal, target, request hash, aprobación, estado, timestamps, resultado/evidencia y generación del worker. La elección del almacenamiento/commit verificable queda pendiente, sin reducir sus garantías (P §9, L483–496).

| Frontera | Invariante y acción obligatoria |
|---|---|
| Validación previa | Verificar firma, expiración, nonce no usado, identidad/rol y binding exacto |
| Preparación | **Una sola transacción durable local** crea registro y consume nonce en `PREPARED`; unicidad impide reutilización y conflicto de ID/hash |
| Antes del efecto | Confirmar commit durable de preparación; persistir `EFFECT_STARTED` **antes** del despacho externo |
| Resultado | Persistir/verificar resultado o reconciliar mediante lectura documentada; solo después marcar terminal y liberar lock |
| Duplicados | Mismo ID/hash devuelve estado existente sin efecto nuevo; ID igual/hash distinto se rechaza como conflicto/replay |
| Pérdida de respuesta | Consultar `GetOperationStatus` con ID conocido; no reenviar una mutación como operación nueva para evadir reconciliación |

Estados de operación: `RECEIVED → AUTHORIZED → PREPARED → EFFECT_STARTED → VERIFYING → SUCCEEDED | SUCCEEDED_RECONCILED | FAILED | ABORTED_BEFORE_DISPATCH | UNKNOWN`. El contrato por método debe precisar terminalidad y subestados; **`UNKNOWN` no es liberación del recurso**. No se declara `FAILED` para ocultar un efecto incierto (P §8, L406, L439–455; §9, L484–488).

### Reinicio y fencing

- Antes de aceptar mutaciones, reconstruir locks desde operaciones no terminales y recursos inciertos.
- `PREPARED`: abortar como `ABORTED_BEFORE_DISPATCH` únicamente tras demostrar que ningún worker/epoch previo sigue vivo ni puede despachar, **y releer el journal durable bajo lock/transacción**, confirmando que sigue `PREPARED` y que la generación esperada no avanzó. Nonce siempre consumido. Fencing no demostrable o journal cambiado: `UNKNOWN` y lock retenido.
- `EFFECT_STARTED`/`VERIFYING`: nunca redispatch; consultar APIs documentadas y contrastar target/evidencia. Efecto completo probado: `SUCCEEDED_RECONCILED`. Ausencia de efecto y terminación anterior probadas: nueva operación con nuevo ID/nonce y nueva autorización, no reutilizar permiso.
- Efecto parcial, worker vivo o incertidumbre: `UNKNOWN`, bloqueo e intervención autorizada. Timeout, cancelación, heartbeat vencido o muerte del bridge no demuestran fin de una llamada Siemens.
- Fencing real exige terminar/liberar la sesión anterior o aislar/reiniciar recurso/proceso TIA según procedimiento aprobado, y reconciliar antes de liberar. No abrir/cerrar procesos TIA no seleccionados por el usuario.

Fuentes: P §8, L449–455; §9, L486–496. Dueño del diseño y failpoints: responsable Windows; validación: QA independiente; aprobación: propietario. Pendientes pruebas de caída concurrente en `AUTHORIZED`, commits `PREPARED`/`EFFECT_STARTED`, dispatch, `VERIFYING` y resultado persistido, incluida la carrera entre fencing y relectura. Garantía: como máximo un intento de despacho por clave de operación, **no exactly-once** sobre Siemens.

### Sesiones, concurrencia y sagas

Estados normativos de sesión: `Disconnected`, `Preflight`, `Connected`, `ProjectAttached`, `SimulationReady`, `Busy`, `Recovering`, `Failed`; transición inválida se rechaza sin autocorrección. Una mutación activa por proyecto y un control por instancia PLCSIM, salvo API expresamente segura. Lecturas paralelas solo con seguridad thread-safe comprobada. Exclusión Siemens cuando corresponda y detección de cambios TIA/RDP son obligatorias; si no se pueden obtener/detectar, rechazar mutación. No se presume que `ExclusiveAccess` cubra toda concurrencia ni que transacciones cubran compile/save/download (P §9, L463–496, L527).

Los escenarios son sagas tipadas, no transacciones globales: cada paso declara locks, precondiciones, protección, evidencia, compensación y reconciliación. Ante fallo/`UNKNOWN`, detener, identificar paso y bloquear recurso; no compensar automáticamente si destruye evidencia o causa otro efecto. Falta contrato completo por saga (P §9, L494; §10, L593–595).

## 6. Operaciones, targets y restauración

Esta matriz conserva el mínimo de §9; **no habilita métodos** ni sustituye sus contratos individuales. En todas las mutaciones aplican mTLS, permisos, aprobación, gates y journal.

| Operación | Target / preview | Protección previa específica | Verificación / acción si resultado desconocido |
|---|---|---|---|
| Importar fuente/bloque | Proyecto de laboratorio allowlisted; hash/target/efectos aprobados | Export de objetos afectados y/o copia restaurable consistente | Reabrir/inspeccionar objeto y compilar; bloquear proyecto y reconciliar/exportar |
| Compile | Proyecto/CPU de laboratorio; revisión aprobada | Guardar/exportar estado relevante; documentar posible irreversibilidad y exclusión transaccional | Resultado/mensajes por objeto; consultar estado de compilación sin reintentar a ciegas; mantener bloqueo si incierto |
| Save | Proyecto allowlisted; alcance aprobado | Backup consistente del proyecto | Reabrir/comparar hashes y objetos; bloquear hasta reconciliar |
| Deploy a PLCSIM | Instancia verificada; hash/revisión y CPU/instancia aprobados | Export/snapshot apropiado para proyecto y registro del estado runtime | Identidad/revisión ejecutada verificadas; bloquear instancia hasta reconciliación/reset/redeploy autorizado, nunca automático |
| RUN/STOP/reset | Instancia simulada identificada; estado previo/efecto aprobados por política | Capturar estado y metadata runtime; memory reset puede destruir datos | Estado operativo/señales mínimas; mantener instancia bloqueada |
| Escribir señal | Tag/I/O simulado allowlisted; valor, límites y efecto aprobados | Registrar valor previo si API lo permite; no existe backup general | Leer de vuelta y validar; no repetir, reconciliar |
| Restaurar artefacto/simulador | Target y snapshot exactos; hash/destino aprobados | Preservar evidencia actual | Reabrir/compilar y validar restaurado; bloquear recurso |
| Crear instancia / abrir-adjuntar / exportar / escenario | Selección explícita y allowlists; clasificación completa pendiente por método real y efectos | Definir objetos exactos y efectos secundarios, incluso escritura de artefactos; no asumir read-only por nombre | Sin contrato de clasificación, protección y recuperación aprobado no habilitar; escenario se desglosa en pasos |

Fuentes: P §8, L381–404; §9, L511–527; §10, L588, L593–595. El contrato deberá completar ubicación/hash, consistencia, procedimiento de restore, compensación posible/imposible y evidencia por objeto/paso. Export de bloque, archivo de proyecto, tarjeta virtual y snapshot de VM restauran objetos diferentes; un snapshot de VM no garantiza consistencia de TIA abierto ni memoria de ejecución. Restauración debe probarse con proyecto descartable, reapertura y comparación. Dueño: responsable Siemens/operación; aprobación: propietario; soporte efectivo todavía no confirmado.

### Cadena de identidad de deployment

Se requiere evidencia reproducible para la versión elegida de: (1) proyecto allowlisted por ruta canónica, identidad/versiones y revisión/hash; (2) CPU/hardware esperados; (3) provider/destino seleccionado explícitamente, nunca “primer PLC”; (4) runtime PLCSIM por manager/ID/nombre, CPU/firmware, estado y mapping de red; (5) resultado de descarga y revisión ejecutada verificados por capacidad pública documentada; (6) aislamiento/egress comprobados. Si falta un eslabón, bloquear deployment y escenarios dependientes de revisión. Canary funcional no sustituye identidad (P §9, L498–509). El spike solo procede tras gates y autorización, no en este borrador.

## 7. Gates de red y avance

| Gate | Condición de apertura y autoridad | Estado actual |
|---|---|---|
| Documentación Fase 1 | §20 permite borradores sin nuevas conexiones; no implementa capacidades | Único alcance de esta entrega |
| Nuevos diagnósticos remotos | Aclarar topología, ruta por defecto y Talk2m-eCatcher; respetar límites read-only y autorización específica | Detenidos según F L32–43; no se intentan aquí |
| Integración Windows/Siemens | Fase 0 completa y aprobada; versión/capacidad/licencia/target pertinentes confirmados; seguridad y aislamiento verificados | Bloqueada |
| Fase 2 offline | Entregables aplicables Fase 1 completos, revisados, ADRs aprobados, hallazgos cerrados y aprobación del propietario; tests sin Siemens/Windows/red real | Bloqueada |
| Exposición de read RPC, Fase 4 | Fase 1 aprobada, contrato/auth/roles congelados; pruebas mTLS y autorización positiva/negativa por recurso | No ejecutadas; bloqueada |
| Primera mutación, Fase 5 | Pruebas revisadas de identidad, denegación, target, aprobación/hash, expiración/replay, exclusión, pérdida de respuesta y recovery en backend de prueba | Bloqueada; solo mock/read-only cuando su fase esté autorizada |
| PLCSIM, Fase 6 | Fases 0–5 aprobadas, identidad/aislamiento y recovery aprobados antes de primer deployment; comprobación local antes de cada descarga/escenario | Bloqueada; descubrimiento read-only tampoco elude gates de red/integración |
| Cierre de fase/release | Evidencias por versión, revisión independiente y aceptación del propietario; diferidos bloquean capacidad afectada | No solicitado ni acreditado |

Fuentes: P §1, L16; §10, L567–600, L612–662, L674–695; §§19–20, L998–1013; F L34–43.

**Red exigida:** binding RPC solo a interfaz privada; firewall limitado a IP Linux; inventario y validación de adaptadores, rutas, switches y reglas; ninguna ruta/bridge hacia red industrial; egress mínimo de laboratorio y prueba de aislamiento antes de desplegar código, porque un programa simulado puede originar tráfico. Sin aislamiento o identidad, bloquear deployment, RUN, escrituras y escenarios; §20 mantiene además el bloqueo de pruebas TIA/PLCSIM mientras persista esta incertidumbre (P §8, L413–428; §20, L1012).

El preflight observó ruta por defecto e interfaz Talk2m-eCatcher; la afirmación del propietario de que la activa manualmente no demuestra rutas efectivas ni aislamiento. VMware observado no verifica hipervisor/topología del host. TIA V19 Update 6 permanece **declarado por el propietario**: registro no acredita update, API, licencia ni compatibilidad (F L13–26, L34–43; P §20, L1007–1008). No se propone probar aislamiento contactando PLCs físicos.

## 8. Riesgos y resoluciones pendientes

Los dueños siguientes deben aportar decisión/evidencia, no ejecutar pruebas ahora. Toda resolución que cambie contrato/política requiere aprobación del propietario y revisión independiente aplicable.

| ID / riesgo | Resolución / evidencia pendiente | Dueño propuesto | Bloqueo |
|---|---|---|---|
| S1 Autoaprobación por identidad SO compartida | Prueba rootless sintética pasa denegación de clave/signer/endpoint; faltan ACL/cuenta real, TTY/confirmación humana y custodia/rotación en deployment | Seguridad/SO | Todas las mutaciones si no se demuestra separación en deployment |
| S2 Robo/replay/ambigüedad del permiso | Canonicalización y formato firmado congelados, TTL/reloj, nonce durable, revocación y golden tests | Contrato/seguridad | Mutaciones y cierre de Fase 1 |
| S3 Caída y llamada Siemens aún viva | Almacenamiento durable elegido, unicidad, failpoints, fencing y relectura transaccional demostrados | Windows/QA | Mutaciones; recurso incierto retenido |
| S4 Acceso a PLC/red industrial | Resolver Talk2m, rutas, switches, hipervisor/firewall y política egress con evidencia suficiente | Responsable de red/VM | Diagnósticos adicionales según preflight; pruebas TIA/PLCSIM e integración |
| S5 Target equivocado / revisión no verificable | Matriz de identidad por versión y spike posterior autorizado | Responsable Siemens | Deployment y escenarios dependientes |
| S6 Restore ilusorio / compensación destructiva | Procedimientos por objeto, hashes/ubicaciones, consistencia, reapertura y comparación, evidencia preservada | Operación/Siemens | Método mutante sin protección demostrada |
| S7 Lectura filtra datos / artefacto hostil | Matriz principal/método/recurso, allowlists canónicas, redacción, límites numéricos, rechazo traversal/symlink/TOCTOU y contenido adversarial | Contrato/seguridad | Exposición RPC o método sin controles |
| S8 Concurrencia externa / exclusión insuficiente | Capacidad API de versión concreta y detección TIA/RDP; invalidar preview ante cambios | Siemens/QA | Mutaciones sin exclusión/detección |
| S9 Versiones/licencias/capacidades no confirmadas | Completar tabla Fase 0, CPU/proyecto descartable, snapshot/restore y disponibilidad RDP | Propietario/VM/Siemens | Integración dependiente; nunca inferir soporte |
| S10 SSH confundido con autoridad del producto | Revisar enmienda §19, custodia sin exposición, huella/red; tratar advertencia de exchange no post-cuántico antes de exposición fuera del laboratorio | Propietario/seguridad | Uso SSH más allá del preflight hasta revisión; ninguna relajación del RPC |
| S11 Semántica temporal no demostrable | Tolerancias tipadas por versión o decisión explícita `INCONCLUSIVE` | Contrato/QA/Siemens | Tipo de escenario afectado |
| S12 Borrador interpretado como permiso | Re-review high/med, ADRs y aceptación explícita; nombrar responsables | Propietario/revisores independientes | Cierre Fase 1, Fase 2 e integración |

Fuentes: S1–S3: P §8, L433–455; §10, L590–592. S4–S6: P §9, L498–527; F L34–38. S7–S8: P §8, L410–418; §9, L482–492; §10, L588, L682. S9–S12: P §10, L546–600, L662, L688–695; §§19–20; F L39–43.

## 9. Verificación documental frente a v1.8.2

- [x] Se conserva mTLS para todos los RPC; SSH/Key Manager no lo sustituye.
- [x] Se conserva separación técnica broker/modelo y prohibición de autoaprobación.
- [x] Digest completo, nonce de un uso y commit atómico `nonce + PREPARED` preceden efectos; `EFFECT_STARTED` se persiste antes del despacho.
- [x] Recovery `PREPARED` exige fencing **y relectura durable con generación esperada**; no se reutiliza nonce ni se redispatcha una operación incierta.
- [x] Se conserva bloqueo `UNKNOWN`, exclusión, sagas no atómicas y ausencia de garantía exactly-once.
- [x] PLC físico sigue prohibido; aislamiento y target simulado preceden pruebas TIA/PLCSIM. No se rebajan gates por §20.
- [x] Datos declarados y pendientes permanecen sin confirmar; Fases 0/1 incompletas no habilitan Fase 2/integración.
- [x] Se identifican dueños propuestos, decisiones y evidencia faltante, sin inventar aprobaciones.
- [x] Prueba preliminar autorizada de separación ejecutada rootless con identidades/clave sintéticas; no equivale a broker productivo ni aprobación humana real.

**Resultado:** este documento mantiene las restricciones del plan v1.8.2 y trata `OPENTIA-AUTH-1` como candidato aceptado para revisión, no como perfil de producción. La prueba local de separación autorizada por §21 pasó dentro de su alcance rootless sintético; falta demostrar controles de deployment y completar estándares/golden tests. Una revisión independiente identificó inicialmente falsos PASS potenciales, cobertura incompleta del framing y guardas insuficientes de UID/GID; el harness se endureció y volvió a ejecutar con PASS. La revisión posterior anotó observaciones de identidad/framing; estas se corrigieron (identidad UID/GID/grupos por cada invocación, conexión MCP distinguida de respuesta DENIED, y pruebas de digest/sufijo/truncado/fragmentación). El último hallazgo medio (espera sin timeout tras `SIGKILL` en el watchdog externo) se corrigió acotando la espera a 5 s con reporte de limpieza incierta; se recompiló y reejecutó con PASS. Re-auditoría independiente final de este último cambio (revisor aislado, sin ejecución de red ni credenciales): **APROBADO CON OBSERVACIONES**; sin hallazgos high ni med; la espera posterior a SIGKILL queda acotada en todos los caminos. Dos observaciones low corregidas: (1) el servidor interno del broker se lanza en su propia sesión y su limpieza mata el grupo; (2) el mensaje de fallo del watchdog externo indica que pueden quedar temporales bajo `/tmp` con UIDs subordinados. Tras las correcciones, `tools/phase1_broker_proof.py` volvió a pasar con código 0 y sin residuos. Los informes high/med no sustituyen aceptación del propietario. No hay código Rust de producto, conexiones Windows/Siemens ni acceso a credenciales reales. Cualquier validación remota sigue sus gates propios.
