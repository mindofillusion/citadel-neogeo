"""Modèle minimal de la sortie entre deux VBL, sans émulateur."""
from io import StringIO
import unittest
from qualify23 import trajectory


class Trace:
    def __init__(self, rows):
        self.rows = rows

    def open(self):
        lines = ['header']
        for t, (mode, step, x) in enumerate(self.rows):
            row = (t, 0, t, t, mode, 0, x, 12, 4, 0, step, 0)
            lines.append(';'.join(map(str,row)))
        return StringIO('\n'.join(lines))


class EndTest(unittest.TestCase):
    def setUp(self):
        self.walk = [(2,0,3), (2,1,7), (2,1,8)]
        self.result = (3,2,8)

    def test_intermediate_read(self):
        a,b = [],[]
        direct = trajectory(Trace(self.walk+[self.result]),1,a)
        delayed = trajectory(Trace(self.walk+[(2,2,8), self.result, self.result]),1,b)
        self.assertEqual(direct,delayed)
        self.assertEqual((a,b),([0],[1]))

    def test_missing_result(self):
        with self.assertRaises(ValueError):
            trajectory(Trace(self.walk),1)

    def test_incomplete_or_changed(self):
        for end in [[(3,3,8)], [(3,2,7)], [(2,2,6), self.result],
                    [self.result,(3,2,9)], [self.result,(2,2,8)],
                    [(2,0,5), self.result]]:
            with self.subTest(end=end), self.assertRaises(ValueError):
                trajectory(Trace(self.walk+end),1)


if __name__ == '__main__':
    unittest.main()
