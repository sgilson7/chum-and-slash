#!/usr/bin/env python3
"""T66: how unlike its peers each fight is, and how well it holds together.

Reads data/arenas.json and data/combat.json (data, not a game rule: no
fight plays differently for this score) and prints a report.

Each enemy gets one role, read from its entry in combat.json:
  boss     a finisher or a chain, or 800 health or more
  flier    `flies` (the drifter)
  field    `hush`
  ranged   `cast` (the casters)
  digger   `burrows` (the burrower, the mudfish)
  guarded  a `guard` bar (brutes, stalkers, scouts, beasts)
  bruiser  poise 2 with no guard (the large dog, the alpha)
  pack     the rest: poise 0 biters (dogs, pups, ember dogs)

A fight (every wave of it) becomes a profile:
  roles    the share of its enemies in each role
  bodies   the share in each body (model: dog, brute, stalker, beast, ...)
  size     log2 of its enemy count, log2 of its total health, its waves

Distance between two fights, 0 when alike:
  d = 0.5 * L1(roles) + 0.25 * L1(bodies) + 0.5 * mean |size difference|
(L1 of two shares runs 0 to 2, so the roles weigh up to 1, the bodies up
to 0.5 and the size about 0.1 to 0.5.)

Uniqueness of a fight is its distance to its nearest peer: the closest
other fight in the same act. In act three a run plays one route of three
or four fights (data/act3.json), so a fight's peers there are the other
fights of its route (T72). An act's variety is the mean of its fights'
uniqueness. A fight with a near twin scores low however strange it is.

Cohesion is about what you face at once: the entropy of the roles in each
wave, in bits. 0 is one role only; four equal roles are 2 bits. A fight
is muddled when one of its waves is above 1.6 bits or has four roles or
more (T72: waves come one after another, so a three-wave fight of three
clear waves is not muddled). The report also gives the whole fight's bits.

  python3 tools/fight_score.py               report every act
  python3 tools/fight_score.py --json        the same as JSON
  python3 tools/fight_score.py --search      also try drifters in acts 1 and 2
  python3 tools/fight_score.py --data DIR    read arenas.json from DIR
"""
import argparse
import json
import math
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
ROLES = ["boss", "flier", "field", "ranged", "digger", "guarded", "bruiser", "pack"]
MUDDLED_BITS = 1.6


def role(spec):
    if "finisher" in spec or "chain" in spec or spec.get("health", 0) >= 800:
        return "boss"
    for key, r in (("flies", "flier"), ("hush", "field"), ("cast", "ranged"), ("burrows", "digger"), ("guard", "guarded")):
        if key in spec:
            return r
    return "bruiser" if spec.get("poise", 0) >= 2 else "pack"


def act_of(arena):
    ch = arena["chapter"]
    if ch == "training":
        return None
    if ch.startswith("act3"):
        return 3
    if ch.startswith("act4"):
        return 4
    n = int(arena["id"].removeprefix("arena"))
    return 1 if n <= 12 else 2


def kinds(arena):
    out = [s["kind"] for s in arena["spawn"]]
    for w in arena.get("waves", []):
        out += [s["kind"] for s in (w["spawn"] if isinstance(w, dict) else w)]
    return out


def profile(arena, enemies):
    ks = kinds(arena)
    n = len(ks)
    roles = {r: 0.0 for r in ROLES}
    bodies = {}
    hp = 0
    for k in ks:
        e = enemies[k]
        roles[role(e)] += 1 / n
        bodies[e["model"]] = bodies.get(e["model"], 0) + 1 / n
        hp += e["health"]
    waves = 1 + len(arena.get("waves", []))
    return {
        "id": arena["id"],
        "kinds": ks,
        "roles": roles,
        "bodies": bodies,
        "size": [math.log2(n), math.log2(max(hp, 1) / 100), waves - 1],
        "count": n,
        "health": hp,
        "waves": waves,
    }


def l1(a, b):
    return sum(abs(a.get(k, 0) - b.get(k, 0)) for k in set(a) | set(b))


def distance(p, q):
    size = sum(abs(x - y) for x, y in zip(p["size"], q["size"])) / len(p["size"])
    return 0.5 * l1(p["roles"], q["roles"]) + 0.25 * l1(p["bodies"], q["bodies"]) + 0.5 * size


def entropy(p):
    return -sum(v * math.log2(v) for v in p["roles"].values() if v > 0)


def routes(data=ROOT / "data"):
    """Each act-three fight's route, from act3.json."""
    path = Path(data) / "act3.json"
    if not path.exists():
        path = ROOT / "data" / "act3.json"
    out = {}
    for name, r in json.load(open(path))["routes"].items():
        for a in r["arenas"]:
            out[a] = name
    return out


def waves_of(arena):
    ws = [arena["spawn"]] + [(w["spawn"] if isinstance(w, dict) else w) for w in arena.get("waves", [])]
    return [w for w in ws if w]


def wave_cohesion(arena, enemies):
    """The most muddled wave: (bits, roles)."""
    worst = (0.0, 0)
    for w in waves_of(arena):
        p = profile({"id": "", "spawn": w}, enemies)
        worst = max(worst, (entropy(p), sum(1 for v in p["roles"].values() if v > 0)))
    return worst


def score(arenas, enemies, route=None):
    route = routes() if route is None else route
    acts = {}
    for a in arenas:
        act = act_of(a)
        if act is not None:
            p = profile(a, enemies)
            p["wave"] = wave_cohesion(a, enemies)
            acts.setdefault(act, []).append(p)
    report = {}
    for act, ps in sorted(acts.items()):
        rows = []
        for p in ps:
            peers = [q for q in ps if q is not p and route.get(q["id"]) == route.get(p["id"])]
            twin, d = min(((q["id"], distance(p, q)) for q in peers), key=lambda t: t[1])
            bits = entropy(p)
            nroles = sum(1 for v in p["roles"].values() if v > 0)
            wbits, wroles = p["wave"]
            rows.append({
                "id": p["id"], "kinds": p["kinds"], "uniqueness": round(d, 3), "twin": twin,
                "cohesion_bits": round(bits, 2), "roles": nroles,
                "wave_bits": round(wbits, 2), "wave_roles": wroles,
                "muddled": wbits > MUDDLED_BITS or wroles >= 4,
                "count": p["count"], "health": p["health"], "waves": p["waves"],
                "mix": {r: round(v, 2) for r, v in p["roles"].items() if v > 0},
            })
        report[act] = {
            "variety": round(sum(r["uniqueness"] for r in rows) / len(rows), 3),
            "muddled": sum(r["muddled"] for r in rows),
            "fights": rows,
        }
    return report


# The search: which slots of acts 1 and 2 a drifter could take. A drifter
# (140 health, a light biter) takes the place of a light body only: a pack
# biter, or a scout (guarded but light, 200 health or less), one for one or
# one for two; never in the prologue's teaching fights (Arenas 1 to 3) or
# the act-ending boss fights (Arenas 12 and 21).
NO_TOUCH = {"arena1", "arena2", "arena3", "arena12", "arena21"}
# The story's words name some enemies in the plural, and the words are not
# edited (kit rule 5), so a swap keeps at least this many of the kind:
# "the dogs" (arena4.finished, arena4.lost.halvard), "The scouts circle you"
# (arena9.lost.halvard), "Scouts and casters" (arena18.both and the rest),
# "The pups slip past you" (arena5.lost.tamsin), "gathers its two pups"
# (arena17.won.spared).
KEEP = {"arena4": {"dog": 2}, "arena5": {"pup": 2}, "arena9": {"scout": 2},
        "arena17": {"pup": 2}, "arena18": {"scout": 2, "storm_caster": 2}}
MAX_HEALTH_GAIN = 1.25  # a swap adds at most a quarter to a fight's health
PICKS_PER_ACT = 3


def light(spec):
    r = role(spec)
    return r == "pack" or (r == "guarded" and spec["health"] <= 200)


def swaps(arena, enemies):
    pack = [i for i, s in enumerate(arena["spawn"]) if light(enemies[s["kind"]])]
    out = []
    for i in pack:
        out.append(([i], f"{arena['spawn'][i]['kind']} -> drifter"))
    for x in range(len(pack)):
        for y in range(x + 1, len(pack)):
            i, j = pack[x], pack[y]
            out.append(([i, j], f"{arena['spawn'][i]['kind']} + {arena['spawn'][j]['kind']} -> drifter"))
            out.append(([i, j], f"{arena['spawn'][i]['kind']} + {arena['spawn'][j]['kind']} -> 2 drifters"))
    return out


def apply(arena, idx, label):
    a = json.loads(json.dumps(arena))
    first = a["spawn"][idx[0]]
    two = label.endswith("2 drifters")
    keep = [s for i, s in enumerate(a["spawn"]) if i not in idx]
    new = [dict(first, kind="drifter")]
    if len(idx) == 2 and two:
        new.append(dict(a["spawn"][idx[1]], kind="drifter"))
    a["spawn"] = keep + new
    return a


def search(arenas, enemies):
    base = score(arenas, enemies)
    found = []
    for i, a in enumerate(arenas):
        if act_of(a) not in (1, 2) or a["id"] in NO_TOUCH:
            continue
        for idx, label in swaps(a, enemies):
            trial = list(arenas)
            trial[i] = apply(a, idx, label)
            s = score(trial, enemies)
            act = act_of(a)
            me = next(r for r in s[act]["fights"] if r["id"] == a["id"])
            was = next(r for r in base[act]["fights"] if r["id"] == a["id"])
            found.append({
                "id": a["id"], "act": act, "swap": label,
                "variety_gain": round(s[act]["variety"] - base[act]["variety"], 3),
                "uniqueness": [was["uniqueness"], me["uniqueness"]],
                "cohesion_bits": [was["cohesion_bits"], me["cohesion_bits"]],
                "muddled": me["muddled"],
                "health": [was["health"], me["health"]],
            })
    found.sort(key=lambda f: -f["variety_gain"])
    seen, out = set(), []
    for f in found:
        key = (f["id"], f["swap"])
        if key not in seen:
            seen.add(key)
            out.append(f)
    return out


def plan(arenas, enemies):
    """Greedy: in each of acts 1 and 2, take the swap that raises the act's
    variety most and leaves its fight cohesive (not muddled) and no more
    than a quarter harder by health; then score again and repeat, one swap
    per fight, PICKS_PER_ACT times."""
    arenas = list(arenas)
    picks = []
    for act in (1, 2):
        done = set()
        for _ in range(PICKS_PER_ACT):
            base = score(arenas, enemies)[act]["variety"]
            best = None
            for i, a in enumerate(arenas):
                if act_of(a) != act or a["id"] in NO_TOUCH or a["id"] in done:
                    continue
                for idx, label in swaps(a, enemies):
                    b = apply(a, idx, label)
                    left = kinds(b)
                    if any(left.count(k) < n for k, n in KEEP.get(a["id"], {}).items()):
                        continue
                    trial = arenas[:i] + [b] + arenas[i + 1:]
                    s = score(trial, enemies)[act]
                    me = next(r for r in s["fights"] if r["id"] == a["id"])
                    hp0 = sum(enemies[k]["health"] for k in kinds(a))
                    if me["muddled"] or me["health"] > hp0 * MAX_HEALTH_GAIN:
                        continue
                    gain = s["variety"] - base
                    if best is None or gain > best[0]:
                        best = (gain, i, b, label, a)
            if best is None or best[0] <= 0:
                break
            gain, i, b, label, a = best
            arenas[i] = b
            done.add(a["id"])
            picks.append({"act": act, "id": a["id"], "swap": label, "variety_gain": round(gain, 3),
                          "before": kinds(a), "after": kinds(b)})
    return picks, arenas


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--search", action="store_true")
    ap.add_argument("--plan", action="store_true", help="the greedy picks, and the report after them")
    ap.add_argument("--data", default=str(ROOT / "data"))
    args = ap.parse_args()
    arenas = json.load(open(Path(args.data) / "arenas.json"))["arenas"]
    enemies = json.load(open(ROOT / "data" / "combat.json"))["enemies"]
    rep = score(arenas, enemies)
    out = {"acts": rep}
    if args.search:
        out["search"] = search(arenas, enemies)
    if args.plan:
        out["plan"], after = plan(arenas, enemies)
        out["after"] = score(after, enemies)
    if args.json:
        print(json.dumps(out, indent=1))
        return
    for act, r in rep.items():
        print(f"Act {act}: variety {r['variety']:.3f}, muddled {r['muddled']} of {len(r['fights'])}")
        for f in r["fights"]:
            flag = "  MUDDLED" if f["muddled"] else ""
            mix = ", ".join(f"{k} {v:.2f}" for k, v in f["mix"].items())
            print(f"  {f['id']:16} u {f['uniqueness']:.3f} (twin {f['twin']:14}) {f['cohesion_bits']:.2f} bits, worst wave {f['wave_bits']:.2f}  [{mix}]{flag}")
    if args.search:
        print("\nBest drifter swaps (variety gain in the act):")
        for f in out["search"][:25]:
            print(f"  act {f['act']} {f['id']:8} {f['swap']:34} +{f['variety_gain']:.3f}  u {f['uniqueness'][0]:.3f}->{f['uniqueness'][1]:.3f}  bits {f['cohesion_bits'][0]:.2f}->{f['cohesion_bits'][1]:.2f}  hp {f['health'][0]}->{f['health'][1]}{'  MUDDLED' if f['muddled'] else ''}")


    if args.plan:
        print("\nThe plan (greedy, one swap per fight):")
        for f in out["plan"]:
            print(f"  act {f['act']} {f['id']:8} {f['swap']:34} +{f['variety_gain']:.3f}  {f['before']} -> {f['after']}")
        for act in (1, 2):
            print(f"  act {act} variety {rep[act]['variety']:.3f} -> {out['after'][act]['variety']:.3f}")


if __name__ == "__main__":
    main()
