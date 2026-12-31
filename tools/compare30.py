"""Two AES recordings. Native timing followed by views matched by simulation step."""
import csv, json, subprocess, sys
from pathlib import Path
import numpy as np
from compare24 import first, label
import ast

def take(root,level=17):
    [(start,end)] = ast.literal_eval((root/'clips.txt').read_text())
    pix = np.memmap(root/'play.rgb',dtype='u1',mode='r').reshape(end-start,224,320,3)
    tr = np.loadtxt(root/'display.frames.csv',dtype=int,skiprows=1,delimiter=';')
    tr = tr[(tr[:,1]>=start)&(tr[:,1]<end)]
    assert np.array_equal(tr[:,1],np.arange(start,end))
    assert np.all(tr[:,0]==level)
    for i in range(1,len(tr)):
        assert int(np.any(pix[i]!=pix[i-1]))==tr[i,6]
    return tr,pix

def compare(root, out):
    a,left=take(root/'clip29')
    b,right=take(root/'clip30')
    ia=first(a,11990)
    ib=first(b,11990)
    pairs=[(ia+j,ib+j) for j in range(900)]
    if not np.array_equal(a[ia,2:6],b[ib,2:6]): raise ValueError('initial pose')
    matched={}
    for tick in range(11990,12340):
        try:
            i,j=first(a,tick),first(b,tick)
        except IndexError:
            continue
        if not np.array_equal(a[i,2:6],b[j,2:6]): raise ValueError(f'camera {tick}')
        matched[tick]=(i,j,int(np.any(left[i]!=right[j],axis=2).sum()))
    # 10 refreshes per step. No frame interpolation and no mixing BIOS.
    for tick in range(12254,12302):
        pairs.extend([matched[tick][:2]]*10)
    for tick in (12265,):
        pairs.extend([matched[tick][:2]]*178)
    start9=len(pairs)
    c,near_l=take(root/'zoom29',9)
    d,near_r=take(root/'zoom30',9)
    near={}
    for tick in range(1080,1155):
        i,j=first(c,tick),first(d,tick)
        assert np.array_equal(c[i,2:6],d[j,2:6])
        near[tick]=(i,j,int(np.any(near_l[i]!=near_r[j],axis=2).sum()))
        pairs.extend([(i,j)]*4)
    pairs.extend([near[1130][:2]]*178)
    corridor=len(pairs)
    e,run_l=take(root/'run29',9)
    f,run_r=take(root/'run30',9)
    il,ir=first(e,2970),first(f,2970)
    assert np.array_equal(e[il,2:6],f[ir,2:6])
    duration=[first(tr,3070)-i for tr,i in [(e,il),(f,ir)]]
    pairs.extend((il+k,ir+k) for k in range(355))
    assert corridor==2036
    check=dict(corridor_refreshes=duration,compared_steps=len(matched), different_views=sum(v[2]>0 for v in matched.values()),
               native_refreshes=900, film_frames=len(pairs), hold=[12265,1130], level9_steps=len(near),level9_different=sum(x[2]>0 for x in near.values()),
               different_pixels_at_12265=matched[12265][2],different_pixels_at_1130=near[1130][2])
    (out/'Comparatif-29-30.json').write_text(json.dumps(check,indent=2)+'\n')
    with (out/'Comparatif-29-30.csv').open('w',newline='') as output:
        writer=csv.writer(output,delimiter=';',lineterminator='\n')
        writer.writerow(['image','niveau','vbl29','pas29','x29','y29','angle29','vbl30','pas30','x30','y30','angle30'])
        for k,(i,j) in enumerate(pairs):
            u,v=(a,b) if k<start9 else (c,d) if k<corridor else (e,f)
            writer.writerow([k,*u[i,:6],*v[j,1:6]])
    pcm=np.memmap(root/'clip30/play.pcm',dtype='<i2',mode='r').reshape(-1,2)
    if abs(len(pcm)-len(b)*2816/3)>1:
        raise ValueError('Unexpected PCM duration')
    pos=lambda i:round(i*2816/3)
    audio=pcm[pos(ib):pos(ib+900)].copy()
    audio[-2048:]=(audio[-2048:]*np.linspace(1,0,2048)[:,None]).astype('<i2')
    raw=root/'cut30.s16'
    raw.write_bytes(audio.tobytes()+bytes(pos(len(pairs)-900)*4))
    filters=['scale=1280:448:flags=neighbor','pad=1280:608:0:80:color=0x091423',
        'drawbox=x=0:y=76:w=640:h=4:c=0x86A2C0:t=fill',
        'drawbox=x=640:y=76:w=640:h=4:c=0x59E3C0:t=fill']
    for i,(tag,title,color) in enumerate([('29','Avant','B7C9DD'),('30','Après','68E8C9')]):
        filters.extend([label('CITADEL   '+tag,640*i+24,23,29,color),
                        label(title,640*i+490,28,21,color)])
    filters.extend([label('NIVEAU 17    /    AES    ·    12 MHz',24,546,18,'B7C9DD',":enable='lt(n,1558)'"),
                    label('NIVEAU 9    /    AES    ·    12 MHz',24,546,18,'B7C9DD',":enable='gte(n,1558)'"),
                    label('Deux exécutions indépendantes',24,574,16,'68E8C9'),
                    label('Vitesse réelle   ·   Son de la 30','w-tw-24',553,20,'FFFFFF',":enable='lt(n,900)'"),
                    label('Ralenti   ·   Même pas de simulation','w-tw-24',553,20,'FFFFFF',":enable='between(n,900,1379)'"),
                    label('Pas 12 265   ·   Largeur du tuyau de 96 à 112 pixels','w-tw-24',553,20,'FFFFFF',":enable='between(n,1380,1557)'"),
                    label('Ralenti   ·   Paroi de très près','w-tw-24',553,20,'FFFFFF',":enable='between(n,1558,1857)'"),
                    label('Pas 1 130   ·   Coin supérieur gauche agrandi','w-tw-24',553,20,'FFFFFF',":enable='between(n,1858,2035)'")])
    # Zoom the original pixels only during the still.
    focus=("split=3[screen][l][r];[l]crop=80:56:0:0[lc];"
           "[r]crop=80:56:320:0[rc];[lc][rc]hstack,scale=640:224:flags=neighbor[uv];"
           "[screen][uv]overlay=0:0:format=rgb:enable='between(n,1858,2035)'")
    race=label(f'100 pas   ·   {duration[0]} et {duration[1]} rafraîchissements',
               'w-tw-24',553,20,'FFFFFF',":enable='gte(n,2036)'")
    cmd=['ffmpeg','-nostdin','-v','error','-y','-filter_threads','1','-f','rawvideo','-framerate','15625/264','-pix_fmt','rgb24',
         '-s','640x224','-i','-','-f','s16le','-ar','55556','-ac','2','-i',str(raw),'-vf',','.join([focus]+filters+[race,'format=yuv420p']),
         '-c:a','aac','-b:a','144k','-ar','48000','-c:v','libx264','-threads','1','-preset','veryfast','-crf','13',
         '-movflags','+faststart',str(out/'Citadel-29-30.mp4')]
    with subprocess.Popen(cmd, stdin=subprocess.PIPE) as proc:
        for k,(i,j) in enumerate(pairs):
            u,v=(left,right) if k<start9 else (near_l,near_r) if k<corridor else (run_l,run_r)
            proc.stdin.write(np.concatenate((u[i],v[j]), axis=1).tobytes())
        proc.stdin.close()
        if proc.wait(): raise RuntimeError('FFmpeg')
    # Reuse the exact comparison layout for the lossless still.
    i,j=matched[12265][:2]
    frame=np.concatenate((left[i],right[j]),axis=1).tobytes()
    subprocess.run(['ffmpeg','-nostdin','-v','error','-y','-filter_threads','1','-f','rawvideo','-pix_fmt','rgb24',
         '-s','640x224','-i','-','-vf',','.join(filters[:11]+[filters[-3].split(':enable')[0]]),
         '-frames:v','1','-threads','1',str(out/'Apercu-29-30.png')],input=frame,check=True)
    print(check)

if __name__=='__main__':
    compare(*map(Path,sys.argv[1:]))
