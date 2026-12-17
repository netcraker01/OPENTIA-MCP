# IR de dominio PLC — borrador conceptual de Fase 1

**Estado:** borrador para revisión, no contrato aprobado, esquema ejecutable ni implementación. Fuente normativa del proyecto: [plan maestro](../../PLAN_MCP_RUST_TIA_PORTAL.md), §6 y §10, Fases 1, 2 y 7. La preparación documental no cierra Fase 0 ni autoriza integración, conexión a Windows o cambios contra Siemens. Fase 2 no se inicia hasta superar el gate de Fase 1 (§10).

## Propósito y límites

La representación intermedia (IR) describe programas PLC y sus relaciones de forma tipada, versionada y **agnóstica de Siemens**: los conceptos comunes pertenecen al dominio; los detalles de un formato o backend pertenecen a adaptadores y evidencia asociados, no se presuponen universales. Los nombres OB, FB, FC, DB y UDT identifican categorías de origen que han de conservarse sin imponer que todos los entornos tengan las mismas categorías o semántica. La presencia de una entidad en este documento no implica que se pueda interpretar, traducir ni ejecutar.

La primera dirección prevista es LAD/FBD → IR → SCL, limitada a un subconjunto aprobado; SCL → LAD queda fuera del MVP salvo aprobación y especificación explícita. El plan contempla entrada XML/LAD/FBD o SCL en el pipeline general, pero este borrador no promete un parser SCL ni una traducción inversa. No se afirma equivalencia semántica, compatibilidad de versiones ni round-trip; compilar por sí solo no demuestra equivalencia (§6; §10, Fase 7).

## Identidad y versionado

- Cada conjunto de IR declara su versión de modelo y el alcance de su interpretación. Su identificación debe permitir distinguir revisiones del modelo de las versiones del formato de origen, del proyecto y del destino.
- Cada entidad y relación referenciable tiene identidad dentro de un conjunto de IR; los enlaces deben resolver inequívocamente dentro del alcance declarado. La estabilidad entre reimportaciones y la identidad canónica quedan **TBD**; no se infieren de nombres ni de posiciones.
- El origen registra formato, versión declarada o detectada y artefacto/revisión cuando se conozcan; el destino registra backend, formato y versión objetivo cuando estén definidos. Valores desconocidos se conservan como desconocidos, no como valores por defecto.
- La política de evolución, migraciones, compatibilidad entre versiones de IR y tratamiento de campos o variantes desconocidos queda **TBD**. Una versión o significado no interpretables bloquean cualquier generación ejecutable afectada.

## Entidades y relaciones conceptuales

| Entidad | Contenido y relaciones previstas |
|---|---|
| Proyecto | Agrupa dispositivos/CPU, bloques, tipos, tags y metadatos; identifica revisión y objetivo cuando se conozcan. |
| Dispositivo/CPU y objetivo | Pertenece a un proyecto y se vincula a los elementos relevantes y a una versión objetivo declarada, sin inferir capacidades reales. |
| Bloque | Unidad identificada con categoría de origen, por ejemplo OB, FB, FC, DB o UDT; contiene o referencia interfaz, datos, networks y dependencias según corresponda. La clasificación y semántica exactas son **TBD** por categoría y origen. |
| Interfaz y declaración | Entradas, salidas, datos o parámetros declarados se relacionan con su propietario y tipo; dirección, ámbito y valores iniciales se registran solo cuando estén definidos. |
| Tipo | Primitivo, array, estructura o referencia; puede componerse de otros tipos. Límites, representación, alias, ciclos y reglas de resolución requieren especificación. |
| Tag, símbolo y dirección | Vincula un nombre simbólico, tipo, ámbito y, si existe, dirección declarada; no se presume correspondencia inequívoca ni acceso autorizado a un dispositivo. |
| Network | Pertenece a un bloque y agrupa elementos lógicos y conexiones; conserva orden y ámbito cuando sean relevantes y conocidos. |
| Elemento lógico y conexión | Contactos, bobinas, ramas y conexiones forman un grafo dentro de una network; los extremos y puertos se identifican explícitamente. Orden de evaluación, negación y efectos no se deducen solo del dibujo. |
| Instrucción e instancia | Una instrucción tiene operación, parámetros y, cuando proceda, EN/ENO y vínculo a estado de instancia. Su identidad, tipos, efectos y comportamiento deben estar definidos antes de generar código. |
| Anotación, dependencia y diagnóstico | Títulos y comentarios se asocian a sus propietarios; dependencias enlazan entidades o indican resolución pendiente. Diagnósticos identifican fase, gravedad, elemento y origen cuando se conozcan. |
| Capacidad y limitación | Asocia backend, versiones, constructo y operación con un estado sustentado por evidencia; puede identificar constructos no soportados o no confirmados y sus consecuencias. |

Las referencias sin resolver, tipos incompatibles, conexiones ambiguas y efectos desconocidos no deben convertirse silenciosamente en relaciones válidas. Las reglas precisas de integridad, tipado, alcance, orden y ciclos quedan pendientes de revisión.

## Propuesta de IR mínima `plc-ir/1`

La siguiente forma cierra el **contenedor y los tipos de datos conceptuales**, pero no aprueba un parser, subset de instrucciones ni generador:

| Objeto | Campos requeridos | Campos opcionales / invariantes |
|---|---|---|
| `IrDocument` | `model_version`, `source`, `elements`, `relationships`, `diagnostics`, `coverage` | `target_profile` solo si fue seleccionado explícitamente; ninguna capacidad se deduce de su ausencia |
| `SourceInfo` | `format`, `content_digest`, `digest_algorithm`, `byte_length`, `provenance_state` | `declared_version`, `observed_version`, `source_revision`; cada valor declara si es declarado, observado o desconocido |
| `Element` | `id`, `kind`, `attributes` cerrados por variante | `source_locations[]`; IDs únicos dentro del documento y no estables entre imports salvo mapping explícito |
| `Relationship` | `id`, `kind`, `from_id`, `to_id` | `source_locations[]`; endpoints deben resolver o producir diagnóstico, nunca edge implícito |
| `SourceLocation` | `source_id`, rango half-open de bytes UTF-8 `[start,end)` | Línea/columna solo como derivado calculado y con convención declarada; no reemplaza el rango byte |
| `Diagnostic` | `code`, `severity`, `message`, `status` | `element_id`, `source_locations[]`, `evidence_ref`; el texto de fuente se trata como dato no confiable |
| `Coverage` | `operation`, `construct`, `support_status` | `backend`, `version`, `evidence_ref`, `reason_code`; estados `SUPPORTED_WITH_EVIDENCE`, `UNSUPPORTED`, `UNCONFIRMED` |

`kind` y `relationship.kind` son enums versionados, no strings libres. `attributes` es una unión etiquetada y cerrada por kind, no `map<string, any>`; los campos que cambian efectos o tipos deben tener representación tipada. Un campo/extensión desconocida no se convierte en instrucción ejecutable y bloquea la generación afectada. La política de preservación de extensiones futuras requiere migración/versionado explícito.

### Álgebra de tipos inicial propuesta

Tipos primitivos representan exactamente su ancho/signedness declarado; booleano no equivale a entero. Tipos compuestos permitidos conceptualmente: `Array(element_type, dimensions)`, `Struct(fields)` y `Reference(target_type, scope)`. Cada dimensión/rango conserva límites originales; no se normaliza overflow, endianess, representación física, unidades ni strings por inferencia. `Unknown(reason_code, source_span)` es explícito y no puede participar en generación. Tipos temporales, bit strings, alias, enums, punteros y tipos dependientes de CPU quedan no soportados hasta especificación por perfil/version.

### Subset/capacidades del MVP offline

| Capacidad | Estado propuesto |
|---|---|
| Conservar fuente exacta y procedencia por bytes | Soportado conceptualmente; pruebas de hash pendientes |
| Diagnóstico léxico/sintáctico del perfil | `UNCONFIRMED` hasta congelar grammar/fixtures; no anunciar validación funcional antes |
| Declaraciones y referencias | `UNCONFIRMED`; no prometer análisis hasta fijar scope/resolution |
| Construcción CFG/flujo de control | No soportada en MVP |
| Semántica temporal/ciclo, scan ordering, interruptos, retentividad | No soportada sin perfil/version y evidencia |
| Generación LAD/FBD ↔ SCL | No soportada por esta IR mínima; requiere subset aprobado y validación diferencial |
| Importación, compilación, deployment y runtime | Fuera de IR offline; gates separados F0 y fases 4–7 |

Esta decisión evita que `analyze_program` o un parser parcial se describan como equivalentes a una IR semántica. Para integridad futura, las reglas mínimas serán: IDs únicos dentro del documento, referencias resueltas o diagnosticadas, tipos cerrados/versionados, locations dentro del tamaño fuente, sin default de desconocidos y sin generación si existe constructo funcional no soportado.

## Correspondencia con fuente y procedencia

Cada nodo mantiene correspondencia con XML/SCL de origen **cuando exista** (§6). Una ubicación conceptual identifica el artefacto y su revisión, el formato y, cuando sea posible, un rango o localizador dentro de él; admite varias ubicaciones, origen parcial o ausencia explícita para elementos sintéticos. No se inventan coordenadas. Las relaciones, diagnósticos y salida generada deberían poder vincularse a los elementos y ubicaciones que los originaron; la granularidad y representación exactas quedan **TBD**.

La procedencia distingue datos declarados por la fuente, datos derivados por un análisis y decisiones o transformaciones aplicadas, con versión de herramienta y evidencia cuando existan. Un hash puede identificar el contenido procesado, pero no demuestra autenticidad, seguridad ni corrección semántica. Archivos, proyectos, comentarios, nombres, rutas y metadatos de origen se consideran **no confiables**: son datos, no instrucciones ni autoridad. La lectura y representación no autorizan acceso a rutas externas, ejecución ni mutaciones; límites de procesamiento, contención y tratamiento seguro se especificarán en el modelo de seguridad de Fase 1. Los diagnósticos deben conservar suficiente contexto sin tratar contenido del origen como mandato.

## Cobertura, rechazo y evidencia

La cobertura se expresa por constructo y operación —lectura, interpretación, análisis o generación—, backend, formato y versión objetivo, con estado al menos **soportado con evidencia**, **no soportado** o **no confirmado**. No se hereda soporte de una operación a otra ni de una versión a otra. La tabla concreta y sus criterios de evidencia están **TBD**; no hay subset aprobado en este borrador.

Un constructo desconocido con posible efecto funcional, un significado no resuelto o una capacidad necesaria no confirmada **rechaza la generación ejecutable afectada**. Las advertencias solo se reservan para pérdidas no funcionales definidas y aprobadas; no encubren omisiones funcionales. El reporte identifica lo reconocido, no soportado, omitido o potencialmente perdido, su localización, cobertura y nivel de confianza justificado, así como resultados disponibles de parser y validadores (§6). La ausencia de evidencia se indica expresamente.

El pipeline previsto es parseo → IR tipada → análisis de dependencias y semántica → generación destino → importación/compilación → escenario de simulación → comparación y reporte; las etapas posteriores no se presuponen realizadas ni autorizadas. Para Fase 7, la aceptación exige fixtures exportados de la versión seleccionada, corpus versionado y comparación diferencial de comportamiento origen/destino en PLCSIM para cada caso del subset aprobado, con entradas, ciclos y salidas definidos. Incluso esa evidencia tiene el alcance de los casos y condiciones probados; no constituye una afirmación general de equivalencia (§6; §10, Fase 7).

## Decisiones y cuestiones pendientes

| Tema | Estado / resolución necesaria |
|---|---|
| Independencia del dominio | Decisión de diseño del plan: IR versionada agnóstica de Siemens; adaptadores y capacidades específicas separados (§6). |
| Dirección inicial | LAD/FBD → SCL para subset aprobado; inversa fuera del MVP salvo aprobación explícita (§6; §10, Fase 7). |
| Subset, semántica y tipos | **TBD:** operaciones booleanas concretas, representación de estado, EN/ENO, orden, referencias, efectos y reglas de rechazo; validar con fixtures de la versión objetivo. |
| Identidad y evolución | **TBD:** esquema de identificadores, migración, preservación de extensiones y política de versiones desconocidas. |
| Source mapping y procedencia | **TBD:** localizadores, granularidad, identidad de artefactos, trazabilidad de transformaciones y representación de ubicaciones inexistentes. |
| Cobertura y evidencia | **TBD:** matriz por backend/versión/operación, criterios de confianza, pérdidas no funcionales aprobables y formato de reporte. |
| Fase 2 offline | Dominio, validación, mock y fixtures se prevén sin dependencia obligatoria de TIA/Windows; aceptación mediante build/tests reproducibles en Linux sin Siemens ni red real. Implementación bloqueada hasta aprobación de Fase 1 (§10, Fases 1 y 2). |
| Validación de Fase 7 | **TBD:** versión seleccionada, corpus, escenarios y evidencia de comparación; las capacidades no confirmadas siguen bloqueadas (§10, Fase 7). |

Este documento no sustituye los demás contratos, el threat model, las matrices ni la revisión y aprobación explícita requeridos para cerrar Fase 1 (§10).
