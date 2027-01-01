"""Reel of 12 MHz AES runs. No interpolation. Pair by step only for the close-ups."""
import csv
import json
from pathlib import Path
import subprocess
import sys
import numpy as np
from compare24 import label
from compare31 import RATE, Track


def compare(root,out,before='before31',after='trial'):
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

    duration=[t.start(5085)-t.start(4985) for t in takes[18]]
    live(18,'Virage contre la paroi','Temps réel   /   mur violet à gauche',4930,650)
    l,r=takes[18]
    zoom=[(l.at[k],r.at[k]) for k in range(5069,5101)]
    add(18,'Passage au ras du mur','Ralenti   /   10 rafraîchissements par pas',
        [p for p in zoom for _ in range(10)])
    hold(18,'Stries sur la paroi','Pas 5 085   /   agrandissement ×2',5085,(0,40))
    hold(18,'Vue complète','Pas 5 085   /   même angle de vue',5085)
    live(9,'Entrée dans la salle','Temps réel   /   bord droit',1034,410)
    hold(9,'Relief métallique','Pas 1 091   /   agrandissement ×2',1091,(160,42))
    live(17,'Garde et conduite','Temps réel   /   mêmes commandes',11845,1270)
    i,j=[t.start(12265) for t in takes[17]]
    assert np.array_equal(takes[17][0].rgb[i],takes[17][1].rgb[j])
    hold(17,'Contrôle du premier plan','Pas 12 265   /   images natives identiques',12265)
    live(17,'Mur au contact','Temps réel   /   mêmes commandes',22140,520)
    hold(17,'Détail de la paroi','Pas 22 262   /   agrandissement ×2',22262,(160,44))
    summary=dict(levels=check,level18_refreshes_4985_to_5085=duration,frames=len(frames),
                 duration=round(len(frames)/RATE,3),scenes=scenes)
    (out/'Comparatif-31-32.json').write_text(json.dumps(summary,ensure_ascii=False,indent=2)+'\n')
    with (out/'Comparatif-31-32.csv').open('w',newline='') as f:
        csvout=csv.writer(f,delimiter=';',lineterminator='\n')
        csvout.writerow(['image','niveau','vbl31','pas31','x31','y31','angle31','vbl32','pas32','x32','y32','angle32'])
        for k,(n,i,j,_) in enumerate(frames):
            a,b=takes[n]
            csvout.writerow([k,*a.tr[i,:6],*b.tr[j,1:6]])
    assert len(sound)==4*pos(len(frames))
    pcm=root/'comparison32.s16'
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
        for x,t,c in [(24,'31','AABED9'),(680,'32','67E5CB')]:
            vf.extend([label('CITADEL   '+t,str(x),49,27,c),
                       label('AVANT' if t=='31' else 'APRÈS',str(x+640)+'-tw',56,17,c),
                       f'drawbox=x={x}:y=90:w=640:h=3:c=0x{c}:t=fill'])
        for scene in parts:
            when='' if len(parts)==1 else ":enable='between(n,%d,%d)'"%(scene['first'],scene['last'])
            vf.extend([label('NIVEAU   %02d'%scene['level'],'24',568,15,'67E5CB',when),
                       label(scene['title'],'24',595,24,'F0F6FF',when),
                       label(scene['info'],'w-tw-24',595,20,'CEDBE9',when)])
        return ','.join(vf)

    cmd=['ffmpeg','-nostdin','-v','error','-y','-filter_threads','1','-f','rawvideo',
         '-framerate','15625/264','-pix_fmt','rgb24','-s','648x224','-i','-']
    for scene,filename in ((scenes[2],'Relief-32.png'),(scenes[3],'Apercu-31-32.png')):
        subprocess.run(cmd+['-vf',filters([scene]),'-frames:v','1','-threads','1',str(out/filename)],
                       input=pixel(frames[scene['first']]),check=True)
    with subprocess.Popen(cmd+['-f','s16le','-ar','55556','-ac','2','-i',str(pcm),
          '-vf',filters(scenes)+',format=yuv420p','-c:a','aac','-b:a','144k','-ar','48000',
          '-c:v','libx264','-threads','1','-preset','veryfast','-crf','13','-movflags','+faststart',
          str(out/'Citadel-31-32.mp4')],stdin=subprocess.PIPE) as proc:
        for frame in frames:
            proc.stdin.write(pixel(frame))
        proc.stdin.close()
        if proc.wait(): raise RuntimeError('FFmpeg')
    print(check,duration,len(frames))


if __name__=='__main__':
    compare(*map(Path,sys.argv[1:3]),*sys.argv[3:])
