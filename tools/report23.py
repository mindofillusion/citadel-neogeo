"""Tableau comparatif produit à partir des mesures vérifiées de chaque niveau."""
from pathlib import Path
from qualify import read,metrics
import csv


def run(base):
    versions=(18,21,22,23)
    total=[]
    levels=[{'niveau':i+1} for i in range(21)]
    for v in versions:
        frames=read(base/f'ir68-{v}-aes.csv')
        windows=read(base/f'ir68-{v}-windows.csv')
        engine=read(base/f'ir68-{v}-engine.csv')
        count,span,slow,motion=metrics(frames,windows)
        for row,f,w,e in zip(levels,frames,windows,engine,strict=True):
            for key,field in [('ips',f['rgb_fps']),('moteur',e['fps']),('sous20',w['slow_moving']),
                              ('mouvement',w['moving']),('rafraichissements',f['refreshes'])]:
                row[f'{key}_{v}']=field
        ticks=sum(int(e['intervals']) for e in engine)
        time=sum(int(e['refreshes']) for e in engine)
        total.append(dict(version=v,images=count,rafraichissements=span,ips=round(count*15625/(264*span),6),
                          pas=ticks,simulation=round(ticks*15625/(264*time),6),sous20=slow,mouvement=motion,
                          pourcentage=round(100*slow/motion,6)))
    for name,rows in [('summary',total),('stages',levels)]:
        with (base/f'ir68-23-{name}.csv').open('w') as f:
            writer=csv.DictWriter(f, fieldnames=list(rows[0]), delimiter=';',lineterminator='\n')
            writer.writeheader()
            writer.writerows(rows)


if __name__=='__main__':
    run(Path(__file__).resolve().parents[1]/'validation')
