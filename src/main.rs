//! sigma-portal — SigmaOS Wayland portal daemon CLI
#![forbid(unsafe_code)]
//! Sandboxed desktop portal backed by `sigmaos_wayland_portal::PortalBroker`.
//! Each invocation dispatches one request through the broker and prints the
//! response as JSON. `--socket PATH` is accepted for forward compatibility;
//! a persistent D-Bus-activated daemon is future work.

use sigmaos_wayland_portal::{CaptureSource, PortalBroker, PortalRequest, Urgency};
use std::env;
use std::path::PathBuf;
use std::process::exit;

fn usage() -> ! {
    eprintln!("usage: sigma-portal <command> [args] [--socket PATH]");
    eprintln!("commands:");
    eprintln!("  notify <summary> [body] [--urgency low|normal|critical]");
    eprintln!("  chooser <title> [--multiple] [--filter EXT]...");
    eprintln!("  capture <monitor|window|region>");
    eprintln!("  clipboard                          request clipboard read");
    eprintln!("  status                             broker readiness");
    exit(2);
}

fn parse_urgency(s: &str) -> Result<Urgency, String> {
    match s {
        "low" => Ok(Urgency::Low),
        "normal" => Ok(Urgency::Normal),
        "critical" => Ok(Urgency::Critical),
        other => Err(format!("invalid urgency '{other}' (low|normal|critical)")),
    }
}

fn parse_source(s: &str) -> Result<CaptureSource, String> {
    match s {
        "monitor" => Ok(CaptureSource::Monitor),
        "window" => Ok(CaptureSource::Window),
        "region" => Ok(CaptureSource::Region),
        other => Err(format!(
            "invalid capture source '{other}' (monitor|window|region)"
        )),
    }
}

fn emit<T: serde::Serialize>(value: &T) -> Result<(), String> {
    let text = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
    println!("{text}");
    Ok(())
}

fn main() {
    let mut args: Vec<String> = env::args().skip(1).collect();
    // Accept and ignore --socket PATH for interface compatibility.
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--socket" {
            if i + 1 < args.len() {
                let _ = PathBuf::from(&args[i + 1]);
                args.drain(i..=i + 1);
            } else {
                args.remove(i);
            }
        } else {
            i += 1;
        }
    }
    if args.is_empty() {
        usage();
    }

    let mut broker = PortalBroker::new();
    let result: Result<(), String> = (|| {
        let req = match args[0].as_str() {
            "notify" => {
                if args.len() < 2 {
                    return Err("usage: sigma-portal notify <summary> [body] [--urgency U]".into());
                }
                let summary = args[1].clone();
                let mut body = String::new();
                let mut urgency = Urgency::Normal;
                let mut i = 2;
                while i < args.len() {
                    match args[i].as_str() {
                        "--urgency" => {
                            i += 1;
                            if i >= args.len() {
                                return Err("--urgency requires a value".into());
                            }
                            urgency = parse_urgency(&args[i])?;
                        }
                        other => {
                            if !body.is_empty() {
                                body.push(' ');
                            }
                            body.push_str(other);
                        }
                    }
                    i += 1;
                }
                PortalRequest::Notification {
                    summary,
                    body,
                    urgency,
                }
            }
            "chooser" => {
                if args.len() < 2 {
                    return Err(
                        "usage: sigma-portal chooser <title> [--multiple] [--filter EXT]...".into(),
                    );
                }
                let title = args[1].clone();
                let mut multiple = false;
                let mut filters = Vec::new();
                let mut i = 2;
                while i < args.len() {
                    match args[i].as_str() {
                        "--multiple" => multiple = true,
                        "--filter" => {
                            i += 1;
                            if i >= args.len() {
                                return Err("--filter requires a value".into());
                            }
                            filters.push(args[i].clone());
                        }
                        other => return Err(format!("unknown option: {other}")),
                    }
                    i += 1;
                }
                PortalRequest::FileChooser {
                    title,
                    multiple,
                    filters,
                }
            }
            "capture" => {
                if args.len() != 2 {
                    return Err("usage: sigma-portal capture <monitor|window|region>".into());
                }
                PortalRequest::ScreenCapture {
                    source_type: parse_source(&args[1])?,
                }
            }
            "clipboard" => PortalRequest::ClipboardRead,
            "status" => {
                println!("sigma-portal: broker ready (headless synchronous mode)");
                return Ok(());
            }
            other => return Err(format!("unknown command: {other}")),
        };
        match broker.handle(req) {
            Ok(resp) => emit(&resp),
            Err(e) => Err(e.to_string()),
        }
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigma-portal: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}
