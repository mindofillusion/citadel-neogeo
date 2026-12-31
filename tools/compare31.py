"""Reel of 12 MHz AES runs. No interpolation. Pair by step only for the close-ups."""
import ast
import csv
import json
from pathlib import Path
import subprocess
import sys
import numpy as np
from compare24 import first, label

RATE=15625/264


class Track:
    def __init__(self, path, level):
        ranges=ast.literal_eval((path/'clips.txt').read_text())
        self.rgb=np.memmap(path/'play.rgb',dtype='u1',mode='r').reshape(-1,224,320,3)
        self.pcm=np.memmap(path/'play.pcm',dtype='<i2',mode='r').reshape(-1,2)
        tr=np.loadtxt(path/'display.frames.csv',dtype=int,skiprows=1,delimiter=';')
        chunks=[]
        # Each disjoint capture can round the number of PCM samples by one.
        assert abs(len(self.pcm)-len(self.rgb)*2816/3)<=len(ranges)
        off=0
        for a,b in ranges:
            chunk=tr[(tr[:,1]>=a)&(tr[:,1]<b)]
            assert np.array_equal(chunk[:,1],np.arange(a,b)) and np.all(chunk[:,0]==level)
            for i in range(1,len(chunk)):
                assert int(np.any(self.rgb[off+i]!=self.rgb[off+i-1]))==chunk[i,6]
            off+=len(chunk)
            chunks.append(chunk)
        self.tr=np.concatenate(chunks)
        assert len(self.tr)==len(self.rgb)
        self.at={r[2]:i for i,r in enumerate(self.tr) if r[6]}

    def start(self,k):
        return first(self.tr,k)


def compare(root,out,before='before30',after='lean'):
    takes={n:[Track(root/f'{x}-{n}',n) for x in (before,after)] for n in (9,17,18)}
    frames=[]
    scenes=[]
    pos=lambda i:round(i*2816/3)
    sound=bytearray()
    check={}
    for n,(l,r) in takes.items():
        pairs={}
        for k in sorted(l.at.keys()&r.at.keys()):
            i,j=l.at[k],r.at[k]
            if not np.array_equal(l.tr[i,2:6],r.tr[j,2:6]):
                raise ValueError(f'pose {n}/{k}')
            pairs[int(k)]=int(np.any(l.rgb[i]!=r.rgb[j],axis=2).sum())
        check[n]=dict(paired=len(pairs),changed=sum(t>0 for t in pairs.values()),
                      max_pixels=max(pairs.values()),peak_tick=max(pairs,key=pairs.get))

    def add(n,title,info,pairs,crop=None,live=False):
        start=len(frames)
        l,r=takes[n]
        if live:
            i,j=pairs[0]
            assert np.array_equal(l.tr[i,2:6],r.tr[j,2:6])
            for track,p in ((l,i),(r,j)):
                assert track.tr[p+len(pairs)-1,1]-track.tr[p,1]==len(pairs)-1
        else:
            assert all(np.array_equal(l.tr[i,2:6],r.tr[j,2:6]) for i,j in pairs)
        frames.extend((n,i,j,crop) for i,j in pairs)
        size=pos(len(frames))-pos(start)
        if live:
            offset=pos(pairs[0][1])
            data=r.pcm[offset:offset+size].copy()
            ramp=np.linspace(0,1,1536)[:,None]
            data[:len(ramp)]=(data[:len(ramp)]*ramp).astype('<i2')
            data[-len(ramp):]=(data[-len(ramp):]*ramp[::-1]).astype('<i2')
            sound.extend(data.tobytes())
        else:
            sound.extend(bytes(size*4))
        scenes.append(dict(level=n,title=title,info=info,first=start,last=len(frames)-1,
                           seconds=round(start/RATE,3),crop=crop,realtime=live))

    def live(n,title,info,tick,count):
        a,b=[t.start(tick) for t in takes[n]]
        add(n,title,info,[(a+i,b+i) for i in range(count)],live=True)

    def hold(n,title,info,tick,crop=None):
        add(n,title,info,[tuple(t.start(tick) for t in takes[n])]*178,crop)

    duration=[t.start(3070)-t.start(2970) for t in takes[9]]
    live(9,'Couloir en temps réel',f'100 pas en {duration[0]} et {duration[1]} rafraîchissements',2970,320)
    hold(9,'Porte de près','Même pose   /   agrandissement ×2',1034,(80,19))
    live(18,'Approche de la paroi','Temps réel   /   mêmes commandes',4900,740)
    l,r=takes[18]
    zoom=[(l.at[k],r.at[k]) for k in range(5027,5090) if k in l.at and k in r.at]
    add(18,'Transition entre les zooms','Ralenti   /   6 rafraîchissements par pas',
        [p for p in zoom for _ in range(6)])
    hold(18,'Détail du relief','Pas 5 080   /   agrandissement ×2',5080,(30,46))
    live(17,'Garde et conduite','Temps réel   /   mêmes commandes',11990,900)
    i,j=[t.start(12265) for t in takes[17]]
    assert np.array_equal(takes[17][0].rgb[i],takes[17][1].rgb[j])
    hold(17,'Contrôle du premier plan','Pas 12 265   /   images natives identiques',12265)
    live(17,'Mur au contact','Temps réel   /   mêmes commandes',22140,520)
    hold(17,'Texture au plus près','Pas 22 218   /   agrandissement ×2',22218,(80,48))
    summary=dict(levels=check,refreshes_100_steps=duration,frames=len(frames),
                 duration=round(len(frames)/RATE,3),scenes=scenes)
    (out/'Comparatif-30-31.json').write_text(json.dumps(summary,ensure_ascii=False,indent=2)+'\n')
    with (out/'Comparatif-30-31.csv').open('w',newline='') as f:
        csvout=csv.writer(f,delimiter=';',lineterminator='\n')
        csvout.writerow(['image','niveau','vbl30','pas30','x30','y30','angle30','vbl31','pas31','x31','y31','angle31'])
        for k,(n,i,j,_) in enumerate(frames):
            a,b=takes[n]
            csvout.writerow([k,*a.tr[i,:6],*b.tr[j,1:6]])
    assert len(sound)==4*pos(len(frames))
    pcm=root/'comparison31.s16'
    pcm.write_bytes(sound)

    def pixel(frame):
        n,i,j,crop=frame
        left,right=takes[n]
        a,b=left.rgb[i],right.rgb[j]
        if crop:
            x,y=crop
            def focus(p):
                return p[y:y+112,x:x+160].repeat(2,axis=0).repeat(2,axis=1)
            a,b=focus(a),focus(b)
        return np.hstack([a,np.zeros((224,8,3),'u1'),b]).tobytes()

    def filters(parts):
        vf=['scale=1296:448:flags=neighbor','pad=1344:640:24:96:color=0x09121E',
            'drawbox=x=664:y=96:w=16:h=448:c=0x09121E:t=fill',
            label('IR68    /    NEO GEO AES     +     12 MHz','24',15,15,'A8BBD0'),
            label('320 × 224    /    59,185 Hz','w-tw-24',15,15,'A8BBD0')]
        for x,t,c in [(24,'30','AABED9'),(680,'31','67E5CB')]:
            vf.extend([label('CITADEL   '+t,str(x),49,27,c),
                       label('AVANT' if t=='30' else 'APRÈS',str(x+640)+'-tw',56,17,c),
                       f'drawbox=x={x}:y=90:w=640:h=3:c=0x{c}:t=fill'])
        for scene in parts:
            when='' if len(parts)==1 else ":enable='between(n,%d,%d)'"%(scene['first'],scene['last'])
            vf.extend([label('NIVEAU   %02d'%scene['level'],'24',568,15,'67E5CB',when),
                       label(scene['title'],'24',595,24,'F0F6FF',when),
                       label(scene['info'],'w-tw-24',595,20,'CEDBE9',when)])
        return ','.join(vf)

    cmd=['ffmpeg','-nostdin','-v','error','-y','-filter_threads','1','-f','rawvideo',
         '-framerate','15625/264','-pix_fmt','rgb24','-s','648x224','-i','-']
    for scene,filename in ((scenes[4],'Relief-31.png'),(scenes[6],'Apercu-30-31.png')):
        subprocess.run(cmd+['-vf',filters([scene]),'-frames:v','1','-threads','1',str(out/filename)],
                       input=pixel(frames[scene['first']]),check=True)
    with subprocess.Popen(cmd+['-f','s16le','-ar','55556','-ac','2','-i',str(pcm),
          '-vf',filters(scenes)+',format=yuv420p','-c:a','aac','-b:a','144k','-ar','48000',
          '-c:v','libx264','-threads','1','-preset','veryfast','-crf','13','-movflags','+faststart',
          str(out/'Citadel-30-31.mp4')],stdin=subprocess.PIPE) as proc:
        for frame in frames:
            proc.stdin.write(pixel(frame))
        proc.stdin.close()
        if proc.wait(): raise RuntimeError('FFmpeg')
    print(check,duration,len(frames))


if __name__=='__main__':
    compare(*map(Path,sys.argv[1:3]),*sys.argv[3:])
