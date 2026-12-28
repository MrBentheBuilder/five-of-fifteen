"""Two fresh builds, no cache, 20 selected blocks reaching fourteen.
Run from u15/replica. The list is a stress test chosen using partial B receipts.
"""
import tempfile,struct,subprocess,sys
from pathlib import Path
assert __debug__
if not __debug__: raise RuntimeError("enable assertions")
here=Path(__file__).resolve().parent
first=[46785,55361,141249,196353,249921,277057,344001,381505,442945,454081,
       506561,557121,629313,657153,748609,753537,844353,895233,913601,443201]
data=(here/'../shared/lead/index.bin').read_bytes()
def run(d,*a):
    return subprocess.check_output(list(map(str,a)),cwd=d,text=True).splitlines()
with tempfile.TemporaryDirectory() as td:
    tmp=Path(td)
    left=tmp/'orig.exe'
    right=tmp/'second.exe'
    threads=3
    flags=['rustc','--edition=2021','-O','-Ctarget-cpu=native','-Awarnings']
    run(tmp,*flags,here/'../shared/lead/engine.rs','--cfg','all_paths','-o',left)
    run(tmp,*flags,here/'newenum/alt.rs','-o',right)
    totals=[0]*14
    for a in first:
        b=a+63
        stem=tmp/str(a)
        stem.with_suffix('.in').write_bytes(b''.join(struct.pack('<I14s',i,data[44*(i-1)+2:44*(i-1)+16]) for i in range(a,b+1)))
        stem.with_suffix('.seed').write_bytes(b'')
        log=run(tmp,left,stem,threads,1,15,0,10,3600,0)
        assert stem.with_suffix('.done').read_bytes()==b''.join(struct.pack('<I',i) for i in range(a,b+1))
        ra=[list(map(int,l.split()[1::2]))for l in log[-8:-1]]
        log=run(here/'newenum',right,a,b,threads,0,stem)
        assert log[-1].startswith(f'COMPLETE {a} {b} 64 ')
        rb=[list(map(int,l.split()))for l in log[-8:-1]]
        assert len(ra)==len(rb)==7
        for i,(w,t,k,h,e,z) in enumerate(ra):
            assert h==z==0 and k==e and w==i+9 and [w,t,k,e]==rb[i]
            totals[2*i]+=t;totals[2*i+1]+=k
        assert ra[-1][1]==0 and ra[-2][2]>0
        print(a,b,*[c for l in rb for c in l[1:3]],flush=True)
    print("PASS",len(first)*64,*totals)
