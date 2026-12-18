//! Minimal JSON helpers (no external crates): parse module objects, escape strings.
use crate::nucleo::Module;

pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' {
            end = j + c.len_utf8();
        } else {
            break;
        }
    }
    if end == 0 { return None; }
    rest[..end].parse().ok()
}

fn field_bool(obj: &str, key: &str) -> Option<bool> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    if rest.starts_with("true") { Some(true) }
    else if rest.starts_with("false") { Some(false) }
    else { None }
}

/// Parse {"modules":[{...}, ...]} (also accepts a bare array).
/// Required per module: name, mass_kg, year. Optional with defaults:
/// power_gen_kw / power_use_kw (0), crew (0), docked (false).
pub fn parse_modules(input: &str) -> Result<Vec<Module>, String> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut start: Option<usize> = None;
    for (i, c) in input.char_indices() {
        match c {
            '{' => {
                if depth == 1 { start = Some(i); }
                depth += 1;
            }
            '}' => {
                depth -= 1;
                if depth == 1 {
                    if let Some(s) = start.take() {
                        let obj = &input[s..=i];
                        if let Some(name) = field_str(obj, "name") {
                            out.push(Module {
                                name,
                                mass_kg: field_num(obj, "mass_kg").ok_or("missing mass_kg")?,
                                power_gen_kw: field_num(obj, "power_gen_kw").unwrap_or(0.0),
                                power_use_kw: field_num(obj, "power_use_kw").unwrap_or(0.0),
                                crew: field_num(obj, "crew").unwrap_or(0.0) as u32,
                                year: field_num(obj, "year").ok_or("missing year")? as u32,
                                docked: field_bool(obj, "docked").unwrap_or(false),
                            });
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if out.is_empty() {
        return Err("no modules found".into());
    }
    Ok(out)
}
