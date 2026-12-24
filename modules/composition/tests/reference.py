"""Python reference implementation; compare with native results after user runs."""
from pathlib import Path
from collections import Counter
import json
ROOT=Path(__file__).resolve().parents[1]
fields='case step id holder mode scope rel a b pol source evidence'.split()
def read(name):return [x.split('\t') for x in (ROOT/'data'/name).read_text(encoding='utf-8').splitlines()]
obs=[dict(zip(fields,r)) for r in read('premises.tsv')]
for p in obs:p['step']=int(p['step'])
raw=dict(read('plot.tsv')); user=(ROOT/'data/user_input.txt').read_text(encoding='utf-8')
assert len({p['id'] for p in obs})==len(obs)
for p in obs:
 if p['source']=='user':assert p['evidence'] in user
 elif p['source'].startswith('plot:'):assert p['evidence'] in raw[p['source'][5:]]
 else:assert p['source']=='synthetic'
def encode(data,c):
 nodes={}
 for e in sorted([e for e in data if e['case']==c],key=lambda e:e['step']):
  for n in [e['a'],e['b']]:
   if n not in nodes:nodes[n]=f'n{len(nodes)+1:04}'
 return nodes
def paths(data,c,t):
 nodes=encode(data,c)
 edges=[(e['rel'],nodes[e['a']],nodes[e['b']],e['id']) for e in data if e['case']==c and e['step']<=t and e['pol']=='+' and e['rel'] in ('implies','requires') and e['a']!=e['b']]
 out=set()
 def extend(rel,ns,ids):
  if len(ids)>=2:out.add((rel,ns[0],ns[-1],ids))
  if len(ids)<4:
   for k,a,b,i in edges:
    if k==rel and a==ns[-1] and b not in ns:extend(rel,ns+(b,),ids+(i,))
 for k,a,b,i in edges:extend(k,(a,b),(i,))
 return sorted(out)
def evaluate(data,c,t,path):
 rel,a,b,ids=path;lookup={e['id']:e for e in data};nodes=encode(data,c);ps=[lookup[i] for i in ids]
 assert 2<=len(ps)<=4 and all(e['case']==c and e['step']<=t and e['rel']==rel and e['pol']=='+' for e in ps)
 assert all(x['b']==y['a'] for x,y in zip(ps,ps[1:]))
 assert nodes[ps[0]['a']]==a and nodes[ps[-1]['b']]==b
 assert len({ps[0]['a']}|{p['b'] for p in ps})==len(ps)+1
 owners=sorted({p['holder'] for p in ps});holder=','.join(owners)
 if '?' in owners:return 'BLOCKED_UNKNOWN_OWNER',holder
 if len({p['scope'] for p in ps})!=1:return 'BLOCKED_SCOPE_MISMATCH',holder
 if len({p['mode'] for p in ps})!=1:return 'BLOCKED_MODE_MISMATCH',holder
 def neg(p,a,b):
  return any(e['step']<=t and e['pol']=='-' and all(e[k]==p[k] for k in ['case','holder','mode','scope','rel']) and e['a']==a and e['b']==b for e in data)
 if any(neg(p,p['a'],p['b']) for p in ps):return 'BLOCKED_PREMISE_CONFLICT',holder
 if len(owners)>1:return 'CONDITIONAL_MULTI_SOURCE',holder
 if neg(ps[0],ps[0]['a'],ps[-1]['b']):return 'BLOCKED_CONCLUSION_CONFLICT',holder
 return 'DERIVED_IN_CONTEXT',holder
rows=[];timelines=[];finals={};steps={}
for c in sorted({p['case'] for p in obs}):
 n=max(p['step'] for p in obs if p['case']==c);steps[c]=n
 for t in range(1,n+1):
  ps=paths(obs,c,t)
  assert ps==paths([p for p in obs if p['case']!=c or p['step']<=t],c,t)
  timelines.append((c,t,len(ps)))
  for path in ps:
   rel,a,b,ids=path;status,owners=evaluate(obs,c,t,path);lookup={e['id']:e for e in obs}
   rows.append((c,t,rel,lookup[ids[0]]['a'],lookup[ids[-1]]['b'],','.join(ids),status,owners))
  if t==n:finals[c]=[r for r in rows if r[0]==c and r[1]==t]
expected={
 'three-link':['DERIVED_IN_CONTEXT']*3,
 'mixed-owner':['CONDITIONAL_MULTI_SOURCE'],'mixed-mode':['BLOCKED_MODE_MISMATCH'],
 'mixed-scope':['BLOCKED_SCOPE_MISMATCH'],'unknown-owner':['BLOCKED_UNKNOWN_OWNER'],
 'conflict-conclusion':['BLOCKED_CONCLUSION_CONFLICT'],'conflict-premise':['BLOCKED_PREMISE_CONFLICT'],
 'alternative-proof':['DERIVED_IN_CONTEXT','CONDITIONAL_MULTI_SOURCE'],'association':[],
 'cycle':['DERIVED_IN_CONTEXT'],'unresolved':[],'requires':['DERIVED_IN_CONTEXT'],
 'mixed-relation':[],'negative-edge':[],'other-holder-negative':['DERIVED_IN_CONTEXT']}
assert all(sorted(r[6] for r in finals[c])==sorted(s) for c,s in expected.items()),finals
assert next(n for c,t,n in timelines if c=='three-link' and t==1)==0
assert len(finals['three-link'])==3
# Corrupted chain must fail structural validation.
p=paths(obs,'three-link',3)[0]
try:evaluate(obs,'three-link',3,p[:3]+((p[3][0],p[3][0]),))
except AssertionError:pass
else:raise AssertionError('corrupt chain accepted')
tsv='case\tstep\trelation\tfrom\tto\tproof\tstatus\tholders\n'+''.join('\t'.join(map(str,r))+'\n' for r in rows)
timeline='case\tstep\tproof_count\n'+''.join('\t'.join(map(str,r))+'\n' for r in timelines)
(ROOT/'results/reference_results.tsv').write_text(tsv,encoding='utf-8')
(ROOT/'results/reference_timeline.tsv').write_text(timeline,encoding='utf-8')
for n,s in [('native_results.tsv',tsv),('native_timeline.tsv',timeline)]:
 p=ROOT/'results'/n
 if p.exists():assert p.read_text(encoding='utf-8')==s,f'{n} mismatch'
counts=Counter(r[6] for r in rows)
md=['# Logic Hybrid Engine v2.2 — reference run','','Python reference; native compile/run not performed here.','',
    f'- Cases: {len(steps)}',f'- Premises: {len(obs)}',f'- Prefix states: {len(timelines)}',f'- Validated proof paths: {len(rows)}',
    '- Prefix independence: all states passed','- Expected final dispositions: 15/15',
    '- Corrupted proof rejected','','| Proof disposition | Count |','|---|---:|']
for k,v in sorted(counts.items()):md.append(f'| {k} | {v} |')
md+=['','## Final prefixes']
for c,rs in finals.items():
 md+=['',f'### {c}']
 for r in rs:md.append(f'- {r[3]} {r[2]} {r[4]}: {r[6]} ({r[7]})')
 if not rs:md.append('- No composable proof.')
(ROOT/'results/reference_report.md').write_text('\n'.join(md)+'\n',encoding='utf-8')
print('\n'.join(md))
