# ADR — Bridge de PLCSIM Advanced: C++ frente a .NET

**Estado: BORRADOR; decisión abierta, no aprobada ni implementada.**  
**Fecha:** 2026-12-17.  
**Responsable de aceptación:** propietario del proyecto, tras revisión independiente.

## Contexto y alcance

El plan maestro v1.8.2, §§8–10, §20 y §21, sitúa el núcleo y dominio en Rust/Linux y un Windows Agent con adaptadores Siemens separados. El adaptador de PLCSIM Advanced debe ser mínimo y preservar la API pública documentada de la versión efectivamente instalada. Se comparan C++ nativo y C#/.NET; no se selecciona una alternativa en este borrador. El contrato RPC del Agent, no el ABI del proveedor, es la frontera funcional con Rust. La arquitectura exacta entre Agent y adaptador también permanece abierta.

El plan menciona interfaces C++ y .NET, pero **este ADR no ha consultado documentación Siemens ni confirma su presencia, equivalencia, soporte, compatibilidad o capacidades en ningún entorno concreto**. PLCSIM estándar y Advanced no se consideran intercambiables: si Fase 0 no confirma Advanced y su API, resolver alcance antes de integrar.

**Fuentes locales:** `PLAN_MCP_RUST_TIA_PORTAL.md` §§8–10, §20; `PREFLIGHT_FASE0.md`; `docs/phase1/rpc-contract.md` y `security-and-authority.md`. La Fase 0 sigue incompleta y no aprobada. Las entradas de registro observadas y TIA V19 Update 6 declarado por el propietario no acreditan versión efectiva de PLCSIM, API, licencia ni compatibilidad.

## Alternativas

| Aspecto | C++ nativo | C#/.NET |
|---|---|---|
| Forma candidata | Adaptador mínimo que use la interfaz nativa publicada, si existe y aplica a la versión objetivo. | Adaptador mínimo que use la interfaz gestionada publicada, si existe y aplica a la versión objetivo. |
| Ventaja por investigar | Posible acceso directo a la superficie nativa; puede evitar una capa gestionada adicional si la documentación lo confirma. | Posible simplificación si la interfaz gestionada cubre las operaciones necesarias y su runtime está soportado. |
| Riesgos por investigar | ABI, arquitectura, compilador/runtime, convenciones de llamada, propiedad de memoria y fallos nativos; no asumir estabilidad entre versiones. | Versiones de runtime y assemblies, carga y dependencias nativas transitivas, excepciones y ciclo de vida; no asumir que elimina riesgos ABI. |
| Incógnitas comunes | Soporte por producto/build, licencia, operaciones y semántica realmente publicadas, distribución, sesiones, concurrencia, errores y recuperación. | Las mismas; no se presume paridad funcional con C++. |

Una alternativa en proceso puede reducir fronteras de comunicación, pero amplía el impacto de una caída o corrupción sobre el proceso que aloja el adaptador. Un worker separado podría contener ciertos fallos y facilitar supervisión, a costa de otra frontera, serialización, despliegue y recuperación; **no garantiza** cancelar una llamada Siemens ni deshacer sus efectos. La elección de proceso y el mecanismo de comunicación requieren evaluación propia, independientemente del lenguaje.

## Criterios de evaluación

Aplicar primero los requisitos excluyentes; después comparar la simplicidad demostrada, no preferencias de lenguaje. Registrar por alternativa versión exacta, fuente Siemens identificable, evidencia, limitaciones y resultado `confirmado`, `no soportado` o `no confirmado`. Sin evidencia, no adjudicar puntuación favorable ni afirmar soporte.

1. **Soporte y licencia — excluyente:** producto, build/update, arquitectura, Windows, runtime/dependencias, herramientas y términos de uso/distribución compatibles y documentados para la combinación de Fase 0.
2. **Cobertura y semántica — excluyente por capacidad:** enumeración e identidad de instancia, estado, control, señales e I/O y sincronización temporal solo donde la API/version lo documente. Verificación de target, despliegue y revisión ejecutada requieren la cadena completa del plan §9, no solo una API de simulación. Ausencia de evidencia bloquea la capacidad afectada.
3. **ABI y evolución:** superficies y dependencias binarias, arquitectura, carga desde instalación local, compatibilidad entre updates, manejo de memoria/errores y estrategia de detección de versiones; fallo cerrado ante combinaciones desconocidas.
4. **Aislamiento y operación:** dominio de fallos, reinicio, permisos, sesión Windows, supervisión y observabilidad; comparar proceso compartido y separado sin asumir que una frontera de proceso aporta cancelación o fencing.
5. **Concurrencia y recuperación — excluyente:** seguridad de hilos y ciclo de vida documentados; serialización conservadora cuando no se pruebe paralelismo; evidencia de terminación o aislamiento de la llamada anterior y reconciliación antes de liberar locks.
6. **Seguridad y contrato:** permitir que el Agent aplique identidad de target, autorización y políticas del plan sin confiar en el cliente; errores saneados, versión, sesión, operación, advertencias y evidencia; sin exponer ABI del proveedor al dominio.
7. **Mantenibilidad y coste:** complejidad del adaptador, dependencias, pruebas offline con mocks, diagnóstico, actualización y despliegue. Preferir la opción más simple **solo entre las que cumplan** requisitos y tengan evidencia suficiente.

## Restricciones comunes de diseño

- Los ciclos de vida y errores de Openness y PLCSIM permanecen separados. El núcleo Rust debe compilarse y probarse offline sin SDK ni bridge Siemens.
- Todos los RPC, incluido `Health`, requieren mTLS y autorización por principal, método y recurso; `read_only` por defecto. El Agent verifica `simulation_only` y el target en Windows, rechaza endpoints arbitrarios y prohíbe PLC físico de forma no configurable. La aprobación humana y el journal del plan son obligatorios para mutaciones, independientemente del bridge elegido.
- Una operación de control por instancia, salvo seguridad expresamente demostrada; lecturas paralelas únicamente si se comprueba seguridad de la API concreta. El Agent mantiene journal durable y lock por recurso. Timeout, cancelación, pérdida de conexión o muerte del bridge **no prueban** que terminó una llamada Siemens. Resultado incierto: `UNKNOWN`, bloqueo, reconciliación o intervención autorizada; nunca retry ciego ni promesa de exactly-once.
- Antes de deployment, RUN, escritura o escenarios se exige identidad simulada verificable y aislamiento efectivo; los gates actuales son aún más restrictivos y bloquean toda prueba TIA/PLCSIM mientras persista la incertidumbre de red. No usar el nombre de una instancia ni un flag del cliente como prueba de identidad.

## Evidencia pendiente y procedimiento futuro

1. **Fase 0 y autorización:** completar y aprobar inventario de producto/API/build, licencias, CPU/proyecto de laboratorio, entorno Windows y sesión, red/aislamiento y recuperación. Resolver la interfaz Talk2m y la ruta por defecto según el preflight. Las consultas remotas adicionales siguen suspendidas; no se autorizan aquí.
2. **Documentación Siemens:** tras autorización pertinente, identificar manuales y requisitos oficiales exactos para cada alternativa y versión objetivo; registrar referencias, fecha, sección y afirmación respaldada. Identificar incompatibilidades, restricciones de distribución, arquitectura, dependencias, threading, ciclo de vida, identidad, recuperación y funciones requeridas. No extrapolar entre versiones.
3. **Revisión documental Fase 1:** completar el contrato y este ADR con lo que pueda fundamentarse sin integración; documentar incertidumbres y capacidades bloqueadas. La selección puede quedar condicionada a evidencia experimental, siempre que los revisores y el propietario acepten explícitamente ese tratamiento y no se interprete como autorización de integración.
4. **Spike medido posterior:** solo después de completar y aprobar los gates de fase aplicables y obtener autorización específica; no es parte de esta entrega. En laboratorio aislado y target simulado verificado, evaluar ambas alternativas viables con la misma versión y operaciones autorizadas, registrar entorno, procedimientos reproducibles, cobertura, fallos y límites. No ejecutar mutaciones ni escenarios sin las aprobaciones y controles específicos. Probar recuperación por fronteras y conservar evidencia; sin aislamiento o identidad no realizar pruebas TIA/PLCSIM.
5. **Decisión definitiva:** comparar evidencia y requisitos excluyentes, justificar elección y descarte, registrar versiones admitidas y no confirmadas, responsabilidades, estrategia de actualización y capacidades bloqueadas. Si ninguna satisface un requisito crítico, mantener bloqueada la integración/capacidad y escalar; no seleccionar por defecto.

## Consecuencias y aprobación

Por ahora no hay lenguaje, runtime, topología de proceso ni matriz de compatibilidad elegidos. Las capacidades dependientes de Siemens no quedan habilitadas. Una decisión provisional documental no sustituye evidencia técnica ni cierre de Fase 0; el código de Fase 2 exige previamente entregables de Fase 1 completos, revisados y aprobados conforme al plan.

El **ADR final requiere revisión independiente y aprobación explícita del propietario**; su actualización posterior con resultados del spike requiere nueva revisión y aprobación aplicables antes de habilitar capacidades. Este borrador no realiza pruebas, no consulta Siemens ni red, y no autoriza integración o mutaciones.
