"""Montage de captures Geo-Lith. Aucun rééchantillonnage temporel."""
from pathlib import Path
import numpy as np
import ast, csv, subprocess, sys
root, out = map(Path,sys.argv[1:])
def load(version):
    d=root/f"clip{version}"
    spans=ast.literal_eval((d/'clips.txt').read_text())
    frames=np.memmap(d/'play.rgb',dtype='u1',mode='r').reshape(-1,224,320,3)
    ts=np.concatenate([np.arange(a,b) for a,b in spans])
    assert len(ts)==len(frames)
    trace=np.loadtxt(d/'display.frames.csv',dtype='i4',delimiter=';',skiprows=1)
    idx=ts-trace[0,1]
    assert (trace[idx,1]==ts).all()
    # Compter les changements sur les 60 derniers intervalles, même au début du clip.
    counts=trace[:,6].cumsum()
    for i in range(1,len(ts)):
        if ts[i]==ts[i-1]+1:
            assert int((frames[i]!=frames[i-1]).any())==trace[idx[i],6]
    return frames,trace[idx,2],counts[idx]-counts[idx-60],trace[idx,6],ts,trace[idx,3:6]
def stamp(n):
    v=round(n*26400/15625)
    return f'0:{v//6000:02}:{v//100%60:02}.{v%100:02}'
def label(a,b,x,y,value,size=26,color='F7F9FA'):
    return (f'Dialogue: 0,{stamp(a)},{stamp(b)},Label,,0,0,0,,'
            f'{{\\pos({x},{y})\\fs{size}\\1c&H{color[4:]}{color[2:4]}{color[:2]}&}}{value}\n')
def make():
    left,right=load(22),load(23)
    n=460
    sub="""[Script Info]
ScriptType: v4.00+
PlayResX: 1280
PlayResY: 576
[V4+ Styles]
Format: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, Bold, Italic, Underline, StrikeOut, ScaleX, ScaleY, Spacing, Angle, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding
Style: Label,DejaVu Sans,26,&H00FFFFFF,&H00FFFFFF,&H00000000,&H00000000,-1,0,0,0,100,100,0,0,1,0,0,7,0,0,0,1
[Events]
Format: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text
"""
    sub+=label(0,3*n,23,17,'CITADEL 22     /     IR68 P47',30)+label(0,3*n,663,17,'CITADEL 23     /     IR68 P48',30,'6BF5D9')
    for k in range(3):
        sub+=label(k*n,(k+1)*n,23,531,f'PASSAGE {k+1}     /     NIVEAU 17     /     AES     /     12 MHz',22,'D9E5F4')
    sub+=label(0,3*n,671,531,'Cadence visible sur 60 rafraîchissements',23,'D9E5F4')
    starts=[]
    csvrows=[]
    for j,tick in enumerate([2840,12160,12910]):
        start=[]
        for frames,ticks,counts,changes,ts,poses in (left,right):
            i=int(np.where((ticks>=tick)&(changes==1))[0][0])
            assert i+n<=(j+1)*600
            start.append(i)
        assert left[1][start[0]] == right[1][start[1]] == tick
        assert np.array_equal(left[5][start[0]],right[5][start[1]])
        for i in range(n):
            pair=[k+i for k in start]
            csvrows.append([j+1,i]+[int(d[k][p]) for d,p in zip([left,right],pair) for k in [4,1,2]])
        for side,(data,base) in enumerate(zip((left,right),start)):
            ids=[base+i for i,b in enumerate(data[3][base:base+n]) if b]
            print(j+1,22+side,'changes',len(ids)-1,'slow windows',int((data[2][base:base+n]<=20).sum()),'start',base)
            times=data[2][base:base+n]
            boundaries=[0]+[k for k in range(1,n) if times[k-1]!=times[k]]+[n]
            for a,b in zip(boundaries,boundaries[1:]):
                fps=times[a]*15625/264/60
                sub+=label(j*n+a,j*n+b,465+side*640,16,f'{fps:.2f} ips'.replace('.',','),30,'FFAE65' if fps<20 else 'F4F7FF')
            if side==0:
                reference=ids
            else:
                for p,q in zip(reference,ids):
                    assert np.array_equal(left[0][p],right[0][q]), (p,q)
                    assert left[1][p]==right[1][q] and np.array_equal(left[5][p],right[5][q]), (p,q)
        starts.append(start)
    Path('cadence.ass').write_text(sub)
    with (out/'Comparatif-22-23.csv').open('w') as f:
        writer=csv.writer(f,delimiter=';',lineterminator='\n')
        writer.writerow(['scene','image','vbl22','tick22','changes60_22','vbl23','tick23','changes60_23'])
        writer.writerows(csvrows)
    # Les trois prises ont la même longueur. Utiliser uniquement le son
    # de la console de droite. Découper par indice de VBL dans la prise.
    pcm=np.memmap(root/'clip23/play.pcm',dtype='<i2',mode='r').reshape(-1,2)
    assert len(pcm)*3 == len(right[0])*2816
    pos=lambda i: round(i*2816/3)
    with Path('clip23.s16').open('wb') as audio:
        for _,b in starts:
            audio.write(pcm[pos(b):pos(b+n)].tobytes())
    command=['ffmpeg','-loglevel','error','-y','-f','rawvideo','-framerate','15625/264','-pix_fmt','rgb24',
             '-s','640x224','-i','-',
             '-f','s16le','-ar','55556','-ac','2','-i','clip23.s16','-vf','scale=1280:448:flags=neighbor,pad=1280:576:0:64:color=0x0B1522,ass=cadence.ass,format=yuv420p',
             '-c:a','aac','-b:a','160k','-ar','48000','-c:v','libx264','-threads','3','-preset','veryfast','-crf','15','-movflags','+faststart',str(out/'Citadel-22-23.mp4')]
    with subprocess.Popen(command,stdin=subprocess.PIPE) as proc:
        for a,b in starts:
            for i in range(n):
                proc.stdin.write(np.concatenate((left[0][a+i],right[0][b+i]),axis=1).tobytes())
        proc.stdin.close()
        assert proc.wait()==0

if __name__=='__main__':make()
