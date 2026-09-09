use std::env;
use std::fs;
use std::io::{self, Read, Write};

struct Options {
    input: String,
    output: Option<String>,
    counts: bool,
    fail_on_sequences: bool,
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(code) => std::process::exit(code),
        Err(message) => {
            eprintln!("ansistrip: {message}");
            std::process::exit(2);
        }
    }
}

fn run(args: &[String]) -> Result<i32, String> {
    let options = parse_args(args)?;
    let input = read_input(&options.input)
        .map_err(|error| format!("{}: {error}", options.input))?;
    let report = ansistrip::strip(&input);

    write_output(&report.text, options.output.as_deref())
        .map_err(|error| format!("output: {error}"))?;

    if options.counts {
        print_counts(&report);
    }

    Ok(if options.fail_on_sequences && report.sequences > 0 { 1 } else { 0 })
}

fn parse_args(args: &[String]) -> Result<Options, String> {
    let mut input = None;
    let mut output = None;
    let mut counts = false;
    let mut fail_on_sequences = false;
    let mut index = 0usize;

    while index < args.len() {
        match args[index].as_str() {
            "-h" | "--help" => {
                print_usage();
                std::process::exit(0);
            }
            "-o" | "--output" => {
                index += 1;
                if index >= args.len() {
                    return Err("--output needs a path".to_string());
                }
                output = Some(args[index].clone());
            }
            "-c" | "--counts" => counts = true,
            "--fail-on-sequences" => fail_on_sequences = true,
            flag if flag.starts_with('-') && flag != "-" => {
                return Err(format!("unknown option {flag}"));
            }
            value => {
                if input.is_some() {
                    return Err("expected one input file".to_string());
                }
                input = Some(value.to_string());
            }
        }
        index += 1;
    }

    let input = input.ok_or_else(|| "missing input file".to_string())?;
    Ok(Options { input, output, counts, fail_on_sequences })
}

fn read_input(path: &str) -> io::Result<String> {
    if path == "-" {
        let mut buffer = String::new();
        io::stdin().read_to_string(&mut buffer)?;
        Ok(buffer)
    } else {
        fs::read_to_string(path)
    }
}

fn write_output(text: &str, output: Option<&str>) -> io::Result<()> {
    match output {
        Some(path) => fs::write(path, text.as_bytes()),
        None => {
            let mut stdout = io::stdout().lock();
            stdout.write_all(text.as_bytes())?;
            stdout.flush()
        }
    }
}

fn print_counts(report: &ansistrip::StripReport) {
    eprintln!("sequences: {}", report.sequences);
    let mut entries: Vec<_> = report.counts.iter().collect();
    entries.sort_by(|left, right| left.0.cmp(right.0));
    for (label, count) in entries {
        eprintln!("{label}\t{count}");
    }
}

fn print_usage() {
    println!("ansistrip [OPTIONS] <FILE>");
    println!();
    println!("Remove ANSI escape sequences from a UTF-8 log file.");
    println!();
    println!("Options:");
    println!("  -o, --output PATH     write stripped text to PATH");
    println!("  -c, --counts          print sequence counts to stderr");
    println!("      --fail-on-sequences  exit 1 if any sequence is removed");
    println!("  -h, --help            show this help");
}
