use std::{
    fs::File,
    io::{self, BufRead, BufReader, BufWriter, Write},
};

use anyhow::Result;
use anyhow::anyhow;
use clap::Parser;

#[derive(Debug, Parser)]
#[command(version)]
/// Rust version of `uniq`
struct Args {
    /// Input file
    #[arg(value_name = "IN_FILE", default_value = "-")]
    in_file: String,

    /// Output file
    #[arg(value_name = "OUT_FILE")]
    out_file: Option<String>,

    /// Show counts
    #[arg(short, long)]
    count: bool,
}

fn main() {
    let args = Args::parse();
    if let Err(e) = run(&args) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

fn run(args: &Args) -> Result<()> {
    let mut in_file = open(&args.in_file)
        .map_err(|e| anyhow!("{}: {e}", args.in_file))?;
    let mut out_file = open_writer(&args.out_file)
        .map_err(|e| anyhow!("error: {e}"))?;

    let mut line = String::new();
    let mut reading_first_line = true;
    let mut previous_line = String::new();
    let mut previous_line_trimmed = String::new();
    let mut count = 0;
    loop {
        let bytes = in_file.read_line(&mut line)?;
        if bytes == 0 {
            if !reading_first_line {
                print_line(&previous_line, count, args.count, &mut out_file)?;
            }
            break;
        }
        
        let line_trimmed = line.trim_end().to_string();
        
        if reading_first_line {
            reading_first_line = false;
            previous_line = line.clone();
            previous_line_trimmed = line_trimmed.clone();
            count = 1;
        } else {
            if line_trimmed == previous_line_trimmed {
                count += 1;
            } else {
                print_line(&previous_line, count, args.count, &mut out_file)?;
                
                previous_line = line.clone();
                previous_line_trimmed = line_trimmed.clone();
                count = 1;
            }
        }
        
        line.clear();
    }
    Ok(())
}

fn print_line(line: &str, count: u32, show_count: bool, out_file: &mut Box<dyn Write>) -> Result<()> {
    if show_count {
        write!(out_file, "{count:>4} {line}")?;
    } else {
        write!(out_file, "{line}")?;
    }
    Ok(())
}

fn open(filename: &str) -> Result<Box<dyn BufRead>> {
    match filename {
        "-" => Ok(Box::new(BufReader::new(io::stdin()))),
        _ => Ok(Box::new(BufReader::new(File::open(filename)?))),
    }
}

fn open_writer(filename: &Option<String>) -> Result<Box<dyn Write>> {
    match filename {
        Some(filename) => Ok(Box::new(BufWriter::new(File::create(filename)?))),
        _ => Ok(Box::new(BufWriter::new(io::stdout())))
    }
}