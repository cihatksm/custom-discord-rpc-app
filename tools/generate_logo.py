"""Generates the DRPC wordmark logo and Windows icon assets."""

from __future__ import annotations

import os
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter, ImageFont

ROOT = Path(__file__).resolve().parent.parent
ASSETS = ROOT / "assets"
SIZE = 1024
SS = 3  # Supersampling factor for crisp edges
S = SIZE * SS

BG_TOP = (27, 29, 38, 255)
BG_BOTTOM = (16, 17, 22, 255)
TEXT_STOPS = [
    (0.00, (139, 149, 255)),
    (0.48, (90, 216, 255)),
    (1.00, (87, 242, 135)),
]

FONT_CANDIDATES = [
    r"C:\Windows\Fonts\seguibl.ttf",
    r"C:\Windows\Fonts\arialbd.ttf",
    r"C:\Windows\Fonts\impact.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
    "/Library/Fonts/Arial Bold.ttf",
]


def sc(value: float) -> float:
    return value * S


def find_font(size: int) -> ImageFont.FreeTypeFont:
    for path in FONT_CANDIDATES:
        if os.path.exists(path):
            return ImageFont.truetype(path, size)
    return ImageFont.load_default()


def vertical_gradient(size: int, top: tuple[int, int, int, int], bottom: tuple[int, int, int, int]) -> Image.Image:
    strip = Image.new("RGBA", (1, size))
    draw = ImageDraw.Draw(strip)
    for y in range(size):
        t = y / max(1, size - 1)
        color = tuple(int(top[i] + (bottom[i] - top[i]) * t) for i in range(4))
        draw.point((0, y), fill=color)
    return strip.resize((size, size), Image.Resampling.BILINEAR)


def horizontal_stops(width: int, height: int, stops: list[tuple[float, tuple[int, int, int]]]) -> Image.Image:
    strip = Image.new("RGB", (width, 1))
    draw = ImageDraw.Draw(strip)
    for x in range(width):
        t = x / max(1, width - 1)
        for index in range(len(stops) - 1):
            t0, c0 = stops[index]
            t1, c1 = stops[index + 1]
            if t0 <= t <= t1:
                local = (t - t0) / max(1e-9, t1 - t0)
                color = tuple(int(c0[i] + (c1[i] - c0[i]) * local) for i in range(3))
                break
        else:
            color = stops[-1][1]
        draw.point((x, 0), fill=color)
    return strip.resize((width, height), Image.Resampling.BILINEAR)


def radial_glow(
    size: int,
    center: tuple[float, float],
    radius: float,
    color: tuple[int, int, int, int],
) -> Image.Image:
    layer = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    cx, cy = center
    ImageDraw.Draw(layer).ellipse(
        [cx - radius, cy - radius, cx + radius, cy + radius],
        fill=color,
    )
    return layer.filter(ImageFilter.GaussianBlur(radius * 0.45))


def build_logo() -> Image.Image:
    # Rounded-square dark background.
    bg = vertical_gradient(S, BG_TOP, BG_BOTTOM)
    bg.alpha_composite(radial_glow(S, (sc(0.18), sc(0.12)), sc(0.55), (88, 101, 242, 120)))
    bg.alpha_composite(radial_glow(S, (sc(0.86), sc(0.90)), sc(0.52), (87, 242, 135, 70)))
    bg.alpha_composite(radial_glow(S, (sc(0.55), sc(0.55)), sc(0.50), (56, 189, 248, 45)))

    # Subtle diagonal scan lines for a digital texture.
    texture = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    draw = ImageDraw.Draw(texture)
    spacing = int(sc(0.075))
    for offset in range(-S, S * 2, spacing):
        draw.line(
            [(offset, 0), (offset - S, S)],
            fill=(255, 255, 255, 8),
            width=max(1, SS // 2),
        )
    bg.alpha_composite(texture)

    # Fit the DRPC wordmark to most of the icon width.
    probe = find_font(100)
    probe_bbox = probe.getbbox("DRPC")
    probe_width = probe_bbox[2] - probe_bbox[0]
    target_width = sc(0.82)
    font_size = max(10, int(100 * target_width / probe_width))
    font = find_font(font_size)

    bbox = font.getbbox("DRPC")
    text_width = bbox[2] - bbox[0]
    text_height = bbox[3] - bbox[1]
    x = (S - text_width) / 2 - bbox[0]
    y = (S - text_height) / 2 - bbox[1] - sc(0.012)

    text_mask = Image.new("L", (S, S), 0)
    ImageDraw.Draw(text_mask).text((x, y), "DRPC", font=font, fill=255)

    gradient = horizontal_stops(S, S, TEXT_STOPS).convert("RGBA")

    # Neon glow pass behind the wordmark.
    glow_mask = text_mask.filter(ImageFilter.GaussianBlur(sc(0.040)))
    glow_alpha = glow_mask.point(lambda value: int(value * 0.80))
    glow_layer = gradient.copy()
    glow_layer.putalpha(glow_alpha)
    bg.alpha_composite(glow_layer)

    # Crisp gradient wordmark.
    bg.paste(gradient, (0, 0), text_mask)

    # Thin inner border highlight.
    border = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    ImageDraw.Draw(border).rounded_rectangle(
        [int(sc(0.012)), int(sc(0.012)), S - int(sc(0.012)), S - int(sc(0.012))],
        radius=int(sc(0.205)),
        outline=(255, 255, 255, 46),
        width=max(2, int(sc(0.007))),
    )
    bg.alpha_composite(border)

    # Rounded transparent corners.
    mask = Image.new("L", (S, S), 0)
    ImageDraw.Draw(mask).rounded_rectangle(
        [0, 0, S - 1, S - 1], radius=int(sc(0.22)), fill=255
    )
    bg.putalpha(mask)
    return bg.resize((SIZE, SIZE), Image.Resampling.LANCZOS)


def main() -> None:
    ASSETS.mkdir(parents=True, exist_ok=True)
    logo = build_logo()
    logo.save(ASSETS / "logo.png")

    icon_256 = logo.resize((256, 256), Image.Resampling.LANCZOS)
    icon_256.save(ASSETS / "icon.png")

    logo.save(
        ASSETS / "icon.ico",
        sizes=[(256, 256), (128, 128), (64, 64), (48, 48), (32, 32), (24, 24), (16, 16)],
    )
    print("Generated assets/logo.png, assets/icon.png, assets/icon.ico")


if __name__ == "__main__":
    main()
