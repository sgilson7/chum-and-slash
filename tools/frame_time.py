#!/usr/bin/env python3
"""T16: the frame time of a fight in software WebGL (SwiftShader), the
slowest renderer the game is checked on: mean and 90th-percentile ms per
frame over 120 frames of Arena N's fight, at 1280 x 720.

    .venv/bin/python tools/frame_time.py [N]
"""
import sys

from shots import serve
from playwright.sync_api import sync_playwright

TIMES = """() => new Promise(done => {
  const t = []; let last = performance.now();
  function f(now) { t.push(now - last); last = now; if (t.length < 120) requestAnimationFrame(f); else done(t); }
  requestAnimationFrame(f);
})"""


def main(n):
    httpd, base = serve()
    with sync_playwright() as p:
        b = p.chromium.launch(args=["--use-angle=swiftshader", "--enable-unsafe-swiftshader"])
        page = b.new_page(viewport={"width": 1280, "height": 720})
        page.goto(base + "/index.html?pointer=free")
        page.wait_for_selector("body[data-ready='true']", state="attached")
        page.click("button[data-act='start']")
        page.locator(".story-list button.entry").nth(n - 1).click()
        page.click(f"button[data-act='arena'][data-value='{n - 1}']")
        page.keyboard.down("KeyX")
        page.wait_for_selector("body[data-screen='fight']", state="attached")
        page.keyboard.up("KeyX")
        page.evaluate(TIMES)
        t = sorted(page.evaluate(TIMES))
        b.close()
    httpd.shutdown()
    print(f"arena {n}: mean {sum(t) / len(t):.1f} ms, p90 {t[len(t) * 9 // 10]:.1f} ms")


if __name__ == "__main__":
    main(int(sys.argv[1]) if len(sys.argv) > 1 else 1)
