use std::{
    fs::File,
    io::{self, BufRead, BufReader},
};

use anyhow::Result;
use clap::Parser;

#[derive(Debug, Parser)]
#[command(version)]
/// Rust version of `wc`
struct Args {
    /// Input file(s)
    #[arg(value_name = "FILE", default_value = "-")]
    files: Vec<String>,

    /// Show line count
    #[arg(short, long)]
    lines: bool,

    /// Show word count
    #[arg(short, long)]
    words: bool,

    /// Show byte count
    #[arg(short = 'c', long)]
    bytes: bool,

    /// Show character count
    #[arg(short = 'm', long, conflicts_with = "bytes")]
    chars: bool,
}

impl Args {
    fn parse() -> Args {
        let mut args: Args = Parser::parse();
        if args.are_all_options_off() {
            args.set_lwc_options_on();
        }
        args
    }

    fn are_all_options_off(&self) -> bool {
        [self.lines, self.words, self.bytes, self.chars]
            .iter()
            .all(|v| *v == false)
    }

    fn set_lwc_options_on(&mut self) {
        self.lines = true;
        self.words = true;
        self.bytes = true;
    }
}

#[derive(Debug, PartialEq)]
struct FileInfo {
    n_lines: usize,
    n_words: usize,
    n_bytes: usize,
    n_chars: usize,
}

impl FileInfo {
    fn new() -> FileInfo {
        FileInfo {
            n_lines: 0,
            n_words: 0,
            n_bytes: 0,
            n_chars: 0,
        }
    }

    fn add(&mut self, count: &FileInfo) {
        self.n_lines += count.n_lines;
        self.n_words += count.n_words;
        self.n_bytes += count.n_bytes;
        self.n_chars += count.n_chars;
    }
}

fn main() {
    if let Err(e) = run(Args::parse()) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

fn run(args: Args) -> Result<()> {
    let mut total_count = FileInfo::new();
    for filename in &args.files {
        match open(filename) {
            Ok(file) => {
                let count = count(file)?;
                if filename == "-" {
                    print_results(&args, &count, None);
                } else {
                    print_results(&args, &count, Some(filename));
                }
                total_count.add(&count);
            }
            Err(e) => eprintln!("{filename}: {e}"),
        }
    }
    if args.files.len() > 1 {
        print_results(&args, &total_count, Some("total"));
    }
    Ok(())
}

fn print_results(args: &Args, count: &FileInfo, name: Option<&str>) {
    let n_lines = format(count.n_lines, args.lines);
    let n_words = format(count.n_words, args.words);
    let n_bytes = format(count.n_bytes, args.bytes);
    let n_chars = format(count.n_chars, args.chars);
    match name {
        Some(name) => println!("{n_lines}{n_words}{n_bytes}{n_chars} {name}"),
        None => println!("{n_lines}{n_words}{n_bytes}{n_chars}"),
    }
}

fn format(n: usize, show: bool) -> String {
    if show {
        format!("{:>8}", n)
    } else {
        String::new()
    }
}

fn open(filename: &str) -> Result<Box<dyn BufRead>> {
    match filename {
        "-" => Ok(Box::new(BufReader::new(io::stdin()))),
        _ => Ok(Box::new(BufReader::new(File::open(filename)?))),
    }
}

fn count(mut file: impl BufRead) -> Result<FileInfo> {
    let mut n_lines = 0;
    let mut n_words = 0;
    let mut n_bytes = 0;
    let mut n_chars = 0;

    let mut line = String::new();
    loop {
        let bytes = file.read_line(&mut line)?;
        if bytes == 0 {
            break;
        }
        n_lines += 1;
        n_words += line.split_whitespace().count();
        n_bytes += bytes;
        n_chars += line.chars().count();
        line.clear();
    }

    Ok(FileInfo {
        n_lines,
        n_words,
        n_bytes,
        n_chars,
    })
}

#[cfg(test)]
mod tests {
    use super::{FileInfo, count};
    use std::io::Cursor;

    #[test]
    fn test_count() {
        let text = "I don't want the world.\nI just want your half.\r\n";
        let info = count(Cursor::new(text));
        assert!(info.is_ok());
        let expected = FileInfo {
            n_lines: 2,
            n_words: 10,
            n_chars: 48,
            n_bytes: 48,
        };
        assert_eq!(info.unwrap(), expected);
    }
}
