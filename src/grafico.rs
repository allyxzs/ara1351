
// Deterministic SVG chart: minutes per act (demo data).
use crate::nucleo::Script;
pub fn chart_svg(s: &Script) -> String {
    let max = s.acts.iter().map(|a| a.minutes).fold(1.0f64, f64::max);
    let h = 90 + s.acts.len() * 54;
    let mut out = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 760 {}\" role=\"img\" aria-label=\"Minutes per act\">\n<rect width=\"760\" height=\"{}\" fill=\"#1a0a12\"/>\n<text x=\"36\" y=\"48\" font-family=\"sans-serif\" font-size=\"26\" font-weight=\"700\" fill=\"#ffffff\">ARA 1351 · minutes per act</text>\n", h, h);
    for (i, a) in s.acts.iter().enumerate() {
        let y = 76 + i * 54;
        let w = (a.minutes / max * 400.0).round();
        out.push_str(&format!("<text x=\"36\" y=\"{}\" font-family=\"sans-serif\" font-size=\"17\" fill=\"#f5d0e0\">{}</text>\n<rect x=\"270\" y=\"{}\" width=\"{}\" height=\"26\" rx=\"13\" fill=\"#f472b6\"/>\n<text x=\"{}\" y=\"{}\" font-family=\"sans-serif\" font-size=\"17\" font-weight=\"700\" fill=\"#fbbf24\">{} min</text>\n",
            y + 20, a.name, y, w, 284.0 + w, y + 20, a.minutes));
    }
    out.push_str("</svg>\n");
    out
}
