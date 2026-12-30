"""Comparer des séquences complètes indépendamment des rafraîchissements répétés."""
from pathlib import Path
import argparse
import csv
import subprocess as sp
import tempfile


def get(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter=';'))


def compare(reference, old_windows, captures, dest, target):
    baseline=get(reference)
    previous=get(old_windows)
    groups=[]
    if not captures or not baseline or len(previous)!=len(baseline):
        raise ValueError('Tables incomplètes')
    with tempfile.TemporaryDirectory() as work:
        tmp=Path(work)
        source=Path(__file__).resolve().parents[1]/'ir68_fps/tools/pacing_csv.rs'
        sp.run(['rustc','--edition','2021','-O',source,'-o',tmp/'pacing'],check=True)
        for folder in captures:
            with (folder/'display.frames.csv').open('rb') as obs, (tmp/'stats.csv').open('wb') as out:
                sp.run([tmp/'pacing','60',str(target),'20'],stdin=obs,stdout=out,check=True)
            groups.extend(zip(get(folder/'display.csv'),get(tmp/'stats.csv'),strict=True))
    result=[]
    for before,old,(now,win) in zip(baseline,previous,groups,strict=True):
        if len(set(r['level'] for r in (before,old,now,win)))!=1:
            raise ValueError('Niveaux désalignés')
        for f in ('rgb_changes','sha256_bgr'):
            if before[f]!=now[f]:
                raise ValueError(f"Niveau {now['level']} différent pour {f}")
        for row,stat in ((before,old),(now,win)):
            if (row['refreshes']!=stat['span'] or row['rgb_changes']!=stat['changes']
                    or abs(float(row['rgb_fps'])-float(stat['rgb_fps']))>0.00011):
                raise ValueError('Tableau de fenêtres incompatible')
        result.append(dict(level=int(now['level']),changes=int(now['rgb_changes']),
            before=int(before['refreshes']),after=int(now['refreshes']),
            saved=int(before['refreshes'])-int(now['refreshes']),
            fps_before=before['rgb_fps'],fps_after=now['rgb_fps'],
            movement_before=old['moving'],movement_after=win['moving'],
            slow_before=old['slow_moving'],slow_after=win['slow_moving'],
            sha256_bgr=now['sha256_bgr']))
    if not result:raise ValueError('Aucune séquence')
    dest.mkdir()
    for name,rows in [('comparison',result),('windows',[r for _,r in groups]),('cadence',[r for r,_ in groups])]:
        with (dest/(name+'.csv')).open('x') as out:
            table=csv.DictWriter(out,fieldnames=rows[0].keys(),delimiter=';',lineterminator='\n')
            table.writeheader()
            table.writerows(rows)
    def total(key):
        return sum(int(row[key]) for row in result)
    print('niveaux',len(result),'changements',total('changes'),'rafraîchissements gagnés',total('saved'))
    for stage in ('before','after'):
        print(stage,total(stage),round(total('changes')*15625/(264*total(stage)),5),
              'sous le seuil en mouvement',total('slow_'+stage),'/',total('movement_'+stage))
    print('VERIFIED')


if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('reference',type=Path)
    parser.add_argument('old_windows',type=Path)
    parser.add_argument('dest',type=Path)
    parser.add_argument('captures',nargs='+',type=Path)
    args=parser.parse_args()
    compare(args.reference,args.old_windows,args.captures,args.dest,20)
