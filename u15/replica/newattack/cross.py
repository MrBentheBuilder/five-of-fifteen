"""Cross-check fresh.tsv against the independent global run's per-block width-nine counters."""
from pathlib import Path
import sys

if not __debug__:
    raise RuntimeError("enable assertions")
def fields(path):
    return [l.split() for l in path.read_text().splitlines()]
here=Path(__file__).resolve().parent
expected={}
count=a=b=0
for row in fields(here/'fresh.tsv'):
    first,last,x,y=map(int,row)
    assert first==count+1 and last==min(count+64,1333686) and x>=y>=0
    count=last
    expected[first,last]=(x,y)
    a+=x
    b+=y
assert count==1333686 and len(expected)==20839
seen=0
found=0
path=Path(sys.argv[1]) if len(sys.argv)>1 else here/'../newenum/full.tsv'
for row in fields(path):
    assert len(row)==24
    first,last=map(int,row[:2])
    x,y=map(int,row[3:5])
    assert expected.pop((first,last))==(x,y),(first,last,x,y)
    seen+=last-first+1
    found+=1
print("Independent graph splicing",count,"inputs",a,"feasible",b,"admissible")
print("Matching blocks",found,"inputs",seen,"outstanding",len(expected))
assert not expected and seen==count,"global ledger incomplete"
print("PASS")
