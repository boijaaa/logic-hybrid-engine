"""Reference for typed, bounded partial graph maps. Native code runs separately."""
from pathlib import Path
from collections import Counter
import itertools
ROOT=Path(__file__).resolve().parents[1]
def read(n):return [x.split('\t') for x in (ROOT/'data'/n).read_text(encoding='utf8').splitlines()]
ns={(g,n):(k,l) for g,n,k,l in read('nodes.tsv')}
keys='g t id h m s r a b p source evidence'.split()
es=[dict(zip(keys,r)) for r in read('edges.tsv')]
for e in es:e['t']=int(e['t'])
js=sorted(read('jobs.tsv'))
raw=dict(read('plot.tsv'));user=(ROOT/'data/user_input.txt').read_text(encoding='utf8')
for e in es:
 if e['source'].startswith('plot:'):assert e['evidence'] in raw[e['source'][5:]]
 elif e['source']=='user':assert e['evidence'] in user
 else:assert e['source']=='synthetic'
assert len({e['id'] for e in es})==len(es)
def endpoints(edges):return sorted({e[k] for e in edges for k in ['a','b']})
def anchors(se,te,m):
 return [(a,b) for a in se for b in te if a['p']==b['p']=='+' and a['r']==b['r'] and m.get(a['a'])==b['a'] and m.get(a['b'])==b['b']]
def connected(m,aa):
 seen={next(iter(m))}
 while True:
  s=seen|{v for a,b in aa for u,v in ((a['a'],a['b']),(a['b'],a['a'])) if u in seen}
  if s==seen:return s==set(m)
  seen=s
def project(j,sg,tg,t,data):
 se=[e for e in data if e['g']==sg];te=[e for e in data if e['g']==tg and e['t']<=t]
 ss,tt=endpoints(se),endpoints(te)
 eligible=[]
 for n in range(2,min(4,len(ss),len(tt))+1):
  for a in itertools.combinations(ss,n):
   for b in itertools.permutations(tt,n):
    m=dict(zip(a,b))
    if not all(ns[sg,x][0]==ns[tg,y][0] for x,y in m.items()):continue
    aa=anchors(se,te,m)
    if len(aa)>=2 and connected(m,aa):eligible.append((m,aa))
 maximal=[(m,aa) for m,aa in eligible if not any(len(n)>len(m) and all(n.get(k)==v for k,v in m.items()) for n,_ in eligible)]
 proposals=[]
 for m,aa in maximal:
  for e in se:
   if e['p']!='+' or not (e['a'] in m or e['b'] in m) or any(a['id']==e['id'] for a,b in aa):continue
   s='COMPLETE' if all(e[k] in m for k in ['a','b']) else 'EXTEND'
   at,bt=[m.get(e[k],'new:'+e[k]) for k in ['a','b']]
   row=['D',j,str(t),','.join(f'{a}:{b}' for a,b in sorted(m.items())),','.join(sorted(f"{a['id']}:{b['id']}" for a,b in aa)),e['id'],s,e['r'],at,bt]
   proposals.append(row)
 return len(maximal),sorted(proposals,key=lambda r:'\t'.join(r))
def context(edges):
 if any(e['h']=='?' for e in edges):return 'UNKNOWN_OWNER'
 for k,s in [('h','MIXED_HOLDERS'),('m','MIXED_MODES'),('s','MIXED_SCOPES')]:
  if len({e[k] for e in edges})!=1:return s
 return 'OK'
def evaluate(row,sg,tg):
 _,j,t,mt,aa,ep,k,r,a,b=row;t=int(t)
 m=dict(q.split(':') for q in mt.split(','));lookup={e['id']:e for e in es}
 pairs=[tuple(q.split(':')) for q in aa.split(',')]
 sp=[lookup[x] for x,y in pairs];tp=[lookup[y] for x,y in pairs];e=lookup[ep]
 se=[x for x in es if x['g']==sg];te=[x for x in es if x['g']==tg and x['t']<=t]
 assert 2<=len(m)<=4 and len(set(m.values()))==len(m)
 assert all(ns[sg,x][0]==ns[tg,y][0] and x in endpoints(se) and y in endpoints(te) for x,y in m.items())
 assert set(pairs)=={(x['id'],y['id']) for x,y in anchors(se,te,m)}
 assert len(pairs)>=2 and connected(m,list(zip(sp,tp)))
 assert e['g']==sg and e['p']=='+' and e['r']==r and ep not in {x['id'] for x in sp}
 assert a==m.get(e['a'],'new:'+e['a']) and b==m.get(e['b'],'new:'+e['b'])
 assert k==('COMPLETE' if e['a'] in m and e['b'] in m else 'EXTEND')
 assert e['a'] in m or e['b'] in m
 sp.append(e)
 sc,tc=context(sp),context(tp)
 def neg(e,a,b,r,t):
  return any(q['t']<=t and q['p']=='-' and all(q[x]==e[x] for x in ['g','h','m','s']) and (q['a'],q['b'],q['r'])==(a,b,r) for q in es)
 if sc!='OK':status='BLOCKED_SOURCE_'+sc
 elif tc!='OK':status='BLOCKED_TARGET_'+tc
 elif any(neg(e,e['a'],e['b'],e['r'],10**9) for e in sp):status='BLOCKED_SOURCE_CONFLICT'
 elif any(neg(e,e['a'],e['b'],e['r'],t) for e in tp):status='BLOCKED_TARGET_ANCHOR_CONFLICT'
 elif k=='COMPLETE' and neg(tp[0],a,b,r,t):status='BLOCKED_TARGET_CONFLICT'
 else:status='LATENT_VARIABLE_HYPOTHESIS' if k=='EXTEND' else 'CONDITIONAL_ANALOGY'
 def label(n):return '?'+ns[sg,n[4:]][0] if n.startswith('new:') else ns[tg,n][1]
 def owners(ps):return ','.join(sorted({e['h'] for e in ps}))
 return [j,t,mt,aa,ep,k,r,label(a),label(b),status,owners(sp),owners(tp)]
rows=[];tl=[];finals={}
for j,sg,tg in js:
 max_t=max(e['t'] for e in es if e['g']==tg)
 for t in range(1,max_t+1):
  m,ps=project(j,sg,tg,t,es)
  assert (m,ps)==project(j,sg,tg,t,[e for e in es if e['g']!=tg or e['t']<=t])
  results=[evaluate(r,sg,tg) for r in ps];rows.extend(results)
  tl.append((j,t,m,len(ps)))
  if t==max_t:finals[j]=results
expected={
 'good':['CONDITIONAL_ANALOGY'],'negative':['BLOCKED_TARGET_CONFLICT'],'known':[],
 'mixed':['BLOCKED_TARGET_MIXED_HOLDERS'],'unknown':['BLOCKED_TARGET_UNKNOWN_OWNER'],
 'scope':['BLOCKED_TARGET_MIXED_SCOPES'],'mode':['BLOCKED_TARGET_MIXED_MODES'],
 'direction':[],'type':[],'ambiguous':['CONDITIONAL_ANALOGY']*2,
 'source-conflict':['BLOCKED_SOURCE_CONFLICT'],'source-mixed':['BLOCKED_SOURCE_MIXED_HOLDERS'],
 'latent':['LATENT_VARIABLE_HYPOTHESIS'],'complete':[]}
assert all(sorted(r[9] for r in finals[j])==sorted(s) for j,s in expected.items()),finals
assert all(n==0 for j,t,m,n in tl if t==1)
# Reject invalid mapping or anchor exchange in validator.
j,sg,tg=next(j for j in js if j[0]=='good')
_,ps=project(j,sg,tg,2,es)
bad=ps[0].copy();bad[3]='a:x,b:x,c:z'
try:evaluate(bad,sg,tg)
except AssertionError:pass
else:raise AssertionError('noninjective map accepted')
tsv='job\tstep\tmapping\tanchors\tsource_edge\tkind\trelation\tfrom\tto\tstatus\tsource_holders\ttarget_holders\n'+''.join('\t'.join(map(str,r))+'\n' for r in rows)
timeline='job\tstep\tmaximal_mappings\tproposals\n'+''.join('\t'.join(map(str,r))+'\n' for r in tl)
(ROOT/'results/reference_results.tsv').write_text(tsv,encoding='utf8');(ROOT/'results/reference_timeline.tsv').write_text(timeline,encoding='utf8')
for n,s in [('native_results.tsv',tsv),('native_timeline.tsv',timeline)]:
 p=ROOT/'results'/n
 if p.exists():assert p.read_text(encoding='utf8')==s,f'native mismatch {n}'
counts=Counter(r[9] for r in rows)
md=['# Logic Hybrid Engine v2.3 — reference run','','Python reference only; native compilation not performed.','',f'- Jobs: {len(js)}',f'- Nodes: {len(ns)}',f'- Edges: {len(es)}',f'- Prefix states: {len(tl)}',f'- Proposals checked: {len(rows)}','- Expected final dispositions: 14/14','- All prefix independence checks passed','- Noninjective mapping rejected','','| Proposal disposition | Count |','|---|---:|']
for k,v in sorted(counts.items()):md.append(f'| {k} | {v} |')
md+=['','## Final prefixes']
for j,rs in finals.items():
 md+=['',f'### {j}']
 for r in rs:md.append(f'- {r[7]} {r[6]} {r[8]}: {r[9]} (source {r[10]}; target {r[11]})')
 if not rs:md.append('- No new proposal.')
(ROOT/'results/reference_report.md').write_text('\n'.join(md)+'\n',encoding='utf8')
print('\n'.join(md))
