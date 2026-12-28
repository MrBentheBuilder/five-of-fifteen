"""Check orientation conventions for every root and all binary inputs of the witnesses."""
from pathlib import Path
from hashlib import sha256
from collections import Counter
from itertools import combinations

here=Path(__file__).resolve().parent
if not __debug__:
    raise RuntimeError('Assertions required')
data=(here/'../../shared/lead/index.bin').read_bytes()
assert len(data)==44*1333686
rows=list(combinations(range(8),4))
c0=[sum(1<<j for j,r in enumerate(rows) if line in r) for line in range(8)]
desired=[0]*4+[(1<<70)-1]*4
def check():
    seen=Counter()
    decode=[divmod(x,8) for x in range(64)]
    for i in range(0,len(data),44):
        seen[data[i]]+=1
        cols=c0.copy()
        for g in data[i+2:i+16]:
            x,y=decode[g]
            assert x!=y
            a,b=cols[x],cols[y]
            cols[x]=a&b
            cols[y]=a|b
        assert cols==desired, (i//44+1,cols)
    print("MASK=240",dict(seen),sum(seen.values()),sha256(data).hexdigest())
check()

# Independent scalar binary execution. No use of the derivative or target-slice theorem.
text=(here/'../../../release/networks.txt').read_text().splitlines()
for n,cost in [(14,32),(15,36)]:
    lines=[text[i+1] for i,line in enumerate(text) if line.startswith(f'n={n} ') and f'size={cost} ' in line]
    assert lines
    for line in lines:
        pairs=[tuple(map(int,tok.split(':'))) for tok in line.split()]
        assert len(pairs)==cost
        depth=[0]*n
        for x,y in pairs:
            assert 0<=x<y<n
            depth[x]=depth[y]=1+max(depth[x],depth[y])
        for m in range(1<<n):
            bits=[(m>>w)&1 for w in range(n)]
            for x,y in pairs:
                if bits[x]>bits[y]:
                    bits[x],bits[y]=bits[y],bits[x]
            assert max(bits[:-5])<=min(bits[-5:])
        print("PASS n",n,"size",len(pairs),"depth",max(depth),"checked",1<<n)
