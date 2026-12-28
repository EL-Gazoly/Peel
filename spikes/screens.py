#!/usr/bin/env python3
"""Screenshots of every screen of the built app, with real icons and splash art.

    cd app && npm ci && npx tauri build --no-bundle && cd ..
    python3 spikes/screens.py target/release/peel-app docs/design/screens/local

Linux, with Xvfb, xdotool, ImageMagick's `import` and openssl. The League client and the
game are fakes; OP.GG and Data Dragon are real (nothing is paid, no AI key is used).
The pictures contain Riot artwork, so their folder is git-ignored: never commit them.
"""
import importlib.util, os, subprocess, sys, time

spec = importlib.util.spec_from_file_location("measure", os.path.join(os.path.dirname(__file__), "measure-linux.py"))
fake = importlib.util.module_from_spec(spec)
spec.loader.exec_module(fake)


def main():
    app, out = sys.argv[1], os.path.abspath(sys.argv[2])
    os.makedirs(out, exist_ok=True)
    running, xvfb, env, work, lockfile, port = fake.start(app)

    def tool(*args):
        return subprocess.run(["xdotool", *args], env=env, capture_output=True, text=True).stdout.split()

    def window(height=None):
        """The main window, or with `height` the window that high (the strip)."""
        for wid in tool("search", "--name", "Peel"):
            geometry = subprocess.run(["xwininfo", "-id", wid], env=env, capture_output=True, text=True).stdout
            high = int(geometry.split("Height:")[1].split()[0])
            if (height and high == height) or (not height and high > 300):
                return wid

    def shot(name, wait=3, height=None):
        time.sleep(wait)
        wid = window(height)
        if wid:
            subprocess.run(["import", "-window", wid, f"{out}/{name}.png"], env=env, check=True)
            print(name, flush=True)
        else:
            print(f"{name}: no such window", flush=True)

    def size(width, height):
        tool("windowsize", window(), str(width), str(height))

    def click(x, y):
        tool("mousemove", "--window", window(), str(x), str(y), "click", "1")

    try:
        fake.set_phase(None, lockfile, port)
        shot("waiting", 30)
        fake.set_phase("ChampSelect", lockfile, port)
        shot("select", 25)
        size(1280, 1400)
        shot("select-tall")
        size(960, 880)
        shot("select-two-columns")
        size(400, 880)
        shot("select-one-column")
        size(1280, 880)
        fake.set_phase("InProgress", lockfile, port)
        shot("game", 15)
        shot("strip", 1, height=88)
        fake.set_phase("None", lockfile, port)
        shot("reviews", 15)
        click(1210, 36)  # Settings
        shot("settings")
        size(1280, 1400)
        shot("settings-tall")
        size(1280, 880)
        time.sleep(1)
        click(1210, 36)  # Done
        time.sleep(1)
        click(1080, 36)  # Look up
        shot("lookup-empty", 2)
        click(100, 162)  # the champion box
        for typed in ["Kai'Sa", "Caitlyn", "Lux"]:
            tool("type", "--delay", "40", typed)
            tool("key", "Tab")
        tool("key", "Return")
        shot("lookup", 15)
        click(1080, 36)  # Back
        fake.DRAFT["myTeam"][3]["assignedPosition"] = "jungle"
        fake.set_phase("ChampSelect", lockfile, port)
        shot("other-role", 10)
    finally:
        running.kill()
        xvfb.kill()
        print("log:", f"{work}/app.log")


if __name__ == "__main__":
    main()
