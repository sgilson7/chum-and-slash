#!/usr/bin/env python3
"""T57: records the Moves screen's videos from the built game.

Serves dist/, opens the page headless in Chromium with the page's clock
under Playwright's hand, and for each move asks the core for its demo
(`act('demo', id)`): the move's training drill, with the core pressing each
step's buttons the tick its prompt shows. The overlay (HUD, prompts) is
hidden, the clock steps one frame at a time and each frame is saved, until
the core's probe says the demo is done; ffmpeg then makes a looping, silent
VP9 WebM at web/moves/<id>.webm. Which moves there are comes from the core
(the Moves screen's `demos`), so a new string is recorded without editing
this file. For the recording only, the page's app.js is served with one
line added that hands the tool its `game`; the published page is unchanged.

    ./scripts/build.sh
    .venv/bin/python tools/move_videos.py              every move
    .venv/bin/python tools/move_videos.py suplex       just the Air Suplex
    .venv/bin/python tools/move_videos.py --list       the ids, one a line

Then run ./scripts/build.sh again so dist/ carries the new files.
"""
import argparse
import json
import pathlib
import shutil
import subprocess
import tempfile

from playwright.sync_api import sync_playwright

from shots import ROOT, serve

OUT = ROOT / "web" / "moves"


def open_page(p, base, a, app_js):
    b = p.chromium.launch(args=["--use-angle=swiftshader", "--enable-unsafe-swiftshader"])
    page = b.new_page(viewport={"width": a.width, "height": a.height})
    page.on("pageerror", lambda e: print("page error:", e))
    page.route("**/app.js*", lambda r: r.fulfill(body=app_js, content_type="text/javascript"))
    page.clock.install(time=0)
    page.goto(base + "/index.html?pointer=free&detail=full")
    page.clock.pause_at(1000)
    for _ in range(400):
        page.clock.run_for(50)
        if page.evaluate("document.body.dataset.ready") == "true":
            break
    return b, page


def ids_from_core(page):
    g = "window.__game()"
    page.evaluate(f"() => {{ {g}.act('sandbox', ''); {g}.act('pause', ''); {g}.act('moves', ''); }}")
    ids = json.loads(page.evaluate(f"{g}.ui()"))["moves"]["demos"]
    page.evaluate(f"{g}.act('moves_back', '')")
    return ids


def record(page, mid, a, tmp):
    g = "window.__game()"
    probe = lambda: json.loads(page.evaluate(f"{g}.probe()"))
    res = json.loads(page.evaluate(f"{g}.act('demo', '{mid}')"))
    if res.get("error"):
        raise SystemExit(f"{mid}: {res['error']}")
    # the HUD, the prompts, the strip and the title's splash stay out of the film
    page.evaluate("['overlay', 'splash'].forEach((id) => { document.getElementById(id).style.visibility = 'hidden'; })")
    frame_ms = 1000 / a.fps
    done_ms = 0
    k = 0
    limit = a.fps * a.most_s
    while k < limit:
        ms = round((k + 1) * frame_ms) - done_ms
        done_ms += ms
        page.clock.run_for(ms)
        page.screenshot(path=str(tmp / f"f{k:04d}.png"))
        k += 1
        if probe()["demo"] != "playing":
            break
    else:
        raise SystemExit(f"{mid}: the demo ran past {a.most_s} s")
    OUT.mkdir(parents=True, exist_ok=True)
    out = OUT / f"{mid}.webm"
    # a long demo (the parry waits for the dog to leap twice) is encoded
    # coarser until it fits the size each video is kept under
    crf = a.crf
    while True:
        subprocess.run(
            ["ffmpeg", "-y", "-loglevel", "error", "-framerate", str(a.fps), "-i", str(tmp / "f%04d.png"),
             "-vf", f"scale={a.out_width}:-2", "-c:v", "libvpx-vp9", "-b:v", "0", "-crf", str(crf),
             "-pix_fmt", "yuv420p", "-row-mt", "1", "-an", str(out)],
            check=True,
        )
        if out.stat().st_size <= a.most_kb * 1024 or crf >= 63:
            break
        crf = min(63, crf + 4)
    for f in tmp.glob("f*.png"):
        f.unlink()
    return out, k


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("ids", nargs="*", help="the moves to record (default: every one)")
    ap.add_argument("--list", action="store_true")
    ap.add_argument("--fps", type=int, default=30)
    ap.add_argument("--width", type=int, default=960)
    ap.add_argument("--height", type=int, default=540)
    ap.add_argument("--out-width", type=int, default=640)
    ap.add_argument("--crf", type=int, default=42)
    ap.add_argument("--most-s", type=int, default=20)
    ap.add_argument("--most-kb", type=int, default=240)
    a = ap.parse_args()
    httpd, base = serve()
    app_js = (ROOT / "dist" / "app.js").read_text() + "\nwindow.__game = () => game;\n"
    total = 0
    with sync_playwright() as p:
        b, page = open_page(p, base, a, app_js)
        every = ids_from_core(page)
        b.close()
        if a.list:
            print("\n".join(every))
            return
        unknown = [i for i in a.ids if i not in every]
        if unknown:
            raise SystemExit(f"no such move: {', '.join(unknown)} (see --list)")
        tmp = pathlib.Path(tempfile.mkdtemp(prefix="moves-"))
        for mid in a.ids or every:
            # a fresh page for each, so no demo starts where another ended
            b, page = open_page(p, base, a, app_js)
            out, n = record(page, mid, a, tmp)
            b.close()
            size = out.stat().st_size
            total += size
            print(f"{out.relative_to(ROOT)}: {n} frames, {size // 1024} KB")
        shutil.rmtree(tmp)
    httpd.shutdown()
    print(f"{total // 1024} KB recorded")


if __name__ == "__main__":
    main()
