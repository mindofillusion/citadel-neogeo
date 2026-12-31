"""Fast checks for visible-frame regressions and dashboard inputs."""
import copy
from pathlib import Path
import unittest
from qualify import motion_trace, verify_motion, compare, read, metrics, reference_result, pacing_target, same_file
import tempfile

class Qualify(unittest.TestCase):
    def setUp(self):
        v=Path(__file__).resolve().parents[1]/'validation'
        self.data=read(v/'ir68-19-aes.csv')
        self.stats=read(v/'ir68-19-windows.csv')

    def test_baseline(self):
        self.assertEqual(metrics(self.data,self.stats),(211653,537718,1766,512341))

    def test_previous_release(self):
        v=Path(__file__).resolve().parents[1]/'validation'
        previous,old=reference_result(v,'ir68-20')
        compare(self.data,previous)
        self.assertEqual(old,(211653,536971,559,511921))

    def test_rate_uses_the_moving_denominator(self):
        ref=(100,300,4,50)
        self.assertTrue(pacing_target((100,300,4,50),ref))
        self.assertFalse(pacing_target((100,300,3,35),ref))
        self.assertFalse(pacing_target((100,301,0,50),ref))

    def test_console_mismatch_after_a_full_block(self):
        with tempfile.TemporaryDirectory() as t:
            a,b=Path(t)/'a',Path(t)/'b'
            a.write_bytes(bytes(1<<20))
            b.write_bytes(a.read_bytes())
            self.assertTrue(same_file(a,b))
            with b.open('ab') as f:f.write(b'x')
            self.assertFalse(same_file(a,b))

    def test_motion_ignores_only_repeated_views(self):
        with tempfile.TemporaryDirectory() as t:
            p=Path(t)/'frames.csv'
            start='level;refresh;tick;x;y;angle;changed\n1;10;1;9;9;3;0\n'
            p.write_text(start+'1;11;2;8;9;3;1\n')
            reference=motion_trace(p)
            frames=[dict(level='1',rgb_changes='1')]
            p.write_text(start+'1;11;1;9;9;3;0\n1;12;2;8;9;3;1\n')
            verify_motion(reference,motion_trace(p),frames)
            for view in ('1;11;2;8;9;4;1','1;11;3;8;9;3;1','1;11;2;9;9;3;1'):
                p.write_text(start+view+'\n')
                with self.assertRaisesRegex(ValueError,'camera or simulation'):
                    verify_motion(reference,motion_trace(p),frames)
            p.write_text(start+'1;12;2;8;9;3;1\n')
            with self.assertRaisesRegex(ValueError,'broken motion trace'):
                motion_trace(p)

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
