"""T43: a portrait for each speaker in the story (data/talk.json), drawn
as TikZ in the house style: flat fills, every shape outlined in ink, colours
by role from the style pack. Each is a bust cut out on a transparent ground
(the "unit" size), shown beside the speaker's line on the talk screen.

The looks come from data/story/canon.json: Dell, the older neighbour who ran
the corner grocery; Halvard, a Defence Force officer who survived its
collapse; Tamsin, the basic-training instructor who studies the fauna; Pim,
a boy of about twelve; the convoy, many frightened voices; the Holdouts,
Halvard's remaining defence and volunteers.
"""
from artlib import Fig

W = 6.0  # the unit picture is 6 cm square; the bust sits centred


def shoulders(fig, fill, y_top=1.9, half=2.3, x=W / 2):
    """The torso, cut off at the bottom edge."""
    fig.blob([(x - half, -0.3), (x - half + 0.15, y_top - 0.7), (x - half * 0.55, y_top),
              (x + half * 0.55, y_top), (x + half - 0.15, y_top - 0.7), (x + half, -0.3)], fill, tension=0.5)


def neck(fig, skin, x=W / 2, y0=1.6, y1=2.6, w=0.42):
    fig.rect(x - w, y0, x + w, y1, skin)


def head(fig, skin, x=W / 2, y=3.35, r=1.05, ry=None):
    fig.ellipse(x, y, r * 0.92, ry or r * 1.08, skin)


def eyes(fig, x=W / 2, y=3.45, gap=0.38, r=0.075):
    fig.circle(x - gap, y, r, "ink")
    fig.circle(x + gap, y, r, "ink")


def brows(fig, x=W / 2, y=3.75, gap=0.38, tilt=0.0, w=1.3):
    fig.stroke([(x - gap - 0.18, y + tilt), (x - gap + 0.18, y - tilt)], width=w)
    fig.stroke([(x + gap - 0.18, y - tilt), (x + gap + 0.18, y + tilt)], width=w)


def mouth(fig, x=W / 2, y=2.85, w=0.28, bend=-0.06):
    fig.stroke([(x - w, y), (x, y + bend), (x + w, y)], smooth=True, width=1.1)


def ear(fig, skin, x, y=3.35):
    fig.ellipse(x, y, 0.16, 0.26, skin)


def dell(rng):
    """Older, warm, the grocer: grey hair thinning on top, a moustache, a
    green shop apron over a cream shirt, a pencil behind the ear."""
    fig = Fig("unit")
    skin = "wood"
    shoulders(fig, "cream")
    fig.poly([(1.6, -0.3), (2.0, 1.75), (4.0, 1.75), (4.4, -0.3)], "greenB")  # the apron
    fig.stroke([(2.15, 1.7), (2.55, 2.0)], width=1.2)
    fig.stroke([(3.85, 1.7), (3.45, 2.0)], width=1.2)
    neck(fig, skin)
    ear(fig, skin, W / 2 - 0.98)
    ear(fig, skin, W / 2 + 0.98)
    head(fig, skin)
    # grey hair round the sides, the top bare
    fig.blob([(2.05, 3.3), (2.1, 3.95), (2.45, 4.25), (2.7, 4.05), (2.35, 3.75), (2.3, 3.3)], "metal")
    fig.blob([(3.95, 3.3), (3.9, 3.95), (3.55, 4.25), (3.3, 4.05), (3.65, 3.75), (3.7, 3.3)], "metal")
    fig.rect(3.92, 3.55, 4.38, 3.66, "gold", r=0.04)  # the pencil
    eyes(fig)
    brows(fig, tilt=-0.04)
    fig.blob([(2.55, 3.0), (3.0, 3.18), (3.45, 3.0), (3.3, 2.88), (3.0, 2.98), (2.7, 2.88)], "metal")  # moustache
    mouth(fig, y=2.72, w=0.2, bend=-0.07)
    return fig


def halvard(rng):
    """Tired and steady: a dark Defence Force coat with gold at the
    shoulders, a soft cap, hair pulled back, a scar on one cheek."""
    fig = Fig("unit")
    skin = "stone"
    shoulders(fig, "metaldark")
    fig.rect(0.9, 1.45, 1.95, 1.75, "gold", r=0.08)
    fig.rect(4.05, 1.45, 5.1, 1.75, "gold", r=0.08)
    fig.poly([(2.6, 1.9), (3.0, 1.1), (3.4, 1.9)], "metal")  # collar
    neck(fig, skin)
    ear(fig, skin, W / 2 - 0.98)
    ear(fig, skin, W / 2 + 0.98)
    fig.blob([(2.0, 3.0), (2.05, 3.9), (3.95, 3.9), (4.0, 3.0), (4.2, 2.7), (3.9, 2.4)], "windark")  # hair, back
    head(fig, skin)
    fig.blob([(1.95, 3.95), (2.3, 4.55), (3.0, 4.75), (3.7, 4.55), (4.05, 3.95), (3.0, 4.05)], "metal")  # cap
    fig.rect(1.85, 3.8, 4.15, 4.02, "metaldark", r=0.06)
    fig.circle(3.0, 4.35, 0.14, "gold")
    eyes(fig, y=3.4)
    brows(fig, y=3.66, tilt=-0.04)
    fig.stroke([(3.62, 3.25), (3.78, 2.9)], width=0.9)  # the scar
    mouth(fig, y=2.82, w=0.22, bend=0.0)
    return fig


def tamsin(rng):
    """Calm and curious: hair up in a bun with a pencil through it, round
    glasses, a teal instructor's jacket with a notebook in the pocket."""
    fig = Fig("unit")
    skin = "wallD"
    shoulders(fig, "teal")
    fig.poly([(2.55, 1.9), (3.0, 0.9), (3.45, 1.9)], "cream")  # shirt
    fig.rect(3.75, 0.55, 4.45, 1.3, "paper", r=0.05)  # notebook in the pocket
    neck(fig, skin)
    fig.circle(3.0, 4.6, 0.48, "windark")  # the bun
    fig.stroke([(2.55, 4.95), (3.5, 4.35)], width=1.6, role="gold")
    ear(fig, skin, W / 2 - 0.98)
    ear(fig, skin, W / 2 + 0.98)
    head(fig, skin)
    fig.blob([(2.0, 3.35), (2.15, 4.05), (3.0, 4.38), (3.85, 4.05), (4.0, 3.35), (3.5, 3.95), (2.5, 3.95)], "windark")
    eyes(fig)
    fig.stroke([(2.62 + 0.3 * __import__("math").cos(a / 8 * 6.283), 3.45 + 0.27 * __import__("math").sin(a / 8 * 6.283))
                for a in range(8)], smooth=True, closed=True, width=1.1)
    fig.stroke([(3.38 + 0.3 * __import__("math").cos(a / 8 * 6.283), 3.45 + 0.27 * __import__("math").sin(a / 8 * 6.283))
                for a in range(8)], smooth=True, closed=True, width=1.1)
    fig.stroke([(2.92, 3.47), (3.08, 3.47)], width=1.1)
    brows(fig, y=3.82, tilt=0.03)
    mouth(fig, y=2.85, w=0.22, bend=-0.08)
    return fig


def pim(rng):
    """A boy of about twelve: smaller, a big hoodie a size too large, hair
    sticking up, eyes wide, the training tool's strap over a shoulder."""
    fig = Fig("unit")
    skin = "stone"
    shoulders(fig, "wallC", y_top=1.6, half=2.0)
    fig.blob([(2.3, 1.75), (2.6, 2.3), (3.4, 2.3), (3.7, 1.75), (3.0, 1.5)], "wallE")  # the hood, down
    fig.stroke([(1.4, 0.2), (3.9, 1.65)], width=2.4, role="wood")  # strap
    neck(fig, skin, y0=1.5, y1=2.4, w=0.34)
    ear(fig, skin, W / 2 - 0.86, y=3.1)
    ear(fig, skin, W / 2 + 0.86, y=3.1)
    head(fig, skin, y=3.1, r=0.92)
    fig.blob([(2.1, 3.25), (2.15, 3.85), (2.4, 4.3), (2.65, 4.0), (2.85, 4.45), (3.1, 4.05), (3.35, 4.4),
              (3.55, 4.0), (3.85, 4.15), (3.9, 3.25), (3.0, 3.75)], "wood")
    eyes(fig, y=3.18, gap=0.33, r=0.09)
    brows(fig, y=3.5, gap=0.33, tilt=-0.05)
    fig.ellipse(3.0, 2.62, 0.11, 0.08, "windark")  # mouth a little open
    return fig


def convoy(rng):
    """Many voices: three heads of different people, packed close, with
    bags and a blanket roll, all turned a little different ways."""
    fig = Fig("unit")
    people = [(1.65, 2.5, 0.72, "wood", "wallA", "windark"),
              (4.35, 2.45, 0.7, "stone", "greenA", "metal"),
              (3.0, 2.15, 0.82, "wallD", "metal", "wood")]
    for x, y, r, skin, coat, hair in people:
        shoulders(fig, coat, y_top=y - r * 0.9, half=r * 1.65, x=x)
        head(fig, skin, x=x, y=y + r * 0.35, r=r)
        fig.blob([(x - r * 0.85, y + r * 0.45), (x - r * 0.6, y + r * 1.25), (x + r * 0.6, y + r * 1.25),
                  (x + r * 0.85, y + r * 0.45), (x, y + r * 0.95)], hair)
        eyes(fig, x=x, y=y + r * 0.4, gap=r * 0.32, r=0.06)
        mouth(fig, x=x, y=y - r * 0.15, w=r * 0.2, bend=0.05)
    fig.ellipse(1.0, 0.9, 0.55, 0.35, "wood", rot=20)  # a bag
    fig.rect(4.2, 0.4, 5.3, 0.95, "greenD", r=0.2)  # blanket roll
    return fig


def remnant(rng):
    """Hard and close-knit: two of the Holdouts shoulder to shoulder in
    patched Defence Force plates, one in a red bandana, the utility tool
    glowing gold between them."""
    fig = Fig("unit")
    for x, skin, cloth, flip in ((2.0, "wood", "wallE", False), (4.0, "stone", "metal", True)):
        shoulders(fig, "metaldark", y_top=1.8, half=1.5, x=x)
        fig.rect(x - 0.9, 0.4, x + 0.9, 1.5, "metal", r=0.15)  # breastplate
        fig.rect(x - 0.35, 0.75, x + 0.15, 1.15, cloth, r=0.05)  # a patch
        neck(fig, skin, x=x, y0=1.55, y1=2.4, w=0.34)
        head(fig, skin, x=x, y=3.05, r=0.85)
        if flip:
            fig.blob([(x - 0.8, 3.1), (x - 0.7, 3.8), (x, 4.05), (x + 0.7, 3.8), (x + 0.8, 3.1), (x, 3.6)], "windark")
        else:
            fig.blob([(x - 0.82, 3.25), (x - 0.6, 3.95), (x, 4.1), (x + 0.6, 3.95), (x + 0.82, 3.25), (x, 3.5)], "wallE")
            fig.poly([(x + 0.7, 3.45), (x + 1.15, 3.1), (x + 1.05, 3.6)], "wallE")
        eyes(fig, x=x, y=3.12, gap=0.3, r=0.07)
        brows(fig, x=x, y=3.36, gap=0.3, tilt=-0.06)
        mouth(fig, x=x, y=2.62, w=0.18, bend=0.03)
    with fig.frame(3.0, 0.55, s=0.75, rot=-8):
        fig.rect(-0.08, -1.4, 0.08, 1.2, "wood", r=0.04)  # the tool's haft
        fig.poly([(0.0, 1.1), (0.75, 1.4), (0.75, 0.75)], "gold")  # axe
        fig.poly([(0.0, 1.1), (-0.8, 1.05), (-0.05, 0.85)], "gold")  # pick
    return fig


PICTURES = {
    "portraits/dell": dell,
    "portraits/halvard": halvard,
    "portraits/tamsin": tamsin,
    "portraits/pim": pim,
    "portraits/convoy": convoy,
    "portraits/remnant": remnant,
}
