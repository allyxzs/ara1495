//! Core of ARA 1495 Lunar Gateway Planner.
//!
//! A local planning organizer for lunar Gateway station modules: total and
//! docked mass, generated/used power and its margin, assembly readiness by
//! docked mass, crew capacity, an assembly timeline with cumulative mass,
//! and a descriptive summary of the near-rectilinear halo orbit (NRHO).
//! This is bookkeeping over numbers you provide -- it is NOT flight
//! dynamics, not an ephemeris and not an official mission design tool.

#[derive(Debug, Clone, PartialEq)]
pub struct Module {
    pub name: String,
    pub mass_kg: f64,
    pub power_gen_kw: f64,
    pub power_use_kw: f64,
    pub crew: u32,
    pub year: u32,
    pub docked: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TimelineStep {
    pub name: String,
    pub year: u32,
    pub docked: bool,
    pub mass_kg: f64,
    pub cumulative_mass_kg: f64,
    pub cumulative_pct: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Orbit {
    pub kind: &'static str,
    pub period_days: f64,
    pub perilune_km: f64,
    pub apolune_km: f64,
    pub note: &'static str,
}

/// Descriptive NRHO summary (rounded public reference values, for planning
/// context only -- never use for navigation or trajectory design).
pub fn orbit() -> Orbit {
    Orbit {
        kind: "NRHO",
        period_days: 6.5,
        perilune_km: 3000.0,
        apolune_km: 70000.0,
        note: "near-rectilinear halo orbit around the Moon; long period, polar access, modest station-keeping",
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Summary {
    pub count: usize,
    pub docked_count: usize,
    pub total_mass_kg: f64,
    pub docked_mass_kg: f64,
    pub planned_mass_kg: f64,
    pub readiness_pct: f64,
    pub readiness: &'static str, // early|assembling|near_complete|complete
    pub power_gen_kw: f64,
    pub power_use_kw: f64,
    pub power_margin_kw: f64,
    pub power_margin_pct: f64,
    pub power_state: &'static str, // robust|tight|deficit
    pub crew_docked: u32,
    pub crew_total: u32,
    pub heaviest: String,
    pub next_module: String,
    pub next_year: u32,
    pub warnings: Vec<&'static str>,
    pub timeline: Vec<TimelineStep>,
    pub modules: Vec<Module>,
}

fn round1(v: f64) -> f64 { (v * 10.0).round() / 10.0 }
fn round2(v: f64) -> f64 { (v * 100.0).round() / 100.0 }

pub fn readiness_level(pct: f64) -> &'static str {
    if pct >= 99.95 { "complete" }
    else if pct >= 70.0 { "near_complete" }
    else if pct >= 30.0 { "assembling" }
    else { "early" }
}

pub fn power_state(margin_kw: f64, margin_pct: f64) -> &'static str {
    if margin_kw < 0.0 { "deficit" }
    else if margin_pct >= 20.0 { "robust" }
    else { "tight" }
}

pub fn plan(modules: &[Module]) -> Result<Summary, String> {
    if modules.is_empty() {
        return Err("no modules".into());
    }
    let mut names: Vec<String> = Vec::new();
    for m in modules {
        if m.name.trim().is_empty() {
            return Err("module without name".into());
        }
        if names.iter().any(|n| n.eq_ignore_ascii_case(&m.name)) {
            return Err(format!("duplicate module {}", m.name));
        }
        names.push(m.name.clone());
        if !(m.mass_kg > 0.0 && m.mass_kg <= 200_000.0) {
            return Err(format!("mass_kg out of range in {}", m.name));
        }
        if !(0.0..=500.0).contains(&m.power_gen_kw) || !(0.0..=500.0).contains(&m.power_use_kw) {
            return Err(format!("power out of range in {}", m.name));
        }
        if m.crew > 20 {
            return Err(format!("crew out of range in {}", m.name));
        }
        if !(2020..=2060).contains(&m.year) {
            return Err(format!("year out of range in {}", m.name));
        }
    }

    let total_mass: f64 = modules.iter().map(|m| m.mass_kg).sum();
    let docked_mass: f64 = modules.iter().filter(|m| m.docked).map(|m| m.mass_kg).sum();
    let gen: f64 = modules.iter().map(|m| m.power_gen_kw).sum();
    let used: f64 = modules.iter().map(|m| m.power_use_kw).sum();
    let margin = gen - used;
    let margin_pct = if used > 0.0 { margin / used * 100.0 } else { 0.0 };
    let readiness_pct = docked_mass / total_mass * 100.0;

    let mut timeline_sorted: Vec<Module> = modules.to_vec();
    timeline_sorted.sort_by(|a, b| a.year.cmp(&b.year).then(a.name.cmp(&b.name)));
    let mut cumulative = 0.0;
    let timeline: Vec<TimelineStep> = timeline_sorted.iter().map(|m| {
        cumulative += m.mass_kg;
        TimelineStep {
            name: m.name.clone(),
            year: m.year,
            docked: m.docked,
            mass_kg: round1(m.mass_kg),
            cumulative_mass_kg: round1(cumulative),
            cumulative_pct: round1(cumulative / total_mass * 100.0),
        }
    }).collect();

    let heaviest = modules.iter()
        .max_by(|a, b| a.mass_kg.partial_cmp(&b.mass_kg).unwrap())
        .map(|m| m.name.clone()).unwrap_or_default();
    let next = timeline_sorted.iter().find(|m| !m.docked);
    let (next_module, next_year) = match next {
        Some(m) => (m.name.clone(), m.year),
        None => (String::new(), 0),
    };

    let crew_docked: u32 = modules.iter().filter(|m| m.docked).map(|m| m.crew).sum();
    let crew_total: u32 = modules.iter().map(|m| m.crew).sum();

    let mut warnings = Vec::new();
    if margin < 0.0 { warnings.push("power_deficit"); }
    else if margin_pct < 20.0 { warnings.push("low_power_margin"); }
    if crew_total == 0 { warnings.push("no_crew_capacity"); }
    if readiness_pct < 30.0 { warnings.push("early_assembly"); }
    if modules.iter().any(|m| m.mass_kg / total_mass > 0.5) { warnings.push("single_heavy_module"); }
    if warnings.is_empty() { warnings.push("nominal"); }

    Ok(Summary {
        count: modules.len(),
        docked_count: modules.iter().filter(|m| m.docked).count(),
        total_mass_kg: round1(total_mass),
        docked_mass_kg: round1(docked_mass),
        planned_mass_kg: round1(total_mass - docked_mass),
        readiness_pct: round1(readiness_pct),
        readiness: readiness_level(readiness_pct),
        power_gen_kw: round2(gen),
        power_use_kw: round2(used),
        power_margin_kw: round2(margin),
        power_margin_pct: round1(margin_pct),
        power_state: power_state(margin, margin_pct),
        crew_docked,
        crew_total,
        heaviest,
        next_module,
        next_year,
        warnings,
        timeline,
        modules: modules.to_vec(),
    })
}

/// Deterministic fictional demo (reference date 2026-12-18). Module names
/// evoke real Gateway elements; every number is a rounded planning example,
/// not official mission data.
pub fn demo_modules() -> Vec<Module> {
    let m = |name: &str, mass_kg: f64, power_gen_kw: f64, power_use_kw: f64,
             crew: u32, year: u32, docked: bool| Module {
        name: name.into(), mass_kg, power_gen_kw, power_use_kw, crew, year, docked,
    };
    vec![
        m("PPE", 9000.0, 50.0, 12.0, 0, 2027, true),
        m("HALO", 6800.0, 2.0, 8.0, 2, 2027, true),
        m("I-HAB", 10000.0, 0.0, 10.0, 4, 2028, false),
        m("Logistics", 6500.0, 0.0, 3.0, 0, 2028, false),
        m("ESPRIT", 4000.0, 6.0, 4.0, 0, 2029, false),
        m("Airlock", 5000.0, 0.0, 5.0, 2, 2030, false),
    ]
}

pub fn summary_json(s: &Summary) -> String {
    let esc = crate::json::escape;
    let modules: Vec<String> = s.modules.iter().map(|m| format!(
        "{{\"name\":\"{}\",\"mass_kg\":{},\"power_gen_kw\":{},\"power_use_kw\":{},\"crew\":{},\"year\":{},\"docked\":{}}}",
        esc(&m.name), m.mass_kg, m.power_gen_kw, m.power_use_kw, m.crew, m.year, m.docked
    )).collect();
    let timeline: Vec<String> = s.timeline.iter().map(|t| format!(
        "{{\"name\":\"{}\",\"year\":{},\"docked\":{},\"mass_kg\":{},\"cumulative_mass_kg\":{},\"cumulative_pct\":{}}}",
        esc(&t.name), t.year, t.docked, t.mass_kg, t.cumulative_mass_kg, t.cumulative_pct
    )).collect();
    let warnings: Vec<String> = s.warnings.iter().map(|w| format!("\"{}\"", w)).collect();
    let o = orbit();
    format!(
        "{{\"agent\":\"ara1495\",\"date\":\"2026-12-18\",\"count\":{},\"docked_count\":{},\
         \"total_mass_kg\":{},\"docked_mass_kg\":{},\"planned_mass_kg\":{},\
         \"readiness_pct\":{},\"readiness\":\"{}\",\
         \"power_gen_kw\":{},\"power_use_kw\":{},\"power_margin_kw\":{},\"power_margin_pct\":{},\"power_state\":\"{}\",\
         \"crew_docked\":{},\"crew_total\":{},\"heaviest\":\"{}\",\"next_module\":\"{}\",\"next_year\":{},\
         \"warnings\":[{}],\"orbit\":{{\"kind\":\"{}\",\"period_days\":{},\"perilune_km\":{},\"apolune_km\":{},\"note\":\"{}\"}},\
         \"timeline\":[{}],\"modules\":[{}]}}",
        s.count, s.docked_count, s.total_mass_kg, s.docked_mass_kg, s.planned_mass_kg,
        s.readiness_pct, s.readiness, s.power_gen_kw, s.power_use_kw, s.power_margin_kw,
        s.power_margin_pct, s.power_state, s.crew_docked, s.crew_total,
        esc(&s.heaviest), esc(&s.next_module), s.next_year,
        warnings.join(","), o.kind, o.period_days, o.perilune_km, o.apolune_km, o.note,
        timeline.join(","), modules.join(",")
    )
}
