use std::{collections::{BTreeMap,BTreeSet},env,fs,io::{self,Write},path::Path,process::{Command,Stdio}};
fn err(s:&str)->io::Error{io::Error::new(io::ErrorKind::InvalidData,s)}
fn main()->Result<(),Box<dyn std::error::Error>>{
 let a:Vec<_>=env::args().collect();if a.len()!=4{return Err(err("usage engine data think results").into());}
 let root=Path::new(&a[1]);let out=Path::new(&a[3]);fs::create_dir_all(out)?;
 let mut input=String::from("PREDICT\n");let mut candidates=BTreeSet::new();
 for line in fs::read_to_string(root.join("candidates.tsv"))?.lines(){
  let p:Vec<_>=line.split('\t').collect();if p.len()!=7||!matches!(p[1],"A"|"B"|"C"|"D")||!candidates.insert((p[0].to_string(),p[1].to_string())){return Err(err("invalid candidate").into());}
  input.push_str(&format!("C\t{}\t{}\t{}\t{}\n",p[0],p[1],p[2],p[3]));
 }
 if candidates.len()!=48{return Err(err("unexpected candidate total").into());}
 let mut weights=BTreeMap::new();for line in fs::read_to_string(root.join("frozen_weights.tsv"))?.lines(){let p:Vec<_>=line.split('\t').collect();if p.len()!=2||weights.insert(p[0].to_string(),p[1].parse::<i64>()?).is_some(){return Err(err("invalid weights").into());}input.push_str(&format!("W\t{}\t{}\n",p[0],p[1]));}
 let mut child=Command::new(&a[2]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn()?;let mut stdin=child.stdin.take().ok_or_else(||err("stdin missing"))?;
 let write=std::thread::spawn(move||stdin.write_all(input.as_bytes()));let raw=child.wait_with_output()?;write.join().map_err(|_|err("writer failed"))??;
 if !raw.status.success(){return Err(err("Haskell failed").into());}
 let text=String::from_utf8(raw.stdout)?;let mut seen=BTreeSet::new();let mut table=String::from("case\toption\tfull\tlayer-only\tstay\tswitch\n");
 for line in text.lines(){let p:Vec<_>=line.split('\t').collect();if p.len()!=7||p[0]!="P"{return Err(err("invalid score record").into());}
  let key=(p[1].to_string(),p[2].to_string());if !candidates.contains(&key)||!seen.insert(key){return Err(err("unknown or repeated candidate").into());}
  for v in &p[3..]{v.parse::<i64>()?;}table.push_str(&p[1..].join("\t"));table.push('\n');
 }
 if seen!=candidates{return Err(err("missing score record").into());}
 let reference=fs::read_to_string(out.join("frozen_predictions.tsv"))?;
 if reference!=table{return Err(err("native predictions differ from precommitment").into());}
 fs::write(out.join("native_predictions.tsv"),table)?;
 fs::write(out.join("native_report.md"),"# Logic Hybrid Engine v2.5 — native verification\n\n48/48 prospective scores reproduce the frozen table. No participant labels were supplied to Haskell.\n")?;
 println!("48/48 prospective predictions match the frozen scores");Ok(())
}
