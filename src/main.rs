use std::io::{Read,Write};
use std::net::TcpListener;
use ara1147::nucleo::*;
use ara1147::web::pagina;
const PORT:u16=11470;
fn demo_text(){
    let entries=demo_entries(); let (teeth,recs)=summarize(&entries).unwrap();
    let max_i=entries.iter().map(|e|e.intensity).max().unwrap();
    println!("ARA 1147 Oral Health Diary — demo (fictional diary, 2026-12-17)");
    println!("Entries: {} · Teeth tracked: {} · Max intensity: {}/10",entries.len(),teeth.len(),max_i);
    for t in teeth.iter().filter(|t|t.trend=="worsening"){
        println!("Worsening: tooth {} ({} -> {})",t.tooth,t.first,t.latest); }
    println!("Recommendations: {}",recs.join(", "));
    println!("Not medical advice. Pain >=7, swelling, fever, trauma or bleeding that does not stop: see a dentist promptly.");
}
fn respond(stream:&mut std::net::TcpStream,code:&str,ctype:&str,body:&str){
    let _=write!(stream,"HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",code,ctype,body.len(),body);
}
fn serve(){
    let listener=TcpListener::bind(("127.0.0.1",PORT)).expect("bind");
    println!("ARA 1147 at http://127.0.0.1:{}",PORT);
    for stream in listener.incoming(){
        let mut stream=match stream{Ok(s)=>s,Err(_)=>continue};
        let mut buf=vec![0u8;65536]; let n=stream.read(&mut buf).unwrap_or(0);
        let req=String::from_utf8_lossy(&buf[..n]).to_string();
        let mut parts=req.splitn(2,"\r\n\r\n"); let head=parts.next().unwrap_or(""); let body=parts.next().unwrap_or("");
        let line=head.lines().next().unwrap_or("");
        if line.starts_with("GET / "){ respond(&mut stream,"200 OK","text/html; charset=utf-8",pagina()); }
        else if line.starts_with("GET /api/health"){ respond(&mut stream,"200 OK","application/json","{\"ok\":true,\"agente\":\"ara1147\",\"porta\":11470}"); }
        else if line.starts_with("GET /api/demo"){ respond(&mut stream,"200 OK","application/json",&analyze_json(&demo_entries()).unwrap()); }
        else if line.starts_with("POST /api/analyze"){
            match parse_entries(body).and_then(|e| analyze_json(&e)){
                Ok(j)=>respond(&mut stream,"200 OK","application/json",&j),
                Err(e)=>respond(&mut stream,"400 Bad Request","application/json",&format!("{{\"ok\":false,\"error\":\"{}\"}}",e.replace('"',"'"))),
            }
        } else { respond(&mut stream,"404 Not Found","application/json","{\"ok\":false,\"error\":\"not found\"}"); }
    }
}
fn main(){
    let args:Vec<String>=std::env::args().skip(1).collect();
    match args.first().map(|s|s.as_str()){
        Some("--version")|Some("version")=>println!("ara1147 1.0.0"),
        Some("demo")=>demo_text(),
        Some("analyze")=>{
            let text=std::fs::read_to_string(&args[1]).expect("read example");
            match parse_entries(&text).and_then(|e| analyze_json(&e)){
                Ok(j)=>println!("{}",j), Err(e)=>{ eprintln!("error: {}",e); std::process::exit(2); } } }
        Some("grafico")=>{
            let svg=grafico();
            if args.len()>1{ std::fs::write(&args[1],svg).expect("write svg"); } else { print!("{}",svg); } }
        Some("serve")=>serve(),
        _=>{ println!("Usage: ara1147 demo|analyze <file.json>|grafico [out.svg]|serve|--version"); }
    }
}
