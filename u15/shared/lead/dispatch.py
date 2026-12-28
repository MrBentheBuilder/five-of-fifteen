"""Coordinate workers in one local project directory. A closed row means only canonical descendants."""
from pathlib import Path
import sqlite3,struct,hashlib,subprocess,sys,datetime,re
if not __debug__:raise RuntimeError('Enable assertions')
def digest(b):return hashlib.sha256(b).hexdigest()
policy=digest(b'goal=15 canonical=1 ordered successor 256 v1'+Path('../C/canonical.rs').read_bytes()+Path('../A/succ.rs').read_bytes()+Path("engine.rs").read_bytes())
c=sqlite3.connect("work.sqlite",timeout=120)
c.execute("pragma journal_mode=WAL")
c.execute('begin immediate')
if not c.execute("select 1 from metadata where name='policy'").fetchone():
 c.execute("insert into metadata values('policy',?)",(policy,))
 c.execute("alter table memo rename to unused")
 c.execute("create table memo(k blob primary key check(length(k)=32),batch text not null) without rowid")
 c.execute("update root set state='open' where state='prior'")
assert c.execute("select data from metadata where name='policy'").fetchone()==(policy,)
c.commit()
def getbatch(size,m):
 c.execute('begin immediate')
 rows=c.execute("select id,gates from root where state='open' and m=? order by id limit ?",(m,size)).fetchall()
 if not rows:c.commit();return False
 name=f"j{m}_{rows[0][0]}_{rows[-1][0]}"
 data=b''.join(struct.pack('<I14s',i,g)for i,g in rows)
 c.execute("insert into batch(name,n,filehash,status) values(?,?,?,'leased')",(name,len(rows),digest(data)))
 c.executemany("update root set state='leased',batch=? where id=? and state='open'",((name,i) for i,g in rows))
 c.commit()
 Path(name+'.in').write_bytes(data)
 seed=b''.join(k for k, in c.execute("select k from memo order by k"))
 Path(name+'.seed').write_bytes(seed)
 log=name+'.log'
 print('start',name,datetime.datetime.now(),len(seed)//32,flush=True)
 with open(log,'w') as f:
    x=subprocess.run(['./engine.exe',name,str(threads),'1','15','9','24','7200','10'],stdout=f)
 if x.returncode:raise RuntimeError((x.returncode,name,Path(log).read_text()[-4000:]))
 done=Path(name+'.done').read_bytes()
 memo=Path(name+'.memo').read_bytes()
 assert len(memo)%32==0
 assert done==b''.join(struct.pack('<I',i) for i,g in rows)
 out=Path(log).read_bytes()
 assert f'FINISHED policy 1 goal 15 rows {len(rows)} of {len(rows)} '.encode() in out
 assert Path(name+'.in').read_bytes()==data
 proof=digest(out+done+bytes.fromhex(digest(seed))+bytes.fromhex(digest(memo)))
 c.execute('begin immediate')
 c.executemany('insert or ignore into memo values(?,?)',((k,name) for k, in struct.iter_unpack('32s',memo)))
 c.execute("update root set state='closed' where batch=? and state='leased'",(name,))
 assert c.execute('select changes()').fetchone()[0]==len(rows)
 c.execute("update batch set completed=CURRENT_TIMESTAMP,proofhash=?,status='closed' where name=? and status='leased'",(proof,name))
 assert c.execute('select changes()').fetchone()[0]==1
 c.commit()
 print('closed',name,Path(log).read_text().splitlines()[-1],flush=True)
 return True
threads=int(sys.argv[1])
for m in map(int,sys.argv[2]):
 while getbatch(16000,m):pass
print('final',c.execute('select state,m,count(*) from root group by state,m').fetchall())
