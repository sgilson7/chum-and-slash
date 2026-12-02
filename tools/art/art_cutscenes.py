"""T47: the cutscenes' pictures, one pair for each of the six story paths:
what the ending looks like, and how act three begins. TikZ in the house
style (flat fills, every shape inked, roles from the style pack), 1280 x 720
("scene"), panned and zoomed by the core under the ending's lines.

The people are small standing figures: a coat, a head, hair, legs; the
fauna are the game's shapes seen far off (a dog's long body and fronds, a
beast's hunch, a fish's fin in the sand).
"""
import math

from artlib import Fig

W, H = 19.2, 10.8


def sky(fig, night=False):
    if night:
        fig.band(0, H, "metaldark")
        fig.band(H * 0.72, H, "windark")
        fig.band(0, H * 0.35, "teal")
    else:
        fig.band(0, H, "sky")
        fig.band(H * 0.78, H, "skyhi")
        fig.band(0, H * 0.3, "skylow")


def clouds(fig, rng, n=3, fill="cloud"):
    for i in range(n):
        x = W * (i + 0.3 + rng.uniform(-0.15, 0.15)) / n
        y = H * rng.uniform(0.72, 0.9)
        s = rng.uniform(0.5, 0.9)
        with fig.union(fill):
            for dx, dy, r in [(-1.0, 0.0, 0.55), (-0.45, 0.25, 0.7), (0.2, 0.35, 0.8), (0.85, 0.15, 0.6), (1.35, -0.05, 0.45)]:
                fig.circle(x + dx * s, y + dy * s, r * s)
            fig.rect(x - 1.0 * s, y - 0.15 * s, x + 1.35 * s, y + 0.1 * s)


def skyline(fig, rng, y0, x0=0.0, x1=W, hmin=1.2, hmax=3.8, lit=0.4, dark=False):
    walls = ["windark", "metaldark"] if dark else ["wallA", "wallB", "wallC", "wallD", "wallE", "wallF"]
    x = x0
    while x < x1:
        w = rng.uniform(0.7, 1.5)
        h = rng.uniform(hmin, hmax)
        fig.rect(x, y0, min(x + w, x1), y0 + h, rng.choice(walls))
        for wx in range(int(w / 0.35)):
            for wy in range(int(h / 0.5)):
                if rng.random() < 0.55:
                    lit_now = rng.random() < lit
                    fig.rect(x + 0.12 + wx * 0.35, y0 + 0.25 + wy * 0.5, x + 0.3 + wx * 0.35, y0 + 0.5 + wy * 0.5,
                             "window" if lit_now else ("metaldark" if dark else "windark"))
        x += w + rng.uniform(0.0, 0.15)


def ground(fig, y, fill="stone"):
    fig.rect(-0.1, -0.1, W + 0.1, y, fill)


def water(fig, y0, y1, fill="teal"):
    fig.rect(-0.1, y0, W + 0.1, y1, fill)
    for k in range(9):
        x = 1.0 + k * 2.1
        fig.stroke([(x, (y0 + y1) / 2 + 0.1 * (k % 2)), (x + 0.8, (y0 + y1) / 2 + 0.1 * (k % 2))], width=0.8, role="cloud")


def person(fig, x, y, s=1.0, coat="greenB", skin="wood", hair="windark", flip=False):
    """A standing figure, feet at (x, y), about 2.2 cm tall at s=1."""
    with fig.frame(x, y, s=s, flip=flip):
        fig.rect(-0.22, 0.0, -0.06, 0.8, "metaldark", r=0.05)
        fig.rect(0.06, 0.0, 0.22, 0.8, "metaldark", r=0.05)
        fig.blob([(-0.42, 0.75), (-0.38, 1.6), (0.0, 1.72), (0.38, 1.6), (0.42, 0.75)], coat, tension=0.4)
        fig.circle(0.0, 1.98, 0.26, skin)
        fig.blob([(-0.27, 2.0), (-0.22, 2.25), (0.0, 2.3), (0.22, 2.25), (0.27, 2.0), (0.0, 2.1)], hair)


def hero(fig, x, y, s=1.0, flip=False):
    person(fig, x, y, s, coat="greenD", skin="wood", hair="metaldark", flip=flip)
    with fig.frame(x, y, s=s, flip=flip):
        fig.rect(0.36, 0.7, 0.44, 1.5, "metal")  # the tool's haft
        fig.poly([(0.4, 1.5), (0.75, 1.65), (0.75, 1.3)], "gold")


def dog(fig, x, y, s=1.0, fill="wallC", flip=False):
    with fig.frame(x, y, s=s, flip=flip):
        for lx in (-0.5, -0.3, 0.35, 0.55):
            fig.rect(lx - 0.05, 0.0, lx + 0.05, 0.55, fill)
        fig.ellipse(0.0, 0.7, 0.75, 0.28, fill)
        fig.ellipse(0.8, 0.95, 0.25, 0.18, fill)
        fig.poly([(-0.2, 0.9), (-0.05, 1.35), (0.1, 0.9)], "greenC")
        fig.poly([(0.2, 0.9), (0.35, 1.25), (0.5, 0.9)], "teal")
        fig.circle(0.92, 1.0, 0.05, "window")


def beast(fig, x, y, s=1.0, fill="wallE", flip=False):
    with fig.frame(x, y, s=s, flip=flip):
        fig.rect(-0.35, 0.0, -0.2, 0.6, fill)
        fig.rect(0.2, 0.0, 0.35, 0.6, fill)
        fig.blob([(-0.6, 0.5), (-0.5, 1.3), (0.2, 1.6), (0.7, 1.2), (0.6, 0.5)], fill, tension=0.5)
        fig.circle(0.6, 1.45, 0.28, fill)
        for a in (-0.5, 0.3):
            fig.stroke([(a, 1.1), (a + 0.4, 0.4)], width=2.0, role=fill)
        fig.circle(0.7, 1.5, 0.05, "window")


def fin(fig, x, y, s=1.0):
    with fig.frame(x, y, s=s):
        fig.ellipse(0.0, 0.0, 0.9, 0.18, "wood")
        fig.poly([(-0.15, 0.1), (0.05, 0.7), (0.3, 0.1)], "teal")


def lighthouse(fig, x, y, s=1.0, lit=True):
    with fig.frame(x, y, s=s):
        fig.poly([(-0.5, 0.0), (-0.32, 4.0), (0.32, 4.0), (0.5, 0.0)], "cream")
        fig.poly([(-0.44, 1.2), (-0.39, 2.0), (0.39, 2.0), (0.44, 1.2)], "wallE")
        fig.poly([(-0.37, 2.8), (-0.34, 3.4), (0.34, 3.4), (0.37, 2.8)], "wallE")
        fig.rect(-0.45, 4.0, 0.45, 4.15, "metaldark")
        fig.rect(-0.3, 4.15, 0.3, 4.75, "gold" if lit else "metal")
        fig.poly([(-0.4, 4.75), (0.0, 5.2), (0.4, 4.75)], "metaldark")
    if lit:
        X, Y = fig.pt(0, 0)
        fig.poly([(x + 0.3 * s, y + 4.5 * s), (x + 6.0 * s, y + 5.3 * s), (x + 6.0 * s, y + 3.9 * s)], "skyhi")


def ferry(fig, x, y, s=1.0):
    with fig.frame(x, y, s=s):
        fig.poly([(-2.6, 0.6), (-2.2, 0.0), (2.2, 0.0), (2.8, 0.6)], "wallA")
        fig.rect(-1.8, 0.6, 1.6, 1.4, "cream")
        for k in range(6):
            fig.rect(-1.6 + k * 0.55, 0.85, -1.3 + k * 0.55, 1.15, "window")
        fig.rect(-0.6, 1.4, 0.6, 2.0, "paper")
        fig.rect(0.1, 2.0, 0.4, 2.6, "wallE")


def tent(fig, x, y, s=1.0, fill="wallD"):
    with fig.frame(x, y, s=s):
        fig.poly([(-0.9, 0.0), (0.0, 1.1), (0.9, 0.0)], fill)
        fig.poly([(-0.15, 0.0), (0.0, 0.5), (0.15, 0.0)], "windark")


# ------------------------------------------------------------ the twelve shots

def light_end(rng):
    """Alone at the light: the city dark, the lamp lit on the point."""
    fig = Fig("scene")
    sky(fig, night=True)
    skyline(fig, rng, 3.0, 0.0, 12.5, lit=0.0, dark=True)
    water(fig, 0.0, 3.0, "teal")
    fig.blob([(12.0, 0.0), (12.6, 3.0), (15.0, 3.6), (19.4, 3.4), (19.4, 0.0)], "metaldark")
    lighthouse(fig, 15.6, 3.5, 1.15)
    hero(fig, 14.2, 3.4, 0.55)
    return fig


def light_open(rng):
    """Keeping the light: the hero at the lamp-room rail, eyes below."""
    fig = Fig("scene")
    sky(fig, night=True)
    fig.rect(-0.1, -0.1, W + 0.1, 3.2, "windark")
    for k in range(9):
        x = 1.2 + k * 2.0 + rng.uniform(-0.3, 0.3)
        y = 0.8 + rng.uniform(0, 1.6)
        fig.circle(x, y, 0.08, "window")
        fig.circle(x + 0.25, y, 0.08, "window")
    fig.rect(5.0, 3.2, 14.2, 3.55, "metal")
    for k in range(12):
        fig.rect(5.2 + k * 0.78, 3.55, 5.32 + k * 0.78, 4.8, "metal")
    fig.rect(5.0, 4.8, 14.2, 5.0, "metal")
    fig.circle(9.6, 8.4, 1.3, "gold")
    hero(fig, 9.0, 3.55, 1.45)
    return fig


def hollow_end(rng):
    """The hollow city: an empty market at dusk."""
    fig = Fig("scene")
    sky(fig)
    clouds(fig, rng)
    skyline(fig, rng, 2.4, lit=0.05)
    ground(fig, 2.4, "stone")
    for k in range(5):
        x = 1.5 + k * 3.6
        fig.rect(x, 0.6, x + 2.4, 1.9, "wood")
        fig.poly([(x - 0.3, 1.9), (x + 1.2, 2.9), (x + 2.7, 1.9)], rng.choice(["wallA", "teal", "greenA", "wallD"]))
        fig.rect(x + 0.2, 1.9, x + 0.3, 2.6, "metaldark")
    return fig


def hollow_open(rng):
    """Into the hive: the hive glowing at the city's middle, the hero small."""
    fig = Fig("scene")
    sky(fig, night=True)
    skyline(fig, rng, 2.0, 0.0, 6.5, dark=True, lit=0.0)
    skyline(fig, rng, 2.0, 12.7, W, dark=True, lit=0.0)
    ground(fig, 2.0, "metaldark")
    fig.blob([(6.6, 2.0), (6.9, 6.2), (9.6, 8.0), (12.3, 6.2), (12.6, 2.0)], "windark", tension=0.55)
    for k in range(9):
        cx, cy = 8.2 + (k % 3) * 1.4 + (0.7 if (k // 3) % 2 else 0), 3.2 + (k // 3) * 1.3
        fig.poly([(cx + 0.5 * math.cos(a * math.pi / 3), cy + 0.5 * math.sin(a * math.pi / 3)) for a in range(6)], "wallE")
    hero(fig, 9.6, 0.4, 0.8)
    return fig


def clear_end(rng):
    """Stay and clear: the Holdouts at the barricade, lamps lit."""
    fig = Fig("scene")
    sky(fig)
    clouds(fig, rng)
    skyline(fig, rng, 2.2, lit=0.3)
    ground(fig, 2.2, "stone")
    for k in range(8):
        x = 1.0 + k * 2.3
        fig.rect(x, 0.5, x + 1.9, 1.4, rng.choice(["wood", "metal", "wallB"]))
    for x in (3.0, 9.6, 16.2):
        fig.rect(x - 0.06, 1.4, x + 0.06, 4.0, "metaldark")
        fig.circle(x, 4.2, 0.28, "gold")
    for k, x in enumerate((5.0, 6.4, 7.8, 11.2, 12.6, 14.0)):
        person(fig, x, 1.4, 0.75, coat=["metaldark", "wallE", "metal"][k % 3], skin=["wood", "stone", "wallD"][k % 3])
    person(fig, 9.6, 1.4, 0.95, coat="metaldark", skin="stone", hair="windark")  # Halvard
    return fig


def clear_open(rng):
    """Street by street: the line moving forward down a cleared street."""
    fig = Fig("scene")
    sky(fig)
    clouds(fig, rng, 2)
    for side in (0, 1):
        x0 = 0.0 if side == 0 else 12.7
        skyline(fig, rng, 1.5, x0, x0 + 6.5, hmin=3.0, hmax=5.5, lit=0.5)
    fig.poly([(6.5, 1.5), (12.7, 1.5), (10.6, 0.0), (8.6, 0.0)], "stone")
    ground(fig, 0.01, "stone")
    for k in range(6):
        hero_x = 7.5 + k * 0.7
        person(fig, hero_x, 0.4 + (k % 2) * 0.15, 0.6, coat=["metaldark", "wallE"][k % 2], skin=["wood", "stone"][k % 2])
    hero(fig, 9.7, 0.2, 0.85)
    dog(fig, 9.4, 3.4, 0.5, "wallC")
    return fig


def ferry_end(rng):
    """Leave together: the queue on the quay, the ferry waiting."""
    fig = Fig("scene")
    sky(fig)
    clouds(fig, rng)
    water(fig, 0.0, 3.5)
    ferry(fig, 13.5, 2.2, 1.4)
    fig.rect(-0.1, 0.0, 9.0, 2.4, "stone")
    for k in range(9):
        person(fig, 0.8 + k * 0.85, 2.4, 0.7, coat=rng.choice(["wallA", "greenA", "wallD", "teal", "metal"]),
               skin=rng.choice(["wood", "stone", "wallD"]))
    person(fig, 8.4, 2.4, 0.85, coat="greenB", skin="wood", hair="metal")  # Dell at the gangway
    return fig


def ferry_open(rng):
    """The last ferry: out on the water, the lamp behind, the far shore."""
    fig = Fig("scene")
    sky(fig)
    clouds(fig, rng, 2)
    fig.blob([(13.0, 3.6), (15.0, 4.6), (19.4, 4.8), (19.4, 3.6)], "greenD")
    water(fig, 0.0, 3.7)
    lighthouse(fig, 1.5, 3.6, 0.5)
    ferry(fig, 8.5, 1.2, 1.6)
    for k in range(3):
        fin(fig, 3.5 + k * 3.8, 0.6 + (k % 2) * 0.4, 0.8)
    return fig


def shore_end(rng):
    """A shared shore: the camp, the tide line, the fauna on the rocks."""
    fig = Fig("scene")
    sky(fig)
    clouds(fig, rng)
    water(fig, 0.0, 2.6)
    fig.rect(-0.1, 2.0, W + 0.1, 3.6, "paper")
    for k in range(4):
        tent(fig, 1.5 + k * 2.1, 2.4, 1.0, ["wallD", "wallA", "greenA", "teal"][k])
    fig.stroke([(9.6, 2.0), (9.6, 3.6)], width=1.2, role="cloud")
    for k in range(3):
        fig.blob([(11.0 + k * 2.6, 2.2), (11.4 + k * 2.6, 3.4), (12.6 + k * 2.6, 3.6), (13.2 + k * 2.6, 2.2)], "metal")
    beast(fig, 12.0, 3.4, 0.7, "wallE", flip=True)
    dog(fig, 15.0, 3.6, 0.6, "wallC", flip=True)
    person(fig, 7.6, 2.4, 0.8, coat="teal", skin="wallD", hair="windark")  # Tamsin
    hero(fig, 8.5, 2.4, 0.8)
    return fig


def shore_open(rng):
    """The dunes behind the camp, burrowers' fins in the sand."""
    fig = Fig("scene")
    sky(fig)
    clouds(fig, rng)
    for k, (y, f) in enumerate(((3.8, "wallD"), (2.6, "stone"), (1.3, "paper"))):
        fig.blob([(-0.2, 0.0), (-0.2, y), (5.0, y + 0.6), (10.0, y - 0.2), (15.0, y + 0.5), (19.4, y), (19.4, 0.0)], f, tension=0.4)
    tent(fig, 2.2, 3.9, 0.6)
    tent(fig, 3.6, 4.0, 0.6, "teal")
    for k in range(4):
        fin(fig, 6.0 + k * 3.2, 1.5 + (k % 2) * 0.9, 1.0)
    hero(fig, 3.0, 0.5, 1.1)
    return fig


def out_end(rng):
    """Survivor: out through the outer wall's gate onto the road north."""
    fig = Fig("scene")
    sky(fig)
    clouds(fig, rng)
    fig.rect(-0.1, 1.0, W + 0.1, 5.4, "metaldark")
    fig.rect(7.6, 1.0, 11.6, 4.6, "skylow")
    fig.poly([(7.6, 4.6), (9.6, 5.6), (11.6, 4.6)], "skylow")
    fig.blob([(7.6, 1.0), (8.6, 2.6), (9.6, 3.2), (10.6, 2.6), (11.6, 1.0)], "greenC")
    fig.poly([(8.8, 1.0), (9.4, 3.0), (9.8, 3.0), (10.4, 1.0)], "stone")
    ground(fig, 1.0, "stone")
    hero(fig, 9.6, 1.0, 0.9)
    return fig


def out_open(rng):
    """The far ridge: the city small and dark behind, another light ahead."""
    fig = Fig("scene")
    sky(fig)
    clouds(fig, rng, 2)
    fig.blob([(-0.2, 0.0), (-0.2, 3.0), (6.0, 4.4), (12.0, 3.6), (19.4, 4.2), (19.4, 0.0)], "greenD")
    skyline(fig, rng, 3.6, 0.6, 5.2, hmin=0.4, hmax=1.1, dark=True, lit=0.0)
    fig.blob([(-0.2, 0.0), (-0.2, 1.8), (8.0, 2.6), (19.4, 1.4), (19.4, 0.0)], "greenA")
    fig.circle(17.0, 5.2, 0.22, "gold")
    hero(fig, 10.5, 2.2, 1.0, flip=False)
    dog(fig, 6.0, 1.9, 0.45, "metal")
    return fig


PICTURES = {f"cutscenes/{k}": v for k, v in {
    "light_end": light_end, "light_open": light_open,
    "hollow_end": hollow_end, "hollow_open": hollow_open,
    "clear_end": clear_end, "clear_open": clear_open,
    "ferry_end": ferry_end, "ferry_open": ferry_open,
    "shore_end": shore_end, "shore_open": shore_open,
    "out_end": out_end, "out_open": out_open,
}.items()}
