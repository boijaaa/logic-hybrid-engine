use std::{collections::{BTreeMap,BTreeSet},env,fs,io::{self,Write},path::Path,process::{Command,Stdio}};
fn bad(s:impl Into<String>)->io::Error{io::Error::new(io::ErrorKind::InvalidData,s.into())}
#[derive(Clone,Debug)]struct Node{kind:String,label:String}
#[derive(Clone,Debug)]struct Edge{g:String,t:usize,id:String,h:String,m:String,s:String,r:String,a:String,b:String,p:String,source:String,evidence:String}
#[derive(Clone,Debug)]struct Job{id:String,sg:String,tg:String}
type Nodes=BTreeMap<(String,String),Node>;
fn node<'a>(ns:&'a Nodes,g:&str,n:&str)->Result<&'a Node,io::Error>{ns.get(&(g.into(),n.into())).ok_or_else(||bad("unknown node"))}
fn read_rows(root:&Path,name:&str,n:usize)->Result<Vec<Vec<String>>,io::Error>{
 fs::read_to_string(root.join(name))?.lines().map(|l|{
  let fields:Vec<_>=l.split('\t').map(str::to_owned).collect();if fields.len()!=n||fields.iter().any(|x|x.is_empty()){Err(bad(format!("invalid {}",name)))}else{Ok(fields)}
 }).collect()
}
fn load(root:&Path)->Result<(Nodes,Vec<Edge>,Vec<Job>),Box<dyn std::error::Error>>{
 let mut ns=Nodes::new();let mut es=Vec::new();let mut js=Vec::new();let mut ids=BTreeSet::new();let mut shapes=BTreeSet::new();
 for f in read_rows(root,"nodes.tsv",4)?{if ns.insert((f[0].clone(),f[1].clone()),Node{kind:f[2].clone(),label:f[3].clone()}).is_some(){return Err(bad("duplicate node").into());}}
 let raw=fs::read_to_string(root.join("plot.tsv"))?;
 let plot:BTreeMap<_,_>=raw.lines().map(|l|l.split_once('\t').ok_or_else(||bad("invalid plot"))).collect::<Result<_,_>>()?;
 let user=fs::read_to_string(root.join("user_input.txt"))?;
 for f in read_rows(root,"edges.tsv",12)?{
  let t=f[1].parse::<usize>()?;if t==0||!ids.insert(f[2].clone())||!matches!(f[9].as_str(),"+"|"-")||f[7]==f[8]{return Err(bad("invalid edge").into());}
  node(&ns,&f[0],&f[7])?;node(&ns,&f[0],&f[8])?;
  // A unique positive structural edge per graph is required in this prototype.
  if f[9]=="+"&&!shapes.insert((f[0].clone(),f[6].clone(),f[7].clone(),f[8].clone())){return Err(bad("duplicate positive edge").into());}
  let ok=if f[10]=="synthetic"{true}else if f[10]=="user"{user.contains(&f[11])}else if let Some(n)=f[10].strip_prefix("plot:"){plot.get(n).map_or(false,|x|x.contains(&f[11]))}else{false};
  if !ok{return Err(bad("source evidence not found").into());}
  es.push(Edge{g:f[0].clone(),t,id:f[2].clone(),h:f[3].clone(),m:f[4].clone(),s:f[5].clone(),r:f[6].clone(),a:f[7].clone(),b:f[8].clone(),p:f[9].clone(),source:f[10].clone(),evidence:f[11].clone()});
 }
 ids.clear();for f in read_rows(root,"jobs.tsv",3)?{
  if !ids.insert(f[0].clone())||f[1]==f[2]||!es.iter().any(|e|e.g==f[1])||!es.iter().any(|e|e.g==f[2]){return Err(bad("invalid job").into());}
  js.push(Job{id:f[0].clone(),sg:f[1].clone(),tg:f[2].clone()});
 }
 js.sort_by(|a,b|a.id.cmp(&b.id));Ok((ns,es,js))
}
fn call(path:&str,ns:&Nodes,es:&[Edge],js:&[Job])->Result<String,Box<dyn std::error::Error>>{
 let mut input=String::new();for ((g,n),v) in ns{input.push_str(&format!("N\t{}\t{}\t{}\n",g,n,v.kind));}
 for e in es{input.push_str(&format!("E\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",e.g,e.t,e.id,e.r,e.a,e.b,e.p));}
 for j in js{input.push_str(&format!("J\t{}\t{}\t{}\n",j.id,j.sg,j.tg));}
 let mut child=Command::new(path).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn()?;
 let mut stdin=child.stdin.take().ok_or_else(||bad("missing stdin"))?;
 let writer=std::thread::spawn(move||stdin.write_all(input.as_bytes()));let out=child.wait_with_output()?;
 writer.join().map_err(|_|bad("writer failed"))??;if !out.status.success(){return Err(bad("Haskell failed").into());}
 Ok(String::from_utf8(out.stdout)?)
}
fn pairs(s:&str)->Result<BTreeMap<String,String>,io::Error>{
 let mut m=BTreeMap::new();for q in s.split(','){let(a,b)=q.split_once(':').ok_or_else(||bad("invalid pair"))?;
  if a.is_empty()||b.is_empty()||m.insert(a.into(),b.into()).is_some(){return Err(bad("duplicate pair"));}
 }Ok(m)
}
fn neg(e:&Edge,a:&str,b:&str,r:&str,all:&[Edge],t:usize)->bool{
 all.iter().any(|q|q.g==e.g&&q.t<=t&&q.h==e.h&&q.m==e.m&&q.s==e.s&&q.r==r&&q.a==a&&q.b==b&&q.p=="-")
}
fn owners(es:&[&Edge])->String{es.iter().map(|e|e.h.as_str()).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>().join(",")}
fn context(es:&[&Edge])->&'static str{
 if es.iter().any(|e|e.h=="?"){return "UNKNOWN_OWNER";}
 if es.iter().map(|e|&e.h).collect::<BTreeSet<_>>().len()!=1{return "MIXED_HOLDERS";}
 if es.iter().map(|e|&e.m).collect::<BTreeSet<_>>().len()!=1{return "MIXED_MODES";}
 if es.iter().map(|e|&e.s).collect::<BTreeSet<_>>().len()!=1{return "MIXED_SCOPES";}
 "OK"
}
fn main()->Result<(),Box<dyn std::error::Error>>{
 let args:Vec<_>=env::args().collect();if args.len()!=4{return Err(bad("usage: engine data think results").into());}
 let (ns,es,js)=load(Path::new(&args[1]))?;let out=Path::new(&args[3]);fs::create_dir_all(out)?;
 let lookup:BTreeMap<_,_>=es.iter().map(|e|(e.id.as_str(),e)).collect();
 let jobs:BTreeMap<_,_>=js.iter().map(|j|(j.id.as_str(),j)).collect();
 let maxstep=|j:&Job|es.iter().filter(|e|e.g==j.tg).map(|e|e.t).max().unwrap();
 let text=call(&args[2],&ns,&es,&js)?;
 let mut traces=BTreeMap::<(String,usize),(usize,usize)>::new();
 let mut got=BTreeMap::<(String,usize),usize>::new();
 let mut mapping_sets=BTreeMap::<(String,usize),BTreeSet<String>>::new();
 let mut uniq=BTreeSet::new();let mut status_counts=BTreeMap::<String,usize>::new();
 let mut final_lines=BTreeMap::<String,Vec<String>>::new();
 let mut table=String::from("job\tstep\tmapping\tanchors\tsource_edge\tkind\trelation\tfrom\tto\tstatus\tsource_holders\ttarget_holders\n");
 for line in text.lines(){
  let f:Vec<_>=line.split('\t').collect();if f.len()<3{return Err(bad("malformed output").into());}
  let j=*jobs.get(f[1]).ok_or_else(||bad("unknown job"))?;let t=f[2].parse::<usize>()?;
  if t==0||t>maxstep(j){return Err(bad("invalid prefix").into());}
  let key=(j.id.clone(),t);
  if f[0]=="T"&&f.len()==5{
   if traces.insert(key,(f[3].parse()?,f[4].parse()?)).is_some(){return Err(bad("duplicate trace").into());}continue;
  }
  if f[0]!="D"||f.len()!=10||!uniq.insert(line.to_string()){return Err(bad("invalid proposal").into());}
  let se:Vec<_>=es.iter().filter(|e|e.g==j.sg).collect();
  let te:Vec<_>=es.iter().filter(|e|e.g==j.tg&&e.t<=t).collect();
  let m=pairs(f[3])?;if !(2..=4).contains(&m.len())||m.values().collect::<BTreeSet<_>>().len()!=m.len(){return Err(bad("noninjective/invalid mapping").into());}
  for (a,b) in &m{
   if node(&ns,&j.sg,a)?.kind!=node(&ns,&j.tg,b)?.kind||!se.iter().any(|e|e.a==*a||e.b==*a)||!te.iter().any(|e|e.a==*b||e.b==*b){return Err(bad("node type/time mismatch").into());}
  }
  let anchors=pairs(f[4])?;let mut expected=BTreeMap::new();
  for a in &se{for b in &te{
   if a.p=="+"&&b.p=="+"&&a.r==b.r&&m.get(&a.a)==Some(&b.a)&&m.get(&a.b)==Some(&b.b){expected.insert(a.id.clone(),b.id.clone());}
  }}
  if anchors!=expected||anchors.len()<2{return Err(bad("anchor proof mismatch").into());}
  let mut sp=Vec::new();let mut tp=Vec::new();
  for (a,b) in &anchors{sp.push(*lookup.get(a.as_str()).ok_or_else(||bad("unknown anchor"))?);tp.push(*lookup.get(b.as_str()).ok_or_else(||bad("unknown anchor"))?);}
  let mut seen=BTreeSet::new();seen.insert(m.keys().next().unwrap().clone());
  loop{let n=seen.len();for e in &sp{if seen.contains(&e.a)||seen.contains(&e.b){seen.insert(e.a.clone());seen.insert(e.b.clone());}}if seen.len()==n{break;}}
  if seen.len()!=m.len(){return Err(bad("disconnected mapping").into());}
  let candidate=*lookup.get(f[5]).ok_or_else(||bad("candidate source absent"))?;
  if candidate.g!=j.sg||candidate.p!="+"||candidate.r!=f[7]||anchors.contains_key(&candidate.id){return Err(bad("invalid projected edge").into());}
  let a=m.get(&candidate.a);let b=m.get(&candidate.b);if a.is_none()&&b.is_none(){return Err(bad("unattached extension").into());}
  let k=if a.is_some()&&b.is_some(){"COMPLETE"}else{"EXTEND"};
  let at=a.cloned().unwrap_or_else(||format!("new:{}",candidate.a));let bt=b.cloned().unwrap_or_else(||format!("new:{}",candidate.b));
  if f[6]!=k||f[8]!=at||f[9]!=bt{return Err(bad("projected endpoint mismatch").into());}
  sp.push(candidate);
  let sc=context(&sp);let tc=context(&tp);
  let status=if sc!="OK"{format!("BLOCKED_SOURCE_{}",sc)}else if tc!="OK"{format!("BLOCKED_TARGET_{}",tc)}
   else if sp.iter().any(|e|neg(e,&e.a,&e.b,&e.r,&es,usize::MAX)){"BLOCKED_SOURCE_CONFLICT".into()}
   else if tp.iter().any(|e|neg(e,&e.a,&e.b,&e.r,&es,t)){"BLOCKED_TARGET_ANCHOR_CONFLICT".into()}
   else if k=="COMPLETE"&&neg(tp[0],&at,&bt,&candidate.r,&es,t){"BLOCKED_TARGET_CONFLICT".into()}
   else if k=="EXTEND"{"LATENT_VARIABLE_HYPOTHESIS".into()}else{"CONDITIONAL_ANALOGY".into()};
  let show=|raw:&str|->Result<String,io::Error>{if let Some(n)=raw.strip_prefix("new:"){Ok(format!("?{}",node(&ns,&j.sg,n)?.kind))}else{Ok(node(&ns,&j.tg,raw)?.label.clone())}};
  let al=show(&at)?;let bl=show(&bt)?;let sh=owners(&sp);let th=owners(&tp);
  *got.entry(key.clone()).or_default()+=1;mapping_sets.entry(key).or_default().insert(f[3].into());
  *status_counts.entry(status.clone()).or_default()+=1;
  table.push_str(&format!("{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",j.id,t,f[3],f[4],f[5],k,f[7],al,bl,status,sh,th));
  if t==maxstep(j){final_lines.entry(j.id.clone()).or_default().push(format!("{} {} {}: {} (source {}; target {})",al,f[7],bl,status,sh,th));}
 }
 let mut timeline=String::from("job\tstep\tmaximal_mappings\tproposals\n");
 for j in &js{for t in 1..=maxstep(j){
  let key=(j.id.clone(),t);let (m,n)=*traces.get(&key).ok_or_else(||bad("missing trace"))?;
  if n!=*got.get(&key).unwrap_or(&0)||mapping_sets.get(&key).map_or(0,|x|x.len())>m{return Err(bad("trace count mismatch").into());}
  timeline.push_str(&format!("{}\t{}\t{}\t{}\n",j.id,t,m,n));
 }}
 let mut report=String::from("# Logic Hybrid Engine v2.3 — native run\n\nTyped partial graph mapping; structural analogy is not a fact.\n\n| Proposal disposition (all prefixes) | Count |\n|---|---:|\n");
 for (s,n) in &status_counts{report.push_str(&format!("| {} | {} |\n",s,n));}
 report.push_str(&format!("\n- Jobs: {}\n- Nodes: {}\n- Edges: {}\n- Prefix states: {}\n- Proposals checked: {}\n\n## Final prefixes\n",js.len(),ns.len(),es.len(),traces.len(),uniq.len()));
 for j in &js{report.push_str(&format!("\n### {}\n",j.id));if let Some(lines)=final_lines.get(&j.id){for line in lines{report.push_str(&format!("- {}\n",line));}}else{report.push_str("- No new proposal.\n");}}
 let mut audit=String::from("edge\tgraph\tholder\tmode\tscope\tsource\tevidence\n");for e in &es{audit.push_str(&format!("{}\t{}\t{}\t{}\t{}\t{}\t{}\n",e.id,e.g,e.h,e.m,e.s,e.source,e.evidence));}
 fs::write(out.join("native_report.md"),report)?;fs::write(out.join("native_results.tsv"),table)?;fs::write(out.join("native_timeline.tsv"),timeline)?;fs::write(out.join("provenance_audit.tsv"),audit)?;
 println!("Saved {}",out.join("native_report.md").display());Ok(())
}
