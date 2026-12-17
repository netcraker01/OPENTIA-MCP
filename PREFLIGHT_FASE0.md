# Preflight técnico — Fase 0

**Estado:** parcial; Fase 0 incompleta y sin aprobación para integración  
**Fecha:** 2026-12-17  
**Alcance realizado:** inspección documental y consultas locales/remotas estrictamente de lectura. No se abrió ni modificó ningún proyecto, ni se compiló, descargó o ejecutó PLC alguno.

## Evidencia recopilada

| Componente | Dato | Fuente/estado |
|---|---|---|
| Host Linux | Omarchy 4.6.1 (base Arch) | `/etc/os-release`, observado localmente |
| Cliente SSH | OpenSSH 10.6p2 | `ssh -V`, observado localmente |
| Windows de laboratorio | Windows 10; TIA Portal V19 Update 6; Openness instalado | Declarado por el propietario; pendiente de verificar remotamente |
| Host Windows | `192.168.1.60` | Declarado por el propietario; topología y aislamiento pendientes |
| SSH | Autenticación por contraseña con Key Manager | Entrada de metadatos exacta encontrada; el propietario afirma haber rotado la credencial y confirmado huella/red; el valor no se mostró ni leyó |
| Identidad remota | `DESKTOP-21133-ECS` | Consultado por SSH con `StrictHostKeyChecking=yes` |
| Windows | Windows 10 Pro, versión `10.0.19045`, build `19045`, 64 bits | Consultado por `Win32_OperatingSystem` |
| Entorno VM | VMware `VMware20,1`; 8 GB RAM; 2 procesadores lógicos; Intel Core i7-8750H | Consultado por CIM; no equivale a verificar hipervisor/topología del host |
| Disco del sistema | C: 214,402,330,624 bytes; libres 53,301,952,512 bytes | Consultado por CIM |
| PowerShell remoto | 5.1, build `19041.6328` | Consultado por SSH |
| Servicios SSH/RDP | `sshd` y `TermService`: `Running`; RDP probado con Remmina | Servicios observados por SSH; conectividad RDP confirmada por el propietario, no probada por el agente |
| Proceso TIA | `TIA_NOT_RUNNING` | Consulta read-only de `Get-Process TiaPortal` |
| Claves de registro Siemens | `Automation\Openness\19.0`, entradas `TIAP19`/`PLCSIM_V19` y `PLCSIMADV\Settings` presentes | Inventario read-only; presencia no confirma Update 6, API efectiva, licencia ni compatibilidad |
| Interfaces/rutas IPv4 | `CABLE` = `192.168.1.60/24`, ruta por defecto vía `192.168.1.1`; interfaz `Talk2m-eCatcher` con `10.231.35.125/16` y dirección link-local; otra interfaz link-local | Inventario local read-only. El propietario indica que la ruta de Talk2m solo funciona cuando conecta la aplicación y activa el dispositivo; el agente no verificó ese estado ni las rutas efectivas |
| Exchange SSH | Sin algoritmo de intercambio post-cuántico | Advertencia emitida por OpenSSH durante las conexiones; no se cambió la configuración |
| TIA/Openness/PLCSIM | TIA V19 Update 6 y Openness instalados | Declarado por el propietario; no verificado. Una consulta read-only al registro de software falló con `InvalidCastException`; no se repitió |
| Repositorio | No es un checkout Git; la inspección actual contiene el plan, este preflight, `url.txt` y borradores documentales en `docs/phase1/`; no se encontró implementación Rust | Inspección local; los documentos Fase 1 se añadieron después del inventario inicial |
| Skills del proyecto | No se encontraron | Inspección de catálogo/rutas del proyecto |

No se copiaron ni almacenaron contraseñas, claves privadas o tokens en este reporte. El consumidor de Key Manager pasó la credencial directamente a SSH; solo se recibieron resultados de diagnóstico. La contraseña compartida previamente se considera expuesta y no se reutilizó. El propietario confirma que la rotó y la guardó en Key Manager.

## Pendiente antes de diagnósticos remotos

- Confirmar técnicamente hipervisor, topología aislada, interfaces, rutas y reglas de firewall; la confirmación del propietario aún no es evidencia independiente de aislamiento.
- Resolver con evidencia suficiente la interfaz `Talk2m-eCatcher` y ruta por defecto antes de cualquier integración o prueba con TIA/PLCSIM. No se intentó tráfico hacia PLCs u otros hosts; las consultas posteriores se limitaron a inventario local read-only del mismo guest por SSH.
- RDP: `TermService` observado en ejecución y Remmina probado por el propietario; no se comprobó conectividad por el agente. Mantener el límite de no abrir/modificar proyectos durante Fase 0.
- Confirmar TIA/Openness/PLCSIM exactos (incluidos Update/hotfix y API) y estado de licencia/autorización mediante fuente fiable; las claves de registro solo confirman presencia de entradas.
- Completar recursos/hipervisor del host, CPU/proyecto no productivo, compatibilidad, licencias/capacidades y procedimiento de snapshot/restore.
- Aclarar y tratar la advertencia de OpenSSH por intercambio no post-cuántico antes de cualquier exposición fuera de la red de laboratorio.

## Gate

Este documento no demuestra compatibilidad Siemens ni finaliza Fase 0. No se realizaron operaciones con TIA/PLCSIM ni contactos con equipos remotos. La revisión de v1.8.0–v1.8.1 permitió únicamente documentación offline; la autorización v1.8.2 se limita al test sintético local descrito en §21 y no implica aprobación de Fase 1, Fase 2 o integración. El propietario indica que Talk2m solo funciona cuando conecta la aplicación y activa el dispositivo; la ruta por defecto y el aislamiento efectivo no se verificaron. La integración Windows/Siemens sigue bloqueada hasta completar y aprobar Fase 0; el código offline de Fase 2 sigue bloqueado hasta completar, revisar y aprobar Fase 1.
