//! ssh client binary entry point.

use sigmaos_openssh::{SshClient, SshClientOptions};
use std::process::ExitCode;

const PROG: &str = "ssh";

fn usage() -> &'static str {
    "Usage: ssh [<option>…] <user@>host [command]\n\
     \n\
     Options:\n\
     \x20 -p <port>          port to connect to (default 22)\n\
     \x20 -l <user>          login name\n\
     \x20 -v                 verbose mode\n\
     \x20 -N                 do not execute a remote command\n\
     \x20 -L <port>:<host>:<hostport>  local port forwarding\n\
     \x20 -h                 show this help message\n\
     \x20 -V                 show the version\n"
}

fn usage_error(msg: &str) -> i32 {
    eprintln!("{PROG}: error: {msg}");
    eprintln!();
    eprintln!("Use -h for help.");
    2
}

fn parse_args() -> Result<SshClientOptions, i32> {
    let mut opts = SshClientOptions::default();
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
                println!("ssh (SigmaOS) 0.1.0");
                return Err(0);
            }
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
            "-l" => {
                i += 1;
                opts.user = args.get(i).cloned();
            }
            "-v" => opts.verbose = true,
            "-N" => {
                // No command execution
            }
            "-L" => {
                i += 1;
                let _forward = args
                    .get(i)
                    .cloned()
                    .ok_or_else(|| usage_error("-L takes port:host:hostport"))?;
                // Parsed but not fully implemented in MVP
            }
            s if s.starts_with('-') => return Err(usage_error(&format!("unknown option {s}"))),
            _ => {
                if opts.host.is_none() {
                    opts.host = Some(arg.clone());
                } else if opts.command.is_none() {
                    opts.command = Some(arg.clone());
                }
            }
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

    let mut client = SshClient::new();
    client.config.port = opts.port;
    client.config.allow_tcp_forwarding = true;

    if opts.verbose {
        println!("{PROG} (SigmaOS) 0.1.0");
    }

    if let Some(host) = &opts.host {
        let addr = format!("{host}:{}", opts.port);
        match client.connect(&addr) {
            Ok(()) => {
                if let Some(cmd) = &opts.command {
                    match client.exec(cmd) {
                        Ok(output) => {
                            println!("{output}");
                            ExitCode::SUCCESS
                        }
                        Err(e) => {
                            eprintln!("{PROG}: error: {e}");
                            ExitCode::from(2)
                        }
                    }
                } else {
                    println!("Connected to {host} (SigmaOS SSH)");
                    ExitCode::SUCCESS
                }
            }
            Err(e) => {
                eprintln!("{PROG}: error: {e}");
                ExitCode::from(2)
            }
        }
    } else {
        eprintln!("{PROG}: error: no host specified");
        eprintln!();
        eprintln!("{}", usage());
        ExitCode::from(2)
    }
}
