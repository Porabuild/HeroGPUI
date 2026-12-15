"""Known-negative cases for the preview geometry checks in visual_regression.py.

The tool needs Pillow, which the plain `.shots` test run may not have: the
module is skipped there, and the evidence command supplies Pillow.
"""
import os
import unittest

try:
    from PIL import Image, ImageDraw
except ImportError:  # pragma: no cover - exercised only without Pillow
    if os.environ.get('HEROUI_REQUIRE_PILLOW') == '1':
        raise
    Image = None

if Image is not None:
    import visual_regression as vr


@unittest.skipIf(Image is None, 'Pillow is not installed')
class VisualRegressionTests(unittest.TestCase):
    def stage(self, box=None, size=(2048, 1362)):
        image = Image.new('RGB', size, (20, 20, 20))
        if box:
            ImageDraw.Draw(image).rectangle(box, fill=(255, 255, 255))
        return image

    def test_ink_finds_only_high_contrast_content(self):
        self.assertIsNone(vr.ink(self.stage()).getbbox())
        self.assertEqual(vr.ink(self.stage((100, 200, 149, 239))).getbbox(), (100, 200, 150, 240))
        faint = Image.new('RGB', (64, 64), (20, 20, 20))
        faint.putpixel((5, 5), (60, 60, 60))
        self.assertIsNone(vr.ink(faint).getbbox())

    def test_check_box_allows_the_tolerance_and_rejects_drift_or_empty_ink(self):
        mask = vr.ink(self.stage((100, 200, 149, 239)))
        vr.check_box(mask, (100, 200, 150, 240))
        vr.check_box(mask, (103, 197, 153, 243))
        with self.assertRaisesRegex(ValueError, 'expected ink bounds'):
            vr.check_box(mask, (110, 200, 150, 240))
        with self.assertRaisesRegex(ValueError, 'expected ink bounds'):
            vr.check_box(vr.ink(self.stage()), (100, 200, 150, 240))

    def test_check_enforces_capture_size_and_recorded_bounds(self):
        with self.assertRaisesRegex(ValueError, 'dimensions'):
            vr.check('popover/with-arrow', self.stage(size=(100, 100)))
        left, top, right, bottom = vr.BOUNDS['popover/with-arrow']
        vr.check('popover/with-arrow', self.stage((left, top, right - 1, bottom - 1)))
        with self.assertRaisesRegex(ValueError, 'expected ink bounds'):
            vr.check('popover/with-arrow', self.stage((left + 20, top, right - 1, bottom - 1)))
        with self.assertRaisesRegex(ValueError, 'expected ink bounds'):
            vr.check('popover/with-arrow', self.stage())

    def test_narrow_checks_reject_the_wrong_size_and_a_blank_capture(self):
        for check in (vr.check_scale, vr.check_faq, vr.check_surface_variants):
            with self.subTest(check=check.__name__):
                with self.assertRaisesRegex(ValueError, 'dimensions'):
                    check(self.stage(size=(100, 100)))
                with self.assertRaises(ValueError):
                    check(self.stage(size=(720, 1280)))


if __name__ == '__main__':
    unittest.main()
