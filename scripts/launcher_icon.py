"""The SJK Launcher's icon: Sun JK's 3D starburst emblem with the launcher's gold
Play button as a badge at its bottom right, so the launcher and the game read as one
family and still differ in a taskbar.

    python scripts/launcher_icon.py <SJK repository> <out dir>

Reads SJK's assets/branding/sjk-logo-512.png, icon-64.png and sjk.ico (the starburst
rendered from its 3D model, scripts/logo3d in SJK, each icon size already shrunk and
sharpened for its size) and writes <out dir>/launcher-icon.png (512) and
launcher-icon.ico (16 to 256), plus sjk-launcher-icon.png (64), the copy SJK keeps in
assets/branding for messages sent from the launcher's chat window. Copy
sjk-logo-512.png from SJK as the launcher's emblem alongside. Needs Pillow.
"""

import sys
from pathlib import Path

from PIL import Image, ImageDraw

SPACE = (0x06, 0x0A, 0x14)
SKY = (0x12, 0x22, 0x44)
GOLD = (0xE8, 0xB8, 0x4A)
GOLD_BRIGHT = (0xFF, 0xD9, 0x7A)
SUPERSAMPLE = 8
ICO_SIZES = (16, 20, 24, 32, 40, 48, 64, 96, 128, 256)


def mix(a, b, t):
    return tuple(round(x + (y - x) * t) for x, y in zip(a, b))


def vertical(size, top, bottom):
    """A square filled from `top` to `bottom`."""
    image = Image.new("RGBA", (size, size))
    draw = ImageDraw.Draw(image)
    for y in range(size):
        draw.line([(0, y), (size, y)], fill=mix(top, bottom, y / max(size - 1, 1)) + (255,))
    return image


def disc(size, cx, cy, r):
    mask = Image.new("L", (size, size), 0)
    ImageDraw.Draw(mask).ellipse([cx - r, cy - r, cx + r, cy + r], fill=255)
    return mask


def badge(size):
    """The Play badge for an icon of `size` pixels: a gold disc with a navy play mark
    and a dark rim, so it stands off the gold blades. Small icons get a bigger badge,
    or the mark is lost."""
    big = size * SUPERSAMPLE
    share = 0.50 if size <= 24 else 0.44 if size <= 48 else 0.40
    r = big * share / 2
    cx = cy = big - r - big * 0.01
    out = Image.new("RGBA", (big, big), (0, 0, 0, 0))
    out.paste(Image.new("RGBA", (big, big), SPACE + (255,)), mask=disc(big, cx, cy, r))
    out.paste(vertical(big, GOLD_BRIGHT, GOLD), mask=disc(big, cx, cy, r * 0.86))
    play = Image.new("L", (big, big), 0)
    # Set a little right of centre so it looks centred.
    points = [(-0.30, -0.40), (-0.30, 0.40), (0.42, 0.0)]
    ImageDraw.Draw(play).polygon([(cx + x * r, cy + y * r) for x, y in points], fill=255)
    out.paste(vertical(big, SKY, SPACE), mask=play)
    return out.resize((size, size), Image.LANCZOS)


def with_badge(emblem):
    out = emblem.convert("RGBA").copy()
    out.alpha_composite(badge(out.size[0]))
    return out


def main(sjk, out_dir):
    branding = Path(sjk) / "assets" / "branding"
    out_dir = Path(out_dir)
    with_badge(Image.open(branding / "sjk-logo-512.png")).save(out_dir / "launcher-icon.png")
    with_badge(Image.open(branding / "icon-64.png")).save(out_dir / "sjk-launcher-icon.png")
    ico = Image.open(branding / "sjk.ico")
    frames = []
    for size in ICO_SIZES:
        ico.size = (size, size)
        frames.append(with_badge(ico.copy()))
    frames[-1].save(
        out_dir / "launcher-icon.ico",
        sizes=[f.size for f in frames],
        append_images=frames[:-1],
    )


if __name__ == "__main__":
    if len(sys.argv) < 3:
        sys.exit(__doc__)
    main(sys.argv[1], sys.argv[2])
