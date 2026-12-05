"""Generate MoonDot's source app icon (1024x1024 PNG) with Pillow.

Run from the repository root:
    python scripts/generate_icon.py

Then regenerate the platform icon set with:
    pnpm tauri icon src-tauri/icons/app-icon.png
"""

from __future__ import annotations

import math
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter

SIZE = 1024
OUT = Path(__file__).resolve().parent.parent / "src-tauri" / "icons" / "app-icon.png"

TOP = (18, 32, 27)
BOTTOM = (43, 122, 102)
CREAM = (238, 247, 236)


def gradient(size: int) -> Image.Image:
    image = Image.new("RGB", (size, size))
    pixels = image.load()
    for y in range(size):
        t = y / (size - 1)
        eased = t * t * (3 - 2 * t)
        color = tuple(
            round(TOP[i] + (BOTTOM[i] - TOP[i]) * eased) for i in range(3)
        )
        for x in range(size):
            # Subtle diagonal light so the icon does not look flat.
            offset = int(10 * math.sin((x / size) * math.pi))
            pixels[x, y] = tuple(min(255, channel + offset) for channel in color)
    return image


def main() -> None:
    icon = gradient(SIZE).convert("RGBA")

    # Soft mint glow in the upper-left corner.
    glow = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    glow_draw = ImageDraw.Draw(glow)
    glow_draw.ellipse((-260, -300, 720, 540), fill=(111, 214, 184, 46))
    glow = glow.filter(ImageFilter.GaussianBlur(120))
    icon = Image.alpha_composite(icon, glow)

    # Rounded-square silhouette.
    mask = Image.new("L", (SIZE, SIZE), 0)
    ImageDraw.Draw(mask).rounded_rectangle((28, 28, SIZE - 28, SIZE - 28), 216, fill=255)
    rounded = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    rounded.paste(icon, (0, 0), mask)
    icon = rounded

    # Crescent: a cream disc with an offset disc punched out of it.
    crescent_mask = Image.new("L", (SIZE, SIZE), 0)
    draw = ImageDraw.Draw(crescent_mask)
    draw.ellipse((286, 300, 766, 780), fill=255)
    draw.ellipse((438, 226, 902, 690), fill=0)

    crescent = Image.new("RGBA", (SIZE, SIZE), CREAM + (255,))
    icon = Image.alpha_composite(icon, Image.composite(crescent, Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0)), crescent_mask))

    # The dot that makes it a MoonDot.
    dot = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    dot_draw = ImageDraw.Draw(dot)
    dot_draw.ellipse((806, 214, 880, 288), fill=CREAM + (255,))
    dot = dot.filter(ImageFilter.GaussianBlur(0.6))
    icon = Image.alpha_composite(icon, dot)

    OUT.parent.mkdir(parents=True, exist_ok=True)
    icon.save(OUT)
    print(f"wrote {OUT}")


if __name__ == "__main__":
    main()
