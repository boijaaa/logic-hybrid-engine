use std::{collections::{BTreeMap,BTreeSet},env,fs,io::{self,Write},path::Path,process::{Command,Stdio}};
fn bad(s:impl Into<String>)->io::Error{io::Error::new(io::ErrorKind::InvalidData,s.into())}
#[derive(Debug,Clone)]
struct Premise{case:String,step:usize,id:String,holder:String,subject:String,role:String,mode:String,pred:String,object:String,orole:String,pol:String,scope:String,source:String,evidence:String}
#[derive(Debug,Clone)]
struct Case{id:String,policy:String,req:Vec<String>}
#[derive(Debug,Clone,PartialEq,Eq)]
struct Projection{case:String,step:usize,status:String,missing:String,skeleton:String,refs:String}
fn joined(items:impl IntoIterator<Item=String>)->String{
 let v:Vec<_>=items.into_iter().collect();if v.is_empty(){"-".to_string()}else{v.join(",")}
}
fn load(root:&Path)->Result<(Vec<Case>,Vec<Premise>),Box<dyn std::error::Error>>{
 let mut cases=Vec::new();let mut ids=BTreeSet::new();
 for line in fs::read_to_string(root.join("cases.tsv"))?.lines(){
  let p:Vec<_>=line.split('\t').collect();
  if p.len()!=3||!matches!(p[1],"same"|"multi")||!ids.insert(p[0].to_string()){return Err(bad("invalid case").into());}
  let req:Vec<_>=p[2].split(',').map(str::to_owned).collect();
  if req.is_empty()||req.iter().any(|v|v.is_empty())||req.iter().collect::<BTreeSet<_>>().len()!=req.len(){return Err(bad("invalid requirements").into());}
  cases.push(Case{id:p[0].into(),policy:p[1].into(),req});
 }
 let raw=fs::read_to_string(root.join("plot.tsv"))?;
 let plot:BTreeMap<_,_>=raw.lines().map(|l|l.split_once('\t').ok_or_else(||bad("invalid plot row"))).collect::<Result<_,_>>()?;
 let user=fs::read_to_string(root.join("user_input.txt"))?;
 let mut obs=Vec::new();let mut refs=BTreeSet::new();
 for line in fs::read_to_string(root.join("premises.tsv"))?.lines(){
  let p:Vec<_>=line.split('\t').collect();
  if p.len()!=14||p.iter().any(|v|v.is_empty()){return Err(bad("invalid premise row").into());}
  let step=p[1].parse::<usize>()?;
  if step==0||!ids.contains(p[0])||!refs.insert(p[2].to_string())||!matches!(p[10],"+"|"-")||!matches!(p[6],"Fact"|"Belief"|"Goal"|"Claim"|"Hypothesis"){
   return Err(bad("invalid premise fields").into());
  }
  let evidence_ok=if p[12]=="synthetic"{true}else if p[12]=="user"{user.contains(p[13])}else if let Some(n)=p[12].strip_prefix("plot:"){plot.get(n).map_or(false,|v|v.contains(p[13]))}else{false};
  if !evidence_ok {return Err(bad(format!("evidence missing: {}",p[2])).into());}
  obs.push(Premise{case:p[0].into(),step,id:p[2].into(),holder:p[3].into(),subject:p[4].into(),role:p[5].into(),mode:p[6].into(),pred:p[7].into(),object:p[8].into(),orole:p[9].into(),pol:p[10].into(),scope:p[11].into(),source:p[12].into(),evidence:p[13].into()});
 }
 if cases.iter().any(|c|!obs.iter().any(|p|p.case==c.id)){return Err(bad("case without observations").into());}
 Ok((cases,obs))
}
fn call_think(path:&str,mode:&str,cases:&[Case],obs:&[Premise])->Result<Vec<Projection>,Box<dyn std::error::Error>>{
 let mut input=format!("MODE\t{}\n",mode);
 for c in cases{input.push_str(&format!("Q\t{}\t{}\n",c.id,c.req.join(",")));}
 // Send a detached token, not the holder, subject name, object name, mode, scope or source text.
 for p in obs{input.push_str(&format!("P\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",p.case,p.step,p.id,p.role,p.pred,p.orole,p.pol));}
 let mut child=Command::new(path).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn()?;
 let mut stdin=child.stdin.take().ok_or_else(||bad("missing stdin"))?;
 let writer=std::thread::spawn(move||stdin.write_all(input.as_bytes()));
 let out=child.wait_with_output()?;writer.join().map_err(|_|bad("stdin thread failed"))??;
 if !out.status.success(){return Err(bad("Haskell failed").into());}
 let text=String::from_utf8(out.stdout)?;
 let mut rows=Vec::new();
 for line in text.lines(){
  let p:Vec<_>=line.split('\t').collect();
  if p.len()!=6{return Err(bad("bad Haskell response").into());}
  rows.push(Projection{case:p[0].into(),step:p[1].parse()?,status:p[2].into(),missing:p[3].into(),skeleton:p[4].into(),refs:p[5].into()});
 }
 Ok(rows)
}
fn validate(c:&Case,t:usize,r:&Projection,obs:&[Premise],retain:bool)->Result<(String,String),io::Error>{
 let chosen:Vec<_>=obs.iter().filter(|p|p.case==c.id&&p.step<=t&&c.req.contains(&p.pred)).collect();
 let expected_missing=joined(c.req.iter().filter(|v|!chosen.iter().any(|p|&p.pred==*v)).cloned());
 let expected_skeleton=joined(chosen.iter().map(|p|format!("{}/{}/{}/{}",p.role,p.pred,p.orole,p.pol)).collect::<BTreeSet<_>>());
 let expected_refs=if retain{joined(chosen.iter().map(|p|p.id.clone()).collect::<BTreeSet<_>>())}else{"-".to_string()};
 let expected_status=if expected_missing=="-"{"READY"}else{"DEFERRED"};
 if r.case!=c.id||r.step!=t||r.status!=expected_status||r.missing!=expected_missing||r.skeleton!=expected_skeleton||r.refs!=expected_refs{return Err(bad(format!("projection mismatch {} @{}",c.id,t)));}
 if r.status=="DEFERRED"{return Ok(("DEFERRED".into(),"-".into()));}
 if r.refs=="-"{return Ok(("BLOCKED_NO_PROVENANCE".into(),"-".into()));}
 // Holders are reconstructed exclusively from the trusted source table.
 if chosen.iter().any(|p|p.holder=="?"){return Ok(("BLOCKED_UNKNOWN_OWNER".into(),"-".into()));}
 let owners=chosen.iter().map(|p|p.holder.clone()).collect::<BTreeSet<_>>();
 let holder_list=joined(owners.iter().cloned());
 let mut signed:BTreeMap<(&str,&str,&str,&str,&str,&str),&str>=BTreeMap::new();
 for p in &chosen{
  let key=(p.holder.as_str(),p.subject.as_str(),p.mode.as_str(),p.pred.as_str(),p.object.as_str(),p.scope.as_str());
  if let Some(old)=signed.insert(key,p.pol.as_str()){if old!=p.pol.as_str(){return Ok(("BLOCKED_CONFLICT".into(),holder_list));}}
 }
 if c.policy=="same"&&owners.len()!=1{return Ok(("BLOCKED_MIXED_OWNERS".into(),holder_list));}
 let status=if owners.len()==1{"ACCEPT_ATTRIBUTED"}else{"ACCEPT_MULTI_SOURCE"};
 Ok((status.into(),holder_list))
}
fn main()->Result<(),Box<dyn std::error::Error>>{
 let args:Vec<_>=env::args().collect();if args.len()!=4{return Err(bad("usage: engine data think results").into());}
 let root=Path::new(&args[1]);let out=Path::new(&args[3]);fs::create_dir_all(out)?;
 let (cases,obs)=load(root)?;
 let raw_drop=call_think(&args[2],"drop",&cases,&obs)?;
 let raw_keep=call_think(&args[2],"retain",&cases,&obs)?;
 let expected=cases.iter().map(|c|obs.iter().filter(|p|p.case==c.id).map(|p|p.step).max().unwrap()).sum::<usize>();
 if raw_drop.len()!=expected||raw_keep.len()!=expected{return Err(bad("missing or extra projection").into());}
 let mut tab=String::from("case\tstep\tdrop\tretain\tholders\tmissing\tstructure\trefs\n");
 let mut report=String::from("# Logic Hybrid Engine v2.1 — native run\n\nSame structural projection in both conditions; only opaque provenance differs.\n\n| Case | Final drop | Final retain | Holders |\n|---|---|---|---|\n");
 let mut idx=0;let mut pending=0;let mut accepted=0;let mut blocked=0;let mut lost=0;
 for c in &cases{
  let max=obs.iter().filter(|p|p.case==c.id).map(|p|p.step).max().unwrap();
  for t in 1..=max{
   let d=&raw_drop[idx];let k=&raw_keep[idx];idx+=1;
   let (ds,_)=validate(c,t,d,&obs,false)?;let(ks,owners)=validate(c,t,k,&obs,true)?;
   if d.skeleton!=k.skeleton||d.status!=k.status||d.missing!=k.missing{return Err(bad("structure changed between conditions").into());}
   if ds=="BLOCKED_NO_PROVENANCE"{lost+=1}
   if ks=="DEFERRED"{pending+=1}else if ks.starts_with("ACCEPT"){accepted+=1}else{blocked+=1}
   tab.push_str(&format!("{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",c.id,t,ds,ks,owners,k.missing,k.skeleton,k.refs));
   if t==max{report.push_str(&format!("| {} | {} | {} | {} |\n",c.id,ds,ks,owners));}
  }
 }
 report.push_str(&format!("\n- Cases: {}\n- Premises checked: {}\n- Projections per condition: {}\n- Same structural projections: {}/{}\n- Drop: blocked due to missing provenance: {}\n- Retain: accepted {}, blocked {}, deferred {}\n\nAcceptance means provenance and the specified checks passed; it does not establish truth or logical entailment.\n",cases.len(),obs.len(),expected,expected,expected,lost,accepted,blocked,pending));
 let mut audit=String::from("id\tholder\tsubject\tmode\tscope\tsource\tevidence\n");
 for p in &obs{audit.push_str(&format!("{}\t{}\t{}\t{}\t{}\t{}\t{}\n",p.id,p.holder,p.subject,p.mode,p.scope,p.source,p.evidence));}
 fs::write(out.join("native_report.md"),report)?;fs::write(out.join("native_results.tsv"),tab)?;fs::write(out.join("provenance_audit.tsv"),audit)?;
 println!("Saved {}",out.join("native_report.md").display());Ok(())
}
