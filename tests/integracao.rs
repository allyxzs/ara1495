use ara1495::grafico::chart_svg;
use ara1495::json::parse_modules;
use ara1495::nucleo::{demo_modules, orbit, plan, power_state, readiness_level, summary_json, Module};
use ara1495::web::PAGE;

#[test]
fn demo_totals() {
    let s = plan(&demo_modules()).unwrap();
    assert_eq!(s.count, 6);
    assert_eq!(s.docked_count, 2);
    assert_eq!(s.total_mass_kg, 41300.0);
    assert_eq!(s.docked_mass_kg, 15800.0);
    assert_eq!(s.planned_mass_kg, 25500.0);
    assert_eq!(s.readiness_pct, 38.3);
    assert_eq!(s.readiness, "assembling");
    assert_eq!(s.heaviest, "I-HAB");
}

#[test]
fn demo_power_and_crew() {
    let s = plan(&demo_modules()).unwrap();
    assert_eq!(s.power_gen_kw, 58.0);
    assert_eq!(s.power_use_kw, 42.0);
    assert_eq!(s.power_margin_kw, 16.0);
    assert_eq!(s.power_margin_pct, 38.1);
    assert_eq!(s.power_state, "robust");
    assert_eq!(s.crew_docked, 2);
    assert_eq!(s.crew_total, 8);
    assert_eq!(s.warnings, vec!["nominal"]);
}

#[test]
fn timeline_and_next() {
    let s = plan(&demo_modules()).unwrap();
    assert_eq!(s.timeline.len(), 6);
    assert_eq!(s.timeline[0].year, 2027);
    assert_eq!(s.timeline[5].cumulative_pct, 100.0);
    assert_eq!(s.timeline[5].cumulative_mass_kg, s.total_mass_kg);
    // Earliest planned by year, ties broken by name.
    assert_eq!(s.next_module, "I-HAB");
    assert_eq!(s.next_year, 2028);
    for w in s.timeline.windows(2) {
        assert!(w[1].cumulative_mass_kg >= w[0].cumulative_mass_kg);
    }
}

#[test]
fn levels_and_states() {
    assert_eq!(readiness_level(100.0), "complete");
    assert_eq!(readiness_level(75.0), "near_complete");
    assert_eq!(readiness_level(38.3), "assembling");
    assert_eq!(readiness_level(10.0), "early");
    assert_eq!(power_state(16.0, 38.1), "robust");
    assert_eq!(power_state(2.0, 5.0), "tight");
    assert_eq!(power_state(-1.0, -10.0), "deficit");
}

#[test]
fn orbit_description() {
    let o = orbit();
    assert_eq!(o.kind, "NRHO");
    assert_eq!(o.period_days, 6.5);
    assert!(o.apolune_km > o.perilune_km);
}

#[test]
fn warnings_for_deficit_and_no_crew() {
    let mods = vec![Module {
        name: "Solo".into(), mass_kg: 1000.0, power_gen_kw: 1.0,
        power_use_kw: 9.0, crew: 0, year: 2028, docked: false,
    }];
    let s = plan(&mods).unwrap();
    assert_eq!(s.power_state, "deficit");
    assert!(s.warnings.contains(&"power_deficit"));
    assert!(s.warnings.contains(&"no_crew_capacity"));
    assert!(s.warnings.contains(&"early_assembly"));
    assert!(s.warnings.contains(&"single_heavy_module"));
}

#[test]
fn errors() {
    assert!(plan(&[]).is_err());
    let bad_mass = vec![Module {
        name: "x".into(), mass_kg: 0.0, power_gen_kw: 0.0,
        power_use_kw: 0.0, crew: 0, year: 2028, docked: false,
    }];
    assert!(plan(&bad_mass).is_err());
    let dup = vec![
        Module { name: "HALO".into(), mass_kg: 1.0, power_gen_kw: 0.0, power_use_kw: 0.0, crew: 0, year: 2028, docked: false },
        Module { name: "halo".into(), mass_kg: 1.0, power_gen_kw: 0.0, power_use_kw: 0.0, crew: 0, year: 2029, docked: false },
    ];
    assert!(plan(&dup).is_err());
    assert!(parse_modules("{}").is_err());
    assert!(parse_modules("{\"modules\":[{\"name\":\"x\"}]}").is_err());
}

#[test]
fn parse_example_and_json() {
    let raw = std::fs::read_to_string("exemplo/modulos.json").unwrap();
    let modules = parse_modules(&raw).unwrap();
    assert_eq!(modules.len(), 6);
    assert!(modules[0].docked);
    assert!(!modules[2].docked);
    let s = plan(&modules).unwrap();
    let j = summary_json(&s);
    assert!(j.contains("\"agent\":\"ara1495\""));
    assert!(j.contains("\"total_mass_kg\":41300"));
    assert!(j.contains("\"kind\":\"NRHO\""));
    assert!(j.contains("\"next_module\":\"I-HAB\""));
}

#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(&demo_modules()), chart_svg(&demo_modules()));
    let svg = chart_svg(&demo_modules());
    assert!(svg.contains("I-HAB"));
    assert!(svg.contains("#cbd5e1"));
}

#[test]
fn trilingual_page() {
    for needle in ["en:{", "pt:{", "es:{", "localStorage", "ara1495-lang",
                   "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
                   "#cbd5e1"] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    // Every i18n key must exist in all three dictionaries.
    for key in ["title", "subtitle", "loop", "loop_hint", "readiness",
                "total_mass", "docked_mass", "power_margin", "crew", "orbit",
                "period", "perilune", "apolune", "timeline", "try", "tryhint",
                "analyze", "limits", "docked", "planned", "year", "mass",
                "power_gen", "power_use", "next", "heaviest", "early",
                "assembling", "near_complete", "complete", "robust", "tight",
                "deficit", "power_deficit", "low_power_margin",
                "no_crew_capacity", "early_assembly", "single_heavy_module",
                "nominal", "ok", "err", "selected", "cumulative", "orbit_note"] {
        let n = PAGE.matches(&format!("{{{key}:\"")).count()
            + PAGE.matches(&format!(",{key}:\"")).count();
        assert_eq!(n, 3, "key {key} appears {n} times, expected 3");
    }
}

#[test]
fn readmes_trilingual() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.md", "README.pt-BR.md", "README.es.md",
                     "assets/demo.gif", "assets/print.png", "assets/grafico.svg",
                     "14950"] {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
}
