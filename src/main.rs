use std::env;
mod base_converter;

fn main() {
    let args: Vec<String> = env::args().collect();

    let Some(raw) = args.get(2) else {
        eprintln!("Usage: <program> <cmd> <value>");
        return;
    };

    if let Ok(base) = base_converter::detect_base(raw) {
        println!("The base is {}", base.label());
    }
}