//! SinhalaToken native CLI binary (`sinhalatoken`).

use std::env;
use std::io::{self, BufRead, BufReader, Read, Write};

use sinhalatoken_core::mcp::handle_mcp_message;
use sinhalatoken_core::{analyze_text, benchmark_json, benchmark_markdown, compare_pair};

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("-h") | Some("--help") | None => {
            println!(
                "SinhalaToken v{}\n\nUSAGE:\n  sinhalatoken analyze --text \"ආයුබෝවන්\"\n  sinhalatoken compare --si \"...\" --en \"...\" [--singlish \"...\"]\n  sinhalatoken bench [--json]\n  echo \"...\" | sinhalatoken\n  sinhalatoken mcp",
                env!("CARGO_PKG_VERSION")
            );
        }
        Some("bench") => {
            if args.iter().any(|a| a == "--json") {
                println!("{}", benchmark_json().to_json_string());
            } else {
                print!("{}", benchmark_markdown());
            }
        }
        Some("analyze") => {
            let mut text = String::new();
            let mut i = 1usize;
            while i < args.len() {
                if args[i] == "--text" {
                    i += 1;
                    if let Some(v) = args.get(i) {
                        text = v.clone();
                    }
                }
                i += 1;
            }
            if text.is_empty() {
                let _ = io::stdin().read_to_string(&mut text);
            }
            println!("{}", analyze_text(&text).to_json().to_json_string());
        }
        Some("compare") => {
            let mut si = String::new();
            let mut en = String::new();
            let mut sg: Option<String> = None;
            let mut i = 1usize;
            while i < args.len() {
                match args[i].as_str() {
                    "--si" => {
                        i += 1;
                        if let Some(v) = args.get(i) {
                            si = v.clone();
                        }
                    }
                    "--en" => {
                        i += 1;
                        if let Some(v) = args.get(i) {
                            en = v.clone();
                        }
                    }
                    "--singlish" => {
                        i += 1;
                        if let Some(v) = args.get(i) {
                            sg = Some(v.clone());
                        }
                    }
                    _ => {}
                }
                i += 1;
            }
            println!(
                "{}",
                compare_pair(&si, &en, sg.as_deref()).to_json_string()
            );
        }
        Some("mcp") => {
            let stdin = io::stdin();
            let stdout = io::stdout();
            let mut reader = BufReader::new(stdin.lock());
            let mut writer = stdout.lock();
            loop {
                let mut line = String::new();
                if reader.read_line(&mut line).unwrap_or(0) == 0 {
                    break;
                }
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }
                if let Some(reply) = handle_mcp_message(trimmed) {
                    let _ = writeln!(writer, "{reply}");
                    let _ = writer.flush();
                }
            }
        }
        Some(_) => {
            let mut text = String::new();
            let _ = io::stdin().read_to_string(&mut text);
            println!("{}", analyze_text(&text).to_json().to_json_string());
        }
    }
}
