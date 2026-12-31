"""Two independent AES captures, integer zoom. Reject changes before encoding."""
import csv, hashlib, json, subprocess, sys
from pathlib import Path
import numpy as np
from compare24 import take, first, label

def compare(root, out):
    a, left = take(root/'clip25')
    b, right = take(root/'clip26')
    if not np.array_equal(a,b) or len(a)!=1300:
        raise ValueError('Timing or camera mismatch')
    for start in range(0,len(a),16):
        if not np.array_equal(left[start:start+16], right[start:start+16]):
            raise ValueError(f'Raw RGB mismatch from frame {start}')
    def digest(path):
        with path.open('rb') as f:
            return hashlib.file_digest(f,'sha256').hexdigest()
    check = {}
    for name in ('play.rgb','play.pcm','display.frames.csv','run.csv'):
        hashes = [digest(root/sub/name) for sub in ('clip25','clip26')]
        if hashes[0]!=hashes[1]:
            raise ValueError(name)
        check[name] = hashes[0]
    begin, slow, hold = (first(a,k) for k in (11990,12254,12302))
    pairs=np.r_[begin:begin+900, np.repeat(np.arange(slow,slow+160),4), np.full(178,hold)]
    if pairs.min()<0 or pairs.max()>=len(a):
        raise ValueError('Capture too short')
    check.update(compared_rgb_frames=len(a), compared_pixels=len(a)*320*224, different_pixels=0,
                 film_frames=len(pairs), rgb_changes=int(a[begin:begin+900,6].sum()))
    (out/'Comparatif-25-26.json').write_text(json.dumps(check,indent=2)+'\n')
    with (out/'Comparatif-25-26.csv').open('w',newline='') as f:
        writer=csv.writer(f,delimiter=';',lineterminator='\n')
        writer.writerow(['image','vbl25','pas25','vbl26','pas26','x','y','angle'])
        for k,i in enumerate(pairs):
            writer.writerow([k,*a[i,1:3],*b[i,1:6]])
    pcm=np.memmap(root/'clip26/play.pcm',dtype='<i2',mode='r').reshape(-1,2)
    if abs(len(pcm)-len(a)*2816/3)>1:
        raise ValueError('Unexpected PCM duration')
    pos=lambda i:round(i*2816/3)
    audio=pcm[pos(begin):pos(begin+900)].copy()
    audio[-2048:]=(audio[-2048:]*np.linspace(1,0,2048)[:,None]).astype('<i2')
    raw=root/'cut26.s16'
    raw.write_bytes(audio.tobytes()+bytes(pos(len(pairs)-900)*4))
    filters=['scale=1280:448:flags=neighbor','pad=1280:608:0:80:color=0x091423',
        'drawbox=x=0:y=76:w=640:h=4:c=0x86A2C0:t=fill',
        'drawbox=x=640:y=76:w=640:h=4:c=0x59E3C0:t=fill']
    for i,(tag,title,color) in enumerate([('25','Modules locaux','B7C9DD'),('26','IR68 commun','68E8C9')]):
        filters.extend([label('CITADEL   '+tag,640*i+24,23,29,color),
                        label(title,640*i+320,30,19,'D7E1F0')])
    filters.extend([label('NIVEAU 17    /    AES    ·    12 MHz',24,546,18,'B7C9DD'),
                    label('Aucun pixel différent sur 1 300 images sources',24,574,16,'68E8C9'),
                    label('Vitesse réelle   ·   Son de la 26','w-tw-24',553,20,'FFFFFF',":enable='lt(n,900)'"),
                    label('Ralenti  ×4   ·   Approche du garde','w-tw-24',553,20,'FFFFFF',":enable='between(n,900,1539)'"),
                    label('Arrêt sur image   ·   Pas 12 302','w-tw-24',553,20,'FFFFFF',":enable='gte(n,1540)'")])
    cmd=['ffmpeg','-nostdin','-v','error','-y','-filter_threads','1','-f','rawvideo','-framerate','15625/264','-pix_fmt','rgb24',
         '-s','640x224','-i','-','-f','s16le','-ar','55556','-ac','2','-i',str(raw),'-vf',','.join(filters+['format=yuv420p']),
         '-c:a','aac','-b:a','144k','-ar','48000','-c:v','libx264','-threads','1','-preset','veryfast','-crf','13',
         '-movflags','+faststart',str(out/'Citadel-25-26.mp4')]
    with subprocess.Popen(cmd, stdin=subprocess.PIPE) as proc:
        for i in pairs:
            proc.stdin.write(np.concatenate((left[i],right[i]), axis=1).tobytes())
        proc.stdin.close()
        if proc.wait(): raise RuntimeError('FFmpeg')
    print(check)

if __name__=='__main__':
    compare(*map(Path,sys.argv[1:]))
