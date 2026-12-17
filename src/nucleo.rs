//! ARA 1147 core: per-tooth oral-health diary (FDI numbers, intensity 0-10).
use std::collections::BTreeMap;
#[derive(Debug,Clone)]
pub struct Entry{pub date:String,pub tooth:u32,pub symptom:String,pub intensity:i32}
#[derive(Debug,Clone)]
pub struct ToothSummary{pub tooth:u32,pub entries:usize,pub first:i32,pub latest:i32,pub max:i32,pub trend:String}
pub fn valid_fdi(t:u32)->bool{ matches!(t,11..=18|21..=28|31..=38|41..=48) }
pub fn summarize(entries:&[Entry])->Result<(Vec<ToothSummary>,Vec<String>),String>{
    if entries.is_empty(){ return Err("entries must be non-empty".into()); }
    let mut sorted=entries.to_vec(); sorted.sort_by(|x,y| x.date.cmp(&y.date));
    let mut by:BTreeMap<u32,Vec<&Entry>>=BTreeMap::new();
    for e in &sorted{
        if !valid_fdi(e.tooth){ return Err(format!("invalid FDI tooth: {}",e.tooth)); }
        if !(0..=10).contains(&e.intensity){ return Err(format!("intensity out of 0-10: {}",e.intensity)); }
        by.entry(e.tooth).or_default().push(e);
    }
    let mut teeth=Vec::new(); let mut recs=Vec::new();
    let urgent=sorted.iter().any(|e| e.intensity>=7 || ["swelling","fever","trauma","inchaco","febre","hinchazon"].iter().any(|w| e.symptom.to_lowercase().contains(w)));
    if urgent{ recs.push("see_dentist_promptly".to_string()); }
    for (tooth,es) in &by{
        let first=es.first().unwrap().intensity; let latest=es.last().unwrap().intensity;
        let max=es.iter().map(|e|e.intensity).max().unwrap();
        let trend=if latest-first>=2{"worsening"}else if first-latest>=2{"improving"}else{"stable"}.to_string();
        if latest-first>=3 || max>=7{ recs.push(format!("tooth_{}_worsening",tooth)); }
        teeth.push(ToothSummary{tooth:*tooth,entries:es.len(),first,latest,max,trend});
    }
    recs.push("keep_diary".to_string());
    Ok((teeth,recs))
}
pub fn demo_entries()->Vec<Entry>{ vec![
        Entry{date:"2026-12-10".into(),tooth:36,symptom:"sensitivity".into(),intensity:4},
        Entry{date:"2026-12-12".into(),tooth:36,symptom:"sensitivity".into(),intensity:5},
        Entry{date:"2026-12-14".into(),tooth:36,symptom:"pain".into(),intensity:6},
        Entry{date:"2026-12-11".into(),tooth:11,symptom:"bleeding".into(),intensity:2},
        Entry{date:"2026-12-15".into(),tooth:11,symptom:"bleeding".into(),intensity:1},
        Entry{date:"2026-12-13".into(),tooth:46,symptom:"sensitivity".into(),intensity:3},
        Entry{date:"2026-12-16".into(),tooth:46,symptom:"sensitivity".into(),intensity:2},
        Entry{date:"2026-12-17".into(),tooth:36,symptom:"pain".into(),intensity:7}
] }
fn esc(s:&str)->String{ s.replace('\\',"\\\\").replace('"',"\\\"") }
pub fn analyze_json(entries:&[Entry])->Result<String,String>{
    let (teeth,recs)=summarize(entries)?;
    let max_i=entries.iter().map(|e|e.intensity).max().unwrap_or(0);
    let worsening=teeth.iter().filter(|t|t.trend=="worsening").count();
    let tj:Vec<String>=teeth.iter().map(|t| format!("{{\"tooth\":{},\"entries\":{},\"first\":{},\"latest\":{},\"max\":{},\"trend\":\"{}\"}}",t.tooth,t.entries,t.first,t.latest,t.max,t.trend)).collect();
    let rj:Vec<String>=recs.iter().map(|r| format!("\"{}\"",esc(r))).collect();
    Ok(format!("{{\"teeth\":[{}],\"summary\":{{\"stat1\":{},\"stat2\":{},\"stat3\":{},\"stat4\":{},\"entries\":{},\"teethTracked\":{},\"maxIntensity\":{},\"worsening\":{},\"recommendations\":[{}],\"disclaimer\":\"Not medical advice. Pain >=7, swelling, fever, trauma or bleeding that does not stop: see a dentist promptly.\"}}}}",
        tj.join(","),entries.len(),teeth.len(),max_i,worsening,entries.len(),teeth.len(),max_i,worsening,rj.join(",")))
}
/// Minimal extractor for the documented entry format (fixed keys).
pub fn parse_entries(text:&str)->Result<Vec<Entry>,String>{
    fn nums(text:&str,key:&str)->Vec<i64>{
        let pat=format!("\"{}\"",key); let mut out=Vec::new(); let mut rest=text;
        while let Some(i)=rest.find(&pat){ rest=&rest[i+pat.len()..];
            let s: String=rest.chars().skip_while(|c| *c==':'||c.is_whitespace()).take_while(|c| c.is_ascii_digit()||*c=='-').collect();
            if let Ok(n)=s.parse(){ out.push(n); } }
        out }
    fn strs(text:&str,key:&str)->Vec<String>{
        let pat=format!("\"{}\"",key); let mut out=Vec::new(); let mut rest=text;
        while let Some(i)=rest.find(&pat){ rest=&rest[i+pat.len()..];
            if let Some(q)=rest.find('"'){ let after=&rest[q+1..];
                if let Some(e)=after.find('"'){ out.push(after[..e].to_string()); rest=&after[e+1..]; continue; } }
            break; }
        out }
    let dates=strs(text,"date"); let teeth=nums(text,"tooth");
    let symptoms=strs(text,"symptom"); let ints=nums(text,"intensity");
    let n=teeth.len();
    if n==0 || dates.len()!=n || symptoms.len()!=n || ints.len()!=n{
        return Err("each entry needs date, tooth, symptom and intensity".into()); }
    Ok((0..n).map(|i| Entry{date:dates[i].clone(),tooth:teeth[i] as u32,symptom:symptoms[i].clone(),intensity:ints[i] as i32}).collect())
}
pub fn grafico()->String{
    let (teeth,_)=summarize(&demo_entries()).unwrap();
    let mut bars=String::new();
    for (i,t) in teeth.iter().enumerate(){
        let h=t.max*22; let x=70+i*200; let y=290-h;
        let color=if t.max>=7{"#f472b6"}else{"#a78bfa"};
        bars+=&format!("<rect x=\"{}\" y=\"{}\" width=\"120\" height=\"{}\" rx=\"12\" fill=\"{}\"/><text x=\"{}\" y=\"{}\" text-anchor=\"middle\" font-size=\"16\" fill=\"#efeaff\">{}/10</text><text x=\"{}\" y=\"316\" text-anchor=\"middle\" font-size=\"14\" fill=\"#b7a8d9\">tooth {}</text>",x,y,h,color,x+60,y-8,t.max,x+60,t.tooth);
    }
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"760\" height=\"350\" viewBox=\"0 0 760 350\"><rect width=\"760\" height=\"350\" rx=\"18\" fill=\"#17102e\"/><text x=\"32\" y=\"42\" font-family=\"sans-serif\" font-size=\"21\" font-weight=\"bold\" fill=\"#efeaff\">ARA 1147 · Max intensity per tooth (demo diary)</text><line x1=\"40\" y1=\"290\" x2=\"720\" y2=\"290\" stroke=\"#3b2d63\"/>{}</svg>\n",bars)
}
