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


# T58: two standard pads, as Steam Input leaves them: its idle virtual Xbox
# pad in slot 0 ahead of the real DualSense in slot 1. Each records its own
# rumbles; `__padsOut` unplugs the DualSense and `__padsIn` plugs it back.
TWO_PADS = """
(() => {
  const make = (index, id) => {
    const buttons = Array.from({length: 17}, () => ({pressed: false, value: 0}));
    const rumbles = [];
    return {
      id, index, connected: true, mapping: 'standard', timestamp: 0,
      axes: [0, 0, 0, 0], buttons, rumbles,
      vibrationActuator: {type: 'dual-rumble', playEffect: (kind) => { rumbles.push(kind); return Promise.resolve('complete'); }},
    };
  };
  window.__two = [
    make(0, 'Xbox 360 Controller (XInput STANDARD GAMEPAD)'),
    make(1, 'DualSense Wireless Controller (STANDARD GAMEPAD Vendor: 054c Product: 0ce6)'),
  ];
  let plugged = true;
  window.__padsOut = () => { plugged = false; };
  window.__padsIn = () => { plugged = true; };
  window.__pressOn = (k, i, on) => { const b = window.__two[k].buttons[i]; b.pressed = on; b.value = on ? 1 : 0; };
  navigator.getGamepads = () => [window.__two[0], plugged ? window.__two[1] : null, null, null];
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


def play_drill_by_its_prompts(page, check, last, last_button):
    """T77: plays an open drill as a person does: waits for each prompt to
    stop the game, reads its button text, presses those keys (the modifier
    first) and lets go, until the drill is won. The prompt for `last` must
    name `last_button`."""
    mouse = {"Left click": 0, "Right click": 2}
    keys = {"Q": "KeyQ", "E": "KeyE", "Space": "Space", "F": "KeyF"}
    view = page.locator("#view")
    seen = None
    for _ in range(40):
        page.wait_for_selector("#prompt.paused:not([hidden]), body[data-screen='won']", state="attached", timeout=30000)
        if page.get_attribute("body", "data-screen") == "won":
            break
        action = page.get_attribute("body", "data-prompt")
        button = page.inner_text("#prompt .prompt-button").strip()
        if action == last:
            seen = button
        tick = probe(page).get("tick", 0)
        words = [w.replace(" (tap)", "") for w in button.split(" + ")]
        if not all(w in mouse or w in keys for w in words):
            check(False, f"the {action} prompt names keys a person can press (it says {button!r})")
            return
        for w in words:
            if w in mouse:
                view.dispatch_event("mousedown", {"button": mouse[w]})
            else:
                page.keyboard.down(keys[w])
            page.evaluate("() => new Promise(r => setTimeout(r, 60))")
        page.evaluate("() => new Promise(r => setTimeout(r, 100))")
        for w in reversed(words):
            if w in mouse:
                page.dispatch_event("body", "mouseup", {"button": mouse[w]})
            else:
                page.keyboard.up(keys[w])
        # a stopped drill does not tick: the press answered once it does
        wait_probe(page, "tick", lambda t, t0=tick: t > t0 + 2, f"the {action} prompt's keys start the drill again", check)
    check(seen == last_button, f"the {last} prompt names {last_button} (it said {seen!r})")
    wait_screen(page, "won")
    check(True, f"the {last} drill is won by pressing what its prompts name")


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
    # T71: the Waterspout, a new air string, has its entry and its video
    page.click("#moves button[data-act='move']:has-text('Waterspout')")
    page.wait_for_function("() => (document.querySelector('#moves video') || {}).src.includes('moves/waterspout')", timeout=10000)
    page.wait_for_function(VIDEO, timeout=20000)
    check(True, "the Waterspout's entry shows its own video")
    page.keyboard.press("Escape")
    wait_screen(page, "paused")
    check(True, "Escape goes back from Moves to the pause card")
    page.click("#card button[data-act='resume']")
    wait_screen(page, "sandbox")

    # T71: a new drill opens from Training: the Waterspout's, two dummies
    page.goto(base + "?pointer=free")
    page.wait_for_selector("body[data-ready='true']", state="attached", timeout=20000)
    page.click("button[data-act='training']")
    wait_screen(page, "menu")
    page.click(".story-list button.entry:has(.number:text-is('T39'))")
    page.wait_for_selector(".story-list button.entry[data-picked='true']:has(.number:text-is('T39'))", state="attached", timeout=10000)
    page.click("button[data-act='arena'][data-value='90']")
    wait_screen(page, "cutscene")
    page.keyboard.down("KeyX")
    wait_screen(page, "fight")
    page.keyboard.up("KeyX")
    wait_probe(page, "alive", lambda n: n == 2, "the Waterspout drill opens with its two dummies", check)
    play_drill_by_its_prompts(page, check, "waterspout", "Q + Space")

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
    # T58: Controllers sits between Moves and Menu
    check(page.locator("#card button.focused").get_attribute("data-act") == "controllers", "the d-pad moves on to Controllers")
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
    # T74 (act one, by keyboard): the answer's cutscene, its beat (two
    # lines), then the arrival at the overlook (one line, then two), five
    # presses of Enter to Arena 2's introduction
    wait_screen(page, "bridge")
    stored = page.evaluate("() => localStorage.getItem('save:' + location.pathname)")
    check('"answer":"b"' in stored and '"next":1' in stored, "key 2 chose the second answer, and the save holds it")
    check('"cutscene":{"key":"answer:arena1.won.dell:b:arena1:arena2"' in stored, "the save holds the cutscene pending")
    check(page.get_attribute("#cutscene img", "src") == "art/cutscenes/beat-arena1-02.webp", "act one: the cutscene opens on the answer's beat")
    check(page.inner_text("#talk .talk-title") == "The overlook", "act one: the cutscene is titled with the place it arrives at")
    check(page.locator("#talk .talk-heading").count() == 0, "the cutscene draws no empty heading")
    for _ in range(4):
        page.keyboard.press("Enter")
        page.evaluate("() => new Promise(r => setTimeout(r, 120))")
    check(page.get_attribute("#cutscene img", "src") == "art/cutscenes/arrive-arena2-2.webp", "four presses on, the arrival's second still")
    page.keyboard.press("Enter")
    wait_screen(page, "cutscene")
    check(page.inner_text(".heading") != "", "Enter after the last line: Arena 2's introduction")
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
    # T74: by pad, Options held skips the cutscene to Arena 3's introduction
    wait_screen(page, "bridge")
    page.evaluate("() => window.__press(9, true)")
    wait_screen(page, "cutscene")
    page.evaluate("() => window.__press(9, false)")
    stored = page.evaluate("() => localStorage.getItem('save:' + location.pathname)")
    check('"scene":"arena2.lost.dell","answer":"b"' in stored and '"cutscene":null' in stored, "Cross chose it, Options held skipped its cutscene, and the story went on to Arena 3")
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

    # T60 (act four, Part A): with Arena 21 won, act four's World 9 is on the
    # fights menu; Arena 22 opens from it, its first wave of 7 is cleared (the
    # playtest pause card's Clear the wave) and the second wave of 5 arrives
    seed({"version": 1, "grades": "-" * 20 + "B", "story": None})
    page.goto(base + "?pointer=free&playtest")
    page.wait_for_selector("body[data-ready='true']", state="attached", timeout=20000)
    page.click("button[data-act='start']")
    wait_screen(page, "menu")
    page.click("button[data-act='world'][data-value='9']")
    page.wait_for_selector(".story-list button.entry[data-picked='true']", state="attached", timeout=10000)
    check(page.inner_text(".story-list button.entry[data-picked='true']").startswith("22"), "World 9 opens at Arena 22")
    page.click("button[data-act='arena'][data-value='79']")
    wait_screen(page, "cutscene")
    page.keyboard.down("KeyX")
    wait_screen(page, "fight")
    page.keyboard.up("KeyX")
    wait_probe(page, "alive", lambda n: n == 7, "Arena 22's first wave is 7 strong", check)
    check(probe(page).get("wave") == 1, "the fight starts at its first wave")
    page.keyboard.press("Escape")
    wait_screen(page, "paused")
    page.click("#card button[data-act='clear_wave']")
    page.click("#card button[data-act='resume']")
    wait_screen(page, "fight")
    wait_probe(page, "wave", lambda w: w == 2, "the second wave arrives once the first is cleared", check)
    check(probe(page).get("alive") == 5, "the second wave is 5 strong")
    page.evaluate("() => localStorage.clear()")

    # T64 (act four, Part B): an act-four scene by key and by pad. A version
    # 5 save after act three's last ferry (interlude leave_together, route
    # 4, the convoy with you, Pim gone), Arena 22 won and its scene waiting:
    # the story menu names act four's place, the scene arena22.route4 plays
    # from its first line, and after its four lines key 1 chooses; again by
    # pad, Cross through the lines, the d-pad down, Cross chooses the second
    a4 = {"version": 5, "grades": "", "story": {"next": 21, "vars": {"route": 4, "evacuees": 1, "went": 1, "lean": 4, "pim": 0},
          "seen": [], "ending": None, "interlude": "leave_together", "pending": [1, 0, 0, 2, 0], "act3_next": 4}}
    seed(a4)
    page.goto(base + "?pointer=free")
    page.wait_for_selector("body[data-ready='true']", state="attached", timeout=20000)
    page.click("button[data-act='journal']")
    wait_screen(page, "journal")
    check(page.inner_text(".journal-next h2").startswith("22"), "the story menu offers Arena 22 after act three")
    check(page.inner_text(".journal-where") == "Act four: Back to the outer wall \u00b7 Fight 1 of 9", "the story menu says where you stand in act four")
    page.click("button[data-act='story_play']")
    wait_screen(page, "talk")
    check(page.inner_text("#talk .text").startswith("The dogs on the wall road are following"), "Arena 22's scene plays from its first line")
    for _ in range(4):
        page.keyboard.press("Enter")
        page.evaluate("() => new Promise(r => setTimeout(r, 120))")
    check(page.locator("#talk button.answer").count() == 3, "after its four lines, its three answers")
    page.keyboard.press("Digit1")
    # T74 (act four, by keyboard): the cutscene to the gatehouse, skipped
    # by holding X
    wait_screen(page, "bridge")
    check(page.inner_text("#talk .talk-title") == "The gatehouse", "act four: the cutscene arrives at the gatehouse")
    page.keyboard.down("KeyX")
    wait_screen(page, "cutscene")
    page.keyboard.up("KeyX")
    stored = page.evaluate("() => localStorage.getItem('save:' + location.pathname)")
    check('"scene":"arena22.route4","answer":"a"' in stored and '"next":22' in stored, "key 1 chose the first answer, and the story went on to Arena 23")
    seed(a4)
    page.goto(base + "?pointer=free")
    page.wait_for_selector("body[data-ready='true']", state="attached", timeout=20000)
    page.click("button[data-act='journal']")
    wait_screen(page, "journal")
    pad_tap(0)
    wait_screen(page, "talk")
    check(page.inner_text("#talk .text").startswith("The dogs on the wall road are following"), "by pad: Arena 22's scene plays")
    for _ in range(4):
        pad_tap(0)
    pad_tap(13)
    check(page.locator("#talk button.answer.focused").get_attribute("data-value") == "1", "by pad: the d-pad moves to the second answer")
    pad_tap(0)
    wait_screen(page, "bridge")
    stored = page.evaluate("() => localStorage.getItem('save:' + location.pathname)")
    check('"scene":"arena22.route4","answer":"b"' in stored, "by pad: Cross chose the second answer")
    page.evaluate("() => localStorage.clear()")

    cutscenes_by_touch(page, check, base, engine)
    two_pads(page, check, base)
    raccoon_by_link(page, check, base)


def raccoon_by_link(page, check, base):
    """T78: the raccoon is on the hero picker of the game Raycoon's link
    loads, open from the start, and on no other; picked, it fights in the
    sandbox."""
    sel = "[data-act='skin'][data-value='raccoon']"
    page.goto(base + "?pointer=free")
    page.wait_for_selector("body[data-ready='true']", state="attached", timeout=20000)
    page.click("button[data-act='start']")
    wait_screen(page, "menu")
    check(page.locator(sel).count() == 0, "the usual game's hero picker has no raccoon")
    page.goto(base + "?for=raycoon&pointer=free")
    page.wait_for_selector("body[data-ready='true']", state="attached", timeout=20000)
    page.click("button[data-act='start']")
    wait_screen(page, "menu")
    check(page.locator(sel).count() == 1 and page.inner_text(sel) == "The raccoon", "Raycoon's link puts the raccoon on the hero picker")
    page.click(sel)
    check(page.get_attribute(sel, "data-picked") == "true", "the raccoon is open from the start and is picked")
    page.click("button[data-act='sandbox']")
    wait_screen(page, "sandbox")
    check(page.inner_text("#message") == "", "the raccoon fights in the sandbox with no error")
    page.evaluate("() => localStorage.clear()")


def cutscenes_by_touch(page, check, base, engine):
    def seed(save):
        page.evaluate("s => localStorage.setItem('save:' + location.pathname, s)", json.dumps(save))
    # T74: acts two and three by touch, each a version 6 save with its
    # cutscene pending, so the story menu's Play resumes it: tapping the
    # line reads on to the fight. Act two: Arena 12's answer a, its beat
    # and the arrival at the brood pit (two stills of one line). Act three:
    # alone at the light, the edge from its first fight to the fish.
    v6 = {"next": 12, "vars": {}, "seen": [], "ending": None, "interlude": None, "pending": None, "act3_next": 0,
          "cutscene": {"key": "answer:arena12.convoy:a:arena12:arena13", "still": 0}}
    v6_act3 = dict(v6, next=21, interlude="alone_at_the_light", act3_next=1,
                   cutscene={"key": "edge:alone_at_the_light:act3_light_1:act3_light_fish", "still": 0})
    for act, story, first, title in [
        ("act two", v6, "beat-arena12-01.webp", "The brood pit"),
        ("act three", v6_act3, "route-alone-at-the-light-act3-light-1-1.webp", None),
    ]:
        seed({"version": 6, "grades": "", "story": story})
        page.goto(base + "?pointer=free")
        page.wait_for_selector("body[data-ready='true']", state="attached", timeout=20000)
        page.click("button[data-act='journal']")
        wait_screen(page, "journal")
        page.click("button[data-act='story_play']")
        wait_screen(page, "bridge")
        check(page.get_attribute("#cutscene img", "src") == "art/cutscenes/" + first, f"{act}: the pending cutscene resumes at its first still")
        if title:
            check(page.inner_text("#talk .talk-title") == title, f"{act}: titled with the place it arrives at")
        else:
            check(page.inner_text("#talk .talk-title") != "", f"{act}: titled with the route")
        fits = []
        for _ in range(12):
            if page.get_attribute("body", "data-screen") != "bridge":
                break
            # every line inside the window, nothing wider than the page
            fits.append(page.evaluate("""() => {
                const r = document.querySelector('#talk').getBoundingClientRect();
                const d = document.documentElement;
                return r.left >= 0 && r.right <= innerWidth + 1 && r.bottom <= innerHeight + 1 && r.top >= 0
                    && d.scrollWidth <= innerWidth + 1;
            }"""))
            if "iphone" in engine:
                page.tap("#talk .said")
            else:
                page.click("#talk .said")
            page.evaluate("() => new Promise(r => setTimeout(r, 150))")
        check(fits and all(fits), f"{act}: each line fits the window ({page.viewport_size['width']} px wide)")
        check(page.get_attribute("body", "data-screen") == "cutscene", f"{act}: tapping the line reads on to the fight's introduction")
    page.evaluate("() => localStorage.clear()")



def two_pads(page, check, base):
    """T58: Steam's idle virtual pad ahead of the DualSense. The title's
    Controllers screen lists both and reads the first; Pair, then a press on
    the DualSense pairs it; the pairing is saved; in the sandbox the
    DualSense's Square lands hits (its own rumble) while the virtual pad's
    presses go nowhere; unplugged, the first is read and the screen says
    so; plugged back, the DualSense is read again."""
    def tap_on(k, i):
        page.evaluate(f"() => window.__pressOn({k}, {i}, true)")
        page.evaluate("() => new Promise(r => setTimeout(r, 90))")
        page.evaluate(f"() => window.__pressOn({k}, {i}, false)")
        page.evaluate("() => new Promise(r => setTimeout(r, 150))")
    page.evaluate("() => localStorage.clear()")
    page.add_init_script(TWO_PADS)
    page.goto(base + "?pointer=free")
    page.wait_for_selector("body[data-ready='true']", state="attached", timeout=20000)
    page.click("#card button[data-act='controllers']")
    wait_screen(page, "controllers")
    page.wait_for_selector("#controllers tr[data-slot='2']", state="attached", timeout=10000)
    check(page.locator("#controllers tr[data-slot]").count() == 2, "Controllers lists both pads")
    check(page.inner_text("#controllers tr[data-slot='2'] td:nth-child(2)") == "DualSense Wireless Controller", "the DualSense's id is tidied to its name")
    check(page.get_attribute("#controllers tr[data-slot='1']", "data-read") == "true", "unpaired, the first pad is read")
    check(page.inner_text("#controllers .pads-steam").startswith("No controller here while Steam runs?"), "the screen says what to do in Steam")
    page.click("#controllers button[data-act='pads_pair']")
    page.wait_for_selector("#controllers .pads-status.waiting", state="attached", timeout=10000)
    check(page.inner_text("#controllers .pads-status") == "Press any button on the controller you want to use.", "Pair waits for a press")
    tap_on(1, 0)
    wait_probe(page, "pad", lambda s: s == 1, "a press on the DualSense pairs it", check)
    page.wait_for_selector("#controllers tr[data-slot='2'][data-paired='true']", state="attached", timeout=10000)
    check(page.inner_text("#controllers .pads-status").startswith("Paired: DualSense Wireless Controller."), "the screen names the paired pad")
    check(page.get_attribute("body", "data-screen") == "controllers", "the press that paired pressed nothing")
    stored = page.evaluate("() => localStorage.getItem('save:' + location.pathname)") or ""
    check('"pad":{"id":"DualSense Wireless Controller (STANDARD GAMEPAD Vendor: 054c Product: 0ce6)","slot":1}' in stored, "the pairing is saved")
    # the virtual pad's Circle goes nowhere; Escape goes back to the title
    tap_on(0, 1)
    check(page.get_attribute("body", "data-screen") == "controllers", "the virtual pad's Circle goes nowhere")
    page.keyboard.press("Escape")
    wait_screen(page, "title")

    # after a reload the pairing holds; in the sandbox only the DualSense fights
    page.goto(base + "?pointer=free")
    page.wait_for_selector("body[data-ready='true']", state="attached", timeout=20000)
    wait_probe(page, "pad", lambda s: s == 1, "after a reload the DualSense is read", check)
    page.click("button[data-act='start']")
    page.click("button[data-act='sandbox']")
    wait_screen(page, "sandbox")
    page.click("button[data-act='spawn'][data-value='dog']")
    wait_probe(page, "enemies", lambda n: n == 1, "the sandbox spawns a dog", check)
    for _ in range(12):
        page.evaluate("() => { window.__two[0].axes[1] = -1; }")
        tap_on(0, 2)
    page.evaluate("() => { window.__two[0].axes[1] = 0; }")
    check(probe(page).get("device") == "keyboard", "the virtual pad's stick and Square are not read")
    landed = False
    for _ in range(80):
        page.evaluate("() => { window.__two[1].axes[1] = -1; }")
        tap_on(1, 2)
        if page.evaluate("() => window.__two[1].rumbles.length") > 0:
            landed = True
            break
    page.evaluate("() => { window.__two[1].axes[1] = 0; }")
    check(probe(page).get("device") == "playstation", "the DualSense is read")
    check(landed, "the DualSense's Square lands a hit and rumbles it")
    check(page.evaluate("() => window.__two[0].rumbles.length") == 0, "the virtual pad is never rumbled")

    # unplugged: the first pad stands in, and the screen says so; back, read again
    page.keyboard.press("Escape")
    wait_screen(page, "paused")
    page.click("#card button[data-act='controllers']")
    wait_screen(page, "controllers")
    page.evaluate("() => window.__padsOut()")
    wait_probe(page, "pad", lambda s: s == 0, "unplugged, the first pad is read", check)
    page.wait_for_selector("#controllers .pads-status.lost", state="attached", timeout=10000)
    check(page.inner_text("#controllers .pads-status").startswith("The paired controller is not connected."), "the screen says the paired pad is gone")
    page.evaluate("() => window.__padsIn()")
    wait_probe(page, "pad", lambda s: s == 1, "plugged back, the DualSense is read again", check)
    tap_on(1, 1)
    wait_screen(page, "paused")
    check(True, "the DualSense's Circle goes back to the pause card")
    page.evaluate("() => localStorage.clear()")
