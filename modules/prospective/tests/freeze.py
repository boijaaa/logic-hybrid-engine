"""Freeze reference predictions and verification metadata; no answer file is read."""
from pathlib import Path
import hashlib,json,sys
R=Path(__file__).resolve().parents[1]
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def features(focus,tags):
 xs=[tuple(x.split(':')) for x in tags.split(',')]
 layers={l for l,o in xs};f={'P:'+xs[0][0]}|{'L:'+l for l in layers}|{'O:'+o for l,o in xs}|{'J:'+l+':'+o for l,o in xs}
 if xs[0][0]!=focus:f.add('S:changed')
 if len(layers)>1:f.add('M:multiple')
 return f
def scores():
 w={k:int(v) for k,v in (x.split('\t') for x in (R/'data/frozen_weights.tsv').read_text(encoding='utf8').splitlines())}
 rows=[]
 for line in (R/'data/candidates.tsv').read_text(encoding='utf8').splitlines():
  c,a,focus,tags,d,q,text=line.split('\t')
  f=features(focus,tags)
  rows.append((c,a,sum(w.get(x,0) for x in f),sum(w.get(x,0) for x in f if x.startswith(('P:','L:','S:','M:'))),int('S:changed' not in f),int('S:changed' in f)))
 assert len(rows)==48 and len({(r[0],r[1]) for r in rows})==48
 return 'case\toption\tfull\tlayer-only\tstay\tswitch\n'+''.join('\t'.join(map(str,r))+'\n' for r in sorted(rows))
files=['data/frozen_weights.tsv','data/candidates.tsv','data/questions.md','results/frozen_predictions.tsv','haskell/Main.hs','rust/main.rs','tests/grade.py','tests/freeze.py']
manifest=R/'data/commitment.json'
if '--verify' in sys.argv:
 info=json.loads(manifest.read_text())
 for n,h in info['sha256'].items():assert sha(R/n)==h,f'modified: {n}'
 assert (R/'results/frozen_predictions.tsv').read_text()==scores(),'prediction mismatch'
 print('Frozen manifest and reference predictions verified')
else:
 if manifest.exists():raise SystemExit('Commitment already exists; use --verify')
 (R/'results/frozen_predictions.tsv').write_text(scores(),encoding='utf8')
 info={'protocol':'LHE-v2.5-prospective-v1','case_count':12,'candidate_count':48,'primary':'layer-only',
       'secondary':['full','stay','switch','uniform-random-expected'],
       'tie_credit':'1/k if answer is in top k tied candidates; otherwise 0',
       'out_of_set':'X, credit 0 for every model, counted in all-case denominator; report separately',
       'missing':'do not score final until all 12 answers are received',
       'sha256':{n:sha(R/n) for n in files}}
 manifest.write_text(json.dumps(info,ensure_ascii=False,indent=2)+'\n',encoding='utf8')
 print('Reference predictions frozen; commitment SHA256:',sha(manifest))
