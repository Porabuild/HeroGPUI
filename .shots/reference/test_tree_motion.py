"""Known-negative cases for the Table Project chevron rotation checks."""
import unittest

from PIL import Image, ImageDraw

from check_tree_motion import angle, check_turn


def rows(opening, *, native=None, web=None, span=200000):
    """(us, native, web, hero) samples easing between 0 and 90 degrees."""
    steps = 5
    out = []
    for i in range(steps + 1):
        progress = i / steps if opening else 1 - i / steps
        hero = round(90 * progress, 1)
        out.append((round(span * i / steps), hero if native is None else native(hero),
                    hero if web is None else web(hero), hero))
    return out


class TreeMotionTests(unittest.TestCase):
    def test_a_complete_matching_rotation_passes_in_both_directions(self):
        check_turn(rows(True), True, False)
        check_turn(rows(False), False, False)

    def test_reduced_motion_expects_the_end_state_throughout(self):
        check_turn(rows(True, native=lambda _: 90, web=lambda _: 90), True, True)
        with self.assertRaisesRegex(ValueError, 'expected'):
            check_turn(rows(True), True, True)

    def test_known_negative_rotations_fail(self):
        with self.assertRaisesRegex(ValueError, 'incomplete'):
            check_turn(rows(True, span=100000), True, False)
        with self.assertRaisesRegex(ValueError, 'incomplete'):
            check_turn([], True, False)
        with self.assertRaisesRegex(ValueError, 'endpoints'):
            check_turn(rows(False), True, False)
        frozen = [(us, 0, 0, 0) for us, *_ in rows(True)]
        frozen[-1] = (frozen[-1][0], 90, 90, 90)
        with self.assertRaisesRegex(ValueError, 'transition'):
            check_turn(frozen, True, False)
        with self.assertRaisesRegex(ValueError, 'expected'):
            check_turn(rows(True, native=lambda a: a + 10), True, False)

    def test_angle_reads_the_chevron_axis_and_rejects_a_blank_tile(self):
        with self.assertRaisesRegex(ValueError, 'missing Project chevron'):
            angle(Image.new('RGB', (200, 100), (20, 20, 20)), 50, True)
        flat = Image.new('RGB', (200, 100), (20, 20, 20))
        ImageDraw.Draw(flat).line((98, 50, 118, 50), fill=(255, 255, 255), width=3)
        tilted = Image.new('RGB', (200, 100), (20, 20, 20))
        ImageDraw.Draw(tilted).line((98, 40, 118, 60), fill=(255, 255, 255), width=3)
        self.assertGreater(abs(angle(tilted, 50, True) - angle(flat, 50, True)), 20)


if __name__ == '__main__':
    unittest.main()
