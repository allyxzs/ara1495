use crate::nucleo::{orbit, plan, Module};

/// Mass bars per module along the assembly timeline (silver = docked,
/// slate outline = planned), plus cumulative-mass dots. Deterministic.
pub fn chart_svg(modules: &[Module]) -> String {
    let s = plan(modules).expect("demo modules are valid");
    let o = orbit();
    let max_mass = s.timeline.iter().map(|t| t.mass_kg).fold(1.0f64, f64::max);
    let mut out = String::new();
    out.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 920 520\" role=\"img\" aria-label=\"Gateway module mass by assembly timeline\">\n");
    out.push_str("<rect width=\"920\" height=\"520\" fill=\"#070b14\"/>");
    out.push_str("<ellipse cx=\"760\" cy=\"96\" rx=\"118\" ry=\"44\" fill=\"none\" stroke=\"#cbd5e1\" stroke-width=\"2\" stroke-dasharray=\"6 5\" opacity=\"0.8\"/>");
    out.push_str("<circle cx=\"760\" cy=\"96\" r=\"26\" fill=\"#1e293b\" stroke=\"#cbd5e1\" stroke-width=\"2\"/>");
    out.push_str("<text x=\"760\" y=\"102\" text-anchor=\"middle\" font-family=\"monospace\" font-size=\"13\" fill=\"#cbd5e1\">MOON</text>");
    out.push_str("<circle cx=\"878\" cy=\"96\" r=\"9\" fill=\"#38bdf8\"/>");
    out.push_str(&format!(
        "<text x=\"40\" y=\"46\" font-family=\"monospace\" font-size=\"23\" font-weight=\"700\" fill=\"#f1f5f9\">ARA 1495 — Gateway mass by module (kg)</text>\
         <text x=\"40\" y=\"74\" font-family=\"monospace\" font-size=\"15\" fill=\"#cbd5e1\">total {:.0} kg · docked {:.0} kg · readiness {:.1}% · {} period {:.1} d</text>\n",
        s.total_mass_kg, s.docked_mass_kg, s.readiness_pct, o.kind, o.period_days));
    for (i, t) in s.timeline.iter().enumerate() {
        let y = 108 + i * 62;
        let w = t.mass_kg / max_mass * 430.0;
        let (fill, stroke) = if t.docked { ("#cbd5e1", "#e2e8f0") } else { ("#334155", "#94a3b8") };
        out.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-family=\"monospace\" font-size=\"16\" fill=\"#e2e8f0\">{} {}</text>",
            y + 23, t.year, t.name));
        out.push_str(&format!(
            "<rect x=\"220\" y=\"{}\" width=\"{:.1}\" height=\"34\" rx=\"10\" fill=\"{}\" stroke=\"{}\" stroke-width=\"2\"/>",
            y, w, fill, stroke));
        out.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{}\" font-family=\"monospace\" font-size=\"15\" font-weight=\"700\" fill=\"#f8fafc\">{:.0} kg · cum {:.1}%</text>\n",
            232.0 + w, y + 23, t.mass_kg, t.cumulative_pct));
    }
    out.push_str(&format!(
        "<text x=\"40\" y=\"500\" font-family=\"monospace\" font-size=\"14\" fill=\"#94a3b8\">power {:.1} kW generated · {:.1} kW used · margin {:+.1} kW ({:+.1}%) · crew {}/{}</text>\n",
        s.power_gen_kw, s.power_use_kw, s.power_margin_kw, s.power_margin_pct,
        s.crew_docked, s.crew_total));
    out.push_str("</svg>\n");
    out
}
