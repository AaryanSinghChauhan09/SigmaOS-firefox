//! sigmaos-firefox — SigmaOS Firefox profile/prefs manager CLI
#![forbid(unsafe_code)]
//! Backed by `sigmaos_firefox::FirefoxProfileManager`.
//! State persists as JSON under `$XDG_STATE_HOME/sigmaos/firefox.json`.

use sigmaos_firefox::{FirefoxProfile, FirefoxProfileManager, PrefValue};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::exit;

fn state_path() -> PathBuf {
    let base = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let mut p = env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("/tmp"));
            p.push(".local/state");
            p
        });
    base.join("sigmaos/firefox.json")
}

fn load() -> FirefoxProfileManager {
    if let Ok(text) = fs::read_to_string(state_path()) {
        if let Ok(m) = serde_json::from_str::<FirefoxProfileManager>(&text) {
            return m;
        }
    }
    FirefoxProfileManager::new()
}

fn save(mgr: &FirefoxProfileManager) -> Result<(), String> {
    let path = state_path();
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    }
    let text = serde_json::to_string_pretty(mgr).map_err(|e| e.to_string())?;
    fs::write(&path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

fn parse_pref(s: &str) -> PrefValue {
    if s == "true" {
        PrefValue::Bool(true)
    } else if s == "false" {
        PrefValue::Bool(false)
    } else if let Ok(i) = s.parse::<i64>() {
        PrefValue::Int(i)
    } else {
        PrefValue::Str(s.to_string())
    }
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-firefox <command> [args]");
    eprintln!("commands:");
    eprintln!("  list                              list profiles");
    eprintln!("  add <name> <path> [default]       add a profile");
    eprintln!("  pref <profile> <key> <value>      set a preference (true/false/int/string)");
    eprintln!("  prefs <profile>                   render user.js for a profile");
    eprintln!("  ini                               render profiles.ini");
    eprintln!("  args <profile> [--no-remote]      build launch arguments");
    exit(2);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let mut mgr = load();
    let result: Result<(), String> = (|| {
        match args[0].as_str() {
            "list" => {
                for p in mgr.profiles() {
                    println!(
                        "{}{} {}",
                        if p.is_default { "*" } else { " " },
                        p.name,
                        p.relative_path
                    );
                }
            }
            "add" => {
                if args.len() < 3 {
                    return Err("usage: sigmaos-firefox add <name> <path> [default]".into());
                }
                let is_default = args.get(3).map(|s| s == "default").unwrap_or(false);
                let p = FirefoxProfile::new(&args[1], &args[2], is_default);
                mgr.add_profile(p).map_err(|e| e.to_string())?;
                save(&mgr)?;
                println!("added profile '{}'", args[1]);
            }
            "pref" => {
                if args.len() != 4 {
                    return Err("usage: sigmaos-firefox pref <profile> <key> <value>".into());
                }
                let value = parse_pref(&args[3]);
                mgr.get_profile_mut(&args[1])
                    .map_err(|e| e.to_string())?
                    .set_pref(&args[2], value)
                    .map_err(|e| e.to_string())?;
                save(&mgr)?;
                println!("set {} = {}", args[2], args[3]);
            }
            "prefs" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-firefox prefs <profile>".into());
                }
                print!(
                    "{}",
                    mgr.get_profile(&args[1])
                        .map_err(|e| e.to_string())?
                        .render_user_js()
                );
            }
            "ini" => print!("{}", mgr.render_profiles_ini()),
            "args" => {
                if args.len() < 2 {
                    return Err("usage: sigmaos-firefox args <profile> [--no-remote]".into());
                }
                let no_remote = args.iter().any(|a| a == "--no-remote");
                let a = mgr
                    .build_launch_args(&args[1], no_remote)
                    .map_err(|e| e.to_string())?;
                println!("{}", a.join(" "));
            }
            other => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigmaos-firefox: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}
