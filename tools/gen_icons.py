"""Generate studio-grade application icons and crisp 32px tray icons.

Run with:
    python tools/gen_icons.py
"""

from pathlib import Path
from PIL import Image, ImageChops, ImageDraw, ImageFilter, ImageFont

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "src-tauri" / "icons"
PREVIEW = ROOT / "tmp" / "codex-design-refine-20261201" / "brand-icons.png"


def gradient(size: int, stops: list[tuple[float, tuple[int, int, int, int]]]) -> Image.Image:
    h = size
    strip = Image.new("RGBA", (1, h))
    for y in range(h):
        t = y / max(1, h - 1)
        lo, hi = stops[0], stops[-1]
        for i in range(len(stops) - 1):
            if stops[i][0] <= t <= stops[i + 1][0]:
                lo, hi = stops[i], stops[i + 1]
                break
        span = max(1e-6, hi[0] - lo[0])
        f = min(1.0, max(0.0, (t - lo[0]) / span))
        color = tuple(round(lo[1][c] + (hi[1][c] - lo[1][c]) * f) for c in range(4))
        strip.putpixel((0, y), color)
    return strip.resize((size, size), Image.NEAREST)


def mask(size: int, box: tuple[float, float, float, float], radius: float) -> Image.Image:
    m = Image.new("L", (size, size), 0)
    ImageDraw.Draw(m).rounded_rectangle(box, radius=radius, fill=255)
    return m


def ellipse_mask(size: int, box: tuple[float, float, float, float]) -> Image.Image:
    m = Image.new("L", (size, size), 0)
    ImageDraw.Draw(m).ellipse(box, fill=255)
    return m


def blur(m: Image.Image, radius: float) -> Image.Image:
    return m.filter(ImageFilter.GaussianBlur(radius))


def paint(base: Image.Image, layer: Image.Image) -> Image.Image:
    return Image.alpha_composite(base, layer)


def clipped(layer: Image.Image, m: Image.Image) -> Image.Image:
    return Image.composite(layer, Image.new("RGBA", layer.size, (0, 0, 0, 0)), m)


def tint(m: Image.Image, color: tuple[int, int, int, int]) -> Image.Image:
    layer = Image.new("RGBA", m.size, color[:3] + (0,))
    layer.putalpha(m.point(lambda v: v * color[3] // 255))
    return layer


def orbit_mask(n: int, outer, inner, angle=28) -> Image.Image:
    ring = ImageChops.subtract(ellipse_mask(n, outer), ellipse_mask(n, inner))
    return ring.rotate(angle, Image.Resampling.BICUBIC)


def app_icon(px: int = 1024) -> Image.Image:
    """Lunivra: two nested light apertures on a dark glass tile."""
    n = 1024
    body = mask(n, (1, 1, n-2, n-2), 226)
    base = clipped(gradient(n, [(0, (53, 62, 76, 255)), (.5, (26, 34, 47, 255)), (1, (13, 21, 32, 255))]), body)
    ring = orbit_mask(n, (124, 254, 900, 770), (192, 312, 832, 712))
    inner = orbit_mask(n, (275, 360, 749, 664), (305, 387, 719, 637))
    color = gradient(n, [(0, (116, 176, 236, 255)), (.32, (141, 199, 241, 255)), (.62, (205, 212, 231, 255)), (1, (244, 177, 120, 255))])
    base = paint(base, clipped(blur(clipped(color, ring), 24), body))
    base = paint(base, clipped(color, ring))
    base = paint(base, clipped(color, inner))
    highlight = orbit_mask(n, (124, 254, 900, 770), (133, 262, 891, 762))
    base = paint(base, tint(highlight, (238, 249, 255, 190)))
    rim = Image.new('RGBA', (n, n))
    ImageDraw.Draw(rim).rounded_rectangle((2, 2, n-3, n-3), radius=224, outline=(239, 247, 255, 60), width=3)
    base = paint(base, rim)
    return base.resize((px, px), Image.Resampling.LANCZOS)


def tray_icon(mode: str, px: int = 32, light: bool = False) -> Image.Image:
    """Strong monochrome outer aperture; colour stays inside for legibility."""
    n = 256
    ink = (31, 40, 53, 255) if light else (240, 246, 252, 255)
    outer = orbit_mask(n, (18, 55, 238, 201), (49, 82, 207, 174))
    inner = orbit_mask(n, (82, 100, 174, 156), (98, 114, 158, 142))
    image = tint(outer, ink)
    accent = (65, 130, 177, 255) if light else (157, 207, 242, 255)
    image = paint(image, tint(inner, accent if mode == 'on' else ink[:3] + (145,)))
    if mode == 'offline':
        badge = Image.new('RGBA', (n, n))
        draw = ImageDraw.Draw(badge)
        draw.ellipse((177, 170, 239, 232), fill=(224, 92, 68, 255), outline=(255, 255, 255, 255), width=7)
        image = paint(image, badge)
    return image.resize((px, px), Image.Resampling.LANCZOS)


def add_tile(sheet: Image.Image, art: Image.Image, x: int, y: int, size: int, dark: bool) -> None:
    tile = Image.new("RGBA", (size, size), (22, 22, 26, 255) if dark else (238, 239, 243, 255))
    icon = art if art.size == (size, size) else art.resize((size, size), Image.LANCZOS)
    tile.alpha_composite(icon)
    sheet.paste(tile, (x, y), tile)


def preview(app: Image.Image, dark: dict[str, Image.Image], light: dict[str, Image.Image]) -> Image.Image:
    sheet = Image.new("RGBA", (1120, 660), (14, 14, 17, 255))
    draw = ImageDraw.Draw(sheet)
    try:
        lbl = ImageFont.truetype("C:/Windows/Fonts/segoeui.ttf", 13)
    except OSError:
        lbl = ImageFont.load_default()
    dim = (150, 148, 142, 255)

    draw.text((32, 18), "LUNIVRA · APP ICON (256 -> 16)", font=lbl, fill=dim)
    x, y = 32, 42
    for size in (256, 160, 96, 64, 48, 32, 16):
        add_tile(sheet, app, x, y, size, True)
        x += size + 20

    for row, (name, arts, dark_bg) in enumerate((("DARK TASKBAR", dark, True), ("LIGHT TASKBAR", light, False))):
        y = 325 + row * 165
        draw.text((32, y), f"TRAY · {name}", font=lbl, fill=dim)
        strip = Image.new("RGBA", (1056, 126), (22, 24, 28, 255) if dark_bg else (242, 243, 246, 255))
        sheet.paste(strip, (32, y + 22))
        x = 56
        for mode, art in arts.items():
            add_tile(sheet, art, x, y + 48, 32, dark_bg)
            zoom = art.resize((16, 16), Image.LANCZOS).resize((96, 96), Image.NEAREST)
            sheet.paste(zoom, (x + 54, y + 36), zoom)
            small = art.resize((16, 16), Image.LANCZOS)
            tile = Image.new("RGBA", (16, 16), (22, 24, 28, 255) if dark_bg else (242, 243, 246, 255))
            tile.alpha_composite(small)
            sheet.paste(tile, (x + 170, y + 72), tile)
            draw.text((x, y + 122), mode, font=lbl, fill=(150, 148, 142, 255) if dark_bg else (80, 84, 92, 255))
            x += 320
    return sheet


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    master = app_icon(1024)
    master.save(OUT / "icon.png")
    master.save(
        OUT / "icon.ico",
        sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)],
    )
    for px, fname in ((32, "32x32.png"), (128, "128x128.png"), (256, "128x128@2x.png")):
        master.resize((px, px), Image.LANCZOS).save(OUT / fname)

    dark = {m: tray_icon(m) for m in ("on", "off", "offline")}
    light = {m: tray_icon(m, light=True) for m in ("on", "off", "offline")}
    for m, img in dark.items():
        img.save(OUT / f"tray_{m}.png")
        light[m].save(OUT / f"tray_{m}_light.png")

    PREVIEW.parent.mkdir(parents=True, exist_ok=True)
    preview(master, dark, light).save(PREVIEW)
    print("Generated refined icons ->", OUT)


if __name__ == "__main__":
    main()
