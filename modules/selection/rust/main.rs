use std::{collections::{BTreeMap,BTreeSet},env,fs,io::{self,Write},path::Path,process::{Command,Stdio}};
fn bad(s:impl Into<String>)->io::Error{io::Error::new(io::ErrorKind::InvalidData,s.into())}
#[derive(Clone,Debug)]struct Cand{case:String,split:String,id:String,reference:String,focus:String,tags:String}
type Labels=BTreeMap<String,String>;
type Weights=BTreeMap<String,i64>;
type Scores=BTreeMap<String,[i64;4]>;
fn read(root:&Path,n:&str,count:usize)->Result<Vec<Vec<String>>,io::Error>{
 fs::read_to_string(root.join(n))?.lines().map(|l|{let v:Vec<_>=l.split('\t').map(str::to_owned).collect();if v.len()!=count||v.iter().any(String::is_empty){Err(bad(format!("invalid {}",n)))}else{Ok(v)}}).collect()
}
fn features(c:&Cand)->Result<BTreeSet<String>,io::Error>{
 let tags:Vec<_>=c.tags.split(',').map(|x|x.split_once(':').ok_or_else(||bad("bad tag"))).collect::<Result<_,_>>()?;
 if tags.is_empty(){return Err(bad("empty tags"));}
 let mut s=BTreeSet::new();s.insert(format!("P:{}",tags[0].0));
 let layers: BTreeSet<_>=tags.iter().map(|x|x.0).collect();
 for (l,o) in &tags{
  if !matches!(*l,"Internal"|"Relation"|"Task"|"Institution"|"Context")||o.is_empty(){return Err(bad("invalid type"));}
  s.insert(format!("L:{}",l));s.insert(format!("O:{}",o));s.insert(format!("J:{}:{}",l,o));
 }
 if tags[0].0!=c.focus{s.insert("S:changed".into());}if layers.len()>1{s.insert("M:multiple".into());}Ok(s)
}
fn load(root:&Path)->Result<(Vec<Cand>,Labels),Box<dyn std::error::Error>>{
 let raw=fs::read_to_string(root.join("plot.tsv"))?;
 let plot:BTreeMap<_,_>=raw.lines().map(|l|l.split_once('\t').ok_or_else(||bad("invalid plot"))).collect::<Result<_,_>>()?;
 let mut cat=BTreeMap::new();
 for f in read(root,"catalog.tsv",4)?{
  if f[2]=="ChosenSynthetic"{let n=f[0].strip_prefix("fixture:").ok_or_else(||bad("chosen synthetic source must be fixture"))?;if plot.get(n).copied()!=Some(f[3].as_str()){return Err(bad("chosen synthetic source mismatch").into());}}
  else if f[2]!="AlternativeSynthetic"{return Err(bad("unknown source author").into());}
  if cat.insert(f[0].clone(),(f[1].clone(),f[2].clone())).is_some(){return Err(bad("duplicate source").into());}
 }
 let mut cs=Vec::new();let mut ids=BTreeSet::new();let mut refs=BTreeSet::new();
 for f in read(root,"candidates.tsv",6)?{
  if !ids.insert(f[2].clone())||!refs.insert(f[3].clone())||!matches!(f[1].as_str(),"train"|"test")||cat.get(&f[3]).map(|x|x.0.as_str())!=Some(f[0].as_str()){return Err(bad("invalid candidate").into());}
  let c=Cand{case:f[0].clone(),split:f[1].clone(),id:f[2].clone(),reference:f[3].clone(),focus:f[4].clone(),tags:f[5].clone()};features(&c)?;cs.push(c);
 }
 let mut labels=Labels::new();for f in read(root,"labels.tsv",2)?{if labels.insert(f[0].clone(),f[1].clone()).is_some(){return Err(bad("duplicate label").into());}}
 let cases: BTreeSet<_>=cs.iter().map(|c|&c.case).collect();
 if labels.len()!=cases.len()||refs.len()!=cat.len(){return Err(bad("coverage mismatch").into());}
 for c in cases{let v:Vec<_>=cs.iter().filter(|x|&x.case==c).collect();
  if v.len()!=4||v.iter().any(|x|x.split!=v[0].split||x.focus!=v[0].focus){return Err(bad("invalid choice group").into());}
  let l=labels.get(c).ok_or_else(||bad("missing label"))?;
  if v.iter().filter(|x|cat[&x.reference].1=="ChosenSynthetic").count()!=1||!v.iter().any(|x|&x.id==l&&cat[&x.reference].1=="ChosenSynthetic"){return Err(bad("choice source mismatch").into());}
 }
 Ok((cs,labels))
}
fn call(path:&str,input:String)->Result<String,Box<dyn std::error::Error>>{
 let mut c=Command::new(path).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn()?;
 let mut stdin=c.stdin.take().ok_or_else(||bad("missing stdin"))?;
 let writer=std::thread::spawn(move||stdin.write_all(input.as_bytes()));let out=c.wait_with_output()?;
 writer.join().map_err(|_|bad("writer failed"))??;if !out.status.success(){return Err(bad("Haskell failed").into());}Ok(String::from_utf8(out.stdout)?)
}
fn append_candidates(s:&mut String,cs:&[&Cand]){
 for c in cs{s.push_str(&format!("C\t{}\t{}\t{}\t{}\n",c.case,c.id,c.focus,c.tags));}
}
fn fit(path:&str,train:&[&Cand],labels:&Labels)->Result<Weights,Box<dyn std::error::Error>>{
 // No test rows or test labels are sent.
 let mut s="FIT\n".to_string();append_candidates(&mut s,train);
 for c in train.iter().map(|x|&x.case).collect::<BTreeSet<_>>(){s.push_str(&format!("L\t{}\t{}\n",c,labels[c]));}
 let text=call(path,s)?;let mut w=Weights::new();
 for l in text.lines(){let v:Vec<_>=l.split('\t').collect();if v.len()!=3||v[0]!="W"||w.insert(v[1].into(),v[2].parse()?).is_some(){return Err(bad("invalid fit response").into());}}
 // Verify learned weights against training-only inputs, not against any held-out answer.
 let mut expected=Weights::new();
 for c in train{let coef=if labels[&c.case]==c.id{3}else{-1};for f in features(c)?{*expected.entry(f).or_default()+=coef;}}
 if w!=expected{return Err(bad("fit validation failed").into());}
 Ok(w)
}
fn layer(f:&str)->bool{["P:","L:","S:","M:"].iter().any(|x|f.starts_with(*x))}
fn predict(path:&str,cs:&[&Cand],w:&Weights)->Result<Scores,Box<dyn std::error::Error>>{
 // This process has no labels or source authors.
 let mut s="PREDICT\n".to_string();append_candidates(&mut s,cs);for(k,v)in w{s.push_str(&format!("W\t{}\t{}\n",k,v));}
 let text=call(path,s)?;let mut scores=Scores::new();
 for l in text.lines(){let v:Vec<_>=l.split('\t').collect();
  if v.len()!=7||v[0]!="P"{return Err(bad("invalid prediction response").into());}
  let c=*cs.iter().find(|x|x.case==v[1]&&x.id==v[2]).ok_or_else(||bad("unknown prediction"))?;
  let x=[v[3].parse::<i64>()?,v[4].parse()?,v[5].parse()?,v[6].parse()?];
  let fs=features(c)?;let full=fs.iter().map(|f|*w.get(f).unwrap_or(&0)).sum();
  let only=fs.iter().filter(|f|layer(f)).map(|f|*w.get(f).unwrap_or(&0)).sum();
  let shifted=fs.contains("S:changed") as i64;
  if x!=[full,only,1-shifted,shifted]||scores.insert(c.id.clone(),x).is_some(){return Err(bad("score verification failed").into());}
 }
 if scores.len()!=cs.len(){return Err(bad("incomplete predictions").into());}
 Ok(scores)
}
fn main()->Result<(),Box<dyn std::error::Error>>{
 let a:Vec<_>=env::args().collect();if a.len()!=4{return Err(bad("usage: engine data think results").into());}
 let (cs,labels)=load(Path::new(&a[1]))?;let path=&a[2];let out=Path::new(&a[3]);fs::create_dir_all(out)?;
 let train:Vec<_>=cs.iter().filter(|c|c.split=="train").collect();let test:Vec<_>=cs.iter().filter(|c|c.split=="test").collect();
 let train_cases:BTreeSet<_>=train.iter().map(|c|c.case.clone()).collect();
 let test_cases:BTreeSet<_>=test.iter().map(|c|c.case.clone()).collect();
 if train_cases.len()!=8||test_cases.len()!=4||!train_cases.is_disjoint(&test_cases){return Err(bad("unexpected split").into());}
 let w=fit(path,&train,&labels)?;let hold=predict(path,&test,&w)?;
 let mut loo=Scores::new();
 for c in &train_cases{let tr:Vec<_>=train.iter().copied().filter(|x|x.case!=*c).collect();let te:Vec<_>=train.iter().copied().filter(|x|x.case==*c).collect();
  let fold=fit(path,&tr,&labels)?;loo.extend(predict(path,&te,&fold)?);
 }
 let methods=["full","layer-only","stay","switch"];
 let mut report=String::from("# Logic Hybrid Engine v2.4 — native run\n\nClosed-choice retrospective experiment, actual next instruction plus 3 baseline model candidates. Test labels not sent to Haskell.\n\n");
 let mut tab=String::from("split\tcase\tid\tfull\tlayer-only\tstay\tswitch\n");
 let mut choices=String::from("split\tcase\tmethod\tactual\ttop_set\tcontains_actual\tunique_correct\ttie_credit\n");
 for (split,cases,scores,rows) in [("train-loo",&train_cases,&loo,&train),("test",&test_cases,&hold,&test)]{
  let mut stats=[(0usize,0usize,0f64);4];
  for c in cases{
   let mut v:Vec<_>=rows.iter().copied().filter(|x|&x.case==c).collect();v.sort_by(|a,b|a.id.cmp(&b.id));
   for x in &v {let y=scores[&x.id];tab.push_str(&format!("{}\t{}\t{}\t{}\t{}\t{}\t{}\n",split,c,x.id,y[0],y[1],y[2],y[3]));}
   for (i,method) in methods.iter().enumerate(){
    let max=v.iter().map(|x|scores[&x.id][i]).max().unwrap();
    let top:Vec<_>=v.iter().filter(|x|scores[&x.id][i]==max).map(|x|x.id.as_str()).collect();
    let hit=top.contains(&labels[c].as_str());let unique=hit&&top.len()==1;let credit=if hit{1.0/top.len() as f64}else{0.0};
    stats[i].0+=hit as usize;stats[i].1+=unique as usize;stats[i].2+=credit;
    choices.push_str(&format!("{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.6}\n",split,c,method,labels[c],top.join(","),hit,unique,credit));
   }
  }
  report.push_str(&format!("## {} ({} cases)\n\n| Method | In top set | Unique correct | Tie-adjusted accuracy |\n|---|---:|---:|---:|\n",split,cases.len()));
  for (i,m) in methods.iter().enumerate(){let(h,u,cr)=stats[i];report.push_str(&format!("| {} | {}/{} | {}/{} | {:.2}% |\n",m,h,cases.len(),u,cases.len(),100.0*cr/cases.len() as f64));}
  report.push_str("| Uniform random | — | — | 25.00% (expected) |\n\n");
 }
 report.push_str("## Test choices (full model)\n\n| Case | Actual | Top candidates |\n|---|---|---|\n");
 for c in &test_cases{let v:Vec<_>=test.iter().filter(|x|&x.case==c).collect();let max=v.iter().map(|x|hold[&x.id][0]).max().unwrap();
  let top:Vec<_>=v.iter().filter(|x|hold[&x.id][0]==max).map(|x|x.id.as_str()).collect();report.push_str(&format!("| {} | {} | {} |\n",c,labels[c],top.join(",")));}
 report.push_str("\nManual structural encoding and previously inspected test data; not independent blind replication or free generation.\n");
 let weights=w.iter().map(|(k,v)|format!("{}\t{}\n",k,v)).collect::<String>();
 fs::write(out.join("native_report.md"),report)?;fs::write(out.join("native_scores.tsv"),tab)?;fs::write(out.join("native_choices.tsv"),choices)?;fs::write(out.join("native_weights.tsv"),weights)?;
 println!("Saved {}",out.join("native_report.md").display());Ok(())
}
