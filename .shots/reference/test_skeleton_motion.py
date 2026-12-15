"""Known-negative cases for the fixed-clock Skeleton Usage timing checks."""
import unittest

from PIL import Image, ImageDraw

from check_skeleton_motion import OFFSETS, text_content, timings


def sweep(fps, dark, *, travel=2, inset=0):
    rows = []
    for frame in range(fps * 2 + 1):
        t = frame / fps
        x = (t * travel / 2 - 0.5) * 436
        values = []
        for offset in OFFSETS:
            sample = offset + 4
            weight = max(0, 1 - abs(x - sample) / 218) if inset <= sample < 436 - inset else 0
            values.append(28 + 10 * weight if dark else 237 - 3 * weight)
        rows.append((round(t * 1_000_000), values))
    return rows


class SkeletonMotionTests(unittest.TestCase):
    def test_text_content_checks_geometry_and_single_channel_changes(self):
        image = Image.new('RGB', (720, 480), (245, 245, 245))
        draw = ImageDraw.Draw(image)
        for i, width in enumerate((720, 600, 480, 720, 360)):
            y = 112 + 56 * i
            draw.rounded_rectangle((0, y, width - 1, y + 31), 8, fill=(237, 237, 238))
        images = dict.fromkeys(('native', 'web', 'hero'), image)
        self.assertEqual(text_content(images, False)['physicalXYWH'][1], [0, 168, 600, 32])
        images['native'] = image.copy()
        images['native'].putpixel((42, 145), (245, 245, 244))
        with self.assertRaisesRegex(ValueError, 'native differs'):
            text_content(images, False)
        images = dict.fromkeys(images, images['native'])
        with self.assertRaisesRegex(ValueError, 'line 1'):
            text_content(images, False)

    def test_full_width_both_themes_and_rates(self):
        for fps in (60, 120):
            for dark in (False, True):
                with self.subTest(fps=fps, dark=dark):
                    centers = timings(sweep(fps, dark), dark, fps)
                    self.assertEqual(centers[1:4], [750, 1000, 1250])

    def test_inset_or_frozen_highlight_fails(self):
        for params in (dict(inset=16), dict(travel=0)):
            with self.assertRaisesRegex(ValueError, 'missing highlight'):
                timings(sweep(60, True, **params), True, 60)

    def test_three_width_sweep_fails(self):
        with self.assertRaisesRegex(ValueError, 'expected'):
            timings(sweep(60, False, travel=3), False, 60)


if __name__ == "__main__":
    unittest.main()
