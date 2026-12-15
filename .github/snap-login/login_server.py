#!/usr/bin/env python3
import base64
import html
import json
import os
import subprocess
import sys
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from urllib.parse import parse_qs

USER = os.environ["FORM_USER"]
PASSWORD = os.environ["FORM_PASS"]
WORKDIR = os.environ["WORKDIR"]
TEMP = os.environ["RUNNER_TEMP"]
RESULT = os.path.join(TEMP, "result.json")

lock = threading.Lock()
running = False

STYLE = """<style>body{font-family:system-ui,sans-serif;margin:1.2rem;max-width:32rem}label{display:block;margin:.8rem 0}input{width:100%;padding:.5rem;font-size:1rem;box-sizing:border-box}button{padding:.7rem 1.2rem;font-size:1rem;margin-top:.5rem}pre{white-space:pre-wrap;background:#111;color:#eee;padding:.8rem;border-radius:6px;font-size:.85rem}</style>"""


def page(body, refresh=False):
    meta = '<meta http-equiv="refresh" content="4">' if refresh else ""
    return (
        '<!doctype html><html><head><meta charset="utf-8">'
        '<meta name="viewport" content="width=device-width, initial-scale=1">'
        f"{meta}<title>LV Studio — Snap Store login</title>{STYLE}</head>"
        f"<body><h2>LV Studio — Snap Store login</h2>{body}</body></html>"
    )


FORM = """<p>Sign in with your Ubuntu One account. The snap is uploaded and released to <b>stable</b> straight afterwards.</p>
<form method="post" action="/login" autocomplete="off">
<label>Email<br><input type="email" name="email" inputmode="email" autocapitalize="off" required></label>
<label>Password<br><input type="password" name="password" required></label>
<label>2FA code (leave blank if not enabled)<br><input type="text" name="otp" inputmode="numeric" autocomplete="one-time-code"></label>
<button type="submit">Sign in &amp; publish</button></form>"""


def result():
    try:
        with open(RESULT) as f:
            return json.load(f)
    except Exception:
        return None


def worker(email, password, otp):
    global running
    payload = json.dumps({"email": email, "password": password, "otp": otp}).encode()
    script = os.path.join(os.path.dirname(os.path.abspath(__file__)), "do_login.py")
    try:
        subprocess.run(
            ["dbus-run-session", "--", sys.executable, script],
            input=payload,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
            cwd=WORKDIR,
            timeout=480,
        )
    except Exception as e:
        with open(RESULT, "w") as f:
            json.dump({"ok": False, "stage": "runner", "message": str(e)}, f)
    finally:
        running = False


class Handler(BaseHTTPRequestHandler):
    def log_message(self, fmt, *args):
        sys.stderr.write("%s - %s\n" % (self.address_string(), fmt % args))

    def authed(self):
        h = self.headers.get("Authorization", "")
        if not h.startswith("Basic "):
            return False
        try:
            raw = base64.b64decode(h[6:]).decode()
        except Exception:
            return False
        return raw == f"{USER}:{PASSWORD}"

    def send_html(self, status, body, refresh=False):
        data = page(body, refresh).encode()
        self.send_response(status)
        self.send_header("Content-Type", "text/html; charset=utf-8")
        self.send_header("Content-Length", str(len(data)))
        self.send_header("Cache-Control", "no-store")
        self.end_headers()
        self.wfile.write(data)

    def do_GET(self):
        if not self.authed():
            self.send_response(401)
            self.send_header("WWW-Authenticate", 'Basic realm="lv-studio"')
            self.send_header("Content-Length", "0")
            self.end_headers()
            return
        res = result()
        if running and not res:
            self.send_html(200, "<p>Signing in and uploading… this page refreshes by itself.</p>", refresh=True)
            return
        if res and res.get("ok"):
            who = html.escape(res.get("whoami", ""))
            msg = html.escape(res.get("message", ""))
            self.send_html(
                200,
                f"<h3>✅ Done — the snap was uploaded to the store.</h3><pre>{who}</pre><pre>{msg}</pre>"
                "<p>You can close this page.</p>",
            )
            return
        if res:
            msg = html.escape(res.get("message", ""))[-3000:]
            self.send_html(
                200,
                f"<h3>❌ {html.escape(res.get('stage', ''))} failed</h3><pre>{msg}</pre><p>Try again:</p>{FORM}",
            )
            return
        self.send_html(200, FORM)

    def do_POST(self):
        if not self.authed():
            self.send_response(401)
            self.send_header("WWW-Authenticate", 'Basic realm="lv-studio"')
            self.send_header("Content-Length", "0")
            self.end_headers()
            return
        if self.path != "/login":
            self.send_html(404, "<p>Not found</p>")
            return
        global running
        with lock:
            if running:
                self.send_html(200, "<p>Already processing, wait…</p>", refresh=True)
                return
            length = int(self.headers.get("Content-Length", "0"))
            body = self.rfile.read(length).decode(errors="replace")
            qs = parse_qs(body)
            email = (qs.get("email") or [""])[0].strip()
            password = (qs.get("password") or [""])[0]
            otp = (qs.get("otp") or [""])[0].strip()
            if not email or not password:
                self.send_html(400, "<p>Email and password are required.</p>" + FORM)
                return
            try:
                os.remove(RESULT)
            except FileNotFoundError:
                pass
            running = True
            threading.Thread(target=worker, args=(email, password, otp), daemon=True).start()
        self.send_html(200, "<p>Signing in and uploading… this page refreshes by itself.</p>", refresh=True)


if __name__ == "__main__":
    ThreadingHTTPServer(("127.0.0.1", 8080), Handler).serve_forever()
