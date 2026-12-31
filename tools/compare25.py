"""Trois ROM 68000, même parcours. Le film ne redessine aucun pixel du jeu."""
from compare24 import take, first, label
from pathlib import Path
import sys, subprocess, csv
import numpy as np

def compare(root,out):
    takes=[take(root/f'clip{i}') for i in (23,24,25)]
    traces=[p[0] for p in takes]
    def starts(t):
        indices=[first(tr,t) for tr in traces]
        assert all(np.array_equal(tr[i,2:6],traces[0][indices[0],2:6]) for i,tr in zip(indices,traces))
        return np.array(indices)
    begin,slow,stop=map(starts,[11990,12254,12302])
    pairs=np.vstack([begin+np.arange(900)[:,None],slow+np.arange(160).repeat(4)[:,None],
                     np.tile(stop,(178,1))])
    with (out/'Comparatif-23-24-25.csv').open('w',newline='') as f:
        writer=csv.writer(f,delimiter=';',lineterminator='\n')
        writer.writerow(['image','vbl23','pas23','vbl24','pas24','vbl25','pas25'])
        for k,indices in enumerate(pairs):
            events=[tr[i,1:6] for tr,i in zip(traces,indices)]
            if k>=900: assert all(np.array_equal(e[1:],events[0][1:]) for e in events)
            writer.writerow([k,*[n for e in events for n in e[:2]]])
    pcm=np.memmap(root/'clip25/play.pcm',dtype='<i2',mode='r').reshape(-1,2)
    assert abs(len(pcm)-len(traces[2])*2816/3)<=1
    pos=lambda i:round(i*2816/3)
    audio=pcm[pos(begin[2]):pos(begin[2]+900)].copy()
    audio[-2048:]=(audio[-2048:]*np.linspace(1,0,2048)[:,None]).astype('<i2')
    raw=root/'cut25.s16'
    raw.write_bytes(audio.tobytes()+bytes(pos(len(pairs)-900)*4))
    filters=['scale=1920:448:flags=neighbor','pad=1920:592:0:72:color=0x0B1522']
    for i,title in enumerate(['Textures initiales','Zoom centré','Détail adaptatif']):
        colour=['DCE6F3','B8CEFF','79F4D3'][i]
        filters += [label('CITADEL   '+str(23+i),640*i+24,21,28,colour),
                    label(title,640*i+291,26,20,colour)]
    filters += [label('NIVEAU   17      /      AES    ·    12 MHz',24,545,21,'DCE6F3'),
                label('Vitesse réelle    ·    Son de la 25','w-tw-24',545,21,'DCE6F3',":enable='lt(n,900)'"),
                label('Ralenti ×4    ·    Même caméra','w-tw-24',545,21,'79F4D3',":enable='between(n,900,1539)'"),
                label('Arrêt sur image    ·    Pas 12 302','w-tw-24',545,21,'79F4D3',":enable='gte(n,1540)'")]
    cmd=['ffmpeg','-nostdin','-loglevel','error','-y','-f','rawvideo','-framerate','15625/264','-pix_fmt','rgb24',
         '-s','960x224','-i','-','-f','s16le','-ar','55556','-ac','2','-i',str(raw),'-vf',','.join(filters+['format=yuv420p']),
         '-c:a','aac','-b:a','160k','-ar','48000','-c:v','libx264','-threads','4','-preset','veryfast','-crf','13',
         '-movflags','+faststart',str(out/'Citadel-23-24-25.mp4')]
    with subprocess.Popen(cmd,stdin=subprocess.PIPE) as proc:
        for k,indices in enumerate(pairs):
            row=np.concatenate([p[1][i] for p,i in zip(takes,indices)],axis=1).tobytes()
            proc.stdin.write(row)
            if k in (1140,1540):
                name='Panneau' if k==1540 else 'Garde'
                graph=filters[:9]+[label('Pas '+str(traces[0][indices[0],2]),'w-tw-24',545,21,'79F4D3')]
                subprocess.run(cmd[:cmd.index('-f',cmd.index('-i'))]+['-vf',','.join(graph),'-frames:v','1',str(out/(name+'-23-24-25.png'))],input=row,check=True)
        proc.stdin.close()
        if proc.wait(): raise RuntimeError('ffmpeg')
    print(len(pairs),'frames, 160 synchronized refreshes at quarter speed, 1 held frame')

if __name__=='__main__':
    compare(*map(Path,sys.argv[1:]))
