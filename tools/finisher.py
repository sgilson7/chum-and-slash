#!/usr/bin/env python3
"""T36: the keeper's finisher. Writes data/finisher.json (the bodies'
tracks, the camera's shots and the cues) and gives tools/clips.py the three
clips: keeper_spent (kneeling, beaten), keeper_finish and hero_finish.

The scene, 540 ticks (9 s at 60 a second), in the frame the core sets up:
forward runs from the hero to the spot the keeper knelt on; side is to the
right of forward. Positions are mm, angles degrees.

  0-50     both faces in view: the keeper kneels, then lifts its mask
  50-95    it rises over the hero, all four arms spread high
  95-112   the four blades come down; the hero blocks overhead; the clash
  112-215  the blade struggle: the keeper bears down, the hero sinks to a knee
  215-258  the hero turns the blades aside, steps under and flips it high
  258-300  the keeper turns over in the air; the hero leaps after it
  300-345  above it, the hero raises the blade and cuts it in two (324)
  345-400  the halves fall; the hero turns in the air and lands
  400-540  the hero rises with its back to the halves and flicks the blade

Shots follow the cuts listed in CAMERA. Run: python3 tools/finisher.py (and
python3 tools/clips.py, which takes the clips from here).
"""

import json
import math
from pathlib import Path

LEN = 540
SLICE = 324


def K(t, x=0, y=0, z=0, e="inout"):
    return [t, [x, y, z], e]


def keyset(base, t, e="inout", **over):
    """Every joint of `base` keyed at t, some overridden: name=(x, y, z)."""
    f = {}
    for j, a in base.items():
        a = over.get(j, a)
        f[j] = K(t, *a, e=e)
    return f


def merge(frames):
    out = {}
    for f in frames:
        for j, k in f.items():
            out.setdefault(j, []).append(k)
    return out


# ------------------------------------------------------------------ the hero

HERO = {j: (0, 0, 0) for j in ["hips", "chest", "head", "r_shoulder", "r_elbow", "tool",
                               "l_shoulder", "l_elbow", "r_hip", "r_knee", "l_hip", "l_knee"]}

# the tool held low at the side, point down and back: the ready stance
READY = dict(r_shoulder=(-10, 0, 14), r_elbow=(25, 0, 0), tool=(20, 0, 0), l_shoulder=(5, 0, -10),
             l_elbow=(15, 0, 0), chest=(4, 0, 0), r_hip=(6, 0, 0), r_knee=(-10, 0, 0), l_hip=(6, 0, 0), l_knee=(-10, 0, 0))
# overhead block: both hands up, the haft across above the head
BLOCK = dict(r_shoulder=(150, 0, 35), r_elbow=(95, 0, 0), tool=(0, 0, -95), l_shoulder=(150, 0, -35),
             l_elbow=(95, 0, 0), chest=(-4, 0, 0), head=(14, 0, 0),
             r_hip=(25, 0, 0), r_knee=(-45, 0, 0), l_hip=(20, 0, 0), l_knee=(-40, 0, 0))
# the block borne down to one knee (the right knee on the ground)
KNEEL_BLOCK = dict(BLOCK, r_shoulder=(135, 0, 40), l_shoulder=(135, 0, -40), r_elbow=(110, 0, 0), l_elbow=(110, 0, 0),
                   chest=(-14, 0, 0), head=(24, 0, 0),
                   r_hip=(-10, 0, 0), r_knee=(-95, 0, 0), l_hip=(85, 0, 0), l_knee=(-95, 0, 0))
# the blades turned aside to the right, the body ducking in
TURN_ASIDE = dict(r_shoulder=(70, -30, 75), r_elbow=(40, 0, 0), tool=(0, 0, -60), l_shoulder=(80, 0, -20),
                  l_elbow=(60, 0, 0), chest=(-30, -35, 0), head=(10, 20, 0),
                  r_hip=(40, 0, 0), r_knee=(-70, 0, 0), l_hip=(55, 0, 0), l_knee=(-80, 0, 0))
# the heave: left arm driving up under it, the body uncoiling, arched back
HEAVE = dict(r_shoulder=(60, 0, 60), r_elbow=(30, 0, 0), tool=(0, 0, -40), l_shoulder=(175, 0, -15),
             l_elbow=(10, 0, 0), chest=(22, 20, 0), head=(30, 0, 0),
             r_hip=(-10, 0, 0), r_knee=(-15, 0, 0), l_hip=(20, 0, 0), l_knee=(-20, 0, 0))
# the crouch before the leap, looking up
CROUCH = dict(r_shoulder=(-30, 0, 25), r_elbow=(30, 0, 0), tool=(30, 0, 0), l_shoulder=(-25, 0, -20),
              l_elbow=(20, 0, 0), chest=(-25, 0, 0), head=(45, 0, 0),
              r_hip=(70, 0, 0), r_knee=(-110, 0, 0), l_hip=(70, 0, 0), l_knee=(-110, 0, 0))
# rising, legs tucked, the blade drawn back over the right shoulder
LEAP = dict(r_shoulder=(160, 0, 30), r_elbow=(100, 0, 0), tool=(20, 0, 0), l_shoulder=(60, 0, -40),
            l_elbow=(40, 0, 0), chest=(-10, 0, 0), head=(30, 0, 0),
            r_hip=(80, 0, 0), r_knee=(-120, 0, 0), l_hip=(50, 0, 0), l_knee=(-70, 0, 0))
# the apex: both hands high, the body arched like a drawn bow
APEX = dict(r_shoulder=(178, 0, 12), r_elbow=(40, 0, 0), tool=(10, 0, 0), l_shoulder=(178, 0, -12),
            l_elbow=(40, 0, 0), chest=(24, 0, 0), head=(-10, 0, 0),
            r_hip=(-15, 0, 0), r_knee=(-60, 0, 0), l_hip=(10, 0, 0), l_knee=(-30, 0, 0))
# the cut followed through: the blade down and forward, the body folded
CUT = dict(r_shoulder=(20, 0, 10), r_elbow=(5, 0, 0), tool=(-10, 0, 0), l_shoulder=(30, 0, -10),
           l_elbow=(10, 0, 0), chest=(-40, 0, 0), head=(-15, 0, 0),
           r_hip=(70, 0, 0), r_knee=(-40, 0, 0), l_hip=(30, 0, 0), l_knee=(-20, 0, 0))
# falling, opening out for the landing
FALL = dict(r_shoulder=(30, 0, 70), r_elbow=(10, 0, 0), tool=(0, 0, 0), l_shoulder=(30, 0, -60),
            l_elbow=(10, 0, 0), chest=(-10, 0, 0), head=(-10, 0, 0),
            r_hip=(30, 0, 0), r_knee=(-30, 0, 0), l_hip=(45, 0, 0), l_knee=(-50, 0, 0))
# the landing: right knee down, left hand on the ground, blade out behind
LAND = dict(r_shoulder=(-25, 0, 75), r_elbow=(10, 0, 0), tool=(0, 0, 0), l_shoulder=(55, 0, -15),
            l_elbow=(5, 0, 0), chest=(-35, 0, 0), head=(-20, 0, 0),
            r_hip=(-15, 0, 0), r_knee=(-100, 0, 0), l_hip=(95, 0, 0), l_knee=(-100, 0, 0))
# standing again, the blade low and out, head up
STAND = dict(r_shoulder=(-15, 0, 30), r_elbow=(15, 0, 0), tool=(10, 0, 0), l_shoulder=(0, 0, -8),
             l_elbow=(10, 0, 0), chest=(6, 0, 0), head=(4, 0, 0),
             r_hip=(4, 0, 0), r_knee=(-6, 0, 0), l_hip=(4, 0, 0), l_knee=(-6, 0, 0))
# the flick: the blade snapped down and out
FLICK = dict(STAND, r_shoulder=(30, 0, 50), r_elbow=(70, 0, 0), tool=(-30, 0, 0))


def tremble(pose, k):
    """The struggle's shake: the arms and chest a few degrees off, by turn."""
    s = 3 if k % 2 else -3
    out = dict(pose)
    for j in ("r_shoulder", "l_shoulder", "chest"):
        x, y, z = out[j]
        out[j] = (x + s, y, z)
    return out


def mix(a, b, u):
    return {j: tuple(round(a[j][i] + (b[j][i] - a[j][i]) * u) for i in range(3)) for j in a}


def full(over):
    return {**HERO, **over}


def hero_clip():
    f = [keyset(HERO, 0, **READY), keyset(HERO, 40, **READY), keyset(HERO, 60, **dict(READY, head=(12, 0, 0))),
         keyset(HERO, 92, **dict(READY, head=(16, 0, 0))), keyset(HERO, 101, "out", **BLOCK)]
    # the struggle: sinking from the block to the knee, shaking
    a, b = full(BLOCK), full(KNEEL_BLOCK)
    for i, t in enumerate(range(106, 211, 6)):
        f.append(keyset(HERO, t, **tremble(mix(a, b, (t - 106) / 104), i)))
    f += [keyset(HERO, 214, **KNEEL_BLOCK), keyset(HERO, 221, "out", **TURN_ASIDE), keyset(HERO, 236, "out", **HEAVE),
          keyset(HERO, 246, **HEAVE), keyset(HERO, 260, **CROUCH), keyset(HERO, 274, "out", **LEAP),
          keyset(HERO, 296, **dict(LEAP, r_shoulder=(170, 0, 20))), keyset(HERO, 312, "out", **APEX),
          keyset(HERO, 318, **APEX), keyset(HERO, 326, "linear", **CUT), keyset(HERO, 346, **CUT),
          keyset(HERO, 370, **FALL), keyset(HERO, 396, **FALL), keyset(HERO, 402, "out", **LAND),
          keyset(HERO, 444, **LAND), keyset(HERO, 478, **STAND), keyset(HERO, 486, "out", **FLICK),
          keyset(HERO, 496, **STAND), keyset(HERO, LEN, **STAND)]
    # nothing cuts in until it ends
    return {"len": LEN, "keys": merge(f), "events": {"cancel": LEN}}


# ---------------------------------------------------------------- the keeper

KEEPER = {j: (0, 0, 0) for j in ["hips", "chest", "neck", "head", "ur_shoulder", "ur_elbow", "ul_shoulder", "ul_elbow",
                                 "lr_shoulder", "lr_elbow", "ll_shoulder", "ll_elbow", "r_hip", "r_knee", "r_ankle",
                                 "l_hip", "l_knee", "l_ankle"]}

# beaten: on its knees, chest sunk, mask bowed, arms hanging
SPENT = dict(hips=(0, 0, 0), chest=(-30, 0, 0), neck=(-25, 0, 0), head=(-15, 0, 0),
             ur_shoulder=(10, 0, 20), ur_elbow=(20, 0, 0), ul_shoulder=(10, 0, -20), ul_elbow=(20, 0, 0),
             lr_shoulder=(5, 0, 15), lr_elbow=(15, 0, 0), ll_shoulder=(5, 0, -15), ll_elbow=(15, 0, 0),
             r_hip=(80, 0, 0), r_knee=(-90, 0, 0), r_ankle=(10, 0, 0),
             l_hip=(-5, 0, 0), l_knee=(-95, 0, 0), l_ankle=(0, 0, 0))
LIFT = dict(SPENT, chest=(-10, 0, 0), neck=(10, 0, 0), head=(10, 0, 0))
# risen over the hero, all four arms high and wide, the chest thrown back
TOWER = dict(KEEPER, chest=(18, 0, 0), neck=(-10, 0, 0), head=(-12, 0, 0),
             ur_shoulder=(165, 0, 55), ur_elbow=(40, 0, 0), ul_shoulder=(165, 0, -55), ul_elbow=(40, 0, 0),
             lr_shoulder=(120, 0, 70), lr_elbow=(50, 0, 0), ll_shoulder=(120, 0, -70), ll_elbow=(50, 0, 0),
             r_hip=(10, 0, 0), r_knee=(-15, 0, 0), l_hip=(-5, 0, 0), l_knee=(-10, 0, 0))
# the four blades brought down on the hero
STRIKE = dict(KEEPER, chest=(-22, 0, 0), neck=(-10, 0, 0), head=(-5, 0, 0),
              ur_shoulder=(85, 0, 15), ur_elbow=(25, 0, 0), ul_shoulder=(85, 0, -15), ul_elbow=(25, 0, 0),
              lr_shoulder=(75, 0, 25), lr_elbow=(30, 0, 0), ll_shoulder=(75, 0, -25), ll_elbow=(30, 0, 0),
              r_hip=(25, 0, 0), r_knee=(-30, 0, 0), l_hip=(-15, 0, 0), l_knee=(-20, 0, 0))
# bearing down: leaning in over the hero
PRESS = dict(STRIKE, chest=(-38, 0, 0), neck=(-15, 0, 0), head=(-10, 0, 0),
             ur_shoulder=(70, 0, 12), ul_shoulder=(70, 0, -12), lr_shoulder=(60, 0, 22), ll_shoulder=(60, 0, -22),
             r_hip=(35, 0, 0), r_knee=(-35, 0, 0), l_hip=(-25, 0, 0), l_knee=(-15, 0, 0))
# thrown off balance, arms flung wide
STUMBLE = dict(PRESS, chest=(-50, 0, 0), ur_shoulder=(110, 0, 80), ul_shoulder=(110, 0, -80),
               lr_shoulder=(90, 0, 85), ll_shoulder=(90, 0, -85), ur_elbow=(10, 0, 0), ul_elbow=(10, 0, 0))
# turning over in the air: limbs flung out
SPRAWL = dict(KEEPER, chest=(10, 0, 0), neck=(20, 0, 0), head=(10, 0, 0),
              ur_shoulder=(100, 0, 95), ul_shoulder=(100, 0, -95), lr_shoulder=(60, 0, 100), ll_shoulder=(60, 0, -100),
              ur_elbow=(30, 0, 0), ul_elbow=(30, 0, 0), lr_elbow=(30, 0, 0), ll_elbow=(30, 0, 0),
              r_hip=(40, 0, 10), r_knee=(-60, 0, 0), l_hip=(20, 0, -10), l_knee=(-40, 0, 0))
LIMP = dict(SPRAWL, chest=(20, 0, 0), neck=(30, 0, 0), ur_shoulder=(140, 0, 80), ul_shoulder=(140, 0, -80),
            lr_shoulder=(120, 0, 70), ll_shoulder=(120, 0, -70), r_hip=(10, 0, 0), r_knee=(-10, 0, 0),
            l_hip=(5, 0, 0), l_knee=(-5, 0, 0))

# the backflip: the hips' pitch over the throw, in steps under half a turn
# (450 degrees ends lying flat, mask up, head away from the hero)
FLIP = [(222, 0), (240, 100), (256, 200), (274, 300), (294, 400), (324, 450), (346, 460), (386, 450)]


def keeper_clips():
    out = {}
    breathe = merge([keyset(KEEPER, 0, **SPENT), keyset(KEEPER, 45, **dict(SPENT, chest=(-26, 0, 0), neck=(-22, 0, 0))),
                     keyset(KEEPER, 90, **SPENT)])
    out["keeper_spent"] = {"len": 90, "keys": breathe, "loop": True, "root": [[0, 0, -450], [90, 0, -450]]}
    f = [keyset(KEEPER, 0, **SPENT), keyset(KEEPER, 36, **SPENT), keyset(KEEPER, 50, "out", **LIFT),
         keyset(KEEPER, 84, **TOWER), keyset(KEEPER, 95, **dict(TOWER, chest=(24, 0, 0))),
         keyset(KEEPER, 103, "linear", **STRIKE)]
    for i, t in enumerate(range(108, 211, 6)):
        f.append(keyset(KEEPER, t, **tremble_k(mix_k(STRIKE, PRESS, (t - 108) / 102), i)))
    f += [keyset(KEEPER, 214, **PRESS), keyset(KEEPER, 222, "out", **STUMBLE), keyset(KEEPER, 240, **SPRAWL),
          keyset(KEEPER, 324, **SPRAWL), keyset(KEEPER, 346, **LIMP), keyset(KEEPER, LEN, **LIMP)]
    keys = merge(f)
    # the hips carry the flip
    keys["hips"] = [K(t, wrap(a), 0, 0, "inout" if t != 222 else "out") for t, a in FLIP] + [K(LEN, 90)]
    out["keeper_finish"] = {"len": LEN, "keys": keys, "events": {}}
    return out


def wrap(a):
    a %= 360
    return a - 360 if a > 180 else a


def mix_k(a, b, u):
    a, b = {**KEEPER, **a}, {**KEEPER, **b}
    return {j: tuple(round(a[j][i] + (b[j][i] - a[j][i]) * u) for i in range(3)) for j in a}


def tremble_k(pose, k):
    s = 3 if k % 2 else -3
    out = dict(pose)
    for j in ("ur_shoulder", "ul_shoulder", "chest"):
        x, y, z = out[j]
        out[j] = (x + s, y, z)
    return out


def clips():
    c = keeper_clips()
    c["hero_finish"] = hero_clip()
    return c


# ---------------------------------------------------------------- the tracks

def arc(t0, t1, a, b, shape, step=3):
    """Samples from a to b over t0..t1 along shape(u) for u in 0..1."""
    out = []
    for t in range(t0, t1 + 1, step):
        u = (t - t0) / (t1 - t0)
        out.append((t, a + (b - a) * shape(u)))
    if out[-1][0] != t1:
        out.append((t1, b))
    return out


def ease_out(u):
    return 1 - (1 - u) ** 2


def ease_in(u):
    return u * u


def lin(u):
    return u


def build(rows):
    """rows: lists of (t, fwd, up, yaw); sorted, deduplicated by tick."""
    seen = {}
    for t, f, u, y in rows:
        seen[t] = [t, round(f), round(u), round(y)]
    return [seen[t] for t in sorted(seen)]


def hero_track():
    rows = [(0, -1400, 0, 0), (95, -1400, 0, 0), (103, -1400, -90, 0), (112, -1400, -110, 0),
            (210, -1400, -430, 0), (214, -1400, -430, 0), (222, -950, -300, 0), (236, -900, 0, 0),
            (246, -880, 0, 0), (260, -820, -260, 0)]
    # the leap: up past the keeper, slowing to the top
    for t, u in arc(262, 300, -260, 3950, ease_out):
        rows.append((t, -820 + (t - 262) * 3, u, 0))
    rows += [(312, -700, 4020, 0), (318, -700, 4030, 0), (326, -690, 3990, 0), (346, -700, 3880, 0)]
    # the fall, turning to face away from the halves
    for t, u in arc(346, 398, 3880, 0, ease_in):
        k = (t - 346) / 52
        rows.append((t, -700 - 900 * k, u, min(180, max(0, (t - 350) * 180 / 42))))
    rows += [(402, -1600, -440, 180), (444, -1600, -440, 180), (478, -1600, 0, 180), (LEN, -1600, 0, 180)]
    return build(rows)


def foe_track():
    rows = [(0, 0, -520, 0), (40, 0, -520, 0), (84, -150, 0, 0), (95, -150, 0, 0), (103, -350, 0, 0),
            (210, -460, 0, 0), (214, -470, 0, 0), (222, -650, 120, 0)]
    for t, u in arc(222, 300, 120, 2480, ease_out):
        rows.append((t, -650 + (t - 222) * 4, u, 0))
    rows += [(324, -320, 2540, 0), (346, -300, 2460, 0)]
    for t, u in arc(346, 386, 2460, -880, ease_in):
        rows.append((t, -300 + (t - 346) * 15, u, 0))
    rows += [(LEN, 300, -880, 0)]
    return build(rows)


# ---------------------------------------------------------------- the camera

def shot(t, eye, look, fov, roll=0, cut=False, ease=True):
    k = {"t": t, "eye": eye, "look": look, "fov": fov}
    if roll:
        k["roll"] = roll
    if cut:
        k["cut"] = True
    if ease:
        k["ease"] = True
    return k


CAMERA = [
    # 1: both faces in profile, pushing in
    shot(0, [3300, 1500, -700], [0, 1350, -700], 40, cut=True),
    shot(50, [2500, 1550, -700], [0, 1450, -700], 38),
    # 2: low behind the hero's shoulder, the keeper towering
    shot(50, [1500, 600, -3700], [-200, 1900, -300], 50, cut=True),
    shot(101, [1350, 550, -3400], [-200, 2100, -300], 48),
    # 3: the clash, close on both faces with the blades between
    shot(101, [2500, 1800, -850], [0, 1750, -850], 40, cut=True),
    shot(112, [2400, 1800, -850], [0, 1700, -850], 39),
    # 4: the struggle, pushing in and tilting
    shot(112, [2800, 1600, -800], [0, 1550, -800], 38, cut=True, ease=False),
    shot(175, [2000, 1400, -800], [0, 1400, -800], 34, roll=12),
    # 5: over the keeper's shoulder, down on the hero at bay
    shot(175, [-1500, 3700, 1000], [0, 900, -1400], 50, roll=-6, cut=True),
    shot(215, [-1300, 3500, 800], [0, 850, -1400], 48, roll=-8),
    # 6: low and wide for the turn and the throw, tilting up after it
    shot(215, [4300, 450, -500], [0, 1300, -700], 50, cut=True),
    shot(236, [4300, 450, -500], [0, 1700, -650], 50),
    shot(258, [4200, 500, -500], [0, 3300, -450], 52),
    # 7: a worm's eye from behind the hero, the sky above
    shot(258, [500, 250, -2700], [0, 3800, -400], 62, cut=True),
    shot(300, [400, 200, -2550], [0, 4700, -500], 62),
    # 8: in the air, side on, both against the sky; the cut
    shot(300, [5600, 2300, -500], [0, 4500, -500], 50, cut=True),
    shot(345, [4800, 2400, -500], [0, 4300, -500], 46),
    # 9: from in front of the landing, following the fall
    shot(345, [700, 600, -5400], [0, 4300, -900], 46, cut=True),
    shot(400, [650, 450, -5200], [0, 900, -1400], 44),
    # 10: low, three-quarter, the hero rising with the halves behind
    shot(400, [2100, 500, -5600], [0, 1050, -1200], 40, cut=True),
    shot(LEN, [1600, 600, -4700], [0, 1150, -1200], 37),
]


def beat(t, kind, name="", n=0):
    b = {"t": t, "kind": kind}
    if name:
        b["name"] = name
    if n:
        b["n"] = n
    return b


BEATS = [
    beat(4, "sound", "fin_hum"),
    beat(56, "sound", "whirl", n=-5),
    beat(96, "sound", "swing", n=-3),
    beat(103, "sound", "fin_clash"), beat(103, "rumble", "fin_clash"), beat(103, "shake", n=45), beat(103, "flash", n=3),
    beat(118, "sound", "fin_grind"), beat(148, "sound", "fin_grind", n=1), beat(178, "sound", "fin_grind", n=2),
    beat(216, "sound", "fin_clash", n=3), beat(216, "shake", n=20),
    beat(226, "sound", "whirl", n=-2), beat(230, "rumble", "heavy_hit"), beat(230, "shake", n=25),
    beat(262, "sound", "whirl", n=2),
    beat(319, "sound", "swing", n=-6),
    beat(SLICE, "slice"), beat(SLICE, "sound", "fin_slice"), beat(SLICE, "rumble", "fin_slice"),
    beat(SLICE, "flash", n=8), beat(SLICE, "shake", n=55),
    beat(386, "sound", "fin_thud"), beat(386, "shake", n=40),
    beat(399, "sound", "fin_thud", n=4), beat(399, "rumble", "heavy_hit"), beat(399, "shake", n=30),
    beat(484, "sound", "swing", n=4),
    beat(490, "glow"),
]


def main():
    spec = {
        "len": LEN,
        "reach_mm": 1300,
        "hero_clip": "hero_finish",
        "foe_clip": "keeper_finish",
        "hero": hero_track(),
        "foe": foe_track(),
        "camera": CAMERA,
        "beats": BEATS,
        "bars_in": 20,
        "bars_out": 30,
        "sparks": [104, 213, -1080, 1650],
        "split_mm": 22,
        "split_max_mm": 950,
        "streak": 30,
    }
    out = {
        "_about": "T36: the keeper's finisher, made by tools/finisher.py (its docstring lists the beats). Tracks are [tick, forward mm, up mm, yaw degrees] in the scene's frame (forward from the hero to the spot the keeper knelt on); camera keys are [side, up, forward] mm in the same frame.",
        "finishers": {"keeper": spec},
    }
    path = Path(__file__).resolve().parents[1] / "data" / "finisher.json"
    path.write_text(json.dumps(out, indent=1) + "\n")
    print(f"wrote {path}")


if __name__ == "__main__":
    main()
