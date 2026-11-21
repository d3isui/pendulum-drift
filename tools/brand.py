#!/usr/bin/env python3
"""Generates Pendulum Drift's brand assets into assets/branding/.

The mark: one pivot, three nested pendulum arcs, three bobs that have drifted to
different points of their swing — the whole app in one glyph.
The wordmark is set in Ubuntu Light (the app's UI typeface), converted to outlines.

Needs: fonttools, rsvg-convert, ImageMagick (`convert`). Run from the repo root:
    python3 tools/brand.py
"""
import math
import os
import subprocess
import sys

from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.ttLib import TTFont

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, "assets", "branding")
FONT = os.environ.get("BRAND_FONT") or next(
    os.path.join(d, "Ubuntu-Light.ttf")
    for d in [os.path.join(ROOT, "assets", "fonts")]
    + [
        os.path.join(os.path.expanduser("~/.cargo/registry/src"), r, c, "fonts")
        for r in os.listdir(os.path.expanduser("~/.cargo/registry/src"))
        for c in os.listdir(os.path.join(os.path.expanduser("~/.cargo/registry/src"), r))
        if c.startswith("epaint_default_fonts")
    ]
    if os.path.exists(os.path.join(d, "Ubuntu-Light.ttf"))
)

# ---- brand palette ("Aurora")
INK = "#070B16"
INK_2 = "#0E1830"
TEAL = "#3DF5C8"
BLUE = "#46B4FF"
VIOLET = "#A77BFF"
MIST = "#C9D6EA"

# ---- mark geometry (unit square, y down) — mirrored exactly in src/brand.rs
PIVOT = (0.5, 0.17)
ARCS = [  # (radius, bob angle in degrees from straight down, colour)
    (0.27, -26.0, TEAL),
    (0.43, 7.0, BLUE),
    (0.59, 31.0, VIOLET),
]
SPAN = 38.0  # each arc spans ±SPAN degrees
BOB_R = 0.047
PIVOT_R = 0.024
ARC_W = 0.016
STRING_W = 0.008


def pt(r, deg):
    a = math.radians(deg)
    return PIVOT[0] + r * math.sin(a), PIVOT[1] + r * math.cos(a)


def mark_svg(size, x0=0.0, y0=0.0, mono=None, guide_opacity=0.32, string_opacity=0.38, glow=True, uid="m"):
    """SVG fragment drawing the mark into a `size` square at (x0, y0)."""
    s = size
    parts = []
    if glow and mono is None:
        parts.append(
            f'<defs><filter id="{uid}g" x="-50%" y="-50%" width="200%" height="200%">'
            f'<feGaussianBlur stdDeviation="{s * 0.018:.2f}" result="b"/>'
            f'<feMerge><feMergeNode in="b"/><feMergeNode in="SourceGraphic"/></feMerge></filter></defs>'
        )
    for r, ang, col in ARCS:
        c = mono or col
        a0 = pt(r, -SPAN)
        a1 = pt(r, SPAN)
        parts.append(
            f'<path d="M{x0 + a0[0] * s:.2f},{y0 + a0[1] * s:.2f} A{r * s:.2f},{r * s:.2f} 0 0 0 {x0 + a1[0] * s:.2f},{y0 + a1[1] * s:.2f}" '
            f'fill="none" stroke="{c}" stroke-opacity="{guide_opacity}" stroke-width="{ARC_W * s:.2f}" stroke-linecap="round"/>'
        )
    px, py = x0 + PIVOT[0] * s, y0 + PIVOT[1] * s
    for r, ang, col in ARCS:
        c = mono or col
        bx, by = pt(r, ang)
        parts.append(
            f'<line x1="{px:.2f}" y1="{py:.2f}" x2="{x0 + bx * s:.2f}" y2="{y0 + by * s:.2f}" '
            f'stroke="{c}" stroke-opacity="{string_opacity}" stroke-width="{STRING_W * s:.2f}" stroke-linecap="round"/>'
        )
    parts.append(f'<circle cx="{px:.2f}" cy="{py:.2f}" r="{PIVOT_R * s:.2f}" fill="{mono or MIST}"/>')
    flt = f' filter="url(#{uid}g)"' if glow and mono is None else ""
    parts.append(f"<g{flt}>")
    for r, ang, col in ARCS:
        bx, by = pt(r, ang)
        parts.append(f'<circle cx="{x0 + bx * s:.2f}" cy="{y0 + by * s:.2f}" r="{BOB_R * s:.2f}" fill="{mono or col}"/>')
    parts.append("</g>")
    return "".join(parts)


# ---- wordmark as outlines
_font = TTFont(FONT)
_gs = _font.getGlyphSet()
_cmap = _font.getBestCmap()
_upm = _font["head"].unitsPerEm
_hmtx = _font["hmtx"]


def text_path(text, x, baseline, size, tracking=0.0):
    """Returns (svg path d, advance width) for `text` set at `size` px with tracking in em."""
    scale = size / _upm
    ds = []
    cx = x
    for ch in text:
        g = _cmap.get(ord(ch))
        adv = _hmtx[g][0] * scale if g else size * 0.3
        if g and ch != " ":
            pen = SVGPathPen(_gs)
            tp = TransformPen(pen, (scale, 0, 0, -scale, cx, baseline))
            _gs[g].draw(tp)
            ds.append(pen.getCommands())
        cx += adv + tracking * size
    return " ".join(ds), cx - x - tracking * size


def svg(w, h, body, bg=None):
    rect = f'<rect width="{w}" height="{h}" fill="{bg}"/>' if bg else ""
    return f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">{rect}{body}</svg>\n'


def write(name, content):
    path = os.path.join(OUT, name)
    with open(path, "w") as f:
        f.write(content)
    return path


def png(svg_path, out_name, w, h=None):
    out = os.path.join(OUT, out_name)
    cmd = ["rsvg-convert", "-w", str(w)]
    if h:
        cmd += ["-h", str(h)]
    subprocess.run(cmd + ["-o", out, svg_path], check=True)
    return out


def main():
    os.makedirs(OUT, exist_ok=True)

    # 1. the mark
    write("mark.svg", svg(256, 256, mark_svg(256)))
    write("mark-mono.svg", svg(256, 256, mark_svg(256, mono="currentColor", glow=False, guide_opacity=0.35, string_opacity=0.45)))

    # 2. app icon: the mark on a softly lit ink tile
    tile = (
        '<defs><radialGradient id="tg" cx="50%" cy="38%" r="70%">'
        f'<stop offset="0" stop-color="{INK_2}"/><stop offset="1" stop-color="{INK}"/></radialGradient></defs>'
        '<rect x="8" y="8" width="240" height="240" rx="56" fill="url(#tg)"/>'
        '<rect x="8.5" y="8.5" width="239" height="239" rx="55.5" fill="none" stroke="#ffffff" stroke-opacity="0.06"/>'
        + mark_svg(200, 28, 30, uid="i")
    )
    icon = write("app-icon.svg", svg(256, 256, tile))
    for s in (16, 24, 32, 48, 64, 128, 256, 512, 1024):
        png(icon, f"app-icon-{s}.png", s)
    subprocess.run(
        ["convert"] + [os.path.join(OUT, f"app-icon-{s}.png") for s in (16, 24, 32, 48, 64, 128, 256)]
        + [os.path.join(OUT, "app-icon.ico")],
        check=True,
    )

    # 3. horizontal lockup (mark + wordmark) for dark and light backgrounds
    for variant, word_col, sub in (("dark", MIST, "#7F8FAD"), ("light", "#1A2238", "#5A6680")):
        d, w = text_path("PENDULUM DRIFT", 0, 0, 46, tracking=0.22)
        W = int(96 + 28 + w + 24)
        body = mark_svg(96, 8, 4, uid="l" + variant)
        body += f'<path d="{text_path("PENDULUM DRIFT", 132, 68, 46, tracking=0.22)[0]}" fill="{word_col}"/>'
        write(f"lockup-{variant}.svg", svg(W, 104, body))
    png(os.path.join(OUT, "lockup-dark.svg"), "lockup-dark.png", 1200)

    # 4. README banner
    W, H = 1280, 420
    tag = "A generative ambient music machine"
    tag2 = "pendulums drift apart, then find each other again"
    d_name, w_name = text_path("PENDULUM DRIFT", 0, 0, 58, tracking=0.24)
    d_tag, w_tag = text_path(tag, 0, 0, 25, tracking=0.03)
    d_tag2, w_tag2 = text_path(tag2, 0, 0, 25, tracking=0.03)
    banner = (
        '<defs>'
        f'<linearGradient id="bg" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{INK}"/><stop offset="1" stop-color="#0A1222"/></linearGradient>'
        f'<radialGradient id="g1" cx="50%" cy="40%" r="50%"><stop offset="0" stop-color="{BLUE}" stop-opacity="0.16"/><stop offset="1" stop-color="{BLUE}" stop-opacity="0"/></radialGradient>'
        f'<radialGradient id="g2" cx="22%" cy="80%" r="40%"><stop offset="0" stop-color="{TEAL}" stop-opacity="0.08"/><stop offset="1" stop-color="{TEAL}" stop-opacity="0"/></radialGradient>'
        f'<radialGradient id="g3" cx="80%" cy="20%" r="40%"><stop offset="0" stop-color="{VIOLET}" stop-opacity="0.10"/><stop offset="1" stop-color="{VIOLET}" stop-opacity="0"/></radialGradient>'
        '</defs>'
        f'<rect width="{W}" height="{H}" rx="18" fill="url(#bg)"/>'
        f'<rect width="{W}" height="{H}" rx="18" fill="url(#g1)"/><rect width="{W}" height="{H}" rx="18" fill="url(#g2)"/><rect width="{W}" height="{H}" rx="18" fill="url(#g3)"/>'
    )
    # faint wave of tiny bobs across the banner (a pendulum wave frozen mid-drift)
    n = 48
    for i in range(n):
        x = 60 + i * (W - 120) / (n - 1)
        ph = i * 0.21
        y = 352 + math.cos(ph * 2.3) * 16
        col = [TEAL, BLUE, VIOLET][i * 3 // n]
        banner += f'<circle cx="{x:.1f}" cy="{y:.1f}" r="2.2" fill="{col}" fill-opacity="{0.25 + 0.2 * math.cos(ph):.2f}"/>'
    banner += mark_svg(150, W / 2 - 75, 34, uid="b")
    banner += f'<path transform="translate({(W - w_name) / 2:.1f},242)" d="{d_name}" fill="{MIST}"/>'
    banner += f'<path transform="translate({(W - w_tag) / 2:.1f},290)" d="{d_tag}" fill="#8A9AB8"/>'
    banner += f'<path transform="translate({(W - w_tag2) / 2:.1f},322)" d="{d_tag2}" fill="#5F6E8C"/>'
    b = write("banner.svg", svg(W, H, banner))
    png(b, "banner.png", W * 2)

    # 5. GitHub social preview (1280×640)
    W, H = 1280, 640
    sp = banner.replace(f'width="{1280}" height="{420}"', f'width="{W}" height="{H}"')
    social = (
        '<defs>'
        f'<linearGradient id="sbg" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{INK}"/><stop offset="1" stop-color="#0A1222"/></linearGradient>'
        f'<radialGradient id="sg" cx="50%" cy="42%" r="55%"><stop offset="0" stop-color="{BLUE}" stop-opacity="0.16"/><stop offset="1" stop-color="{BLUE}" stop-opacity="0"/></radialGradient>'
        '</defs>'
        f'<rect width="{W}" height="{H}" fill="url(#sbg)"/><rect width="{W}" height="{H}" fill="url(#sg)"/>'
        + mark_svg(220, W / 2 - 110, 70, uid="s")
        + f'<path transform="translate({(W - w_name * 1.15) / 2:.1f},390) scale(1.15)" d="{d_name}" fill="{MIST}"/>'
        + f'<path transform="translate({(W - w_tag) / 2:.1f},450)" d="{d_tag}" fill="#8A9AB8"/>'
        + f'<path transform="translate({(W - w_tag2) / 2:.1f},484)" d="{d_tag2}" fill="#5F6E8C"/>'
    )
    del sp
    s = write("social-preview.svg", svg(W, H, social))
    png(s, "social-preview.png", W)

    print("Wrote assets to", OUT)
    for f in sorted(os.listdir(OUT)):
        print("  ", f)


if __name__ == "__main__":
    sys.exit(main())
