#!/usr/bin/env python3
"""Writes data/clips.json: the hero's and the dog's keyed clips.

Each key is [tick, [x, y, z] degrees, ease into this key]. Positive x swings
a hanging limb forward, positive y turns left (counter-clockwise from above),
z rolls. Root curves are [tick, forward mm, up mm]. Timings start from the
plan's numbers (PLAN.md "Starting numbers": light 5/3/6/10, heavy 14/4/10/16)
and change in the feel rounds. Strike segments are linear so no tick turns
a joint more than 45 degrees (clip.rs MAX_STEP_DEG). Run: python3 tools/clips.py
"""

import copy
import json
from pathlib import Path


def K(t, x=0, y=0, z=0, e="inout"):
    return [t, [x, y, z], e]


# The hero's guard: tool held forward and low in the right hand.
GUARD = {
    "r_shoulder": (25, 0, 8),
    "r_elbow": (45, 0, 0),
    "l_shoulder": (15, 0, -8),
    "l_elbow": (30, 0, 0),
    "chest": (6, 0, 0),
    "r_hip": (8, 0, 0),
    "r_knee": (-12, 0, 0),
    "l_hip": (8, 0, 0),
    "l_knee": (-12, 0, 0),
}


def guard_at(t, e="inout", but=()):
    return {j: K(t, *a, e=e) for j, a in GUARD.items() if j not in but}


def clip(length, keys, loop=False, root=None, events=None):
    c = {"len": length, "keys": keys}
    if loop:
        c["loop"] = True
    if root:
        c["root"] = root
    if events:
        c["events"] = events
    return c


def merge(*frames):
    """frames: lists of {joint: key}; returns {joint: [keys]}."""
    out = {}
    for f in frames:
        for j, k in f.items():
            out.setdefault(j, []).append(k)
    return out


def g(t, e="inout", **over):
    """The guard at tick t, with some joints overridden: name=(x, y, z)."""
    f = guard_at(t, e, but=over.keys())
    for j, a in over.items():
        f[j] = K(t, *a, e=e)
    return f


def attack(phases, hit, cancel, length, poses, forward_mm, strike_tick, up_mm=0):
    """poses: list of (tick, ease, overrides)."""
    frames = [g(t, e, **o) for t, e, o in poses]
    return clip(
        length,
        merge(*frames),
        root=[[0, 0, 0], [phases[0], forward_mm // 5, 0], [strike_tick, forward_mm, up_mm], [length, forward_mm, up_mm]],
        events={"hit": hit, "cancel": cancel, "phases": phases},
    )


def hero():
    c = {}
    c["idle"] = clip(90, merge(g(0), g(45, chest=(9, 0, 0), r_elbow=(50, 0, 0)), g(90)), loop=True)

    def run(n, amp, lean):
        h = n // 2
        q = n // 4
        return clip(
            n,
            merge(
                g(0, r_hip=(amp, 0, 0), l_hip=(-amp, 0, 0), r_knee=(-20, 0, 0), l_knee=(-70, 0, 0),
                  l_shoulder=(amp, 0, -8), r_shoulder=(25 - amp // 2, 0, 8), chest=(lean, 0, 0)),
                g(q, r_hip=(0, 0, 0), l_hip=(0, 0, 0), r_knee=(-60, 0, 0), l_knee=(-30, 0, 0),
                  l_shoulder=(15, 0, -8), r_shoulder=(25, 0, 8), chest=(lean, 0, 0)),
                g(h, r_hip=(-amp, 0, 0), l_hip=(amp, 0, 0), r_knee=(-70, 0, 0), l_knee=(-20, 0, 0),
                  l_shoulder=(-amp, 0, -8), r_shoulder=(25 + amp // 2, 0, 8), chest=(lean, 0, 0)),
                g(h + q, r_hip=(0, 0, 0), l_hip=(0, 0, 0), r_knee=(-30, 0, 0), l_knee=(-60, 0, 0),
                  l_shoulder=(15, 0, -8), r_shoulder=(25, 0, 8), chest=(lean, 0, 0)),
                g(n, r_hip=(amp, 0, 0), l_hip=(-amp, 0, 0), r_knee=(-20, 0, 0), l_knee=(-70, 0, 0),
                  l_shoulder=(amp, 0, -8), r_shoulder=(25 - amp // 2, 0, 8), chest=(lean, 0, 0)),
            ),
            loop=True,
        )

    c["run"] = run(36, 35, 12)
    c["sprint"] = run(28, 50, 22)
    c["jump"] = clip(16, merge(g(0), g(6, r_hip=(50, 0, 0), l_hip=(30, 0, 0), r_knee=(-90, 0, 0), l_knee=(-70, 0, 0)),
                                g(16, r_hip=(40, 0, 0), l_hip=(20, 0, 0), r_knee=(-60, 0, 0), l_knee=(-50, 0, 0))))
    c["fall"] = clip(30, merge(g(0, r_hip=(40, 0, 0), l_hip=(20, 0, 0), r_knee=(-60, 0, 0), l_knee=(-50, 0, 0)),
                               g(15, r_hip=(30, 0, 0), l_hip=(30, 0, 0), r_knee=(-50, 0, 0), l_knee=(-50, 0, 0)),
                               g(30, r_hip=(40, 0, 0), l_hip=(20, 0, 0), r_knee=(-60, 0, 0), l_knee=(-50, 0, 0))), loop=True)

    # Light string: 5 anticipation, 3 strike, 6 follow-through, 10 recovery.
    L = dict(phases=[5, 8, 14], hit=[6, 8], cancel=12, length=24)
    c["light_1"] = attack(**L, forward_mm=500, strike_tick=8, poses=[
        (0, "inout", {}),
        (5, "out", dict(r_shoulder=(80, 60, 10), r_elbow=(60, 0, 0), chest=(4, 25, 0))),
        (8, "linear", dict(r_shoulder=(85, -60, 10), r_elbow=(10, 0, 0), chest=(8, -30, 0))),
        (14, "out", dict(r_shoulder=(70, -85, 10), r_elbow=(25, 0, 0), chest=(8, -35, 0))),
        (24, "inout", {}),
    ])
    c["light_2"] = attack(**L, forward_mm=500, strike_tick=8, poses=[
        (0, "inout", {}),
        (5, "out", dict(r_shoulder=(75, -75, 10), r_elbow=(70, 0, 0), chest=(4, -30, 0))),
        (8, "linear", dict(r_shoulder=(85, 40, 10), r_elbow=(15, 0, 0), chest=(8, 25, 0))),
        (14, "out", dict(r_shoulder=(70, 60, 10), r_elbow=(25, 0, 0), chest=(8, 30, 0))),
        (24, "inout", {}),
    ])
    c["light_3"] = attack(**L, forward_mm=550, strike_tick=8, poses=[
        (0, "inout", {}),
        (5, "out", dict(r_shoulder=(140, 30, 20), r_elbow=(50, 0, 0), chest=(-6, 15, 0))),
        (8, "linear", dict(r_shoulder=(30, -30, 10), r_elbow=(10, 0, 0), chest=(20, -15, 0))),
        (14, "out", dict(r_shoulder=(20, -40, 10), r_elbow=(25, 0, 0), chest=(18, -15, 0))),
        (24, "inout", {}),
    ])
    c["light_4"] = attack(phases=[6, 9, 16], hit=[7, 9], cancel=14, length=28, forward_mm=750, strike_tick=9, poses=[
        (0, "inout", {}),
        (6, "out", dict(r_shoulder=(40, 10, 10), r_elbow=(110, 0, 0), chest=(0, 30, 0), l_shoulder=(40, 0, -10))),
        (9, "linear", dict(r_shoulder=(90, 0, 5), r_elbow=(0, 0, 0), chest=(14, -15, 0), l_shoulder=(-20, 0, -10))),
        (16, "out", dict(r_shoulder=(88, 0, 5), r_elbow=(5, 0, 0), chest=(14, -15, 0), l_shoulder=(-20, 0, -10))),
        (28, "inout", {}),
    ])

    # Heavy string: 14 anticipation, 4 strike, 10 follow-through, 16 recovery.
    H = dict(phases=[14, 18, 28], hit=[15, 18], cancel=30, length=44)
    c["heavy_1"] = attack(**H, forward_mm=1000, strike_tick=18, poses=[
        (0, "inout", {}),
        (14, "out", dict(r_shoulder=(165, 0, 5), r_elbow=(40, 0, 0), l_shoulder=(160, 0, -5), l_elbow=(40, 0, 0), chest=(-14, 0, 0))),
        (18, "linear", dict(r_shoulder=(40, 0, 5), r_elbow=(5, 0, 0), l_shoulder=(40, 0, -5), l_elbow=(10, 0, 0), chest=(26, 0, 0))),
        (28, "out", dict(r_shoulder=(25, 0, 5), r_elbow=(10, 0, 0), l_shoulder=(25, 0, -5), l_elbow=(15, 0, 0), chest=(28, 0, 0),
                         r_knee=(-35, 0, 0), l_knee=(-35, 0, 0))),
        (44, "inout", {}),
    ])
    c["heavy_2"] = attack(**H, forward_mm=900, strike_tick=18, poses=[
        (0, "inout", {}),
        (14, "out", dict(r_shoulder=(80, 90, 10), r_elbow=(40, 0, 0), l_shoulder=(70, 60, -5), chest=(0, 55, 0))),
        (18, "linear", dict(r_shoulder=(85, -60, 10), r_elbow=(5, 0, 0), l_shoulder=(70, -40, -5), chest=(6, -50, 0))),
        (28, "out", dict(r_shoulder=(70, -90, 10), r_elbow=(15, 0, 0), l_shoulder=(50, -60, -5), chest=(6, -60, 0))),
        (44, "inout", {}),
    ])
    c["heavy_3"] = attack(phases=[16, 20, 32], hit=[17, 20], cancel=34, length=50, forward_mm=1200, strike_tick=20, poses=[
        (0, "inout", {}),
        (16, "out", dict(r_shoulder=(170, 20, 10), r_elbow=(70, 0, 0), l_shoulder=(165, 20, -10), l_elbow=(60, 0, 0),
                         chest=(-18, 20, 0), r_knee=(-30, 0, 0), l_knee=(-30, 0, 0))),
        (20, "linear", dict(r_shoulder=(30, -10, 5), r_elbow=(0, 0, 0), l_shoulder=(30, -10, -5), l_elbow=(0, 0, 0),
                            chest=(32, -10, 0), r_knee=(-45, 0, 0), l_knee=(-45, 0, 0))),
        (32, "out", dict(r_shoulder=(20, -10, 5), r_elbow=(5, 0, 0), l_shoulder=(20, -10, -5), l_elbow=(5, 0, 0),
                         chest=(34, -10, 0), r_knee=(-45, 0, 0), l_knee=(-45, 0, 0))),
        (50, "inout", {}),
    ])

    # Launcher: low, then an upward sweep that lifts a stunned enemy.
    c["launcher"] = attack(phases=[10, 14, 22], hit=[11, 14], cancel=24, length=40, forward_mm=300, strike_tick=14, poses=[
        (0, "inout", {}),
        (10, "out", dict(r_shoulder=(-30, 10, 10), r_elbow=(20, 0, 0), chest=(22, 10, 0), r_knee=(-40, 0, 0), l_knee=(-40, 0, 0),
                         r_hip=(30, 0, 0), l_hip=(30, 0, 0))),
        (14, "linear", dict(r_shoulder=(140, 0, 10), r_elbow=(5, 0, 0), chest=(-10, 0, 0))),
        (22, "out", dict(r_shoulder=(160, 0, 10), r_elbow=(10, 0, 0), chest=(-14, 0, 0))),
        (40, "inout", {}),
    ])

    # In the air: shorter strings; they cost stamina (CS-3).
    c["air_light"] = attack(phases=[3, 6, 10], hit=[4, 6], cancel=9, length=18, forward_mm=150, strike_tick=6, poses=[
        (0, "inout", dict(r_hip=(40, 0, 0), l_hip=(20, 0, 0), r_knee=(-60, 0, 0), l_knee=(-50, 0, 0))),
        (3, "out", dict(r_shoulder=(80, 60, 10), r_elbow=(60, 0, 0), chest=(4, 20, 0), r_hip=(40, 0, 0), r_knee=(-60, 0, 0))),
        (6, "linear", dict(r_shoulder=(85, -50, 10), r_elbow=(10, 0, 0), chest=(8, -25, 0), r_hip=(40, 0, 0), r_knee=(-60, 0, 0))),
        (10, "out", dict(r_shoulder=(70, -70, 10), r_elbow=(25, 0, 0), chest=(8, -30, 0), r_hip=(40, 0, 0), r_knee=(-60, 0, 0))),
        (18, "inout", dict(r_hip=(40, 0, 0), l_hip=(20, 0, 0), r_knee=(-60, 0, 0), l_knee=(-50, 0, 0))),
    ])
    c["air_heavy"] = attack(phases=[8, 12, 20], hit=[9, 12], cancel=22, length=30, forward_mm=200, strike_tick=12, poses=[
        (0, "inout", dict(r_hip=(40, 0, 0), r_knee=(-60, 0, 0))),
        (8, "out", dict(r_shoulder=(165, 0, 5), r_elbow=(40, 0, 0), l_shoulder=(150, 0, -5), chest=(-12, 0, 0), r_hip=(40, 0, 0), r_knee=(-60, 0, 0))),
        (12, "linear", dict(r_shoulder=(40, 0, 5), r_elbow=(5, 0, 0), l_shoulder=(40, 0, -5), chest=(24, 0, 0), r_hip=(40, 0, 0), r_knee=(-60, 0, 0))),
        (20, "out", dict(r_shoulder=(25, 0, 5), r_elbow=(10, 0, 0), l_shoulder=(25, 0, -5), chest=(26, 0, 0), r_hip=(40, 0, 0), r_knee=(-60, 0, 0))),
        (30, "inout", dict(r_hip=(40, 0, 0), r_knee=(-60, 0, 0))),
    ])

    # T6: the air string. A hit on an airborne enemy opens the next one:
    # light, a rising cut, then an overhead chop; heavy, then a rising cut.
    # The slam (the launcher in the air): tool overhead, then down hard;
    # its hit window runs through the dive and the landing.
    tuck = dict(r_hip=(40, 0, 0), l_hip=(20, 0, 0), r_knee=(-60, 0, 0), l_knee=(-50, 0, 0))
    c["air_light_2"] = attack(phases=[4, 8, 12], hit=[5, 8], cancel=11, length=20, forward_mm=150, strike_tick=8, poses=[
        (0, "inout", tuck),
        (4, "out", dict(r_shoulder=(0, 10, 10), r_elbow=(50, 0, 0), chest=(14, 0, 0), **tuck)),
        (8, "linear", dict(r_shoulder=(130, 0, 10), r_elbow=(10, 0, 0), chest=(-8, 0, 0), **tuck)),
        (12, "out", dict(r_shoulder=(140, 0, 10), r_elbow=(20, 0, 0), chest=(-10, 0, 0), **tuck)),
        (20, "inout", tuck),
    ])
    c["air_light_3"] = attack(phases=[6, 9, 14], hit=[7, 9], cancel=13, length=22, forward_mm=200, strike_tick=9, poses=[
        (0, "inout", tuck),
        (6, "out", dict(r_shoulder=(150, 10, 10), r_elbow=(50, 0, 0), chest=(-10, 0, 0), **tuck)),
        (9, "linear", dict(r_shoulder=(50, 0, 10), r_elbow=(5, 0, 0), chest=(20, 0, 0), **tuck)),
        (14, "out", dict(r_shoulder=(35, 0, 10), r_elbow=(15, 0, 0), chest=(22, 0, 0), **tuck)),
        (22, "inout", tuck),
    ])
    c["air_heavy_2"] = attack(phases=[8, 12, 20], hit=[9, 12], cancel=22, length=30, forward_mm=200, strike_tick=12, poses=[
        (0, "inout", tuck),
        (8, "out", dict(r_shoulder=(10, 30, 10), r_elbow=(40, 0, 0), l_shoulder=(10, 20, -5), chest=(18, 20, 0), **tuck)),
        (12, "linear", dict(r_shoulder=(140, -10, 10), r_elbow=(5, 0, 0), l_shoulder=(120, -10, -5), chest=(-12, -10, 0), **tuck)),
        (20, "out", dict(r_shoulder=(155, -10, 10), r_elbow=(10, 0, 0), l_shoulder=(130, -10, -5), chest=(-14, -10, 0), **tuck)),
        (30, "inout", tuck),
    ])
    c["air_slam"] = attack(phases=[7, 11, 20], hit=[7, 20], cancel=30, length=38, forward_mm=100, strike_tick=11, poses=[
        (0, "inout", tuck),
        (7, "out", dict(r_shoulder=(170, 0, 5), r_elbow=(30, 0, 0), l_shoulder=(165, 0, -5), l_elbow=(30, 0, 0), chest=(-14, 0, 0),
                        r_hip=(20, 0, 0), l_hip=(20, 0, 0), r_knee=(-30, 0, 0), l_knee=(-30, 0, 0))),
        (11, "linear", dict(r_shoulder=(30, 0, 5), r_elbow=(0, 0, 0), l_shoulder=(30, 0, -5), l_elbow=(5, 0, 0), chest=(34, 0, 0),
                           r_hip=(10, 0, 0), l_hip=(10, 0, 0), r_knee=(-20, 0, 0), l_knee=(-20, 0, 0))),
        (20, "out", dict(r_shoulder=(20, 0, 5), r_elbow=(5, 0, 0), l_shoulder=(20, 0, -5), l_elbow=(10, 0, 0), chest=(36, 0, 0),
                         r_hip=(50, 0, 0), l_hip=(50, 0, 0), r_knee=(-70, 0, 0), l_knee=(-70, 0, 0))),
        (38, "inout", {}),
    ])

    # The Whirlwind Strike: arms out, two turns of the hips, 30 degrees a tick.
    out = dict(r_shoulder=(80, 0, 70), r_elbow=(5, 0, 0), l_shoulder=(70, 0, -60), l_elbow=(10, 0, 0))
    c["whirl"] = clip(42, merge(
        g(0),
        g(6, "out", **out, chest=(10, 30, 0), hips=(0, 0, 0)),
        g(30, "linear", **out, chest=(10, 30, 0), hips=(0, -720, 0)),
        g(36, "out", **out, chest=(10, 0, 0), hips=(0, -730, 0)),
        g(42, "inout", hips=(0, -720, 0)),
    ), root=[[0, 0, 0], [6, 0, 0], [30, 300, 0], [42, 300, 0]], events={"hit": [7, 30], "phases": [6, 30, 36]})

    # T13, the Dash Strike: a low crouch with the tool drawn back, then a
    # lunge forward ending in a thrust; outside the string, like the whirl.
    # T25: 8 m, not 3 (Sam: "should go a lot farther")
    c["dash"] = attack(phases=[8, 16, 24], hit=[12, 17], cancel=26, length=38, forward_mm=8000, strike_tick=16, poses=[
        (0, "inout", {}),
        (8, "out", dict(r_shoulder=(-30, 0, 20), r_elbow=(70, 0, 0), l_shoulder=(40, 0, -10), chest=(20, 25, 0),
                        r_hip=(30, 0, 0), l_hip=(30, 0, 0), r_knee=(-60, 0, 0), l_knee=(-60, 0, 0))),
        (16, "linear", dict(r_shoulder=(90, 0, 10), r_elbow=(0, 0, 0), l_shoulder=(-20, 0, -10), chest=(26, -15, 0),
                            r_hip=(60, 0, 0), l_hip=(-20, 0, 0), r_knee=(-30, 0, 0), l_knee=(-40, 0, 0))),
        (24, "out", dict(r_shoulder=(85, 0, 10), r_elbow=(5, 0, 0), l_shoulder=(-15, 0, -10), chest=(24, -15, 0),
                         r_hip=(50, 0, 0), l_hip=(-15, 0, 0), r_knee=(-35, 0, 0), l_knee=(-40, 0, 0))),
        (38, "inout", {}),
    ])
    # T30, the kick: a push kick, the right leg driven straight out at
    # the enemy's middle while the body leans back from it; the push off
    # carries the hero back (the core moves the body, not the clip).
    c["kick"] = attack(phases=[4, 8, 14], hit=[7, 11], cancel=18, length=28, forward_mm=0, strike_tick=8, poses=[
        (0, "inout", {}),
        (4, "out", dict(r_hip=(60, 0, 0), r_knee=(-90, 0, 0), chest=(-10, 0, 0), l_knee=(-20, 0, 0),
                        r_shoulder=(20, 0, 30), l_shoulder=(20, 0, -30))),
        (8, "linear", dict(r_hip=(88, 0, 0), r_knee=(-4, 0, 0), chest=(-24, 0, 0), head=(-6, 0, 0),
                           l_knee=(-26, 0, 0), r_shoulder=(30, 0, 50), l_shoulder=(30, 0, -50))),
        (14, "out", dict(r_hip=(70, 0, 0), r_knee=(-30, 0, 0), chest=(-18, 0, 0), l_knee=(-20, 0, 0),
                         r_shoulder=(20, 0, 40), l_shoulder=(20, 0, -40))),
        (28, "inout", {}),
    ])
    # T30, the air kick: both legs tucked, then the right driven out at the
    # body below and ahead; the hop off is the core's.
    c["air_kick"] = attack(phases=[4, 7, 13], hit=[6, 10], cancel=13, length=26, forward_mm=0, strike_tick=7, poses=[
        (0, "inout", {}),
        (4, "inout", dict(r_hip=(40, 0, 0), r_knee=(-45, 0, 0), l_hip=(35, 0, 0), l_knee=(-45, 0, 0), chest=(8, 0, 0))),
        (7, "inout", dict(r_hip=(65, 0, 0), r_knee=(-12, 0, 0), l_hip=(45, 0, 0), l_knee=(-60, 0, 0), chest=(-14, 0, 0),
                          r_shoulder=(30, 0, 40), l_shoulder=(30, 0, -40))),
        (13, "inout", dict(r_hip=(50, 0, 0), r_knee=(-40, 0, 0), l_hip=(40, 0, 0), l_knee=(-55, 0, 0), chest=(-8, 0, 0))),
        (26, "inout", {}),
    ])
    # T44, the Meteor Kick: a deep tuck, then both feet driven out into the
    # body together, the body thrown back and the arms flung behind; a
    # spring back off it.
    c["meteor_kick"] = attack(phases=[6, 10, 20], hit=[9, 13], cancel=20, length=34, forward_mm=0, strike_tick=10, poses=[
        (0, "inout", {}),
        (6, "out", dict(r_hip=(70, 0, 0), r_knee=(-100, 0, 0), l_hip=(70, 0, 0), l_knee=(-100, 0, 0), chest=(20, 0, 0),
                        r_shoulder=(40, 0, 30), l_shoulder=(40, 0, -30))),
        (10, "linear", dict(r_hip=(85, 0, 0), r_knee=(-10, 0, 0), l_hip=(85, 0, 0), l_knee=(-10, 0, 0), chest=(-25, 0, 0),
                            r_shoulder=(-30, 0, 50), l_shoulder=(-30, 0, -50))),
        (20, "out", dict(r_hip=(70, 0, 0), r_knee=(-20, 0, 0), l_hip=(70, 0, 0), l_knee=(-20, 0, 0), chest=(-20, 0, 0),
                         r_shoulder=(0, 0, 35), l_shoulder=(0, 0, -35))),
        (34, "inout", {}),
    ])
    # T39, the dive kick: a tuck, then the right leg driven out ahead and
    # down, the left tucked under, the body thrown back and the arms flung
    # up behind; it holds the line as the core flies it down. Cancellable
    # from tick 8, so an air kick may follow the strike.
    c["dive"] = attack(phases=[6, 8, 40], hit=[6, 40], cancel=8, length=52, forward_mm=200, strike_tick=8, poses=[
        (0, "inout", {}),
        (6, "out", dict(r_hip=(60, 0, 0), r_knee=(-100, 0, 0), l_hip=(70, 0, 0), l_knee=(-110, 0, 0), chest=(-10, 0, 0),
                        r_shoulder=(60, 0, 40), l_shoulder=(60, 0, -40))),
        (10, "linear", dict(hips=(28, 0, 0), r_hip=(70, 0, 0), r_knee=(-4, 0, 0), l_hip=(95, 0, 0), l_knee=(-120, 0, 0),
                            chest=(-12, 0, 0), head=(-14, 0, 0), r_shoulder=(150, 0, 50), l_shoulder=(150, 0, -50))),
        (40, "inout", dict(hips=(28, 0, 0), r_hip=(72, 0, 0), r_knee=(-6, 0, 0), l_hip=(95, 0, 0), l_knee=(-120, 0, 0),
                           chest=(-12, 0, 0), head=(-14, 0, 0), r_shoulder=(155, 0, 50), l_shoulder=(155, 0, -50))),
        (52, "inout", {}),
    ])
    # T13, the Updraft: in the air, the tool swept from the hip up over the
    # head; on an airborne enemy it lifts both bodies again.
    c["air_lift"] = attack(phases=[4, 9, 16], hit=[6, 10], cancel=20, length=30, forward_mm=100, strike_tick=9, poses=[
        (0, "inout", {}),
        (4, "out", dict(r_shoulder=(0, 0, 10), r_elbow=(30, 0, 0), chest=(18, 0, 0),
                        r_hip=(50, 0, 0), l_hip=(30, 0, 0), r_knee=(-80, 0, 0), l_knee=(-60, 0, 0))),
        (9, "linear", dict(r_shoulder=(140, 0, 10), r_elbow=(10, 0, 0), chest=(-16, 0, 0),
                           r_hip=(20, 0, 0), l_hip=(10, 0, 0), r_knee=(-30, 0, 0), l_knee=(-20, 0, 0))),
        (16, "out", dict(r_shoulder=(130, 0, 10), r_elbow=(15, 0, 0), chest=(-18, 0, 0),
                         r_hip=(20, 0, 0), l_hip=(10, 0, 0), r_knee=(-30, 0, 0), l_knee=(-20, 0, 0))),
        (30, "inout", {}),
    ])
    # T13, the Pick and Axe finisher: light, light, heavy, heavy plays this
    # in place of the second heavy: a two-handed overhead chop with a jump
    # in, the slowest and hardest blow on the ground.
    c["cleave"] = attack(phases=[16, 21, 32], hit=[18, 22], cancel=36, length=52, forward_mm=1400, strike_tick=21, up_mm=0, poses=[
        (0, "inout", {}),
        (10, "out", dict(r_shoulder=(150, 0, 5), r_elbow=(60, 0, 0), l_shoulder=(145, 0, -5), l_elbow=(60, 0, 0),
                         chest=(-20, 0, 0), r_hip=(40, 0, 0), l_hip=(10, 0, 0), r_knee=(-70, 0, 0), l_knee=(-30, 0, 0))),
        (16, "out", dict(r_shoulder=(175, 0, 5), r_elbow=(70, 0, 0), l_shoulder=(170, 0, -5), l_elbow=(70, 0, 0),
                         chest=(-24, 0, 0), r_hip=(30, 0, 0), l_hip=(30, 0, 0), r_knee=(-50, 0, 0), l_knee=(-50, 0, 0))),
        (21, "linear", dict(r_shoulder=(35, 0, 5), r_elbow=(0, 0, 0), l_shoulder=(35, 0, -5), l_elbow=(0, 0, 0),
                            chest=(36, 0, 0), r_hip=(40, 0, 0), l_hip=(40, 0, 0), r_knee=(-55, 0, 0), l_knee=(-55, 0, 0))),
        (32, "out", dict(r_shoulder=(20, 0, 5), r_elbow=(5, 0, 0), l_shoulder=(20, 0, -5), l_elbow=(5, 0, 0),
                         chest=(38, 0, 0), r_hip=(40, 0, 0), l_hip=(40, 0, 0), r_knee=(-55, 0, 0), l_knee=(-55, 0, 0))),
        (52, "inout", {}),
    ])

    # T18, the named strings' finishers. The first string's fourth press is
    # the Spin Slash: a full turn of the hips, arm out, into a backhand cut
    # (about 40 degrees a tick at most through the turn).
    arm = dict(r_shoulder=(80, 30, 60), r_elbow=(10, 0, 0), l_shoulder=(40, 0, -40))
    c["spin_slash"] = clip(30, merge(
        g(0),
        g(6, "in", **arm, chest=(6, 20, 0), hips=(0, -120, 0)),
        g(12, "linear", r_shoulder=(85, -60, 20), r_elbow=(5, 0, 0), l_shoulder=(30, 0, -40), chest=(10, -30, 0), hips=(0, -360, 0)),
        g(18, "out", r_shoulder=(70, -85, 15), r_elbow=(20, 0, 0), chest=(10, -35, 0), hips=(0, -360, 0)),
        g(30, "inout", hips=(0, -360, 0)),
    ), root=[[0, 0, 0], [6, 200, 0], [12, 650, 0], [30, 650, 0]], events={"hit": [9, 13], "cancel": 16, "phases": [8, 12, 18]})
    # Its last press is the Crescent: both hands low by the left hip, then a
    # rising arc across and over the head to the right.
    c["crescent"] = attack(**H, forward_mm=900, strike_tick=18, poses=[
        (0, "inout", {}),
        (14, "out", dict(r_shoulder=(0, 70, 30), r_elbow=(30, 0, 0), l_shoulder=(10, 60, -10), l_elbow=(30, 0, 0),
                         chest=(14, 55, 0), r_knee=(-35, 0, 0), l_knee=(-25, 0, 0))),
        (18, "linear", dict(r_shoulder=(150, -40, 15), r_elbow=(5, 0, 0), l_shoulder=(140, -40, -10), l_elbow=(10, 0, 0),
                            chest=(-14, -40, 0), r_knee=(-15, 0, 0), l_knee=(-15, 0, 0))),
        (28, "out", dict(r_shoulder=(160, -70, 15), r_elbow=(15, 0, 0), l_shoulder=(145, -60, -10), l_elbow=(20, 0, 0),
                         chest=(-16, -50, 0))),
        (44, "inout", {}),
    ])
    # The launched string's launcher is the Skybreaker: a deep two-handed
    # crouch, then an uppercut that rises onto the toes.
    c["skybreaker"] = attack(phases=[10, 14, 22], hit=[11, 14], cancel=24, length=40, forward_mm=400, strike_tick=14, poses=[
        (0, "inout", {}),
        (10, "out", dict(r_shoulder=(-25, 0, 10), r_elbow=(30, 0, 0), l_shoulder=(-20, 0, -10), l_elbow=(30, 0, 0),
                         chest=(30, 0, 0), r_hip=(50, 0, 0), l_hip=(50, 0, 0), r_knee=(-80, 0, 0), l_knee=(-80, 0, 0))),
        (14, "linear", dict(r_shoulder=(150, 0, 10), r_elbow=(5, 0, 0), l_shoulder=(145, 0, -10), l_elbow=(5, 0, 0),
                            chest=(-16, 0, 0), r_hip=(-5, 0, 0), l_hip=(10, 0, 0), r_knee=(-5, 0, 0), l_knee=(-10, 0, 0))),
        (22, "out", dict(r_shoulder=(170, 0, 10), r_elbow=(10, 0, 0), l_shoulder=(165, 0, -10), l_elbow=(10, 0, 0),
                         chest=(-20, 0, 0), r_hip=(-5, 0, 0), l_hip=(10, 0, 0), r_knee=(-5, 0, 0), l_knee=(-10, 0, 0))),
        (40, "inout", {}),
    ])
    # Pick and Axe's third press is the Hook: the pick swung low and wide
    # from the right, then hauled back across the body.
    c["hook"] = attack(**H, forward_mm=1000, strike_tick=18, poses=[
        (0, "inout", {}),
        (14, "out", dict(r_shoulder=(50, -90, 40), r_elbow=(20, 0, 0), l_shoulder=(30, 0, -10), chest=(16, -50, 0),
                         r_hip=(30, 0, 0), r_knee=(-50, 0, 0), l_knee=(-30, 0, 0))),
        (18, "linear", dict(r_shoulder=(45, 50, 30), r_elbow=(90, 0, 0), l_shoulder=(30, 30, -10), chest=(20, 40, 0),
                            r_hip=(20, 0, 0), r_knee=(-45, 0, 0), l_knee=(-40, 0, 0))),
        (28, "out", dict(r_shoulder=(35, 60, 25), r_elbow=(110, 0, 0), l_shoulder=(25, 30, -10), chest=(14, 45, 0),
                         r_knee=(-30, 0, 0), l_knee=(-30, 0, 0))),
        (44, "inout", {}),
    ])

    # T42, the Undertow string's finishers. The Riptide: the tool swept low
    # from right to left, the body turned the other way to a light's. The
    # Undertow: a full turn on the spot with the tool held low and out, the
    # pull drawing bodies in, ending braced.
    c["riptide"] = attack(phases=[6, 10, 18], hit=[8, 11], cancel=20, length=30, forward_mm=400, strike_tick=10, poses=[
        (0, "inout", {}),
        (6, "out", dict(r_shoulder=(40, 70, 50), r_elbow=(30, 0, 0), chest=(14, 45, 0), r_knee=(-40, 0, 0), l_knee=(-40, 0, 0))),
        (10, "linear", dict(r_shoulder=(35, -60, 45), r_elbow=(10, 0, 0), chest=(18, -40, 0), r_knee=(-45, 0, 0), l_knee=(-45, 0, 0))),
        (18, "out", dict(r_shoulder=(35, -70, 40), r_elbow=(15, 0, 0), chest=(14, -45, 0), r_knee=(-35, 0, 0), l_knee=(-35, 0, 0))),
        (30, "inout", {}),
    ])
    low = dict(r_shoulder=(70, -10, 70), r_elbow=(5, 0, 0), l_shoulder=(40, 0, -30), l_elbow=(30, 0, 0),
               r_hip=(30, 0, 0), l_hip=(30, 0, 0), r_knee=(-55, 0, 0), l_knee=(-55, 0, 0))
    c["undertow"] = clip(44, merge(
        g(0),
        g(10, "out", **low, chest=(18, 40, 0), hips=(0, 0, 0)),
        g(28, "linear", **low, chest=(18, 40, 0), hips=(0, -360, 0)),
        g(34, "out", **low, chest=(14, 0, 0), hips=(0, -370, 0)),
        g(44, "inout", hips=(0, -360, 0)),
    ), root=[[0, 0, 0], [10, 0, 0], [28, 200, 0], [44, 200, 0]],
        events={"hit": [12, 28], "cancel": 32, "phases": [10, 28, 34]})


    # a slow breath while it is held.
    hold = dict(r_shoulder=(75, 15, 10), r_elbow=(40, 0, 0), l_shoulder=(75, -15, -10), l_elbow=(40, 0, 0),
                r_knee=(-20, 0, 0), l_knee=(-20, 0, 0))
    c["grab"] = clip(40, merge(g(0, **hold, chest=(10, 0, 0)), g(20, **hold, chest=(14, 0, 0)), g(40, **hold, chest=(10, 0, 0))),
                     loop=True)
    # The throws (28 ticks each, the hero busy throughout): a turn of the
    # hips into a two-handed heave forward; a lift overhead and a slam down
    # at the feet; a crouch and a heave straight up.
    c["throw"] = clip(28, merge(
        g(0, **hold, chest=(10, 0, 0)),
        g(8, "out", r_shoulder=(70, 60, 20), r_elbow=(50, 0, 0), l_shoulder=(60, 40, -10), l_elbow=(50, 0, 0), chest=(6, 40, 0)),
        g(14, "linear", r_shoulder=(95, -30, 10), r_elbow=(5, 0, 0), l_shoulder=(95, -30, -10), l_elbow=(5, 0, 0), chest=(16, -30, 0)),
        g(28, "inout"),
    ), root=[[0, 0, 0], [14, 300, 0], [28, 300, 0]])
    c["slam_throw"] = clip(28, merge(
        g(0, **hold, chest=(10, 0, 0)),
        g(8, "out", r_shoulder=(165, 0, 10), r_elbow=(30, 0, 0), l_shoulder=(165, 0, -10), l_elbow=(30, 0, 0), chest=(-14, 0, 0)),
        g(14, "linear", r_shoulder=(30, 0, 10), r_elbow=(5, 0, 0), l_shoulder=(30, 0, -10), l_elbow=(5, 0, 0), chest=(34, 0, 0),
          r_knee=(-50, 0, 0), l_knee=(-50, 0, 0), r_hip=(30, 0, 0), l_hip=(30, 0, 0)),
        g(28, "inout"),
    ), root=[[0, 0, 0], [14, 200, 0], [28, 200, 0]])
    # T44, the air suplex; T56: its flight is the core's (world/suplex.rs,
    # combat.json grab.suplex), 74 ticks, rise 40 and fall 34, the flip from
    # 28 to 52. The body hugged to the chest, legs driving up; tucked tight
    # through the somersault; then legs out and arms reaching down to the
    # body hanging head down below; a brace for the smash, eased toward the
    # guard so the landing's change of clip is small. No root: the flight
    # carries the hero.
    reach = dict(r_shoulder=(20, 0, 20), r_elbow=(10, 0, 0), l_shoulder=(20, 0, -20), l_elbow=(10, 0, 0))
    c["air_suplex"] = clip(74, merge(
        g(0, **dict(hold, chest=(10, 0, 0))),
        g(10, "out", **dict(hold, chest=(4, 0, 0), r_hip=(30, 0, 0), l_hip=(-10, 0, 0), r_knee=(-70, 0, 0), l_knee=(-20, 0, 0))),
        g(26, **dict(hold, chest=(14, 0, 0), r_hip=(20, 0, 0), l_hip=(10, 0, 0), r_knee=(-40, 0, 0), l_knee=(-30, 0, 0))),
        g(34, **dict(hold, chest=(30, 0, 0), head=(20, 0, 0), r_hip=(95, 0, 0), l_hip=(95, 0, 0), r_knee=(-120, 0, 0), l_knee=(-120, 0, 0))),
        g(46, **dict(hold, chest=(30, 0, 0), head=(20, 0, 0), r_hip=(95, 0, 0), l_hip=(95, 0, 0), r_knee=(-120, 0, 0), l_knee=(-120, 0, 0))),
        g(54, **reach, chest=(14, 0, 0), head=(20, 0, 0), r_hip=(10, 0, 0), l_hip=(10, 0, 0), r_knee=(-15, 0, 0), l_knee=(-15, 0, 0)),
        g(66, **reach, chest=(20, 0, 0), head=(24, 0, 0), r_hip=(30, 0, 0), l_hip=(30, 0, 0), r_knee=(-50, 0, 0), l_knee=(-50, 0, 0)),
        g(74, "inout", r_knee=(-30, 0, 0), l_knee=(-30, 0, 0), r_hip=(16, 0, 0), l_hip=(16, 0, 0)),
    ), events={"phases": [28, 52, 74]})
    c["toss_up"] = clip(28, merge(
        g(0, **hold, chest=(10, 0, 0)),
        g(8, "out", r_shoulder=(40, 0, 10), r_elbow=(60, 0, 0), l_shoulder=(40, 0, -10), l_elbow=(60, 0, 0), chest=(24, 0, 0),
          r_knee=(-60, 0, 0), l_knee=(-60, 0, 0), r_hip=(40, 0, 0), l_hip=(40, 0, 0)),
        g(14, "linear", r_shoulder=(170, 0, 10), r_elbow=(5, 0, 0), l_shoulder=(170, 0, -10), l_elbow=(5, 0, 0), chest=(-12, 0, 0)),
        g(28, "inout"),
    ), root=[[0, 0, 0], [14, 100, 0], [28, 100, 0]])

    # After a cap: the recovery, tool lowered, a breath (24 ticks).
    c["recover"] = clip(24, merge(
        g(0),
        g(8, r_shoulder=(5, 0, 8), r_elbow=(20, 0, 0), chest=(16, 0, 0), r_knee=(-20, 0, 0), l_knee=(-20, 0, 0)),
        g(24),
    ), events={"phases": [0, 0, 0]})
    # T25: three reactions to a hit, by its weight. Light: the head and
    # chest snap back, the arms flung out, a dip at the knees (22 ticks).
    c["hurt"] = clip(22, merge(
        g(0),
        g(3, "out", chest=(-24, 10, 0), head=(-20, 0, 0), r_shoulder=(30, 0, 40), l_shoulder=(30, 0, -40),
          r_elbow=(30, 0, 0), l_elbow=(30, 0, 0), r_knee=(-25, 0, 0), l_knee=(-25, 0, 0), r_hip=(15, 0, 0), l_hip=(15, 0, 0)),
        g(10, chest=(-10, 4, 0), head=(-8, 0, 0), r_shoulder=(15, 0, 20), l_shoulder=(15, 0, -20),
          r_knee=(-15, 0, 0), l_knee=(-15, 0, 0), r_hip=(8, 0, 0), l_hip=(8, 0, 0)),
        g(22),
    ), events={"phases": [0, 0, 0]})
    # Heavy: twisted round and bent over by the blow, a stumble back on one
    # leg, then upright (38 ticks).
    c["hurt_heavy"] = clip(38, merge(
        g(0),
        g(4, "out", chest=(-34, 30, 10), head=(-26, 10, 0), r_shoulder=(60, 0, 70), l_shoulder=(40, 0, -60),
          r_elbow=(50, 0, 0), l_elbow=(40, 0, 0), r_hip=(-20, 0, 0), l_hip=(40, 0, 0), r_knee=(-20, 0, 0), l_knee=(-60, 0, 0)),
        g(14, chest=(30, -10, 0), head=(20, 0, 0), r_shoulder=(-10, 0, 30), l_shoulder=(-10, 0, -30),
          r_elbow=(40, 0, 0), l_elbow=(40, 0, 0), r_hip=(50, 0, 0), l_hip=(20, 0, 0), r_knee=(-70, 0, 0), l_knee=(-30, 0, 0)),
        g(26, chest=(14, 0, 0), r_hip=(20, 0, 0), l_hip=(20, 0, 0), r_knee=(-30, 0, 0), l_knee=(-30, 0, 0)),
        g(38),
    ), events={"phases": [0, 0, 0]})
    # Down: thrown onto the back (the hips pitch back and the body sinks to
    # the ground by the root), a beat lying there, then up through a crouch
    # (72 ticks).
    c["knockdown"] = clip(72, merge(
        g(0),
        g(5, "out", hips=(-30, 0, 0), chest=(-30, 0, 0), head=(-20, 0, 0), r_shoulder=(120, 0, 40), l_shoulder=(120, 0, -40),
          r_hip=(40, 0, 0), l_hip=(50, 0, 0), r_knee=(-30, 0, 0), l_knee=(-40, 0, 0)),
        g(16, "out", hips=(-80, 0, 0), chest=(-8, 0, 0), head=(10, 0, 0), r_shoulder=(150, 0, 30), l_shoulder=(150, 0, -30),
          r_elbow=(20, 0, 0), l_elbow=(20, 0, 0), r_hip=(70, 0, 0), l_hip=(85, 0, 0), r_knee=(-30, 0, 0), l_knee=(-20, 0, 0)),
        g(44, hips=(-82, 0, 0), chest=(-6, 0, 0), head=(14, 0, 0), r_shoulder=(140, 0, 30), l_shoulder=(140, 0, -30),
          r_elbow=(30, 0, 0), l_elbow=(30, 0, 0), r_hip=(75, 0, 0), l_hip=(80, 0, 0), r_knee=(-40, 0, 0), l_knee=(-30, 0, 0)),
        g(56, hips=(-10, 0, 0), chest=(40, 0, 0), head=(10, 0, 0), r_shoulder=(-20, 0, 30), l_shoulder=(-20, 0, -30),
          r_elbow=(60, 0, 0), l_elbow=(60, 0, 0), r_hip=(100, 0, 0), l_hip=(100, 0, 0), r_knee=(-130, 0, 0), l_knee=(-130, 0, 0)),
        g(72),
    ), root=[[0, 0, 0], [5, 0, -150], [16, 0, -760], [44, 0, -760], [56, 0, -420], [72, 0, 0]], events={"phases": [0, 0, 0]})
    # T31, the parry: the tool snapped up across the body, the haft level in
    # front of the chest, the left hand braced on it and the knees bent; held
    # while the parry is open (the core's window), then lowered (32 ticks).
    brace = dict(r_shoulder=(80, 0, -20), r_elbow=(70, 0, 0), l_shoulder=(70, 0, 30), l_elbow=(80, 0, 0),
                 chest=(-6, 0, 0), head=(-6, 0, 0), r_hip=(20, 0, 0), l_hip=(20, 0, 0),
                 r_knee=(-30, 0, 0), l_knee=(-30, 0, 0))
    c["parry"] = clip(32, merge(
        g(0),
        g(3, "out", **brace),
        g(16, **dict(brace, chest=(-4, 0, 0))),
        g(24, "inout", r_shoulder=(50, 0, 0), r_elbow=(55, 0, 0)),
        g(32),
    ), events={"cancel": 28, "phases": [1, 16, 20]})
    # T31, the riposte after a parry lands: the tool flung out to the right,
    # knocking the blow aside, the chest turned with it, then back on guard;
    # the next move may start almost at once (20 ticks, cancel 6).
    c["riposte"] = clip(20, merge(
        g(0, **brace),
        g(4, "out", r_shoulder=(60, -50, 60), r_elbow=(20, 0, 0), l_shoulder=(30, 0, -30), l_elbow=(40, 0, 0),
          chest=(-4, -30, 0), head=(0, 20, 0), r_hip=(15, 0, 0), l_hip=(15, 0, 0)),
        g(10, r_shoulder=(40, -30, 40), chest=(0, -16, 0)),
        g(20),
    ), events={"cancel": 6, "phases": [1, 4, 10]})
    # T70: the Geyser is the Skybreaker's crouch and uppercut; T69: the
    # Comet is the same, driving twice as far forward into the body; T68:
    # the Waterspout's dive is the dive kick's.
    c["geyser"] = copy.deepcopy(c["skybreaker"])
    c["comet"] = copy.deepcopy(c["skybreaker"])
    c["comet"]["root"] = [[t, f * 2, u] for t, f, u in c["comet"]["root"]]
    c["waterspout"] = copy.deepcopy(c["dive"])
    c["air_whirl"] = copy.deepcopy(c["whirl"])
    return c


def dog():
    D = {
        "neck": (0, 0, 0), "head": (0, 0, 0), "jaw": (0, 0, 0), "tail": (0, 0, 0),
        "fl_hip": (0, 0, 0), "fl_knee": (0, 0, 0), "fr_hip": (0, 0, 0), "fr_knee": (0, 0, 0),
        "bl_hip": (0, 0, 0), "bl_knee": (0, 0, 0), "br_hip": (0, 0, 0), "br_knee": (0, 0, 0),
        "hips": (0, 0, 0), "chest": (0, 0, 0),
    }

    def d(t, e="inout", **over):
        f = {j: K(t, *a, e=e) for j, a in D.items() if j not in over}
        for j, a in over.items():
            f[j] = K(t, *a, e=e)
        return f

    c = {}
    c["dog_idle"] = clip(60, merge(d(0), d(30, neck=(-6, 0, 0), tail=(10, 15, 0), head=(4, 8, 0)), d(60)), loop=True)

    def trot(t, a):
        return d(t, fl_hip=(a, 0, 0), br_hip=(a, 0, 0), fr_hip=(-a, 0, 0), bl_hip=(-a, 0, 0),
                 fl_knee=(-abs(a) // 2, 0, 0), br_knee=(-abs(a) // 2, 0, 0), tail=(10, a // 2, 0), neck=(-8, 0, 0))

    c["dog_strafe"] = clip(30, merge(trot(0, 28), trot(15, -28), trot(30, 28)), loop=True)
    crouch = dict(fl_hip=(30, 0, 0), fr_hip=(30, 0, 0), fl_knee=(-60, 0, 0), fr_knee=(-60, 0, 0),
                  bl_hip=(45, 0, 0), br_hip=(45, 0, 0), bl_knee=(-90, 0, 0), br_knee=(-90, 0, 0),
                  neck=(25, 0, 0), head=(-15, 0, 0), tail=(30, 0, 0))
    # The lunge: crouch 18 (the telegraph), leap 12, bite 6, recover 30 (trees review).
    c["dog_lunge"] = clip(66, merge(
        d(0),
        d(18, "out", **crouch),
        d(30, "linear", fl_hip=(70, 0, 0), fr_hip=(70, 0, 0), bl_hip=(-50, 0, 0), br_hip=(-50, 0, 0),
          neck=(-20, 0, 0), head=(-10, 0, 0), jaw=(35, 0, 0), tail=(-20, 0, 0)),
        d(33, "linear", jaw=(-10, 0, 0), neck=(10, 0, 0), fl_hip=(40, 0, 0), fr_hip=(40, 0, 0)),
        d(36, "out", jaw=(0, 0, 0), neck=(15, 0, 0), fl_hip=(30, 0, 0), fr_hip=(30, 0, 0)),
        d(66, "inout"),
    ), root=[[0, 0, 0], [18, -150, -120], [30, 2600, 300], [36, 3000, 0], [66, 3000, 0]],
        events={"hit": [30, 35], "phases": [18, 36, 46]})
    # T7, the caster's bolt: it rears with its jaw opening (the telegraph,
    # 28 ticks), snaps its head forward to spit the bolt (tick 32), and
    # settles. A hit before tick 32 stuns it and the bolt never leaves.
    charge = dict(neck=(-40, 0, 0), head=(-15, 0, 0), jaw=(30, 0, 0), fl_hip=(-30, 0, 0), fr_hip=(-30, 0, 0),
                  fl_knee=(-40, 0, 0), fr_knee=(-40, 0, 0), bl_knee=(-20, 0, 0), br_knee=(-20, 0, 0), tail=(35, 0, 0))
    thrust = dict(neck=(30, 0, 0), head=(10, 0, 0), jaw=(45, 0, 0), fl_hip=(20, 0, 0), fr_hip=(20, 0, 0),
                  bl_knee=(-20, 0, 0), br_knee=(-20, 0, 0), tail=(-10, 0, 0))
    c["dog_cast"] = clip(58, merge(
        d(0),
        d(18, "out", **charge),
        d(28, "inout", **dict(charge, neck=(-45, 0, 0), jaw=(38, 0, 0))),
        d(32, "linear", **thrust),
        d(40, "out", **dict(thrust, jaw=(10, 0, 0))),
        d(58, "inout"),
    ), events={"hit": [32, 33], "phases": [28, 32, 40]})
    # Round 2 (the animator): the recoil is keyed on the tick of contact and
    # entered as a cut, so the hit-stop holds a dog that has taken the blow
    c["dog_hurt"] = clip(14, merge(d(0, "linear", neck=(-30, 0, 0), head=(-25, 0, 0), chest=(0, 0, 8)), d(14, "out")),
                         events={"cuts": [0, 1]})
    wob = dict(fl_hip=(-10, 0, 15), fr_hip=(-10, 0, -15), bl_hip=(10, 0, 15), br_hip=(10, 0, -15),
               fl_knee=(-30, 0, 0), fr_knee=(-30, 0, 0), bl_knee=(-40, 0, 0), br_knee=(-40, 0, 0), tail=(40, 0, 0))
    c["dog_stunned"] = clip(40, merge(
        d(0, **wob, neck=(30, 20, 0), head=(10, 0, 20)),
        d(20, **wob, neck=(30, -20, 0), head=(10, 0, -20)),
        d(40, **wob, neck=(30, 20, 0), head=(10, 0, 20)),
    ), loop=True)
    c["dog_tumble"] = clip(24, merge(
        d(0, **wob, neck=(-30, 0, 0)),
        d(12, "linear", **wob, neck=(-30, 0, 0), hips=(0, 0, 180)),
        d(24, "linear", **wob, neck=(-30, 0, 0), hips=(0, 0, 360)),
    ), loop=True)
    down = dict(fl_hip=(80, 0, 20), fr_hip=(80, 0, -20), bl_hip=(-80, 0, 20), br_hip=(-80, 0, -20),
                fl_knee=(-10, 0, 0), fr_knee=(-10, 0, 0), bl_knee=(10, 0, 0), br_knee=(10, 0, 0), neck=(40, 0, 0), tail=(-10, 0, 0))
    c["dog_down"] = clip(30, merge(d(0, **down), d(30, **down)), root=[[0, 0, -420], [30, 0, -420]])
    c["dog_dead"] = clip(40, merge(d(0), d(20, "in", **down), d(40, **down, head=(30, 0, 0))),
                         root=[[0, 0, 0], [20, 0, -420], [40, 0, -420]])
    # The large injured dog: lying, breathing, never attacking (cue 79).
    lie = dict(down, neck=(30, 0, 0))
    c["dog_injured"] = clip(80, merge(d(0, **lie), d(40, **dict(lie, chest=(4, 0, 0), neck=(36, 0, 0))), d(80, **lie)),
                            loop=True, root=[[0, 0, -420], [80, 0, -420]])
    return c


def rig(rest):
    """A keyer for one skeleton: d(t, ease, joint=(x, y, z)) keys every
    joint, the named ones turned and the rest at `rest`."""
    def d(t, e="inout", **over):
        f = {j: K(t, *a, e=e) for j, a in rest.items() if j not in over}
        for j, a in over.items():
            f[j] = K(t, *a, e=e)
        return f
    return d


def brute():
    """T10: the brute slides on its skid and swings both fists down at you.
    The same roles and timings as the dog's, so the trees drive it alike:
    an 18-tick telegraph (fists raised overhead, leaning back), a slide in
    with the swing landing on ticks 28-35, then a slow recovery."""
    B = {"hips": (0, 0, 0), "chest": (0, 0, 0), "head": (0, 0, 0),
         "r_shoulder": (10, 0, 12), "r_elbow": (25, 0, 0), "l_shoulder": (10, 0, -12), "l_elbow": (25, 0, 0)}
    d = rig(B)
    c = {}
    c["brute_idle"] = clip(60, merge(d(0), d(30, chest=(-4, 0, 0), r_shoulder=(14, 0, 16), l_shoulder=(14, 0, -16),
                                         head=(0, 8, 0)), d(60)), loop=True)
    # the slide: no legs, so the body sways and the arms swing like oars
    c["brute_strafe"] = clip(30, merge(
        d(0, chest=(-6, 0, 6), hips=(0, 5, 0), r_shoulder=(30, 0, 12), l_shoulder=(-10, 0, -12)),
        d(15, chest=(-6, 0, -6), hips=(0, -5, 0), r_shoulder=(-10, 0, 12), l_shoulder=(30, 0, -12)),
        d(30, chest=(-6, 0, 6), hips=(0, 5, 0), r_shoulder=(30, 0, 12), l_shoulder=(-10, 0, -12)),
    ), loop=True)
    raised = dict(r_shoulder=(160, 0, 10), l_shoulder=(160, 0, -10), r_elbow=(35, 0, 0), l_elbow=(35, 0, 0),
                  chest=(14, 0, 0), head=(-10, 0, 0))
    smash = dict(r_shoulder=(70, 0, 6), l_shoulder=(70, 0, -6), r_elbow=(0, 0, 0), l_elbow=(0, 0, 0),
                 chest=(-26, 0, 0), head=(10, 0, 0))
    c["brute_lunge"] = clip(66, merge(
        d(0),
        d(18, "out", **raised),
        d(22, "inout", **dict(raised, chest=(18, 0, 0))),
        d(30, "linear", **smash),
        d(36, "out", **dict(smash, chest=(-30, 0, 0))),
        d(66, "inout"),
    ), root=[[0, 0, 0], [18, -200, 0], [30, 2400, 0], [36, 2800, 0], [66, 2800, 0]],
        events={"hit": [28, 35], "phases": [18, 36, 46]})
    c["brute_hurt"] = clip(14, merge(d(0, "linear", chest=(14, 0, 8), head=(18, 0, 0),
                                         r_shoulder=(-15, 0, 30), l_shoulder=(-15, 0, -30)), d(14, "out")),
                           events={"cuts": [0, 1]})
    hang = dict(r_shoulder=(-5, 0, 28), l_shoulder=(-5, 0, -28), r_elbow=(10, 0, 0), l_elbow=(10, 0, 0))
    c["brute_stunned"] = clip(40, merge(
        d(0, **hang, chest=(6, 0, 12), head=(12, 20, 15)),
        d(20, **hang, chest=(6, 0, -12), head=(12, -20, -15)),
        d(40, **hang, chest=(6, 0, 12), head=(12, 20, 15)),
    ), loop=True)
    c["brute_tumble"] = clip(24, merge(
        d(0, **hang),
        d(12, "linear", **hang, hips=(0, 0, 180)),
        d(24, "linear", **hang, hips=(0, 0, 360)),
    ), loop=True)
    # down: tipped onto its back, fists splayed
    down = dict(hips=(85, 0, 0), r_shoulder=(40, 0, 50), l_shoulder=(40, 0, -50), r_elbow=(5, 0, 0), l_elbow=(5, 0, 0))
    c["brute_down"] = clip(30, merge(d(0, **down), d(30, **down)), root=[[0, 0, 250], [30, 0, 250]])
    c["brute_dead"] = clip(40, merge(d(0), d(20, "in", **down), d(40, **down, head=(30, 0, 0))),
                           root=[[0, 0, 0], [20, 0, 250], [40, 0, 250]])
    return c


def stalker():
    """T11: the stalker stands on bent legs, blade arm low and forward. Its
    lunge is a dash and a cross-body slash: 18 ticks crouched with the
    blade drawn back across its chest, the slash landing on ticks 29-35."""
    S = {"hips": (0, 0, 0), "chest": (-8, 0, 0), "neck": (12, 0, 0), "head": (0, 0, 0),
         "r_shoulder": (20, 0, 10), "r_elbow": (40, 0, 0), "l_shoulder": (10, 0, -10), "l_elbow": (30, 0, 0),
         "r_hip": (22, 0, 0), "r_knee": (-44, 0, 0), "r_ankle": (22, 0, 0),
         "l_hip": (22, 0, 0), "l_knee": (-44, 0, 0), "l_ankle": (22, 0, 0)}
    d = rig(S)
    c = {}
    c["stalker_idle"] = clip(60, merge(d(0), d(30, chest=(-12, 0, 0), head=(0, 10, 0), r_elbow=(48, 0, 0)),
                                       d(60)), loop=True)

    def stride(t, a):
        return d(t, r_hip=(22 + a, 0, 0), l_hip=(22 - a, 0, 0),
                 r_knee=(-44 - max(a, 0), 0, 0), l_knee=(-44 - max(-a, 0), 0, 0),
                 l_shoulder=(10 + a // 2, 0, -10), chest=(-10, a // 4, 0))

    c["stalker_strafe"] = clip(30, merge(stride(0, 26), stride(15, -26), stride(30, 26)), loop=True)
    crouch = dict(r_hip=(50, 0, 0), l_hip=(50, 0, 0), r_knee=(-90, 0, 0), l_knee=(-90, 0, 0),
                  r_ankle=(40, 0, 0), l_ankle=(40, 0, 0))
    drawn = dict(crouch, r_shoulder=(-50, 0, 30), r_elbow=(70, 0, 0), chest=(-20, 30, 0), l_shoulder=(40, 0, -20))
    slash = dict(r_shoulder=(90, -40, 20), r_elbow=(10, 0, 0), chest=(-25, -35, 0), l_shoulder=(-20, 0, -20),
                 r_hip=(40, 0, 0), l_hip=(-10, 0, 0), r_knee=(-50, 0, 0), l_knee=(-30, 0, 0))
    c["stalker_lunge"] = clip(66, merge(
        d(0),
        d(18, "out", **drawn),
        d(30, "linear", **slash),
        d(36, "out", **dict(slash, r_shoulder=(80, -60, 20), chest=(-25, -45, 0))),
        d(66, "inout"),
    ), root=[[0, 0, 0], [18, -200, -120], [30, 2800, 0], [36, 3200, 0], [66, 3200, 0]],
        events={"hit": [29, 35], "phases": [18, 36, 46]})
    c["stalker_hurt"] = clip(14, merge(d(0, "linear", chest=(10, 0, 8), neck=(30, 0, 0), head=(20, 0, 0),
                                           r_shoulder=(-10, 0, 30)), d(14, "out")),
                             events={"cuts": [0, 1]})
    wob = dict(r_hip=(30, 0, 10), l_hip=(30, 0, -10), r_knee=(-60, 0, 0), l_knee=(-60, 0, 0),
               r_ankle=(30, 0, 0), l_ankle=(30, 0, 0), r_shoulder=(0, 0, 25), l_shoulder=(0, 0, -25))
    c["stalker_stunned"] = clip(40, merge(
        d(0, **wob, chest=(0, 0, 10), neck=(30, 15, 0), head=(10, 0, 20)),
        d(20, **wob, chest=(0, 0, -10), neck=(30, -15, 0), head=(10, 0, -20)),
        d(40, **wob, chest=(0, 0, 10), neck=(30, 15, 0), head=(10, 0, 20)),
    ), loop=True)
    c["stalker_tumble"] = clip(24, merge(
        d(0, **wob),
        d(12, "linear", **wob, hips=(0, 0, 180)),
        d(24, "linear", **wob, hips=(0, 0, 360)),
    ), loop=True)
    down = dict(hips=(85, 0, 0), chest=(0, 0, 0), neck=(-20, 0, 0), r_hip=(10, 0, 6), l_hip=(10, 0, -6),
                r_knee=(-10, 0, 0), l_knee=(-10, 0, 0), r_ankle=(0, 0, 0), l_ankle=(0, 0, 0),
                r_shoulder=(30, 0, 50), l_shoulder=(30, 0, -50))
    c["stalker_down"] = clip(30, merge(d(0, **down), d(30, **down)), root=[[0, 0, -940], [30, 0, -940]])
    c["stalker_dead"] = clip(40, merge(d(0), d(20, "in", **down), d(40, **down, head=(30, 0, 0))),
                             root=[[0, 0, 0], [20, 0, -940], [40, 0, -940]])
    return c


def beast(pre="beast"):
    """T31: the beast stands hunched on bent legs, upper claws held high and
    wide, lower claws low and forward. Its lunge is two slashes: the upper
    pair crossing down on ticks 26-30, then the lower pair sweeping across
    on ticks 36-40 (a second hit window), stepping on 1.2 m between them
    so the second reaches a hero the first pushed back. It parries a launcher: the upper
    claws crossed to catch the blow, the lower pair shoving the hero off."""
    B = {"hips": (0, 0, 0), "chest": (-25, 0, 0), "neck": (25, 0, 0), "head": (5, 0, 0),
         "ur_shoulder": (75, 0, 50), "ur_elbow": (85, 0, 0), "ul_shoulder": (75, 0, -50), "ul_elbow": (85, 0, 0),
         "lr_shoulder": (55, 0, 30), "lr_elbow": (80, 0, 0), "ll_shoulder": (55, 0, -30), "ll_elbow": (80, 0, 0),
         "r_hip": (25, 0, 0), "r_knee": (-50, 0, 0), "r_ankle": (25, 0, 0),
         "l_hip": (25, 0, 0), "l_knee": (-50, 0, 0), "l_ankle": (25, 0, 0)}
    d = rig(B)
    c = {}
    c[f"{pre}_idle"] = clip(60, merge(
        d(0),
        d(30, chest=(-30, 0, 0), ur_shoulder=(85, 0, 56), ul_shoulder=(85, 0, -56), lr_elbow=(95, 0, 0),
          ll_elbow=(95, 0, 0), head=(0, 12, 0)),
        d(60)), loop=True)

    def stride(t, a):
        return d(t, r_hip=(25 + a, 0, 0), l_hip=(25 - a, 0, 0),
                 r_knee=(-50 - max(a, 0), 0, 0), l_knee=(-50 - max(-a, 0), 0, 0),
                 ur_shoulder=(75 - a // 2, 0, 50), ul_shoulder=(75 + a // 2, 0, -50),
                 lr_shoulder=(55 + a // 2, 0, 30), ll_shoulder=(55 - a // 2, 0, -30), chest=(-28, a // 5, 0))

    c[f"{pre}_strafe"] = clip(30, merge(stride(0, 24), stride(15, -24), stride(30, 24)), loop=True)
    crouch = dict(r_hip=(50, 0, 0), l_hip=(50, 0, 0), r_knee=(-90, 0, 0), l_knee=(-90, 0, 0),
                  r_ankle=(40, 0, 0), l_ankle=(40, 0, 0))
    # all four claws drawn: the upper pair high and back, the lower out wide
    drawn = dict(crouch, chest=(-12, 0, 0), head=(-10, 0, 0),
                 ur_shoulder=(150, 0, 40), ur_elbow=(60, 0, 0), ul_shoulder=(150, 0, -40), ul_elbow=(60, 0, 0),
                 lr_shoulder=(-30, 0, 60), lr_elbow=(40, 0, 0), ll_shoulder=(-30, 0, -60), ll_elbow=(40, 0, 0))
    # the first slash: the upper claws cross down in front
    cut1 = dict(chest=(-40, 0, 0), head=(10, 0, 0), r_hip=(40, 0, 0), l_hip=(-10, 0, 0),
                r_knee=(-50, 0, 0), l_knee=(-30, 0, 0),
                ur_shoulder=(70, -30, -15), ur_elbow=(10, 0, 0), ul_shoulder=(70, 30, 15), ul_elbow=(10, 0, 0),
                lr_shoulder=(-20, 0, 60), lr_elbow=(40, 0, 0), ll_shoulder=(-20, 0, -60), ll_elbow=(40, 0, 0))
    # the second slash: the lower claws sweep across, the upper pair spent
    cut2 = dict(cut1, chest=(-36, 0, 0), ur_shoulder=(40, -30, 10), ul_shoulder=(40, 30, -10),
                ur_elbow=(40, 0, 0), ul_elbow=(40, 0, 0),
                lr_shoulder=(80, -40, -20), lr_elbow=(10, 0, 0), ll_shoulder=(80, 40, 20), ll_elbow=(10, 0, 0))
    c[f"{pre}_lunge"] = clip(70, merge(
        d(0),
        d(18, "out", **drawn),
        d(22, "inout", **dict(drawn, chest=(-6, 0, 0))),
        d(28, "linear", **cut1),
        d(32, "out", **dict(cut1, chest=(-44, 0, 0))),
        d(34, "inout", **dict(cut1, lr_shoulder=(-40, 20, 70), ll_shoulder=(-40, -20, -70))),
        d(38, "linear", **cut2),
        d(42, "out", **dict(cut2, chest=(-40, 0, 0))),
        d(70, "inout"),
    ), root=[[0, 0, 0], [18, -200, 0], [28, 2400, 0], [38, 3600, 0], [42, 3700, 0], [70, 3700, 0]],
        events={"hit": [26, 30], "more": [[36, 40]], "phases": [18, 40, 50]})
    c[f"{pre}_hurt"] = clip(14, merge(d(0, "linear", chest=(-5, 0, 8), neck=(40, 0, 0), head=(20, 0, 0),
                                         ur_shoulder=(10, 0, 60), ul_shoulder=(10, 0, -60)), d(14, "out")),
                           events={"cuts": [0, 1]})
    # the parry: upper claws crossed high to catch the launcher, then the
    # lower pair shoves forward; 36 ticks
    catch = dict(chest=(-15, 0, 0), head=(-10, 0, 0),
                 ur_shoulder=(110, -20, -40), ur_elbow=(80, 0, 0), ul_shoulder=(110, 20, 40), ul_elbow=(80, 0, 0),
                 lr_shoulder=(20, 0, 30), lr_elbow=(90, 0, 0), ll_shoulder=(20, 0, -30), ll_elbow=(90, 0, 0))
    c[f"{pre}_parry"] = clip(36, merge(
        d(0),
        d(3, "out", **catch),
        d(14, **catch),
        d(20, "out", **dict(catch, chest=(-35, 0, 0), lr_shoulder=(80, 0, 10), lr_elbow=(10, 0, 0),
                            ll_shoulder=(80, 0, -10), ll_elbow=(10, 0, 0))),
        d(36, "inout"),
    ), events={"cuts": [0, 1]})
    wob = dict(r_hip=(35, 0, 10), l_hip=(35, 0, -10), r_knee=(-70, 0, 0), l_knee=(-70, 0, 0),
               r_ankle=(35, 0, 0), l_ankle=(35, 0, 0), ur_shoulder=(0, 0, 40), ul_shoulder=(0, 0, -40),
               lr_shoulder=(-10, 0, 30), ll_shoulder=(-10, 0, -30), ur_elbow=(20, 0, 0), ul_elbow=(20, 0, 0))
    c[f"{pre}_stunned"] = clip(40, merge(
        d(0, **wob, chest=(-30, 0, 10), neck=(35, 15, 0), head=(10, 0, 20)),
        d(20, **wob, chest=(-30, 0, -10), neck=(35, -15, 0), head=(10, 0, -20)),
        d(40, **wob, chest=(-30, 0, 10), neck=(35, 15, 0), head=(10, 0, 20)),
    ), loop=True)
    c[f"{pre}_tumble"] = clip(24, merge(
        d(0, **wob),
        d(12, "linear", **wob, hips=(0, 0, 180)),
        d(24, "linear", **wob, hips=(0, 0, 360)),
    ), loop=True)
    down = dict(hips=(85, 0, 0), chest=(0, 0, 0), neck=(-20, 0, 0), r_hip=(10, 0, 6), l_hip=(10, 0, -6),
                r_knee=(-10, 0, 0), l_knee=(-10, 0, 0), r_ankle=(0, 0, 0), l_ankle=(0, 0, 0),
                ur_shoulder=(30, 0, 60), ul_shoulder=(30, 0, -60), lr_shoulder=(20, 0, 40), ll_shoulder=(20, 0, -40))
    c[f"{pre}_down"] = clip(30, merge(d(0, **down), d(30, **down)), root=[[0, 0, -880], [30, 0, -880]])
    c[f"{pre}_dead"] = clip(40, merge(d(0), d(20, "in", **down), d(40, **down, head=(30, 0, 0))),
                           root=[[0, 0, 0], [20, 0, -880], [40, 0, -880]])
    return c


def keeper(pre="keeper"):
    """T33: the keeper wears the beast's skeleton and its clips, all but its
    attack: a chain of five strikes, one arm after another, each drawn back
    eight ticks before it lands (upper right, upper left, lower right,
    lower left, then both upper arms overhead), 22 ticks apart: hit windows
    on ticks 26-28, 48-50, 70-72, 92-94 and 114-116. It steps in to the hero
    first, far enough to close its 3.8 m leap, and the core stops it at arm's
    length (T35); from its first strike it keeps its ground."""
    c = beast(pre)
    B = {"hips": (0, 0, 0), "chest": (-10, 0, 0), "neck": (15, 0, 0), "head": (0, 0, 0),
         "ur_shoulder": (60, 0, 40), "ur_elbow": (70, 0, 0), "ul_shoulder": (60, 0, -40), "ul_elbow": (70, 0, 0),
         "lr_shoulder": (40, 0, 25), "lr_elbow": (70, 0, 0), "ll_shoulder": (40, 0, -25), "ll_elbow": (70, 0, 0),
         "r_hip": (15, 0, 0), "r_knee": (-30, 0, 0), "r_ankle": (15, 0, 0),
         "l_hip": (15, 0, 0), "l_knee": (-30, 0, 0), "l_ankle": (15, 0, 0)}
    d = rig(B)
    draw = {"ur": ((140, 20, 60), (60, 0, 0)), "ul": ((140, -20, -60), (60, 0, 0)),
            "lr": ((-30, 30, 70), (50, 0, 0)), "ll": ((-30, -30, -70), (50, 0, 0))}
    cut = {"ur": ((70, -40, -20), (5, 0, 0)), "ul": ((70, 40, 20), (5, 0, 0)),
           "lr": ((80, -40, -20), (5, 0, 0)), "ll": ((80, 40, 20), (5, 0, 0))}
    frames = [d(0), d(14, "out", chest=(-4, 0, 0))]
    for k, arm in enumerate(["ur", "ul", "lr", "ll"]):
        h = 26 + 22 * k
        sh, el = draw[arm]
        frames.append(d(h - 8, "out", **{f"{arm}_shoulder": sh, f"{arm}_elbow": el}, chest=(-6, 10 if arm[1] == "r" else -10, 0)))
        sh, el = cut[arm]
        frames.append(d(h + 1, "linear", **{f"{arm}_shoulder": sh, f"{arm}_elbow": el}, chest=(-20, -15 if arm[1] == "r" else 15, 0)))
        frames.append(d(h + 10, "inout"))
    over = dict(ur_shoulder=(170, 0, 20), ul_shoulder=(170, 0, -20), ur_elbow=(40, 0, 0), ul_elbow=(40, 0, 0), chest=(10, 0, 0))
    smash = dict(ur_shoulder=(70, 0, -5), ul_shoulder=(70, 0, 5), ur_elbow=(0, 0, 0), ul_elbow=(0, 0, 0), chest=(-30, 0, 0))
    frames += [d(106, "out", **over), d(115, "linear", **smash), d(122, "out", **dict(smash, chest=(-34, 0, 0))), d(140, "inout")]
    c[f"{pre}_lunge"] = clip(140, merge(*frames),
                             root=[[0, 0, 0], [14, -150, 0], [24, 3000, 0], [140, 3000, 0]],
                             events={"hit": [26, 28], "more": [[48, 50], [70, 72], [92, 94], [114, 116]],
                                     "phases": [18, 116, 126]})
    return c


def fish():
    """T44: the burrower's clips. It swims with its tail and body in a
    wave; it leaps nose up, jaw wide, and comes down nose first; hit, it
    jolts; stunned, it curls and flicks its tail; down, it lies on its side;
    dead, it rolls onto its back. "spent" and "limp" are the spare's kneel (on
    its side, gills working) and the flop it leaves by."""
    d = rig({})
    c = {}

    def wave(t, a, e="inout"):
        return d(t, e, hips=(0, a, 0), chest=(0, -a // 2, 0), head=(0, -a // 3, 0),
                 tail=(0, -a, 0), tail_tip=(0, -a, 0), fin_l=(0, 0, a // 2), fin_r=(0, 0, -a // 2))
    c["fish_idle"] = clip(48, merge(wave(0, 0), wave(12, 14), wave(24, 0), wave(36, -14), wave(48, 0)), loop=True)
    c["fish_strafe"] = clip(24, merge(wave(0, 0), wave(6, 22), wave(12, 0), wave(18, -22), wave(24, 0)), loop=True)
    # the leap out of the ground: nose up, jaw open, then nose down
    c["fish_lunge"] = clip(56, merge(
        d(0, hips=(-50, 0, 0), jaw=(0, 0, 0), tail=(30, 0, 0), tail_tip=(20, 0, 0)),
        d(14, "out", hips=(-40, 0, 0), jaw=(40, 0, 0), tail=(20, 0, 0), tail_tip=(30, 0, 0), fin_l=(0, 0, 40), fin_r=(0, 0, -40)),
        d(30, "linear", hips=(10, 0, 0), jaw=(45, 0, 0), tail=(-10, 0, 0), tail_tip=(-20, 0, 0), fin_l=(0, 0, 50), fin_r=(0, 0, -50)),
        d(44, "out", hips=(40, 0, 0), jaw=(5, 0, 0), tail=(-30, 0, 0), tail_tip=(-30, 0, 0)),
        d(56, hips=(0, 0, 0), jaw=(0, 0, 0), tail=(0, 0, 0), tail_tip=(0, 0, 0)),
    ), events={"hit": [14, 34], "phases": [14, 30, 44]})
    c["fish_hurt"] = clip(16, merge(d(0), d(4, "out", hips=(-20, 15, 0), jaw=(30, 0, 0), tail=(0, 40, 0)), d(16)),
                          events={"cuts": [0, 1]})
    c["fish_stunned"] = clip(40, merge(
        d(0, hips=(0, 0, 30), tail=(0, 40, 0), tail_tip=(0, 30, 0), jaw=(20, 0, 0)),
        d(20, hips=(0, 0, 36), tail=(0, 20, 0), tail_tip=(0, 50, 0), jaw=(30, 0, 0)),
        d(40, hips=(0, 0, 30), tail=(0, 40, 0), tail_tip=(0, 30, 0), jaw=(20, 0, 0)),
    ), loop=True)
    c["fish_tumble"] = clip(36, merge(
        d(0, hips=(0, 0, 0)), d(12, "linear", hips=(120, 0, 0)), d(24, "linear", hips=(240, 0, 0)),
        d(36, "linear", hips=(360, 0, 0)),
    ), loop=True)
    side = dict(hips=(0, 0, 80), tail=(0, 20, 0), fin_l=(0, 0, 40), jaw=(15, 0, 0))
    c["fish_down"] = clip(30, merge(d(0, **side), d(30, **side)), root=[[0, 0, -200], [30, 0, -200]])
    c["fish_dead"] = clip(40, merge(d(0), d(18, "in", **side), d(40, hips=(0, 0, 110), tail=(0, 10, 0), jaw=(35, 0, 0))),
                          root=[[0, 0, 0], [18, 0, -200], [40, 0, -230]])
    c["fish_spent"] = clip(40, merge(
        d(0, **side), d(20, hips=(0, 0, 80), tail=(0, 30, 0), fin_l=(0, 0, 60), jaw=(30, 0, 0)), d(40, **side),
    ), loop=True, root=[[0, 0, -200], [40, 0, -200]])
    c["fish_limp"] = clip(30, merge(
        d(0, hips=(0, 20, 40), tail=(0, -40, 0), tail_tip=(0, -30, 0)),
        d(15, hips=(0, -20, 50), tail=(0, 40, 0), tail_tip=(0, 30, 0)),
        d(30, hips=(0, 20, 40), tail=(0, -40, 0), tail_tip=(0, -30, 0)),
    ), loop=True, root=[[0, 0, -120], [15, 0, -60], [30, 0, -120]])
    c["fish_parry"] = c["fish_hurt"]
    return c


def drifter():
    """T60: the drifter's clips. It hovers on slow beats of its skin (idle),
    beats faster as it circles (strafe); its lunge is the swoop: wings high
    and head back (the telegraph, 18 ticks, the dog's), then folded back as
    it dives, jaw wide, biting on ticks 30-35, and beating back up. The core
    keeps its height (combat.json `flies.swoop`); the clip carries it
    forward as the dog's lunge does. Struck in the air it drops, wings
    crumpling (tumble); on the ground it lies with its skin spread."""
    rest = {j: (0, 0, 0) for j in ("hips", "chest", "neck", "head", "jaw", "l_arm", "l_fore", "r_arm", "r_fore",
                                   "l_leg", "l_shin", "r_leg", "r_shin", "tail", "tail_tip")}
    d = rig(rest)

    def wings(a, fold=0, back=0):
        return dict(l_arm=(0, -back, a), r_arm=(0, back, -a), l_fore=(0, 0, fold), r_fore=(0, 0, -fold))

    hang = dict(l_leg=(15, 0, 0), r_leg=(15, 0, 0), l_shin=(-20, 0, 0), r_shin=(-20, 0, 0))
    c = {}
    c["drifter_idle"] = clip(40, merge(
        d(0, **wings(30, -10), **hang, tail=(10, 0, 0)),
        d(20, **wings(-25, 15), **hang, tail=(-10, 10, 0), neck=(6, 0, 0)),
        d(40, **wings(30, -10), **hang, tail=(10, 0, 0))), loop=True)
    c["drifter_strafe"] = clip(24, merge(
        d(0, **wings(40, -15), **hang, chest=(10, 0, 0)),
        d(12, **wings(-30, 20), **hang, chest=(10, 0, 0), tail=(0, 15, 0)),
        d(24, **wings(40, -15), **hang, chest=(10, 0, 0))), loop=True)
    high = dict(wings(70, -20), neck=(-35, 0, 0), head=(-15, 0, 0), tail=(30, 0, 0), **hang)
    dive = dict(wings(-10, 30, 55), neck=(25, 0, 0), head=(5, 0, 0), jaw=(40, 0, 0), chest=(20, 0, 0),
                tail=(-10, 0, 0), l_leg=(-40, 0, 0), r_leg=(-40, 0, 0))
    c["drifter_lunge"] = clip(66, merge(
        d(0, **wings(30, -10), **hang),
        d(18, "out", **high),
        d(30, "linear", **dive),
        d(33, "linear", **dict(dive, jaw=(-5, 0, 0))),
        d(36, "out", **dict(dive, jaw=(0, 0, 0))),
        d(46, "inout", **wings(45, -10), **hang),
        d(56, "inout", **wings(-25, 15), **hang),
        d(66, "inout", **wings(30, -10), **hang),
    ), root=[[0, 0, 0], [18, -150, 0], [30, 2600, 0], [36, 3000, 0], [66, 3000, 0]],
        events={"hit": [30, 35], "phases": [18, 36, 46]})
    c["drifter_hurt"] = clip(14, merge(d(0, "linear", **wings(55, -30), neck=(-35, 0, 0), head=(-20, 0, 0)),
                                       d(14, "out", **wings(30, -10), **hang)), events={"cuts": [0, 1]})
    c["drifter_parry"] = c["drifter_hurt"]
    crumple = dict(wings(75, -60), neck=(-30, 0, 0), tail=(40, 0, 0), l_leg=(40, 0, 0), r_leg=(40, 0, 0))
    c["drifter_tumble"] = clip(20, merge(
        d(0, **crumple, hips=(0, 0, 10)),
        d(10, **dict(crumple, **wings(50, -40)), hips=(0, 0, -10)),
        d(20, **crumple, hips=(0, 0, 10))), loop=True)
    spread = dict(wings(-12, 8), l_leg=(-70, 0, 20), r_leg=(-70, 0, -20), l_shin=(90, 0, 0), r_shin=(90, 0, 0),
                  tail=(-6, 0, 0))
    c["drifter_stunned"] = clip(40, merge(
        d(0, **spread, neck=(35, 20, 0), head=(10, 0, 20)),
        d(20, **dict(spread, **wings(-4, 14)), neck=(35, -20, 0), head=(10, 0, -20)),
        d(40, **spread, neck=(35, 20, 0), head=(10, 0, 20))), loop=True, root=[[0, 0, -420], [40, 0, -420]])
    c["drifter_down"] = clip(30, merge(d(0, **spread, neck=(40, 0, 0)), d(30, **spread, neck=(40, 0, 0))),
                             root=[[0, 0, -440], [30, 0, -440]])
    c["drifter_dead"] = clip(40, merge(d(0, **wings(20, 0)), d(20, "in", **spread), d(40, **spread, head=(40, 0, 0))),
                             root=[[0, 0, 0], [20, 0, -440], [40, 0, -460]])
    c["drifter_spent"] = clip(40, merge(
        d(0, **spread, neck=(50, 0, 0)), d(20, **dict(spread, **wings(-4, 20)), neck=(56, 0, 0)),
        d(40, **spread, neck=(50, 0, 0))), loop=True, root=[[0, 0, -400], [40, 0, -400]])
    c["drifter_limp"] = clip(40, merge(
        d(0, **dict(spread, l_arm=(0, 0, 10)), neck=(20, 40, 0)),
        d(20, **dict(spread, l_arm=(0, 0, -20)), neck=(20, 50, 0)),
        d(40, **dict(spread, l_arm=(0, 0, 10)), neck=(20, 40, 0))), loop=True, root=[[0, 0, -380], [20, 0, -340], [40, 0, -380]])
    return c


def hush():
    """T60: the hush's clips. It breathes, its petals opening and closing
    (idle); it shuffles on its three roots as it runs (strafe); struck it
    jolts; stunned it droops and closes; down and dead it lies over. It has
    no attack: its lunge is its breath, never played."""
    rest = {j: (0, 0, 0) for j in ("hips", "chest", "head", "p1", "p2", "p3", "p4", "f1", "f2", "f3")}
    d = rig(rest)

    def petals(a):
        return dict(p1=(-a, 0, 0), p3=(a, 0, 0), p2=(0, 0, -a), p4=(0, 0, a))

    c = {}
    c["hush_idle"] = clip(90, merge(d(0, **petals(0)), d(45, **petals(28), chest=(0, 0, 4), head=(-6, 0, 0)),
                                    d(90, **petals(0))), loop=True)
    c["hush_lunge"] = clip(66, merge(d(0), d(33, **petals(28)), d(66)))
    c["hush_strafe"] = clip(30, merge(
        d(0, f1=(25, 0, 0), f2=(-25, 0, 0), f3=(-25, 0, 0), chest=(0, 0, 8), **petals(10)),
        d(15, f1=(-25, 0, 0), f2=(25, 0, 0), f3=(25, 0, 0), chest=(0, 0, -8), **petals(18)),
        d(30, f1=(25, 0, 0), f2=(-25, 0, 0), f3=(-25, 0, 0), chest=(0, 0, 8), **petals(10))), loop=True)
    c["hush_hurt"] = clip(14, merge(d(0, "linear", chest=(-20, 0, 8), head=(-20, 0, 0), **petals(-20)), d(14, "out")),
                          events={"cuts": [0, 1]})
    c["hush_parry"] = c["hush_hurt"]
    droop = dict(chest=(30, 0, 0), head=(30, 0, 0), **petals(-25))
    c["hush_stunned"] = clip(40, merge(d(0, **droop, hips=(0, 0, 6)), d(20, **droop, hips=(0, 0, -6)),
                                       d(40, **droop, hips=(0, 0, 6))), loop=True)
    c["hush_tumble"] = clip(24, merge(d(0, **droop), d(12, "linear", **droop, hips=(0, 0, 180)),
                                      d(24, "linear", **droop, hips=(0, 0, 360))), loop=True)
    over = dict(hips=(80, 0, 0), chest=(10, 0, 0), **petals(-30))
    c["hush_down"] = clip(30, merge(d(0, **over), d(30, **over)), root=[[0, 0, -120], [30, 0, -120]])
    c["hush_dead"] = clip(40, merge(d(0), d(20, "in", **over), d(40, **dict(over, head=(40, 0, 0)))),
                          root=[[0, 0, 0], [20, 0, -120], [40, 0, -140]])
    c["hush_spent"] = clip(40, merge(d(0, **droop), d(20, **dict(droop, chest=(36, 0, 0))), d(40, **droop)),
                           loop=True)
    c["hush_limp"] = clip(40, merge(
        d(0, **droop, f1=(20, 0, 0), f2=(-20, 0, 0)), d(20, **droop, f1=(-20, 0, 0), f2=(20, 0, 0)),
        d(40, **droop, f1=(20, 0, 0), f2=(-20, 0, 0))), loop=True)
    return c


# T41 (kit step 5, CS-Q31 A, CS-Q32 A): each body's kneel ("spent": beaten,
# a choice open) and its limp (spared, walking off, one leg favoured, head
# turned back), from the story design tab's poses (journal 2026-11-24).
STORY_POSES = {
    "dog": {
        "spent": ({"hips": (0, 0, 0), "chest": (4, 0, 0), "neck": (-62, 0, 0), "head": (-10, 18, 0),
                   "jaw": (4, 0, 0),
                   "fl_hip": (74, 0, 8), "fr_hip": (66, 0, -8), "fl_knee": (10, 0, 0), "fr_knee": (16, 0, 0),
                   "bl_hip": (64, 0, 14), "br_hip": (64, 0, -14), "bl_knee": (-150, 0, 0), "br_knee": (-150, 0, 0),
                   "tail": (-70, 0, 0)}, -390),
        "limp": ({"hips": (6, 0, 4), "chest": (-4, 0, 0), "neck": (-20, 0, 0), "head": (-12, 50, 0),
                  "fl_hip": (-24, 0, 0), "fr_hip": (30, 0, 0), "fl_knee": (10, 0, 0), "fr_knee": (-6, 0, 0),
                  "bl_hip": (20, 0, 4), "br_hip": (-10, 0, -4), "bl_knee": (-70, 0, 0), "br_knee": (-16, 0, 0),
                  "tail": (-50, 0, 0)}, -40),
    },
    "stalker": {
        "spent": ({"hips": (0, 0, 0), "chest": (-24, 0, 0), "neck": (-26, 0, 0), "head": (-24, 0, 0),
                   "r_shoulder": (40, 0, 10), "l_shoulder": (56, 0, -14), "r_elbow": (20, 0, 0), "l_elbow": (-10, 0, 0),
                   "r_hip": (84, 0, 8), "l_hip": (-4, 0, -6), "r_knee": (-86, 0, 0), "l_knee": (-88, 0, 0),
                   "r_ankle": (0, 0, 0), "l_ankle": (60, 0, 0)}, -520),
        "limp": ({"hips": (0, 0, 6), "chest": (-12, 20, 0), "neck": (-10, 0, 0), "head": (-6, 60, 0),
                  "r_shoulder": (-20, 0, 12), "l_shoulder": (24, 0, -20), "r_elbow": (-30, 0, 0), "l_elbow": (-80, 0, 0),
                  "r_hip": (-30, 0, 4), "l_hip": (16, 0, -4), "r_knee": (-20, 0, 0), "l_knee": (-60, 0, 0),
                  "r_ankle": (0, 0, 0), "l_ankle": (-30, 0, 0)}, -70),
    },
    "brute": {
        "spent": ({"hips": (0, 0, 0), "chest": (-30, 0, 0), "head": (-30, 0, 0),
                   "r_shoulder": (58, 0, 14), "l_shoulder": (52, 0, -14), "r_elbow": (6, 0, 0), "l_elbow": (10, 0, 0)},
                  -60),
        "limp": ({"hips": (0, 0, 8), "chest": (-12, 26, 6), "head": (-6, 40, 0),
                  "r_shoulder": (-10, 0, 10), "l_shoulder": (30, 0, -30), "r_elbow": (-20, 0, 0), "l_elbow": (-60, 0, 0)},
                 0),
    },
    "beast": {
        "spent": ({"hips": (0, 0, 0), "chest": (-26, 0, 0), "neck": (-24, 0, 0), "head": (-22, 0, 0),
                   "ur_shoulder": (34, 0, 26), "ul_shoulder": (34, 0, -26), "ur_elbow": (10, 0, 0), "ul_elbow": (10, 0, 0),
                   "lr_shoulder": (40, 0, 16), "ll_shoulder": (40, 0, -16), "lr_elbow": (6, 0, 0), "ll_elbow": (6, 0, 0),
                   "r_hip": (84, 0, 8), "l_hip": (-4, 0, -6), "r_knee": (-86, 0, 0), "l_knee": (-88, 0, 0),
                   "r_ankle": (0, 0, 0), "l_ankle": (60, 0, 0)}, -470),
        "limp": ({"hips": (0, 0, 6), "chest": (-10, 20, 0), "neck": (-8, 0, 0), "head": (-6, 55, 0),
                  "ur_shoulder": (10, 0, 20), "ul_shoulder": (20, 0, -40), "ur_elbow": (-40, 0, 0), "ul_elbow": (-70, 0, 0),
                  "lr_shoulder": (-20, 0, 10), "ll_shoulder": (-10, 0, -10), "lr_elbow": (-20, 0, 0), "ll_elbow": (-30, 0, 0),
                  "r_hip": (-30, 0, 4), "l_hip": (16, 0, -4), "r_knee": (-20, 0, 0), "l_knee": (-60, 0, 0),
                  "r_ankle": (0, 0, 0), "l_ankle": (-30, 0, 0)}, -60),
    },
}


# T60: the swarm's mother kneels and limps as the beast does (her skeleton)
STORY_POSES["mother"] = STORY_POSES["beast"]


def story_clips():
    """The kneel holds still; the limp bobs and swings the favoured side a
    little over a 40-tick step, looping."""
    c = {}
    for model, poses in STORY_POSES.items():
        pose, up = poses["spent"]
        keys = merge({j: K(0, *a) for j, a in pose.items()}, {j: K(30, *a) for j, a in pose.items()})
        c[f"{model}_spent"] = clip(30, keys, root=[[0, 0, up], [30, 0, up]])
        pose, up = poses["limp"]
        sway = {j: (a[0] + (8 if "hip" in j or "shoulder" in j else 0), a[1], a[2]) for j, a in pose.items()}
        keys = merge({j: K(0, *a) for j, a in pose.items()}, {j: K(20, *a) for j, a in sway.items()},
                     {j: K(40, *a) for j, a in pose.items()})
        c[f"{model}_limp"] = clip(40, keys, loop=True, root=[[0, 0, up], [20, 0, up - 50], [40, 0, up]])
    return c


def main():
    from finisher import clips as finisher_clips  # T36
    out = {"clips": {**hero(), **dog(), **brute(), **stalker(), **beast(), **keeper(), **finisher_clips(),
                     **story_clips(), **fish(), **drifter(), **hush(), **keeper("mother")}}
    path = Path(__file__).resolve().parents[1] / "data" / "clips.json"
    path.write_text(json.dumps(out, separators=(",", ":")) + "\n")
    print(f"wrote {path} ({len(out['clips'])} clips)")


if __name__ == "__main__":
    main()
