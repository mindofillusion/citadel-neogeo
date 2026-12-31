"""Cross-check against the host tool in a local Wolf3D workspace. No game data needed."""
import importlib.util,os
import pathlib,subprocess,sys,tempfile
def check(src):
    spec=importlib.util.spec_from_file_location('reference',src/'kit/outils/atlas.py')
    module=importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    rows,far,near=module.profiles()
    root=pathlib.Path(__file__).resolve().parents[1]
    fps = (pathlib.Path(os.environ['IR68_REPO'])/'neogeo/port/ir68_fps'
           if 'IR68_REPO' in os.environ and pathlib.Path(os.environ['IR68_REPO']).is_dir() else root/'port/ir68_fps')
    with tempfile.TemporaryDirectory() as folder:
        path=pathlib.Path(folder)
        (path/'footprint.rs').write_bytes((fps/'footprint.rs').read_bytes())
        (path/'main.rs').write_text("""
mod footprint;
use footprint::{Footprint,FILTERS};
fn main() {
    let mut list=Vec::new();
    let mut all=Vec::new();
    for bin in 0..128 {
        for phase in 0..8 {
            let p=Footprint::from_bin(bin,phase,219,&FILTERS).unwrap();
            if !list.contains(&p){list.push(p)}
            all.push(p);
        }
    }
    for p in all {
        let n=p.closest(&list[..6]).unwrap();
        println!("{} {} {} {} {} {} {}",p.du[0],p.du[1],p.du[2],p.du[3],p.du[4],p.filter,n);
    }
}
""")
        subprocess.run(['rustc','--edition','2021','-A','dead_code','main.rs'],cwd=path,check=True)
        profiles=[tuple(map(int,r.split())) for r in subprocess.check_output([path/'main'],text=True).splitlines()]
    assert len(profiles)==1024
    stride=len(module.MATS)*64
    for i,profile in enumerate(profiles):
        word=int.from_bytes(near[2*i:2*i+2],'big')
        n=2*(((word&32767)-(3200+stride*12)//2)//stride)+(word>>15)
        assert n==profile[-1],(i,n,profile)
        for t in range(len(module.TILTS)):
            k=2*(1024*t+i)
            word=int.from_bytes(far[k:k+2],'big')
            index=2*(((word&32767)-3200)//stride)+(word>>15)
            _,du,layer=rows[index]
            assert (*du,layer)==profile[:-1],(i,t,du,layer,profile)
    print(len(module.TILTS)*1024,'U/filter profiles and 1024 contact choices match')
if __name__=='__main__':
    check(pathlib.Path(sys.argv[1]))
