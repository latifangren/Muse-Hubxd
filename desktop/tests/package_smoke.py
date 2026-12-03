#!/usr/bin/env python3
"""Install and launch the release .deb on a disposable GitHub-hosted Linux runner.

Run under xvfb-run with a private D-Bus session; requires x11-utils and libX11.
Only the local dashboard is exercised. Do not use on a developer machine.
"""
import argparse
import json
import os
from pathlib import Path
import re
import signal
import subprocess
import tempfile
import time

from headless_smoke import X11

PACKAGE_NAME = "muse-hub"
BINARY = Path("/usr/bin/muse-hub-desktop")
CONFIG = Path(__file__).resolve().parents[1] / "src-tauri/tauri.conf.json"
DASHBOARD_TITLE = "Muse Hub"


def command(*args):
    return subprocess.check_output(args, text=True, timeout=10, env={**os.environ, "LC_ALL": "C"})


def install(package, output, result, config):
    fields = dict(line.split(": ", 1) for line in
                  command("dpkg-deb", "-f", str(package), "Package", "Version", "Architecture").splitlines())
    result["package"] = fields
    if fields != {"Package": PACKAGE_NAME, "Version": config["version"], "Architecture": "amd64"}:
        raise RuntimeError(f"Unexpected Debian package metadata: {fields}")
    if BINARY.exists():
        raise RuntimeError(f"Refusing to reuse a pre-existing installation at {BINARY}")

    with (output / "installer.log").open("wb") as log:
        subprocess.run(["sudo", "-n", "apt-get", "install", "-y", str(package)],
                       check=True, stdout=log, stderr=subprocess.STDOUT, timeout=300)
    installed = command("dpkg-query", "-W", "-f=${Status}\t${Version}\t${Architecture}", PACKAGE_NAME)
    if installed != f"install ok installed\t{fields['Version']}\tamd64":
        raise RuntimeError(f"Unexpected installed status: {installed!r}")
    files = command("dpkg-query", "-L", PACKAGE_NAME).splitlines()
    if str(BINARY) not in files or not BINARY.is_file() or not os.access(BINARY, os.X_OK):
        raise RuntimeError(f"Installed package does not contain executable {BINARY}")
    result["installed_executable"] = str(BINARY)


def root_windows():
    # xvfb-run supplies a private server without a window manager; these are its direct root children.
    return {int(window_id, 16): detail for window_id, detail in re.findall(
        r"^\s+(0x[\da-f]+) (.*)$", command("xwininfo", "-root", "-children"), re.MULTILINE)}


def dashboard_window(pid, baseline):
    for window_id, detail in root_windows().items():
        if window_id in baseline or not detail.startswith(f'"{DASHBOARD_TITLE}":'):
            continue
        try:
            properties = command("xprop", "-id", hex(window_id), "_NET_WM_PID", "WM_PROTOCOLS")
            info = command("xwininfo", "-id", hex(window_id))
        except subprocess.CalledProcessError:
            continue  # The window may have disappeared between the queries.
        if (re.search(rf"^_NET_WM_PID\(CARDINAL\) = {pid}$", properties, re.MULTILINE)
                and "WM_DELETE_WINDOW" in properties and "Map State: IsViewable" in info):
            return window_id
    return None


def launch(output, result, config, baseline):
    env = os.environ.copy()
    for key in ("MUSE_HUB_TEST_URL", "MUSE_HUB_TEST_DRIVER"):
        env.pop(key, None)
    env["GDK_BACKEND"] = "x11"
    # Keep caches, metadata and browser data out of the evidence directory.
    with tempfile.TemporaryDirectory(prefix="muse-package-profile-", dir=env["RUNNER_TEMP"]) as temp:
        profile = Path(temp)
        for key in ("HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_STATE_HOME",
                    "XDG_CACHE_HOME", "XDG_RUNTIME_DIR", "TMPDIR"):
            directory = profile / key.lower()
            directory.mkdir(mode=0o700)
            env[key] = str(directory)
        metadata = Path(env["XDG_DATA_HOME"]) / config["identifier"] / "accounts.json"

        with (output / "native.log").open("wb") as log:
            process = subprocess.Popen([str(BINARY)], cwd=profile, env=env, stdout=log,
                                       stderr=subprocess.STDOUT, start_new_session=True)
            clean = False
            try:
                deadline = time.monotonic() + 60
                while time.monotonic() < deadline:
                    if process.poll() is not None:
                        raise RuntimeError(f"Application exited before dashboard readiness: {process.returncode}")
                    window = dashboard_window(process.pid, baseline)
                    if window is not None and metadata.is_file() and (metadata.parent / "dashboard").is_dir():
                        state = json.loads(metadata.read_text(encoding="utf-8"))
                        if state.get("version") != 1 or not state.get("accounts"):
                            raise RuntimeError("Unexpected initial account metadata")
                        break
                    time.sleep(0.25)
                else:
                    raise RuntimeError("Timed out waiting for a visible Muse Hub window and local account metadata")
                result["dashboard"] = {"title": DASHBOARD_TITLE, "visible": True, "metadata_version": state["version"]}
                x11 = X11()
                try:
                    x11.close_window(window)
                finally:
                    x11.lib.XCloseDisplay(x11.display)
                result["shutdown"] = "WM_DELETE_WINDOW"
                result["exit_code"] = process.wait(timeout=30)
                if result["exit_code"] != 0:
                    raise RuntimeError(f"Application did not exit cleanly: {process.returncode}")

                deadline = time.monotonic() + 8
                while time.monotonic() < deadline:
                    remaining = root_windows().keys() - baseline.keys()
                    if not remaining:
                        break
                    time.sleep(0.25)
                else:
                    raise RuntimeError(f"Native windows remain after dashboard shutdown: {sorted(remaining)}")
                result["orphan_windows"] = 0
                clean = True
            finally:
                if not clean:
                    # Escalate only against the session started above, never all GUI processes.
                    try:
                        os.killpg(process.pid, signal.SIGKILL)
                    except ProcessLookupError:
                        pass
                    process.wait(timeout=8)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--package", type=Path, required=True, help="Release .deb to install")
    parser.add_argument("--output", type=Path, help="New evidence directory (default: under RUNNER_TEMP)")
    args = parser.parse_args()
    if os.environ.get("GITHUB_ACTIONS") != "true" or os.environ.get("RUNNER_ENVIRONMENT") != "github-hosted":
        parser.error("Package installation is only supported on disposable GitHub-hosted runners")
    if not all(os.environ.get(key) for key in ("RUNNER_TEMP", "DISPLAY", "DBUS_SESSION_BUS_ADDRESS")):
        parser.error("RUNNER_TEMP, DISPLAY and a private D-Bus session are required")
    package = args.package.expanduser().resolve()
    if package.suffix != ".deb" or not package.is_file():
        parser.error(f"Not a Debian package file: {package}")

    if args.output:
        output = args.output.expanduser().resolve()
        output.mkdir(parents=True, exist_ok=False)
    else:
        output = Path(tempfile.mkdtemp(prefix="muse-package-linux-", dir=os.environ["RUNNER_TEMP"]))
    result = {"status": "failed", "scope": "Installed local dashboard only; no Muse authentication"}
    try:
        baseline = root_windows()
        config = json.loads(CONFIG.read_text(encoding="utf-8"))
        install(package, output, result, config)
        launch(output, result, config, baseline)
        result["status"] = "passed"
    except (OSError, RuntimeError, ValueError, subprocess.SubprocessError) as error:
        result["error"] = str(error)
    finally:
        (output / "result.json").write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({**result, "output": str(output)}))
    return 0 if result["status"] == "passed" else 1


if __name__ == "__main__":
    raise SystemExit(main())
