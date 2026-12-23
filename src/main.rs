use clap::{Parser, Subcommand};
use std::process;

use crate::bits::perform_operations;

mod base_converter;
mod bits;

#[derive(Parser)]
#[command(name = "bitbase", about = "Multitool with a base converter and bitwise inspector")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Convert a number between binary, decimal, and hex
    Base {
        /// Input value (e.g. 255, 0xFF, 0b1010)
        value: String,
    },
    /// Run bitwise operations between two values
    Bits {
        /// First value (e.g. 0b1010)
        value: String,
        /// Second value / mask (e.g. 0b1100)
        #[arg(long)]
        mask: String,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Base { value } => {
            match base_converter::get_diff_bases(&value) {
                Ok((dec, hex, bin)) => println!("dec: {dec} | hex: {hex} | bin: {bin}"),
                Err(err) => {
                    eprintln!("Error: {err:?}");
                    process::exit(1);
                }
            }
        }
        Commands::Bits {value, mask} => {
            match perform_operations(&value, &mask) {
                Ok((and_s, or_s, xor_s)) => {
                    println!("and: {and_s} | or: {or_s} | xor: {xor_s}");
                } 
                Err(err) => {
                    eprintln!("Error: {err:?}");
                    process::exit(1);
                }
            }
        }
    }
}