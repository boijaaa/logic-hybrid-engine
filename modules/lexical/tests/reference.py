"""Executable reference for the Haskell/Rust algorithm, not a native-language result."""
from __future__ import annotations
from pathlib import Path
from collections import Counter, defaultdict
import itertools, hashlib, json

ROOT=Path(__file__).resolve().parents[1]

def script(c):
    n=ord(c)
    if 0x4e00<=n<=0x9fff or n==0x3005: return 1
    if 0x30a1<=n<=0x30fa or n==0x30fc: return 2
    if c.isascii() and c.isalnum(): return 3
    return 0

def abstract(body):
    acc=set()
    for k,g in itertools.groupby(body.replace(r"\n"," "),script):
        t="".join(g)
        if k and len(t)>=2 and (k!=3 or any(c.isalpha() for c in t)):
            acc.add(t)
    return acc

def load(path):
    raw=path.read_text(encoding="utf-8")
    docs=[]
    for n,line in enumerate(raw.splitlines(),1):
        i,body=line.split("\t")
        assert int(i)==n and body
        docs.append(abstract(body))
    return docs

def think(docs):
    freq=Counter(); hist=[]; rows=[]
    for i,now in enumerate(docs,1):
        total=Counter(); witnesses={}
        for j,past in hist:
            shared=now&past
            if not shared: continue
            w=lambda t: 100000//(1+freq[t])
            cue=min(shared,key=lambda t:(-w(t),t))
            b=sum(map(w,shared))//max(1,len(past))
            if b==0: continue
            for t in past-now:
                total[t]+=b
                witnesses[t]=max(witnesses.get(t,(-1,0,"")),(b,j,cue))
        graph=[(t,s//max(1,freq[t]),witnesses[t][1],witnesses[t][2]) for t,s in total.items()]
        base=[(t,n,max(j for j,ts in hist if t in ts),"-") for t,n in freq.items() if t not in now]
        for method,entries in (("graph",graph),("frequency",base)):
            for rank,(t,score,source,cue) in enumerate(sorted(entries,key=lambda x:(-x[1],x[0]))[:8],1):
                rows.append((i,method,rank,t,score,source,cue))
        freq.update(now); hist.append((i,now))
    return rows

def verify(docs,rows):
    groups=defaultdict(list)
    for i,m,r,t,s,j,c in rows:
        assert 1<=j<i<=len(docs) and t in docs[j-1] and t not in docs[i-1] and s>=0
        assert (m=="graph" and c in docs[i-1]&docs[j-1]) or (m=="frequency" and c=="-")
        groups[i,m].append((r,t,s))
    for values in groups.values():
        assert [r for r,t,s in values]==list(range(1,len(values)+1))
        assert len(values)<=8 and len({t for _,t,_ in values})==len(values)
        assert values==sorted(values,key=lambda x:(-x[2],x[1]))
    return groups

def summarize(docs,rows):
    g=verify(docs,rows)
    out={}
    for method in ("graph","frequency"):
        valid=[(i,t) for i,m,_,t,*_ in rows if m==method and i<len(docs)]
        keys=[i for i,m in g if m==method and i<len(docs)]
        correct=sum(t in docs[i] for i,t in valid)
        out[method]={"candidates":len(valid),"hits":correct,
                     "evaluation_steps":len(keys),
                     "steps_with_hit":sum(any(t in docs[i] for _,t,_ in g[i,method]) for i in keys)}
    return out

def main():
    source=ROOT/"data/plot.tsv"; docs=load(source); rows=think(docs)
    assert len(docs)==51
    # Each prefix must agree with the full-stream result; future text cannot affect it.
    for end in range(1,len(docs)+1):
        assert think(docs[:end])==[r for r in rows if r[0]<=end]
    counts=summarize(docs,rows)
    output=ROOT/"results/reference_projections.tsv"
    output.write_text("".join("\t".join(map(str,row))+"\n" for row in rows),encoding="utf-8")
    # Compare native output if the user has run the Rust/Haskell executable.
    native=ROOT/"results/native_projections.tsv"
    if native.exists():
        assert native.read_text(encoding="utf-8")==output.read_text(encoding="utf-8"),"native diverges"
    result={"execution":"Python reference only", "native_compiled":False,
            "input_rows":len(docs),"lexical_units":len(set.union(*docs)),
            "source_sha256":hashlib.sha256(source.read_bytes()).hexdigest(),
            "prediction_rows":len(rows),"prefix_tests":len(docs),
            "witness_checks":len(rows),"evaluation":counts}
    (ROOT/"results/reference_summary.json").write_text(json.dumps(result,ensure_ascii=False,indent=2)+"\n",encoding="utf-8")
    md=["# Logic Hybrid Engine v2.0 — 参照実行結果","","**Pythonによる同一計算仕様の参照実行。Rust/GHC本体は未コンパイル。**","",
        f"- 原文: {len(docs)}件",f"- 自動抽出語彙: {result['lexical_units']}種類",
        f"- 候補出力: {len(rows)}件（最終51番からの未評価候補を含む）",
        f"- 全接頭辞の一致試験: {len(docs)}/{len(docs)}",
        f"- 候補の出典・現在入力との非重複・根拠語の検証: {len(rows)}/{len(rows)}","",
        "## 次の原文に再出現した語彙の集計","","|手法|一致候補|候補総数|1件以上一致した遷移|評価遷移数|","|---|---:|---:|---:|---:|"]
    for m,d in counts.items():
        md.append(f"|{m}|{d['hits']}|{d['candidates']}|{d['steps_with_hit']}|{d['evaluation_steps']}|")
    md+=["","この指標は次の介入の意味的一致を示さない。未知の語を発明する能力も計測しない。",
         "## 51番を読んだ時点の未評価のグラフ候補","","|順位|候補語|スコア|過去の根拠番号|共有語|","|---:|---|---:|---:|---|"]
    for i,m,r,t,s,j,c in rows:
        if i==len(docs) and m=="graph": md.append(f"|{r}|{t}|{s}|{j}|{c}|")
    (ROOT/"results/reference_report.md").write_text("\n".join(md)+"\n",encoding="utf-8")
    print(json.dumps(result,ensure_ascii=False,indent=2))
if __name__=="__main__":main()
