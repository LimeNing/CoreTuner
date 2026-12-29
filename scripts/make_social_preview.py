"""Render the 1280x640 GitHub social preview card for CoreTuner.

The card mirrors the 1.0.1 design language in docs/DESIGN.md: pale aurora canvas,
frosted screenshot card, blue accent, near-black ink. It uses the real app
screenshot (docs/images/hero.png); nothing is fabricated.

Usage:  python scripts/make_social_preview.py
Then upload docs/images/social-preview.png manually at
GitHub -> Settings -> General -> Social preview (GitHub exposes no API for it).
"""
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter, ImageFont

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "docs" / "images" / "social-preview.png"
SHOT = ROOT / "docs" / "images" / "hero.png"

W, H = 1280, 640
INK = (29, 29, 31, 255)
MUTED = (110, 110, 115, 255)
ACCENT = (0, 102, 204, 255)
BODY = (51, 51, 51, 255)


def font(name: str, size: int) -> ImageFont.FreeTypeFont | ImageFont.ImageFont:
    for cand in (f"C:/Windows/Fonts/{name}", f"/Library/Fonts/{name}"):
        try:
            return ImageFont.truetype(cand, size)
        except OSError:
            continue
    return ImageFont.load_default()


def aurora() -> Image.Image:
    base = Image.new("RGBA", (W, H), (238, 241, 246, 255))
    glows = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    g = ImageDraw.Draw(glows)
    g.ellipse((-260, -300, 600, 380), fill=(160, 196, 255, 190))
    g.ellipse((760, -320, 1520, 360), fill=(206, 190, 255, 170))
    g.ellipse((280, 380, 1220, 900), fill=(170, 228, 227, 160))
    glows = glows.filter(ImageFilter.GaussianBlur(130))
    base.alpha_composite(glows)
    return base


def screenshot_card(width: int, radius: int = 24) -> Image.Image:
    shot = Image.open(SHOT).convert("RGBA")
    height = round(width * shot.height / shot.width)
    shot = shot.resize((width, height), Image.LANCZOS)
    mask = Image.new("L", (width, height), 0)
    ImageDraw.Draw(mask).rounded_rectangle((0, 0, width - 1, height - 1), radius, fill=255)
    shot.putalpha(mask)
    return shot


def main() -> None:
    img = aurora()
    draw = ImageDraw.Draw(img)

    # ---- left: brand copy -------------------------------------------------
    draw.text((72, 168), "WINDOWS PERFORMANCE UTILITY", font=font("seguisb.ttf", 16), fill=ACCENT)
    draw.text((68, 192), "CoreTuner", font=font("segoeuib.ttf", 96), fill=INK)
    draw.text((72, 322), "CPU core parking, topology-aware P/E CPU Set", font=font("segoeui.ttf", 22), fill=BODY)
    draw.text((72, 354), "scheduling and process whitelist tools.", font=font("segoeui.ttf", 22), fill=BODY)
    draw.line((72, 418, 392, 418), fill=(210, 210, 215, 255), width=1)
    draw.text((72, 444), "github.com/LimeNing/CoreTuner", font=font("seguisb.ttf", 19), fill=MUTED)
    draw.text((72, 478), "Rust · Tauri · Windows 10/11 · MIT", font=font("segoeui.ttf", 15), fill=MUTED)

    # version pill
    pill_text = "v1.0.1"
    fpill = font("seguisb.ttf", 15)
    tw = draw.textlength(pill_text, font=fpill)
    draw.rounded_rectangle((72, 524, 72 + tw + 34, 556), radius=16, fill=(0, 102, 204, 255))
    draw.text((72 + 17, 530), pill_text, font=fpill, fill=(255, 255, 255, 255))

    # ---- right: real screenshot in a glass card ---------------------------
    card_w = 616
    shot = screenshot_card(card_w)
    x = W - card_w - 64
    y = (H - shot.height) // 2

    # soft neutral shadow
    shadow = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    sd = ImageDraw.Draw(shadow)
    sd.rounded_rectangle((x - 6, y + 16, x + card_w + 6, y + shot.height + 20), 30, fill=(31, 42, 68, 60))
    shadow = shadow.filter(ImageFilter.GaussianBlur(26))
    img.alpha_composite(shadow)

    # frosted mat behind the screenshot
    mat = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    md = ImageDraw.Draw(mat)
    md.rounded_rectangle((x - 14, y - 14, x + card_w + 14, y + shot.height + 14), 34,
                         fill=(255, 255, 255, 150), outline=(255, 255, 255, 220), width=2)
    mat = mat.filter(ImageFilter.GaussianBlur(0.4))
    img.alpha_composite(mat)

    img.alpha_composite(shot, (x, y))

    # thin white highlight edge on the screenshot
    draw = ImageDraw.Draw(img)
    draw.rounded_rectangle((x, y, x + card_w - 1, y + shot.height - 1), 24,
                           outline=(255, 255, 255, 235), width=2)

    img.convert("RGB").save(OUT, "PNG", optimize=True)
    print(f"wrote {OUT} ({img.width}x{img.height})")


if __name__ == "__main__":
    main()
