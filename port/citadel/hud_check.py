"""Lire les chiffres FIX rendus par la console et les comparer à la RAM de fin de carte."""
from pathlib import Path
import sys

def glyph(rom,c):
    data=rom[32*ord(c):32*(ord(c)+1)]
    return bytes(((data[(16,24,0,8)[x//2]+y]>>(4*(x%2)))&15)==1 for y in range(8) for x in range(8))

def read_digit(rgb,x,y):
    mask=[]
    for j in range(8):
        for i in range(8):
            pos=((y*8+j)*320+8*x+i)*3
            mask.append(max(rgb[pos:pos+3])>128)
    return bytes(mask)

def check(root,folder):
    rom=(root/'s1.bin').read_bytes()
    digits={glyph(rom,c):c for c in '0123456789'}
    assert len(digits)==10
    results={}
    attempts={}
    active=None
    previous=None
    with (folder/'run.csv').open() as f:
        next(f)
        for row in f:
            a=row.split(';')
            n=int(a[5])+1
            if a[4]=='1' and previous in ('5','6'):
                # Une reprise depuis le plan saute un numéro de bilan.
                attempts[n]=attempts.get(n,0)+1
            previous=a[4]
            if a[4] not in ('3','4'):
                active=None
                continue
            if n!=active:
                attempt=attempts.get(n,0)
                attempts[n]=attempt+1
                results[n,attempt]=list(map(int,a))
                active=n
    assert results
    names={f'end{n:02d}' + (f'-{j:02d}' if j else '') + '.rgb' for n,j in results}
    actual={p.name for p in folder.glob('end*.rgb')}
    assert actual==names,(folder,actual^names)
    failures=[]
    for (n,attempt),a in sorted(results.items()):
        name=f'end{n:02d}' + (f'-{attempt:02d}' if attempt else '') + '.rgb'
        rgb=(folder/name).read_bytes()
        assert len(rgb)==320*224*3
        fields=[('level',9,9,2,n if n<=21 else n-21),('kills',28,9,3,a[13]),
                ('hp',3,26,3,a[11]),('keys',10,26,1,a[17]),('weapon',30,26,1,a[16]),
                ('ammo',36,26,3,a[12])]
        if n<=21 and a[4]==3:fields.append(('parts',25,11,1,a[43]))
        for label,x,y,width,value in fields:
            text=''.join(digits.get(read_digit(rgb,x+i,y),'?') for i in range(width))
            if text!=str(value%10**width).zfill(width):
                failures.append((n,attempt,label,text,value))
    if failures:raise ValueError((folder,failures))
    print(folder,len(results),'bilans conformes')

if __name__=='__main__':
    for folder in sys.argv[2:]:check(Path(sys.argv[1]),Path(folder))
