"""Score only after all prospective responses have been recorded."""
from pathlib import Path
import sys,json,hashlib
R=Path(__file__).resolve().parents[1]
if len(sys.argv)!=2:raise SystemExit('usage: python3 tests/grade.py answers.tsv')
info=json.loads((R/'data/commitment.json').read_text())
for n,h in info['sha256'].items():
 if hashlib.sha256((R/n).read_bytes()).hexdigest()!=h:raise SystemExit(f'Frozen file modified: {n}')
responses={}
for line in Path(sys.argv[1]).read_text().splitlines():
 c,a=line.split('\t');a=a.upper()
 if c in responses or a not in 'ABCDX' or len(a)!=1:raise SystemExit('Invalid response')
 responses[c]=a
if set(responses)!={f'{i:02}' for i in range(1,13)}:raise SystemExit('Need all 12 answers before final scoring')
rows=[l.split('\t') for l in (R/'results/frozen_predictions.tsv').read_text().splitlines()[1:]]
methods=['full','layer-only','stay','switch'];counts={m:[0,0,0.] for m in methods};out=[]
for c,a in sorted(responses.items()):
 v=[r for r in rows if r[0]==c]
 for i,m in enumerate(methods):
  high=max(int(r[i+2]) for r in v);top=[r[1] for r in v if int(r[i+2])==high]
  hit=a in top;unique=hit and len(top)==1;credit=1/len(top) if hit else 0.
  counts[m][0]+=hit;counts[m][1]+=unique;counts[m][2]+=credit
  out.append((c,m,a,','.join(top),str(hit).lower(),str(unique).lower(),f'{credit:.6f}'))
x=sum(a=='X' for a in responses.values())
md=['# Logic Hybrid Engine v2.5 — synthetic scoring demonstration','',
    'Primary: frozen layer-only. Secondary: full, stay, switch.','',
    f'- Completed: 12/12; out-of-set X: {x}',
    '- All responses are artificial fixtures; this is not a human experiment.',
    '- Frozen reference predictions verified against the commitment.',
    '', '| Method | In top set | Unique correct | Tie-adjusted accuracy (all 12) |','|---|---:|---:|---:|']
for m in ['layer-only','full','stay','switch']:
 h,u,v=counts[m];md.append(f'| {m} | {h}/12 | {u}/12 | {100*v/12:.2f}% |')
md.append(f'| Uniform random | — | — | {100*(12-x)/48:.2f}% (expected; X gets 0) |')
md+=['','## Primary predictions','','| Case | Response | Top |','|---|---|---|']
for c,m,a,top,*_ in out:
 if m=='layer-only':md.append(f'| {c} | {a} | {top} |')
(R/'results/prospective_report.md').write_text('\n'.join(md)+'\n',encoding='utf8')
(R/'results/prospective_choices.tsv').write_text('case\tmethod\tresponse\ttop\thit\tunique\ttie_credit\n'+''.join('\t'.join(r)+'\n' for r in out),encoding='utf8')
print('\n'.join(md))
