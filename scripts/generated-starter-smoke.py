#!/usr/bin/env python3
"""Exercise a generated starter's counter in an isolated Linux X11 window.

Requires Xvfb, xdotool and ImageMagick. The caller builds the generated app first.
"""
import os
from pathlib import Path
import select
import subprocess
import sys
import tempfile
import time

binary = Path(sys.argv[1]).resolve()
title = sys.argv[2]
root = Path(__file__).resolve().parents[1]
output = root / "target" / "smoke"
output.mkdir(parents=True, exist_ok=True)
read_fd, write_fd = os.pipe()
with tempfile.TemporaryDirectory(prefix="rust-flutter-starter-") as temporary:
    with (output / "starter-xvfb.log").open("w") as log:
        server = subprocess.Popen(
            ["Xvfb", "-noreset", "-displayfd", str(write_fd), "-screen", "0", "1024x768x24"],
            pass_fds=(write_fd,), stdout=log, stderr=log,
        )
        os.close(write_fd)
        app = None
        try:
            if not select.select([read_fd], [], [], 10)[0]:
                raise RuntimeError("Xvfb did not allocate a display")
            with os.fdopen(read_fd) as pipe:
                display = pipe.readline().strip()
            if not display.isdecimal() or server.poll() is not None:
                raise RuntimeError("Xvfb exited before allocating a display")
            env = {**os.environ, "DISPLAY": f":{display}", "XDG_RUNTIME_DIR": temporary,
                   "XDG_DATA_HOME": str(Path(temporary) / "data")}
            env.pop("WAYLAND_DISPLAY", None)

            def xdo(*args):
                return subprocess.run(["xdotool", *args], env=env, capture_output=True,
                                      text=True, timeout=5)

            def wait_for(predicate, description):
                deadline = time.monotonic() + 20
                while time.monotonic() < deadline:
                    if server.poll() is not None or app.poll() is not None:
                        raise RuntimeError(f"Process exited while waiting for {description}")
                    result = predicate()
                    if result:
                        return result
                    time.sleep(0.1)
                raise TimeoutError(description)

            with (output / "starter.log").open("w") as app_log:
                app = subprocess.Popen([str(binary)], cwd=temporary, env=env,
                                       stdout=app_log, stderr=app_log)
                def find_window():
                    result = xdo("search", "--onlyvisible", "--name", title)
                    return result.stdout.splitlines()[0] if result.returncode == 0 and result.stdout else None
                window = wait_for(find_window, "starter window")
                assert xdo("windowsize", window, "800", "600").returncode == 0
                assert xdo("windowfocus", "--sync", window).returncode == 0
                assert xdo("mousemove", "--window", window, "400", "175").returncode == 0
                time.sleep(1)

                def capture(path):
                    subprocess.run(["import", "-window", window, str(path)], env=env,
                                   check=True, timeout=10)
                    # The count text occupies this region in the generated 800x600 starter.
                    return subprocess.check_output(["convert", str(path), "-crop", "80x30+250+100",
                                                    "-depth", "8", "rgba:-"], timeout=10)

                before = capture(output / "starter-before.png")
                assert xdo("mousedown", "1").returncode == 0
                time.sleep(0.2)
                assert xdo("mouseup", "1").returncode == 0
                def count_changed():
                    after = capture(output / "starter-after.png")
                    return sum(a != b for a, b in zip(before, after)) > 10
                wait_for(count_changed, "counter to repaint after clicking Increment")
                print("PASS: generated starter counter responds to native pointer input")
        finally:
            if app is not None and app.poll() is None:
                app.terminate()
                app.wait(timeout=10)
            server.terminate()
            server.wait(timeout=10)
