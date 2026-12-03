# Native headless regression fixture

The harness launches the actual desktop binary twice, never a substitute browser.
The binary must be built with the opt-in `test-fixture` feature and its test CSP.
It must support `MUSE_HUB_TEST_URL` and the dashboard-only `MUSE_HUB_TEST_DRIVER`
hook; a normal production build is expected to fail this harness.
Runtime dependencies include libX11, libXtst (XTest), ffmpeg, Xvfb and a D-Bus
session. Popup activation uses real XTest keyboard input, not JavaScript clicks
or relaxed WebKit popup policies.

From the repository root, using the default binary and output location:

```sh
xvfb-run -a -s '-screen 0 1366x900x24' dbus-run-session -- \
  python3 desktop/tests/headless_smoke.py
```

The default binary is `desktop/src-tauri/target/debug/muse-hub-desktop`, resolved
relative to the repository rather than the current directory. Relative paths
passed via `--binary` or `--output` are resolved from the current directory.
Omit `--output` to create a unique directory in the system temporary location
(Python's `tempfile` honors `TMPDIR` when set to a usable directory).
`--timeout` bounds each native launch (default 180 seconds). Existing output
directories are refused to prevent accidental profile reuse. XDG data/config/cache
and HOME point only inside this run's output; both launches reuse that isolated
profile and the same ephemeral loopback origin for persistence verification.

Artifacts: `result.json`, `events.jsonl`, `native-1.log`, `native-2.log`, generated
dashboard driver scripts, actual X11 screenshots `dashboard.png`, `accounts.png`,
`restart.png` and matching native window inventories. Failure screenshots are
best-effort. No screenshot is generated from a fake browser or synthetic render.

Coverage includes real dashboard form submits and clicks, literal XSS names,
archive confirmation and restore, backend validation, concurrent native open
load-count, independent cookie/localStorage markers, close/reopen, graceful full
restart, remote native-command denial, direct/about:blank/nested popups, opener
postMessage and child heartbeat cessation after X close and close-all. This
proves synthetic browser storage persistence, **not Muse authentication**.
Each fixture first reports `basic-ready` after storage, IPC and opener checks.
The driver then focuses the account and presses D for direct popup, focuses that
popup by its actual X11 ID and presses N for nested popup, then focuses the account and presses B for
the about:blank popup. Accessible fixture buttons expose the same actions; the
fixture requires trusted input and permits only one popup per shortcut.

Phase 1 deliberately leaves both accounts and their popups open at completion.
Python closes the dashboard via WM_DELETE_WINDOW and requires clean native exit,
no surviving process group, no fixture heartbeats, and no native fixture windows
before the cold second launch. Phase 2 verifies storage persistence and explicit
close-all cleanup before dashboard shutdown.

Native account window titles are `Harness A/B`; all native popup titles are
`Muse`. Each popup's X11 ID is identified by inventory difference immediately
before and after its single trusted gesture, then retained for nested input.
ID targets must still exist and have an allowed native fixture title. DOM
`document.title` is diagnostic only and is never used to locate OS windows.
Dashboard shutdown
uses `WM_DELETE_WINDOW` on `Muse Hub` (optional Dashboard/Akun suffix). Unexpected
titles, missing IPC bridge, blocked popups, ACL success or ambiguous windows fail
explicitly rather than being reported as tested. Successful persistence proof
never uses SIGTERM; failure cleanup terminates only launched process groups.
Screenshots are evidence for the parent/designer's visual review, not an automated
assertion that layout is correct. Remote navigation blocking is not exercised.

Lightweight checks, requiring no native build or display:

```sh
PYTHONPYCACHEPREFIX=/tmp/opencode/muse-harness-pycache \
  python3 -m py_compile desktop/tests/headless_smoke.py desktop/tests/fixtures/selfcheck.py
PYTHONPYCACHEPREFIX=/tmp/opencode/muse-harness-pycache \
  python3 desktop/tests/fixtures/selfcheck.py
node --check desktop/tests/fixtures/account.js
node --check desktop/tests/fixtures/dashboard.js
```
