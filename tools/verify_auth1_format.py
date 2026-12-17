"""Verifica los vectores de formato de OPENTIA-AUTH-1 (tests/vectors/auth1/format-v1.json).

Cada valor esperado se recalcula con dos implementaciones independientes:
- Canonicalización JCS: Node (ECMAScript, RFC 8785 Apéndice A).
- SHA-256: hashlib y OpenSSL.
- Ed25519: OpenSSL y Node crypto.
Sin red. Los campos son sintéticos (ver _meta del archivo).
"""
import hashlib
import json
import os
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from verify_auth1_jcs import run_node  # noqa: E402

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
VECTORS = os.path.join(ROOT, "tests", "vectors", "auth1", "format-v1.json")
PKCS8_PREFIX = bytes.fromhex("302e020100300506032b657004220420")
NODE_SIGN = r"""
const c=require('crypto'); const fs=require('fs');
const seed=Buffer.from(process.argv[1],'hex');
const key=c.createPrivateKey({key:Buffer.concat([Buffer.from('302e020100300506032b657004220420','hex'),seed]),format:'der',type:'pkcs8'});
process.stdout.write(c.sign(null, fs.readFileSync(0), key).toString('hex'));
"""


def sha256_both(data: bytes) -> tuple[str, str]:
    py = hashlib.sha256(data).hexdigest()
    ossl = subprocess.run(["openssl", "dgst", "-sha256", "-r"], input=data, capture_output=True).stdout.decode().split()[0]
    return py, ossl


def ed25519_both(seed_hex: str, msg: bytes, tmpdir: str) -> tuple[str, str]:
    key = os.path.join(tmpdir, "k.der")
    with open(key, "wb") as f:
        f.write(PKCS8_PREFIX + bytes.fromhex(seed_hex))
    mpath = os.path.join(tmpdir, "m")
    with open(mpath, "wb") as f:
        f.write(msg)
    ossl = subprocess.run(["openssl", "pkeyutl", "-sign", "-inkey", key, "-keyform", "DER", "-rawin", "-in", mpath],
                          capture_output=True).stdout.hex()
    node = subprocess.run(["node", "-e", NODE_SIGN, seed_hex], input=msg, capture_output=True).stdout.decode()
    return ossl, node


def check(data: dict, tmpdir: str) -> list[tuple[bool, str]]:
    results = []
    # Solicitud
    r = data["request"]
    canon = run_node(r["input_json"])["canonical"]
    results.append((canon == r["expected_canonical"], "request JCS(Node)"))
    h_py, h_ossl = sha256_both(r["prefix_ascii"].encode("ascii") + b"\x00" + canon.encode("utf-8"))
    results.append((h_py == h_ossl == r["expected_sha256_hex"], "request SHA-256 hashlib+OpenSSL"))
    # Aprobación
    a = data["approval"]
    canon_a = run_node(a["input_json"])["canonical"]
    results.append((canon_a == a["expected_canonical"], "approval JCS(Node)"))
    msg = a["prefix_ascii"].encode("ascii") + b"\x00" + canon_a.encode("utf-8")
    s_ossl, s_node = ed25519_both(a["seed_hex"], msg, tmpdir)
    results.append((s_ossl == s_node == a["expected_signature_hex"], "approval Ed25519 OpenSSL+Node"))
    return results


def main() -> int:
    import tempfile
    with open(VECTORS, encoding="utf-8") as f:
        data = json.load(f)
    with tempfile.TemporaryDirectory() as d:
        results = check(data, d)
    failures = 0
    for ok, name in results:
        print(("PASS " if ok else "FAIL ") + name)
        failures += 0 if ok else 1
    print(f"RESULT {'OK' if failures == 0 else 'FAILED'} ({len(results) - failures}/{len(results)})")
    return 0 if failures == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
