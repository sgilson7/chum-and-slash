"""T51 (CS-Q42): the hero's skins, one for each of five endings, and the
weapons the hero can hold besides the tool (T45, CS-Q44: Tamsin's staff
first). tools/models.py writes them into data/models.json as models named
"hero_<skin>" (the hero's twelve joints, so every clip plays on them) and
"weapon_<name>" (one joint, "tool", whose parts take the place of the
tool's). Drawn first as mockups in the journal (drafts/t46/heroes.py, T49,
T50), where drafts/t46/overlap.py counts their crossings.
"""
import models

COLOURS = {
    # trawlerman
    "slicker": [232, 178, 38], "slicker_dark": [176, 128, 22], "rubber": [38, 42, 48], "beard_red": [150, 70, 34],
    "knit_navy": [36, 48, 82],
    # doorman
    "coat_char": [92, 94, 104], "coat_char_dark": [56, 58, 66], "turtle_red": [168, 36, 46], "shades": [12, 12, 16],
    "trouser_dark": [30, 30, 36], "shoe_shine": [20, 18, 20],
    # strongman
    "vest_red": [176, 40, 36], "vest_dark": [112, 24, 24], "fur": [214, 196, 160], "belt_gold": [226, 180, 60],
    "tape": [236, 232, 222], "tights": [26, 30, 60],
    # scrap knight
    "plate_rust": [150, 82, 48], "plate_steel": [120, 128, 136], "plate_dark": [64, 66, 72], "rivet": [210, 200, 170],
    "visor_glow": [255, 170, 60], "chain": [92, 96, 102],
    # diver
    "canvas": [196, 176, 132], "canvas_dark": [142, 124, 88], "brass": [206, 152, 52], "brass_dark": [140, 98, 30],
    "port_glow": [120, 230, 255], "lead": [70, 72, 78],
    # T78: the raccoon
    "rac_fur": [126, 126, 132], "rac_dark": [50, 48, 54], "rac_pale": [196, 192, 184], "rac_mask": [22, 20, 24],
    "rac_eye": [236, 232, 214],
    # Tamsin's staff
    "staff_wood": [150, 104, 60], "staff_wrap": [40, 150, 140], "staff_cap": [110, 170, 80],
}


def P(joint, mesh, at, size, colour, role="", style="", turn=(0, 0, 0)):
    p = {"joint": joint, "mesh": mesh, "at": list(at), "size": list(size), "colour": colour, "turn": list(turn)}
    if role:
        p["role"] = role
    if style:
        p["style"] = style
    return p


def tool():
    return [p for p in models.hero()["parts"] if p["joint"] == "tool"]


SIDES = (("r", 1), ("l", -1))
UP = (180, 0, 0)  # a taper turned over: wide at the top
CAP = (0, 0, 0)   # a round cap sits on its joint, so it looks the same however the joint turns

# Two builds. "bulky" is round two's bodybuilder; "slim" is the hero's size
# now (arms 120 mm across, thighs 155), with the same rules.
BUILDS = {
    "bulky": {"delt": 300, "arm": 190, "elbow": 190, "fore": 175, "hand": 130, "hip": 196, "thigh": 190,
              "knee": 170, "shin": 160, "boot": 170, "chest": 460, "waist": 280, "depth": 320, "neck": 220},
    "slim": {"delt": 170, "arm": 125, "elbow": 125, "fore": 108, "hand": 100, "hip": 170, "thigh": 158,
             "knee": 145, "shin": 138, "boot": 125, "chest": 400, "waist": 300, "depth": 250, "neck": 150},
}


def build(c, *, build="bulky", sleeves=True, extra=()):
    """The body every theme shares, in its theme's colours `c`. Front is -z.

    The rules that keep parts from cutting through each other as he moves
    (drafts/t46/overlap.py counts what's left):
    - every joint has a round cap centred on it, as wide as the limb, so the
      seam between a limb and its parent is inside the cap at any angle;
    - limbs hang on their joints' own lines: the arms at x = +-215 and the
      legs at +-100, never wider than the gap to their neighbour;
    - below the armpits the torso is narrower than the gap between the
      arms; the broad chest sits higher, where the shoulder caps cover it;
    - the head's parts sit above the neck's joint and the chest's below it;
    - the coat's skirt is two flaps carried by the legs, not one box on the
      pelvis the legs swing through, and it stops above the knee."""
    b = BUILDS[build]
    top = 340 - b["delt"] // 2 + 40  # the chest's broad box starts well inside the shoulder caps
    parts = [
        # the coat's chest: broad and boxy, its sides inside the shoulder caps
        P("chest", "cube", [0, (top + 400) // 2, 0], [b["chest"], 400 - top, b["depth"]], c["coat"], "coat"),
        # below the armpits, narrower than the gap between the arms
        P("chest", "taper", [0, (40 + top) // 2, 0], [b["waist"], top - 40, b["depth"] - 30], c["coat"], "coat", turn=UP),
        # the spine's cap, and the belt above the hips' joints
        P("chest", "sphere", CAP, [b["waist"] + 20, 200, b["depth"] - 20], c["coat"], "coat"),
        P("hips", "cube", [0, 30, 0], [b["waist"] + 10, 140, b["depth"] - 20], c["belt"], "belt"),
        # traps: a ramp from the shoulders to the collar, below the head's joint
        P("chest", "taper", [0, 375, 10], [b["chest"] - 40, 70, b["depth"] - 40], c["coat"], "coat"),
        # what shows at the open front
        P("chest", "cube", [0, 230, -(b["depth"] // 2) - 5], [b["waist"] // 2 + 20, 320, 20], c["under"], "shirt"),
        # neck cap, then a head that sits wholly above it
        P("head", "sphere", CAP, [b["neck"], b["neck"], b["neck"]], "skin"),
        P("head", "sphere", [0, 140, -5], [225, 255, 235] if build == "bulky" else [215, 245, 225], "skin"),
        P("head", "cube", [0, 75, -45], [170, 80, 130] if build == "bulky" else [140, 70, 120], "skin"),
    ]
    for s, x in SIDES:
        arm = c["sleeve"] if sleeves else "skin"
        role = "coat" if sleeves else ""
        parts += [
            P(f"{s}_shoulder", "sphere", CAP, [b["delt"]] * 3, c["shoulder"], role),
            P(f"{s}_shoulder", "taper", [0, -165, 0], [b["arm"], 250, b["arm"]], arm, role, turn=UP),
            P(f"{s}_elbow", "sphere", CAP, [b["elbow"]] * 3, arm, role),
            P(f"{s}_elbow", "taper", [0, -125, 0], [b["fore"], 180, b["fore"] - 5], c["forearm"], turn=UP),
            P(f"{s}_elbow", "cube", [0, -285, 0], [b["hand"], b["hand"] - 10, b["hand"]], c["hand"], "hand"),
            P(f"{s}_hip", "sphere", CAP, [b["hip"]] * 3, c["coat"] if c.get("flaps", True) else c["leg"], "coat"),
            P(f"{s}_hip", "taper", [0, -230, 0], [b["thigh"], 380, b["thigh"] + 10], c["leg"], "trousers",
              c.get("leg_style", ""), turn=UP),
            P(f"{s}_knee", "sphere", CAP, [b["knee"]] * 3, c["leg"], "trousers", c.get("leg_style", "")),
            P(f"{s}_knee", "taper", [0, -200, 0], [b["shin"], 330, b["shin"] + 10], c["leg"], "trousers",
              c.get("leg_style", ""), turn=UP),
            P(f"{s}_knee", "cube", [0, -420, -45], [b["boot"], 110, b["boot"] + 120], c["boot"], "shoe"),
        ]
        if c.get("flaps", True):
            # the coat's skirt: a flap on each thigh, from below the belt to above the knee
            h = 315
            parts.append(P(f"{s}_hip", "cube", [0, -45 - h // 2, 10], [196, h, b["thigh"] + 60], c["coat"], "coat"))
    parts += list(extra)
    return parts + tool()


def head_up(parts, dy=40):
    """Theme parts on the head, raised with the head (round two sat it 40 mm lower)."""
    return [dict(p, at=[p["at"][0], p["at"][1] + dy, p["at"][2]]) if p["joint"] == "head" else p for p in parts]


def trawlerman(build="bulky"):
    """Storm slicker: a yellow oilskin, a sou'wester, a red beard, sea boots."""
    c = {"coat": "slicker", "belt": "slicker_dark", "under": "knit_navy", "sleeve": "slicker", "shoulder": "slicker",
         "forearm": "slicker", "hand": "rubber", "leg": "rubber", "boot": "rubber"}
    extra = head_up([
        P("head", "cube", [0, 25, -60], [190, 90, 100], "beard_red", "beard"),
        P("head", "cyl", [0, 190, 0], [230, 90, 230], "slicker", "hat"),
        P("head", "cyl", [0, 150, 40], [330, 24, 360], "slicker_dark", "hat", turn=(-12, 0, 0)),
    ]) + [
        P("chest", "cyl", [0, 385, 0], [300, 50, 260], "knit_navy", "collar"),
        P("chest", "cube", [60, 300, -(BUILDS[build]["depth"] // 2) - 8], [40, 30, 20], "rubber", "toggle"),
        P("chest", "cube", [60, 200, -(BUILDS[build]["depth"] // 2) - 8], [40, 30, 20], "rubber", "toggle"),
    ] + [P(f"{s}_knee", "cyl", [0, -250, 0], [BUILDS[build]["shin"] + 30, 60, BUILDS[build]["shin"] + 40],
           "rubber", "boot_top") for s, _ in SIDES]
    return build_fn(c, build, extra=extra)


def doorman(build="slim"):
    """The doorman: a grey overcoat with padded square shoulders, a red
    roll-neck, a flat-top and dark glasses."""
    c = {"coat": "coat_char", "belt": "coat_char_dark", "under": "turtle_red", "sleeve": "coat_char",
         "shoulder": "coat_char", "forearm": "coat_char", "hand": "skin", "leg": "trouser_dark", "boot": "shoe_shine"}
    d = BUILDS[build]["depth"]
    extra = head_up([
        P("head", "cube", [0, 200, 5], [200, 90, 200], "hair", "hair"),
        P("head", "cube", [0, 110, -105], [190, 45, 20], "shades", "shades"),
    ]) + [
        P("chest", "taper", [0, 395, 0], [170, 40, 160], "turtle_red", "collar", turn=UP),
        P("chest", "wedge", [-80, 300, -(d // 2) - 8], [100, 180, 16], "coat_char_dark", "lapel", turn=(0, 0, 20)),
        P("chest", "wedge", [80, 300, -(d // 2) - 8], [100, 180, 16], "coat_char_dark", "lapel", turn=(0, 0, -20)),
    ] + [P("chest", "cube", [175 * x, 385, 0], [170, 40, d + 20], "coat_char", "pad") for _, x in SIDES]
    return build_fn(c, build, extra=extra)


def strongman(build="bulky"):
    """The strongman: a red vest, sleeves torn off, a fur collar, bare arms
    taped at the wrist, a gold belt, a mohawk."""
    c = {"coat": "vest_red", "belt": "belt_gold", "under": "skin", "sleeve": "skin", "shoulder": "skin",
         "forearm": "skin", "hand": "tape", "leg": "tights", "boot": "vest_dark", "flaps": False}
    d = BUILDS[build]["depth"]
    extra = head_up([
        P("head", "cube", [0, 205, 10], [50, 110, 230], "hair", "hair"),
    ]) + [
        P("chest", "cyl", [0, 372, 0], [430, 76, 320], "fur", "collar"),
        P("hips", "cube", [0, 30, -(d // 2) + 2], [170, 120, 20], "belt_gold", "buckle"),
        P("chest", "cube", [-60, 270, -(d // 2) - 6], [120, 130, 30], "skin", "pec"),
        P("chest", "cube", [60, 270, -(d // 2) - 6], [120, 130, 30], "skin", "pec"),
    ] + [P(f"{s}_elbow", "cyl", [0, -215, 0], [BUILDS[build]["fore"] - 10, 60, BUILDS[build]["fore"] - 10],
           "tape", "wrap") for s, _ in SIDES] \
      + [P(f"{s}_shoulder", "sphere", [0, -175, -50], [150, 170, 130], "skin", "bicep") for s, _ in SIDES]
    return build_fn(c, build, sleeves=False, extra=extra)


def scrap_knight(build="bulky"):
    """The scrap knight: riveted plates, square pauldrons, a bucket helm with
    a glowing slit, plated boots."""
    c = {"coat": "plate_rust", "belt": "plate_dark", "under": "chain", "sleeve": "chain", "shoulder": "plate_steel",
         "forearm": "plate_steel", "hand": "plate_dark", "leg": "chain", "boot": "plate_steel"}
    d = BUILDS[build]["depth"]
    z = -(d // 2) - 8
    extra = [
        P("head", "cube", [0, 150, 0], [250, 250, 250], "plate_steel", "helm"),
        P("head", "cube", [0, 150, -128], [200, 30, 10], "visor_glow", "visor", "glow"),
        P("head", "wedge", [0, 300, 0], [250, 50, 250], "plate_dark", "helm"),
        P("chest", "cube", [0, 250, z], [320, 240, 16], "plate_steel", "breastplate"),
    ] + [P("chest", "cube", [130 * x, 250 + 90 * k, z - 10], [24, 24, 10], "rivet", "rivet") for _, x in SIDES for k in (-1, 1)] \
      + [P("chest", "cube", [200 * x, 395, 0], [240, 50, d + 40], "plate_rust", "pauldron", turn=(0, 0, -12 * x)) for _, x in SIDES] \
      + [P(f"{s}_knee", "cube", [0, -40, -100], [130, 130, 24], "plate_steel", "kneecop") for s, _ in SIDES]
    return build_fn(c, build, extra=extra)


def diver(build="slim"):
    """The diver: a canvas suit, a brass helmet with a glowing port, a brass
    corselet, lead boots and a weight belt."""
    c = {"coat": "canvas", "belt": "lead", "under": "canvas_dark", "sleeve": "canvas", "shoulder": "canvas",
         "forearm": "canvas", "hand": "canvas_dark", "leg": "canvas", "boot": "lead", "flaps": False}
    d = BUILDS[build]["depth"]
    extra = [
        P("head", "sphere", [0, 150, 0], [300, 300, 300], "brass", "helm"),
        P("head", "cyl", [0, 150, -138], [140, 30, 140], "brass_dark", "port", turn=(90, 0, 0)),
        P("head", "cyl", [0, 150, -152], [100, 10, 100], "port_glow", "glass", "glow", turn=(90, 0, 0)),
        P("head", "cyl", [138, 150, 0], [90, 30, 90], "brass_dark", "port", turn=(0, 0, 90)),
        P("head", "cyl", [-138, 150, 0], [90, 30, 90], "brass_dark", "port", turn=(0, 0, 90)),
        P("chest", "taper", [0, 370, 0], [BUILDS[build]["chest"] + 40, 70, d + 60], "brass", "corselet", turn=UP),
        P("chest", "cube", [0, 220, d // 2 + 30], [220, 280, 70], "canvas_dark", "pack"),
    ] + [P(f"{s}_elbow", "cyl", [0, -205, 0], [BUILDS[build]["fore"] + 15, 50, BUILDS[build]["fore"] + 15],
           "brass_dark", "cuff_ring") for s, _ in SIDES]
    return build_fn(c, build, extra=extra)


# the tail's rings: (height, distance behind the back, tilt), down from the
# hips and out, then up at the tip
TAIL = [(-30, 0, 70), (-80, 80, 75), (-125, 165, 82), (-160, 255, 90), (-180, 345, 95), (-185, 435, 102),
        (-180, 525, 110)]


def raccoon(build="bulky"):
    """T78 (CS-Q60 A): a large raccoon on two legs, in grey fur with a pale
    belly, a black mask over the eyes, round ears, a pale snout with a black
    nose, dark paws and a ringed tail carried by the hips. The core draws it
    a third bigger (`scale_pct` 133 in combat.json); it holds the tool."""
    c = {"coat": "rac_fur", "belt": "rac_fur", "under": "rac_pale", "sleeve": "rac_fur", "shoulder": "rac_fur",
         "forearm": "rac_fur", "hand": "rac_dark", "leg": "rac_fur", "boot": "rac_dark", "flaps": False}
    d = BUILDS[build]["depth"]
    extra = head_up([
        # the mask: a black band across the eyes, round at each side
        P("head", "cube", [0, 150, -95], [200, 62, 60], "rac_mask", "mask"),
        P("head", "sphere", [60, 150, -88], [96, 84, 70], "rac_mask", "mask"),
        P("head", "sphere", [-60, 150, -88], [96, 84, 70], "rac_mask", "mask"),
        P("head", "sphere", [46, 156, -126], [30, 30, 20], "rac_eye", "eye", "glow"),
        P("head", "sphere", [-46, 156, -126], [30, 30, 20], "rac_eye", "eye", "glow"),
        # a pale brow over the mask, and pale cheek ruffs
        P("head", "cube", [0, 205, -85], [120, 34, 50], "rac_pale", "brow"),
        P("head", "sphere", [95, 90, -40], [90, 80, 90], "rac_pale", "ruff"),
        P("head", "sphere", [-95, 90, -40], [90, 80, 90], "rac_pale", "ruff"),
        # the snout, pointed forward, and its nose
        P("head", "taper", [0, 105, -150], [110, 120, 90], "rac_pale", "snout", turn=(-90, 0, 0)),
        P("head", "sphere", [0, 110, -205], [44, 38, 38], "rac_mask", "nose"),
        # round ears, dark inside
        P("head", "sphere", [85, 265, 0], [80, 90, 36], "rac_fur", "ear"),
        P("head", "sphere", [-85, 265, 0], [80, 90, 36], "rac_fur", "ear"),
        P("head", "sphere", [85, 262, -14], [48, 56, 12], "rac_dark", "ear"),
        P("head", "sphere", [-85, 262, -14], [48, 56, 12], "rac_dark", "ear"),
    ]) + [
        # the belly's pale patch, wider than the hero's shirt
        P("chest", "sphere", [0, 170, -(d // 2) + 4], [210, 300, 40], "rac_pale", "belly"),
    ] + [
        # the tail: seven rings, grey and black by turns, out behind, down
        # and curling up at the tip
        P("hips", "cyl", [0, y, d // 2 + 30 + z], [150 - 8 * k, 80, 150 - 8 * k],
          "rac_mask" if k % 2 else "rac_fur", "tail", turn=(t, 0, 0))
        for k, (y, z, t) in enumerate(TAIL)
    ] + [P("hips", "sphere", [0, -170, d // 2 + 30 + 610], [100, 100, 100], "rac_mask", "tail")]
    parts = build_fn(c, build, extra=extra)
    # fur where the hero shows skin: the head and neck
    return [dict(p, colour="rac_fur") if p["colour"] == "skin" else p for p in parts]


build_fn = lambda c, b, **k: build(c, build=b, **k)  # noqa: E731


THEMES = [
    ("trawlerman", "The trawlerman", trawlerman),
    ("doorman", "The doorman", doorman),
    ("strongman", "The strongman", strongman),
    ("knight", "The scrap knight", scrap_knight),
    ("diver", "The diver", diver),
    ("raccoon", "The raccoon", raccoon),
]


def skins():
    """Every skin as a model on the hero's joints."""
    joints = models.hero()["joints"]
    return {f"hero_{k}": {"joints": joints, "parts": fn()} for k, _, fn in THEMES}


def staff():
    """Tamsin's staff (A shared shore): a long wooden staff, wrapped in teal at
    the grip and capped in green at each end, held by its upper third so it
    swings about the same joint as the tool (drawn in the journal's T45 plan)."""
    parts = [
        P("tool", "cyl", [0, -340, 0], [46, 840, 46], "staff_wood", "haft"),
        P("tool", "cyl", [0, -40, 0], [58, 150, 58], "staff_wrap", "grip"),
        P("tool", "sphere", [0, 85, 0], [72, 72, 72], "staff_cap", "cap"),
        P("tool", "sphere", [0, -765, 0], [84, 84, 84], "staff_cap", "cap"),
        P("tool", "cyl", [0, -690, 0], [52, 60, 52], "glow_cyan", "tool_edge", "glow"),
    ]
    return {"joints": [{"name": "tool", "parent": None, "at": [0, 0, 0]}], "parts": parts}
