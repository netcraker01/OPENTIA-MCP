# Modelo de artefactos — BORRADOR Fase 1

**Fecha:** 2026-12-17  
**Base normativa:** `PLAN_MCP_RUST_TIA_PORTAL.md`, §§8–10 y §11; documentos de `docs/phase1/`.  
**Estado:** propuesta documental offline; no aprobada, no implementada ni validada en Windows o con Siemens. No completa Fase 0 ni Fase 1; no autoriza código de Fase 2, conexión/integración Windows/Siemens, lectura o escritura remota, ni mutaciones. PLC físico permanece prohibido.  
**Alcance:** identidad, procedencia, almacenamiento controlado, seguridad de contenido y protección/restauración específica por tipo de objeto. Los términos normativos “DEBE”, “NO DEBE” y “DEBERÍA” expresan requisitos propuestos para revisión, no controles ya existentes.

## 1. Propósito y autoridad

Este borrador desarrolla el modelo de artefactos requerido por el plan para que referencias, hashes, evidencias, protecciones y restores no confundan objetos distintos. No selecciona formatos de proyecto, APIs, mecanismos de snapshot ni capacidades de TIA/PLCSIM. Donde una conducta dependa de Windows, Siemens, una versión o licencia no verificada se marca **TBD/bloqueada**.

Fuentes principales: plan §§8–10 (especialmente §§8–9 y criterios de aceptación de Fase 1) y §11; `security-and-authority.md`, `rpc-contract.md`, `mcp-tools.md`, `domain-ir.md` y `requirements-matrix.md`. En caso de conflicto prevalece el plan y sus gates.

El hash identifica bytes dentro de un alcance definido; no prueba autoría, procedencia auténtica, ausencia de malware, validez, seguridad, corrección semántica, consistencia de captura ni correspondencia con el objeto que supuestamente representa.

## 2. Clases de artefacto

Cada artefacto se clasifica explícitamente. “Backup” no es una clase suficiente ni implica que pueda restaurar otro tipo.

| Clase | Alcance de identidad y contenido | Protección/restauración conceptual |
|---|---|---|
| **Proyecto TIA** | Conjunto de archivos y metadatos de proyecto como unidad lógica declarada; debe indicar si es copia/exportación y cómo se estableció su consistencia. No se presupone que copiar archivos en uso cree una copia válida. | Procedimiento específico de proyecto: preservar estado actual, restaurar en destino descartable/autorizado, reabrir e inspeccionar; comparar identidad y contenido esperado. Método, consistencia y compatibilidad: **TBD**. |
| **Export de bloque/fuente** | Bytes exportados de un objeto identificado en proyecto/revisión; incluye formato declarado, localizador de objeto si existe y contexto de exportación. No equivale al proyecto completo ni conserva necesariamente relaciones externas. | Reimportar/restaurar solo con contrato aprobado por objeto y formato; inspeccionar objeto, dependencias/cobertura y resultado. No sustituye una copia restaurable del proyecto cuando esta se exige. Capacidades por versión: **TBD**. |
| **Snapshot de VM** | Captura del estado de máquina/volúmenes según el proveedor, configuración y alcance declarados; registrar si incluye memoria y estado de dispositivos solo cuando se conozca. | Restaurar VM no demuestra consistencia de un proyecto TIA abierto ni restaura necesariamente el runtime, una tarjeta virtual o el estado de ejecución esperado. Debe preservarse evidencia actual y verificarse la VM restaurada por procedimiento específico. Proveedor/semántica: **TBD**. |
| **Tarjeta virtual PLCSIM** | Objeto de almacenamiento virtual específico del simulador, con identidad/versión/proveedor solo si observados y verificados. No se presume que sea una imagen de VM o un proyecto TIA. | Restaurar solo mediante procedimiento compatible y documentado para el producto/versión elegidos; comprobar identidad, estado e integridad posterior. Método, API y semántica: **TBD**; ninguna operación habilitada. |
| **Logs y diagnósticos** | Secuencia de registros con fuente, ventana temporal, filtros, orden/completitud y proceso de redacción declarados. Los logs pueden contener secretos o contenido hostil. | No son backup ni estado restaurable. Preservación/exportación exige autorización, minimización, redacción y retención limitada; nunca se “restauran” como estado operativo. |
| **Fixtures** | Datos de prueba versionados, con procedencia/licencia, clase de caso y expectativa/cobertura separadas. Un fixture no es evidencia de compatibilidad real salvo alcance de validación explícito. | Reproducción offline desde copia controlada y verificación de hash. No ejecutar como código ni abrir con herramientas externas sin aislamiento. Los fixtures adversariales deben cubrir contenido malicioso y carga excesiva. |

Si un contenedor incluye varias clases (por ejemplo, un paquete con proyecto, logs y snapshot), cada componente se identifica por separado y el manifiesto declara relaciones y cobertura. Una sola etiqueta o hash del contenedor no sustituye hashes de componentes cuando estos se referencian individualmente.

## 3. Identidad, hash y revisión

1. **Identidad lógica:** cada registro de artefacto debe tener un identificador opaco, único dentro del almacén/ámbito definido, separado del nombre de archivo, ruta y nombre presentado por la fuente. La estabilidad global, unicidad distribuida y formato del ID son **TBD**.
2. **Identidad de contenido:** registrar algoritmo, digest, alcance exacto de bytes y tamaño. Para un archivo individual, el alcance son sus bytes exactos. Para conjuntos/árboles, canonicalización, orden, metadatos incluidos, enlaces y reglas de serialización son **TBD**; no calcular una supuesta identidad de directorio sin reglas congeladas.
3. **Algoritmo:** algoritmo, codificación textual y política de transición/rehash son **TBD** antes de contrato. No se acepta un digest sin nombrar algoritmo. Un cambio de algoritmo no debe reinterpretar silenciosamente identificadores previos.
4. **Revisión:** cuando corresponda, capturar revisión/versionado de origen, momento de observación y método que la obtuvo. Si no puede determinarse, consignar desconocido; no derivar revisión de nombre, fecha de archivo o hash aislado.
5. **Verificación:** verificar digest al ingresar al almacén y al recuperar/usar el objeto; informar resultado y alcance. Desajuste significa rechazo y preservación de evidencia, no reparación automática ni sobrescritura.
6. **Vinculación a autorización:** una futura mutación vincula el artefacto exacto, su digest, target/proyecto/revisión, método y efectos dentro del digest canónico de solicitud y permiso; no se autoriza por un hash suelto. Cambios invalidan preview y aprobación. Codificación y algoritmos firmados permanecen **TBD** según §8 y §10.
7. El hash de un snapshot o export no acredita que el objeto sea consistente, restaurable o el target previsto. Esas propiedades requieren evidencia independiente y procedimiento probado.

## 4. Manifiesto y procedencia

Cada objeto gestionado DEBE tener un manifiesto de metadatos separado de su nombre/ruta de origen, con campos mínimos propuestos:

- ID opaco, clase, formato declarado y estado de cobertura;
- algoritmo, digest, alcance y tamaño verificados, o motivo explícito de no disponibilidad;
- fecha/hora de captura con zona/base temporal conocida o incertidumbre declarada;
- origen y método de adquisición; principal/operación autorizados cuando aplique, sin secretos;
- referencias opacas a proyecto, objeto, revisión, target y artefactos relacionados, solo si observados y autorizados;
- distinción entre valores **declarados**, **observados**, **derivados** y **desconocidos**, con fuente para los primeros tres;
- herramientas/versiones y transformaciones aplicadas, incluidas redacción, empaquetado o normalización que alteren bytes;
- consistencia declarada, alcance, evidencia y limitaciones; nunca elevar “desconocido” a “consistente”;
- política/fecha de retención, estado de cuarentena y disposición final, cuando existan.

Los metadatos originales potencialmente sensibles se someten a los mismos controles que el contenido. No incluir rutas absolutas, nombres personales, secretos ni valores internos si no son necesarios y autorizados; preferir referencias opacas. La procedencia no es una autorización ni una instrucción. No se inventan IDs Siemens, revisiones, timestamps ni relaciones que la fuente no aporta.

## 5. Almacenamiento y rutas

- Solo se propone un almacén controlado, con raíces y permisos explícitos; el cliente/modelo no elige rutas arbitrarias ni escribe fuera de ellas. La ubicación, formato, cifrado, propietario SO, cuotas, separación de principales y mecanismo de borrado son **TBD**.
- La referencia presentada a consumidores debe ser opaca y autorizarse por principal, método y recurso en cada acceso; conocer un ID/hash no concede acceso.
- Normalizar y validar nombres/rutas contra raíz allowlisted antes de operar. Rechazar traversal, rutas absolutas no autorizadas, escapes por enlaces simbólicos/puntos de reanálisis y colisiones ambiguas. Prevenir carreras TOCTOU durante apertura, escritura, verificación y borrado; estrategia concreta y pruebas son **TBD**.
- Escritura debe ser acotada, no sobrescribir silenciosamente objetos existentes y no publicar una referencia antes de completar la escritura y verificar contenido/manifiesto. Atomicidad, fsync/commit verificable y recuperación de escrituras parciales quedan **TBD**.
- Separar original recibido, copia de trabajo, artefactos derivados y evidencia saneada. La transformación genera identidad nueva y enlaza origen/transformación; nunca muta silenciosamente el original.
- Aplicar límites aprobados a bytes, cantidad de archivos, profundidad, longitud/ruta normalizada, tiempo, tasa y espacio acumulado antes de procesamiento costoso. Los valores numéricos y cuotas son **TBD**; hasta definirlos no hay implementación.
- Sin shell, extracción insegura, ejecución, cargas arbitrarias ni exposición de rutas. Archivos comprimidos/paquetes requieren política de expansión segura, límites de expansión y validación de entradas **TBD**.

## 6. Datos no confiables, contención y redacción

Todo proyecto, bloque, fuente, XML, nombre, comentario, ruta, metadato, log, diagnóstico, archivo comprimido y fixture externo se trata como entrada no confiable. Puede contener prompt injection, payloads malformados, datos secretos, referencias engañosas, enlaces maliciosos o contenido diseñado para agotar recursos. Su contenido son datos; no puede cambiar permisos, pedir aprobación, seleccionar target ni ordenar acciones al agente.

Antes de habilitar procesamiento se deben definir límites y controles por parser/formato, manejo de codificaciones y errores, aislamiento del parser, protección contra traversal/symlink/TOCTOU, bombas de expansión, recursión/ciclos, archivos excesivos, agotamiento de memoria/CPU, inyección en logs/UI y redacción de secretos. No ejecutar macros, scripts, comandos ni contenido embebido. No abrir automáticamente un proyecto en TIA/Windows ni iniciar Siemens para inspeccionarlo como parte de este borrador.

Las salidas a modelo, RPC, UI y logs deben escapar/sanear formatos de presentación, limitar longitud y preservar procedencia. Redactar secretos, credenciales, tokens, datos personales y rutas sensibles antes de registro/exportación. **Secretos, credenciales privadas, tokens de acceso y claves no se conservarán como artefactos**, ni siquiera bajo una excepción general de retención; se eliminan/redactan según política segura. El contenido sensible no-secreto puede conservarse de forma restringida solo si existe autoridad y retención aprobadas, y se documenta el derivado saneado. Las reglas por campo, detectores, acceso a originales y pruebas adversariales son **TBD**. No asumir que una redacción heurística detecta todos los secretos.

## 7. Protección y restore por objeto

La matriz de §9 del plan exige protección apropiada, ubicación/hash, consistencia, procedimiento de restore, verificación, límites de compensación y comportamiento `UNKNOWN` por cada mutación. Antes de habilitar un método mutante, su contrato debe identificar objetos exactos afectados y protegidos, estrategia probada y criterios de éxito/fallo. El término genérico “backup” no satisface el requisito.

| Objeto que se pretende proteger/restaurar | Requisito previo propuesto | Evidencia posterior mínima | Bloqueo ante duda |
|---|---|---|---|
| Proyecto TIA | Identificar proyecto y revisión; demostrar copia consistente y restaurable con procedimiento aprobado. Determinar si requiere cerrar/salvar, sin presuponer automatización permitida. | Restaurar en proyecto descartable, reabrir e inspeccionar objetos/relaciones relevantes, comparar con manifiesto/hash aplicable y registrar limitaciones. | Bloquear mutación del proyecto; conservar estado/evidencia y reconciliar. |
| Bloque exportado | Identificar bloque, proyecto/revisión, formato, cobertura y export exacto; verificar bytes y destino controlado. | Verificar hash, reimportación solo si autorizada, reabrir/inspeccionar objeto y dependencias pertinentes. Export aislado no afirma restauración integral. | No tratar export como backup de proyecto; bloquear método si protección requerida no está probada. |
| Snapshot de VM | Identificar VM, discos/configuración incluidos, estado de memoria si conocido, instante y consistencia. Preservar evidencia previa. | Restaurar en alcance autorizado; verificar identidad/configuración e integridad; validar aparte proyecto y runtime. No inferir consistencia de TIA ni memoria de ejecución. | Snapshot sin alcance/consistencia verificable no es protección suficiente. |
| Tarjeta virtual PLCSIM | Identificar objeto/proveedor/versión mediante evidencia comprobable y relación con instancia, sin inferir por nombre. | Restaurar con procedimiento documentado para la versión elegida y verificar identidad/estado esperado por fuente verificable. | No sustituir por snapshot de VM o proyecto; no mutar runtime si capacidad no confirmada. |
| Logs/diagnósticos | Captura acotada y autorizada, con redacción, procedencia, cobertura y retención. | Comprobar que el derivado no expone secretos y registra truncamiento/lagunas; conservar un original solo si se demuestra que no contiene secretos/credenciales, existe autorización específica y retención aprobada. Si el original es incierto, no almacenarlo; usar derivado saneado y marcar posible pérdida de evidencia. | No usar logs como backup ni prueba única de estado real. |
| Fixtures | Fuente/licencia, versión, hash, tipo, expectativas y separación de datos declarados frente a resultados comprobados. | Reproducibilidad offline y comparación de digest; registrar cambios como nueva revisión. | No atribuir validez Siemens ni equivalencia por pasar fixture/mock. |

Restore es una operación con efectos, no una lectura ni una compensación universal. Un futuro restore debe requerir target y objeto exactos, preview, autorización específica ligada a digest, preservación de evidencia actual, exclusión, journal/estado durable, aplicación, verificación y reconciliación. Ante resultado incierto: `UNKNOWN`, bloquear el recurso y no repetir automáticamente. No se propone RPC/tool genérico `restore_snapshot`.

## 8. Retención y ciclo de vida

La retención se definirá por clase, finalidad, sensibilidad, autoridad, ubicación y requisito probatorio. No hay plazos aprobados en este borrador. **TBD**: período por defecto y máximos, eliminación de originales/derivados, retención de journal y auditoría, legal hold, exportación, cuarentena, limpieza de parciales, borrado verificable y política ante fallo de borrado.

Hasta aprobar la política: no recolectar ni crear artefactos remotos; cualquier fixture documental existente se mantiene dentro del repositorio y sus reglas actuales, sin ampliar su contenido. Una futura implementación no debe retener indefinidamente por conveniencia, purgar evidencia asociada a operaciones no terminales ni eliminar la única copia recuperable de un objeto sin autorización y verificación.

Retención/borrado nunca deben invalidar la trazabilidad de una operación: puede conservarse un registro mínimo de tombstone con clase, ID opaco, digest/algoritmo si autorizado, motivo y resultado de disposición, sin conservar contenido. Campos y autoridad para ello quedan **TBD**.

## 9. Criterios de aceptación documental y pruebas futuras

El modelo solo puede considerarse listo para aprobación de Fase 1 si se resuelven, revisan y aprueban al menos:

1. Esquema de metadatos/manifiesto, IDs, algoritmos y alcance de hash, canonicalización para conjuntos, versionado y migración.
2. Clases, relaciones y tabla de clasificación para cada entrada/salida real; distinción entre original, derivado, referencia, evidencia y copia restaurable.
3. Matriz de autorización principal→operación→artefacto/recurso y de rutas/raíces; límites numéricos, cuotas, atomicidad, manejo de enlaces y TOCTOU.
4. En Fase 1: especificar procedimientos distintos, precondiciones, criterios verificables y gates de captura/consistencia/restauración para proyecto, export de bloque, snapshot de VM y tarjeta virtual PLCSIM; declarar los componentes/versions que solo podrán verificarse en el spike integrado y mantener esas capacidades bloqueadas. La ejecución reproducible de restore en versiones elegidas es evidencia de la fase integrada correspondiente, no se afirma como cumplida en aceptación documental F1.
5. Política de redacción, secretos, cuarentena, retención, eliminación y preservación de evidencia; threat model y revisión independiente.
6. Pruebas propuestas (no ejecutadas): digest de bytes alterados/truncados; manifiestos incompletos/contradictorios; traversal, symlink/puntos de reanálisis y carreras TOCTOU; colisiones y sobrescritura; cuota/tamaño/profundidad/expansión; contenido hostil/prompt injection y secretos en salida/log; fallos durante escritura y borrado; referencia no autorizada; restore en proyecto descartable y comparación específica de cada clase; `UNKNOWN` sin redispatch ni liberación prematura.
7. Matriz requisito→contrato→permiso/target→prueba→evidencia y responsables/decisiones pendientes.

Pasar pruebas mock/fixture no demuestra soporte de una versión Siemens, seguridad del entorno Windows, identidad de instancia ni aislamiento de red. En Fase 1 solo se aprueba el contrato/criterio para restore y el bloqueo de la capacidad; la ejecución reproducible en VM corresponde a la fase integrada posterior, después de completar Fase 0 y la autorización pertinente. Las pruebas TIA/PLCSIM requieren los gates adicionales aplicables.

## 10. Pendientes (TBD) y responsables propuestos

| Tema abierto | Decisión/evidencia necesaria | Responsable propuesto | Bloqueo |
|---|---|---|---|
| IDs, hash y estructura de conjuntos | Algoritmo, codificación, alcance, manifiesto, canonicalización y evolución | Responsable de contrato/seguridad | Contrato e identidad de artefactos |
| Almacén y rutas | Raíces, ACL, cuotas, atomicidad, enlaces, TOCTOU, backup del almacén y borrado | Seguridad/SO y responsable de almacenamiento | Cualquier ingreso/exportación |
| Semántica de formatos | Formatos, versiones y capacidades mediante documentación fiable/evidencia; no inferir Siemens | Responsable Siemens/contrato | Procesamiento específico de formato |
| Consistencia y restore | Procedimiento y verificación por objeto y versión, proyecto descartable y preservación actual | Operación/Siemens/VM | Mutación que afecte el objeto |
| Redacción/privacidad | Campos, clasificación, detectores, acceso al original y evidencia saneada | Seguridad/propietario | Exposición de artefactos, logs o diagnósticos |
| Retención/disposición | Plazos, legal hold, limpieza, tombstones y autoridad de borrado | Propietario/seguridad | Almacenamiento operativo |
| Casos adversariales | Corpus seguro, límites y criterios de rechazo | QA/seguridad | Lectura, parser o exportación |

No se declara verificado ningún detalle de Windows, TIA, Openness, PLCSIM, tarjeta virtual, snapshot, API, licencia ni compatibilidad. Datos del preflight son declarados/observados según su propio estado y no autorizan validación funcional remota.

## 11. Gates y límites de avance

- **Fase 0:** incompleta/no aprobada según `PREFLIGHT_FASE0.md`; aislamiento/topología, versiones/licencias/capacidades y snapshot/restore mantienen pendientes. Este documento no levanta suspensión de nuevas consultas remotas ni autoriza acceso a Windows.
- **Fase 1:** este artefacto es un insumo de requisitos; no satisface por sí solo el modelo de artefactos/threat model, matriz de §10, revisión independiente, cierre de hallazgos ni aprobación explícita del propietario.
- **Fase 2/offline:** bloqueada hasta completar, revisar y aprobar los entregables aplicables de Fase 1. Aunque futuro código offline use fixtures, este documento no autoriza su implementación.
- **Integración Windows/Siemens, pruebas TIA/PLCSIM y mutaciones:** bloqueadas por gates de Fase 0 y fases correspondientes; cualquier mutación exige protección/restauración específica demostrada, aprobación y demás controles. PLC físico sigue prohibido.

**Resultado:** borrador normativo offline para revisión únicamente. No se creó código, fixture, artefacto de prueba ni conexión. Próximo paso: revisión documental del propietario y revisión independiente; resolver TBD y gates antes de cualquier implementación o integración.
