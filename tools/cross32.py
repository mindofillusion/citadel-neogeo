"""Compare freshly built Wolf3D engines and Ion Rift cartridge, not file names alone."""
from pathlib import Path
import sys, hashlib,csv
def digest(p):
    with p.open('rb') as f:
        return hashlib.file_digest(f,'sha256').hexdigest()
def compare(folder, dest):
    files = [Path('Ion-Rift-08-IR68.neo')] + [Path(bios)/(s+'.bin') for bios in ('aes','mvs') for s in ('angles','center','mute','rust','start')]
    rows=[]
    for f in files:
        a,b=[folder/n/f for n in ('wolfbase','wolf32')]
        if a.stat().st_size<=0 or a.stat().st_size!=b.stat().st_size:
            raise ValueError(f'length mismatch {f}')
        x,y=map(digest,(a,b))
        if x!=y:
            raise ValueError(f'cross regression {f}')
        rows.append(['Ion Rift 08' if f.suffix=='.neo' else 'Wolf3D P49',f.as_posix(),a.stat().st_size,x,y])
    with dest.open('w') as stream:
        writer=csv.writer(stream,delimiter=';',lineterminator='\n')
        writer.writerow(['project','file','bytes','sha256_before','sha256_after'])
        writer.writerows(rows)
    print(len(rows),'identical before/after pairs')
if __name__=='__main__':compare(*map(Path,sys.argv[1:]))
