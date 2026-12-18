"""Generates the Custom Discord RPC virus-style logo and Windows icon assets."""

from __future__ import annotations

import math
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parent.parent
ASSETS = ROOT / "assets"
SIZE = 1024
SS = 3  # Supersampling factor for smooth anti-aliased edges
S = SIZE * SS
C = S / 2

BG_DARK = (24, 25, 29, 255)
PANEL = (32, 34, 37, 255)
CORE_OUTER = (60, 52, 190, 255)
CORE_MID = (88, 101, 242, 255)
CORE_LIGHT = (126, 138, 255, 255)
CORE_DETAIL = (45, 39, 140, 255)
NEON_GREEN = (87, 242, 135, 255)
NEON_CYAN = (56, 189, 248, 255)
NEON_PINK = (235, 69, 158, 255)
WHITE = (255, 255, 255, 255)


def sc(value: float) -> float:
    return value * S


def mix_white(color: tuple[int, int, int, int], amount: float) -> tuple[int, int, int, int]:
    return (
        int(color[0] + (255 - color[0]) * amount),
        int(color[1] + (255 - color[1]) * amount),
        int(color[2] + (255 - color[2]) * amount),
        255,
    )


def rounded_mask(size: int, radius: int) -> Image.Image:
    mask = Image.new("L", (size, size), 0)
    ImageDraw.Draw(mask).rounded_rectangle(
        [0, 0, size - 1, size - 1], radius=radius, fill=255
    )
    return mask


def radial_glow(size: int, color: tuple[int, int, int, int], radius: float) -> Image.Image:
    layer = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    draw = ImageDraw.Draw(layer)
    draw.ellipse(
        [C - radius, C - radius, C + radius, C + radius],
        fill=color,
    )
    return layer.filter(ImageFilter.GaussianBlur(radius * 0.42))


def draw_spike(
    layer: ImageDraw.ImageDraw,
    angle: float,
    inner_r: float,
    outer_r: float,
    color: tuple[int, int, int, int],
    knob_scale: float = 1.0,
) -> None:
    ca, sa = math.cos(angle), math.sin(angle)
    x1, y1 = C + sc(inner_r) * ca, C + sc(inner_r) * sa
    x2, y2 = C + sc(outer_r) * ca, C + sc(outer_r) * sa

    stalk_w = sc(0.040)
    layer.line([(x1, y1), (x2, y2)], fill=color, width=int(stalk_w))
    layer.ellipse(
        [x1 - stalk_w / 2, y1 - stalk_w / 2, x1 + stalk_w / 2, y1 + stalk_w / 2],
        fill=color,
    )

    knob_r = sc(0.056) * knob_scale
    layer.ellipse([x2 - knob_r, y2 - knob_r, x2 + knob_r, y2 + knob_r], fill=color)

    # Lighter highlight on each knob for a glossy neon look.
    hl_r = knob_r * 0.42
    hx = x2 - knob_r * 0.28
    hy = y2 - knob_r * 0.30
    layer.ellipse(
        [hx - hl_r, hy - hl_r, hx + hl_r, hy + hl_r],
        fill=mix_white(color, 0.55),
    )


def draw_particle(layer: ImageDraw.ImageDraw) -> None:
    # 12 spikes alternating in length and neon colour.
    colors = [NEON_GREEN, NEON_CYAN, NEON_PINK]
    count = 12
    for index in range(count):
        angle = -math.pi / 2 + index * (2 * math.pi / count)
        long_spike = index % 2 == 0
        color = colors[index % len(colors)]
        draw_spike(
            layer,
            angle,
            inner_r=0.165,
            outer_r=0.345 if long_spike else 0.300,
            color=color,
            knob_scale=1.0 if long_spike else 0.86,
        )

    # Core outline and layered gradient-like discs.
    layer.ellipse(
        [C - sc(0.215), C - sc(0.215), C + sc(0.215), C + sc(0.215)],
        fill=(14, 15, 20, 255),
    )
    layer.ellipse(
        [C - sc(0.198), C - sc(0.198), C + sc(0.198), C + sc(0.198)],
        fill=CORE_OUTER,
    )
    layer.ellipse(
        [C - sc(0.186), C - sc(0.186), C + sc(0.186), C + sc(0.186)],
        fill=CORE_MID,
    )
    layer.ellipse(
        [C - sc(0.158), C - sc(0.158) - sc(0.012), C + sc(0.150), C + sc(0.150) - sc(0.012)],
        fill=CORE_LIGHT,
    )
    layer.ellipse(
        [C - sc(0.132), C - sc(0.132) + sc(0.010), C + sc(0.132), C + sc(0.132) + sc(0.010)],
        fill=CORE_MID,
    )

    # Glossy arc highlight near the upper-left of the core.
    layer.arc(
        [C - sc(0.178), C - sc(0.178), C + sc(0.178), C + sc(0.178)],
        start=205,
        end=285,
        fill=(174, 184, 255, 255),
        width=int(sc(0.018)),
    )

    # Gamepad silhouette inside the core.
    body_y = C + sc(0.005)
    layer.rounded_rectangle(
        [C - sc(0.105), body_y - sc(0.052), C + sc(0.105), body_y + sc(0.033)],
        radius=int(sc(0.038)),
        fill=WHITE,
    )
    # Left and right grips.
    layer.ellipse(
        [C - sc(0.122), body_y - sc(0.018), C - sc(0.040), body_y + sc(0.094)],
        fill=WHITE,
    )
    layer.ellipse(
        [C + sc(0.040), body_y - sc(0.018), C + sc(0.122), body_y + sc(0.094)],
        fill=WHITE,
    )
    # Bridge fill to hide seam between grips and body.
    layer.rounded_rectangle(
        [C - sc(0.070), body_y - sc(0.030), C + sc(0.070), body_y + sc(0.040)],
        radius=int(sc(0.022)),
        fill=WHITE,
    )

    # D-pad cutout on the left.
    dpad_x = C - sc(0.060)
    dpad_y = body_y - sc(0.006)
    arm = sc(0.017)
    length = sc(0.042)
    layer.rounded_rectangle(
        [dpad_x - length / 2, dpad_y - arm / 2, dpad_x + length / 2, dpad_y + arm / 2],
        radius=int(sc(0.005)),
        fill=CORE_OUTER,
    )
    layer.rounded_rectangle(
        [dpad_x - arm / 2, dpad_y - length / 2, dpad_x + arm / 2, dpad_y + length / 2],
        radius=int(sc(0.005)),
        fill=CORE_OUTER,
    )

    # Face buttons on the right.
    btn_r = sc(0.014)
    for dx, dy in ((0.055, -0.016), (0.079, -0.001), (0.055, 0.014)):
        bx, by = C + sc(dx), body_y + sc(dy)
        layer.ellipse([bx - btn_r, by - btn_r, bx + btn_r, by + btn_r], fill=CORE_OUTER)


def build_logo() -> Image.Image:
    canvas = Image.new("RGBA", (S, S), (0, 0, 0, 0))

    # Rounded dark square background.
    bg = Image.new("RGBA", (S, S), PANEL)
    bg_draw = ImageDraw.Draw(bg)
    bg_draw.rectangle([0, 0, S, S], fill=BG_DARK)

    # Ambient background glow.
    bg.alpha_composite(radial_glow(S, (88, 101, 242, 95), sc(0.42)))
    bg.alpha_composite(radial_glow(S, (87, 242, 135, 45), sc(0.34)).transpose(Image.Transpose.FLIP_LEFT_RIGHT))

    # Fine grid lines for a subtle digital feel.
    grid = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    grid_draw = ImageDraw.Draw(grid)
    step = int(sc(0.055))
    for pos in range(0, S, step):
        grid_draw.line([(pos, 0), (pos, S)], fill=(255, 255, 255, 9), width=max(1, SS // 2))
        grid_draw.line([(0, pos), (S, pos)], fill=(255, 255, 255, 9), width=max(1, SS // 2))
    bg.alpha_composite(grid)

    # Glow pass for the particle.
    glow_layer = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    draw_particle(ImageDraw.Draw(glow_layer))
    glow_layer = glow_layer.filter(ImageFilter.GaussianBlur(sc(0.032)))
    bg.alpha_composite(glow_layer)

    # Crisp particle pass.
    particle = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    draw_particle(ImageDraw.Draw(particle))
    bg.alpha_composite(particle)

    # Vignette-ish inner border.
    border = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    border_draw = ImageDraw.Draw(border)
    border_draw.rounded_rectangle(
        [int(sc(0.012)), int(sc(0.012)), S - int(sc(0.012)), S - int(sc(0.012))],
        radius=int(sc(0.205)),
        outline=(255, 255, 255, 42),
        width=max(2, int(sc(0.007))),
    )
    bg.alpha_composite(border)

    canvas.alpha_composite(bg)
    canvas.putalpha(rounded_mask(S, int(sc(0.22))))
    return canvas.resize((SIZE, SIZE), Image.Resampling.LANCZOS)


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
