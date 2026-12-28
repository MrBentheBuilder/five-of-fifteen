"""Compare every ordered triple on one reversible control chain against the replica."""
from pathlib import Path
from itertools import combinations
from subprocess import run
import os,hashlib
if not __debug__:
    raise RuntimeError("enable assertions")
os.chdir(Path(__file__).resolve().parent)

def standard(g,n):
    target=None
    for s in combinations(range(n),4 if n==8 else 5):
        m=set(s)
        for a,b in g:
            if a in m and b not in m:
                m.remove(a)
                m.add(b)
        if target is None:target=m
        assert target==m
    names={i:j for i,j in zip(sorted(target),range(4,9))}
    dest=iter([j for j in range(n) if j not in names.values()])
    for i in range(n):
        if i not in names:names[i]=next(dest)
    return [(names[a],names[b]) for a,b in g]

def remove(g,n):
    for i in range(n):
        historic=[]
        names={w:w-(w>i) for w in range(n) if w!=i}
        had=False
        for a,b in g:
            if a in names and b in names:
                historic.append((names[a],names[b]))
            else:
                if not had and n==9:
                    h=names[a] if a in names else names[b]
                    if any(h in gate for gate in historic):break
                had=True
                val=names.pop(a,None) if a in names else names.pop(b)
                names[a if n==9 else b]=val
        else:
            if len(historic)==len(g)-3:return standard(historic,n-1)
    raise AssertionError(n)
text=Path('../../../release/networks.txt').read_text().splitlines()
line=next(text[j+1] for j,f in enumerate(text) if f.startswith('n=14 ') and 'size=32 ' in f)
g=standard([tuple(map(int,q.split(':'))) for q in line.split()],14)
controls=[]
for n in range(14,7,-1):
    controls.append(str(n)+' '+' '.join(f'{a}:{b}' for a,b in g))
    if n>8:g=remove(g,n)
Path('controls.txt').write_text('\n'.join(reversed(controls))+'\n')

src=Path('../newenum/alt.rs')
print('alt.rs',hashlib.sha256(src.read_bytes()).hexdigest(),flush=True)
source=src.read_text()
emit='descend(s, &child[..parent.len() + 3], n + 1, cnt);'
assert source.count(emit)==1 and source.count('fn main()')==1
patched=source.replace(emit,'CALLS.lock().unwrap().push((a,b,c));').replace('fn main()','fn oldmain()')
patched+='\nstatic CALLS: Mutex<Vec<(usize,usize,usize)>> = Mutex::new(Vec::new());\n'
patched+=Path('brute.rs').read_text()
Path('instrument.rs').write_text(patched)
run(['rustc','--edition=2021','-Copt-level=3','-Ctarget-cpu=native','-Awarnings','instrument.rs','-o','direct.exe'],check=True)
run(['./direct.exe'],check=True)
