use std::env;

mod base_converter;
mod bits;

fn main() {
    let args: Vec<String> = env::args().collect();

    // Test for base_converter.rs
    // // Temp guarantee of a number
    // let Some(raw) = args.get(2) else {
    //     eprintln!("Usage: <program> <cmd> <value>");
    //     return;
    // };

    // // Test base detector
    // if let Ok(base) = base_converter::detect_base(raw) {
    //     println!("The base is {}", base.label());
    // }

    // match base_converter::get_diff_bases(raw) {
    //     Ok(bases) => println!("dec: {} | hex: {} | bin: {}", bases.0, bases.1, bases.2),
    //     Err(err) => {
    //         eprintln!("Error: {err:?}");
    //         std::process::exit(1);
    //     }
    // }

    // Test for bits.rs
    let (Some(arg1), Some(arg2)) = (args.get(2), args.get(3)) else {
        eprintln!("Usage: <program> bits <value> <mask>");
        return;
    };

    match bits::perform_operations(arg1, arg2) {
        Ok(masks) => println!("and: {} | or: {} | xor: {}", masks.0, masks.1, masks.2),
        Err(err) => {
            eprintln!("Error: {err:?}");
            std::process::exit(1);
        }
    }
}