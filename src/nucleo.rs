
// Core: dance story/script analysis. Pure and testable.
use crate::json::{esc, Json};
use std::collections::HashSet;
#[derive(Debug, Clone)]
pub struct Act { pub name: String, pub minutes: f64, pub mood: String, pub steps: Vec<String> }
#[derive(Debug, Clone)]
pub struct Script {
    pub title: String, pub style: String, pub acts: Vec<Act>,
    pub total_minutes: f64, pub step_count: usize, pub arc_score: f64,
    pub warnings: Vec<String>,
}
pub fn demo_input() -> Json {
    crate::json::parse(r#"{"title":"Moonlit Rehearsal","style":"ballet","acts":[
      {"name":"Opening at the barre","minutes":8,"mood":"calm","steps":["plié","tendu","port de bras"]},
      {"name":"The Letter","minutes":12,"mood":"tension","steps":["arabesque","pirouette","fall"]},
      {"name":"Storm Duet","minutes":15,"mood":"climax","steps":["lift","fouetté","leap","canon"]},
      {"name":"Dawn Finale","minutes":10,"mood":"joy","steps":["bourrée","bow","ensemble"]}]}"#).unwrap()
}
pub fn analyze(input: &Json) -> Result<Script, String> {
    let acts_json = input.get("acts").map(|a| a.as_arr()).unwrap_or(&[]);
    if acts_json.is_empty() { return Err("input needs a non-empty \"acts\" array".into()); }
    let mut acts = Vec::new();
    for a in acts_json {
        let name = a.get("name").map(|v| v.as_str()).unwrap_or("").trim().to_string();
        let minutes = a.get("minutes").map(|v| v.as_num()).unwrap_or(0.0);
        if name.is_empty() || minutes <= 0.0 { return Err("each act needs name and minutes > 0".into()); }
        let steps: Vec<String> = a.get("steps").map(|v| v.as_arr()).unwrap_or(&[])
            .iter().map(|s| s.as_str().trim().to_string()).filter(|s| !s.is_empty()).collect();
        acts.push(Act { name, minutes,
            mood: a.get("mood").map(|v| v.as_str()).unwrap_or("").trim().to_lowercase(), steps });
    }
    let total: f64 = acts.iter().map(|a| a.minutes).sum();
    let step_count: usize = acts.iter().map(|a| a.steps.len()).sum();
    let moods: HashSet<&str> = acts.iter().map(|a| a.mood.as_str()).filter(|m| !m.is_empty()).collect();
    let unique_steps: HashSet<&str> = acts.iter().flat_map(|a| a.steps.iter().map(|s| s.as_str())).collect();
    let longest = acts.iter().map(|a| a.minutes).fold(0.0f64, f64::max);
    let has_climax = acts.iter().any(|a| a.mood == "climax");
    let mood_part = 25.0 * (moods.len() as f64 / acts.len() as f64).min(1.0);
    let step_part = if step_count > 0 { 35.0 * unique_steps.len() as f64 / step_count as f64 } else { 0.0 };
    let climax_part = if has_climax { 20.0 } else { 0.0 };
    let balance_part = 20.0 * (1.0 - (longest / total - 0.35).abs()).max(0.0);
    let arc = ((mood_part + step_part + climax_part + balance_part) * 10.0).round() / 10.0;
    let mut warnings = Vec::new();
    if acts.iter().any(|a| a.minutes > 20.0) { warnings.push("long_act".into()); }
    if !has_climax { warnings.push("no_climax".into()); }
    if moods.len() <= 1 { warnings.push("single_mood".into()); }
    if total > 90.0 { warnings.push("long_show".into()); }
    Ok(Script {
        title: input.get("title").map(|v| v.as_str()).unwrap_or("Untitled").to_string(),
        style: input.get("style").map(|v| v.as_str()).unwrap_or("").to_string(),
        acts, total_minutes: total, step_count, arc_score: arc.min(100.0), warnings })
}
pub fn summary_json(s: &Script) -> String {
    let items: Vec<String> = s.acts.iter().map(|a| format!(
        "{{\"name\":\"{}\",\"detail\":\"{} · {}\",\"value\":{}}}",
        esc(&a.name), esc(&a.mood), esc(&a.steps.join(", ")), a.minutes)).collect();
    let warns: Vec<String> = s.warnings.iter().map(|w| format!("\"{}\"", w)).collect();
    format!("{{\"title\":\"{}\",\"style\":\"{}\",\"metrics\":{{\"totalMinutes\":{},\"actCount\":{},\"stepCount\":{},\"arcScore\":{}}},\"items\":[{}],\"warnings\":[{}]}}",
        esc(&s.title), esc(&s.style), s.total_minutes, s.acts.len(), s.step_count, s.arc_score,
        items.join(","), warns.join(","))
}
