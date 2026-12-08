use alchemy::*;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() >= 4 {
        // SigmaOS-alchemy <value> <from> <to>
        let v: f64 = args[1].parse().unwrap_or(f64::NAN);
        match convert(v, &args[2], &args[3]) {
            Ok(r) => println!("{} {} = {} {}", args[1], args[2], r, args[3]),
            Err(e) => eprintln!("error: {e}"),
        }
        return;
    }
    if let Some(expr) = args.get(1..).map(|a| a.join(" ")).filter(|s| !s.is_empty()) {
        match parse_expr(&expr) {
            Some((v, u1, u2)) if !u2.is_empty() => match convert(v, &u1, &u2) {
                Ok(r) => println!("{v} {u1} = {r} {u2}"),
                Err(e) => eprintln!("error: {e}"),
            },
            Some((v, u1, _)) => println!("{v} {u1} — specify target: e.g. '{v} {u1} to <unit>'"),
            None => println!("could not parse '{expr}'"),
        }
        return;
    }
    println!("usage: SigmaOS-alchemy <value> <from> <to>   e.g. 100 kg to lb");
    println!("       SigmaOS-alchemy '32 fahrenheit to celsius'");
}
