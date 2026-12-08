//! SigmaOS-alchemy — unit conversion engine.
//!
//! Dimensioned units with prefix scaling (kilo/mega/milli...),
//! temperature offsets, and cooking measures. Inspired by
//! GNU units and GNU datamash conventions.

use std::collections::BTreeMap;

/// A unit: dimension + scale to base + optional offset (temp).
#[derive(Debug, Clone)]
pub struct Unit {
    pub name: String,
    pub aliases: Vec<String>,
    pub dim: &'static str, // "length"|"mass"|"time"|"temp"|"volume"|"data"|"angle"
    pub to_base: f64,      // multiply value by this → base unit
    pub offset: f64,       // for temp: base = (val - offset) * to_base
}

fn u(name: &str, dim: &'static str, to_base: f64, aliases: &[&str]) -> Unit {
    Unit {
        name: name.into(),
        aliases: aliases.iter().map(|s| s.to_string()).collect(),
        dim,
        to_base,
        offset: 0.0,
    }
}
fn ut(name: &str, dim: &'static str, to_base: f64, offset: f64, aliases: &[&str]) -> Unit {
    Unit {
        name: name.into(),
        aliases: aliases.iter().map(|s| s.to_string()).collect(),
        dim,
        to_base,
        offset,
    }
}

/// Built-in unit table.
pub fn units() -> BTreeMap<String, Unit> {
    let defs = [
        // length → meters
        u("meter", "length", 1.0, &["m", "metre", "meters"]),
        u("kilometer", "length", 1000.0, &["km", "kilometre"]),
        u("centimeter", "length", 0.01, &["cm"]),
        u("millimeter", "length", 0.001, &["mm"]),
        u("mile", "length", 1609.344, &["mi", "miles"]),
        u("yard", "length", 0.9144, &["yd", "yards"]),
        u("foot", "length", 0.3048, &["ft", "feet", "'"]),
        u("inch", "length", 0.0254, &["in", "\""]),
        u("nauticalmile", "length", 1852.0, &["nmi", "nm"]),
        // mass → grams
        u("gram", "mass", 1.0, &["g", "gramme"]),
        u("kilogram", "mass", 1000.0, &["kg", "kilogramme"]),
        u("milligram", "mass", 0.001, &["mg"]),
        u("pound", "mass", 453.59237, &["lb", "lbs", "pounds"]),
        u("ounce", "mass", 28.349523125, &["oz", "ounces"]),
        u("tonne", "mass", 1_000_000.0, &["t", "tonnes"]),
        // time → seconds
        u("second", "time", 1.0, &["s", "sec", "secs"]),
        u("minute", "time", 60.0, &["min", "mins"]),
        u("hour", "time", 3600.0, &["h", "hr", "hrs"]),
        u("day", "time", 86400.0, &["d", "days"]),
        u("week", "time", 604800.0, &["wk", "weeks"]),
        u("month", "time", 2_629_746.0, &["mo"]), // avg Gregorian month
        u("year", "time", 31_556_952.0, &["yr", "years"]),
        // temperature → celsius (offset form)
        ut("celsius", "temp", 1.0, 0.0, &["c", "°c"]),
        ut("fahrenheit", "temp", 5.0 / 9.0, 32.0, &["f", "°f"]),
        ut("kelvin", "temp", 1.0, 273.15, &["k"]),
        // volume → liters
        u("liter", "volume", 1.0, &["l", "litre", "liters"]),
        u("milliliter", "volume", 0.001, &["ml"]),
        u("cubicmeter", "volume", 1000.0, &["m3", "m³"]),
        u("gallon", "volume", 3.785411784, &["gal", "gallons"]),
        u("quart", "volume", 0.946352946, &["qt"]),
        u("pint", "volume", 0.473176473, &["pt"]),
        u("cup", "volume", 0.2365882365, &["cups"]),
        u("tablespoon", "volume", 0.0147867648, &["tbsp", "tbs"]),
        u("teaspoon", "volume", 0.0049289216, &["tsp"]),
        u("fluidounce", "volume", 0.0295735296, &["floz"]),
        // data → bytes
        u("byte", "data", 1.0, &["b"]),
        u("kilobyte", "data", 1000.0, &["kb", "kib"]),
        u("megabyte", "data", 1_000_000.0, &["mb", "mib"]),
        u("gigabyte", "data", 1_000_000_000.0, &["gb", "gib"]),
        u("terabyte", "data", 1e12, &["tb", "tib"]),
        // angle → degrees
        u("degree", "angle", 1.0, &["deg", "°"]),
        u("radian", "angle", 57.295779513, &["rad"]),
        u("gradian", "angle", 0.9, &["gon"]),
    ];
    let mut m = BTreeMap::new();
    for d in defs {
        m.insert(d.name.clone(), d.clone());
        for a in &d.aliases {
            m.insert(a.clone(), d.clone());
        }
    }
    m
}

/// Resolve a unit name/alias (case-insensitive).
pub fn find(name: &str) -> Option<Unit> {
    units().get(&name.to_lowercase()).cloned().or_else(|| {
        units()
            .into_iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, u)| u)
    })
}

/// Convert `value` from unit `from` to unit `to`.
pub fn convert(value: f64, from: &str, to: &str) -> Result<f64, String> {
    let f = find(from).ok_or_else(|| format!("unknown unit '{from}'"))?;
    let t = find(to).ok_or_else(|| format!("unknown unit '{to}'"))?;
    if f.dim != t.dim {
        return Err(format!("cannot convert {} to {}", f.dim, t.dim));
    }
    let base = (value - f.offset) * f.to_base;
    Ok(base / t.to_base + t.offset)
}

/// Parse "100 kg to lb" style or "100kg in lb".
pub fn parse_expr(s: &str) -> Option<(f64, String, String)> {
    let s = s.trim();
    // "<num><unit> to|in|-> <unit>"
    for sep in [" to ", " in ", "->", " as "] {
        if let Some((l, r)) = s.split_once(sep) {
            let (v, u1) = split_num_unit(l.trim())?;
            let u2 = r.trim().to_string();
            if !u2.is_empty() {
                return Some((v, u1, u2));
            }
        }
    }
    // "<num> <unit>" alone → convert to... nothing; return for CLI display
    let (v, u) = split_num_unit(s)?;
    Some((v, u, String::new()))
}

fn split_num_unit(s: &str) -> Option<(f64, String)> {
    let s = s.trim();
    let idx = s.find(|c: char| c.is_ascii_alphabetic() || c == '°')?;
    let (num, unit) = s.split_at(idx);
    Some((num.trim().parse().ok()?, unit.trim().to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_length() {
        assert!((convert(1.0, "mile", "km").unwrap() - 1.609344).abs() < 1e-9);
        assert!((convert(12.0, "inch", "cm").unwrap() - 30.48).abs() < 1e-9);
    }

    #[test]
    fn converts_temp() {
        assert!((convert(32.0, "fahrenheit", "celsius").unwrap() - 0.0).abs() < 1e-9);
        assert!((convert(100.0, "celsius", "fahrenheit").unwrap() - 212.0).abs() < 1e-6);
        assert!((convert(0.0, "celsius", "kelvin").unwrap() - 273.15).abs() < 1e-9);
    }

    #[test]
    fn rejects_dim_mismatch() {
        assert!(convert(1.0, "kg", "meter").is_err());
        assert!(convert(1.0, "furlong", "m").is_err());
    }

    #[test]
    fn parses_expr() {
        assert_eq!(
            parse_expr("100 kg to lb"),
            Some((100.0, "kg".into(), "lb".into()))
        );
        assert_eq!(parse_expr("5km in m"), Some((5.0, "km".into(), "m".into())));
    }
}
