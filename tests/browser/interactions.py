"""CHUM MAY CRY's browser interactions, run by check.py in every engine.

check.py has loaded the page, waited for it to report ready, and let it idle.
These drive the game as a person would: start, open the sandbox, spawn a dog,
fight it with the keyboard and mouse, then the same with a scripted
standard-mapped gamepad (CS-14), and play into the first arena far enough to
see its cutscene skip and its fight begin (CS-13). They wait on selectors and
the data-* attributes the page sets, never on a fixed time (D7).

Expected values come from the brief, not from the game's own output: the
title is "CHUM MAY CRY" (R24.1); a pad's Square (index 2) is the light attack and
its hits rumble (cue 104).
"""

import json

# A standard-mapped DualSense the page polls each frame, and a record of the
# rumbles it is asked for. The page takes the same path as for a real pad:
# it never listens for `gamepadconnected`, so nothing here is a test-only
# branch.
FAKE_PAD = """
(() => {
  const buttons = Array.from({length: 17}, () => ({pressed: false, value: 0}));
  window.__rumbles = [];
  window.__pad = {
    id: 'DualSense Wireless Controller (STANDARD GAMEPAD Vendor: 054c Product: 0ce6)',
    index: 0, connected: true, mapping: 'standard', timestamp: 0,
    axes: [0, 0, 0, 0], buttons,
    vibrationActuator: {type: 'dual-rumble', playEffect: (kind, p) => { window.__rumbles.push(kind); return Promise.resolve('complete'); }},
  };
  window.__press = (i, on) => { buttons[i].pressed = on; buttons[i].value = on ? 1 : 0; };
  // the left stick pushed forward walks the hero toward the locked dog
  navigator.getGamepads = () => [window.__pad];
})();
"""


VIDEO = "() => { const v = document.querySelector('#moves video'); return Boolean(v && v.readyState >= 2 && !v.error); }"


def probe(page):
    return json.loads(page.get_attribute("body", "data-probe") or "{}")


def wait_screen(page, name):
    page.wait_for_selector(f"body[data-screen='{name}']", state="attached", timeout=30000)


def wait_probe(page, key, test, what, check, tries=600):
    for _ in range(tries):
        p = probe(page)
        if key in p and test(p[key]):
            check(True, what)
            return p
        page.evaluate("() => new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r)))")
    check(False, f"{what} (last probe {probe(page)})")
    return probe(page)


def run(page, check, engine):
    base = page.url.split("?")[0]
    page.goto(base + "?pointer=free")
    page.wait_for_selector("body[data-ready='true']", state="attached", timeout=20000)
    check(page.inner_text(".game-title") == "CHUM MAY CRY", "the title is drawn")
    check(page.get_attribute("body", "data-screen") == "title", "the game opens on its title screen")
    check(page.inner_text("#message") == "", "no error message is shown")

    page.click("button[data-act='start']")
    wait_screen(page, "menu")
    check(page.is_visible("button[data-act='prologue']"), "the menu offers the prologue")
    page.click("button[data-act='sandbox']")
    wait_screen(page, "sandbox")
    check(page.is_visible("#hud"), "the sandbox shows the health and stamina gauges")

    # spawn a dog and fight it with the keyboard and mouse
    page.click("button[data-act='spawn'][data-value='dog']")
    wait_probe(page, "enemies", lambda n: n == 1, "the sandbox spawns a dog", check)
    view = page.locator("#view")
    for _ in range(4):
        view.dispatch_event("mousedown", {"button": 0})
        page.dispatch_event("body", "mouseup", {"button": 0})
        page.keyboard.down("KeyW")
        page.evaluate("() => new Promise(r => setTimeout(r, 120))")
        page.keyboard.up("KeyW")
    wait_probe(page, "tick", lambda t: t > 30, "the fight runs on its tick", check)

    # T3: Escape pauses, and the pause card spawns without resuming
    page.keyboard.press("Escape")
    wait_screen(page, "paused")
    page.click("#card button[data-act='spawn'][data-value='pup']")
    wait_probe(page, "enemies", lambda n: n == 2, "the sandbox pause card spawns a dog", check)
    check(page.get_attribute("body", "data-screen") == "paused", "spawning from the pause card keeps the game paused")
    # T57: the pause card's Moves opens the move list; its first move's
    # video loads; a click picks another, whose video takes its place;
    # Escape goes back to the pause card
    page.click("#card button[data-act='moves']")
    wait_screen(page, "moves")
    page.wait_for_function(VIDEO, timeout=20000)
    check(True, "the Moves screen's video loads")
    first = page.get_attribute("#moves video", "src")
    page.click("#moves button[data-act='move'][data-value='4']")
    page.wait_for_selector("#moves button[data-value='4'][data-picked='true']", state="attached", timeout=10000)
    check(page.get_attribute("#moves video", "src") not in (None, first), "a click on a move shows its own video")
    page.wait_for_function(VIDEO, timeout=20000)
    check(True, "the picked move's video loads")
    page.keyboard.press("Escape")
    wait_screen(page, "paused")
    check(True, "Escape goes back from Moves to the pause card")
    page.click("#card button[data-act='resume']")
    wait_screen(page, "sandbox")

    # a scripted pad: Square is the light attack, and a landed hit rumbles
    page.add_init_script(FAKE_PAD)
    page.goto(base + "?pointer=free")
    page.wait_for_selector("body[data-ready='true']", state="attached", timeout=20000)
    page.click("button[data-act='start']")
    page.click("button[data-act='sandbox']")
    wait_screen(page, "sandbox")
    page.click("button[data-act='spawn'][data-value='dog']")
    wait_probe(page, "device", lambda d: d in ("keyboard", "playstation"), "the page polls the pad", check)
    landed = False
    for _ in range(80):
        page.evaluate("() => { window.__pad.axes[1] = -1; }")
        page.evaluate("() => window.__press(2, true)")
        page.evaluate("() => new Promise(r => setTimeout(r, 60))")
        page.evaluate("() => window.__press(2, false)")
        page.evaluate("() => new Promise(r => setTimeout(r, 120))")
        if page.evaluate("() => window.__rumbles.length") > 0:
            landed = True
            break
    page.evaluate("() => { window.__pad.axes[1] = 0; }")
    check(probe(page).get("device") == "playstation", "the pad is known as a PlayStation pad")
    check(landed, "a light hit from the pad's Square rumbles the pad")

    # T29: the menus by the pad alone, no click and no key: (T41) the d-pad
    # down to Fights and Cross on the title, (T43, with a save that has
    # reached Arena 3) the d-pad down twice through the story list (the third entry
    # picked and focused), Cross into its cutscene, Options held to skip it,
    # Options to pause, d-pad down to focus Menu, Circle to resume
    def pad_tap(i, after=150):
        page.evaluate(f"() => window.__press({i}, true)")
        page.evaluate("() => new Promise(r => setTimeout(r, 90))")
        page.evaluate(f"() => window.__press({i}, false)")
        page.evaluate(f"() => new Promise(r => setTimeout(r, {after}))")
    def seed(save):
        page.evaluate("s => localStorage.setItem('save:' + location.pathname, s)", json.dumps(save))
    seed({"version": 1, "grades": "", "story": {"next": 2, "vars": {}, "seen": [], "ending": None, "pending": None}})
    page.goto(base + "?pointer=free")
    page.wait_for_selector("body[data-ready='true']", state="attached", timeout=20000)
    pad_tap(13)
    pad_tap(0)
    wait_screen(page, "menu")
    check(page.locator(".story-pad").inner_text().startswith("D-pad"), "the menu names the pad's buttons")
    pad_tap(13)
    pad_tap(13)
    check(page.locator(".story-list button.entry").nth(2).get_attribute("data-picked") == "true", "the d-pad picks down the list")
    pad_tap(0)
    wait_screen(page, "cutscene")
    page.evaluate("() => window.__press(9, true)")
    wait_screen(page, "fight")
    page.evaluate("() => window.__press(9, false)")
    page.evaluate("() => new Promise(r => setTimeout(r, 150))")
    pad_tap(9)
    wait_screen(page, "paused")
    pad_tap(13)
    # T57: Moves by the pad: down focuses it, Cross opens it, down picks
    # the next move, Circle goes back with Moves still focused
    check(page.locator("#card button.focused").get_attribute("data-act") == "moves", "the d-pad moves the pause card's focus")
    pad_tap(0)
    wait_screen(page, "moves")
    check(page.locator(".moves-hint").inner_text().startswith("D-pad"), "Moves names the pad's buttons")
    check(page.locator("#moves button[data-picked='true']").get_attribute("data-value") == "0", "Moves opens on its first move")
    pad_tap(13)
    page.wait_for_selector("#moves button[data-value='1'][data-picked='true']", state="attached", timeout=10000)
    check(True, "the d-pad picks the next move")
    page.wait_for_function(VIDEO, timeout=20000)
    check(True, "the picked move's video loads")
    pad_tap(0)
    check(page.get_attribute("body", "data-screen") == "moves", "Cross leaves Moves open")
    pad_tap(1)
    wait_screen(page, "paused")
    check(page.locator("#card button.focused").get_attribute("data-act") == "moves", "Circle goes back to the pause card, on Moves")
    pad_tap(13)
    check(page.locator("#card button.focused").get_attribute("data-act") == "menu", "the d-pad moves on to Menu")
    pad_tap(1)
    wait_screen(page, "fight")
    check(True, "Circle resumes the fight")

    # T41 (story kit step 7, stop 1's check): a story scene by key, a reload,
    # and a lost scene answered by pad. The check has no fighting bot, so
    # each scene is reached the way a reload between a fight and its answer
    # reaches it: a save holding the fight's measures (won, brutal,
    # merciful, grade, hits taken) waiting for the scene.
    seed({"version": 1, "grades": "", "story": {"next": 0, "vars": {}, "seen": [], "ending": None, "pending": [1, 0, 0, 2, 0]}})
    page.goto(base + "?pointer=free")
    page.wait_for_selector("body[data-ready='true']", state="attached", timeout=20000)
    page.click("button[data-act='journal']")
    wait_screen(page, "journal")
    page.click("button[data-act='story_play']")
    wait_screen(page, "talk")
    check(page.inner_text("#talk .text").startswith("The pup lies"), "Arena 1 won: its scene plays from the first line")
    for _ in range(3):
        page.keyboard.press("Enter")
        page.evaluate("() => new Promise(r => setTimeout(r, 120))")
    check(page.locator("#talk button.answer").count() == 2, "after its lines, its two answers")
    check(page.inner_text("#talk .who") == "Dell Okafor", "the speaker is named from the canon")
    check(page.locator("#talk img.portrait").count() == 1, "the speaker's portrait shows")
    page.keyboard.press("Digit2")
    wait_screen(page, "cutscene")
    stored = page.evaluate("() => localStorage.getItem('save:' + location.pathname)")
    check('"answer":"b"' in stored and '"next":1' in stored, "key 2 chose the second answer, and the save holds it")
    page.goto(base + "?pointer=free")
    page.wait_for_selector("body[data-ready='true']", state="attached", timeout=20000)
    page.click("button[data-act='journal']")
    wait_screen(page, "journal")
    check(page.inner_text(".journal-next h2").startswith("02"), "after a reload the story goes on at Arena 2")
    # Arena 2 lost: Go on's scene, answered by the pad
    seed({"version": 1, "grades": "", "story": {"next": 1, "vars": {}, "seen": [], "ending": None, "pending": [0, 0, 0, 0, 0]}})
    page.goto(base + "?pointer=free")
    page.wait_for_selector("body[data-ready='true']", state="attached", timeout=20000)
    page.click("button[data-act='journal']")
    wait_screen(page, "journal")
    pad_tap(0)
    wait_screen(page, "talk")
    check(page.inner_text("#talk .text").startswith("The third dog slips past"), "Arena 2 lost: the lost scene plays")
    for _ in range(3):
        pad_tap(0)
    pad_tap(13)
    check(page.locator("#talk button.answer.focused").get_attribute("data-value") == "1", "the d-pad moves to the second answer")
    pad_tap(0)
    wait_screen(page, "cutscene")
    stored = page.evaluate("() => localStorage.getItem('save:' + location.pathname)")
    check('"scene":"arena2.lost.dell","answer":"b"' in stored, "Cross chose it, and the story went on to Arena 3")
    page.evaluate("() => localStorage.clear()")

    # the prologue: its cutscene skips, and its fight begins
    page.goto(base + "?pointer=free")
    page.wait_for_selector("body[data-ready='true']", state="attached", timeout=20000)
    page.click("button[data-act='start']")
    page.click("button[data-act='prologue']")
    wait_screen(page, "cutscene")
    check(page.inner_text(".heading") != "", "the cutscene names its arena")
    page.keyboard.down("KeyX")
    wait_screen(page, "fight")
    page.keyboard.up("KeyX")
    check(probe(page).get("alive") == 1, "Arena 1 has one dog")
    check(probe(page).get("instances", 0) > 100, "the backdrop and the bodies are drawn")
