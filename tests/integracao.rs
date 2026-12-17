
use ara1351::grafico::chart_svg;
use ara1351::json::parse;
use ara1351::nucleo::{analyze, demo_input, summary_json};
use ara1351::web::PAGE;
#[test]
fn demo_totals_and_arc() {
    let s = analyze(&demo_input()).unwrap();
    assert_eq!(s.total_minutes, 45.0);
    assert_eq!(s.acts.len(), 4);
    assert_eq!(s.step_count, 13);
    assert!((s.arc_score - 99.7).abs() < 0.05, "arc {}", s.arc_score);
    assert!(s.warnings.is_empty());
}
#[test]
fn warnings_fire() {
    let j = parse(r#"{"title":"X","acts":[{"name":"Only","minutes":30,"mood":"calm","steps":["a"]}]}"#).unwrap();
    let s = analyze(&j).unwrap();
    assert!(s.warnings.contains(&"long_act".to_string()));
    assert!(s.warnings.contains(&"no_climax".to_string()));
    assert!(s.warnings.contains(&"single_mood".to_string()));
}
#[test]
fn rejects_empty_acts() {
    assert!(analyze(&parse(r#"{"acts":[]}"#).unwrap()).is_err());
    assert!(parse("{oops").is_err());
}
#[test]
fn summary_json_shape() {
    let s = analyze(&demo_input()).unwrap();
    let j = summary_json(&s);
    let parsed = parse(&j).unwrap();
    assert_eq!(parsed.get("metrics").unwrap().get("totalMinutes").unwrap().as_num(), 45.0);
    assert_eq!(parsed.get("items").unwrap().as_arr().len(), 4);
}
#[test]
fn chart_is_deterministic() {
    let s = analyze(&demo_input()).unwrap();
    assert_eq!(chart_svg(&s), chart_svg(&s));
    assert!(chart_svg(&s).contains("Storm Duet"));
}
#[test]
fn page_is_trilingual() {
    for lang in ["en", "pt", "es"] {
        assert!(PAGE.contains(&format!("data-lang=\"{}\"", lang)), "selector {}", lang);
    }
    assert!(PAGE.contains("localStorage.getItem(\"ara1351-lang\") || \"en\""));
    assert!(PAGE.contains("localStorage.setItem(\"ara1351-lang\""));
    assert!(PAGE.contains("<html lang=\"en\">"));
    // every i18n key appears once per dictionary (3x)
    for key in ["\"heroLabel\":", "\"subtitle\":", "\"run\":", "\"m_arcScore\":", "\"w_no_climax\":", "\"footer\":"] {
        assert_eq!(PAGE.matches(key).count(), 3, "key {}", key);
    }
}
#[test]
fn readmes_exist_and_link() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(f).unwrap_or_else(|_| panic!("missing {}", f));
        assert!(text.contains("README.pt-BR.md") && text.contains("README.es.md"), "{}", f);
        assert!(text.contains("assets/demo.gif"), "{}", f);
    }
}
