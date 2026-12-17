"""Verifica vectores de primitivas de OPENTIA-AUTH-1 con OpenSSL y hashlib.

Independiente de cualquier implementación del proyecto. Sin red.
Ed25519: se construye una clave PKCS#8 a partir de la semilla de 32 bytes,
se deriva la clave pública con OpenSSL y se firma con -rawin (Ed25519 pura).
"""
import hashlib
import json
import os
import subprocess
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
VECTORS = os.path.join(ROOT, "tests", "vectors", "auth1", "primitives.json")
# PKCS#8 DER prefix para Ed25519 (RFC 8410): SEQUENCE{ver 0, alg 1.3.101.112, OCTET STRING{OCTET STRING seed}}
PKCS8_PREFIX = bytes.fromhex("302e020100300506032b657004220420")


def openssl(*args, input_bytes=None):
    return subprocess.run(["openssl", *args], input=input_bytes, capture_output=True, check=False)


def ed25519_check(v):
    seed = bytes.fromhex(v["secret_key_hex"])
    msg = bytes.fromhex(v["message_hex"])
    with tempfile.TemporaryDirectory() as d:
        key = os.path.join(d, "k.der")
        with open(key, "wb") as f:
            f.write(PKCS8_PREFIX + seed)
        pub = openssl("pkey", "-inform", "DER", "-in", key, "-pubout", "-outform", "DER")
        if pub.returncode != 0:
            return False, "openssl pkey falló: " + pub.stderr.decode(errors="replace")[:200]
        pub_raw = pub.stdout[-32:]  # SubjectPublicKeyInfo DER: últimos 32 bytes = clave
        msg_path = os.path.join(d, "m")
        with open(msg_path, "wb") as f:
            f.write(msg)
        sig = openssl("pkeyutl", "-sign", "-inkey", key, "-keyform", "DER", "-rawin", "-in", msg_path)
        if sig.returncode != 0:
            return False, "openssl pkeyutl -sign falló: " + sig.stderr.decode(errors="replace")[:200]
        got_pub = pub_raw.hex()
        got_sig = sig.stdout.hex()
    ok_pub = got_pub == v["public_key_hex"]
    ok_sig = got_sig == v["signature_hex"]
    detail = f"pub={'OK' if ok_pub else 'DIFF'} sig={'OK' if ok_sig else 'DIFF'}"
    return ok_pub and ok_sig, detail


def sha256_check(v):
    msg = v["message_ascii"].encode("ascii")
    py = hashlib.sha256(msg).hexdigest()
    ossl = openssl("dgst", "-sha256", "-r", input_bytes=msg)
    ossl_hex = ossl.stdout.decode().split()[0] if ossl.returncode == 0 else ""
    ok = py == v["digest_hex"] and ossl_hex == v["digest_hex"]
    return ok, f"hashlib={'OK' if py == v['digest_hex'] else 'DIFF'} openssl={'OK' if ossl_hex == v['digest_hex'] else 'DIFF'}"


def main() -> int:
    with open(VECTORS, encoding="utf-8") as f:
        data = json.load(f)
    failures = 0
    for v in data["ed25519"]:
        ok, detail = ed25519_check(v)
        print(("PASS " if ok else "FAIL ") + v["id"] + " " + detail)
        failures += 0 if ok else 1
    for v in data["sha256"]:
        ok, detail = sha256_check(v)
        print(("PASS " if ok else "FAIL ") + v["id"] + " " + detail)
        failures += 0 if ok else 1
    total = len(data["ed25519"]) + len(data["sha256"])
    print(f"RESULT {'OK' if failures == 0 else 'FAILED'} ({total - failures}/{total})")
    return 0 if failures == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
