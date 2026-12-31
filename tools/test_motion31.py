"""Small traces for the interval checker. The last refresh belongs to the exit."""
import unittest
from motion31 import intervals, verified_frames


class Presentation(unittest.TestCase):
    def setUp(self):
        self.poses = dict(enumerate([(0,), (1,), (1,), (2,), (3,)]))
        self.rows = [[1,t,k,0,0,0,int(t in (1,3))]
                     for t,k in enumerate([1,1,2,2,2,3,3,3,4])]

    def test_idle_and_exit(self):
        got = intervals(1, self.poses, self.rows)
        self.assertEqual((got['two'],got['three'],got['max_three']),(1,2,2))
        self.assertEqual((got['motion_rgb'],got['still_hold']),(1,1))

    def test_lost_motion(self):
        self.rows[3][6] = 0
        with self.assertRaisesRegex(ValueError, 'motion without RGB'):
            intervals(1, self.poses, self.rows)

    def test_jitter(self):
        self.rows[3][6], self.rows[4][6] = 0,1
        with self.assertRaisesRegex(ValueError, 'presentation phase'):
            intervals(1, self.poses, self.rows)

    def test_truncated_interval(self):
        del self.rows[4]
        with self.assertRaisesRegex(ValueError, 'incomplete interval'):
            intervals(1, self.poses, self.rows)

    def test_misaligned_hash(self):
        rows = [';'.join(map(str,row)) for row in self.rows]
        hashes = iter(['0;1;1;first', '1;1;1;second', '4;1;2;late'])
        with self.assertRaisesRegex(ValueError, 'RGB timestamp'):
            list(verified_frames(rows, hashes))


if __name__ == '__main__':
    unittest.main()
