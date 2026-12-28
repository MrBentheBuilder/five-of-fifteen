"""Read-only audit of closed canonical jobs. Python >=3.10, standard library.
Runs against sibling lead/ by default. --derived permits reconstructing omitted .in, .done, .seed.
--db FILE additionally checks SQLite. --require-complete rejects a partial research run.
This audits byte and accounting consistency. It cannot replace mathematical verification.
"""
import argparse,hashlib,re,sqlite3,struct
from pathlib import Path
if not __debug__:raise RuntimeError("Do not disable assertions")
EXPECTED=[0,44015,611723,653535,24413]
N=sum(EXPECTED)
def sha(data):return hashlib.sha256(data).hexdigest()
def filehash(f):
    h=hashlib.sha256()
    with f.open('rb')as fd:
        while block:=fd.read(1048576):h.update(block)
    return h.hexdigest()
def source_audit(folder,check_binary):
    names={'engine.exe':'engine.exe','engine.rs':'engine.rs','succ.rs':'../A/succ.rs',
        'canonical.rs':'../C/canonical.rs','search.rs':'../../cores/B/search.rs','bfs.rs':'../../cores/B/bfs.rs',
        'index.bin':'index.bin','dispatch.py':'dispatch.py'}
    seen=set()
    for l in (folder/'sources.sha256').read_text(encoding='utf-8-sig').splitlines():
        dig,name=l.split()
        assert name not in seen;seen.add(name)
        p=folder/names[name]
        if name=='engine.exe' and not check_binary:
            print('recorded binary digest only',dig.lower());continue
        assert filehash(p)==dig.lower(),name
    assert seen==set(names)
    return sha(b'goal=15 canonical=1 ordered successor 256 v1'+b''.join((folder/names[n]).read_bytes() for n in ('canonical.rs','succ.rs','engine.rs')))
def audit_key(b):
    # Verify the 256-bit compressed replay format independently, including
    # terminal counts, first sightings, repeats, numbering and acyclicity.
    k=b[31];assert 17<=k<=32 and (k+10)%3==0
    n=(k+10)//3
    bits=int.from_bytes(b[:31],'little')
    targets=[];new=0
    for i in range(2*k):
        if bits&1==0:
            targets.append(-1);bits>>=1;new+=1
        elif bits&3==1:
            targets.append(0);bits>>=2
        else:
            targets.append(((bits>>2)&31)+1);bits>>=7
    m=k-new
    assert bits==0 and 1<=m<=n//2 and targets.count(0)==n
    incoming=[0]*(k+1);num=m
    for i,x in enumerate(targets):
        if x==0:continue
        if x<0:num+=1;x=num;targets[i]=x
        assert m<x<=num
        incoming[x]+=1;assert incoming[x]<=2
    assert num==k and all(incoming[m+1:])
    todo=list(range(1,m+1));cnt=0
    while todo:
        i=todo.pop();cnt+=1
        for x in targets[2*i-2:2*i]:
            if x:
                incoming[x]-=1
                if incoming[x]==0:todo.append(x)
    assert cnt==k
    h=0xc3a5c85c97cb3127
    for v in struct.unpack('<4Q',b):
        h=((h^v)*0x9e3779b185ebca87)&0xffffffffffffffff
        h=((h<<25)&0xffffffffffffffff)|(h>>39)
    h^=h>>29
    assert h&2046==0
    return h&((1<<24)-1)
def check_index(buf):
    assert len(buf)==44*N
    counts=[0]*5
    old=(0,b'')
    for m,f,g,ports in struct.iter_unpack('BB14s28s',buf):
        assert 1<=m<=4 and f<32 and (f==0 or f&1) and (m,ports)>old 
        old=(m,ports)
        assert max(g)<64 and max(ports)<=29
        counts[m]+=1
    assert counts==EXPECTED
def bytes_check(path,expected,derived):
    if path.exists():assert path.read_bytes()==expected,path.name
    else:assert derived,path.name
def jobs(folder):
    pending=None
    for line in (folder/'dispatch.log').read_text(encoding='utf-8-sig').splitlines():
        if line.startswith('final '):continue
        if line.startswith('start '):
            assert pending is None
            pending=line.split()[1];continue
        assert line.startswith('closed '),line
        _,name,msg=line.split(' ',2)
        assert name==pending
        pending=None
        yield name,msg
def dbcheck(path,buf,policy,jobdata,closed,owners):
    uri=path.resolve().as_uri()+'?mode=ro'
    c=sqlite3.connect(uri,uri=True,timeout=30)
    c.execute("pragma query_only=on")
    c.execute("begin")
    meta=dict(c.execute('select name,data from metadata'))
    assert meta['policy']==policy and meta['index-sha256']==sha(buf)
    got={name:(size,fh,ph)for name,size,fh,ph in c.execute("select name,n,filehash,proofhash from batch where status='closed'")}
    assert got==jobdata,'closed batches differ from dispatch log'
    idx=0
    for i,m,f,g,p,state,j in c.execute('select id,m,flags,gates,ports,state,batch from root order by id'):
        idx+=1;assert idx==i and struct.pack("BB14s28s",m,f,g,p)==buf[(i-1)*44:i*44]
        if closed[i] is not None:assert state=='closed' and j==closed[i]
        else:assert state in ('open','leased')
    assert idx==N
    count=0
    for key,owner in c.execute('select k,batch from memo'):
        assert owners[key]==owner;count+=1
    assert count==len(owners)
    c.rollback();c.close();print('SQLite snapshot matches',count,'cache records',len(got),'jobs')
def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--dir',type=Path,default=Path(__file__).resolve().parent.parent/'lead')
    p.add_argument('--derived',action='store_true')
    p.add_argument('--db',type=Path)
    p.add_argument('--check-binary',action='store_true',help='only on the original Windows host')
    p.add_argument('--require-complete',action='store_true')
    a=p.parse_args();folder=a.dir
    policy=source_audit(folder,a.check_binary)
    print('verified source manifest, policy',policy,flush=True)
    buf=(folder/'index.bin').read_bytes()
    check_index(buf)
    print('index rows',N,'fresh distribution',EXPECTED[1:],flush=True)
    closed=[None]*(N+1);covered=[0]*5
    owners={};ordered=[];jobdata={}
    agg=[[0]*5 for _ in range(16)]
    for name,msg in jobs(folder):
        assert name not in jobdata
        m,first,last=map(int,re.fullmatch(r'j([1-4])_(\d+)_(\d+)',name).groups())
        n=last-first+1;assert 1<=n<=16000 and first>=1 and last<=N
        data=bytearray();done=bytearray()
        for i in range(first,last+1):
            assert closed[i] is None and buf[(i-1)*44]==m
            closed[i]=name
            data.extend(struct.pack('<I14s',i,buf[(i-1)*44+2:(i-1)*44+16]))
            done.extend(struct.pack('<I',i))
        bytes_check(folder/(name+'.in'),data,a.derived)
        bytes_check(folder/(name+'.done'),done,a.derived)
        # Rolling SHA over regenerated sorted union. No whole seed held in memory.
        h=hashlib.sha256()
        for start in range(0,len(ordered),16384):
            h.update(b''.join(ordered[start:start+16384]))
        seed=folder/(name+'.seed')
        if seed.exists():assert filehash(seed)==h.hexdigest(),name
        else:assert a.derived
        body=(folder/(name+'.log')).read_bytes();lines=body.decode().splitlines()
        assert lines[-1]==msg and 'WITNESS' not in body.decode() and 'success root' not in body.decode()
        end=re.fullmatch(r'FINISHED policy 1 goal 15 rows (\d+) of (\d+) loaded (\d+) stored (\d+) time .+',msg)
        assert end and tuple(map(int,end.groups()[:3]))==(n,n,len(ordered))
        for k,s in enumerate(lines[-8:-1],9):
            vals=list(map(int,re.fullmatch(r'n (\d+) trials (\d+) kept (\d+) hits (\d+) tested (\d+) writes (\d+)',s).groups()))
            width,tried,kept,hits,tested,writes=vals
            assert width==k and tried>=kept==hits+tested and tested==writes
            if k==15:assert tried==0,'a possible witness reached width fifteen'
            for i,v in enumerate(vals[1:]):agg[k][i]+=v
        assert len(lines)>=8
        indexes=[]
        for l in lines[:-8]:
            j,id=map(int,re.fullmatch(r'start-index (\d+) completed id (\d+) at .+',l).groups())
            assert id==first+j;indexes.append(j)
        assert sorted(indexes)==list(range(0,n,2000))
        memo=(folder/(name+'.memo')).read_bytes()
        assert len(memo)==32*int(end.group(4))
        slots=set();added=[]
        for (key,) in struct.iter_unpack('32s',memo):
            slot=audit_key(key);assert slot not in slots
            slots.add(slot)
            if key not in owners:
                owners[key]=name
                added.append(key)
        ordered.extend(added);ordered.sort()
        receipt=sha(body+done+h.digest()+hashlib.sha256(memo).digest())
        jobdata[name]=(n,sha(data),receipt)
        covered[m]+=n
        print(name,'rows',n,'keys',len(owners),'receipt',receipt,flush=True)
    if a.db:dbcheck(a.db,buf,policy,jobdata,closed,owners)
    print('width trials kept hits tested writes')
    for n in range(9,16):print(n,*agg[n])
    print('coverage',covered[1:],'total',sum(covered),'unclosed',N-sum(covered))
    if a.require_complete:assert covered==EXPECTED
    print('CONSISTENT', 'complete' if covered==EXPECTED else 'partial')
if __name__=='__main__':main()
