"""Independently challenge every width of both positive controls with direct forward simulation.
Run from the same directory as alt.rs. The Rust observer is generated in a temporary directory.
"""
from pathlib import Path
from functools import lru_cache
from itertools import combinations
import os, tempfile, subprocess
assert __debug__
if not __debug__: raise ValueError("run without -O")

def make_observer(tmp):
    # Use the unmodified choices, scheduling and extension code, instrument the recursion entry.
    src=Path("alt.rs").read_text().split("fn descend(")[0]
    src+=r"""
fn descend(_: &Search, g: &[Gate], w: usize, _: &mut Count) {
    print!("{}", chosen(g,w) as usize);
    for &(a,b) in g {print!(" {}:{}",a,b);}
    println!();
}
fn main(){
    let s=Search::new(0);
    let args:Vec<_>=std::env::args().skip(1).collect();
    let w=args[0].parse::<usize>().unwrap();
    let gates:Vec<Gate>=args[1..].iter().map(|v|{let (a,b)=v.split_once(':').unwrap();(a.parse().unwrap(),b.parse().unwrap())}).collect();
    let mut c=[[0;3];16];let g=&gates[..];
    match w{
        8=>extend(&s,g,8,&s.init.0,&mut c),
        9=>extend(&s,g,9,&s.init.1,&mut c),
        10=>extend(&s,g,10,&s.init.2,&mut c),
        11=>extend(&s,g,11,&s.init.3,&mut c),
        12=>extend(&s,g,12,&s.init.4,&mut c),
        13=>extend(&s,g,13,&s.init.5,&mut c),
        14=>extend(&s,g,14,&s.init.6,&mut c),
        _=>panic!()
    }
}
"""
    path=Path(tmp)/'observe.rs'
    path.write_text(src)
    exe=path.with_suffix(".exe")
    subprocess.run(["rustc","--edition=2021","--cfg","pilot","-Awarnings","-O",str(path),"-o",str(exe)],check=True)
    return exe

def parse(cols):
    return [tuple(map(int,col.split(':'))) for col in cols]

def choose(n,g):
    # Discover routes by following each original wire through the gate sequence.
    def route(i,side):
        p=set()
        for t,comp in enumerate(g):
            if i in comp:
                i=comp[side]
                p.add(t)
        return p
    high=[route(i,1) for i in range(n)]
    low=[route(i,0) for i in range(n)]
    fresh=[i for i in range(n) if len(high[i])==3 and sum(min(p)==min(high[i]) for p in high)==2]
    if n==9:
        pool=fresh
    else:
        pool=[i for i in range(n) if len(low[i])==3 and (n>10 or any(not(low[i]&high[j]) for j in fresh))]
    # Recursive score at the next gate consuming this segment.
    @lru_cache(None)
    def code(i,cut):
        for t in range(cut,len(g)):
            a,b=g[t]
            if i==a or i==b:
                x=code(a,t+1);y=code(b,t+1)
                return (((x<<19|x>>45)^y)*0x72f8a513a5e569ef+0x36ffa93586a90df7)%(1<<64)
        return 0
    least=min((code(i,0) for i in pool),default=None)
    return [i for i in pool if code(i,0)==least]

@lru_cache(None)
def inputs(n,k):
    rows=[sum(1<<p for p in s) for s in combinations(range(n),k)]
    return [sum(((x>>j)&1)<<i for i,x in enumerate(rows)) for j in range(n)], (1<<len(rows))-1

def outputs(n,g):
    v,U=inputs(n,4 if n==8 else 5)
    v=v.copy()
    for a,b in g: v[a],v[b]=v[a]&v[b],v[a]|v[b]
    assert set(v)=={0,U}
    return {i for i,q in enumerate(v) if q}

def normal(n,g):
    good=outputs(n,g)
    pos=list(range(4,8 if n==8 else 9))
    bad=sorted(set(range(n))-set(pos))
    mapping=dict(zip(sorted(good)+sorted(set(range(n))-good),pos+bad))
    return [(mapping[a],mapping[b]) for a,b in g],mapping

def parent(n,g):
    old=choose(n,g)[0]
    names=list(range(n));trace=[];left=[]
    for a,b in g:
        if old in (names[a],names[b]):
            x,y=(a,b) if n==9 else (b,a)
            trace.append((names[x]^names[y]^old,len(left)))
            if names[x]==old: names[x],names[y]=names[y],names[x]
            assert names[y]==old
        else:
            left.append((names[a],names[b]))
    assert len(trace)==3
    idx={i:i-(i>old) for i in range(n) if i!=old}
    h,mp=normal(n-1,[(idx[a],idx[b]) for a,b in left])
    taps=[]
    for x,t in trace:
        y=mp[idx[x]]
        taps.append((y,sum(y in c for c in h[:t])))
    return h,tuple(taps)

def lines(n,g):
    # A wire is fully described by its stream of comparisons, disregarding independent order.
    seq=[[] for _ in range(n)]
    for a,b in g: seq[a].append((a,b));seq[b].append((a,b))
    return seq

def observed(exe,n,g):
    args=[str(exe),str(n)]+[f"{a}:{b}" for a,b in g]
    data=subprocess.check_output(args,text=True)
    out={}
    for row in data.splitlines():
        picked,*words=row.split()
        h=parse(words)
        assert outputs(n+1,h)==set(range(4,9))
        assert (n in choose(n+1,h))==bool(int(picked))
        counters=[0]*n; taps=[]
        for a,b in h:
            if n in (a,b):
                assert (n==b)==(n==8)
                t=a^b^n
                taps.append((t,counters[t]))
            else:
                counters[a]+=1;counters[b]+=1
        assert len(taps)==3 and tuple(taps) not in out
        assert lines(n,g)==lines(n,[c for c in h if n not in c])
        out[tuple(taps)]=int(picked)
    return out

def theoretical(n,g):
    # For each fixed segment, replay a complete network suffix with a forced
    # bit in that segment. Use actual AND/OR comparators at all widths.
    v,U=inputs(n,5 if n==8 else 4)
    v=v.copy()
    ports={};idx=[0]*n
    targets=set(range(4,8 if n==8 else 9))
    def add(w,t):
        z=v.copy()
        z[w]=0 if n==8 else U
        for a,b in g[t:]:
            z[a],z[b]=z[a]&z[b],z[a]|z[b]
        ok=U
        for i in targets: ok&=z[i]
        passed=U^v[w] if n==8 else v[w]
        ports[(w,idx[w])]=(passed,ok & (U^passed))
    for w in range(n):add(w,0)
    for t,(a,b) in enumerate(g):
        v[a],v[b]=v[a]&v[b],v[a]|v[b]
        idx[a]+=1;idx[b]+=1
        add(a,t+1);add(b,t+1)
    # Feasibility by forward reachability of wire segments. A later tap
    # cannot feed a strictly earlier tap through a chain of old gates.
    bad=set()
    for start in ports:
        can={start}
        idx=[0]*n
        for a,b in g:
            hit=(a,idx[a]) in can or (b,idx[b]) in can
            idx[a]+=1;idx[b]+=1
            if hit:can.update(((a,idx[a]),(b,idx[b])))
        for later in can:bad.add((later,start))
    triples=set()
    for a,(x,p) in ports.items():
        if (n==8 and a[1]!=0) or x|p!=U: continue
        for b,(y,q) in ports.items():
            if (a,b) in bad or x&~(y|q):continue
            for c,(_,r) in ports.items():
                if (a,c) not in bad and (b,c) not in bad and not x&y&~r:
                    triples.add((a,b,c))
    return triples

def run(exe,name,g):
    g=normal(14,g)[0]
    want=None
    for n in range(14,7,-1):
        x=observed(exe,n,g)
        y=theoretical(n,g)
        assert set(x)==y,(name,n,set(x)-y,y-set(x))
        if want is not None:assert x[want]==1
        else:assert not x
        print(name,n,len(x),sum(x.values()),want,flush=True)
        if n>8:g,want=parent(n,g)

if __name__=='__main__':
    os.chdir(Path(__file__).resolve().parent)
    with tempfile.TemporaryDirectory() as tmp:
        exe=make_observer(tmp)
        done=0
        for row in Path("../../C/seeds.txt").read_text().splitlines():
            name,target,*words=row.split()
            if target=="5":
                run(exe,name,parse(words));done+=1
        assert done==2
        print("PASS")

