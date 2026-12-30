"""Régression du retour d'agrégat pour les fonctions internes du backend 68000."""
import unittest
from returns68 import aggregate_returns, VERSION

IR = """define internal fastcc void @read_pair(ptr noalias sret([8 x i8]) %out, i16 %x, i16 %y) {
  ret void
}
  call fastcc void @read_pair(ptr nonnull sret([8 x i8]) %p, i16 %x, i16 %y)
"""
POP = """  move.l (%sp), %a0
  adda.l #4, %sp
  move.l %a0, (%sp)
"""
ASM = """read_pair:
  suba.l #44, %sp
  movem.l %d2-%d7/%a2-%a4, (8,%sp)
  move.l %d1, %d4
  move.l %d0, %d3
  move.l %a0, %a2
  move.l %a2, %d0
  movem.l (8,%sp), %d2-%d7/%a2-%a4
  adda.l #44, %sp
""" + POP + """  rts
.Lfunc_end1:
caller:
  suba.l #32, %sp
  lea (24,%sp), %a0
  move.l %d2, %d1
  jsr read_pair
  adda.l #32, %sp
  rts
.Lfunc_end2:
""" + VERSION

class Returns(unittest.TestCase):
    def unchanged(self, asm=ASM, ir=IR):
        self.assertEqual(aggregate_returns(asm, ir), (asm, []))

    def test_balanced(self):
        fixed, sites = aggregate_returns(ASM, IR)
        self.assertEqual(fixed, ASM.replace(POP, ""))
        self.assertEqual([(obj["function"], obj["bytes"]) for obj in sites], [("read_pair", 8)])
        self.unchanged(fixed)

    def test_other_abi(self):
        self.unchanged(ir=IR.replace("fastcc ", ""))
        self.unchanged(ir=IR.replace("internal ", ""))
        self.unchanged(ir=IR.replace("i16", "i32"))
        self.unchanged(ASM.replace(VERSION, "other"))

    def test_local_area(self):
        self.unchanged(ASM.replace("(24,%sp)", "(26,%sp)"))
        self.unchanged(ASM.replace("lea", "suba.l #8, %sp\n  lea"))
        self.unchanged(ASM.replace("lea (24,%sp), %a0", "move.l %a2, -(%sp)"))

    def test_multiple_calls(self):
        self.unchanged(ASM + "\n  jsr read_pair\n")
        self.unchanged(ir=IR + "  call fastcc void @read_pair()\n")

    def test_tail(self):
        self.unchanged(ASM.replace("adda.l #44", "adda.l #42"))
        self.unchanged(ASM.replace("move.l %a2, %d0", "move.l %a3, %d0"))
        self.unchanged(ASM.replace("  rts", "  rts\n  rts"))
        self.unchanged(ASM.replace(POP, POP.replace("#4", "#8")))


class LeafReturns(unittest.TestCase):
    ir = """define internal fastcc void @read_window(ptr noalias sret([6 x i8]) align 2 dereferenceable(6) %out) {
  ret void
}
  call fastcc void @read_window(ptr nonnull sret([6 x i8]) align 2 dereferenceable(6) %dst)
"""
    asm = """read_window:
  suba.l #28, %sp
  movem.l %d2-%d6/%a2-%a3, (0,%sp)
  move.w %d2, (4,%a0)
  move.w %a1, (2,%a0)
  move.w %d3, (%a0)
  move.l %a0, %d0
  movem.l (0,%sp), %d2-%d6/%a2-%a3
  adda.l #28, %sp
""" + POP + """  rts
.Lfunc_end1:
caller:
  suba.l #32, %sp
  lea (24,%sp), %a0
  jsr read_window
  adda.l #32, %sp
  rts
.Lfunc_end2:
""" + VERSION

    def test_internal_six_bytes(self):
        fixed,sites=aggregate_returns(self.asm,self.ir)
        self.assertEqual(fixed,self.asm.replace(POP,""))
        self.assertEqual([s['bytes'] for s in sites],[6])
        self.assertEqual(aggregate_returns(fixed,self.ir),(fixed,[]))

    def test_no_rewrite_on_unsafe_inputs(self):
        for old,new in [('(4,%a0)','(6,%a0)'), ('(24,%sp)','(28,%sp)'),
                        ('%d2, (4,%a0)','%d2, %a0'), ('move.w %a1','jsr external\n  move.w %a1'),
                        ('#28, %sp\n'+POP,'#30, %sp\n'+POP)]:
            asm=self.asm.replace(old,new)
            self.assertNotEqual(asm,self.asm)
            self.assertEqual(aggregate_returns(asm,self.ir),(asm,[]))

    def test_no_rewrite_on_foreign_abi(self):
        for old,new in [('internal ',''),('fastcc ',''),('6 x i8','8 x i8')]:
            self.assertEqual(aggregate_returns(self.asm,self.ir.replace(old,new)),(self.asm,[]))

if __name__ == "__main__":
    unittest.main()
