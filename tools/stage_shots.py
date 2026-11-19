#!/usr/bin/env python3
"""T16: before-and-after pictures of the stage for the journal.

Serves dist/, opens the named arenas from the story menu in headless
Chromium, and saves one frame of each cutscene's pan (the vista) and one
from the start of each fight under the journal's img/stage/<tag>/.

    .venv/bin/python tools/stage_shots.py before [1 6 9 11]
"""
import sys

from shots import ROOT, frames, serve
from playwright.sync_api import sync_playwright

OUT = ROOT.parent / "hack-and-slash-journal" / "img" / "stage"


def main(tag, arenas):
    out = OUT / tag
    out.mkdir(parents=True, exist_ok=True)
    httpd, base = serve()
    with sync_playwright() as p:
        b = p.chromium.launch(args=["--use-angle=swiftshader", "--enable-unsafe-swiftshader"])
        page = b.new_page(viewport={"width": 1280, "height": 720})
        for n in arenas:
            page.goto(base + "/index.html?pointer=free&detail=full")
            page.wait_for_selector("body[data-ready='true']", state="attached")
            page.click("button[data-act='start']")
            page.locator(".story-list button.entry").nth(n - 1).click()
            page.click(f"button[data-act='arena'][data-value='{n - 1}']")
            page.wait_for_selector("body[data-screen='cutscene']", state="attached")
            frames(page, 90)
            page.screenshot(path=str(out / f"arena{n}-vista.png"))
            page.keyboard.down("KeyX")
            page.wait_for_selector("body[data-screen='fight']", state="attached")
            page.keyboard.up("KeyX")
            frames(page, 20)
            page.screenshot(path=str(out / f"arena{n}-fight.png"))
        b.close()
    httpd.shutdown()
    print("wrote", sorted(x.name for x in out.glob("*.png")))


if __name__ == "__main__":
    args = sys.argv[1:] or ["before"]
    main(args[0], [int(a) for a in args[1:]] or [1, 6, 9, 11])
