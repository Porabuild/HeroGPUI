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
    "popover/custom-styles": (980, 669, 1068, 692),
    "popover/placement": (794, 566, 1264, 796),
    "popover/render-function": (934, 645, 1114, 717),
    "popover/with-arrow": (897, 669, 1160, 692),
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
    if name == "scroll-shadow/usage":
        # The first Inter 16/24 line ends at y=515 (exclusive) on both
        # renderers. The top differs by one pixel with antialiasing.
        first = mask.crop((662, 475, 1370, 528)).getbbox()
        if not first or first[3] != 40:
            raise ValueError(f"unexpected body text baseline {first}")
    elif name == "tag-group/with-remove-button":
        # Each custom remove target still responds when its SVG has no
        # explicit tint. Check the glyphs independently of the row labels.
        for x in (678, 800, 966, 1114):
            glyph = mask.crop((x - 12, 772, x + 12, 799))
            if glyph.histogram()[255] < 200:
                raise ValueError(f"missing custom remove icon near ({x}, 785)")
    elif name == "table/virtualization":
        # HeroUI's centered 304px tray starts at y=377 in this 2x stage.
        # The 42px heading and the next six complete rows are 84px each.
        # Centering text inside short padded cells lifts it by 3px.
        for top in range(461, 461 + 6 * 84, 84):
            label = mask.crop((20, top, 340, top + 80)).getbbox()
            if not label or label[1] not in (32, 33) or label[3] not in (54, 55):
                raise ValueError(f"virtual row at y={top} has unexpected name bounds {label}")
        # Separately check the first worker's name and role at the
        # rounded column boundary. The Rust tests check the tracks exactly.
        check_box(mask.crop((20, 461, 340, 541)), (22, 33, 183, 54), tolerance=1)
        check_box(mask.crop((698, 461, 1008, 541)), (22, 32, 263, 60), tolerance=1)
    elif name == "typography/usage":
        # A mono or untracked heading can leave the overall bounds unchanged.
        check_box(mask.crop((0, 344, 2048, 439)), (453, 12, 1177, 68))
    elif name == "checkbox/usage":
        # The default label and stage use neutral ink. Subpixel glyphs
        # introduce red and blue edges on the composited WebGPU canvas.
        red, green, blue = image.crop((891, 665, 1242, 702)).split()
        lightest = ImageChops.lighter(red, ImageChops.lighter(green, blue))
        darkest = ImageChops.darker(red, ImageChops.darker(green, blue))
        spread = ImageChops.difference(lightest, darkest).getextrema()[1]
        if spread > 12:
            raise ValueError(f"colored fringing on neutral label: {spread}")
    elif name in ("skeleton/usage", "skeleton/grid", "skeleton/single-shimmer"):
        # Compare to the same position in the dotted stage one tile multiple
        # above the group. Its pale fills fall below the general ink threshold.
        if name == "skeleton/usage":
            probes = [(1032, 681, True), (1032, 749, False)]
        else:
            # Three equal cells separated by two transparent 16 CSS px gaps.
            probes = [(620, 681, True), (827, 681, False), (1032, 681, True),
                      (1221, 681, False), (1418, 681, True)]
        for x, y, filled in probes:
            stage = image.getpixel((x, y - 352))
            pixel = image.getpixel((x, y))
            delta = max(abs(a - b) for a, b in zip(pixel, stage))
            if (delta > 4) != filled:
                expected = "placeholder" if filled else "transparent gap"
                raise ValueError(f"expected {expected} at {(x, y)}, got {pixel} over {stage}")
    elif name == "color-slider/vertical":
        # Sample both halves of the HSL track, away from the thumb.
        for y, expected in [(587, (255, 140, 140)), (778, (109, 0, 0))]:
            pixel = image.getpixel((1096, y))
            if any(abs(a - b) > 3 for a, b in zip(pixel, expected)):
                raise ValueError(f"wrong lightness interpolation at {y}: {pixel}")
    elif name == "color-slider/disabled":
        # The disabled thumb is neutral over a saturated cyan background.
        thumb = image.getpixel((1056, 705))
        ramp = image.getpixel((905, 705))
        if max(thumb) - min(thumb) > 8 or max(ramp) - min(ramp) < 100:
            raise ValueError(f"unexpected disabled thumb {thumb} or ramp {ramp}")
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
        # The 1px inset shade darkens the neutral floor. A theme border
        # brightens this edge in light mode and over-darkens it in dark mode.
        # The translucent plane shows the stage dots through its edge.
        # At 2x, (1024, 905) is a dot center. Probe the four adjacent
        # midpoints on the 32px grid, keeping both rows of the 1px inset.
        for x in (976, 1008, 1040, 1072):
            floor = image.getpixel((x, 901))
            for y in (903, 904):
                edge = image.getpixel((x, y))
                if not all(1 <= a - b <= 12 for a, b in zip(floor, edge)):
                    raise ValueError(f"unexpected disabled area inset at {(x, y)}: {floor} -> {edge}")
        # Hue must vary at the top and converge to gray at zero saturation.
        for y, vivid in [(480, True), (898, False)]:
            for x in range(856, 1200, 64):
                pixel = image.getpixel((x, y))
                spread = max(pixel) - min(pixel)
                if (vivid and spread < 65) or (not vivid and spread > 10):
                    raise ValueError(f"unexpected saturation at {(x, y)}: {pixel}")


def check_scale(image):
    """HeroUI's 160px metadata column and 32px gap leave 168px at 360px."""
    if image.size != (720, 1280):
        raise ValueError(f"unexpected narrow capture dimensions {image.size}")
    mask = ink(image.convert("RGB"))
    # Each reference line has a distinct ink extent. In particular, "your"
    # ends the first H3 line. Counting lines alone would miss this regression.
    for top, height, bounds in [
            (40, 80, (5, 10, 163, 67)),
            (120, 80, (4, 13, 198, 67)),
            (200, 80, (4, 10, 334, 67)),
            (662, 64, (3, 10, 333, 57)),
            (726, 64, (0, 14, 128, 48))]:
        check_box(mask.crop((384, top, 720, top + height)), bounds)


def check_faq(image):
    """The long Licensing question wraps, with a separate centered chevron."""
    if image.size != (720, 1280):
        raise ValueError(f"unexpected narrow capture dimensions {image.size}")
    mask = ink(image.convert("RGB"))
    check_box(mask.crop((0, 850, 640, 903)), (33, 26, 597, 48))
    check_box(mask.crop((0, 903, 640, 955)), (33, 13, 274, 41))
    check_box(mask.crop((648, 850, 720, 955)), (14, 52, 34, 64))
    # The Support trigger must remain visible below the wrapped row.
    check_box(mask.crop((0, 1110, 630, 1180)), (34, 23, 325, 50))


def check_surface_variants(image):
    """An overflowing stack starts at Default, with Transparent below Tertiary."""
    if image.size != (720, 1280):
        raise ValueError(f"unexpected narrow capture dimensions {image.size}")
    mask = ink(image.convert("RGB"))
    check_box(mask.crop((0, 0, 720, 55)), (2, 8, 96, 30))
    check_box(mask.crop((0, 1010, 720, 1060)), (1, 7, 161, 34))


def check_accordion_controls(image):
    """An accessible icon button can still paint an empty circle."""
    if image.size != (720, 1280):
        raise ValueError(f"unexpected narrow capture dimensions {image.size}")
    mask = ink(image.convert("RGB"))
    for left in (560, 648):
        check_box(mask.crop((left, 360, left + 72, 430)), (25, 26, 47, 39))


def check_button_icons(image):
    """Both wrapped rows start at the leading edge. Search has a white globe."""
    if image.size != (720, 1280):
        raise ValueError(f"unexpected narrow capture dimensions {image.size}")
    image = image.convert("RGB")
    mask = ink(image)
    check_box(mask.crop((0, 530, 236, 641)), (0, 18, 206, 98))
    check_box(mask.crop((180, 640, 720, 755)), (28, 12, 226, 92))
    globe = image.crop((20, 560, 78, 616)).getchannel("R")
    check_box(globe.point(lambda v: 255 if v > 162 else 0), (11, 11, 45, 45), tolerance=2)


def check_toggle_controlled(image):
    """Like starts above the status label, with its heart before the text."""
    if image.size != (720, 1280):
        raise ValueError(f"unexpected narrow capture dimensions {image.size}")
    mask = ink(image.convert("RGB"))
    check_box(mask.crop((0, 550, 720, 660)), (255, 38, 359, 70))
    check_box(mask.crop((0, 672, 720, 720)), (227, 13, 492, 34))


def check_range_segments(image):
    """Empty placeholders are stable across calendar dates in en-US."""
    if image.size != (720, 1280):
        raise ValueError(f"unexpected narrow capture dimensions {image.size}")
    mask = ink(image.convert("RGB"))
    # Rounding every segment independently adds 8 physical pixels to
    # the right edge. The 1em calendar glyph sits inside a 16px slot.
    check_box(mask.crop((0, 560, 580, 620)), (70, 18, 529, 50), tolerance=2)
    check_box(mask.crop((590, 560, 700, 620)), (29, 18, 55, 45), tolerance=2)


def check_avatar_overlap(image):
    """Clip exposes the striped backdrop while ring keeps the page color."""
    if image.size != (720, 1280):
        raise ValueError(f"unexpected narrow capture dimensions {image.size}")
    rgb = image.convert("RGB")
    # Scan through the first seam of each row. Both themes tint the
    # backdrop red, with stronger stripes in clip mode and a neutral ring below.
    def tint(y):
        red, green, _ = rgb.getpixel((230, y))
        return red - green

    clip = [tint(y) for y in range(511, 530)]
    ring = [tint(y) for y in range(807, 826)]
    if min(clip) < 5 or max(clip) < 25 or max(map(abs, ring)) > 2:
        raise ValueError(f"unexpected avatar seams: clip={clip}, ring={ring}")


def check_avatar_count(image):
    """Wide KW initials must stop before the seam on the small avatars."""
    if image.size != (720, 1280):
        raise ValueError(f"unexpected narrow capture dimensions {image.size}")
    mask = ink(image.convert("RGB"))
    if not mask.crop((308, 630, 348, 650)).getbbox():
        raise ValueError("missing second avatar initials")
    if mask.crop((349, 631, 351, 645)).getbbox():
        raise ValueError("avatar initials extend through the seam")


def check_avatar_sizes(image):
    """The small caption leads the three evenly spaced avatar groups."""
    if image.size != (720, 1280):
        raise ValueError(f"unexpected narrow capture dimensions {image.size}")
    check_box(ink(image.convert("RGB")), (217, 397, 503, 857))


def check_badge_content(image):
    """All four anchors, including the bell at the far right, fit on one row."""
    if image.size != (720, 1280):
        raise ValueError(f"unexpected narrow capture dimensions {image.size}")
    check_box(ink(image.convert("RGB")), (150, 594, 598, 651))


def check_vertical_notifications(image):
    """Keep Notifications on a single line between Security and Billing."""
    if image.size != (720, 1280):
        raise ValueError(f"unexpected narrow capture dimensions {image.size}")
    mask = ink(image.convert("RGB"))
    # The middle of the third, 32px tab lies at y=676 physical pixels.
    # The extra height catches the second line when only the last s wraps.
    box = mask.crop((8, 633, 240, 719)).getbbox()
    if not box or box[2] - box[0] < 160 or box[1] < 26 or box[3] > 61:
        raise ValueError(f"expected one complete Notifications label, got {box}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("shots", type=Path)
    parser.add_argument("--narrow", type=Path, help="also check 360x640@2 typography, navigation and surface captures")
    args = parser.parse_args()
    failures = []
    for name in [*BOUNDS, "color-slider/vertical", "color-slider/disabled",
                 "color-area/disabled", "color-swatch-picker/controlled",
                 "color-swatch-picker/sizes", "skeleton/usage", "skeleton/grid",
                 "skeleton/single-shimmer", "table/virtualization", "tag-group/with-remove-button"]:
        for theme in ("light", "dark"):
            path = args.shots / f"{name}-{theme}.png"
            try:
                with Image.open(path) as image:
                    check(name, image)
            except (OSError, ValueError) as error:
                failures.append(f"{path}: {error}")
    if args.narrow:
        for name, check_narrow in (("typography/scale", check_scale),
                                   ("accordion/faq-layout", check_faq),
                                   ("accordion/controlled", check_accordion_controls),
                                   ("avatar-group/overlap", check_avatar_overlap),
                                   ("avatar-group/with-count", check_avatar_count),
                                   ("avatar-group/sizes", check_avatar_sizes),
                                   ("badge/with-content", check_badge_content),
                                   ("button/with-icons", check_button_icons),
                                   ("date-range-picker/form-example", check_range_segments),
                                   ("toggle-button/controlled", check_toggle_controlled),
                                   ("tabs/vertical", check_vertical_notifications),
                                   ("tabs/secondary-variant-vertical", check_vertical_notifications),
                                   ("surface/variants", check_surface_variants)):
            for theme in ("light", "dark"):
                path = args.narrow / f"{name}-{theme}.png"
                try:
                    with Image.open(path) as image:
                        check_narrow(image)
                except (OSError, ValueError) as error:
                    failures.append(f"{path}: {error}")
    if failures:
        raise SystemExit("\n".join(failures))
    print("Light and dark visual regression checks passed")


if __name__ == "__main__":
    main()
