"""T43: the city under the story menu's map, drawn as TikZ in the house
style. The menu's stops (data/arenas.json "map", in thousandths of the
side, y down) sit where each fight happens: the park and its pond in the
south-west, the river north past the reed bank and the causeway, the quarry
hills in the north-west, the great lake along the top with the pumphouse,
the pier and the gasworks, the inner wall round the hive at the middle, and
the docks, the sea wall and the lighthouse on the north-east point.

Coordinates below are in the menu's units (0 to 1000, y down), turned into
the picture's centimetres by M.
"""
from artlib import Fig

SIDE = 10.0


def M(x, y):
    return (x / 100.0, SIDE - y / 100.0)


def poly(fig, pts, fill):
    fig.poly([M(x, y) for x, y in pts], fill)


def blob(fig, pts, fill, tension=0.6):
    fig.blob([M(x, y) for x, y in pts], fill, tension=tension)


def rect(fig, x0, y0, x1, y1, fill, r=0.0):
    (a, b), (c, d) = M(x0, y0), M(x1, y1)
    fig.rect(a, d, c, b, fill, r=r)


def line(fig, pts, width, role="ink", smooth=False):
    fig.stroke([M(x, y) for x, y in pts], width=width, role=role, smooth=smooth)


SHORE = [(0, 205), (70, 195), (150, 178), (250, 196), (330, 205), (420, 190), (520, 205), (610, 198),
         (690, 175), (760, 186), (830, 160), (850, 112), (875, 62), (915, 52), (940, 96), (965, 150), (1000, 165)]
POND = [(40, 700), (120, 680), (175, 730), (160, 820), (100, 905), (40, 900), (20, 800)]
RIVER = [(130, 690), (190, 600), (215, 500), (240, 400), (250, 300), (265, 200)]
INNER = [(430, 330), (600, 290), (770, 330), (800, 520), (740, 650), (560, 680), (400, 610), (380, 450)]
HIVE = [(560, 360), (650, 350), (700, 410), (690, 480), (620, 510), (560, 480), (540, 420)]


def inside(pt, pts):
    x, y = pt
    n = len(pts)
    hit = False
    for i in range(n):
        x1, y1 = pts[i]
        x2, y2 = pts[(i + 1) % n]
        if (y1 > y) != (y2 > y) and x < (x2 - x1) * (y - y1) / (y2 - y1) + x1:
            hit = not hit
    return hit


def shore_y(x):
    for (x1, y1), (x2, y2) in zip(SHORE, SHORE[1:]):
        if x1 <= x <= x2:
            return y1 + (y2 - y1) * (x - x1) / max(1, x2 - x1)
    return 200


def near_river(x, y, d=45):
    for (x1, y1), (x2, y2) in zip(RIVER, RIVER[1:]):
        if min(y1, y2) - d <= y <= max(y1, y2) + d:
            t = (y - y1) / (y2 - y1) if y2 != y1 else 0
            if abs(x - (x1 + (x2 - x1) * t)) < d:
                return True
    return False


def city(rng):
    fig = Fig("map")
    # the ground, then the parks and hills
    fig.band(0, SIDE, "stone")
    blob(fig, [(0, 640), (230, 620), (300, 700), (280, 900), (180, 1000), (0, 1000)], "greenA")
    blob(fig, [(0, 205), (200, 190), (250, 260), (220, 360), (110, 400), (0, 380)], "greenD")
    blob(fig, [(40, 250), (150, 235), (190, 300), (150, 360), (60, 350)], "greenC")
    blob(fig, [(95, 290), (170, 285), (185, 340), (120, 365), (85, 335)], "wood")  # the quarry's cut
    # the streets, under the buildings
    for y in (300, 450, 580, 720, 860):
        line(fig, [(300, y), (1000, y)], 5.0, role="paper")
    for x in (330, 470, 620, 760, 900):
        line(fig, [(x, 220), (x, 1000)], 5.0, role="paper")
    # blocks of buildings, roofs in the wall colours, clear of water and parks
    walls = ["wallA", "wallB", "wallC", "wallD", "wallE", "wallF"]
    for gx in range(300, 1000, 46):
        for gy in range(220, 1000, 46):
            x, y = gx + rng.uniform(-6, 6), gy + rng.uniform(-6, 6)
            w, h = rng.uniform(22, 36), rng.uniform(22, 36)
            c = (x + w / 2, y + h / 2)
            if y < shore_y(c[0]) + 25 or inside(c, HIVE) or near_river(*c, d=60):
                continue
            if any(abs(c[0] - u) < 14 for u in (330, 470, 620, 760, 900)):
                continue
            if any(abs(c[1] - v) < 14 for v in (300, 450, 580, 720, 860)):
                continue
            rect(fig, x, y, x + w, y + h, rng.choice(walls), r=0.03)
            if rng.random() < 0.5:
                rect(fig, x + w * 0.3, y + h * 0.3, x + w * 0.55, y + h * 0.55, rng.choice(["window", "windark"]))
    # the great lake along the top, with the pier and the docks' quays
    poly(fig, SHORE + [(1000, 0), (0, 0)], "teal")
    rect(fig, 430, 80, 470, 195, "wood")  # the pier
    for x in (700, 760, 800):
        rect(fig, x, 120, x + 30, 182, "metal")  # quays
    # the river from the pond to the lake, and the causeway across it
    line(fig, RIVER, 16.0, role="ink", smooth=True)
    line(fig, RIVER, 12.0, role="teal", smooth=True)
    blob(fig, POND, "teal")
    rect(fig, 205, 390, 285, 410, "wood")  # the causeway
    for x, y in ((60, 640), (240, 650), (260, 780), (220, 900), (150, 960), (70, 980)):
        fig.circle(*M(x, y), 0.22, "greenB")  # the park's trees
    # the walls: the outer wall round the city, the inner wall round the hive
    line(fig, [(30, 215), (30, 975), (975, 975), (975, 190)], 7.0, role="metaldark")
    line(fig, INNER + [INNER[0]], 6.0, role="metaldark")
    for x, y in INNER:
        fig.circle(*M(x, y), 0.12, "metal")  # towers
    # the hive at the middle and the brood pit beside it
    blob(fig, HIVE, "windark")
    for k in range(7):
        cx, cy = 580 + (k % 3) * 40 + (20 if k // 3 == 1 else 0), 390 + (k // 3) * 36
        r = 0.16
        fig.poly([(M(cx, cy)[0] + r * dx, M(cx, cy)[1] + r * dy)
                  for dx, dy in ((1, 0), (0.5, 0.87), (-0.5, 0.87), (-1, 0), (-0.5, -0.87), (0.5, -0.87))], "wallE")
    blob(fig, [(650, 490), (720, 480), (735, 530), (690, 560), (645, 535)], "metaldark")
    # the docks: cranes, the cold store, the dry dock, ships at the quays
    for x in (715, 770):
        rect(fig, x, 190, x + 12, 250, "gold")
        rect(fig, x - 20, 185, x + 40, 197, "gold")
    rect(fig, 790, 300, 850, 345, "paper")  # the cold store
    rect(fig, 860, 220, 930, 260, "teal")  # the dry dock
    for x, y in ((735, 80), (650, 105)):
        blob(fig, [(x, y), (x + 60, y - 8), (x + 75, y + 10), (x + 60, y + 25), (x, y + 20)], "wallC")
    # the lighthouse on the point, its lamp lit
    rect(fig, 885, 55, 911, 120, "cream")
    rect(fig, 885, 75, 911, 90, "wallE")
    fig.circle(*M(898, 52), 0.17, "gold")
    return fig


PICTURES = {"map/city": city}
