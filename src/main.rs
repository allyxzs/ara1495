use ara1495::grafico::chart_svg;
use ara1495::json::parse_modules;
use ara1495::nucleo::{demo_modules, orbit, plan, summary_json, Summary};
use ara1495::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(s: &Summary, lang: &str) {
    let (title, labels) = match lang {
        "pt" => ("ARA 1495 — Planejador da Gateway Lunar (demo, 2026-12-18)",
                 ("massa total", "acoplada", "prontidão", "potência", "margem", "tripulação", "próximo", "órbita")),
        "es" => ("ARA 1495 — Planificador de la Gateway Lunar (demo, 2026-12-18)",
                 ("masa total", "acoplada", "preparación", "potencia", "margen", "tripulación", "siguiente", "órbita")),
        _ => ("ARA 1495 — Lunar Gateway Planner (demo, 2026-12-18)",
              ("total mass", "docked", "readiness", "power", "margin", "crew", "next", "orbit")),
    };
    println!("{}", title);
    for t in &s.timeline {
        println!("- {} {:<10} {:>7.0} kg  cumulative {:>7.0} kg ({:>5.1}%) {}",
            t.year, t.name, t.mass_kg, t.cumulative_mass_kg, t.cumulative_pct,
            if t.docked { "[docked]" } else { "[planned]" });
    }
    let o = orbit();
    println!("{} {:.0} kg · {} {:.0} kg ({}/{}) · {} {:.1}% ({})",
        labels.0, s.total_mass_kg, labels.1, s.docked_mass_kg,
        s.docked_count, s.count, labels.2, s.readiness_pct, s.readiness);
    println!("{} {:.1} kW gen / {:.1} kW used · {} {:+.1} kW ({:+.1}%, {}) · {} {}/{} · {} {} ({})",
        labels.3, s.power_gen_kw, s.power_use_kw, labels.4, s.power_margin_kw,
        s.power_margin_pct, s.power_state, labels.5, s.crew_docked, s.crew_total,
        labels.6, if s.next_module.is_empty() { "-" } else { &s.next_module }, s.next_year);
    println!("{} {} period {:.1} d · perilune {:.0} km · apolune {:.0} km · warnings: {}",
        labels.7, o.kind, o.period_days, o.perilune_km, o.apolune_km, s.warnings.join(", "));
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, ctype, body.len(), body);
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:14950").expect("bind 127.0.0.1:14950");
    println!("ARA 1495 Lunar Gateway Planner at http://127.0.0.1:14950");
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 { break; }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos].lines()
                    .find_map(|l| l.to_lowercase().strip_prefix("content-length:")
                        .and_then(|v| v.trim().parse().ok()))
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want { break; }
            }
            if raw.len() > 1_000_000 { break; }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(&mut stream, "200 OK", "application/json",
                "{\"ok\":true,\"agente\":\"ara1495\",\"porta\":14950}");
        } else if first.starts_with("GET /api/demo") {
            let s = plan(&demo_modules()).unwrap();
            respond(&mut stream, "200 OK", "application/json", &summary_json(&s));
        } else if first.starts_with("POST /api/plan") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_modules(body).and_then(|m| plan(&m)) {
                Ok(s) => respond(&mut stream, "200 OK", "application/json", &summary_json(&s)),
                Err(e) => respond(&mut stream, "400 Bad Request", "application/json",
                    &format!("{{\"error\":\"{}\"}}", e)),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}");
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args.windows(2).find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str()).unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1495 1.0.0"),
        "demo" => show(&plan(&demo_modules()).unwrap(), lang),
        "plan" | "planejar" | "planificar" => {
            let path = args.get(1).expect("usage: ara1495 plan exemplo/modulos.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            let modules = parse_modules(&raw).expect("parse modules");
            show(&plan(&modules).expect("plan"), lang);
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg(&demo_modules())).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | plan <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
}
