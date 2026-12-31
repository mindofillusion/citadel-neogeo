"""M68000. Un second branchement utilise Z après la jointure BMI."""
import unittest
from flags68 import protect

SEQ = """    cmpi.w #0, %d6
    bmi .LBB73_8
    movem.l %d1, (72,%sp)
    movem.l %d0, (180,%sp)
.LBB73_8:
    move.w %d5, %d3
    beq .LBB73_12
"""

class TestJoin(unittest.TestCase):
    def test_double_movem(self):
        fixed, sites = protect(SEQ)
        self.assertEqual(len(sites), 1)
        self.assertEqual(fixed, SEQ.replace('    beq', '    cmpi.w #0, %d6\n    beq'))
        self.assertEqual(protect(fixed)[0], fixed)

    def test_register_clobbered(self):
        code = SEQ.replace('%d3', '%d6')
        self.assertEqual(protect(code)[0], code)

    def test_external_jump(self):
        code = '    bra .LBB73_8\n' + SEQ
        self.assertEqual(protect(code)[0], code)

    def test_spill_reload_not_a_save(self):
        code = SEQ.replace('%d1, (72,%sp)', '(72,%sp), %d6')
        self.assertEqual(protect(code)[0], code)

if __name__ == '__main__':
    unittest.main()
