"""Check stable preview geometry and colors at 1024x681 CSS pixels, DPR 2.

Run on a gallery-smoke --shots directory with --all-dark. The measurements
are intentionally local to the component, so a large unchanged preview grid
cannot hide a missing label, gradient or control. These are regression checks
on the port. They cannot certify equivalence to an upstream composition.
"""
import argparse
from pathlib import Path

from PIL import Image, ImageChops


def ink(image):
    """Ignore the stage and its faint dots, counting high contrast ink."""
    background = Image.new("RGB", image.size, image.getpixel((0, 0)))
    red, green, blue = ImageChops.difference(image, background).split()
    contrast = ImageChops.lighter(ImageChops.lighter(red, green), blue)
    return contrast.point(lambda x: 255 if x > 64 else 0)


# Boundaries of high contrast content in the 2x viewport. The allowed
# variation covers edge antialiasing and fractional glyph positioning.
BOUNDS = {
    "button/usage": (934, 645, 1114, 717),
    "checkbox/usage": (859, 669, 1242, 697),
    "scroll-shadow/usage": (673, 484, 1354, 884),
    "typography/usage": (449, 356, 1572, 1008),
}


def check_box(mask, expected, tolerance=4):
    observed = mask.getbbox()
    if not observed or any(abs(x - y) > tolerance for x, y in zip(observed, expected)):
        raise ValueError(f"expected ink bounds {expected} ±{tolerance}, got {observed}")


def check(name, image):
    if image.size != (2048, 1362):
        raise ValueError(f"unexpected capture dimensions {image.size}")
    image = image.convert("RGB")
    mask = ink(image)
    if name in BOUNDS:
        check_box(mask, BOUNDS[name])
    if name == "typography/usage":
        # A mono or untracked heading can leave the overall bounds unchanged.
        check_box(mask.crop((0, 344, 2048, 439)), (453, 12, 1177, 68))
    elif name == "button/usage":
        # Require the light text inside the accent fill, in both themes.
        text = image.crop((956, 655, 1092, 707)).getchannel("R")
        count = sum(text.histogram()[160:])
        if not 500 <= count <= 1800:
            raise ValueError(f"unexpected button label area {count}")
    elif name.startswith("color-swatch-picker/"):
        # Sample the selected rose away from its checkmark and the final XL
        # lime swatch on its expected row. A shadow painted over the swatch
        # changes the former. An artificial width cap wraps the latter.
        at, expected = ((772, 640), (244, 63, 94)) if name.endswith("/controlled") else (
            (1360, 888), (132, 204, 22))
        actual = image.getpixel(at)
        if any(abs(a - b) > 1 for a, b in zip(actual, expected)):
            raise ValueError(f"expected swatch {expected} at {at}, got {actual}")
    elif name == "color-area/disabled":
        # Hue must vary at the top and converge to gray at zero saturation.
        for y, vivid in [(480, True), (898, False)]:
            for x in range(856, 1200, 64):
                pixel = image.getpixel((x, y))
                spread = max(pixel) - min(pixel)
                if (vivid and spread < 65) or (not vivid and spread > 10):
                    raise ValueError(f"unexpected saturation at {(x, y)}: {pixel}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("shots", type=Path)
    args = parser.parse_args()
    failures = []
    for name in [*BOUNDS, "color-area/disabled", "color-swatch-picker/controlled",
                 "color-swatch-picker/sizes"]:
        for theme in ("light", "dark"):
            path = args.shots / f"{name}-{theme}.png"
            try:
                with Image.open(path) as image:
                    check(name, image)
            except (OSError, ValueError) as error:
                failures.append(f"{path}: {error}")
    if failures:
        raise SystemExit("\n".join(failures))
    print("Light and dark visual regression checks passed")


if __name__ == "__main__":
    main()
