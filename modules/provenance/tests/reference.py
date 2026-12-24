"""Reference implementation for the two-layer protocol. Not native execution."""
from pathlib import Path
from collections import Counter
import json
ROOT=Path(__file__).resolve().parents[1]
def read(name):return [x.split('\t') for x in (ROOT/'data'/name).read_text(encoding='utf-8').splitlines()]
fields="case step id holder subject role mode pred object orole pol scope source evidence".split()
cases=[(c,policy,req.split(',')) for c,policy,req in read('cases.tsv')]
obs=[dict(zip(fields,r)) for r in read('premises.tsv')]
for p in obs:p['step']=int(p['step'])
raw=dict(read('plot.tsv'));user=(ROOT/'data/user_input.txt').read_text()
assert len({p['id'] for p in obs})==len(obs)
for p in obs:
    if p['source'].startswith('plot:'):assert p['evidence'] in raw[p['source'][5:]]
    elif p['source']=='user':assert p['evidence'] in user
    else:assert p['source']=='synthetic'
def join(xs):return ','.join(xs) or '-'
def project(c,req,t,premises,retain):
    # Simulates the exact fields provided to Haskell. No holders or source identities.
    atoms=[{x:p[x] for x in ('case','step','id','role','pred','orole','pol')} for p in premises]
    chosen=[a for a in atoms if a['case']==c and a['step']<=t and a['pred'] in req]
    missing=[r for r in req if not any(a['pred']==r for a in chosen)]
    skeleton=sorted({'/'.join(a[k] for k in ('role','pred','orole','pol')) for a in chosen})
    return (c,t,'DEFERRED' if missing else 'READY',join(missing),join(skeleton),join(sorted(a['id'] for a in chosen)) if retain else '-')
def validate(c,policy,req,t,proj,premises,retain):
    assert proj==project(c,req,t,premises,retain),'malformed projection'
    _,_,status,_,_,refs=proj
    if status=='DEFERRED':return 'DEFERRED','-'
    if refs=='-':return 'BLOCKED_NO_PROVENANCE','-'
    lookup={p['id']:p for p in premises}
    chosen=[lookup[r] for r in refs.split(',')]
    if any(p['holder']=='?' for p in chosen):return 'BLOCKED_UNKNOWN_OWNER','-'
    owners=sorted({p['holder'] for p in chosen})
    seen={}
    for p in chosen:
        k=tuple(p[v] for v in ('holder','subject','mode','pred','object','scope'))
        if k in seen and seen[k]!=p['pol']:return 'BLOCKED_CONFLICT',join(owners)
        seen[k]=p['pol']
    if policy=='same' and len(owners)!=1:return 'BLOCKED_MIXED_OWNERS',join(owners)
    return ('ACCEPT_ATTRIBUTED' if len(owners)==1 else 'ACCEPT_MULTI_SOURCE'),join(owners)
out=[]; finals={}
for c,policy,req in cases:
    n=max(p['step'] for p in obs if p['case']==c)
    for t in range(1,n+1):
        a=project(c,req,t,obs,False);b=project(c,req,t,obs,True)
        assert a[:-1]==b[:-1]
        # Future records cannot change the projection at this step.
        assert b==project(c,req,t,[p for p in obs if p['case']!=c or p['step']<=t],True)
        ds,_=validate(c,policy,req,t,a,obs,False)
        ks,owners=validate(c,policy,req,t,b,obs,True)
        out.append([c,t,ds,ks,owners,b[3],b[4],b[5]])
        finals[c]=out[-1]
expected={
 'different-holders':'ACCEPT_MULTI_SOURCE',
 'same-holder-conflict':'BLOCKED_CONFLICT','different-times':'ACCEPT_ATTRIBUTED',
 'different-modes':'ACCEPT_ATTRIBUTED','missing-owner':'BLOCKED_UNKNOWN_OWNER',
 'mixed-owner-same-policy':'BLOCKED_MIXED_OWNERS','unresolved-seed':'DEFERRED'}
assert all(finals[c][3]==v for c,v in expected.items())
assert any(r[0]=='mixed-owner-same-policy' and r[1]==1 and r[3]=='DEFERRED' for r in out)
# Corruption and swapped reference detection.
c,pol,req=next(x for x in cases if x[0]=='different-holders')
p=project(c,req,1,obs,True)
try:validate(c,pol,req,1,p[:-1]+('p015',),obs,True)
except AssertionError:pass
else:raise AssertionError('foreign provenance accepted')
header='case\tstep\tdrop\tretain\tholders\tmissing\tstructure\trefs\n'
tsv=header+''.join('\t'.join(map(str,r))+'\n' for r in out)
(ROOT/'results/reference_results.tsv').write_text(tsv,encoding='utf-8')
native=ROOT/'results/native_results.tsv'
if native.exists():assert native.read_text(encoding='utf-8')==tsv,'native/reference mismatch'
ds=Counter(r[2] for r in out);ks=Counter(r[3] for r in out)
md=['# Logic Hybrid Engine v2.1 — reference run','','Python reference only. Rust/GHC execution not performed in this environment.','',
    '| Case | Final drop | Final retain | Holders |','|---|---|---|---|']
for r in finals.values():md.append(f'| {r[0]} | {r[2]} | {r[3]} | {r[4]} |')
md+=['',f'- Cases: {len(cases)}',f'- Premises: {len(obs)}',f'- Projections per condition: {len(out)}',
     f'- Identical structural projections: {len(out)}/{len(out)}',f'- Drop: {dict(ds)}',f'- Retain: {dict(ks)}',
     '- All 7 final expected dispositions match.',
     '- Rejected foreign provenance; verified prefix independence.',
     '- Acceptance is not a factual truth judgment or proof of entailment.']
(ROOT/'results/reference_report.md').write_text('\n'.join(md)+'\n',encoding='utf-8')
print('\n'.join(md))
