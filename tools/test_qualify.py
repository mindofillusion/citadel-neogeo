"""Fast checks for visible-frame regressions and dashboard inputs."""
import copy
from pathlib import Path
import unittest
from qualify import compare, read, metrics

class Qualify(unittest.TestCase):
    def setUp(self):
        v=Path(__file__).resolve().parents[1]/'validation'
        self.data=read(v/'ir68-19-aes.csv')
        self.stats=read(v/'ir68-19-windows.csv')

    def test_baseline(self):
        self.assertEqual(metrics(self.data,self.stats),(211653,537718,1766,512341))

    def test_changed_pixel_digest(self):
        other=copy.deepcopy(self.data)
        other[16]['sha256_bgr']='0'*64
        with self.assertRaisesRegex(ValueError,'level 17'):
            compare(self.data,other)

    def test_missing_map(self):
        with self.assertRaises(ValueError):
            compare(self.data,self.data[:-1])

    def test_invalid_window_count(self):
        self.stats[1]['slow_moving']='10000'
        with self.assertRaises(ValueError):
            metrics(self.data,self.stats)

    def test_frame_count_mismatch(self):
        self.stats[7]['changes']='1'
        with self.assertRaises(ValueError):
            metrics(self.data,self.stats)

if __name__=='__main__':
    unittest.main()
