import unittest
from flags68 import spill_overlaps,check_spills,spills

BAD="""project:
    movem.l %d0, (18,%sp)
    move.l %d0, (20,%sp)
    jsr transform
.LBB0_1:
    movem.l (18,%sp), %d1
"""

class TestSpill(unittest.TestCase):
    def test_bad(self):
        self.assertEqual(list(spill_overlaps(BAD)),[('project',18,2,3,6)])
        import os
        from unittest.mock import patch
        with patch.dict(os.environ, IR68_STRICT_SPILLS='1'):
            with self.assertRaisesRegex(ValueError,'MOVEM'):
                check_spills(BAD)

    def test_addressed_local(self):
        body = BAD.replace('project:', 'project:\n    suba.l #40, %sp').replace('jsr transform','lea (20,%sp), %a0\n    jsr transform')
        body += '    adda.l #40, %sp\n.Lfunc_end1:\n'
        fixed,sites = spills(body)
        self.assertEqual(sites,[18])
        self.assertIn('movem.l %d0, (40,%sp)',fixed)
        self.assertIn('lea (20,%sp), %a0',fixed)
        self.assertFalse(list(spill_overlaps(fixed)))

    def test_next(self):
        self.assertFalse(list(spill_overlaps(BAD.replace('(20,','(22,'))))

    def test_distinct_functions(self):
        self.assertFalse(list(spill_overlaps(BAD.replace('.LBB0_1:', 'other:'))))

    def test_redefine(self):
        self.assertFalse(list(spill_overlaps(BAD.replace('jsr transform','movem.l %d1, (18,%sp)'))))

if __name__ == '__main__':
    unittest.main()
