#!/usr/bin/env python3
"""Exercise the LDAP example with a private local OpenLDAP server and mock Fleet."""

import os
import secrets
import shutil
import socket
import ssl
import subprocess
import tempfile
import time
from pathlib import Path


def run(root):
    slapd = shutil.which("slapd")
    if not slapd or not shutil.which("slapadd"):
        raise SystemExit("Add OpenLDAP slapd and slapadd to PATH.")
    schema = next(
        (
            p
            for p in (
                Path("/etc/ldap/schema"),
                Path("/opt/homebrew/etc/openldap/schema"),
                Path("/usr/local/etc/openldap/schema"),
                Path("/etc/openldap/schema"),
            )
            if (p / "core.schema").is_file()
        ),
        None,
    )
    if not schema:
        raise SystemExit("Install OpenLDAP schemas first.")
    password = secrets.token_urlsafe(32)
    cert = root / "cert.pem"
    key = root / "key.pem"
    subprocess.run(
        [
            "openssl",
            "req",
            "-x509",
            "-newkey",
            "rsa:2048",
            "-nodes",
            "-days",
            "1",
            "-subj",
            "/CN=localhost",
            "-addext",
            "subjectAltName=DNS:localhost,IP:127.0.0.1",
            "-addext",
            "extendedKeyUsage=serverAuth",
            "-keyout",
            key,
            "-out",
            cert,
        ],
        check=True,
        stderr=subprocess.PIPE,
    )

    (root / "db").mkdir()
    config = root / "slapd.conf"
    config.touch(mode=0o600)
    config.write_text(f"""include {schema}/core.schema
include {schema}/cosine.schema
include {schema}/inetorgperson.schema
include {schema}/nis.schema
pidfile "{root}/slapd.pid"
argsfile "{root}/slapd.args"
TLSCertificateFile "{cert}"
TLSCertificateKeyFile "{key}"
TLSCACertificateFile "{cert}"
database ldif
suffix "dc=example,dc=test"
rootdn "cn=admin,dc=example,dc=test"
rootpw {password}
directory "{root}/db"
""")
    entries = root / "data.ldif"
    entries.write_text("""dn: dc=example,dc=test
objectClass: domain
dc: example

dn: uid=fixture,dc=example,dc=test
objectClass: inetOrgPerson
uid: fixture
cn: Test User
sn: User
mail: User1@Example.TEST

dn: cn=admins,dc=example,dc=test
objectClass: posixGroup
cn: admins
gidNumber: 1001
memberUid: fixture
""")
    subprocess.run(["slapadd", "-f", config, "-l", entries], check=True)
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        addr = sock.getsockname()
    url = f"ldaps://127.0.0.1:{addr[1]}"
    tls = ssl.create_default_context(cafile=str(cert))
    # Keep slapd in the foreground and report essential diagnostics only.
    with subprocess.Popen([slapd, "-d", "32768", "-f", config, "-h", url]) as server:
        try:
            for _ in range(100):
                if server.poll() is not None:
                    raise SystemExit("Test slapd failed to start")
                try:
                    with socket.create_connection(addr, timeout=1) as conn:
                        tls.wrap_socket(conn, server_hostname="localhost").close()
                    break
                except ConnectionRefusedError:
                    time.sleep(0.05)
            else:
                raise SystemExit("Test slapd did not become ready")
            summary = subprocess.run(
                [
                    "cargo",
                    "test",
                    "--locked",
                    "--example",
                    "ldap_group_user_sync",
                    "--",
                    "--ignored",
                    "--exact",
                    "tests::local_ldaps_sync",
                ],
                env=dict(
                    os.environ,
                    TEST_LDAPS_PORT=str(addr[1]),
                    TEST_LDAPS_CERT=str(cert),
                    TEST_LDAPS_PASSWORD=password,
                ),
                check=False,
                text=True,
                stdout=subprocess.PIPE,
            )
            print(summary.stdout, end="", flush=True)
            summary.check_returncode()
            if "1 passed" not in summary.stdout:
                raise SystemExit("The LDAPS test did not run")
        finally:
            server.terminate()


if __name__ == "__main__":
    # Ubuntu confines slapd to specific paths. Its AppArmor profile permits
    # private test databases in /var/tmp, but excludes the usual /tmp.
    parent = "/var/tmp" if Path("/etc/apparmor.d/usr.sbin.slapd").exists() else None
    with tempfile.TemporaryDirectory(prefix="fleet-ldaps-", dir=parent) as tmp:
        run(Path(tmp))
