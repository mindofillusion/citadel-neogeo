"""Banc Geo-Lith. Seules les commandes du joueur sont envoyées à la ROM."""
from runner import boot,C
import os,sys,struct,hashlib,math
from pathlib import Path
import numpy as np
root=Path(os.environ['SER5DIR'])/'tmp/ir68_fps'
bios=sys.argv[1];level=int(sys.argv[2]);length=int(sys.argv[3])
file=sys.argv[4] if len(sys.argv)>4 else 'check'
cart=bytearray((root/os.getenv('IR68_GAME','demo.neo')).read_bytes())
digest=hashlib.sha256(cart).hexdigest()
d=boot(0,cart,{'ngh':'0729'},'standard',0,bios=='aes')
a=d.workram()
def read(i):return int.from_bytes(C.string_at(a+i,2),'big')
def words(p,n):return struct.unpack('>'+str(n)+'H',C.string_at(a+p,n*2))
r=root/file;r.mkdir(exist_ok=True)
from display_trace import DisplayTrace
trace_display = DisplayTrace(r) if 'display-trace' in sys.argv else None
log=(r/'run.csv').open('w')
out=(r/'play.rgb').open('wb')
memory=(r/'vbl.bin').open('xb') if 'video-memory' in sys.argv else None
snd=(r/'play.pcm').open('wb')
log.write("frame;key;vbl;calls;mode;level;x;y;angle;phase;tick;hp;ammo;kills;exit;theme;gun;cards;fire;hurt;extras\n")
pixels=(r/'sequence.csv').open('w') if 'fingerprint' in sys.argv else None
if pixels:pixels.write('refresh;level;tick;sha256_rgb\n')
previous_pixels=previous_rgb=None
samples=(r/'verify.bin').open('wb')
rear=(r/'rear.bin').open('wb')
levels=(root/'levels.bin').read_bytes()
capture_from=int(os.getenv("IR68_CAPTURE_FROM",0))
ranges=[tuple(map(int,part.split('-'))) for part in os.getenv("IR68_REELS","").split(',') if part]
assert all(len(p)==2 and 0<=p[0]<p[1] for p in ranges)
if ranges:(r/'clips.txt').write_text(repr(ranges))
shot_frames=0;peak=0;displayed=0;checked=0;inspected=None
start=None;last=-1;played=0
auto="route" in sys.argv
detour="detour" in sys.argv
campaign='campaign' in sys.argv
def loadpath(n):
 prefix="supply" if n==level and "supply" in sys.argv else "detour" if detour else "route"
 if n>=int(os.environ.get("IR68_AID_FROM","99")) and prefix=="detour":prefix="aid"
 if n>=int(os.environ.get("IR68_RESTOCK_FROM","99")) and prefix in ("detour","aid"):
  prefix=os.environ.get("IR68_RESTOCK_ROUTE","restock")
 path=root/(prefix+str(n)+".txt")
 print("ROUTE",n,path.name,hashlib.sha256(path.read_bytes()).hexdigest(),flush=True)
 waypoints=[list(map(int,l.split())) for l in path.read_text().splitlines()]
 assert waypoints
 return waypoints
# Les parcours fixes s'arrêtent à l'entrée d'une carte. La manette
# reprend ensuite sur les plans demandés avec le véritable inventaire.
practice="training-replay" in sys.argv
source=os.getenv('IR68_CHAIN_REPLAY')
if practice:assert source and 21<=level<26 and not campaign
until=int(os.getenv('IR68_CHAIN_UNTIL',level))
fixed={}
expected={}
if source:
 assert auto and ((campaign and level<until<=21) or (practice and until==level+1)) and source!=file and not os.getenv('IR68_REPLAY')
 with (root/source/'run.csv').open() as f:
  next(f)
  edges=held=0
  for line in f:
   v=list(map(int,line.split(';')))
   mode,n,tick=v[4],v[5],v[10]
   if n>=until:break
   if mode==2 and tick:
    # B et D se déclenchent sur front. Deux pressions consécutives
    # peuvent être séparées par un relâchement entre deux calculs.
    press=(edges|(v[26]&~held))&160
    fixed.setdefault(n,{}).setdefault(tick,(v[26]&~160)|(edges&16)|press)
   if mode==3 or (practice and mode==4):expected.setdefault(n,(mode,*v[10:14],v[43]))
   edges=v[27] if mode==2 else 0
   held=v[26] if mode==2 else 0
 for n in range(level,until):
  assert len(fixed[n])==max(fixed[n]) and n in expected,n
 print("REPLAY",source,level,until,flush=True)
def commands(n):
 return [] if n in fixed else loadpath(n)
if auto:waypoints=commands(level)
current=level
saved=None
entry=None
retry=False
trial_from=int(os.getenv("IR68_TRIAL_FROM",99))
def profiles_for(index):
 levels=os.getenv(f"IR68_TRIALS_{index+1}",os.getenv("IR68_TRIALS","0"))
 choices=[int(v) for v in levels.split(',')]
 assert all(0<=v<=65535 for v in choices)
 return choices
profiles=profiles_for(level)
attempt=0
advisor=None
def assist(k,variant,op,stuck):
 global advisor
 if not variant or op!=0 or stuck>128:return k
 if advisor is None:
  advisor=C.CDLL(str(root/os.getenv("IR68_ADVISOR","pilot.so"))).ir68_steer
  advisor.argtypes=[C.c_void_p,C.c_uint16,C.c_uint16]
  advisor.restype=C.c_uint16
 return advisor(a,k,variant)
retry_level=int(os.getenv("IR68_RETRY_AT",level))
lastparts=0
def inventory():
 return (read(0x30e),read(0x310),read(0x318),read(0x34a),read(0x34e),*words(0x358,7))
# Se décaler avant la case encombrée et garder la marge jusqu'à la sortie du pilier.
def aimpoint(point):
 ex,ey,f,gx,gy,op,tx,ty=waypoints[point]
 xx,yy=128+gx*256,128+gy*256
 if op==3:
  xx+=64
  yy+=64
 elif op==0 and point and (waypoints[point-1][5]==3 or
      ('bypass' in sys.argv and point>=2 and waypoints[point-1][5]==1 and waypoints[point-2][5]==3)):
  # Un interrupteur sur la case du pilier ne supprime pas le décalage.
  if f in (0,2):xx+=64
  else:yy+=64
 return xx,yy
# La même touche est maintenue jusqu'au pas de simulation suivant, indépendamment
# de la durée du dessin. Les fronts des actions courtes sont rejoués par le bouton.
replay=os.getenv('IR68_REPLAY')
keys={}
if replay:
 assert not auto
 with (root/replay/'run.csv').open() as f:
  next(f)
  edges=0
  for line in f:
   v=list(map(int,line.split(';')))
   if v[4]==2 and v[5]==level and v[10]:
    keys.setdefault(v[10],v[26]|(edges&16))
   edges=v[27]
 assert keys and len(keys)==max(keys)
hold_from=int(os.getenv("IR68_HOLD_FROM",99))
priority_from=int(os.getenv("IR68_PRIORITY_FROM",99))
previous_command=None
pending_exit=None
accepted=0
switch_level=int(os.getenv("IR68_SWITCH_FROM",99))
point=0;finish=0;action=None;stuck=0;lastpoint=0;seen=0;aim=0
test_bag='arsenal' in sys.argv
bag_start=None
bag_events={16:64,62:128,103:8,144:4,185:64,222:256}
if test_bag:assert replay and not auto
resume=os.getenv('IR68_CONTINUE','').replace(' ','').upper()
typed={}
if resume:
 from code_test import alpha,walk
 assert len(resume)==20 and alpha.index(ord(resume[0]))==level
 typed[42]=64
 cursor=0
 when=60
 for c in resume.encode():
  value=alpha.index(c)
  for button in walk(cursor,value):
   typed[when]=button
   when+=4
  cursor=value
 typed[when+42]=256
 print('CODE',resume,'START',when+42,flush=True)
previous_pool=None
burst_test="spread" in sys.argv
samples_ok=missed=0
angles=set();groups=[0,0,0,0];oldlevel=-1
for j in range(length+800):
 t=j-start if start!=None else -1
 k=0
 load=60+level*5
 if 40<=t<40+level*5 and t%5==0:k=8
 if t==load:k=16
 if resume:
  load=when+42
  k=typed.get(t,0)
  if t==load:assert arr[0]==7 and words(0x456,1)==(20,)
  if t==load+32:assert arr[0]==2 and arr[1]==level
 if burst_test and t==30:k=128
 if "autoarm" in sys.argv and t==22:k=32
 if "autoarm" in sys.argv and t==36:assert read(0x498)==1
 if load+40<t<load+140:k=17
 if load+140<=t<load+222:k=8
 if load+222<=t<load+400:k=17
 if 'map' in sys.argv and load+222<=t<load+335:k=256 if t in (load+230,load+322) else 0
 if "orbit" in sys.argv and t>load:
  # Levier seul. Maintenir à droite pendant quatre tours, sans tirer.
  assert not auto and not replay
  k=8 if t>=load+46 else 0
 if auto and t>load:
  k=0
  if campaign and arr[0]==2 and arr[1]!=current:
   assert arr[1]==current+1 and saved is not None
   current=arr[1]
   profiles=profiles_for(current)
   attempt=0
   assert inventory()==(min(500,saved[0]),*saved[1:]),(saved,inventory())
   assert not any(words(0x366,4)) and not arr[13]
   print("CARRY",current,t,inventory(),flush=True)
   point=finish=stuck=lastpoint=aim=0
   action=None
   saved=None
   last=-1
   waypoints=commands(current)
   entry=None
  if arr[0]==2 and entry==None:
   entry=inventory()
   lastparts=entry[4]
   if 'progress' in sys.argv:
    hp,gun,owned,pieces,*stock=words(0x42c,11)
    assert (hp,stock[gun],gun,owned,pieces,*stock)==entry
  if retry and arr[0]==2:
   assert inventory()==entry,(entry,inventory())
   assert not any(words(0x366,4)) and not arr[13] and arr[6]==0
   print("RESTORED",current,t,entry,flush=True)
   if retry!="trial":break
   point=finish=stuck=lastpoint=aim=0
   inspected=action=None
   last=-1
   lastparts=entry[4]
   retry=False
   attempt+=1
   print("ATTEMPT",current,t,attempt,profiles[attempt],flush=True)
  if "progress" in sys.argv and arr[0] in (2,3,4):
   if arr[39]!=lastparts:
    assert arr[39]==lastparts+1 and arr[39]<=6
    m=levels[arr[1]*40000:][:32768]
    assert m[8*((arr[2]>>8)+64*(arr[3]>>8))+6]&31==20
    print("PART",arr[1],t,arr[39],arr[2]>>8,arr[3]>>8,flush=True)
    lastparts=arr[39]
  if arr[0]==2 and point<len(waypoints):
   x,y,angle=arr[2:5]
   while point<len(waypoints):
    ex,ey,f,gx,gy,op,tx,ty=waypoints[point]
    wx,wy=aimpoint(point)
    if op==1:
     if action==None or arr[6]-action<2:break
     action=None
    elif op==2:
     if x>>8!=tx or y>>8!=ty:break
    elif abs(x-wx)>22 or abs(y-wy)>22:break
    point+=1
   if point<len(waypoints):
    error=((64-f*64-angle+128)&255)-128
    k=4 if error>2 else 8 if error< -2 else 1
    if arr[33] or 'fire' in sys.argv:k|=16
    if abs(error)<=2:
     side=[x-wx,wy-y,wx-x,y-wy][f]
     ahead=[wy-y,wx-x,y-wy,x-wx][f]
     if ahead< -22:k=2|(k&16)
     if abs(side)>22:k=(68 if side>0 else 72)|(k&16)
     if op==1:
      if detour and action is None and (arr[17]&32):k=0
      else:
       if action is None: action=arr[6]
       k=32
    if point==lastpoint:stuck+=1
    else:stuck=0;lastpoint=point
    if stuck>(108 if campaign else 32) and 'aim' in sys.argv and op in (0,3):
     if not aim and stuck%12==0:
      near=[]
      for idx in range(read(0x22e)):
       actor=read(0xb300+12*18+2*idx);eid=C.string_at(a+0x1000+actor*8+7,1)[0]
       if eid:
        ax,ay=words(0x9028+16*eid+4,2)
        near.append((math.hypot(ax//4-x,ay//4-y),eid))
      # Après un contact, le centre du corps peut se trouver hors champ.
      # Le pilote tourne alors sur place comme le ferait un joueur.
      if ('contact' in sys.argv or ('rescue' in sys.argv and stuck>=360)) and not any(dist<200 for dist,_ in near):
       for cy in range(max(0,(y>>8)-1),min(64,(y>>8)+2)):
        for cx in range(max(0,(x>>8)-1),min(64,(x>>8)+2)):
         eid=C.string_at(a+0x1007+8*(cx+64*cy),1)[0]
         if not eid:continue
         ax,ay=words(0x9028+16*eid+4,2)
         dist=math.hypot(ax//4-x,ay//4-y)
         if dist<200:near.append((dist,eid))
      if near and min(near)[0]<300:aim=min(near)[1]
     if aim:
      ax,ay=words(0x9028+16*aim+4,2)
      if read(0x9028+16*aim+12)>>8==2:aim=0
      else:
       target=round(math.atan2(ay//4-y,ax//4-x)*128/math.pi)
       delta=((target-angle+128)&255)-128
       if 'reacquire' in sys.argv and abs(delta)<=3 and (not arr[33] or (not arr[8] and arr[34]>315)):
        aim=0
       elif campaign and abs(delta)<=3 and not arr[33]:aim=0
       else:k=16|(4 if delta>3 else 8 if delta< -3 else 0)
     elif stuck%112<26 and stuck>62:k=20
    departing='guard' in sys.argv and op==0 and point>0 and (
        waypoints[point-1][5]==3 or point>1 and waypoints[point-1][5]==1 and waypoints[point-2][5]==3)
    if detour and (op==3 or departing) and stuck>28 and not aim:
     # Un pas latéral entier peut dépasser la marge de collision.
     # L'angle oblique rend possible un petit décalage sur l'axe transverse.
     offset=((x if f%2==0 else y)&255)-128
     clearance=62 if campaign or "guard" in sys.argv else 53
     # Après le demi-tour à l'interrupteur, ne pas dépasser la destination
     # quand un décalage d'un pixel empêche la validation du point.
     if 'brake' in sys.argv and current>=int(os.getenv('IR68_BRAKE_FROM',0)) and ahead<=22:
      pass
     elif (16 if departing else 32)<=offset<clearance:
      desired=64-64*f+(16 if f in (1,2) else -16)
      diff=((desired-angle+128)&255)-128
      k=(4 if diff>2 else 8 if diff< -2 else 1)|(k&16)
     elif offset>=clearance and abs(error)<=2 and (not departing or ahead>22):k=1|(k&16)
    # Si un pas latéral frôle une arête, reprendre aussi la progression
    # sur l'axe du passage. Uniquement au banc avec le levier et C.
    if 'diagonal' in sys.argv and op==0 and stuck>96 and not aim and abs(error)<=2:
     if ahead>22 and 22<abs(side)<128 and k&64:
      k|=1
    if stuck>(1800 if 'patient' in sys.argv else 680 if 'rescue' in sys.argv else 450):
     mp=C.string_at(a+0x1000,32768)
     for ci,eid in enumerate(mp[7::8]):
      if eid:
       ax,ay=words(0x9028+16*eid+4,2)
       if math.hypot(ax//4-x,ay//4-y)<512:
        print("NEAR",ci,eid,(ax//4,ay//4),words(0x9028+16*eid,8),list(mp[ci*8:ci*8+8]))
     print("VIEW",arr[30:35],read(0x22e),read(0xc000),words(0xb000+8*32,4))
     for idx in range(read(0x22e)):
      actor=read(0xb300+12*18+2*idx);eid=C.string_at(a+0x1000+actor*8+7,1)[0]
      if eid:
       print("ACT",actor,eid,[v//4 for v in words(0x9028+16*eid+4,2)],words(0xb300+12*12+4*idx,2),read(0xb300+12*20+4*idx))
     print('BLOCK',point,waypoints[point],arr[:16],arr[42:46],flush=True)
     if current>=trial_from and attempt+1<len(profiles):
      k=256
     else:break
  if arr[0]==2 and current not in fixed:
   if current>=hold_from and arr[33] and arr[8] and point<len(waypoints) and stuck<54 and op==0:
    cell=arr[33]-1
    if cell<4096 and C.string_at(a+0x1000+8*cell+7,1)[0]:
     # Cesser brièvement de tourner pour conserver la cible sous le viseur.
     k=16
   if current>=priority_from and arr[6]%2==0:
    # Pas de modification d'inventaire. D fait défiler toutes les armes.
    stock=words(0x358,7)
    best=next((i for i in (3,2,6,5,4,1) if stock[i] and arr[37]&(1<<i)),0)
    if best and best!=arr[12]:k=(k&~16)|128
   elif current>=switch_level and not arr[8] and arr[6]%2==0:
    if any(amount and arr[37]&(1<<i) for i,amount in enumerate(words(0x358,7)) if i):
     k|=128
   if current>=trial_from and point<len(waypoints):
    k=assist(k,profiles[attempt],op,stuck)
  if arr[0]==2 and current in fixed:
   k=fixed[current].get(arr[6]+1,0)
   stamp=(current,arr[6])
   # En plein calcul une VBL peut se terminer sans lecture de manette.
   # Maintenir l'impulsion jusqu'à la confirmation effective par pad68.
   if stamp!=previous_command:accepted=0
   else:accepted|=arr[22]&160
   k&=~accepted
   previous_command=stamp
   # Une VBL peut tomber entre tick += 1 et mode = 3 pendant le HUD.
   # N'accepter ce relevé que sur la sortie exacte, au dernier pas attendu.
   if arr[6]>len(fixed[current]):
    assert pending_exit is None and k==0 and arr[5]==0, ("fin de trace",current,t)
    assert (arr[2]>>8)+64*(arr[3]>>8)==arr[10] and arr[7]>0
    assert arr[6]==len(fixed[current])+1 and (3,*arr[6:10],arr[39])==expected[current]
    pending_exit=(current,t)
    print("EXIT_PENDING",current+1,t,arr[6],flush=True)
  elif arr[0]==2 and point==len(waypoints):
   # Un téléporteur peut déposer le joueur directement sur la sortie.
   # Attendre la présentation qui confirme la victoire.
   if 'settle' not in sys.argv or (arr[2]>>8)+64*(arr[3]>>8)!=arr[10]:break
   stuck+=1
   assert stuck<700,("sortie non confirmée",current,t)
   k=0
  if arr[0]==2 and not campaign and finish and arr[1]!=level:break
  if arr[0] in (3,4):
   finish+=1
   if finish==1: print("END",t,arr[:16],point,"profile",profiles[attempt] if current>=trial_from else 0,flush=True)
   if finish==1 and current in fixed:
    observed=tuple(arr[6:10])+(arr[39],)
    assert (arr[0],*observed)==expected[current],(current,t,observed,expected[current])
   if finish==1 and campaign and arr[0]==3:
    saved=inventory()
    print("SAVED",current,t,saved,flush=True)
   if finish==1 and 'stop-on-exit' in sys.argv:break
   if finish==26 and 'stop-after-snap' in sys.argv:break
   if finish==25 and 'snap' in sys.argv:
    p=C.string_at(ptr+24*1280,224*1280)
    name='end%02d.rgb'%(arr[1]+1)
    if attempt:name='end%02d-%02d.rgb'%(arr[1]+1,attempt)
    (r/name).write_bytes(np.frombuffer(p,'u1').reshape(224,320,4)[:,:,2::-1].copy().tobytes())
   if finish==50 and current>=trial_from and arr[0]==4 and attempt+1<len(profiles):
    k=16
    retry="trial"
   elif finish==50 and 'retry' in sys.argv and current==retry_level:
    k=64 if arr[0]==3 else 16
    retry=True
   elif finish==50 and ('chain'  in sys.argv or campaign and arr[0]==3 and current not in (20,25)):k=16
   if finish==85:break
  if arr[0]==5 and current>=trial_from and stuck>450 and attempt+1<len(profiles):
   k=16
   retry='trial'
  if 'pause-retry' in sys.argv and current==retry_level:
   if arr[0]==2 and arr[6]==150:k=256
   if arr[0]==5:k=16;retry=True
 if replay and t>load:
  k=0
  if arr[0] in (3,4):break
  if arr[0]==2:
   if arr[6]>len(keys):break
   k=keys.get(arr[6]+1,0)
 if test_bag and t>load:
  if bag_start is None and arr[0]==2 and arr[6]>=int(os.getenv("IR68_BAG_AT",46)):
   k=256
  if bag_start is None and arr[0]==5:
   bag_start=t
   bag_base=arr
   reserves=words(0x358,7)
   owned=[0]+[i for i in range(1,7) if arr[37]&(1<<i)]
   assert len(owned)>=3
   cursor=owned.index(arr[12])
  if bag_start is not None:
   age=t-bag_start
   if age<=222:
    assert arr[0] in (5,6)
    assert (arr[1:8],arr[9:12],arr[13:16],arr[37:40],words(0x358,7))==(bag_base[1:8],bag_base[9:12],bag_base[13:16],bag_base[37:40],reserves)
    if age in (13,55,96,137,178,217):
     assert arr[0]==(5 if age in (13,217) else 6)
     assert (arr[12],arr[8])==(owned[cursor],reserves[owned[cursor]])
     print('BAG',age,t,arr[0],arr[12],arr[8],owned,reserves,flush=True)
     buf=C.string_at(ptr+24*1280,224*1280)
     (r/f'bag{age}.rgb').write_bytes(np.frombuffer(buf,'u1').reshape(224,320,4)[:,:,2::-1].copy().tobytes())
    k=bag_events.get(age,0)
    if k in (4,8,128):cursor=(cursor+(-1 if k==4 else 1))%len(owned)
   else:
    k=0
    if age==245:
     assert arr[0]==2 and arr[6]>bag_base[6] and arr[12]==owned[cursor]
     print("BAG_RESUME",t,arr[6],arr[12],flush=True)
     break
 ptr=d.step(k&255,k>>8)
 if start==None:
  if read(0x21e)!=0xc17a:continue
  start=j;t=0
 if read(0x21e)!=0xc17a:raise RuntimeError(("reset",t))
 arr=words(0x300,46)
 if pending_exit is not None:
  assert (arr[1],t)==pending_exit and arr[0]==3, ("sortie non confirmée",current,t)
  pending_exit=None
 if trace_display is not None:trace_display.push(t,arr,ptr)
 row=[t,k,read(0x200),read(0x220),*arr]
 if "reticle" in sys.argv:
  if t==0:
   aims=(r/'reticle.csv').open('w')
   print('refresh;level;tick;mode;phase;angle;gun;ammo;fire;hurt;bruised;kill;dx;dy;mark;ring',file=aims)
  print(t,arr[1]+1,arr[6],arr[0],arr[5],arr[4],arr[12],arr[8],arr[14],arr[15],read(0x374),read(0x48a),*struct.unpack('>hhHH',C.string_at(a+0x482,8)),sep=';',file=aims)
 if 'voices' in sys.argv and t>=0:
  slots=C.string_at(a+0x500,16)
  active,next_idx,scheduled,superseded,sent,lastcue,peakq=struct.unpack('>BBHHHBB',slots[6:])
  assert active<=6 and next_idx<6 and peakq<=6 and lastcue<=86
  if t==0:
   voice_log=(r/'voices.csv').open('w')
   print('refresh;level;tick;scheduled;replaced;sent;active;peak;last;queue',file=voice_log)
  print(t,arr[1]+1,arr[6],scheduled,superseded,sent,active,peakq,lastcue,slots[:6].hex(),sep=';',file=voice_log)
 if d.errors25() or d.overflow25():raise RuntimeError(('core',j,d.errors25(),d.overflow25()))
 if arr[0]==2:
  if "audit" in sys.argv and arr[5]==3 and inspected!=(arr[1],arr[6]):
   inspected=(arr[1],arr[6])
   displayed+=sum(64<=v<70 for v in words(0xb300+12*16,read(0x22e)))
   acts=C.string_at(a+0x9028,4096)
   for e,h in enumerate(acts[12::16]):
    if h!=4:continue
    typ,hp,ex,ey,vx,vy,spd,st,pose,tick=struct.unpack_from(">HHHHbbHBBH",acts,e*16)
    if tick!=arr[6] or pose!=60:continue
    gun=levels[40000*arr[1]+32768+(5 if typ&1 else 11)]
    dx=arr[2]-ex//4;dy=arr[3]-ey//4
    speed=96 if gun>=5 else 64
    n=max(1,(max(abs(dx),abs(dy))+min(abs(dx),abs(dy))//2+speed-1)//speed)
    assert (vx,vy)==(int(dx/n),int(dy/n)),('BADVEL',t,e,dx,dy,n,vx,vy,gun,pose,tick)
    checked+=1
  played+=1
  # Une vue commencée en phase 1 peut être publiée entre deux VBL.
  # Au retour en phase 0, tick est déjà incrémenté. La caméra, la grille
  # et les 64 impacts sont encore ceux de cette vue jusqu'au prochain step.
  # Seulement pour le test intégral, sans échantillonnage de campagne.
  if 'pair-complete' in sys.argv and arr[5]==0 and arr[6]>0 and last==arr[6]-2:
   assert 'lite' not in sys.argv
   last=arr[6]-1
   samples.write(struct.pack('>4H',*arr[2:5],last)+C.string_at(a+0xb000,512)+C.string_at(a+0x1000,32768))
  if arr[5] in (2,3) and arr[6]!=last:
   if 'audit' in sys.argv:
    mp=C.string_at(a+0x1000,32768)
    # Bornes et faces opposées de chaque porte active relevées en RAM.
    # Les offsets proviennent du format repr(C) de Race et sont validés au chargement.
    if 'gate' in sys.argv:
     corridor=bytearray(mp)
     for kind,sequence in enumerate(((34,56,58),(40,60,62))):
      front,back,phase,age=words(0x3c8+8*kind,4)
      material=C.string_at(a+0x3d8+kind,1)[0]
      if material:
       assert 1<=phase<=3 and material==sequence[phase-1] and age==0
       assert front<32768 and back<32768 and (front^back)&3==2
       assert mp[front]&62==material==mp[back]&62
       corridor[front]=32+6*kind
       print('GATE',t,arr[6],kind,phase,front,back)
     if corridor!=mp:
      payload=C.string_at(a+0xb200,256)
      # Une profondeur de l'ancien format ne dépasse jamais 4096.
      # Le marqueur est écrit à la place de la profondeur numéro 12.
      if payload[96:98]==b'WR':
       hits=list(struct.iter_unpack('>4H',C.string_at(a+0xb000,512)))
       halfwidth={34:20,56:20,58:20,40:7,60:13,62:19}
       columns=[i for i,(_,u,_,face) in enumerate(hits) if abs(u-32)<=halfwidth.get(face&62,-1)]
       cap=7 if read(0x22e) else 11
       if columns:
        lo,hi=columns[0],columns[-1]+1
        lo+=max(0,(hi-lo-cap*3)//2)
       else:lo=hi=cap=0
       assert struct.unpack_from('>3H',payload,88)==(lo,hi,cap)
       indices=[min(x+1,hi-1)&~1 for x in range(lo,min(hi,lo+cap*3),3)]
       if arr[5]==3:assert read(0x3da)==len(indices)
       payload=(b'IR68REAR'+bytes([len(indices)])+bytes(indices).ljust(11,b'\0')+payload[:8*len(indices)]).ljust(256,b'\0')
      rear.write(struct.pack('>4H',*arr[2:5],arr[6])+payload+corridor)
     assert not any(C.string_at(a+0x3c8+8*255,8))
     assert read(0x3da)<=11
    enemies=C.string_at(a+0x9028,4096)
    live=read(0x3ee)
    assert live<=6
    if live:
     shot_frames+=1
     peak=max(peak,live)
     shots=C.string_at(a+0x3f0,60)
     assert sum(bool(v) for v in shots[9::10])==live
     for i in range(0,60,10):
      sx,sy,dx,dy,kind,ttl=struct.unpack_from(">HHhhBB",shots,i)
      if ttl:
       assert sx<16384 and sy<16384 and 4<=kind&127<=6 and ttl<=20
       if "debugshots" in sys.argv and ttl>=17:print("SHOT",t,i,sx,sy,dx,dy,kind,ttl)
       assert 0<max(abs(dx),abs(dy))<=96,(t,i,sx,sy,dx,dy,kind,ttl,shots.hex())
    ref=40000*arr[1]+32808
    assert enemies[10::16]==levels[ref+10:ref+4096:16] and enemies[11::16]==levels[ref+11:ref+4096:16],("speed changed",t)
    for slot in np.flatnonzero(np.frombuffer(mp,'u1')[7::8]).tolist():
     e=mp[8*slot+7]
     if e:
      assert enemies[e*16+12] in (0,4)
      ex,ey=struct.unpack_from('>2H',enemies,16*e+4)
      assert (ex>>10)+64*(ey>>10)==slot,(t,slot,e,ex,ey)
      seen+=1
   if 'lite' not in sys.argv or arr[6]%8==0:samples.write(struct.pack('>4H',*arr[2:5],arr[6])+C.string_at(a+0xb000,512)+C.string_at(a+0x1000,32768))
   last=arr[6]
 if burst_test and arr[0]==1:oldlevel=-1
 # Pendant la phase 1, le 68000 peut encore traiter la salve.
 # Un VBlank peut passer directement de 1 à 0. En phase 0, present()
 # a déjà incrémenté le tick. La salve reste celle de la vue précédente.
 if burst_test and arr[0]==2 and (arr[5] in (2,3) or arr[5]==0 and arr[6]>0):
  shot_tick=arr[6]-int(arr[5]==0)
  spread,seed,pellets,hit,blocked=words(0x45a,5)
  assert spread==1
  if oldlevel!=arr[1]:
   oldlevel=arr[1];oldseed=0x59d1^arr[1];oldpellets=oldhits=oldblocks=0
   previous_pool=None
  if oldpellets!=pellets:
   count=(pellets-oldpellets)&65535
   assert count in (1,2,3),(t,count)
   target=2000 if count==1 else 2500
   assert read(0x470)==target,(t,target,words(0x45a,13))
   mask=(1<<count)-1
   lanes=[]
   for n in range(count):
    off=0
    if count!=1:
     v=oldseed or 1
     v^=v<<7 & 65535
     v^=v>>9
     v^=v<<8 & 65535
     oldseed=v
     off=struct.unpack('b',bytes([v&255]))[0]>>5
    x,wall=words(0x464+n*4,2)
    assert x==160+5*off,(t,x,off,oldseed)
    lanes.append((x,wall))
    angles.add(off)
   assert oldseed==seed
   if previous_pool and previous_pool[0]+1==shot_tick:
    _,cols,batch,phase=previous_pool
    for x,wall in lanes:
     assert wall==cols[x//5],(t,x,wall,cols[x//5])
    hits=blocks=0
    for x,half,z,typ in batch:
     if z==0 or z>target or half<=0 or x< -32 or x>351:continue
     if typ>1 and typ!=17 and not 44<=typ<64:continue
     for i,(p,w) in enumerate(lanes):
      if mask&(1<<i) and z<w and abs(x-p)<max(half//2,1):
       mask^=1<<i
       if typ<=1:blocks+=1
       else:hits+=1
    assert mask==read(0x472),(t,arr[6],phase,mask,read(0x472),lanes,batch)
    assert 0<=hit-oldhits<=hits and blocked-oldblocks==blocks,(t,hits,hit,oldhits,blocked,oldblocks)
    samples_ok+=count
   else:missed+=count
   groups[count]+=1
  oldpellets,oldhits,oldblocks=pellets,hit,blocked
 # Une phase 2 peut précéder la projection. Contrôler les deux
 # horodatages du lot et ne conserver que les coordonnées déjà projetées.
 if burst_test and arr[0]==2:
  burst_begin=read(0x222)
  started=read(0x22c)
  completed=read(0x230)
  expected_tick=arr[6] if arr[5] in (2,3) else arr[6]-1
  age=(burst_begin-completed)&65535
  ok=(arr[5]==3 or arr[5]==2 and age in (0,65535,65534) or
      arr[5] in (0,1) and 1<=age<=4 and not any(C.string_at(a+0x3d8,2)))
  # En phase 1 les deux demi-écrans peuvent déjà contenir les rayons
  # suivants. Ne jamais écraser une vue complète par cette vue transitoire.
  if arr[5]==1 and previous_pool and previous_pool[0]==expected_tick:
   ok=False
  if ok and (completed-started)&65535<=2:
   batch=[]
   for pool_slot in range(read(0x22e)):
    x,y=words(0xb390+pool_slot*4,2)
    batch.append((x if x<32768 else x-65536,112-(y if y<32768 else y-65536),read(0xb3f0+pool_slot*4),read(0xb3c0+pool_slot*2)))
   previous_pool=(expected_tick,words(0xb000,256)[::4],batch,arr[5])
 if "debug" in sys.argv and t in (load+33,load+119,load+300,load+407):
  print('TRACE',words(0x222,8),words(0xb300+12*16,12),words(0xb300+12*20,24)[::2])
  print('pose',arr[2:6]);print('rays',*[words(0xb000+n*8,4) for n in range(0,64,5)])
  print('RAM',hashlib.sha256(C.string_at(a+0x1000,32768)).hexdigest())

 if t in (30,load+20,load+50,load+98,load+140,load+193,load+241,load+316,length-1):print(*row[:20],flush=True)
 log.write(';'.join(str(x) for x in row)+'\n')
 if pixels and arr[0]==2 and arr[6]:
  # Le tampon Geo-Lith est BGRA. Ne pas confondre l'octet alpha avec une couleur.
  buf=C.string_at(ptr+24*1280,224*1280)
  if previous_pixels!=buf:
   raw=np.frombuffer(buf,'u1').reshape(224,320,4)[:,:,2::-1].tobytes()
   if raw!=previous_rgb:pixels.write(f"{t};{arr[1]+1};{arr[6]};{hashlib.sha256(raw).hexdigest()}\n")
   previous_pixels,previous_rgb=buf,raw
 if 'trace' not in sys.argv and t>=capture_from and (not ranges or any(begin<=t<end for begin,end in ranges)):
  p=C.string_at(ptr+24*1280,224*1280)
  rgb=np.frombuffer(p,'u1').reshape(224,320,4)[:,:,2::-1].copy()
  if memory is not None:
   memory.write(C.string_at(a,65536))
   memory.write(C.string_at(d.vram(),69632))
  out.write(rgb.tobytes());snd.write(C.string_at(d.audio25(),d.count25()*2))
 if t+1==length:break
if burst_test:print("BURST",groups,samples_ok,missed,angles,oldhits,oldblocks)
print("velocities",checked)
print("ballistic launches impacts overflow views peak projected",*words(0x3e8,3),shot_frames,peak,displayed)
print("combat seed volleys wounds drops",*words(0x3e0,4))
print("point",point,"actors",seen);print("play",played,digest)
assert played>0
