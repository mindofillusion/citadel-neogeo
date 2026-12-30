"""Comparer une campagne de deux ROM. Phase de dessin échantillonnée au VBL."""
from pathlib import Path
import sys, hashlib, struct
from contextlib import nullcontext

def levels(folder,count,first=0):
    level=first
    last=-1
    states={}
    life=[]
    with (folder/'run.csv').open() as f:
        next(f)
        for line in f:
            a=list(map(int,line.split(';')))
            if a[4] not in (2,3,4) or a[5]!=level:
                continue
            tick=a[10]
            end=a[4]==3 or (first>=21 and a[4]==4)
            if tick!=last:
                assert tick==last+1,(folder,level,last,tick)
                last=tick
            # Les coups ennemis sont résolus pendant draw. Le prélèvement
            # d'une même phase peut donc précéder ou suivre la blessure.
            if not life or life[-1][1]!=a[11]:
                life.append((tick,a[11]))
            if not end and (a[9] not in (2,3) or tick in states):
                continue
            # Exclure les touches transitoires, l'invulnérabilité et les
            # valeurs de visée encore en cours de calcul pendant la phase 2.
            states[tick]=tuple(a[4:9]+a[10:11]+a[12:19]+a[28:30]+a[31:34]+a[39:40]+a[41:47])
            if end:
                yield states,life
                level+=1
                last=-1
                states={}
                life=[]
                if level==first+count:return
    raise ValueError(f"{folder} arrive seulement au niveau {level+1}")

def compare(before,after,count,strict=True,first=0,grid_check=True):
    assert ((0<=first<21 and 1<=count<=21-first) or (21<=first<26 and count==1)) and before.resolve()!=after.resolve()
    print('level;last_tick;health;kills;parts;states;missing_before;missing_after;hp_shifts;grid_pairs;sha256_states')
    size=32768+512+8
    def skip_prefix(folder, stream):
        # Un code de reprise peut démarrer au milieu de la campagne témoin.
        # Chaque bloc lite correspond à un couple (niveau, pas) distinct.
        if not grid_check or not first:return
        previous=None
        blocks=0
        with (folder/'run.csv').open() as f:
            next(f)
            for line in f:
                row=line.split(';',11)
                if row[4]!='2':continue
                level=int(row[5])
                if level==first:break
                assert level<first,(folder,level)
                tick=int(row[10])
                if row[9] in ('2','3') and tick%8==0 and previous!=(level,tick):
                    blocks+=1
                    previous=level,tick
            else:raise ValueError(f"{folder} ne contient pas la carte {first+1}")
        stream.seek(blocks*size)
    def samples(folder):
        return (folder/'verify.bin').open('rb') if grid_check else nullcontext()
    with samples(before) as left,samples(after) as right:
        skip_prefix(before,left)
        skip_prefix(after,right)
        for i,((a,h),(b,k)) in enumerate(zip(levels(before,count,first),levels(after,count,first),strict=True),start=first):
            assert max(a)==max(b) and a[max(a)]==b[max(b)],(i,"sortie")
            assert len(h)==len(k),(i,"nombre de variations",len(h),len(k))
            shifts=0
            for (u,p),(v,q) in zip(h,k):
                assert p==q and abs(u-v)<=1,(i,u,p,v,q)
                shifts+=int(u!=v)
            digest=hashlib.sha256()
            end=max(a)
            pairs=0
            common=0
            for t in range(end+1):
                grid=grid_check and t!=end and t%8==0
                x=left.read(size) if grid and t in a else None
                y=right.read(size) if grid and t in b else None
                for buf in (x,y):
                    if buf is not None:
                        assert len(buf)==size and int.from_bytes(buf[6:8],'big')==t,(i,t,"bloc")
                if t not in a or t not in b:continue
                if grid:
                    assert x==y,(i,t,"grille")
                    pairs+=1
                assert a[t]==b[t],(i,t,a[t],b[t])
                digest.update(struct.pack('>'+str(len(a[t]))+'H',*a[t]))
                common+=1
            misses=(end+1-len(a),end+1-len(b))
            print(i+1,end,h[-1][1],a[end][7],a[end][21],common,*misses,shifts,pairs,digest.hexdigest(),sep=';')
            if strict:assert not any(misses) and not shifts,(i,misses,shifts)

if __name__=='__main__':
    args=sys.argv[1:]
    grid_check='--states-only' not in args
    if not grid_check:args.remove('--states-only')
    sampled=args[:1]==['--sampled']
    if sampled:args=args[1:]
    first=int(args.pop(3))-1 if len(args)==4 else 0
    assert len(args)==3
    compare(Path(args[0]),Path(args[1]),int(args[2]),not sampled,first,grid_check)
