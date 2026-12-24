use std::{collections::{BTreeMap,BTreeSet},env,fs,io::{self,Write},path::Path,process::{Command,Stdio}};
fn bad(s:impl Into<String>)->io::Error{io::Error::new(io::ErrorKind::InvalidData,s.into())}
#[derive(Clone,Debug)]
struct Edge{case:String,step:usize,id:String,holder:String,mode:String,scope:String,rel:String,a:String,b:String,pol:String,source:String,evidence:String}
fn load(root:&Path)->Result<Vec<Edge>,Box<dyn std::error::Error>>{
 let raw=fs::read_to_string(root.join("plot.tsv"))?;
 let plot:BTreeMap<_,_>=raw.lines().map(|l|l.split_once('\t').ok_or_else(||bad("invalid plot"))).collect::<Result<_,_>>()?;
 let user=fs::read_to_string(root.join("user_input.txt"))?;
 let mut obs=Vec::new();let mut ids=BTreeSet::new();
 for line in fs::read_to_string(root.join("premises.tsv"))?.lines(){
  let p:Vec<_>=line.split('\t').collect();
  if p.len()!=12||p.iter().any(|x|x.is_empty()){return Err(bad("invalid premise").into());}
  let step=p[1].parse::<usize>()?;
  if step==0||!ids.insert(p[2].to_string())||!matches!(p[4],"Claim"|"Belief"|"Fact"|"Hypothesis"|"Goal")||
   !matches!(p[6],"implies"|"requires"|"associated")||!matches!(p[9],"+"|"-"){return Err(bad("invalid fields").into());}
  let valid=if p[10]=="synthetic"{true}else if p[10]=="user"{user.contains(p[11])}else if let Some(n)=p[10].strip_prefix("plot:"){plot.get(n).map_or(false,|v|v.contains(p[11]))}else{false};
  if !valid{return Err(bad(format!("missing source {}",p[2])).into());}
  obs.push(Edge{case:p[0].into(),step,id:p[2].into(),holder:p[3].into(),mode:p[4].into(),scope:p[5].into(),rel:p[6].into(),a:p[7].into(),b:p[8].into(),pol:p[9].into(),source:p[10].into(),evidence:p[11].into()});
 }
 if obs.is_empty(){return Err(bad("empty input").into());}Ok(obs)
}
type Nodes=BTreeMap<(String,String),String>;
fn encode(obs:&[Edge])->Nodes{
 let mut ordered:Vec<_>=obs.iter().collect();
 ordered.sort_by_key(|p|(p.case.clone(),p.step));
 let mut nodes=Nodes::new();let mut count=BTreeMap::<String,usize>::new();
 for p in ordered{for n in [&p.a,&p.b]{
  let key=(p.case.clone(),n.clone());
  if !nodes.contains_key(&key){let i=count.entry(p.case.clone()).or_default();*i+=1;nodes.insert(key,format!("n{:04}",*i));}
 }}
 nodes
}
fn token<'a>(nodes:&'a Nodes,c:&str,n:&str)->&'a str{nodes.get(&(c.into(),n.into())).unwrap()}
fn call(path:&str,obs:&[Edge],nodes:&Nodes)->Result<String,Box<dyn std::error::Error>>{
 let mut input=String::new();
 for p in obs{input.push_str(&format!("{}\t{}\t{}\t{}\t{}\t{}\t{}\n",p.case,p.step,p.id,p.rel,token(nodes,&p.case,&p.a),token(nodes,&p.case,&p.b),p.pol));}
 let mut child=Command::new(path).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn()?;
 let mut stdin=child.stdin.take().ok_or_else(||bad("missing stdin"))?;
 let writer=std::thread::spawn(move||stdin.write_all(input.as_bytes()));
 let out=child.wait_with_output()?;writer.join().map_err(|_|bad("writer failed"))??;
 if !out.status.success(){return Err(bad("Haskell failed").into());}
 Ok(String::from_utf8(out.stdout)?)
}
fn evaluate(proof:&[&Edge],obs:&[Edge],t:usize)->(String,String){
 let first=proof[0];let last=proof[proof.len()-1];
 let owners=proof.iter().map(|p|p.holder.clone()).collect::<BTreeSet<_>>();
 let owner_text=owners.iter().cloned().collect::<Vec<_>>().join(",");
 let modes=proof.iter().map(|p|&p.mode).collect::<BTreeSet<_>>();
 let scopes=proof.iter().map(|p|&p.scope).collect::<BTreeSet<_>>();
 if owners.contains("?"){return ("BLOCKED_UNKNOWN_OWNER".into(),owner_text);}
 if scopes.len()!=1{return ("BLOCKED_SCOPE_MISMATCH".into(),owner_text);}
 if modes.len()!=1{return ("BLOCKED_MODE_MISMATCH".into(),owner_text);}
 for p in proof{
  if obs.iter().any(|q|q.case==p.case&&q.step<=t&&q.holder==p.holder&&q.mode==p.mode&&q.scope==p.scope&&q.rel==p.rel&&q.a==p.a&&q.b==p.b&&q.pol=="-"){
   return ("BLOCKED_PREMISE_CONFLICT".into(),owner_text);
  }
 }
 if owners.len()>1{return ("CONDITIONAL_MULTI_SOURCE".into(),owner_text);}
 if obs.iter().any(|q|q.case==first.case&&q.step<=t&&q.holder==first.holder&&q.mode==first.mode&&q.scope==first.scope&&q.rel==first.rel&&q.a==first.a&&q.b==last.b&&q.pol=="-"){
  return ("BLOCKED_CONCLUSION_CONFLICT".into(),owner_text);
 }
 ("DERIVED_IN_CONTEXT".into(),owner_text)
}
fn main()->Result<(),Box<dyn std::error::Error>>{
 let args:Vec<_>=env::args().collect();if args.len()!=4{return Err(bad("usage: engine data think results").into());}
 let obs=load(Path::new(&args[1]))?;let nodes=encode(&obs);let out=Path::new(&args[3]);fs::create_dir_all(out)?;
 let mut maxstep=BTreeMap::<String,usize>::new();
 for p in &obs{let x=maxstep.entry(p.case.clone()).or_default();*x=(*x).max(p.step);}
 let lookup:BTreeMap<_,_>=obs.iter().map(|p|(p.id.as_str(),p)).collect();
 let text=call(&args[2],&obs,&nodes)?;
 let mut counts=BTreeMap::<(String,usize),usize>::new();
 let mut got=BTreeMap::<(String,usize),usize>::new();
 let mut uniq=BTreeSet::new();
 let mut dispositions=BTreeMap::<String,usize>::new();
 let mut finals=BTreeMap::<String,Vec<String>>::new();
 let mut tab=String::from("case\tstep\trelation\tfrom\tto\tproof\tstatus\tholders\n");
 let mut timeline=String::from("case\tstep\tproof_count\n");
 for line in text.lines(){
  let f:Vec<_>=line.split('\t').collect();
  if f.len()<3{return Err(bad("malformed output").into());}
  let c=f[1];let t=f[2].parse::<usize>()?;
  if t==0||maxstep.get(c).map_or(true,|n|t>*n){return Err(bad("invalid prefix").into());}
  let key=(c.to_string(),t);
  match f[0]{
   "T" if f.len()==4=>{let n=f[3].parse::<usize>()?;if counts.insert(key,n).is_some(){return Err(bad("duplicate trace").into());}}
   "D" if f.len()==7=>{
    if !matches!(f[3],"implies"|"requires")||!uniq.insert((c.to_string(),t,f[3].to_string(),f[4].to_string(),f[5].to_string(),f[6].to_string())){return Err(bad("bad/duplicate proof").into());}
    let ids:Vec<_>=f[6].split(',').collect();if !(2..=4).contains(&ids.len()){return Err(bad("invalid depth").into());}
    let mut proof=Vec::new();
    for id in ids{let p=*lookup.get(id).ok_or_else(||bad("unknown proof source"))?;
     if p.case!=c||p.step>t||p.pol!="+"||p.rel!=f[3]{return Err(bad("invalid proof premise").into());}proof.push(p);
    }
    if proof.windows(2).any(|w|w[0].b!=w[1].a){return Err(bad("disconnected proof").into());}
    let first=proof[0];let last=proof[proof.len()-1];
    if f[4]!=token(&nodes,c,&first.a)||f[5]!=token(&nodes,c,&last.b){return Err(bad("endpoint mismatch").into());}
    let mut seen=BTreeSet::new();seen.insert(&first.a);
    for p in &proof{if !seen.insert(&p.b){return Err(bad("cyclic proof").into());}}
    let (status,holders)=evaluate(&proof,&obs,t);
    *got.entry(key).or_default()+=1;
    *dispositions.entry(status.clone()).or_default()+=1;
    tab.push_str(&format!("{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",c,t,f[3],first.a,last.b,f[6],status,holders));
    if t==maxstep[c]{finals.entry(c.into()).or_default().push(format!("{} {} {}: {} ({})",first.a,f[3],last.b,status,holders));}
   }
   _=>return Err(bad("bad record").into())
  }
 }
 for (c,max) in &maxstep{for t in 1..=*max{
  let key=(c.clone(),t);
  let n=*counts.get(&key).ok_or_else(||bad("missing trace"))?;
  if n!=*got.get(&key).unwrap_or(&0){return Err(bad("proof count mismatch").into());}
  timeline.push_str(&format!("{}\t{}\t{}\n",c,t,n));
 }}
 let mut report=String::from("# Logic Hybrid Engine v2.2 — native run\n\nGoal-free path composition, max 4 edges. All proofs were checked against prefix sources.\n\n| Proof disposition (all prefixes) | Count |\n|---|---:|\n");
 for (k,v) in &dispositions{report.push_str(&format!("| {} | {} |\n",k,v));}
 report.push_str(&format!("\n- Cases: {}\n- Input premises: {}\n- Prefix states: {}\n- Validated structural proof paths: {}\n\n## Final prefixes\n",maxstep.len(),obs.len(),counts.len(),uniq.len()));
 for c in maxstep.keys(){report.push_str(&format!("\n### {}\n",c));if let Some(items)=finals.get(c){for item in items{report.push_str(&format!("- {}\n",item));}}else{report.push_str("- No composable proof (not a contradiction).\n");}}
 report.push_str("\nDERIVED_IN_CONTEXT means engine-derived conditional consequences of supplied premises within a single epistemic context, not a quotation or independent fact. MULTI_SOURCE never attributes a conclusion to a single holder.\n");
 let mut audit=String::from("id\tholder\tmode\tscope\tsource\tevidence\n");
 for p in &obs{audit.push_str(&format!("{}\t{}\t{}\t{}\t{}\t{}\n",p.id,p.holder,p.mode,p.scope,p.source,p.evidence));}
 fs::write(out.join("native_report.md"),report)?;fs::write(out.join("native_results.tsv"),tab)?;fs::write(out.join("native_timeline.tsv"),timeline)?;fs::write(out.join("provenance_audit.tsv"),audit)?;
 println!("Saved {}",out.join("native_report.md").display());Ok(())
}
