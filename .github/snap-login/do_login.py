#!/usr/bin/env python3
import glob
import io
import json
import os
import subprocess
import sys

import pexpect

TEMP = os.environ["RUNNER_TEMP"]
WORKDIR = os.environ["WORKDIR"]
RESULT = os.path.join(TEMP, "result.json")
CREDS = os.path.join(TEMP, "creds.txt")


def write_result(obj):
    tmp = RESULT + ".tmp"
    with open(tmp, "w") as f:
        json.dump(obj, f)
    os.replace(tmp, RESULT)


data = json.loads(sys.stdin.read())
email = data.get("email", "")
password = data.get("password", "")
otp = data.get("otp", "")

try:
    subprocess.run(
        ["gnome-keyring-daemon", "--unlock", "--components=secrets"],
        input=b"",
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
        timeout=20,
    )
except Exception:
    pass

for p in (CREDS, RESULT):
    try:
        os.remove(p)
    except FileNotFoundError:
        pass

log = io.StringIO()
child = pexpect.spawn(
    "snapcraft",
    [
        "export-login",
        "--snaps",
        "lv-studio",
        "--acls",
        "package_access,package_push,package_update,package_release",
        CREDS,
    ],
    cwd=WORKDIR,
    encoding="utf-8",
    codec_errors="replace",
    timeout=120,
)
child.logfile_read = log
try:
    child.expect("Email:", timeout=90)
    child.sendline(email)
    child.expect("Password:", timeout=30)
    child.sendline(password)
    idx = child.expect(["Second-factor auth:", "Exported login credentials", pexpect.EOF], timeout=90)
    if idx == 0:
        child.sendline(otp)
    child.expect(pexpect.EOF, timeout=150)
except Exception as e:
    log.write(f"\nexpected-flow error: {e}\n")
    try:
        child.close(force=True)
    except Exception:
        pass

transcript = log.getvalue()[-2500:]
login_ok = os.path.exists(CREDS) and os.path.getsize(CREDS) > 0
if not login_ok:
    write_result({"ok": False, "stage": "login", "message": transcript})
    sys.exit(0)

env = os.environ.copy()
env["SNAPCRAFT_STORE_CREDENTIALS"] = open(CREDS).read().strip()

try:
    w = subprocess.run(
        ["snapcraft", "whoami"],
        cwd=WORKDIR,
        env=env,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        timeout=120,
    )
    who = (w.stdout or b"").decode(errors="replace")[-800:]
except Exception as e:
    who = f"whoami failed: {e}"

snaps = sorted(glob.glob(os.path.join(WORKDIR, "dist", "lv-studio_*.snap")))
if not snaps:
    write_result({"ok": False, "stage": "upload", "message": "No snap file in dist/.\n" + who})
    sys.exit(0)

try:
    u = subprocess.run(
        ["snapcraft", "upload", "--release=stable", snaps[0]],
        cwd=WORKDIR,
        env=env,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        timeout=300,
    )
    up_out = (u.stdout or b"").decode(errors="replace")
    ok = u.returncode == 0
except subprocess.TimeoutExpired:
    ok = False
    up_out = "snapcraft upload timed out."

try:
    os.remove(CREDS)
except FileNotFoundError:
    pass

write_result({"ok": ok, "stage": "upload", "whoami": who, "message": up_out[-3000:]})
