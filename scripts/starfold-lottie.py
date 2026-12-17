"""Writes examples/starfold.json, the Lottie emblem of examples/title-screen.html: a ringed planet turning under a
slow fan of light, a comet running round its ring, moons on their orbits, twinkling stars and drifting sparks, and
the game's name as a text layer set in the page's own font. Every motion loops in the same eight seconds, so it
plays on with `loop`. It shows off what Sprig's player draws: gradients with alpha stops, layer masks, trim paths
with an offset, a repeater, star shapes, parenting, text layers with a stroke, the drop shadow and blur effects,
and the `loopOut` and `wiggle` expressions.

    python scripts/starfold-lottie.py examples/starfold.json
"""
import json
import math
import sys

out = sys.argv[1] if len(sys.argv) > 1 else "examples/starfold.json"
W, H, FR, OP = 520, 360, 30, 240


def static(v):
    return {"a": 0, "k": v}


def keys(*frames, ease=True):
    """Keyframes from (frame, value) pairs; values are lists."""
    k = []
    for i, (t, v) in enumerate(frames):
        f = {"t": t, "s": v if isinstance(v, list) else [v]}
        if i + 1 < len(frames):
            if ease:
                f["o"] = {"x": [0.42], "y": [0]}
                f["i"] = {"x": [0.58], "y": [1]}
            else:
                f["o"] = {"x": [0], "y": [0]}
                f["i"] = {"x": [1], "y": [1]}
        k.append(f)
    return {"a": 1, "k": k}


def tr(p=(0, 0), s=(100, 100), r=0, o=100):
    return {"ty": "tr", "p": static(list(p)), "a": static([0, 0]), "s": static(list(s)), "r": static(r), "o": static(o)}


def ks(p=(0, 0), s=(100, 100), r=0, o=100, a=(0, 0)):
    out = {}
    for name, v in (("p", p), ("a", a), ("s", s), ("r", r), ("o", o)):
        out[name] = v if isinstance(v, dict) else static(list(v) if isinstance(v, tuple) else v)
    return out


def layer(ind, name, shapes, k, **extra):
    l = {"ddd": 0, "ind": ind, "ty": 4, "nm": name, "sr": 1, "ks": k, "ao": 0, "shapes": shapes,
         "ip": 0, "op": OP, "st": 0, "bm": 0}
    l.update(extra)
    return l


def group(name, *items, t=None):
    return {"ty": "gr", "nm": name, "it": list(items) + [t or tr()]}


def fill(rgba, o=100):
    return {"ty": "fl", "c": static(list(rgba)), "o": static(o), "r": 1}


def stroke(rgba, w, o=100, cap=2):
    return {"ty": "st", "c": static(list(rgba)), "o": static(o), "w": static(w), "lc": cap, "lj": 2, "ml": 4}


def ellipse(cx, cy, w, h):
    return {"ty": "el", "p": static([cx, cy]), "s": static([w, h])}


def radial(cx, cy, r, stops, alphas, o=100):
    """A radial gradient fill: stops are (offset, r, g, b), alphas (offset, a)."""
    k = [x for s in stops for x in s] + [x for a in alphas for x in a]
    return {"ty": "gf", "o": static(o), "r": 1, "t": 2, "s": static([cx, cy]), "e": static([cx + r, cy]),
            "g": {"p": len(stops), "k": static(k)}}


def arc(cx, cy, rx, ry, a0, a1, n=4):
    """A path along an ellipse from angle a0 to a1 (degrees), as n cubic pieces."""
    v, i, o = [], [], []
    step = math.radians(a1 - a0) / n
    h = 4 / 3 * math.tan(step / 4)
    for j in range(n + 1):
        a = math.radians(a0) + step * j
        x, y = cx + rx * math.cos(a), cy + ry * math.sin(a)
        dx, dy = -rx * math.sin(a) * h, ry * math.cos(a) * h
        v.append([round(x, 3), round(y, 3)])
        i.append([round(-dx, 3), round(-dy, 3)])
        o.append([round(dx, 3), round(dy, 3)])
    return {"ty": "sh", "ks": static({"c": False, "v": v, "i": i, "o": o})}


def star4(r):
    return {"ty": "sr", "sy": 1, "pt": static(4), "p": static([0, 0]), "r": static(0), "or": static(r),
            "os": static(0), "ir": static(r * 0.28), "is": static(0)}


def text(ind, name, t, size, tracking, color, pos, o, stroke_color=None, stroke_width=0, **extra):
    doc = {"s": size, "f": "Inter-Bold", "t": t, "j": 2, "tr": tracking, "lh": size * 1.2, "ls": 0, "fc": color}
    if stroke_color:
        doc.update({"sc": stroke_color, "sw": stroke_width, "of": False})
    l = {"ddd": 0, "ind": ind, "ty": 5, "nm": name, "sr": 1, "ks": ks(p=pos, o=o), "ao": 0, "ip": 0, "op": OP,
         "st": 0, "bm": 0, "t": {"d": {"k": [{"s": doc, "t": 0}]}, "p": {}, "m": {"g": 1, "a": static([0, 0])}, "a": []}}
    l.update(extra)
    return l


CX, CY = 260, 140
TILT = -16  # the ring's tilt, degrees
RX, RY = 150, 30
PLANET = 62
ring_k = ks(p=(CX, CY), r=TILT)

shadow_fx = lambda color, softness, opacity: {
    "ty": 25, "nm": "Drop Shadow", "en": 1, "ef": [
        {"ty": 2, "nm": "Shadow Color", "v": static(color)},
        {"ty": 0, "nm": "Opacity", "v": opacity if isinstance(opacity, dict) else static(opacity)},
        {"ty": 0, "nm": "Direction", "v": static(180)},
        {"ty": 0, "nm": "Distance", "v": static(0)},
        {"ty": 0, "nm": "Softness", "v": softness if isinstance(softness, dict) else static(softness)},
        {"ty": 7, "nm": "Shadow Only", "v": static(0)}]}

blur_fx = lambda amount: {"ty": 29, "nm": "Gaussian Blur", "en": 1, "ef": [
    {"ty": 0, "nm": "Blurriness", "v": static(amount)},
    {"ty": 7, "nm": "Blur Dimensions", "v": static(1)},
    {"ty": 7, "nm": "Repeat Edge Pixels", "v": static(0)}]}

layers = []
ind = 0


def add(l):
    global ind
    ind += 1
    l["ind"] = ind
    layers.append(l)
    return ind


# The title, in the page's font, with a glow that breathes.
add(text(0, "title", "STARFOLD", 58, 260, [0.97, 0.95, 1.0], (CX, 278), 100,
         stroke_color=[0.55, 0.38, 0.95], stroke_width=1.5,
         ef=[shadow_fx([0.62, 0.42, 1, 1], keys((0, 14), (120, 26), (240, 14)), keys((0, 150), (120, 230), (240, 150)))]))
add(text(0, "subtitle", "THE FOLDED EMPIRES", 13, 700, [0.72, 0.78, 0.95], (CX, 312), 85))

# Sparks drifting about, each wandering by a wiggle expression.
for j, (x, y, r, freq, amp) in enumerate([(96, 70, 3.2, 0.6, 22), (430, 92, 2.6, 0.8, 18), (372, 30, 2.2, 0.5, 26),
                                          (150, 190, 2.4, 0.7, 20), (452, 200, 3.0, 0.4, 24), (60, 150, 2.0, 0.9, 16)]):
    p = static([x, y])
    p["x"] = f"var $bm_rt;\n$bm_rt = wiggle({freq}, {amp});"
    add(layer(0, f"spark {j}", [group("dot", ellipse(0, 0, r * 2, r * 2), fill([0.85, 0.75, 1.0, 1]))],
              ks(p=p, o=keys((0, 30), (60, 90), (120, 40), (180, 85), (240, 30))), ef=[blur_fx(1.5)]))

# The comet: a bright stretch of the ring running round it, then its front half, over the planet.
comet = group("comet", arc(0, 0, RX, RY, 0, 360, 8),
              {"ty": "tm", "s": static(0), "e": static(16), "o": keys((0, 0), (240, 720), ease=False), "m": 1},
              stroke([1, 0.92, 0.75, 1], 3.5, cap=2))
add(layer(0, "comet", [comet], ring_k, ef=[shadow_fx([1, 0.7, 0.35, 1], 10, 220)], hasMask=True,
          # Only where it's in front of the planet or clear of it: cut out the planet's back half.
          masksProperties=[{"inv": True, "mode": "a", "o": static(100), "x": static(0),
                            "pt": static({"c": True, "v": [[-PLANET, 0], [PLANET, 0], [PLANET, -PLANET - 4], [-PLANET, -PLANET - 4]],
                                          "i": [[0, 0]] * 4, "o": [[0, 0]] * 4})}]))
add(layer(0, "ring front", [group("front", arc(0, 0, RX, RY, 0, 180, 4), stroke([0.78, 0.7, 1.0, 1], 5, o=85)),
                            group("front inner", arc(0, 0, RX - 14, RY - 3, 0, 180, 4), stroke([0.5, 0.42, 0.9, 1], 3, o=60))],
          ring_k))

# Moons: each rides a turning parent, so it circles the planet, its rotation looped by loopOut.
for j, (radius, size, period, start, color) in enumerate([(108, 12, 240, 40, [0.95, 0.82, 0.62, 1]),
                                                          (176, 8, 120, 200, [0.62, 0.86, 1.0, 1])]):
    spin = {"a": 1, "k": [{"t": 0, "s": [start], "o": {"x": [0], "y": [0]}, "i": {"x": [1], "y": [1]}},
                          {"t": period, "s": [start + 360]}], "x": "var $bm_rt;\n$bm_rt = loopOut('cycle');"}
    orbit = add({"ddd": 0, "ind": 0, "ty": 3, "nm": f"orbit {j}", "sr": 1, "ks": ks(p=(CX, CY), s=(100, 26), r=spin),
                 "ao": 0, "ip": 0, "op": OP, "st": 0, "bm": 0})
    add(layer(0, f"moon {j}", [group("moon", ellipse(0, 0, size, size),
                                     radial(-size * 0.2, -size * 0.2, size * 0.7, [(0, *color[:3]), (1, color[0] * 0.45, color[1] * 0.45, color[2] * 0.55)], [(0, 1), (1, 1)]))],
              ks(p=(radius, 0), s=(100, 385)), parent=orbit))

# The planet: a lit sphere with bands, its night side a shadow cut to the disc by a mask.
disc = [[0, -PLANET], [PLANET, 0], [0, PLANET], [-PLANET, 0]]
kappa = PLANET * 0.5523
disc_mask = {"inv": False, "mode": "a", "o": static(100), "x": static(0), "pt": static({"c": True, "v": disc,
             "i": [[-kappa, 0], [0, -kappa], [kappa, 0], [0, kappa]], "o": [[kappa, 0], [0, kappa], [-kappa, 0], [0, -kappa]]})}
bands = [group(f"band {j}", arc(0, y, PLANET * 1.1, 10, 200, 340, 3), stroke([0.42, 0.28, 0.72, 1], w, o=55))
         for j, (y, w) in enumerate([(-6, 5), (14, 3), (30, 6)])]
add(layer(0, "night", [group("shade", ellipse(0, 0, PLANET * 2, PLANET * 2),
                             radial(-30, -34, 150, [(0, 0.05, 0.03, 0.12), (1, 0.03, 0.02, 0.08)], [(0, 0), (0.42, 0), (0.8, 0.9), (1, 0.95)]))],
          ks(p=(CX, CY)), hasMask=True, masksProperties=[disc_mask]))
add(layer(0, "planet", bands + [group("sphere", ellipse(0, 0, PLANET * 2, PLANET * 2),
                                       radial(-24, -28, PLANET * 1.6, [(0, 0.86, 0.7, 1), (0.45, 0.48, 0.3, 0.86), (1, 0.14, 0.08, 0.36)], [(0, 1), (1, 1)]))],
          ks(p=(CX, CY)), ef=[shadow_fx([0.55, 0.35, 1, 1], 30, 170)]))

# The ring's back half, behind the planet.
add(layer(0, "ring back", [group("back", arc(0, 0, RX, RY, 180, 360, 4), stroke([0.78, 0.7, 1.0, 1], 5, o=55)),
                           group("back inner", arc(0, 0, RX - 14, RY - 3, 180, 360, 4), stroke([0.5, 0.42, 0.9, 1], 3, o=40))],
          ring_k))

# Stars that twinkle, their scale ping-ponged by loopOut.
for j, (x, y, r, lag) in enumerate([(70, 40, 7, 0), (448, 54, 9, 40), (120, 236, 5, 80), (402, 236, 6, 20),
                                    (36, 108, 4, 60), (486, 150, 5, 100), (210, 28, 4, 30), (330, 214, 4, 70)]):
    s = keys((0, [30, 30]), (40 + lag % 40, [100, 100]), (90 + lag % 40, [45, 45]))
    s["x"] = "var $bm_rt;\n$bm_rt = loopOut('pingpong');"
    add(layer(0, f"star {j}", [group("star", star4(r), fill([0.95, 0.92, 1.0, 1]))],
              ks(p=(x, y), s=s, r=45 if j % 2 else 0)))

# A slow fan of light behind it all: one ray, repeated round the planet, turning.
ray = group("ray", {"ty": "rc", "p": static([0, -105]), "s": static([18, 110]), "r": static(9)},
            {"ty": "gf", "o": static(18), "r": 1, "t": 1, "s": static([0, -50]), "e": static([0, -160]),
             "g": {"p": 2, "k": static([0, 0.72, 0.56, 1.0, 1, 0.5, 0.35, 0.95, 0, 1, 0.5, 0.5, 1, 0])}},
            {"ty": "rp", "c": static(14), "o": static(0), "m": 1,
             "tr": {"ty": "tr", "p": static([0, 0]), "a": static([0, 0]), "s": static([100, 100]), "r": static(360 / 14),
                    "so": static(100), "eo": static(100)}})
add(layer(0, "fan", [ray], ks(p=(CX, CY), r=keys((0, 0), (240, 360 / 14), ease=False)), ef=[blur_fx(8)]))

# A glow under the planet, fading out by its gradient's alpha.
add(layer(0, "glow", [group("glow", ellipse(0, 0, 400, 400),
                            radial(0, 0, 200, [(0, 0.45, 0.3, 0.9), (1, 0.2, 0.1, 0.5)], [(0, 0.75), (0.6, 0.18), (1, 0)]),
                            t=tr(s=(100, 70)))],
          ks(p=(CX, CY + 10), s=keys((0, [96, 96]), (120, [106, 106]), (240, [96, 96])))))

anim = {"v": "5.7.4", "fr": FR, "ip": 0, "op": OP, "w": W, "h": H, "nm": "starfold", "ddd": 0, "assets": [],
        "layers": layers,
        "fonts": {"list": [{"fName": "Inter-Bold", "fFamily": "Inter", "fStyle": "Bold", "ascent": 72.7, "origin": 0}]}}
with open(out, "w", newline="\n") as f:
    json.dump(anim, f, separators=(",", ":"))
    f.write("\n")
