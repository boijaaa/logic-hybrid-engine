"""Reference replay of ranker with held-out labels isolated from prediction."""
from pathlib import Path
from collections import Counter
import json,hashlib
R=Path(__file__).resolve().parents[1]
def read(n):return [x.split('\t') for x in (R/'data'/n).read_text(encoding='utf8').splitlines()]
catalog={r[0]:r[1:] for r in read('catalog.tsv')}
cs=[dict(zip('case split id ref focus tags'.split(),r)) for r in read('candidates.tsv')]
labels=dict(read('labels.tsv'))
# Synthetic fixture provenance; no historical data included.
plot=dict(read('plot.tsv'))
for ref,(case,author,description) in catalog.items():
 assert author in ('ChosenSynthetic','AlternativeSynthetic')
 if author=='ChosenSynthetic':assert description==plot[ref.split(':')[1]]
def feat(c):
 tags=[tuple(t.split(':')) for t in c['tags'].split(',')]
 layers={l for l,o in tags}
 x={'P:'+tags[0][0]}|{'L:'+l for l in layers}|{'O:'+o for l,o in tags}|{'J:'+l+':'+o for l,o in tags}
 if tags[0][0]!=c['focus']:x.add('S:changed')
 if len(layers)>1:x.add('M:multiple')
 return x
def fit(rows,ys):
 w=Counter()
 for c in rows:
  coef=3 if ys[c['case']]==c['id'] else -1
  for f in feat(c):w[f]+=coef
 return dict(w)
def predict(rows,w):
 ret={}
 for c in rows:
  fs=feat(c)
  ret[c['id']]=(sum(w.get(f,0) for f in fs),sum(w.get(f,0) for f in fs if f.startswith(('P:','L:','S:','M:'))),int('S:changed' not in fs),int('S:changed' in fs))
 return ret
train=[c for c in cs if c['split']=='train'];test=[c for c in cs if c['split']=='test']
tc=sorted({c['case'] for c in train});hc=sorted({c['case'] for c in test})
assert len(tc)==8 and len(hc)==4 and not set(tc)&set(hc)
assert all(len([x for x in cs if x['case']==c])==4 for c in tc+hc)
for c in cs:assert (catalog[c['ref']][1]=='ChosenSynthetic')==(labels[c['case']]==c['id'])
train_labels={c:labels[c] for c in tc}
w=fit(train,train_labels)
hold=predict(test,w)
loo={}
for c in tc:
 fold=[x for x in train if x['case']!=c]
 state=fit(fold,{k:v for k,v in train_labels.items() if k!=c})
 loo.update(predict([x for x in train if x['case']==c],state))
# Changing test labels does not affect weights or predictions.
modified={c:next(x['id'] for x in test if x['case']==c and x['id']!=labels[c]) for c in hc}
assert w==fit(train,{**train_labels,**modified}) and hold==predict(test,w)
methods=['full','layer-only','stay','switch']
score_rows=[];choice_rows=[];stats={}
for split,cases,scores,rows in [('train-loo',tc,loo,train),('test',hc,hold,test)]:
 counts={m:[0,0,0.] for m in methods}
 for c in cases:
  v=sorted([x for x in rows if x['case']==c],key=lambda x:x['id'])
  for x in v:score_rows.append([split,c,x['id'],*scores[x['id']]])
  for i,m in enumerate(methods):
   maxx=max(scores[x['id']][i] for x in v)
   top=[x['id'] for x in v if scores[x['id']][i]==maxx]
   hit=labels[c] in top;unique=hit and len(top)==1;credit=1/len(top) if hit else 0
   counts[m][0]+=hit;counts[m][1]+=unique;counts[m][2]+=credit
   choice_rows.append([split,c,m,labels[c],','.join(top),str(hit).lower(),str(unique).lower(),f'{credit:.6f}'])
 stats[split]=counts
def tsv(header,rs):return header+'\n'+''.join('\t'.join(map(str,r))+'\n' for r in rs)
outputs={'scores':tsv('split\tcase\tid\tfull\tlayer-only\tstay\tswitch',score_rows),
 'choices':tsv('split\tcase\tmethod\tactual\ttop_set\tcontains_actual\tunique_correct\ttie_credit',choice_rows),
 'weights':''.join(f'{k}\t{v}\n' for k,v in sorted(w.items()))}
for n,s in outputs.items():
 (R/'results'/f'reference_{n}.tsv').write_text(s,encoding='utf8')
 p=R/'results'/f'native_{n}.tsv'
 if p.exists():assert p.read_text(encoding='utf8')==s,f'native mismatch {n}'
md=['# Logic Hybrid Engine v2.4 — reference run','','Python reference; native compilation not performed here.','','- 12 choice sets, 48 candidates (12 chosen synthetic, 36 synthetic alternatives)','- Test labels excluded from fitting and prediction. Label alteration test passed.','- Synthetic catalog checked.','- Synthetic fixture only; closed choice, not free generation.']
for split,cases in [('train-loo',tc),('test',hc)]:
 md+=['',f'## {split} ({len(cases)} cases)','','| Method | In top set | Unique correct | Tie-adjusted accuracy |','|---|---:|---:|---:|']
 for m,(h,u,cr) in stats[split].items():md.append(f'| {m} | {h}/{len(cases)} | {u}/{len(cases)} | {100*cr/len(cases):.2f}% |')
 md.append('| Uniform random | — | — | 25.00% (expected) |')
md+=['','## Test choices (full model)','','| Case | Actual | Top candidates |','|---|---|---|']
for r in choice_rows:
 if r[0]=='test' and r[2]=='full':md.append(f'| {r[1]} | {r[3]} | {r[4]} |')
md+=['','## Largest learned weights','']
for k,v in sorted(w.items(),key=lambda kv:(-abs(kv[1]),kv[0]))[:12]:md.append(f'- {k}: {v:+}')
(R/'results/reference_report.md').write_text('\n'.join(md)+'\n',encoding='utf8')
print('\n'.join(md))
