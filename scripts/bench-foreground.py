#!/usr/bin/env python3
"""Measure Mac-Word's memory the way it is used: in front, on a long document, at several zooms.

Usage:
  python3 scripts/bench-foreground.py <path-to-Mac-Word.app> [document] [--port=7998]

The app is launched and brought to the front by process ID, with an isolated profile and the
control channel. Without a document, a 40-section, about 17,000-word Markdown file is written
to a temporary folder and opened. The physical footprint and its main categories are printed at
100%, at page width, at 300% and at page width after moving to the end, each once the app has
settled: 8 seconds after the step, past the caret's 5-second blink (while it blinks, Metal holds
about 50 MB more). Requires macOS (`open`, `footprint`).
"""
import plistlib
from pathlib import Path
from bench_control import send, stop
import os
import random
import re
import subprocess
import sys
import tempfile
import time


def long_document(folder: str) -> str:
    random.seed(7)
    words = "studio shelf glaze loom press paper ink weave kiln table light window evening bread tools time share craft room members print clay wood brush canvas".split()
    out = ["# The Long Studio Report", ""]
    for s in range(1, 41):
        out += [f"## Section {s}: notes on shared work", ""]
        for _ in range(6):
            out += [" ".join(random.choice(words) for _ in range(70)).capitalize() + ".", ""]
    path = os.path.join(folder, "long.md")
    with open(path, "w", encoding="utf-8") as f:
        f.write("\n".join(out))
    return path


def main() -> int:
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    if not args:
        print(__doc__)
        return 2
    app = os.path.abspath(args[0])
    port = int(next((a.split("=", 1)[1] for a in sys.argv[1:] if a.startswith("--port=")), "7998"))
    with tempfile.TemporaryDirectory(prefix="mac-word-fg-") as profile:
        doc = os.path.abspath(args[1]) if len(args) > 1 else long_document(profile)
        contents = Path(app) / "Contents"
        with (contents / "Info.plist").open("rb") as stream:
            binary = contents / "MacOS" / plistlib.load(stream)["CFBundleExecutable"]
        proc = subprocess.Popen([binary, "--control", str(port), doc], env=dict(os.environ, MACWORD_PROFILE_DIR=profile, MACWORD_HIDDEN_ROOT="1"))
        try:
            return benchmark(proc, port, profile)
        finally:
            stop(proc)


def benchmark(proc, port, profile):
    keyfile = os.path.join(profile, f"control-key.local-{port}")
    t0 = time.monotonic()
    key = None
    while time.monotonic() - t0 < 60 and not key:
        if proc.poll() is not None:
            print("benchmark process exited before handshake")
            return 1
        if os.path.exists(keyfile):
            key = Path(keyfile).read_text(encoding="utf-8").strip()
        time.sleep(0.05)
    if not key:
        print("no control key appeared")
        return 1
    pid = proc.pid
    send(port, key, "ui.inspect")
    # Activate exactly the application instance we launched.
    subprocess.run(["osascript", "-l", "JavaScript", "-e", "ObjC.import('AppKit'); "
                    f"$.NSRunningApplication.runningApplicationWithProcessIdentifier({pid}).activateWithOptions(2)"], check=True)

    def run(command, params=None):
        return send(port, key, "engine.execute", {"command": command, "params": params or {}})

    def measure(label):
        out = subprocess.run(["footprint", "-p", str(pid)], capture_output=True, text=True).stdout
        phys = next((l.split(":", 1)[1].strip() for l in out.splitlines() if "phys_footprint:" in l), "?")
        cats = {}
        for l in out.splitlines():
            m = re.match(r"\s*([\d.]+ [KMG]?B)\s+\S+ \S+\s+\S+ \S+\s+\d+\s+(.*)$", l)
            if m:
                cats[m.group(2).strip()] = m.group(1)
        print(f"{label:20s} footprint {phys:8s} GPU {cats.get('Owned physical footprint (unmapped) (graphics)', '0'):8s} "
              f"window surfaces {cats.get('IOSurface', '0'):8s} heap {cats.get('Malloc Small', '0'):8s} "
              f"large blocks {cats.get('Malloc Large', '0')}", flush=True)

    settle = 8
    time.sleep(settle + 2)
    measure("100%")
    run("view.zoom", {"value": "pageWidth"})
    time.sleep(settle)
    measure("page width")
    run("view.zoom", {"value": 300})
    time.sleep(settle)
    measure("300%")
    run("view.zoom", {"value": "pageWidth"})
    for _ in range(3):
        run("caret.docEnd")
        time.sleep(1)
    time.sleep(settle)
    measure("page width, at end")
    return 0


if __name__ == "__main__":
    sys.exit(main())
