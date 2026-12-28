"""Run from the supplement with Python 3.10+ and stable Rust. Use --help for choices.
No network access. All scratch files go into a temporary working copy.
"""
import sys,tempfile,shutil,subprocess,hashlib,struct,argparse,re,os
from pathlib import Path
if not __debug__:raise SystemExit('Python assertions must be enabled')
N=1_333_686
p=argparse.ArgumentParser()
for f,h in [('control','rerun positive and negative controls, decode keys'),('counts','count serial paths and check graph coverage'),('exceptions','run forward simulations on the exceptional lists'),('first','resimulate all starting extensions and compare every block'),('search','run engine B from scratch'),('original','rerun engine A from empty cache'),('ledger','rebuild A ledger and receipt hashes'),('full','all of the above, including both expensive searches')]:
    p.add_argument('--'+f,action='store_true',help=h)
p.add_argument('--deep',action='store_true',help='compare 20 targeted blocks with caching disabled in both search engines')
p.add_argument('--threads',type=int,default=8)
p.add_argument('--bits',type=int,default=24,help='log2 of cache slots per full run, 12 to 25')
opts=p.parse_args()
assert opts.threads>0 and 12<=opts.bits<=25
base=Path(__file__).resolve().parent
def checkfiles():
    files={}
    for line in (base/'SHA256SUMS').read_text().splitlines():
        sig,name=line.split('  ',1)
        assert name not in files and '..' not in Path(name).parts and not Path(name).is_absolute()
        files[name]=sig
        assert hashlib.sha256((base/name).read_bytes()).hexdigest()==sig,name
    print('Verified file hashes',len(files),flush=True)
def run(folder,*cmd,log=None):
    print('Running',*(Path(str(s)).name for s in cmd),flush=True)
    args=list(map(str,cmd))
    if log:
        with open(log,'wb') as out:subprocess.run(args,cwd=folder,stdout=out,check=True)
        return Path(log).read_text().splitlines()
    subprocess.run(args,cwd=folder,check=True)
def build(folder,stem,*cfg):
    exe=folder/(stem+'.exe')
    run(folder,'rustc','--edition=2021','-O','-Ctarget-cpu=native','-Cpanic=abort','-Awarnings',stem+'.rs','-o',exe,*cfg)
    return exe
def summary(path):
    msg=path.read_text().splitlines()
    assert msg[-1].split()[:4]==['COMPLETE','1',str(N),str(N)]
    sums=[[0,0,0]for _ in range(7)]
    at=1
    for cols in sorted((l.split() for l in path.with_suffix('.tsv').read_text().splitlines()),key=lambda a:int(a[0])):
        assert len(cols)==24 and int(cols[0])==at and int(cols[1])==min(at+63,N)
        at=int(cols[1])+1
        for j in range(7):
            vals=list(map(int,cols[3+3*j:6+3*j]))
            assert vals[0]>=vals[1]>=vals[2]>=0
            for i,v in enumerate(vals):sums[j][i]+=v
    assert at==N+1
    for j,row in enumerate(sums):
        assert [9+j,*row]==list(map(int,msg[-8+j].split()))
    assert sums[0][:2]==[262515327,175133534] and sums[-1]==[0,0,0]
    print('B width, trials, retained, expanded')
    for i,v in enumerate(sums):print(i+9,*v)
    return sums
def audit_counts(folder):
    def read(f):return (folder/f).read_text().splitlines()
    vals={}; aux={}
    for line in read('counts.log')+read('elementary.log'):
        n,t,mode,m,c=re.match(r'n=(\d+) t=(\d+) kind=(\w) m=(\d+) paths=(\d+)',line).groups()
        k=(mode,int(n),int(m));assert k not in vals;vals[k]=int(c)
    for line in read('families.log'):
        file,m,r,g,c=re.fullmatch(r'(.+) m=(\d+) records=(\d+) orbits=(\d+) paths=(\d+)',line).groups()
        name=Path(file).stem
        label='e' if name=='index' else 'f' if name.startswith('a') else 's'
        n=8 if name=='index' else 12 if name.startswith('raw') else int(name[1:].split('m')[0])
        k=(label,n,int(m));assert k not in aux
        aux[k]=int(c);assert int(r)>=int(g)>0
        if label=='e':assert int(r)==int(g)==[44015,611723,653535,24413][int(m)-1]
    assert len(aux)==18
    for label,widths in [('e',[8]),('b',[8]),('f',[9,10]),('s',range(10,14)),('w',range(10,16))]:
        for n in widths:
            for m in range(1,n//2+1):
                assert vals[label,n,m]==aux.get(('s' if label=='w' else label,n,m),0)
    print('PASS serial counts, exceptions and normalized families')
def expand(work,rep):
    exe=build(rep,'expand')
    here=work/'u15/cores/lead'
    for file in sorted(here.glob('*.graph')):
        target='raw'+file.stem[1:] if file.stem.startswith('d') else file.stem
        run(here,exe,file,target+'.txt')
def main(work):
    rep=work/'u15/replica';old=work/'u15/shared/lead'
    E=rep/'newenum';B=rep/'newboundary';A=rep/'newattack'
    py=sys.executable
    yes=lambda flag:opts.full or getattr(opts,flag)
    run(A,py,'-B','terminals.py')
    audit_counts(B)
    summary(E/'full.log')
    run(E,py,'-B','audit.py')
    run(B,py,'-B','boundary.py','--verify-logs','--elementary')
    run(A,py,'-B','cross.py')
    if yes('ledger'):
        lines=run(old,py,'-B','../C/ledger.py','--derived','--require-complete',log=work/'rebuilt.log')
        orig=(old/'ledger.log').read_text().splitlines()
        digest=(old/'sources.sha256').read_text(encoding='utf-8-sig').split()[0].lower()
        assert lines==['recorded binary digest only '+digest]+[l for l in orig if not l.startswith('SQLite snapshot matches')]
        print('PASS primary receipts')
    if yes('control'):
        run(rep,build(rep,'decode'))
        run(E,py,'-B','crosscheck.py')
        run(A,py,'-B','brute.py')
        alt=build(E,'alt')
        ctrl=run(E,alt,1309274,N,opts.threads,0,'retest',log=E/'retest.log')
        assert ctrl[-8:-1]==(E/'control.log').read_text().splitlines()[-8:-1]
        aa=(old/'uncached.log').read_text().splitlines()[-8:-1]
        for a,b in zip(aa,ctrl[-8:-1]):
            w,t,k,h,v,_=map(int,a.split()[1::2])
            assert not h and [w,t,k,v]==list(map(int,b.split()))
        print('PASS uncached branch')
    if yes('counts') or yes('exceptions'):expand(work,rep)
    if yes('counts'):
        run(B,build(B,'families'),log=B/'families.log')
        c=build(B,'count')
        run(B,c,'e8','b8','f9','f10','s10','s11','s12','s13',*['r'+str(n) for n in range(10,16)],log=B/'counts.log')
        run(B,c,*['w'+str(n) for n in range(10,16)],log=B/'elementary.log')
        audit_counts(B)
    if yes('exceptions'):
        chk=build(A,'challenge')
        lines=run(A,chk,'../../cores/lead',log=A/'checked.log')
        trim=lambda rows:sorted(l.split(' elapsed')[0] for l in rows)
        assert lines[-1]=='PASS' and trim(lines)==trim((A/'verified.log').read_text().splitlines())
        print('PASS exceptional extensions')
    if yes('first'):
        run(A,build(A,'fresh'),log=A/'first.log')
        run(A,py,'-B','cross.py')
    if yes('deep'):
        got=run(rep,py,'-B','deep.py',log=rep/'deepcheck.log')
        assert got==(rep/'deep.log').read_text().splitlines()
        print('PASS deep cross-check',got[-1])
    if yes('search'):
        run(E,build(E,'alt'),1,N,opts.threads,opts.bits,'rerun',log=E/'rerun.log')
        summary(E/'rerun.log')
        run(A,py,'-B','cross.py',E/'rerun.tsv')
    if yes('original'):
        exe=build(old,'engine','--cfg','all_paths')
        data=(old/'index.bin').read_bytes()
        with (old/'new.in').open('wb')as f:
            for i in range(N):f.write(struct.pack('<I14s',i+1,data[44*i+2:44*i+16]))
        (old/'new.seed').write_bytes(b'')
        log=run(old,exe,'new',opts.threads,1,15,9,opts.bits,864000,10,log=old/'rerun.log')
        assert (old/'new.done').read_bytes()==b''.join(struct.pack('<I',i) for i in range(1,N+1))
        assert log[-2].startswith('n 15 trials 0 ') and log[-1].startswith('FINISHED')
        print(*log[-8:],sep='\n')
    print('PASS all requested checks',flush=True)
if __name__=='__main__':
    checkfiles()
    with tempfile.TemporaryDirectory() as td:
        work=Path(td)
        shutil.copytree(base/'u15',work/'u15')
        shutil.copytree(base/'release',work/'release')
        main(work)
