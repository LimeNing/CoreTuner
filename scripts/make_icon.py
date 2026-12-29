"""Render the Coreflow app icon and its platform sizes.

The upstream VuloB1/coreflow icon is a dark rounded square (#06222a) with three
stacked flat diamonds. This script keeps that composition and refines it:
  * white rounded background (#FFFFFF) with the in-app brand gold for the layers
    (bottom #A8842C, middle #F2C94C, top #F5D76E), matching the sidebar mark:
    contrast vs white 3.50 / 1.59 / 1.42, layer-to-layer 2.21 (mid/low) and
    1.12 (top/mid);
  * wider layer gap (88 -> 90 at 512) and the stack centered vertically;
  * rounded diamond corners (quadratic Bezier, 36-unit cut at 512) so the
    pointed tips become soft arcs while keeping the layered-diamond silhouette;
  * supersampled (4x) geometry with LANCZOS downsampling for clean edges.

Run from the repository root:  python scripts/make_icon.py
Outputs: icons/icon.png (512), icons/32x32.png, icons/icon.ico (16-256),
         docs/images/logo.png (256).
"""
import io
import math
import struct
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent.parent
ICONS = ROOT / "icons"
DOCS_IMAGES = ROOT / "docs" / "images"

WHITE_BG = "#FFFFFF"
CANVAS = 512
SUPERSAMPLE = 4
BG = WHITE_BG
LAYERS_BOTTOM_TO_TOP = ["#A8842C", "#F2C94C", "#F5D76E"]
CENTER_X = 256
HALF_W = 172
HALF_H = 86
LAYER_GAP = 90
CORNER_RADIUS = 76
LAYER_CORNER = 36.0
ICO_SIZES = [16, 24, 32, 48, 64, 128, 256]


def rounded_diamond(cx: float, cy: float, hw: float, hh: float, cut: float, steps: int = 12):
    """Diamond outline with rounded corners (quadratic Bezier at each tip)."""
    pts = [(cx, cy - hh), (cx + hw, cy), (cx, cy + hh), (cx - hw, cy)]
    out = []
    for i, p in enumerate(pts):
        prev, nxt = pts[(i - 1) % 4], pts[(i + 1) % 4]
        d1 = math.hypot(prev[0] - p[0], prev[1] - p[1])
        d2 = math.hypot(nxt[0] - p[0], nxt[1] - p[1])
        a = (p[0] + (prev[0] - p[0]) * cut / d1, p[1] + (prev[1] - p[1]) * cut / d1)
        b = (p[0] + (nxt[0] - p[0]) * cut / d2, p[1] + (nxt[1] - p[1]) * cut / d2)
        for k in range(steps + 1):
            t = k / steps
            x = (1 - t) ** 2 * a[0] + 2 * (1 - t) * t * p[0] + t ** 2 * b[0]
            y = (1 - t) ** 2 * a[1] + 2 * (1 - t) * t * p[1] + t ** 2 * b[1]
            out.append((x, y))
    return out


def render_base() -> Image.Image:
    """Draw the 512-unit design on a 2048 px canvas for supersampling."""
    s = CANVAS * SUPERSAMPLE
    scale = s / CANVAS
    im = Image.new("RGBA", (s, s), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    d.rounded_rectangle(
        [0, 0, s - 1, s - 1],
        radius=CORNER_RADIUS * scale,
        fill=BG,
    )
    for i, color in enumerate(LAYERS_BOTTOM_TO_TOP):
        # i=0 is the bottom (lowest, dark) layer: draw low layers first so the
        # bright top layer overlaps them, matching the original icon.
        cy = CANVAS / 2 + (1 - i) * LAYER_GAP
        pts = rounded_diamond(CENTER_X, cy, HALF_W, HALF_H, LAYER_CORNER)
        d.polygon([(x * scale, y * scale) for x, y in pts], fill=color)
    return im


def resize(base: Image.Image, size: int) -> Image.Image:
    return base.resize((size, size), Image.Resampling.LANCZOS)


def write_ico(path: Path, frames: list[tuple[int, Image.Image]]) -> None:
    """Write an ICO containing PNG-compressed RGBA frames (Vista+ / ico crate)."""
    pngs = []
    for size, frame in frames:
        buf = io.BytesIO()
        frame.save(buf, format="PNG", optimize=True)
        pngs.append((size, buf.getvalue()))
    header = struct.pack("<HHH", 0, 1, len(pngs))
    offset = 6 + 16 * len(pngs)
    entries = b""
    blobs = b""
    for size, png in pngs:
        dim = 0 if size >= 256 else size
        entries += struct.pack("<BBBBHHII", dim, dim, 0, 0, 1, 32, len(png), offset)
        offset += len(png)
        blobs += png
    path.write_bytes(header + entries + blobs)


def main() -> None:
    ICONS.mkdir(parents=True, exist_ok=True)
    DOCS_IMAGES.mkdir(parents=True, exist_ok=True)
    base = render_base()
    resize(base, 512).save(ICONS / "icon.png", optimize=True)
    resize(base, 32).save(ICONS / "32x32.png", optimize=True)
    resize(base, 256).save(DOCS_IMAGES / "logo.png", optimize=True)
    write_ico(ICONS / "icon.ico", [(size, resize(base, size)) for size in ICO_SIZES])
    print("wrote icons/icon.png, icons/32x32.png, icons/icon.ico, docs/images/logo.png")


if __name__ == "__main__":
    main()
