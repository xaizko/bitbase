use std::env;

mod base_converter;

fn main() {
    let args: Vec<String> = env::args().collect();

    // Temp guarantee of a number
    let Some(raw) = args.get(2) else {
        eprintln!("Usage: <program> <cmd> <value>");
        return;
    };

    // Test base detector
    if let Ok(base) = base_converter::detect_base(raw) {
        println!("The base is {}", base.label());
    }

    match base_converter::get_diff_bases(raw) {
        Ok(bases) => println!("dec: {} | hex: {} | bin: {}", bases.0, bases.1, bases.2),
        Err(err) => {
            eprintln!("Error: {err:?}");
            std::process::exit(1);
        }
    }

}