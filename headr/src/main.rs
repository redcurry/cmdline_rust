use std::{
    fs::File,
    io::{self, BufRead, BufReader, Read},
};

use anyhow::Result;
use clap::Parser;

#[derive(Debug, Parser)]
#[command(version, about)]
/// Rust version of `head`
struct Args {
    /// Input file(s)
    #[arg(value_name = "FILE", default_value = "-")]
    files: Vec<String>,

    /// Print the first N lines instead of the first 10
    #[arg(
        short = 'n',
        long,
        default_value = "10",
        value_parser = clap::value_parser!(u64).range(1..)
    )]
    lines: u64,

    /// Print the first N bytes of each file
    #[arg(
        short = 'c',
        long,
        conflicts_with = "lines",
        value_parser = clap::value_parser!(u64).range(1..)
    )]
    bytes: Option<u64>,
}

fn main() {
    if let Err(e) = run(Args::parse()) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

fn run(args: Args) -> Result<()> {
    for (i_file, filename) in args.files.iter().enumerate() {
        match open(&filename) {
            Ok(mut file_reader) => {
                maybe_print_header(filename, i_file, args.files.len());
                if let Some(n_bytes) = args.bytes {
                    print_bytes(&mut file_reader, n_bytes)?;
                } else {
                    print_lines(&mut file_reader, args.lines)?;
                }
            }
            Err(err) => eprintln!("{filename}: {err}"),
        }
    }
    Ok(())
}

fn maybe_print_header(filename: &str, i_file: usize, n_files: usize) {
    if i_file > 0 {
        println!();
    }
    if n_files > 1 {
        println!("==> {filename} <==");
    }
}

fn print_bytes(file_reader: &mut Box<dyn BufRead>, n_bytes: u64) -> Result<()> {
    let bytes: Result<Vec<_>, _> = file_reader.bytes().take(n_bytes as usize).collect();
    print!("{}", String::from_utf8_lossy(&bytes?));
    Ok(())
}

fn print_lines(file_reader: &mut Box<dyn BufRead>, n_lines: u64) -> Result<()> {
    let mut line = String::new();
    for _ in 0..n_lines {
        let n_bytes = file_reader.read_line(&mut line)?;
        if n_bytes > 0 {
            print!("{line}");
            line.clear();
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
