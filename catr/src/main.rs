use std::{
    fs::File,
    io::{self, BufRead, BufReader},
};

use anyhow::Result;
use clap::Parser;

#[derive(Debug, Parser)]
#[command(author, version, about)]
/// Rust version of `cat`
struct Args {
    /// Input file(s)
    #[arg(value_name = "FILE", default_value = "-")]
    files: Vec<String>,

    /// Number lines
    #[arg(short('n'), long("number"), conflicts_with("number_nonblank_lines"))]
    number_lines: bool,

    /// Number non-blank lines
    #[arg(short('b'), long("number-nonblank"))]
    number_nonblank_lines: bool,

    /// Display $ at the end of each line
    #[arg(short('E'), long("show-ends"))]
    show_ends: bool,
}

fn main() {
    if let Err(e) = run(Args::parse()) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

fn run(args: Args) -> Result<()> {
    for filename in args.files {
        match open(&filename) {
            Err(err) => eprintln!("Failed to open {filename}: {err}"),
            Ok(file) => {
                let mut line_num = 0;
                let end = if args.show_ends { "$" } else { "" };
                for line in file.lines() {
                    let line = line?;
                    if args.number_lines {
                        line_num += 1;
                        println!("{:>6}\t{line}{end}", line_num);
                    } else if args.number_nonblank_lines {
                        if line.is_empty() {
                            println!("{end}");
                        } else {
                            line_num += 1;
                            println!("{:>6}\t{line}{end}", line_num);
                        }
                    } else {
                        println!("{line}{end}");
                    };
                }
            }
        }
    }
    Ok(())
}

fn open(filename: &str) -> Result<Box<dyn BufRead>> {
    match filename {
        "-" => Ok(Box::new(BufReader::new(io::stdin()))),
        _ => Ok(Box::new(BufReader::new(File::open(filename)?))),
    }
}
