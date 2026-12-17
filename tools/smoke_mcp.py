"""Prueba de humo stdio del servidor opentia-mcp (offline, sin red).

Uso:
    python tools/smoke_mcp.py [ruta/al/binario]

Por defecto usa target/release/opentia-mcp (o .exe en Windows). Comprueba el
handshake, la lista de herramientas, una llamada válida y una tool desconocida.
"""
import json
import os
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
exe = "opentia-mcp.exe" if os.name == "nt" else "opentia-mcp"
binary = sys.argv[1] if len(sys.argv) > 1 else os.path.join(ROOT, "target", "release", exe)

SRC = "FUNCTION_BLOCK FB\nVAR\n x : BOOL;\nEND_VAR\n x := TRUE;\nEND_FUNCTION_BLOCK\n"


def main() -> int:
    p = subprocess.Popen(
        [binary],
        stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
        text=True, bufsize=1,
    )

    def send(obj):
        p.stdin.write(json.dumps(obj) + "\n")
        p.stdin.flush()

    def recv():
        line = p.stdout.readline()
        if not line:
            raise RuntimeError("stdout cerrado; stderr=" + p.stderr.read())
        return json.loads(line)  # stdout debe ser JSON-RPC puro

    failures = []

    def check(name, cond):
        print(("PASS " if cond else "FAIL ") + name)
        if not cond:
            failures.append(name)

    send({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
        "protocolVersion": "2025-06-18", "capabilities": {},
        "clientInfo": {"name": "smoke", "version": "1"}}})
    init = recv()
    check("initialize responde", "result" in init)
    send({"jsonrpc": "2.0", "method": "notifications/initialized"})

    send({"jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {}})
    names = [t["name"] for t in recv()["result"]["tools"]]
    check("solo validate_scl y analyze_program", names == ["validate_scl", "analyze_program"])

    args = {"source": SRC, "profile": "scl_subset_v1"}
    send({"jsonrpc": "2.0", "id": 3, "method": "tools/call",
          "params": {"name": "validate_scl", "arguments": args}})
    r = recv()["result"]
    check("validate_scl sin isError", r.get("isError") is False)
    check("validate_scl status OK", r["structuredContent"]["status"] == "OK")

    send({"jsonrpc": "2.0", "id": 4, "method": "tools/call",
          "params": {"name": "no_existe", "arguments": args}})
    r = recv()["result"]
    check("tool desconocida -> isError UNKNOWN_TOOL",
          r.get("isError") is True and r["structuredContent"]["error"]["code"] == "UNKNOWN_TOOL")

    p.stdin.close()
    try:
        p.wait(timeout=5)
    except subprocess.TimeoutExpired:
        p.kill()

    print("RESULT", "OK" if not failures else f"FAILED ({len(failures)})")
    return 0 if not failures else 1


if __name__ == "__main__":
    sys.exit(main())
