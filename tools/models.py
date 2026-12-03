#!/usr/bin/env python3
"""Writes data/models.json: the hero, the dog, the brute, the stalker and the beast, built
from primitives.

Whole millimetres, degrees and 0-255 colours, so the core parses no float
(D2). Forward is -z; y is up; a positive x angle swings a hanging limb
forward. Run: python3 tools/models.py
"""

import json
from pathlib import Path

COLOURS = {
    # the hero (CS-20)
    "black": [24, 24, 28],
    "coat_green": [56, 112, 60],
    "coat_lining": [36, 72, 40],
    "cord_white": [236, 230, 214],
    "cord_brown": [124, 86, 54],
    "skin": [206, 158, 120],
    "hair": [42, 30, 24],
    "shoe": [44, 42, 46],
    "tool_grey": [74, 78, 84],
    "metal": [176, 184, 192],
    "glow_cyan": [130, 255, 228],
    # the fauna: bright, long-limbed, plant-like
    "dog_magenta": [214, 64, 152],
    "dog_belly": [250, 168, 96],
    "leaf_lime": [152, 226, 64],
    "leaf_teal": [40, 190, 170],
    # T44: the burrower, a sand fish with sea-blue fins
    "fish_sand": [222, 176, 104],
    "fish_belly": [250, 232, 196],
    "fish_fin": [56, 170, 226],
    "fish_plate": [150, 108, 70],
    "eye_glow": [255, 238, 120],
    "wound": [120, 20, 60],
    # T10, the brute: a slate block that slides on a skid, with glowing seams
    "brute_slate": [58, 112, 128],
    "brute_dark": [30, 60, 74],
    "brute_seam": [255, 150, 60],
    "brute_moss": [152, 226, 64],
    # T11, the stalker: a lanky lilac biped with a glowing blade arm
    "stalker_skin": [196, 178, 232],
    "stalker_plate": [56, 42, 104],
    "stalker_blade": [236, 236, 246],
    "stalker_edge": [255, 90, 150],
    # T31, the beast: a hunched crimson brute on two legs with four arms,
    # bone plates and four bone claws with glowing gold edges
    "beast_hide": [150, 40, 46],
    "beast_dark": [72, 22, 30],
    "beast_plate": [226, 208, 170],
    "beast_claw": [240, 232, 214],
    "beast_edge": [255, 196, 60],
    # T33, the keeper: a tall robed figure in deep teal and black, a white
    # mask with a gold halo, four thin arms with long steel blades
    "keeper_robe": [30, 70, 78],
    "keeper_dark": [14, 22, 28],
    "keeper_mask": [240, 236, 226],
    "keeper_gold": [255, 206, 110],
    "keeper_steel": [206, 214, 224],
    "keeper_glow": [120, 240, 255],
    # T60, the drifter: a long-limbed flier, dusk violet, its skin stretched
    # between its limbs in a paler rose, bone-white spars and a teal glow
    "drifter_skin": [96, 70, 132],
    "drifter_web": [214, 120, 170],
    "drifter_bone": [232, 222, 236],
    "drifter_glow": [110, 255, 220],
    # T60, the hush: a slow, bright bulb, pale gold under a green sheath
    "hush_bulb": [255, 244, 170],
    "hush_sheath": [120, 190, 120],
    "hush_petal": [236, 252, 220],
    "hush_root": [70, 96, 70],
    # T60, the swarm's mother: huge and old, mottled clay grey with lichen,
    # bone plates gone yellow, and an ember glow in her seams and eyes
    "mother_hide": [104, 92, 84],
    "mother_dark": [52, 44, 44],
    "mother_plate": [214, 196, 140],
    "mother_lichen": [140, 170, 90],
    "mother_glow": [255, 140, 60],
}


def J(name, parent, at):
    return {"name": name, "parent": parent, "at": at}


def P(joint, mesh, at, size, colour, role="", style="", turn=(0, 0, 0)):
    p = {"joint": joint, "mesh": mesh, "at": at, "size": size, "colour": colour, "turn": list(turn)}
    if role:
        p["role"] = role
    if style:
        p["style"] = style
    return p


def hero():
    joints = [
        J("hips", None, [0, 960, 0]),
        J("chest", "hips", [0, 120, 0]),
        J("head", "chest", [0, 430, 0]),
        J("r_shoulder", "chest", [215, 340, 0]),
        J("r_elbow", "r_shoulder", [0, -300, 0]),
        J("tool", "r_elbow", [0, -290, 0]),
        J("l_shoulder", "chest", [-215, 340, 0]),
        J("l_elbow", "l_shoulder", [0, -300, 0]),
        J("r_hip", "hips", [100, -40, 0]),
        J("r_knee", "r_hip", [0, -440, 0]),
        J("l_hip", "hips", [-100, -40, 0]),
        J("l_knee", "l_hip", [0, -440, 0]),
    ]
    parts = [
        # torso: a black shirt under an open green coat
        P("chest", "cube", [0, 190, 0], [330, 400, 200], "black", "shirt"),
        P("hips", "cube", [0, 40, 0], [300, 160, 190], "black", "shirt"),
        P("chest", "cube", [0, 150, 115], [390, 560, 40], "coat_green", "coat"),
        P("chest", "cube", [-125, 150, -112], [140, 560, 36], "coat_green", "coat", turn=(0, -8, 0)),
        P("chest", "cube", [125, 150, -112], [140, 560, 36], "coat_green", "coat", turn=(0, 8, 0)),
        P("chest", "cube", [-205, 170, 0], [40, 520, 220], "coat_green", "coat"),
        P("chest", "cube", [205, 170, 0], [40, 520, 220], "coat_green", "coat"),
        P("hips", "cube", [0, -60, 112], [380, 300, 36], "coat_green", "coat", turn=(-6, 0, 0)),
        P("chest", "cube", [0, 395, 0], [300, 70, 230], "coat_lining", "collar"),
        # head
        P("head", "cyl", [0, -40, 0], [110, 90, 110], "skin"),
        P("head", "sphere", [0, 90, 0], [210, 240, 220], "skin"),
        P("head", "blob", [0, 170, 20], [230, 110, 240], "hair"),
        # arms: green sleeves, bare hands
        P("r_shoulder", "cyl", [0, -150, 0], [120, 310, 120], "coat_green", "coat"),
        P("r_elbow", "cyl", [0, -130, 0], [100, 270, 100], "coat_green", "coat"),
        P("r_elbow", "sphere", [0, -285, 0], [95, 95, 95], "skin"),
        P("l_shoulder", "cyl", [0, -150, 0], [120, 310, 120], "coat_green", "coat"),
        P("l_elbow", "cyl", [0, -130, 0], [100, 270, 100], "coat_green", "coat"),
        P("l_elbow", "sphere", [0, -285, 0], [95, 95, 95], "skin"),
        # legs: corduroy trousers, white wales with brown between, cuffed
        P("r_hip", "cyl", [0, -220, 0], [155, 450, 155], "cord_white", "trousers", "stripes"),
        P("r_knee", "cyl", [0, -200, 0], [138, 400, 138], "cord_white", "trousers", "stripes"),
        P("r_knee", "cyl", [0, -385, 0], [160, 70, 160], "cord_brown", "cuff"),
        P("r_knee", "cube", [0, -450, -45], [115, 70, 250], "shoe"),
        P("l_hip", "cyl", [0, -220, 0], [155, 450, 155], "cord_white", "trousers", "stripes"),
        P("l_knee", "cyl", [0, -200, 0], [138, 400, 138], "cord_white", "trousers", "stripes"),
        P("l_knee", "cyl", [0, -385, 0], [160, 70, 160], "cord_brown", "cuff"),
        P("l_knee", "cube", [0, -450, -45], [115, 70, 250], "shoe"),
        # the utility tool: a haft held forward, a blade on one side, a pick
        # on the other, and a glowing edge (cues 33-37)
        P("tool", "cyl", [0, -200, 0], [38, 520, 38], "tool_grey", "haft"),
        P("tool", "wedge", [0, -430, -95], [36, 200, 170], "metal", "blade", turn=(0, 0, 0)),
        P("tool", "cube", [0, -430, -182], [16, 200, 14], "glow_cyan", "tool_edge", "glow"),
        P("tool", "cone", [0, -430, 75], [40, 150, 40], "metal", "pick", turn=(90, 0, 0)),
    ]
    return {"joints": joints, "parts": parts}


def dog():
    joints = [
        J("hips", None, [0, 640, 160]),
        J("chest", "hips", [0, 40, -360]),
        J("neck", "chest", [0, 110, -170]),
        J("head", "neck", [0, 270, -110]),
        J("jaw", "head", [0, -60, -60]),
        J("fl_hip", "chest", [130, -60, -40]),
        J("fl_knee", "fl_hip", [0, -340, 0]),
        J("fr_hip", "chest", [-130, -60, -40]),
        J("fr_knee", "fr_hip", [0, -340, 0]),
        J("bl_hip", "hips", [130, -40, 40]),
        J("bl_knee", "bl_hip", [0, -340, 0]),
        J("br_hip", "hips", [-130, -40, 40]),
        J("br_knee", "br_hip", [0, -340, 0]),
        J("tail", "hips", [0, 60, 200]),
    ]
    parts = [
        P("hips", "facet", [0, 0, 0], [300, 260, 420], "dog_magenta", "body"),
        P("chest", "facet", [0, 10, 0], [330, 310, 380], "dog_magenta", "body"),
        P("chest", "facet", [0, -90, 20], [240, 140, 300], "dog_belly", "body"),
        P("neck", "facetcyl", [0, 120, -50], [95, 300, 95], "dog_magenta", "body", turn=(-25, 0, 0)),
        P("head", "facet", [0, 0, -80], [190, 170, 290], "dog_magenta", "head"),
        P("jaw", "wedge", [0, -20, -110], [150, 60, 230], "dog_belly", "jaw"),
        P("head", "sphere", [60, 40, -170], [45, 45, 45], "eye_glow", "eye", "glow"),
        P("head", "sphere", [-60, 40, -170], [45, 45, 45], "eye_glow", "eye", "glow"),
        # fronds along the back and on the head: the plant-like bent
        P("head", "facetcone", [70, 120, 20], [60, 220, 60], "leaf_lime", "frond", turn=(-30, 0, -25)),
        P("head", "facetcone", [-70, 120, 20], [60, 220, 60], "leaf_lime", "frond", turn=(-30, 0, 25)),
        P("chest", "facetcone", [0, 190, 40], [90, 260, 90], "leaf_teal", "frond", turn=(-35, 0, 0)),
        P("hips", "facetcone", [0, 170, -60], [80, 230, 80], "leaf_teal", "frond", turn=(-35, 0, 0)),
        P("hips", "facetcone", [0, 150, 120], [70, 200, 70], "leaf_lime", "frond", turn=(-40, 0, 0)),
        P("tail", "facetcone", [0, 40, 160], [70, 380, 70], "leaf_lime", "tail", turn=(-70, 0, 0)),
    ]
    for side in ("fl", "fr", "bl", "br"):
        parts += [
            P(f"{side}_hip", "facetcyl", [0, -170, 0], [62, 340, 62], "dog_magenta", "leg"),
            P(f"{side}_knee", "facetcone", [0, -150, 0], [56, 300, 56], "leaf_teal", "leg", turn=(180, 0, 0)),
            P(f"{side}_knee", "facet", [0, -300, -20], [80, 50, 110], "leaf_lime", "foot"),
        ]
    return {"joints": joints, "parts": parts}


def brute():
    """T10: a cube on a skid, no legs; long arms with block fists that hang
    near the floor. It slides rather than walks."""
    joints = [
        J("hips", None, [0, 150, 0]),
        J("chest", "hips", [0, 350, 0]),
        J("head", "chest", [0, 850, 0]),
        J("r_shoulder", "chest", [520, 700, 0]),
        J("r_elbow", "r_shoulder", [0, -400, 0]),
        J("l_shoulder", "chest", [-520, 700, 0]),
        J("l_elbow", "l_shoulder", [0, -400, 0]),
    ]
    parts = [
        # the skid it slides on, and the block body over it
        P("hips", "cube", [0, 0, 0], [760, 140, 760], "brute_dark", "skid"),
        P("hips", "cube", [0, 40, 0], [800, 30, 800], "brute_seam", "skid", "glow"),
        P("chest", "cube", [0, 420, 0], [900, 880, 800], "brute_slate", "body"),
        P("chest", "cube", [0, 420, -402], [700, 40, 10], "brute_seam", "seam", "glow"),
        P("chest", "cube", [0, 200, -402], [500, 30, 10], "brute_seam", "seam", "glow"),
        P("chest", "cube", [0, 870, 0], [760, 40, 660], "brute_dark", "body"),
        P("chest", "facetcone", [240, 930, 120], [90, 200, 90], "brute_moss", "frond", turn=(-20, 0, -20)),
        P("chest", "facetcone", [-200, 930, 160], [70, 160, 70], "brute_moss", "frond", turn=(-25, 0, 25)),
        # a small block head sunk into the top, two eyes in a slot
        P("head", "cube", [0, 140, -60], [440, 340, 420], "brute_slate", "head"),
        P("head", "cube", [0, 170, -272], [300, 70, 10], "brute_dark", "visor"),
        P("head", "sphere", [90, 170, -278], [60, 60, 30], "eye_glow", "eye", "glow"),
        P("head", "sphere", [-90, 170, -278], [60, 60, 30], "eye_glow", "eye", "glow"),
    ]
    for side, sx in (("r", 1), ("l", -1)):
        parts += [
            P(f"{side}_shoulder", "cube", [0, 0, 0], [300, 300, 300], "brute_dark", "shoulder"),
            P(f"{side}_shoulder", "cube", [0, -200, 0], [220, 400, 220], "brute_slate", "arm"),
            P(f"{side}_elbow", "cube", [0, -175, 0], [240, 350, 240], "brute_slate", "arm"),
            P(f"{side}_elbow", "cube", [0, -440, 0], [400, 400, 400], "brute_dark", "fist"),
            P(f"{side}_elbow", "cube", [0, -440, -202], [260, 60, 10], "brute_seam", "knuckle", "glow"),
        ]
    return {"joints": joints, "parts": parts}


def stalker():
    """T11: a tall thin biped on bent legs, a long neck and a narrow head,
    the right forearm ending in a long blade."""
    joints = [
        J("hips", None, [0, 1060, 0]),
        J("chest", "hips", [0, 150, 0]),
        J("neck", "chest", [0, 520, -60]),
        J("head", "neck", [0, 260, -40]),
        J("r_shoulder", "chest", [210, 460, 0]),
        J("r_elbow", "r_shoulder", [0, -430, 0]),
        J("l_shoulder", "chest", [-210, 460, 0]),
        J("l_elbow", "l_shoulder", [0, -430, 0]),
        J("r_hip", "hips", [130, -40, 0]),
        J("r_knee", "r_hip", [0, -520, 0]),
        J("r_ankle", "r_knee", [0, -520, 0]),
        J("l_hip", "hips", [-130, -40, 0]),
        J("l_knee", "l_hip", [0, -520, 0]),
        J("l_ankle", "l_knee", [0, -520, 0]),
    ]
    parts = [
        P("hips", "facet", [0, 0, 0], [280, 180, 200], "stalker_plate", "body"),
        P("chest", "facetcyl", [0, 220, 0], [190, 440, 170], "stalker_skin", "body"),
        P("chest", "facet", [0, 400, 10], [400, 160, 220], "stalker_plate", "body"),
        P("chest", "facet", [0, 200, -70], [200, 260, 60], "stalker_plate", "body"),
        P("neck", "facetcyl", [0, 130, 0], [80, 280, 80], "stalker_skin", "body", turn=(-15, 0, 0)),
        # the head: long and narrow, swept back, with two large eyes
        P("head", "facet", [0, 60, 20], [180, 200, 420], "stalker_skin", "head", turn=(-20, 0, 0)),
        P("head", "facetcone", [0, 160, 220], [120, 300, 120], "stalker_plate", "crest", turn=(-70, 0, 0)),
        P("head", "sphere", [62, 60, -150], [70, 50, 70], "eye_glow", "eye", "glow"),
        P("head", "sphere", [-62, 60, -150], [70, 50, 70], "eye_glow", "eye", "glow"),
        # arms: thin, the left with a three-claw hand, the right a blade
        P("r_shoulder", "facetcyl", [0, -215, 0], [80, 430, 80], "stalker_skin", "arm"),
        P("r_elbow", "facetcyl", [0, -180, 0], [70, 360, 70], "stalker_plate", "arm"),
        P("r_elbow", "wedge", [0, -720, -40], [30, 760, 150], "stalker_blade", "blade"),
        P("r_elbow", "cube", [0, -720, -118], [14, 740, 10], "stalker_edge", "blade_edge", "glow"),
        P("l_shoulder", "facetcyl", [0, -215, 0], [80, 430, 80], "stalker_skin", "arm"),
        P("l_elbow", "facetcyl", [0, -200, 0], [70, 400, 70], "stalker_plate", "arm"),
        P("l_elbow", "facetcone", [0, -470, 0], [80, 180, 80], "stalker_skin", "claw", turn=(180, 0, 0)),
    ]
    for side in ("r", "l"):
        parts += [
            P(f"{side}_hip", "facetcyl", [0, -260, 0], [100, 520, 100], "stalker_skin", "leg"),
            P(f"{side}_knee", "facetcyl", [0, -260, 0], [80, 520, 80], "stalker_plate", "leg"),
            P(f"{side}_ankle", "facet", [0, -20, -80], [110, 60, 260], "stalker_plate", "foot"),
        ]
    return {"joints": joints, "parts": parts}


def beast():
    """T31: a hunched beast on two bent legs with four arms, each ending in a
    long claw: a big upper pair from the top of the chest and a smaller
    lower pair below them. Four glowing eyes and bone plates down its back."""
    joints = [
        J("hips", None, [0, 1000, 0]),
        J("chest", "hips", [0, 150, 0]),
        J("neck", "chest", [0, 640, -120]),
        J("head", "neck", [0, 160, -120]),
        J("ur_shoulder", "chest", [400, 560, 0]),
        J("ur_elbow", "ur_shoulder", [0, -480, 0]),
        J("ul_shoulder", "chest", [-400, 560, 0]),
        J("ul_elbow", "ul_shoulder", [0, -480, 0]),
        J("lr_shoulder", "chest", [330, 250, -40]),
        J("lr_elbow", "lr_shoulder", [0, -400, 0]),
        J("ll_shoulder", "chest", [-330, 250, -40]),
        J("ll_elbow", "ll_shoulder", [0, -400, 0]),
        J("r_hip", "hips", [190, -40, 0]),
        J("r_knee", "r_hip", [0, -480, 0]),
        J("r_ankle", "r_knee", [0, -480, 0]),
        J("l_hip", "hips", [-190, -40, 0]),
        J("l_knee", "l_hip", [0, -480, 0]),
        J("l_ankle", "l_knee", [0, -480, 0]),
    ]
    parts = [
        P("hips", "facet", [0, 0, 0], [460, 260, 380], "beast_hide", "body"),
        P("chest", "facet", [0, 330, 0], [680, 660, 480], "beast_hide", "body"),
        P("chest", "facet", [0, 200, -230], [400, 380, 60], "beast_dark", "body"),
        P("chest", "facet", [0, 440, 170], [580, 480, 120], "beast_plate", "plate"),
        P("chest", "facetcone", [0, 640, 200], [110, 260, 110], "beast_plate", "spine", turn=(-60, 0, 0)),
        P("chest", "facetcone", [0, 470, 260], [100, 230, 100], "beast_plate", "spine", turn=(-70, 0, 0)),
        P("hips", "facetcone", [0, 120, 200], [90, 200, 90], "beast_plate", "spine", turn=(-75, 0, 0)),
        P("neck", "facetcyl", [0, 70, -30], [170, 200, 170], "beast_hide", "body", turn=(-30, 0, 0)),
        # the head: low and wide, a bone crest, two mandibles, four eyes
        P("head", "facet", [0, 0, -110], [330, 240, 360], "beast_hide", "head"),
        P("head", "facetcone", [0, 130, 60], [140, 260, 140], "beast_plate", "crest", turn=(-65, 0, 0)),
        P("head", "wedge", [90, -90, -260], [40, 70, 200], "beast_plate", "mandible", turn=(0, 15, 0)),
        P("head", "wedge", [-90, -90, -260], [40, 70, 200], "beast_plate", "mandible", turn=(0, -15, 0)),
    ]
    for x, y in ((80, 50), (-80, 50), (120, -10), (-120, -10)):
        parts.append(P("head", "sphere", [x, y, -280], [50, 44, 40], "beast_edge", "eye", "glow"))
    for side in ("r", "l"):
        # the upper arm: a plate on the shoulder, a long forearm and claw
        parts += [
            P(f"u{side}_shoulder", "facet", [0, 20, 0], [260, 220, 260], "beast_plate", "pauldron"),
            P(f"u{side}_shoulder", "facetcyl", [0, -240, 0], [140, 480, 140], "beast_hide", "arm"),
            P(f"u{side}_elbow", "facetcyl", [0, -200, 0], [115, 400, 115], "beast_dark", "arm"),
            P(f"u{side}_elbow", "wedge", [0, -590, -40], [32, 420, 150], "beast_claw", "claw"),
            P(f"u{side}_elbow", "cube", [0, -590, -118], [12, 400, 10], "beast_edge", "claw_edge", "glow"),
            # the lower arm: smaller, the same build
            P(f"l{side}_shoulder", "facetcyl", [0, -200, 0], [115, 400, 115], "beast_hide", "arm"),
            P(f"l{side}_elbow", "facetcyl", [0, -180, 0], [95, 360, 95], "beast_dark", "arm"),
            P(f"l{side}_elbow", "wedge", [0, -510, -30], [28, 340, 120], "beast_claw", "claw"),
            P(f"l{side}_elbow", "cube", [0, -510, -92], [10, 320, 10], "beast_edge", "claw_edge", "glow"),
            # the legs: thick thighs, thin shins, a three-toed foot
            P(f"{side}_hip", "facetcyl", [0, -240, 0], [170, 480, 170], "beast_hide", "leg"),
            P(f"{side}_knee", "facetcyl", [0, -240, 0], [120, 480, 120], "beast_dark", "leg"),
            P(f"{side}_ankle", "facet", [0, -30, -90], [200, 70, 300], "beast_plate", "foot"),
        ]
    return {"joints": joints, "parts": parts}


def keeper():
    """T33: the keeper, on the beast's skeleton (so it shares the beast's
    joints, not its look): a long robe flaring to the floor, a mantle, a
    white mask with two slits and a gold halo behind it, and four thin
    arms, each with a long straight blade edged in light."""
    joints = beast()["joints"]
    parts = [
        P("hips", "cone", [0, -430, 0], [760, 920, 700], "keeper_robe", "robe"),
        P("hips", "cyl", [0, -870, 0], [780, 40, 720], "keeper_gold", "hem", "glow"),
        P("chest", "facet", [0, 330, 0], [540, 680, 400], "keeper_robe", "body"),
        P("chest", "facet", [0, 600, 0], [820, 160, 460], "keeper_dark", "mantle"),
        P("chest", "cube", [0, 330, -205], [60, 560, 10], "keeper_gold", "seam", "glow"),
        P("neck", "facetcyl", [0, 80, -20], [140, 200, 140], "keeper_dark", "body"),
        P("head", "sphere", [0, 20, -90], [300, 360, 280], "keeper_mask", "mask"),
        P("head", "cube", [70, 60, -228], [70, 20, 10], "keeper_dark", "slit"),
        P("head", "cube", [-70, 60, -228], [70, 20, 10], "keeper_dark", "slit"),
        P("head", "cyl", [0, 60, 120], [620, 24, 620], "keeper_gold", "halo", "glow", turn=(90, 0, 0)),
    ]
    for side in ("r", "l"):
        for tier, w, blade in (("u", 1.0, 640), ("l", 0.85, 540)):
            parts += [
                P(f"{tier}{side}_shoulder", "facetcyl", [0, -200, 0], [int(100 * w), 400, int(100 * w)], "keeper_robe", "arm"),
                P(f"{tier}{side}_elbow", "facetcyl", [0, -180, 0], [int(80 * w), 360, int(80 * w)], "keeper_dark", "arm"),
                P(f"{tier}{side}_elbow", "wedge", [0, -380 - blade // 2, -20], [20, blade, 90], "keeper_steel", "blade"),
                P(f"{tier}{side}_elbow", "cube", [0, -380 - blade // 2, -66], [8, blade - 40, 8], "keeper_glow", "blade_edge", "glow"),
            ]
        parts += [
            P(f"{side}_hip", "facetcyl", [0, -240, 0], [130, 480, 130], "keeper_dark", "leg"),
            P(f"{side}_knee", "facetcyl", [0, -240, 0], [100, 480, 100], "keeper_dark", "leg"),
            P(f"{side}_ankle", "facet", [0, -30, -80], [160, 60, 260], "keeper_dark", "foot"),
        ]
    return {"joints": joints, "parts": parts}


def fish():
    """T44: the burrower, a sand fish that swims under the ground and leaps
    out at you: a long faceted body in two halves, a blunt head with a
    hinged jaw of teeth, a split tail on two joints, side fins and a tall
    dorsal fin like a keel. No legs: it rests on its belly."""
    joints = [
        J("hips", None, [0, 420, 120]),
        J("chest", "hips", [0, 0, -330]),
        J("head", "chest", [0, 20, -300]),
        J("jaw", "head", [0, -70, -60]),
        J("tail", "hips", [0, 10, 300]),
        J("tail_tip", "tail", [0, 0, 300]),
        J("fin_l", "chest", [190, -80, 40]),
        J("fin_r", "chest", [-190, -80, 40]),
        J("dorsal", "hips", [0, 210, -60]),
    ]
    parts = [
        P("hips", "facet", [0, 0, 0], [380, 360, 460], "fish_sand", "body"),
        P("chest", "facet", [0, 10, 0], [420, 420, 420], "fish_sand", "body"),
        P("chest", "facet", [0, -140, 10], [300, 130, 360], "fish_belly", "body"),
        P("head", "facet", [0, 0, -90], [340, 300, 300], "fish_sand", "head"),
        P("head", "facet", [0, -40, -230], [260, 160, 120], "fish_belly", "head"),
        P("jaw", "wedge", [0, -30, -130], [280, 90, 300], "fish_belly", "jaw"),
        P("jaw", "facetcone", [90, 40, -230], [36, 90, 36], "cord_white", "tooth"),
        P("jaw", "facetcone", [-90, 40, -230], [36, 90, 36], "cord_white", "tooth"),
        P("jaw", "facetcone", [0, 40, -270], [36, 90, 36], "cord_white", "tooth"),
        P("head", "sphere", [150, 50, -150], [55, 55, 55], "eye_glow", "eye", "glow"),
        P("head", "sphere", [-150, 50, -150], [55, 55, 55], "eye_glow", "eye", "glow"),
        P("tail", "facetcyl", [0, 0, 140], [220, 300, 220], "fish_sand", "tail", turn=(90, 0, 0)),
        P("tail_tip", "facetcone", [0, 150, 90], [70, 380, 120], "fish_fin", "tail", turn=(-35, 0, 0)),
        P("tail_tip", "facetcone", [0, -130, 90], [70, 340, 120], "fish_fin", "tail", turn=(-145, 0, 0)),
        P("fin_l", "facetcone", [90, 0, 60], [60, 300, 200], "fish_fin", "fin", turn=(0, 0, -70)),
        P("fin_r", "facetcone", [-90, 0, 60], [60, 300, 200], "fish_fin", "fin", turn=(0, 0, 70)),
        P("dorsal", "facetcone", [0, 160, 40], [70, 380, 300], "fish_fin", "fin", turn=(-20, 0, 0)),
        # the ridge of sand-crusted plates along its back
        P("hips", "facet", [0, 190, 120], [120, 70, 200], "fish_plate", "body"),
        P("chest", "facet", [0, 220, 60], [140, 80, 220], "fish_plate", "body"),
    ]
    return {"joints": joints, "parts": parts}


def drifter():
    """T60: the drifter, a long-limbed flier: a narrow body, a long snouted
    head with a hinged jaw, two arms that each fold at an elbow into a long
    hand of spars, the rose skin stretched from the spars to the body and the
    legs, thin hanging legs and a whip tail. It hovers: its origin is the
    point under it, and the body hangs half a metre above."""
    joints = [
        J("hips", None, [0, 500, 0]),
        J("chest", "hips", [0, 30, -280]),
        J("neck", "chest", [0, 60, -200]),
        J("head", "neck", [0, 60, -150]),
        J("jaw", "head", [0, -50, -60]),
        J("l_arm", "chest", [150, 40, 0]),
        J("l_fore", "l_arm", [560, 0, 0]),
        J("r_arm", "chest", [-150, 40, 0]),
        J("r_fore", "r_arm", [-560, 0, 0]),
        J("l_leg", "hips", [110, -40, 60]),
        J("l_shin", "l_leg", [0, -320, 0]),
        J("r_leg", "hips", [-110, -40, 60]),
        J("r_shin", "r_leg", [0, -320, 0]),
        J("tail", "hips", [0, 0, 220]),
        J("tail_tip", "tail", [0, 0, 380]),
    ]
    parts = [
        P("hips", "facet", [0, 0, 0], [240, 200, 380], "drifter_skin", "body"),
        P("chest", "facet", [0, 10, 0], [280, 230, 360], "drifter_skin", "body"),
        P("chest", "facet", [0, -80, 0], [180, 90, 300], "drifter_web", "body"),
        P("neck", "facetcyl", [0, 30, -80], [90, 220, 90], "drifter_skin", "body", turn=(-70, 0, 0)),
        P("head", "facet", [0, 0, -100], [170, 150, 280], "drifter_skin", "head"),
        P("head", "facetcone", [0, 10, -300], [90, 260, 90], "drifter_skin", "snout", turn=(-90, 0, 0)),
        P("jaw", "wedge", [0, -10, -170], [110, 50, 300], "drifter_web", "jaw"),
        P("head", "facetcone", [60, 90, 40], [40, 220, 40], "drifter_bone", "horn", turn=(-50, 0, -20)),
        P("head", "facetcone", [-60, 90, 40], [40, 220, 40], "drifter_bone", "horn", turn=(-50, 0, 20)),
        P("head", "sphere", [70, 40, -150], [40, 40, 40], "drifter_glow", "eye", "glow"),
        P("head", "sphere", [-70, 40, -150], [40, 40, 40], "drifter_glow", "eye", "glow"),
        P("tail", "facetcyl", [0, 0, 190], [50, 380, 50], "drifter_skin", "tail", turn=(90, 0, 0)),
        P("tail_tip", "facetcone", [0, 0, 200], [40, 420, 40], "drifter_bone", "tail", turn=(90, 0, 0)),
        P("tail_tip", "facet", [0, 0, 400], [160, 20, 140], "drifter_web", "tail"),
    ]
    for side, sx in (("l", 1), ("r", -1)):
        parts += [
            # the arm and its long hand of three spars
            P(f"{side}_arm", "facetcyl", [sx * 280, 0, 0], [60, 560, 60], "drifter_skin", "arm", turn=(0, 0, 90)),
            P(f"{side}_fore", "facetcyl", [sx * 360, 0, 0], [44, 720, 44], "drifter_bone", "spar", turn=(0, 0, 90)),
            P(f"{side}_fore", "facetcyl", [sx * 320, 0, 220], [30, 700, 30], "drifter_bone", "spar", turn=(0, sx * 35, 90)),
            P(f"{side}_fore", "facetcyl", [sx * 220, 0, 380], [26, 560, 26], "drifter_bone", "spar", turn=(0, sx * 70, 90)),
            P(f"{side}_fore", "sphere", [sx * 720, 0, 0], [50, 50, 50], "drifter_glow", "claw", "glow"),
            # the skin: from the hand's spars back to the arm and the body
            P(f"{side}_arm", "cube", [sx * 280, 0, 200], [560, 16, 420], "drifter_web", "web"),
            P(f"{side}_fore", "cube", [sx * 330, 0, 230], [620, 14, 480], "drifter_web", "web", turn=(0, sx * 20, 0)),
            P(f"{side}_leg", "facetcyl", [0, -160, 0], [44, 320, 44], "drifter_skin", "leg"),
            P(f"{side}_shin", "facetcone", [0, -140, 0], [40, 280, 40], "drifter_bone", "leg", turn=(180, 0, 0)),
            P(f"{side}_shin", "facet", [0, -290, -40], [70, 40, 110], "drifter_bone", "foot"),
        ]
    return {"joints": joints, "parts": parts}


def hush():
    """T60: the hush, a slow bright bulb: a glowing bulb half sheathed in
    green, a stem rising to a crown of four petals that open and close, and
    three root feet it shuffles on. It has no mouth and no claw."""
    joints = [
        J("hips", None, [0, 260, 0]),
        J("chest", "hips", [0, 520, 0]),
        J("head", "chest", [0, 360, 0]),
        J("p1", "head", [0, 0, -120]),
        J("p2", "head", [120, 0, 0]),
        J("p3", "head", [0, 0, 120]),
        J("p4", "head", [-120, 0, 0]),
        J("f1", "hips", [0, 0, -200]),
        J("f2", "hips", [170, 0, 110]),
        J("f3", "hips", [-170, 0, 110]),
    ]
    parts = [
        P("chest", "sphere", [0, -40, 0], [760, 820, 760], "hush_bulb", "bulb", "glow"),
        P("chest", "facet", [0, -300, 0], [800, 380, 800], "hush_sheath", "sheath"),
        P("chest", "facetcone", [0, 340, 0], [140, 300, 140], "hush_sheath", "stem"),
        P("head", "sphere", [0, 30, 0], [200, 160, 200], "hush_bulb", "bud", "glow"),
        P("hips", "facet", [0, 0, 0], [420, 160, 420], "hush_root", "base"),
    ]
    for k, (x, z) in enumerate(((0, -1), (1, 0), (0, 1), (-1, 0))):
        parts.append(P(f"p{k + 1}", "facetcone", [x * 160, 120, z * 160], [70, 380, 200], "hush_petal", "petal",
                       turn=(z * 45, 0, -x * 45)))
    for k in range(3):
        parts.append(P(f"f{k + 1}", "facetcone", [0, -120, 0], [90, 260, 90], "hush_root", "root", turn=(180, 0, 0)))
    return {"joints": joints, "parts": parts}


def mother():
    """T60: the swarm's mother, on the beast's skeleton (it plays the
    Light Keeper's chain of strikes and the burrower's dig): a vast, old,
    hunched body in mottled clay grey, lichen down its back, a ridge of
    yellowed bone plates, a heavy head with a crown of horns and six ember
    eyes, ember seams across the chest, and four arms ending in old claws."""
    m = beast()
    joints = m["joints"]
    parts = [
        P("hips", "facet", [0, 0, 0], [520, 300, 440], "mother_hide", "body"),
        P("chest", "facet", [0, 330, 0], [760, 700, 560], "mother_hide", "body"),
        P("chest", "facet", [0, 160, -250], [460, 420, 80], "mother_dark", "body"),
        P("chest", "cube", [120, 260, -292], [30, 300, 10], "mother_glow", "seam", "glow"),
        P("chest", "cube", [-110, 300, -292], [30, 240, 10], "mother_glow", "seam", "glow"),
        P("chest", "facet", [0, 470, 190], [640, 520, 160], "mother_plate", "plate"),
        P("chest", "facet", [160, 560, 120], [260, 200, 260], "mother_lichen", "lichen"),
        P("hips", "facet", [-120, 120, 150], [240, 140, 220], "mother_lichen", "lichen"),
        P("neck", "facetcyl", [0, 70, -30], [210, 220, 210], "mother_hide", "body", turn=(-30, 0, 0)),
        P("head", "facet", [0, 0, -120], [400, 300, 420], "mother_hide", "head"),
        P("head", "wedge", [0, -110, -260], [300, 90, 260], "mother_dark", "jaw"),
    ]
    for k in range(5):
        parts.append(P("chest", "facetcone", [0, 680 - 60 * k, 260 - 30 * k], [130 - 10 * k, 300, 130 - 10 * k],
                       "mother_plate", "spine", turn=(-60 - 4 * k, 0, 0)))
    for sx in (1, -1):
        parts.append(P("head", "facetcone", [sx * 160, 140, 40], [80, 380, 80], "mother_plate", "horn",
                       turn=(-55, 0, -sx * 30)))
        parts.append(P("head", "facetcone", [sx * 90, 170, 90], [60, 260, 60], "mother_plate", "horn",
                       turn=(-70, 0, -sx * 15)))
    for x, y in ((80, 60), (-80, 60), (150, 10), (-150, 10), (60, -30), (-60, -30)):
        parts.append(P("head", "sphere", [x, y, -320], [46, 40, 36], "mother_glow", "eye", "glow"))
    for side in ("r", "l"):
        parts += [
            P(f"u{side}_shoulder", "facet", [0, 30, 0], [300, 260, 300], "mother_plate", "pauldron"),
            P(f"u{side}_shoulder", "facetcyl", [0, -240, 0], [170, 480, 170], "mother_hide", "arm"),
            P(f"u{side}_elbow", "facetcyl", [0, -200, 0], [140, 400, 140], "mother_dark", "arm"),
            P(f"u{side}_elbow", "wedge", [0, -600, -40], [40, 440, 170], "mother_plate", "claw"),
            P(f"l{side}_shoulder", "facetcyl", [0, -200, 0], [140, 400, 140], "mother_hide", "arm"),
            P(f"l{side}_elbow", "facetcyl", [0, -180, 0], [115, 360, 115], "mother_dark", "arm"),
            P(f"l{side}_elbow", "wedge", [0, -520, -30], [34, 360, 140], "mother_plate", "claw"),
            P(f"{side}_hip", "facetcyl", [0, -240, 0], [210, 480, 210], "mother_hide", "leg"),
            P(f"{side}_knee", "facetcyl", [0, -240, 0], [150, 480, 150], "mother_dark", "leg"),
            P(f"{side}_ankle", "facet", [0, -30, -90], [240, 80, 340], "mother_plate", "foot"),
        ]
    return {"joints": joints, "parts": parts}


def main():
    import skins  # T51: the skins and the weapons
    out = {"colours": {**COLOURS, **skins.COLOURS},
           "models": {"hero": hero(), "dog": dog(), "brute": brute(), "stalker": stalker(), "beast": beast(),
                      "keeper": keeper(), "fish": fish(),
                      "drifter": drifter(), "hush": hush(), "mother": mother(), **skins.skins(), "weapon_staff": skins.staff()}}
    path = Path(__file__).resolve().parents[1] / "data" / "models.json"
    path.write_text(json.dumps(out, indent=1) + "\n")
    print(f"wrote {path}")


if __name__ == "__main__":
    main()
