"""Verifica vectores JCS (RFC 8785) con el canonicalizador de Apéndice A en Node.

Node es un ECMAScript independiente de Rust/Python del proyecto. Sin red.
Se usa solo para el subconjunto de AUTH-1: objetos, arrays, strings y literales
(sin números; el perfil rechaza floats).
"""
import json
import os
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
VECTORS = os.path.join(ROOT, "tests", "vectors", "auth1", "jcs.json")

# Apéndice A de RFC 8785 (canonicalizador ECMAScript), adaptado a un script que
# lee la entrada en JSON y devuelve la salida canonical. Solo sin números.
NODE_SCRIPT = r"""
const input = JSON.parse(require('fs').readFileSync(0, 'utf8'));
const canonicalize = function(object) {
  let buffer = '';
  serialize(object);
  return buffer;
  function serialize(object) {
    if (object === null || typeof object !== 'object' || object.toJSON != null) {
      buffer += JSON.stringify(object);
    } else if (Array.isArray(object)) {
      buffer += '[';
      let next = false;
      object.forEach((element) => {
        if (next) buffer += ',';
        next = true;
        serialize(element);
      });
      buffer += ']';
    } else {
      buffer += '{';
      let next = false;
      Object.keys(object).sort().forEach((property) => {
        if (next) buffer += ',';
        next = true;
        buffer += JSON.stringify(property);
        buffer += ':';
        serialize(object[property]);
      });
      buffer += '}';
    }
  }
};
// Para la prueba de orden necesitamos también las claves ordenadas tal cual.
const keys = Object.keys(input).sort();
process.stdout.write(JSON.stringify({ canonical: canonicalize(input), keys: keys }));
"""


def run_node(input_json_text: str) -> dict:
    proc = subprocess.run(
        ["node", "-e", NODE_SCRIPT],
        input=input_json_text.encode("utf-8"),
        capture_output=True,
        check=False,
    )
    if proc.returncode != 0:
        raise RuntimeError("node falló: " + proc.stderr.decode(errors="replace")[:300])
    return json.loads(proc.stdout.decode("utf-8"))


def check_sort(v) -> tuple[bool, str]:
    out = run_node(v["input_json"])
    ok_keys = out["keys"] == v["expected_keys_utf16_order"]
    # Valores en el orden de claves ordenadas, con el canonicalizador de referencia.
    input_obj = json.loads(v["input_json"])
    values = [input_obj[k] for k in out["keys"]]
    ok_vals = values == v["expected_values_order"]
    return ok_keys and ok_vals, f"keys={'OK' if ok_keys else 'DIFF'} values={'OK' if ok_vals else 'DIFF'}"


def check_strings(v) -> tuple[bool, str]:
    out = run_node(v["input_json"])
    ok = out["canonical"] == v["expected_canonical"]
    return ok, f"canonical={'OK' if ok else 'DIFF'}"


def python_sort_pitfall(v) -> str:
    # Demostración informativa: sorted() de Python difiere del orden RFC.
    py_keys = sorted(json.loads(v["input_json"]).keys())
    same = py_keys == v["expected_keys_utf16_order"]
    return "python sorted() " + ("coincide (inesperado)" if same else "difiere del orden RFC 8785 (esperado: no usar)")


def main() -> int:
    with open(VECTORS, encoding="utf-8") as f:
        data = json.load(f)
    failures = 0
    s = data["sort_order"]
    ok, detail = check_sort(s)
    print(("PASS " if ok else "FAIL ") + s["id"] + " " + detail)
    print("INFO " + python_sort_pitfall(s))
    failures += 0 if ok else 1
    t = data["string_and_literal_serialization"]
    ok, detail = check_strings(t)
    print(("PASS " if ok else "FAIL ") + t["id"] + " " + detail)
    failures += 0 if ok else 1
    print(f"RESULT {'OK' if failures == 0 else 'FAILED'} ({2 - failures}/2)")
    return 0 if failures == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
