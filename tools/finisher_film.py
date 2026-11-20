#!/usr/bin/env python3
"""T36: films the keeper's finisher from the built page, frame by frame.

Serves dist/, opens the lamp room (Arena 21) headless in Chromium with the
page's clock under Playwright's hand, puts a beaten keeper in place of the
fighting one, walks the hero up to it, presses the grab and steps the clock
one frame at a time, saving each frame. For the recording only, the page's
app.js is served with one line added that hands the test its `game`; the
published page is unchanged.

    .venv/bin/python tools/finisher_film.py OUT_DIR [--fps 30] [--stills 0,60,103,...]

With --stills it saves only the frames at those finisher ticks (for checking
poses); otherwise every frame, then ffmpeg makes OUT_DIR/finisher.mp4.
"""
import argparse
import json
import pathlib
import subprocess

from playwright.sync_api import sync_playwright

from shots import ROOT, serve

LEN = 540


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("out")
    ap.add_argument("--fps", type=int, default=30)
    ap.add_argument("--stills", default="")
    ap.add_argument("--width", type=int, default=1280)
    ap.add_argument("--height", type=int, default=720)
    ap.add_argument("--arena", default="sandbox")
    a = ap.parse_args()
    out = pathlib.Path(a.out)
    out.mkdir(parents=True, exist_ok=True)
    stills = [int(x) for x in a.stills.split(",") if x]
    httpd, base = serve()
    app_js = (ROOT / "dist" / "app.js").read_text() + "\nwindow.__game = () => game;\n"
    with sync_playwright() as p:
        b = p.chromium.launch(args=["--use-angle=swiftshader", "--enable-unsafe-swiftshader"])
        page = b.new_page(viewport={"width": a.width, "height": a.height})
        page.on("pageerror", lambda e: print("page error:", e))
        page.on("console", lambda m: print("console:", m.text) if m.type == "error" else None)
        page.route("**/app.js*", lambda r: r.fulfill(body=app_js, content_type="text/javascript"))
        page.clock.install(time=0)
        page.goto(base + "/index.html?pointer=free&detail=full")
        # held still between steps, so a screenshot's own wait lets no time by
        page.clock.pause_at(1000)
        for _ in range(400):
            page.clock.run_for(50)
            if page.evaluate("document.body.dataset.ready") == "true":
                break
        step = lambda ms: page.clock.run_for(ms)
        step(500)
        g = "window.__game()"
        if a.arena == "sandbox":
            page.evaluate(f"{g}.act('sandbox', '')")
        else:
            page.evaluate(f"{g}.act('arena', '{a.arena}')")
            step(100)
            page.evaluate(f"{g}.act('skip', '')")
        step(1000)
        page.evaluate(f"() => {{ {g}.act('clear', ''); {g}.act('spawn', 'spent_keeper'); }}")
        # lock on, then walk up until the prompt shows
        page.keyboard.press("KeyI")
        step(1600)
        page.keyboard.down("KeyW")
        for _ in range(200):
            step(50)
            if page.evaluate("!document.getElementById('finish').hidden"):
                break
        page.keyboard.up("KeyW")
        step(400)
        page.screenshot(path=str(out / "prompt.png"))
        fin = lambda: json.loads(page.evaluate(f"{g}.probe()"))["finish"]
        page.keyboard.down("KeyQ")
        step(50)
        page.keyboard.up("KeyQ")
        for _ in range(60):
            if fin() >= 0:
                break
            step(16)
        print("finisher started:", fin() >= 0)
        frame_ms = 1000 / a.fps
        n = int(LEN * a.fps / 60) + int(a.fps * 1.5)
        done_ms = 0
        k = 0
        todo = sorted(stills)
        for i in range(n):
            ms = round((i + 1) * frame_ms) - done_ms
            done_ms += ms
            if todo:
                # stills: creep up to each asked-for tick
                while fin() >= 0 and fin() < todo[0]:
                    step(16)
                page.screenshot(path=str(out / f"tick{todo[0]:03d}.png"))
                todo.pop(0)
                if not todo:
                    break
                continue
            if stills:
                break
            step(ms)
            page.screenshot(path=str(out / f"f{k:04d}.png"))
            k += 1
        b.close()
    httpd.shutdown()
    if not stills:
        subprocess.run(
            ["ffmpeg", "-y", "-loglevel", "error", "-framerate", str(a.fps), "-i", str(out / "f%04d.png"),
             "-c:v", "libx264", "-pix_fmt", "yuv420p", "-crf", "23", "-movflags", "+faststart", str(out / "finisher.mp4")],
            check=True,
        )
        print(out / "finisher.mp4")


if __name__ == "__main__":
    main()
