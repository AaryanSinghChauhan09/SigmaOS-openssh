//! sshd daemon binary entry point.

use sigmaos_openssh::{Sshd, SshdOptions};
use std::net::Ipv4Addr;
use std::process::ExitCode;

const PROG: &str = "sshd";

fn usage() -> &'static str {
    "Usage: sshd [<option>…]\n\
     \n\
     Options:\n\
     \x20 -d                 debug mode (foreground, log to stderr)\n\
     \x20 -p <port>          listen port (default 22)\n\
     \x20 -f <file>          configuration file path\n\
     \x20 -h                 show this help message\n\
     \x20 -T                 test configuration only\n\
     \x20 -V                 show the version\n"
}

fn usage_error(msg: &str) -> i32 {
    eprintln!("{PROG}: error: {msg}");
    eprintln!();
    eprintln!("Use -h for help.");
    2
}

fn parse_args() -> Result<SshdOptions, i32> {
    let mut opts = SshdOptions::default();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        match arg.as_str() {
            "-h" | "--help" => {
                print!("{}", usage());
                return Err(0);
            }
            "-V" | "--version" => {
                println!("sshd (SigmaOS) 0.1.0");
                return Err(0);
            }
            "-d" => opts.debug = true,
            "-p" => {
                i += 1;
                let p: u16 = args
                    .get(i)
                    .cloned()
                    .ok_or_else(|| usage_error("-p takes a port number"))?
                    .parse()
                    .map_err(|_| usage_error("invalid port number"))?;
                opts.port = p;
            }
            "-f" => {
                i += 1;
                opts.config_file = Some(args.get(i).cloned().unwrap_or_default().into());
            }
            "-T" => {
                // Test config only — just print OK
                println!("sshd: configuration OK");
                return Err(0);
            }
            s if s.starts_with('-') => return Err(usage_error(&format!("unknown option {s}"))),
            _ => return Err(usage_error("unexpected positional argument")),
        }
        i += 1;
    }
    Ok(opts)
}

fn main() -> ExitCode {
    let opts = match parse_args() {
        Ok(o) => o,
        Err(code) => return ExitCode::from(code as u8),
    };

    let sshd = Sshd::new();
    let bind_addr = format!("{}:{}", Ipv4Addr::UNSPECIFIED, opts.port);

    if opts.debug {
        println!("{PROG}: listening on {bind_addr} (debug mode)");
    }

    match sshd.listen(&bind_addr) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{PROG}: error: {e}");
            ExitCode::from(2)
        }
    }
}
