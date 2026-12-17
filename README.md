# OPENTIA-MCP

Servidor MCP local en Rust para análisis SCL acotado (Fase 2, offline).

> **Alcance actual:** solo lectura y solo offline. Expone dos herramientas:
> `validate_scl` y `analyze_program`. No contacta TIA Portal, Openness, PLCSIM,
> Talk2m, PLCs ni red. No implementa mutaciones. Autorización y límites en
> `PLAN_MCP_RUST_TIA_PORTAL.md` (§22) y `docs/phase2/README.md`.

El análisis es un parser local del subconjunto `scl_subset_v1`. **No** valida
semántica Siemens ni compila en TIA Portal.

## Requisitos

- Rust **1.88 o superior** (`rust-version` en `Cargo.toml`).
- Linux, macOS o Windows 10/11.

## Instalación en Windows

1. Instala **Visual Studio Build Tools** con la carga de trabajo
   *Desarrollo para el escritorio con C++* (necesaria para el enlazador MSVC).
2. Instala Rust con `rustup`: descarga `rustup-init.exe` desde <https://rustup.rs>
   y acepta la opción por defecto (`stable`).
3. Abre una terminal nueva y comprueba la versión:

   ```powershell
   rustc --version
   cargo --version
   ```

4. Clona el repositorio:

   ```powershell
   git clone https://github.com/netcraker01/OPENTIA-MCP.git
   cd OPENTIA-MCP
   ```

5. Compila y ejecuta las pruebas (la primera vez descarga dependencias de crates.io):

   ```powershell
   cargo build --release
   cargo test
   ```

   Resultado esperado: 47 pruebas en verde (42 unitarias + 1 golden + 4 de integración stdio).

6. El binario queda en `target\release\opentia-mcp.exe`.

7. Prueba de humo stdio (sin Python y sin red):

   ```powershell
   powershell -NoProfile -ExecutionPolicy Bypass -File tools\smoke_mcp.ps1
   ```

   Resultado esperado: cinco líneas `PASS` y al final `RESULT OK (5/5)`.
   Si tienes Python 3 real instalado, también sirve `python tools\smoke_mcp.py`.
   En Windows, `python` puede ser solo un alias de la Microsoft Store que no
   ejecuta nada; en ese caso usa el script de PowerShell.

### Qué devolver si algo falla

Para diagnosticar sin enviar secretos ni rutas personales, pega solo:

- `rustc --version` y `cargo --version`.
- Las últimas 30 líneas de `cargo build --release` si falla la compilación.
- El resumen de `cargo test` (líneas `test result:`) y los nombres de las pruebas en `FAILED`.
- La salida completa de `tools\smoke_mcp.ps1` (o de `smoke_mcp.py`).

## Instalación en Linux / macOS

```bash
git clone https://github.com/netcraker01/OPENTIA-MCP.git
cd OPENTIA-MCP
cargo build --release
cargo test
```

## Conectar un cliente MCP

El servidor habla MCP por **stdio**: el cliente lanza el binario como subproceso.
Ejemplo de configuración (ajusta la ruta):

```json
{
  "mcpServers": {
    "opentia": {
      "command": "C:\\ruta\\a\\OPENTIA-MCP\\target\\release\\opentia-mcp.exe"
    }
  }
}
```

Reglas del transporte:

- `stdout` lleva solo protocolo MCP. Los logs van a `stderr`.
- Un envelope JSON-RPC mayor de 1 MiB se descarta sin respuesta.
- La fuente SCL y sus comentarios se tratan como datos no confiables.

## Herramientas

| Herramienta | Entrada | Uso |
|---|---|---|
| `validate_scl` | `source` (texto SCL literal), `profile: "scl_subset_v1"`, `request_id` opcional | Sintaxis del subconjunto, diagnósticos localizados por bytes UTF-8 |
| `analyze_program` | Igual | Declaraciones, referencias y referencias no resueltas |

Límites principales: fuente 256 KiB, 20 000 líneas, 16 KiB por línea,
profundidad 128, 2 s por llamada, 1 llamada activa sin cola.

## Estructura

```
src/            núcleo: límites, modelo, parser SCL, motor, servidor MCP, main
tests/          pruebas de integración stdio (lanzan el binario real)
docs/phase1/    contratos, seguridad y decisiones de la Fase 1
docs/phase2/    implementación y límites de la Fase 2
fuzz/           objetivo cargo-fuzz del parser SCL (requiere nightly)
tools/          prueba sintética del broker (Python, sin red); smoke stdio (.py y .ps1)
tests/vectors/auth1/  vectores de primitivas y formato de OPENTIA-AUTH-1 (verificados con dos implementaciones)
PLAN_MCP_RUST_TIA_PORTAL.md   plan maestro y registro de decisiones
PREFLIGHT_FASE0.md            inventario de la Fase 0 (parcial)
```

## Estado

- Fase 1 (documental): aprobada con capacidades diferidas/bloqueadas.
- Fase 2 (offline): implementada y verificada localmente.
- La gramática local `scl_subset_v1` está aprobada por el propietario; los golden
  tests fijan su comportamiento del parser, no semántica Siemens.
- Pendiente: integración con Windows/TIA/PLCSIM, mutaciones, broker de
  producción, golden vectors completos de AUTH-1 y re-review independiente. Ver el plan.
