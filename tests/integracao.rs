use ara1147::nucleo::*;
use ara1147::web::{pagina,I18N_JSON};
#[test] fn fdi_validation(){ assert!(valid_fdi(11)&&valid_fdi(36)&&valid_fdi(48)); assert!(!valid_fdi(19)&&!valid_fdi(50)&&!valid_fdi(0)); }
#[test] fn demo_worsening_tooth_36(){
    let (teeth,recs)=summarize(&demo_entries()).unwrap();
    let t=teeth.iter().find(|t|t.tooth==36).unwrap();
    assert_eq!((t.first,t.latest,t.max),(4,7,7)); assert_eq!(t.trend,"worsening");
    assert!(recs.iter().any(|r|r=="see_dentist_promptly"));
}
#[test] fn improving_tooth(){ let (teeth,_)=summarize(&demo_entries()).unwrap();
    assert_eq!(teeth.iter().find(|t|t.tooth==46).unwrap().trend,"stable"); }
#[test] fn rejects_bad_intensity(){
    let e=vec![Entry{date:"2026-12-17".into(),tooth:11,symptom:"pain".into(),intensity:11}];
    assert!(summarize(&e).is_err()); }
#[test] fn parse_and_json(){
    let text=r#"{"entries":[{"date":"2026-12-17","tooth":36,"symptom":"pain","intensity":7}]}"#;
    let entries=parse_entries(text).unwrap(); assert_eq!(entries.len(),1);
    assert!(analyze_json(&entries).unwrap().contains("\"maxIntensity\":7")); }
#[test] fn grafico_svg(){ assert!(grafico().contains("<svg")); }
#[test] fn trilingual_page_and_dict(){
    let h=pagina();
    for s in ["data-lang=\"en\"","data-lang=\"pt\"","data-lang=\"es\"","localStorage","lang=\"en\""]{ assert!(h.contains(s),"{s}"); }
    // same key set: each key appears exactly 3 times in the dictionary JSON
    for k in ["title","subtitle","heroTitle","disclaimer","footer"]{
        assert_eq!(I18N_JSON.matches(&format!("\"{}\":",k)).count(),3,"{k}"); }
}
#[test] fn readmes_exist_and_link(){
    for f in ["README.md","README.pt-BR.md","README.es.md"]{ assert!(std::path::Path::new(f).exists(),"{f}"); }
    let en=std::fs::read_to_string("README.md").unwrap();
    assert!(en.contains("README.pt-BR.md")&&en.contains("README.es.md")&&en.contains("assets/demo.gif"));
}
