use std::{collections::{BTreeMap,BTreeSet}, env, fs, io::{self,Write}, path::Path, process::{Command,Stdio}};

fn fail(msg: impl Into<String>) -> io::Error { io::Error::new(io::ErrorKind::InvalidData,msg.into()) }
fn script(c: char) -> u8 {
    match c as u32 {
        0x4e00..=0x9fff | 0x3005 => 1,
        0x30a1..=0x30fa | 0x30fc => 2,
        _ if c.is_ascii_alphanumeric() => 3,
        _ => 0
    }
}
fn terms(body: &str) -> BTreeSet<String> {
    let body=body.replace("\\n"," ");
    let mut out=BTreeSet::new(); let mut part=String::new(); let mut kind=0;
    let flush=|p:&mut String,k:u8,o:&mut BTreeSet<String>| {
        if p.chars().count()>=2 && (k!=3 || p.chars().any(|c|c.is_ascii_alphabetic())) {o.insert(p.clone());}
        p.clear();
    };
    for c in body.chars() {
        let k=script(c);
        if k!=kind {flush(&mut part,kind,&mut out);kind=k;}
        if k!=0 {part.push(c);}
    }
    flush(&mut part,kind,&mut out);out
}
fn main()->Result<(),Box<dyn std::error::Error>> {
    let args:Vec<_>=env::args().collect();
    if args.len()!=4 {return Err(fail("usage: plot_io PLOT.tsv THINK OUTPUT.tsv").into());}
    let raw=fs::read_to_string(&args[1])?;
    let mut docs=Vec::new();
    for (n,line) in raw.lines().enumerate() {
        let (id,body)=line.split_once('\t').ok_or_else(||fail("missing tab"))?;
        if id.parse::<usize>()?!=n+1 || body.is_empty() || body.contains('\t') {return Err(fail("invalid row").into());}
        docs.push(terms(body));
    }
    if docs.is_empty(){return Err(fail("empty input").into());}
    let mut child=Command::new(&args[2]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn()?;
    // Write concurrently so large inputs cannot deadlock on full stdout.
    let mut stdin=child.stdin.take().ok_or_else(||fail("stdin missing"))?;
    let bytes=raw.into_bytes();
    let writer=std::thread::spawn(move||stdin.write_all(&bytes));
    let output=child.wait_with_output()?;
    writer.join().map_err(|_|fail("writer thread failed"))??;
    if !output.status.success(){return Err(fail(format!("Haskell exited {}",output.status)).into());}
    let text=String::from_utf8(output.stdout)?;
    let mut rank=BTreeMap::<(usize,String),usize>::new();
    let mut seen=BTreeSet::new();
    let mut hits=BTreeMap::<String,(usize,usize,usize)>::new();
    for line in text.lines(){
        let parts:Vec<_>=line.split('\t').collect();
        if parts.len()!=7 {return Err(fail("invalid output column count").into());}
        let i:usize=parts[0].parse()?;let method=parts[1];let r:usize=parts[2].parse()?;
        let t=parts[3];let score:i64=parts[4].parse()?;let source:usize=parts[5].parse()?;let cue=parts[6];
        if i<2 || i>docs.len() || source<1 || source>=i || score<0 ||
            !matches!(method,"graph"|"frequency") || !docs[source-1].contains(t) ||
            docs[i-1].contains(t) || !(1..=8).contains(&r) {
            return Err(fail(format!("invalid prediction at step {}",i)).into());
        }
        if method=="graph" && (!docs[i-1].contains(cue)||!docs[source-1].contains(cue)){
            return Err(fail("unsupported graph witness").into());
        }
        if method=="frequency" && cue!="-" {return Err(fail("invalid baseline witness").into());}
        let old=rank.entry((i,method.to_string())).or_default();
        if r!=*old+1 || !seen.insert((i,method.to_string(),t.to_string())) {return Err(fail("rank or duplicate error").into());}
        *old=r;
        if i<docs.len(){
            let entry=hits.entry(method.to_string()).or_default();
            entry.0+=1; entry.1+=usize::from(docs[i].contains(t));
        }
    }
    for i in 2..docs.len(){
        for method in ["graph","frequency"] {
            if rank.contains_key(&(i,method.to_string())){
                let got=seen.iter().any(|(s,m,t)|*s==i && m==method && docs[i].contains(t));
                if got {hits.entry(method.to_string()).or_default().2+=1;}
            }
        }
    }
    if text.is_empty() && docs.len()>2 {return Err(fail("empty output").into());}
    let path=Path::new(&args[3]);
    if let Some(p)=path.parent(){if !p.as_os_str().is_empty(){fs::create_dir_all(p)?;}}
    let tmp=path.with_extension("tmp");
    fs::write(&tmp,text)?;fs::rename(tmp,path)?;
    let mut report=format!("# Logic Hybrid Engine v2.0 — native run\n\n- Input rows: {}\n- Prefix-only predictions; provenance and ranks validated by Rust.\n- Exact lexical recurrence, not semantic intervention accuracy.\n\n| Method | Correct candidate terms | Total candidate terms | Steps with >=1 hit |\n|---|---:|---:|---:|\n",docs.len());
    for (name,(total,correct,steps)) in hits {report.push_str(&format!("| {} | {} | {} | {} |\n",name,correct,total,steps));}
    let md=path.with_file_name("native_report.md");fs::write(&md,report)?;
    println!("Saved {} and {}",path.display(),md.display());Ok(())
}
