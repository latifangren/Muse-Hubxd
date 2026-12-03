#!/usr/bin/env python3
"""Native-only smoke test; run under xvfb-run + dbus-run-session.

Requires the test-fixture feature build, Python stdlib, libX11/libXtst and ffmpeg.
No browser automation driver, production credentials, or real user profile is used.
"""
import argparse
import ctypes as C
import ctypes.util
import json
import os
from pathlib import Path
import re
import signal
import subprocess
import tempfile
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from urllib.parse import urlsplit

FIXTURES = Path(__file__).with_name("fixtures")
DEFAULT_BINARY = Path(__file__).resolve().parents[1] / "src-tauri/target/debug/muse-hub-desktop"


class X11:
    """Use the window manager close protocol, not SIGTERM, for persistence proof."""
    def __init__(self):
        self.lib = C.CDLL(ctypes.util.find_library("X11") or "libX11.so.6")
        signatures = {
            "XOpenDisplay": ([C.c_char_p], C.c_void_p),
            "XDefaultRootWindow": ([C.c_void_p], C.c_ulong),
            "XQueryTree": ([C.c_void_p, C.c_ulong, C.POINTER(C.c_ulong),
                            C.POINTER(C.c_ulong), C.POINTER(C.POINTER(C.c_ulong)),
                            C.POINTER(C.c_uint)], C.c_int),
            "XFetchName": ([C.c_void_p, C.c_ulong, C.POINTER(C.c_void_p)], C.c_int),
            "XFree": ([C.c_void_p], C.c_int),
            "XInternAtom": ([C.c_void_p, C.c_char_p, C.c_int], C.c_ulong),
            "XSendEvent": ([C.c_void_p, C.c_ulong, C.c_int, C.c_long, C.c_void_p], C.c_int),
            "XFlush": ([C.c_void_p], C.c_int),
            "XSync": ([C.c_void_p, C.c_int], C.c_int),
            "XRaiseWindow": ([C.c_void_p, C.c_ulong], C.c_int),
            "XSetInputFocus": ([C.c_void_p, C.c_ulong, C.c_int, C.c_ulong], C.c_int),
            "XKeysymToKeycode": ([C.c_void_p, C.c_ulong], C.c_ubyte),
            "XCloseDisplay": ([C.c_void_p], C.c_int),
        }
        for name, (args, result) in signatures.items():
            fn = getattr(self.lib, name)
            fn.argtypes, fn.restype = args, result
        self.display = self.lib.XOpenDisplay(None)
        if not self.display:
            raise RuntimeError("No X11 DISPLAY; run with xvfb-run")

    def windows(self):
        result = []

        def visit(window, depth=0):
            name = C.c_void_p()
            if self.lib.XFetchName(self.display, window, C.byref(name)) and name.value:
                result.append({"id": window, "title": C.string_at(name).decode("utf-8", "replace")})
                self.lib.XFree(name)
            root, parent, count = C.c_ulong(), C.c_ulong(), C.c_uint()
            children = C.POINTER(C.c_ulong)()
            if depth < 6 and self.lib.XQueryTree(self.display, window, C.byref(root),
                                               C.byref(parent), C.byref(children), C.byref(count)):
                ids = [children[i] for i in range(count.value)]
                if children:
                    self.lib.XFree(children)
                for child in ids:
                    visit(child, depth + 1)
        visit(self.lib.XDefaultRootWindow(self.display))
        return result

    def match(self, pattern=None, window_id=None):
        if window_id is not None:
            if pattern is not None:
                raise ValueError("Specify either a title pattern or windowId, not both")
            if type(window_id) is not int or not 0 < window_id <= 0xffffffff:
                raise ValueError("windowId must be a positive 32-bit integer")
            matches = [w for w in self.windows() if w["id"] == window_id]
        else:
            if not isinstance(pattern, str) or not pattern:
                raise ValueError("A title pattern or windowId is required")
            matches = [w for w in self.windows() if re.search(pattern, w["title"])]
        if len(matches) != 1:
            raise RuntimeError(f"Expected one native window matching {pattern or window_id!r}: {matches}")
        if window_id is not None and matches[0]["title"] not in {"Muse", "Harness A", "Harness B"}:
            raise ValueError("windowId must identify a native fixture account or popup")
        return matches[0]

    def key(self, pattern, key, window_id=None):
        if key not in {"d", "b", "n"}:
            raise ValueError("Only fixture popup shortcuts d/b/n are allowed")
        window = self.match(pattern, window_id)
        xtst = C.CDLL(ctypes.util.find_library("Xtst") or "libXtst.so.6")
        xtst.XTestFakeKeyEvent.argtypes = [C.c_void_p, C.c_uint, C.c_int, C.c_ulong]
        xtst.XTestFakeKeyEvent.restype = C.c_int
        code = self.lib.XKeysymToKeycode(self.display, ord(key))
        if not code:
            raise RuntimeError(f"X11 has no keycode for {key!r}")
        self.lib.XRaiseWindow(self.display, window["id"])
        self.lib.XSetInputFocus(self.display, window["id"], 2, 0)
        self.lib.XSync(self.display, 0)
        time.sleep(0.15)
        for pressed in (1, 0):
            if not xtst.XTestFakeKeyEvent(self.display, code, pressed, 10):
                raise RuntimeError("XTestFakeKeyEvent failed")
        self.lib.XSync(self.display, 0)
        return dict(window, key=key, transport="XTestFakeKeyEvent")

    def close(self, pattern):
        window = self.match(pattern)
        self.close_window(window["id"])
        return window

    def close_window(self, window_id):
        class Data(C.Union):
            _fields_ = [("b", C.c_char * 20), ("s", C.c_short * 10), ("l", C.c_long * 5)]

        class ClientMessage(C.Structure):
            _fields_ = [("type", C.c_int), ("serial", C.c_ulong), ("send_event", C.c_int),
                        ("display", C.c_void_p), ("window", C.c_ulong),
                        ("message_type", C.c_ulong), ("format", C.c_int), ("data", Data)]

        # XEvent is a union padded to 24 native longs.
        event = (C.c_long * 24)()
        message = C.cast(event, C.POINTER(ClientMessage)).contents
        message.type, message.send_event = 33, 1
        message.display, message.window = self.display, window_id
        message.message_type = self.lib.XInternAtom(self.display, b"WM_PROTOCOLS", 0)
        message.format = 32
        message.data.l[0] = self.lib.XInternAtom(self.display, b"WM_DELETE_WINDOW", 0)
        if not self.lib.XSendEvent(self.display, message.window, 0, 0, C.byref(event)):
            raise RuntimeError("XSendEvent failed")
        self.lib.XFlush(self.display)


class FixtureServer(ThreadingHTTPServer):
    daemon_threads = True

    def __init__(self, output, native_actions=True):
        super().__init__(("127.0.0.1", 0), Handler)
        self.output, self.native_actions = output, native_actions
        self.lock = threading.Lock()
        self.state = {"events": [], "assignment": {}, "context": {}, "phase": 1}

    def record(self, event):
        with self.lock:
            event = dict(event, received=time.monotonic())
            self.state["events"].append(event)
            with (self.output / "events.jsonl").open("a") as stream:
                stream.write(json.dumps(event, ensure_ascii=False) + "\n")

    def action(self, data):
        if not self.native_actions:
            raise RuntimeError("Native actions disabled in self-check")
        x11 = X11()
        try:
            if data["action"] == "windows":
                return x11.windows()
            if data["action"] == "close":
                return x11.close(data["pattern"])
            if data["action"] == "key":
                return x11.key(data.get("pattern"), data["key"], data.get("windowId"))
            if data["action"] != "capture":
                raise ValueError("Unknown action")
            label = data["label"]
            if label not in {"dashboard", "accounts", "restart", "failure"}:
                raise ValueError("Unknown screenshot label")
            inventory = x11.windows()
            (self.output / f"{label}-windows.json").write_text(json.dumps(inventory, indent=2))
            command = ["ffmpeg", "-hide_banner", "-loglevel", "error", "-y", "-f", "x11grab",
                       "-video_size", "1366x900", "-i", os.environ["DISPLAY"],
                       "-frames:v", "1", str(self.output / f"{label}.png")]
            subprocess.run(command, check=True, capture_output=True, timeout=15)
            return inventory
        finally:
            x11.lib.XCloseDisplay(x11.display)


class Handler(BaseHTTPRequestHandler):
    def log_message(self, *_):
        pass

    def reply(self, data, status=200, content_type="application/json"):
        body = data.encode() if isinstance(data, str) else json.dumps(data).encode()
        self.send_response(status)
        self.send_header("Content-Type", content_type)
        self.send_header("Access-Control-Allow-Origin", "*")
        self.send_header("Access-Control-Allow-Headers", "Content-Type")
        self.send_header("Access-Control-Allow-Methods", "GET, POST, OPTIONS")
        self.send_header("Cache-Control", "no-store")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_OPTIONS(self):
        self.reply({})

    def do_GET(self):
        path = urlsplit(self.path).path
        if path in {"/account", "/popup"}:
            self.reply((FIXTURES / "account.html").read_text(), content_type="text/html; charset=utf-8")
        elif path == "/fixture.js":
            self.reply((FIXTURES / "account.js").read_text(), content_type="text/javascript")
        elif path in {"/state", "/assignment"}:
            with self.server.lock:
                self.reply(self.server.state if path == "/state" else self.server.state["assignment"])
        else:
            self.reply({"error": "not found"}, 404)

    def do_POST(self):
        try:
            length = int(self.headers.get("Content-Length", "0"))
            if not 0 < length <= 262144:
                raise ValueError("Invalid body size")
            data = json.loads(self.rfile.read(length))
            path = urlsplit(self.path).path
            if path == "/report":
                self.server.record(data)
                result = {"ok": True}
            elif path in {"/assignment", "/context"}:
                with self.server.lock:
                    self.server.state[path[1:]] = data
                result = {"ok": True}
            elif path == "/action":
                result = self.server.action(data)
            else:
                return self.reply({"error": "not found"}, 404)
            self.reply(result)
        except Exception as error:
            self.reply({"error": str(error)}, 500)


def run(args, output):
    server = FixtureServer(output)
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    process = None
    groups = []
    result = {"status": "failed", "output": str(output), "phases": [],
              "scope": "Synthetic browser storage, not Muse authentication", "cleanup": []}
    try:
        binary = Path(args.binary).expanduser().resolve(strict=True)
        environment = os.environ.copy()
        # Reuse only this run's isolated profile across the two native launches.
        for key in ("XDG_DATA_HOME", "XDG_CONFIG_HOME", "XDG_CACHE_HOME", "HOME"):
            directory = output / key.lower()
            directory.mkdir()
            environment[key] = str(directory)
        environment["MUSE_HUB_TEST_URL"] = f"http://127.0.0.1:{server.server_port}/account"
        base = f"http://127.0.0.1:{server.server_port}"
        for phase in (1, 2):
            with server.lock:
                server.state["phase"] = phase
            driver = output / f"driver-{phase}.js"
            driver.write_text(f"window.__SMOKE__ = {json.dumps({'base': base, 'phase': phase})};\n" +
                              (FIXTURES / "dashboard.js").read_text())
            environment["MUSE_HUB_TEST_DRIVER"] = str(driver)
            with (output / f"native-{phase}.log").open("wb") as log:
                process = subprocess.Popen([str(binary)], env=environment, stdout=log,
                                           stderr=subprocess.STDOUT, start_new_session=True)
                groups.append(process.pid)
                deadline = time.monotonic() + args.timeout
                while time.monotonic() < deadline:
                    with server.lock:
                        events = list(server.state["events"])
                    failures = [e for e in events if e.get("kind") == "failure"]
                    if failures:
                        raise RuntimeError(f"Driver/fixture failed: {failures[-1]}")
                    if any(e.get("kind") == "done" and e.get("phase") == phase for e in events):
                        break
                    if process.poll() is not None:
                        raise RuntimeError(f"Native exited early ({process.returncode}); see native-{phase}.log")
                    time.sleep(0.15)
                else:
                    raise TimeoutError(f"Phase {phase} exceeded {args.timeout}s")
                x11 = X11()
                try:
                    closed = x11.close(r"(?i)^Muse\s*Hub(?:\s*[-–—|:]\s*(?:Dashboard|Akun))?$")
                finally:
                    x11.lib.XCloseDisplay(x11.display)
                code = process.wait(timeout=25)
                if code != 0:
                    raise RuntimeError(f"Native graceful exit returned {code}")
                # Do not start a second writer while a webview helper is still flushing.
                end = time.monotonic() + 10
                while True:
                    try:
                        os.killpg(process.pid, 0)
                    except ProcessLookupError:
                        break
                    if time.monotonic() >= end:
                        raise TimeoutError("Native helper group survived graceful shutdown")
                    time.sleep(0.1)
                # The HTTP server outlives native shutdown, so orphaned views remain observable.
                time.sleep(1)
                with server.lock:
                    heartbeat_count = sum(e.get("kind") == "heartbeat" for e in server.state["events"])
                time.sleep(1.6)
                with server.lock:
                    if sum(e.get("kind") == "heartbeat" for e in server.state["events"]) != heartbeat_count:
                        raise RuntimeError("Fixture heartbeats survived dashboard shutdown")
                windows = server.action({"action": "windows"})
                remaining = [w for w in windows if re.search(
                    r"(?i)^Muse\s*Hub(?:\s*[-–—|:]\s*(?:Dashboard|Akun))?$|^Harness [AB]$|^Muse$", w["title"])]
                if remaining:
                    raise RuntimeError(f"Native windows survived dashboard shutdown: {remaining}")
                (output / f"shutdown-{phase}-windows.json").write_text(json.dumps(windows, indent=2))
                server.record({"kind": "dashboard-shutdown", "phase": phase,
                               "heartbeatCount": heartbeat_count, "remainingNativeWindows": remaining})
                result["phases"].append({"phase": phase, "exit": code, "closed": closed,
                                         "remainingNativeWindows": remaining, "heartbeatCount": heartbeat_count,
                                         "shutdown": "WM_DELETE_WINDOW, no termination signal"})
                process = None
        result["status"] = "passed"
    except Exception as error:
        result["error"] = f"{type(error).__name__}: {error}"
        if process is not None:
            try:
                result["failure_windows"] = server.action({"action": "capture", "label": "failure"})
            except Exception as capture_error:
                result["capture_error"] = str(capture_error)
    finally:
        if process is not None and process.poll() is None:
            os.killpg(process.pid, signal.SIGTERM)
            try:
                process.wait(timeout=5)
            except subprocess.TimeoutExpired:
                os.killpg(process.pid, signal.SIGKILL)
                process.wait(timeout=5)
            result["cleanup"].append("Forced process-group cleanup after failure; NOT persistence evidence")
        # Reap leftover webview subprocesses even if their native parent exited.
        for group in groups:
            try:
                os.killpg(group, signal.SIGKILL)
                result["cleanup"].append(f"Reaped leftover native process group {group}")
            except ProcessLookupError:
                pass
        server.shutdown()
        server.server_close()
        thread.join(timeout=5)
        result["events"] = server.state["events"]
        (output / "result.json").write_text(json.dumps(result, indent=2, ensure_ascii=False))
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, default=DEFAULT_BINARY)
    parser.add_argument("--output", type=Path)
    parser.add_argument("--timeout", type=float, default=180, help="Deadline per native launch, seconds")
    args = parser.parse_args()
    if args.timeout <= 0:
        parser.error("--timeout must be positive")
    # Never reuse an existing output/profile directory accidentally.
    output = (args.output.expanduser().resolve() if args.output else
              Path(tempfile.mkdtemp(prefix="muse-multiaccount-validation-")))
    if args.output:
        output.mkdir(parents=True, exist_ok=False)
    result = run(args, output)
    print(json.dumps({"status": result["status"], "output": str(output), "error": result.get("error")}))
    return 0 if result["status"] == "passed" else 1


if __name__ == "__main__":
    raise SystemExit(main())
