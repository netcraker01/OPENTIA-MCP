#!/usr/bin/env python3
"""Rootless Phase 1 broker-separation proof using synthetic identities only.

This is a proof harness, not a production broker or cryptographic signer.
It runs inside a user namespace and a separate network namespace. It creates
only temporary files owned by subordinate namespace IDs and removes them.
"""

from __future__ import annotations

import os
import pwd
import signal
import socket
import subprocess
import sys
import tempfile
import time
from pathlib import Path


MCP_UID = 1000
MCP_GID = 1000
BROKER_UID = 1001
OPERATOR_UID = 1002
OPERATOR_GID = 1002
TEST_KEY = b"SYNTHETIC-TEST-KEY-NOT-A-SECRET\n"
TEST_DIGEST = "TEST-DIGEST-7f2a"


def fail(message: str) -> None:
    raise RuntimeError(message)


def check(condition: bool, message: str) -> None:
    if not condition:
        fail(message)
    print(f"PASS: {message}")


def parse_id_map(path: str) -> list[tuple[int, int, int]]:
    rows = []
    for line in Path(path).read_text(encoding="ascii").splitlines():
        fields = line.split()
        if len(fields) != 3:
            fail(f"unexpected mapping format in {path}")
        rows.append(tuple(map(int, fields)))
    if not rows:
        fail(f"empty ID mapping in {path}")
    return rows


def delegated_ranges(path: str, invoking_uid: int) -> list[tuple[int, int]]:
    try:
        username = pwd.getpwuid(invoking_uid).pw_name
    except KeyError:
        fail("cannot resolve invoking user for subordinate-ID validation")
    ranges = []
    for line in Path(path).read_text(encoding="ascii").splitlines():
        fields = line.split(":")
        if len(fields) != 3 or fields[0] not in {str(invoking_uid), username}:
            continue
        start, count = map(int, fields[1:])
        if count <= 0:
            fail(f"invalid subordinate-ID range in {path}")
        ranges.append((start, count))
    if not ranges:
        fail(f"no delegated subordinate-ID range for invoking user in {path}")
    return ranges


def mapping_is_delegated(
    rows: list[tuple[int, int, int]], permitted: list[tuple[int, int]]
) -> bool:
    for _inner, outer, count in rows:
        if not any(start <= outer and outer + count <= start + size
                   for start, size in permitted):
            return False
    return True


def inside_user_namespace() -> None:
    if os.geteuid() != 0:
        fail("inside harness must run as root only within its user namespace")

    try:
        parent_uid = int(os.environ["OPENTIA_BROKER_PROOF_PARENT_UID"])
    except (KeyError, ValueError):
        fail("missing invoking identity for subordinate-ID validation")
    uid_map = parse_id_map("/proc/self/uid_map")
    gid_map = parse_id_map("/proc/self/gid_map")
    if (not mapping_is_delegated(uid_map, delegated_ranges("/etc/subuid", parent_uid))
            or not mapping_is_delegated(gid_map, delegated_ranges("/etc/subgid", parent_uid))):
        fail("namespace mapping includes IDs outside delegated subordinate ranges")
    def contains_id(rows: list[tuple[int, int, int]], target: int) -> bool:
        return any(start <= target < start + count for start, _outer, count in rows)

    if (not contains_id(uid_map, 0) or not contains_id(uid_map, OPERATOR_UID)
            or not contains_id(gid_map, OPERATOR_GID)):
        fail("refusing insufficiently mapped synthetic identities")
    check(True, "user and group namespace mappings stay within delegated subordinate IDs")
    try:
        parent_netns_fd = int(os.environ["OPENTIA_BROKER_PROOF_PARENT_NETNS_FD"])
        parent_netns = os.readlink(f"/proc/self/fd/{parent_netns_fd}")
    except (KeyError, ValueError, OSError):
        fail("missing inherited network-namespace handle")
    current_netns = os.readlink("/proc/self/ns/net")
    if not parent_netns or current_netns == parent_netns:
        fail("network namespace is not isolated from caller")

    check(True, "network namespace differs from caller")
    print(f"INFO: uid_map={uid_map} gid_map={gid_map}")

    def watchdog(_signum: int, _frame: object) -> None:
        raise TimeoutError("inner proof watchdog expired")

    signal.signal(signal.SIGALRM, watchdog)
    signal.alarm(25)
    with tempfile.TemporaryDirectory(prefix="opentia-broker-proof-") as temp_root:
        root = Path(temp_root)
        os.chmod(root, 0o711)
        broker_dir = root / "broker"
        broker_dir.mkdir()
        os.chown(broker_dir, BROKER_UID, BROKER_UID)
        os.chmod(broker_dir, 0o700)

        key_path = broker_dir / "synthetic.key"
        key_path.write_bytes(TEST_KEY)
        os.chown(key_path, BROKER_UID, BROKER_UID)
        os.chmod(key_path, 0o600)

        signer_path = broker_dir / "synthetic-signer"
        signer_path.write_text(
            "#!/bin/sh\nprintf '%s\\n' 'SYNTHETIC_SIGNER_EXECUTED'\n",
            encoding="ascii",
        )
        os.chown(signer_path, BROKER_UID, BROKER_UID)
        os.chmod(signer_path, 0o700)

        socket_dir = root / "approval"
        socket_dir.mkdir()
        os.chown(socket_dir, BROKER_UID, OPERATOR_GID)
        os.chmod(socket_dir, 0o710)  # broker rwx, operator x, MCP no access
        socket_path = socket_dir / "approval.sock"
        ready_path = broker_dir / "server.ready"
        server_path = broker_dir / "synthetic-broker.py"

        server_path.write_text(
            """import os, socket, sys
sock_path, ready_path, expected = sys.argv[1:]
server = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
server.bind(sock_path)
os.chmod(sock_path, 0o660)
server.listen(4)
with open(ready_path, "w", encoding="ascii") as ready:
    ready.write("ready")
for _ in range(6):
    conn, _address = server.accept()
    with conn:
        request = bytearray()
        while len(request) <= 512:
            chunk = conn.recv(128)
            if not chunk:
                break
            request.extend(chunk)
        if bytes(request) == ("CONFIRM " + expected + "\\n").encode("ascii"):
            conn.sendall(b"APPROVED\\n")
        else:
            conn.sendall(b"DENIED\\n")
server.close()
""",
            encoding="ascii",
        )
        os.chown(server_path, BROKER_UID, BROKER_UID)
        os.chmod(server_path, 0o700)

        def as_identity(
            uid: int, gid: int, *command: str
        ) -> subprocess.CompletedProcess[bytes]:
            identity = subprocess.run(
                [
                    "setpriv",
                    f"--reuid={uid}",
                    f"--regid={gid}",
                    "--clear-groups",
                    "sh",
                    "-c",
                    'printf "%s\\n%s\\n%s\\n" "$(id -u)" "$(id -g)" "$(id -G)"',
                ],
                capture_output=True,
                timeout=5,
                check=False,
            )
            expected_identity = f"{uid}\n{gid}\n{gid}".encode()
            if identity.returncode != 0 or identity.stdout.strip() != expected_identity:
                fail(
                    f"synthetic identity mismatch: expected UID/GID/groups "
                    f"{uid}/{gid}/{gid}"
                )
            result = subprocess.run(
                [
                    "setpriv",
                    f"--reuid={uid}",
                    f"--regid={gid}",
                    "--clear-groups",
                    *command,
                ],
                capture_output=True,
                timeout=5,
                check=False,
            )
            return result

        # The broker identity can read its own synthetic key and run its signer.
        broker_read = as_identity(BROKER_UID, BROKER_UID, "cat", str(key_path))
        check(broker_read.returncode == 0 and broker_read.stdout == TEST_KEY,
              "broker identity can read its synthetic test key")
        broker_sign = as_identity(BROKER_UID, BROKER_UID, str(signer_path))
        check(
            broker_sign.returncode == 0
            and broker_sign.stdout.strip() == b"SYNTHETIC_SIGNER_EXECUTED",
            "broker identity can execute the synthetic signer",
        )

        # The MCP identity cannot read the key or execute the signer.
        mcp_read = as_identity(MCP_UID, MCP_GID, "cat", str(key_path))
        check(
            mcp_read.returncode == 1
            and b"Permission denied" in mcp_read.stderr,
            "MCP identity is denied key-file access",
        )
        mcp_sign = as_identity(MCP_UID, MCP_GID, str(signer_path))
        check(
            mcp_sign.returncode == 126
            and b"Permission denied" in mcp_sign.stderr,
            "MCP identity is denied signer execution",
        )
        operator_read = as_identity(OPERATOR_UID, OPERATOR_GID, "cat", str(key_path))
        operator_sign = as_identity(
            OPERATOR_UID, OPERATOR_GID, str(signer_path)
        )
        check(
            operator_read.returncode == 1
            and b"Permission denied" in operator_read.stderr
            and operator_sign.returncode == 126
            and b"Permission denied" in operator_sign.stderr,
            "operator identity cannot read the private test key or execute signer",
        )

        # Broker endpoint is a real filesystem Unix socket, owner=broker,
        # group=operator. Only operator's group can traverse/connect.
        server = subprocess.Popen(
            [
                "setpriv",
                f"--reuid={BROKER_UID}",
                f"--regid={OPERATOR_GID}",
                "--clear-groups",
                sys.executable,
                "-I",
                str(server_path),
                str(socket_path),
                str(ready_path),
                TEST_DIGEST,
            ],
            stdout=subprocess.DEVNULL,
            stderr=subprocess.PIPE,
            start_new_session=True,
        )
        try:
            deadline = time.monotonic() + 5
            while not ready_path.exists() and time.monotonic() < deadline:
                if server.poll() is not None:
                    stderr = server.stderr.read().decode("utf-8", errors="replace")
                    fail(f"synthetic broker exited before ready: {stderr}")
                time.sleep(0.01)
            if not ready_path.exists():
                fail("synthetic broker did not become ready")

            client_code = (
                "import socket,sys,time; "
                "s=socket.socket(socket.AF_UNIX,socket.SOCK_STREAM); "
                "\ntry: s.connect(sys.argv[1])"
                "\nexcept PermissionError: print('CONNECT_DENIED'); sys.exit(0)"
                "\nexcept OSError as e: print('UNEXPECTED:'+str(e)); sys.exit(2)"
                "\nparts=sys.argv[2].split('|')"
                "\nfor part in parts:"
                "\n s.sendall(part.encode('ascii'))"
                "\n if len(parts)>1: time.sleep(0.01)"
                "\ns.shutdown(socket.SHUT_WR)"
                "\nresponse=s.recv(512).decode('ascii').strip()"
                "\nif s.recv(1): print('UNEXPECTED:extra response'); sys.exit(3)"
                "\nprint('CONNECTED:'+response); s.close()"
            )
            mcp_endpoint = as_identity(
                MCP_UID, MCP_GID, sys.executable, "-I", "-c",
                client_code, str(socket_path), f"CONFIRM {TEST_DIGEST}",
            )
            check(
                mcp_endpoint.returncode == 0
                and mcp_endpoint.stdout.strip() == b"CONNECT_DENIED",
                "MCP identity is denied access to the broker approval socket",
            )

            operator_wrong = as_identity(
                OPERATOR_UID, OPERATOR_GID, sys.executable, "-I", "-c",
                client_code, str(socket_path), "CONFIRM WRONG-DIGEST\n",
            )
            check(
                operator_wrong.returncode == 0
                and operator_wrong.stdout.strip() == b"CONNECTED:DENIED",
                "operator test identity cannot approve a different digest",
            )
            operator_suffix = as_identity(
                OPERATOR_UID, OPERATOR_GID, sys.executable, "-I", "-c",
                client_code, str(socket_path), f"CONFIRM {TEST_DIGEST}\n|EXTRA",
            )
            check(
                operator_suffix.returncode == 0
                and operator_suffix.stdout.strip() == b"CONNECTED:DENIED",
                "operator endpoint rejects a valid digest with a trailing suffix",
            )
            operator_empty = as_identity(
                OPERATOR_UID, OPERATOR_GID, sys.executable, "-I", "-c",
                client_code, str(socket_path), "",
            )
            check(
                operator_empty.returncode == 0
                and operator_empty.stdout.strip() == b"CONNECTED:DENIED",
                "operator endpoint rejects an empty confirmation",
            )
            operator_missing_delimiter = as_identity(
                OPERATOR_UID, OPERATOR_GID, sys.executable, "-I", "-c",
                client_code, str(socket_path), f"CONFIRM {TEST_DIGEST}",
            )
            check(
                operator_missing_delimiter.returncode == 0
                and operator_missing_delimiter.stdout.strip() == b"CONNECTED:DENIED",
                "operator endpoint rejects a confirmation missing its frame delimiter",
            )
            operator_truncated = as_identity(
                OPERATOR_UID, OPERATOR_GID, sys.executable, "-I", "-c",
                client_code, str(socket_path),
                f"CONFIRM {TEST_DIGEST[:6]}\n",
            )
            check(
                operator_truncated.returncode == 0
                and operator_truncated.stdout.strip() == b"CONNECTED:DENIED",
                "operator endpoint rejects a newline-terminated truncated digest",
            )
            operator_exact = as_identity(
                OPERATOR_UID, OPERATOR_GID, sys.executable, "-I", "-c",
                client_code, str(socket_path),
                f"CONFIRM| {TEST_DIGEST}|\n",
            )
            check(
                operator_exact.returncode == 0
                and operator_exact.stdout.strip() == b"CONNECTED:APPROVED",
                "operator endpoint accepts exact confirmation even when fragmented",
            )
            check(server.wait(timeout=5) == 0, "broker endpoint exits cleanly")
        finally:
            if server.poll() is None:
                # Grupo propio (start_new_session): mata también descendientes.
                try:
                    os.killpg(server.pid, signal.SIGKILL)
                except OSError:
                    server.kill()
                server.wait(timeout=5)
    signal.alarm(0)

    print("LIMITATION: synthetic operator/process test; does not prove a real human,")
    print("production ACLs, cryptographic correctness, or broker deployment.")


def main() -> int:
    if "--inside" in sys.argv:
        inside_user_namespace()
        return 0

    parent_netns_fd = os.open("/proc/self/ns/net", os.O_RDONLY)
    os.set_inheritable(parent_netns_fd, True)
    env = {
        "PATH": "/usr/bin:/bin",
        "OPENTIA_BROKER_PROOF_PARENT_NETNS_FD": str(parent_netns_fd),
        "OPENTIA_BROKER_PROOF_PARENT_UID": str(os.getuid()),
        "OPENTIA_BROKER_PROOF_PARENT_GID": str(os.getgid()),
    }
    # The namespace root maps to subordinate host IDs and cannot traverse the
    # developer's private home directory. Stage only this public test harness
    # in a world-searchable temporary directory; TemporaryDirectory cleans it.
    with tempfile.TemporaryDirectory(prefix="opentia-broker-entry-") as entry:
        os.chmod(entry, 0o755)
        staged_script = Path(entry) / "broker-proof.py"
        staged_script.write_text(
            Path(__file__).read_text(encoding="utf-8"), encoding="utf-8"
        )
        os.chmod(staged_script, 0o644)
        command = [
            "unshare",
            "--user",
            "--map-auto",
            "--setuid",
            "0",
            "--setgid",
            "0",
            "--net",
            "--fork",
            sys.executable,
            "-I",
            str(staged_script),
            "--inside",
        ]
        child = subprocess.Popen(
            command, stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=env,
            start_new_session=True, pass_fds=(parent_netns_fd,),
        )
        try:
            stdout, stderr = child.communicate(timeout=40)
            returncode = child.returncode
        except subprocess.TimeoutExpired:
            try:
                os.killpg(child.pid, signal.SIGKILL)
            except OSError as exc:
                print(f"WARNING: process-group kill failed: {exc}", file=sys.stderr)
            try:
                stdout, stderr = child.communicate(timeout=5)
                print(stdout.decode("utf-8", errors="replace"), end="")
                print(stderr.decode("utf-8", errors="replace"), file=sys.stderr, end="")
            except subprocess.TimeoutExpired:
                child.kill()
                fail(
                    "outer watchdog expired; pipes still held by descendants, "
                    "cleanup uncertain (not waited indefinitely)"
                )
            fail(
                "outer watchdog expired; process-group termination was best effort; "
                "temporary directories under /tmp may remain (subordinate-owned UIDs)"
            )
        finally:
            os.close(parent_netns_fd)
    stdout = stdout.decode("utf-8", errors="replace")
    stderr = stderr.decode("utf-8", errors="replace")
    print(stdout, end="")
    if stderr:
        print(stderr, file=sys.stderr, end="")
    return returncode


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except Exception as exc:
        print(f"FAIL: {exc}", file=sys.stderr)
        raise SystemExit(1)
