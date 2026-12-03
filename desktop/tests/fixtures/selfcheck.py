"""Local HTTP-only checks; does not launch a native application or X11 client."""
from contextlib import redirect_stdout
import importlib.util
import io
import json
from pathlib import Path
import sys
import tempfile
import threading
import unittest
from unittest.mock import MagicMock, patch
from urllib.error import HTTPError
from urllib.request import Request, urlopen

spec = importlib.util.spec_from_file_location("headless_smoke", Path(__file__).parents[1] / "headless_smoke.py")
harness = importlib.util.module_from_spec(spec)
spec.loader.exec_module(harness)


class FixtureChecks(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix="muse-fixture-selfcheck-")
        self.server = harness.FixtureServer(Path(self.temp.name), native_actions=False)
        self.thread = threading.Thread(target=self.server.serve_forever, daemon=True)
        self.thread.start()
        self.base = f"http://127.0.0.1:{self.server.server_port}"

    def tearDown(self):
        self.server.shutdown()
        self.server.server_close()
        self.thread.join(timeout=5)
        self.temp.cleanup()

    def request(self, path, data=None, method=None):
        request = Request(self.base + path, data=None if data is None else json.dumps(data).encode(), method=method)
        return urlopen(request, timeout=3)

    def test_loopback_routes_and_cors(self):
        self.assertEqual(self.server.server_address[0], "127.0.0.1")
        for path, expected in [("/account", b"fixture.js"), ("/popup?blank=1", b"fixture.js"),
                               ("/fixture.js", b"create_account")]:
            with self.request(path) as response:
                self.assertEqual(response.headers["Access-Control-Allow-Origin"], "*")
                self.assertIn(expected, response.read())
        with self.request("/report", method="OPTIONS") as response:
            self.assertEqual(response.status, 200)
        with self.assertRaises(HTTPError) as error:
            self.request("/../headless_smoke.py")
        self.assertEqual(error.exception.code, 404)

    def test_assignment_context_and_durable_report(self):
        for path, data in [("/assignment", {"marker": "A", "cycle": "selfcheck"}),
                           ("/context", {"a": "synthetic-id"}),
                           ("/report", {"kind": "ready", "marker": "A"})]:
            with self.request(path, data) as response:
                self.assertTrue(json.load(response)["ok"])
        with self.request("/state") as response:
            state = json.load(response)
        self.assertEqual(state["assignment"]["marker"], "A")
        self.assertEqual(state["context"]["a"], "synthetic-id")
        self.assertEqual(state["events"][0]["kind"], "ready")
        recorded = json.loads((Path(self.temp.name) / "events.jsonl").read_text())
        self.assertIn("received", recorded)
        with self.assertRaises(HTTPError) as error:
            self.request("/action", {"action": "windows"})
        self.assertEqual(error.exception.code, 500)

    def test_failure_capture_label_without_x11(self):
        self.server.native_actions = True
        x11 = MagicMock()
        x11.windows.return_value = [{"id": 123, "title": "self-check only"}]
        with patch.object(harness, "X11", return_value=x11), \
                patch.object(harness.subprocess, "run") as capture, \
                patch.dict(harness.os.environ, {"DISPLAY": ":selfcheck"}):
            windows = self.server.action({"action": "capture", "label": "failure"})
            self.assertEqual(windows, x11.windows.return_value)
            command = capture.call_args.args[0]
            self.assertEqual(command[0], "ffmpeg")
            self.assertEqual(command[-1], str(Path(self.temp.name) / "failure.png"))
            inventory = json.loads((Path(self.temp.name) / "failure-windows.json").read_text())
            self.assertEqual(inventory, windows)
            with self.assertRaisesRegex(ValueError, "Unknown screenshot label"):
                self.server.action({"action": "capture", "label": "../invalid"})
            self.assertEqual(capture.call_count, 1)

    def test_native_key_action_dispatch(self):
        self.server.native_actions = True
        x11 = MagicMock()
        x11.key.return_value = {"id": 123, "key": "d"}
        with patch.object(harness, "X11", return_value=x11):
            with self.request("/action", {"action": "key", "pattern": "^Harness A$", "key": "d"}) as response:
                self.assertEqual(json.load(response)["id"], 123)
            x11.key.assert_called_once_with("^Harness A$", "d", None)
            with self.request("/action", {"action": "key", "windowId": 123, "key": "n"}) as response:
                self.assertEqual(json.load(response)["id"], 123)
            self.assertEqual(x11.key.call_args.args, (None, "n", 123))
            self.assertEqual(x11.lib.XCloseDisplay.call_count, 2)

    def test_xtest_focus_and_press_release_without_display(self):
        x11 = harness.X11.__new__(harness.X11)
        x11.lib, x11.display = MagicMock(), 456
        x11.windows = lambda: [{"id": 123, "title": "Muse"}, {"id": 789, "title": "Harness A"}]
        x11.lib.XKeysymToKeycode.return_value = 57
        xtst = MagicMock()
        xtst.XTestFakeKeyEvent.return_value = 1
        with patch.object(harness.C, "CDLL", return_value=xtst), \
                patch.object(harness.ctypes.util, "find_library", return_value="mock-Xtst"), \
                patch.object(harness.time, "sleep"):
            result = x11.key(None, "n", window_id=123)
            self.assertEqual(result["transport"], "XTestFakeKeyEvent")
            x11.lib.XRaiseWindow.assert_called_once_with(456, 123)
            x11.lib.XSetInputFocus.assert_called_once_with(456, 123, 2, 0)
            self.assertEqual([call.args for call in xtst.XTestFakeKeyEvent.call_args_list],
                             [(456, 57, 1, 10), (456, 57, 0, 10)])
            x11.key("^Harness A$", "d")
            self.assertEqual(x11.lib.XSetInputFocus.call_args.args, (456, 789, 2, 0))
            with self.assertRaisesRegex(ValueError, "shortcuts"):
                x11.key(None, "x", window_id=123)

    def test_window_id_validation_and_ambiguous_popup_titles(self):
        x11 = harness.X11.__new__(harness.X11)
        x11.windows = lambda: [{"id": 123, "title": "Muse"}, {"id": 124, "title": "Muse"},
                              {"id": 125, "title": "Harness A"}, {"id": 126, "title": "unrelated"}]
        self.assertEqual(x11.match("^Harness A$")["id"], 125)
        self.assertEqual(x11.match(window_id=124)["id"], 124)
        with self.assertRaisesRegex(RuntimeError, "Expected one native window"):
            x11.match("^Muse$")
        with self.assertRaisesRegex(RuntimeError, "Expected one native window"):
            x11.match(window_id=999)
        with self.assertRaisesRegex(ValueError, "fixture account or popup"):
            x11.match(window_id=126)
        with self.assertRaisesRegex(ValueError, "not both"):
            x11.match("^Muse$", window_id=123)
        with self.assertRaisesRegex(ValueError, "required"):
            x11.match()
        for invalid in [True, 0, -1, 2**32, "123", 1.5]:
            with self.subTest(window_id=invalid), self.assertRaisesRegex(ValueError, "32-bit integer"):
                x11.match(window_id=invalid)


class CliChecks(unittest.TestCase):
    def test_default_binary_is_anchored_and_output_uses_standard_temp(self):
        with tempfile.TemporaryDirectory() as temp, patch.object(sys, "argv", ["headless_smoke.py"]), \
                patch.object(harness.tempfile, "mkdtemp", return_value=temp) as mkdtemp, \
                patch.object(harness, "run", return_value={"status": "passed"}) as run, redirect_stdout(io.StringIO()):
            self.assertEqual(harness.main(), 0)
            args, output = run.call_args.args
            self.assertEqual(args.binary, Path(__file__).resolve().parents[2] /
                             "src-tauri/target/debug/muse-hub-desktop")
            self.assertEqual(output, Path(temp))
            mkdtemp.assert_called_once_with(prefix="muse-multiaccount-validation-")

    def test_explicit_binary_stays_relative_and_output_is_created(self):
        with tempfile.TemporaryDirectory() as temp:
            output = Path(temp) / "evidence"
            with patch.object(sys, "argv", ["headless_smoke.py", "--binary", "relative/app", "--output", str(output)]), \
                    patch.object(harness, "run", return_value={"status": "passed"}) as run, redirect_stdout(io.StringIO()):
                self.assertEqual(harness.main(), 0)
                args, actual_output = run.call_args.args
                self.assertEqual(args.binary, Path("relative/app"))
                self.assertEqual(actual_output, output.resolve())
                self.assertTrue(actual_output.is_dir())


if __name__ == "__main__":
    unittest.main()
