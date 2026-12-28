#!/usr/bin/env python3
"""Memory and processor use of the built app on Linux, against a fake League client and game.

    python3 spikes/measure-linux.py PATH/TO/peel-app [--background] [--shots DIR]

Needs Xvfb, openssl and the internet (OP.GG and Data Dragon are real; nothing is paid).
Memory is the proportional set size of the app and every process it starts; processor
time is what they used over the sampling window. Linux's web view is not macOS's or
Windows', so compare builds with each other, not with the owner's computer.
"""
import json, os, ssl, subprocess, sys, tempfile, threading, time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

SETTLE, SAMPLE = 25, 30
state = {"phase": "None"}


# Data Dragon's id where it differs from the name the game shows.
KEYS = {"Kai'Sa": "Kaisa", "Lee Sin": "LeeSin"}


def team(names, side, prefix):
    positions = ["TOP", "JUNGLE", "MIDDLE", "BOTTOM", "UTILITY"]
    return [{"championName": n, "rawChampionName": f"game_character_displayname_{KEYS.get(n, n)}", "team": side,
             "position": positions[i], "isDead": False, "respawnTimer": 0.0, "level": 7, "items": [],
             "scores": {"kills": 1, "deaths": 1, "assists": 2, "creepScore": 60},
             "riotId": f"{prefix} {i}#T", "summonerSpells": {}} for i, n in enumerate(names)]


def game(seconds):
    return {"activePlayer": {"riotId": "A 3#T", "currentGold": 900.0, "championStats": {
                "currentHealth": 900.0, "maxHealth": 1000.0, "resourceType": "MANA",
                "resourceValue": 300.0, "resourceMax": 400.0}},
            "allPlayers": team(["Ornn", "Vi", "Ahri", "Kai'Sa", "Thresh"], "ORDER", "A")
                          + team(["Darius", "Lee Sin", "Syndra", "Caitlyn", "Lux"], "CHAOS", "B"),
            "events": {"Events": []},
            "gameData": {"gameMode": "CLASSIC", "gameTime": seconds, "mapNumber": 11}}


def seats(first, champions, positions):
    return [{"cellId": first + i, "championId": c, "assignedPosition": p} for i, (c, p) in enumerate(zip(champions, positions))]


# Ornn, Vi, Ahri, Kai'Sa (you) and a support still to pick, against Darius, Lee Sin,
# Syndra, Caitlyn and Lux. Their positions are hidden, as in a real champion select.
DRAFT = {"localPlayerCellId": 3, "timer": {"phase": "BAN_PICK"},
         "myTeam": seats(0, [516, 254, 103, 145, 0], ["top", "jungle", "middle", "bottom", "utility"]),
         "theirTeam": seats(5, [122, 64, 134, 51, 99], [""] * 5)}


class Fake(BaseHTTPRequestHandler):
    started = time.time()

    def answer(self, status, body=None):
        data = b"" if body is None else json.dumps(body).encode()
        self.send_response(status)
        self.send_header("content-length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def do_GET(self):
        phase = state["phase"]
        if self.path == "/liveclientdata/allgamedata":
            return self.answer(*((200, game(600 + time.time() - self.started)) if phase == "InProgress" else (404, {})))
        if self.path == "/lol-gameflow/v1/session":
            return self.answer(200, {"phase": phase, "map": {"id": 11}})
        if self.path == "/lol-champ-select/v1/session" and phase == "ChampSelect":
            return self.answer(200, DRAFT)
        return self.answer(404, {})

    def do_PUT(self):
        self.answer(204)

    do_PATCH = do_POST = do_PUT

    def log_message(self, *_):
        pass


def serve(port, cert):
    server = ThreadingHTTPServer(("127.0.0.1", port), Fake)
    context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    context.load_cert_chain(cert, cert + ".key")
    server.socket = context.wrap_socket(server.socket, server_side=True)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return server.server_address[1]


def tree(pid):
    children = {}
    for entry in os.listdir("/proc"):
        if entry.isdigit():
            try:
                with open(f"/proc/{entry}/stat") as f:
                    fields = f.read().rsplit(")", 1)[1].split()
                children.setdefault(int(fields[1]), []).append(int(entry))
            except OSError:
                pass
    found, queue = [], [pid]
    while queue:
        found.append(queue.pop())
        queue += children.get(found[-1], [])
    return found


def usage(pid):
    memory = ticks = processes = 0
    for p in tree(pid):
        try:
            with open(f"/proc/{p}/smaps_rollup") as f:
                memory += next(int(l.split()[1]) for l in f if l.startswith("Pss:"))
            with open(f"/proc/{p}/stat") as f:
                fields = f.read().rsplit(")", 1)[1].split()
            ticks += int(fields[11]) + int(fields[12])
            processes += 1
        except (OSError, StopIteration):
            pass
    return memory / 1024, ticks / os.sysconf("SC_CLK_TCK"), processes


def close_window(display):
    """Presses the close button, as a window manager would. Needs python-xlib."""
    from Xlib import X, display as xdisplay, protocol
    screen = xdisplay.Display(display)
    protocols, delete = (screen.intern_atom(n) for n in ("WM_PROTOCOLS", "WM_DELETE_WINDOW"))
    for window in screen.screen().root.query_tree().children:
        if window.get_wm_name() == "Peel" and window.get_wm_protocols():
            window.send_event(protocol.event.ClientMessage(
                window=window, client_type=protocols, data=(32, [delete, X.CurrentTime, 0, 0, 0])))
    screen.flush()


def start(app, background=False):
    """A virtual display, the fake League and the built app, every live switch on."""
    work = tempfile.mkdtemp(prefix="peel-measure-")
    cert = f"{work}/cert"
    subprocess.run(["openssl", "req", "-x509", "-newkey", "rsa:2048", "-nodes", "-days", "1",
                    "-subj", "/CN=127.0.0.1", "-keyout", cert + ".key", "-out", cert],
                   check=True, capture_output=True)
    port = serve(0, cert)
    serve(2999, cert)
    lockfile = f"{work}/lockfile"
    data = f"{work}/data/com.elgazoly.peel"
    os.makedirs(data)
    live = {k: True for k in ["strip", "items", "plan", "watch_out", "fed", "recall", "timers", "jungle", "review"]}
    with open(f"{data}/settings.json", "w") as f:
        json.dump({"role_groups": {"adc": [[145, 222], [21], [81]]}, "support_pool": [412, 111, 117],
                   "live": live}, f)
    display = ":97"
    xvfb = subprocess.Popen(["Xvfb", display, "-screen", "0", "2560x1440x24"], stderr=subprocess.DEVNULL)
    env = {**os.environ, "DISPLAY": display, "XDG_DATA_HOME": f"{work}/data",
           "XDG_CONFIG_HOME": f"{work}/config", "PEEL_LOCKFILE": lockfile}
    time.sleep(1)
    log = open(f"{work}/app.log", "w")
    running = subprocess.Popen([os.path.abspath(app)] + (["--background"] if background else []),
                               env=env, stdout=log, stderr=log)
    return running, xvfb, env, work, lockfile, port


def set_phase(phase, lockfile, port):
    """None closes League; anything else is its game phase."""
    if phase is None:
        if os.path.exists(lockfile):
            os.remove(lockfile)
        return
    state["phase"] = phase
    with open(lockfile, "w") as f:
        f.write(f"LeagueClient:1:{port}:pw:https")


def main():
    app = sys.argv[1]
    background = "--background" in sys.argv
    shots = sys.argv[sys.argv.index("--shots") + 1] if "--shots" in sys.argv else None
    running, xvfb, env, work, lockfile, port = start(app, background)
    display = env["DISPLAY"]
    try:
        for name, phase in [("League closed", None), ("League open", "None"), ("Champion select", "ChampSelect"),
                            ("In a game, strip", "InProgress"), ("After the game", "None"),
                            ("Window closed", "close"), ("Next champ select", "ChampSelect")]:
            if phase == "close":
                close_window(display)
            else:
                set_phase(phase, lockfile, port)
            time.sleep(SETTLE)
            if running.poll() is not None:
                print(f"{name}: Peel has quit")
                break
            _, before, _ = usage(running.pid)
            time.sleep(SAMPLE)
            memory, after, processes = usage(running.pid)
            print(f"{name:18} {memory:7.0f} MB  {100 * (after - before) / SAMPLE:5.1f}% of a core  "
                  f"{processes} processes", flush=True)
            if shots:
                os.makedirs(shots, exist_ok=True)
                subprocess.run(["import", "-window", "root", f"{shots}/{name.split(',')[0].replace(' ', '-')}.png"], env=env)
                sizes = subprocess.run(["xwininfo", "-root", "-tree"], env=env, capture_output=True, text=True).stdout
                print("\n".join(l for l in sizes.splitlines() if "Peel" in l))
    finally:
        running.kill()
        xvfb.kill()
        print("log:", f"{work}/app.log")


if __name__ == "__main__":
    main()
