"""Reproduce boundary counts. Run from this folder with extracted lists and index."""
from pathlib import Path
from argparse import ArgumentParser
import subprocess

if not __debug__:
    raise RuntimeError('Assertions must be enabled')
p = ArgumentParser()
p.add_argument('--inputs', type=Path, default=Path('../../cores/lead'))
p.add_argument('--index', type=Path, default=Path('../../shared/lead/index.bin'))
p.add_argument('--elementary', action='store_true', help='also use only W <= 2')
p.add_argument('--verify-logs', action='store_true', help='only compare stored evidence')
opt = p.parse_args()
base = Path(__file__).resolve().parent
jobs = ['e8','b8','f9','f10','s10','s11','s12','s13'] + [f'r{n}' for n in range(10,16)]

def run(exe, log, *args):
    file = base / log
    if not opt.verify_logs:
        c = subprocess.run([str(base / (exe + '.exe')), *args],
                           stdout=subprocess.PIPE, check=True)
        file.write_bytes(c.stdout)
    return file.read_text(encoding='utf-8-sig').splitlines()

def count(specs, log):
    total = {}
    for line in run('count',log,*specs):
        d = dict(x.split('=') for x in line.split())
        spec = d['kind'] + d['n']
        k = spec,int(d['m'])
        assert k not in total
        assert int(d['t']) == (4 if spec == 'e8' else 5)
        total[k] = int(d['paths'])
    assert set(total) == {(s,m) for s in specs for m in range(1,int(s[1:])//2+1)}
    return total

if not opt.verify_logs:
    for name in ['count','families']:
        subprocess.run(['rustc','--edition=2021','-Ctarget-cpu=native','-O',
                        str(base/(name+'.rs')),'-o',str(base/(name+'.exe'))],
                       check=True)
t = count(jobs,'counts.log')
checked = set()
roots = 0
for row in run('families','families.log',opt.inputs.as_posix(),opt.index.as_posix()):
    file,rest = row.rsplit(' m=',1)
    d = dict(x.split('=') for x in ('m='+rest).split())
    m = int(d['m'])
    key = Path(file.replace('\\','/')).name
    if key == 'index.bin':
        spec = 'e8'
        assert d['records'] == d['orbits']
        roots += int(d['records'])
    else:
        kind = key.removesuffix(f'{m}.txt')
        spec = {'a9m':'f9','a10m':'f10','n10m':'s10','n11m':'s11','raw':'s12'}[kind]
    assert (spec,m) not in checked
    assert int(d['paths']) == t[spec,m] > 0
    checked.add((spec,m))
    print(spec, m, d['orbits'], d['paths'], flush=True)
assert checked == {k for k in t if t[k] != 0}
assert roots == 1333686
assert sum(v for (s,m),v in t.items() if s=='e8') == 4285650840
for kind,log in [('p','projected.log'),('w','elementary.log')]:
    if kind == 'w' and not opt.elementary:
        continue
    u = count([kind+str(n) for n in range(10,16)],log)
    for (s,m),v in u.items():
        n=int(s[1:])
        assert v == (t['s'+str(n),m] if n <= 13 else 0)
    print('Matched all',len(u),'cases for',kind)
print('Boundary checks passed', '(stored logs only)' if opt.verify_logs else '(computed)')

