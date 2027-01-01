"""Verify the tile dictionary and the actual displayed VRAM page on a live run.
Run in lab/work/audio29 with the absolute path to tmp/ir68_fps and aes or mvs.
"""
from pathlib import Path
import struct
import sys
import numpy as np
from runner import boot, C

d = Path(sys.argv[1])
assert sys.argv[2] in ('aes', 'mvs')
if any((d.parents[1]/f'Citadel-{v}-IR68.neo').is_file() for v in (31,32)):
    from check_relief31 import verify
    verify(d)
elif (d/'centers.bin').exists():
    from check_relief25 import verify
    verify(d)
elif (d/'wall_pixels.bin').exists():
    from check_relief24 import verify
    verify(d)
else:
    raw = np.memmap(d/'raw_c.bin', 'u1', 'r').reshape(-1, 128)
    atlas = np.memmap(d/'atlas.bin', 'u1', 'r').reshape(-1, 128)
    ids = np.fromfile(d/'wall_map.bin', '>u2').astype('i4').reshape(8, 32, 1024)
    for theme in range(8):
        for material in range(32):
            bank = 2 if material >= 29 else ((0x93 >> theme) & 1)
            ix = (theme * 32 + material) * 1024
            np.testing.assert_array_equal(raw[ix:ix+1024], atlas[65536 * bank + ids[theme, material]])
    print('262144 wall tiles verified')
table = np.fromfile(d/'plan_uv4.bin', '>u2').astype('i4').reshape(256,20,7,2)
# Compare every packed word independently, not only the poses of the live run.
if (d/'plan_uv5.bin').exists():
    compact = np.fromfile(d/'plan_uv5.bin','>u2').astype('i4').reshape(256,20,7,2)
    shift = np.array([8]+[6]*6)
    np.testing.assert_array_equal(compact[...,0] >> 8, table[...,1] >> shift)
    np.testing.assert_array_equal(compact[...,0] & 255, table[...,0] >> 8)
    np.testing.assert_array_equal(compact[...,1], table[...,0] & 255)
    print('35840 UV5 descriptors checked against UV4')
slots = np.fromfile(d/'plan_slots.bin', '>u2').astype('i4').reshape(8,4,2)

def expected(theme, angle, x, y):
    uv, base = table[angle].transpose(2,0,1)
    u, v = ((uv >> 8) + x) % 256, (uv + y) % 256
    far = base[:,1:] + (u[:,1:] // 32) * 8 + v[:,1:] // 32
    near = base[:,0] + (u[:,0] // 16) * 16 + v[:,0] // 16
    top = near if theme != 7 else (near & 0x3f00)//4 + (near & 112)//2 + (near & 7)
    values = np.column_stack((top, far, far[:,::-1], near))
    result = np.broadcast_to(slots[theme, [0]+[2]*6+[3]*6+[1]], (20,14,2)).copy()
    result[:,:,0] += values
    return (result % 65536).reshape(20,28)

cart = bytearray((d/'demo.neo').read_bytes())
core = boot(0,cart,{'ngh':'0729'},'standard',0,sys.argv[2]=='aes')
ram = core.workram()
def read(addr, size):
    return C.string_at(ram + addr, size)
for _ in range(900):
    core.step(0,0)
    if read(0x21e,2) == b'\xc1\x7a':
        break
else:
    raise RuntimeError('No boot marker')
seen, pages, frames = set(), set(), 0
for t in range(1,1100):
    key = 16 if t == 238 else 0
    for start, end, button in ((400,540,1),(600,680,4),(700,800,2),(810,920,72),(950,1090,8)):
        if start <= t < end:
            key = button
    core.step(key,0)
    assert not (core.errors25() or core.overflow25())
    if t < 400:
        continue
    mode, level, x, y, angle, phase, tick = struct.unpack('>7H',read(0x300,14))
    assert (mode, level) == (2,0)
    page = int.from_bytes(read(0xb600,2),'big')
    assert page in (0,96)
    pose = tuple(read(0x49a+4*(page//96),4))
    if phase == 0:
        assert pose == (int.from_bytes(read(0x31a,2),'big'), angle, x%256, y%256), (t,pose,x,y,angle)
    data = C.string_at(core.vram()+128*(1+page),20*128)
    actual = np.frombuffer(data,'<u2').reshape(20,64)[:,:28]
    np.testing.assert_array_equal(actual,expected(*pose),err_msg=str((t,pose,page,phase)))
    seen.add(pose)
    pages.add(page)
    frames += 1
assert len(seen) > 80 and pages == {0,96}
print(sys.argv[2], frames, 'refreshes,', len(seen), 'poses,', frames*560, 'VRAM words verified')
