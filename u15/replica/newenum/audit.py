"""Check global replication receipts and the uncached four-pair control.
Usage from here: python -B audit.py [global-stem [uncached-four-pair-stem]]
With no arguments verify the original run against its digests and final counts.
"""
from pathlib import Path
import hashlib,sys
if not __debug__: raise RuntimeError("enable Python assertions")
base=Path(__file__).resolve().parent
def digest(p):return hashlib.sha256((base/p).read_bytes()).hexdigest()
def check(stem,lo,hi,cache):
    expected=lo
    sums=[0]*21
    lines=[]
    for row in (base/(stem+".tsv")).read_text().splitlines():
        tok=row.split("\t")
        assert len(tok)==24
        a,b=map(int,tok[:2])
        assert float(tok[2])>=0
        v=list(map(int,tok[3:]))
        assert v[-3:]==[0,0,0]
        for i in range(0,21,3):
            assert v[i]>=v[i+1]>=v[i+2]>=0
            if not cache:assert v[i+1]==v[i+2]
            if i>0 and v[i-1]==0:assert v[i]==0
        lines.append((a,b,v))
    for a,b,v in sorted(lines):
        assert a==expected and b==min(hi,a+63)
        expected=b+1
        sums=[x+y for x,y in zip(sums,v)]
    assert expected==hi+1
    log=(base/(stem+".log")).read_text().splitlines()
    assert log[0].startswith(f"started {lo} {hi} workers ")
    assert (int(log[0].split()[-1])!=0)==cache
    assert log[-1].startswith(f"COMPLETE {lo} {hi} {hi-lo+1} ")
    for i,row in enumerate(log[-8:-1]):
        assert list(map(int,row.split()))==[9+i,*sums[i*3:i*3+3]]
    print(stem,"blocks",len(lines),"roots",hi-lo+1,"verified")
    return sums
if __name__=="__main__":
    assert len(sys.argv)<=3
    assert digest("../../shared/lead/index.bin")=="8bae9eeb89b19c8f0fa2fef9e68d6b8b05a401fe8e013423a6f05336ae3ee914"
    if len(sys.argv)==1:
        for r in (base/"original.sha256").read_text().splitlines():
            sha,name=r.split()
            if name=="alt.exe" and not (base/name).exists():continue
            assert digest(name)==sha, name
    cold=check(sys.argv[2] if len(sys.argv)>2 else "control",1309274,1333686,False)
    # Earlier work-bundle cache-free subset is deterministic under scheduling.
    assert cold[::3]==[2905122,14244678,15234926,23244554,653226,0,0]
    assert cold[1::3]==[1611248,4013224,5634404,9891358,265376,0,0]
    full=check(sys.argv[1] if len(sys.argv)>1 else "full",1,1333686,True)
    assert full[:2]==[262515327,175133534]
    print("width feasible canonical expanded reused")
    for i in range(0,21,3):
        print(9+i//3,*full[i:i+3],full[i+1]-full[i+2])
    print("total",*(sum(full[i::3]) for i in range(3)),sum(full[1::3])-sum(full[2::3]))
    print("PASS")


