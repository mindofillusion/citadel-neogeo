"""Comparaison de deux relectures AES du niveau 17. Aucun dessin dans les captures."""
from pathlib import Path
import ast, csv, subprocess, sys
import numpy as np


def take(root):
    [(start,end)] = ast.literal_eval((root/'clips.txt').read_text())
    pix = np.memmap(root/'play.rgb',dtype='u1',mode='r').reshape(end-start,224,320,3)
    tr = np.loadtxt(root/'display.frames.csv',dtype=int,skiprows=1,delimiter=';')
    tr = tr[(tr[:,1]>=start)&(tr[:,1]<end)]
    assert np.array_equal(tr[:,1],np.arange(start,end))
    assert np.all(tr[:,0]==17)
    for i in range(1,len(tr)):
        assert int(np.any(pix[i]!=pix[i-1]))==tr[i,6]
    return tr,pix


def first(trace,tick):
    return int(np.where((trace[:,2]==tick)&(trace[:,6]==1))[0][0])


def label(text,x,y,size,color,when=''):
    f='/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf'
    return f"drawtext=fontfile={f}:text='{text}':x={x}:y={y}:fontsize={size}:fontcolor=0x{color}"+when


def main(before,after,out):
    l,lp=take(before)
    r,rp=take(after)
    lo,ro=first(l,11990),first(r,11990)
    left,right=first(l,12254),first(r,12254)
    assert np.array_equal(l[left:left+120,2:6],r[right:right+120,2:6])
    pairs=[(lo+i,ro+i) for i in range(900)]+[(left+i//4,right+i//4) for i in range(480)]
    with (out/'Comparatif-23-24.csv').open('w',newline='') as f:
        writer=csv.writer(f,delimiter=';',lineterminator='\n')
        writer.writerow(['image','vbl23','pas23','vbl24','pas24'])
        for k,(a,b) in enumerate(pairs):
            writer.writerow([k,*l[a,1:3],*r[b,1:3]])
    pcm=np.memmap(after/'play.pcm',dtype='<i2',mode='r').reshape(-1,2)
    assert abs(len(pcm)-len(r)*2816/3)<=1
    pos=lambda i: round(i*2816/3)
    audio=pcm[pos(ro):pos(ro+900)].copy()
    audio[-2048:]=(audio[-2048:]*np.linspace(1,0,2048)[:,None]).astype('<i2')
    Path('cut24.s16').write_bytes(audio.tobytes()+bytes(pos(480)*4))
    filters=['scale=1280:448:flags=neighbor','pad=1280:576:0:64:color=0x0B1522',
        label('CITADEL   23',24,18,26,'DCE6F3'),label('AVANT',530,24,17,'A9BFD4'),
        label('CITADEL   24',664,18,26,'76E6CA'),label('APRÈS',1170,24,17,'76E6CA'),
        label('NIVEAU 17     /     AES   ·   12 MHz',24,533,19,'DCE6F3'),
        label('Vitesse réelle   ·   Son de la 24','w-tw-24',533,19,'A9BFD4',":enable='lt(n,900)'"),
        label('Ralenti ×4   ·   Rotation et impact','w-tw-24',533,19,'76E6CA',":enable='gte(n,900)'"),
        'format=yuv420p']
    cmd=['ffmpeg','-nostdin','-loglevel','error','-y','-f','rawvideo','-framerate','15625/264','-pix_fmt','rgb24',
         '-s','640x224','-i','-','-f','s16le','-ar','55556','-ac','2','-i','cut24.s16','-vf',','.join(filters),
         '-c:a','aac','-b:a','160k','-ar','48000','-c:v','libx264','-threads','3','-preset','veryfast','-crf','14',
         '-movflags','+faststart',str(out/'Citadel-23-24.mp4')]
    with subprocess.Popen(cmd,stdin=subprocess.PIPE) as proc:
        for i,j in pairs:
            proc.stdin.write(np.concatenate((lp[i],rp[j]),axis=1).tobytes())
        proc.stdin.close()
        assert proc.wait()==0
    for tick in (12264,12278,12286):
        frame=900+4*(first(l,tick)-left)
        subprocess.run(['ffmpeg','-nostdin','-v','error','-y','-i',str(out/'Citadel-23-24.mp4'),
                        '-vf',f"select='eq(n,{frame})'",'-frames:v','1',str(out/f'Vue-{tick}.png')],check=True)
    print('900 native refreshes and 120 synchronized refreshes repeated four times')


if __name__=='__main__':
    main(*map(Path,sys.argv[1:]))
