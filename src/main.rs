use sigmaos_firefox::{FirefoxProfile, FirefoxProfileManager, PrefValue};
use std::env;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();
    let cmd = args.get(1).map(String::as_str).unwrap_or("help");

    let mut mgr = FirefoxProfileManager::new();
    let mut prof = FirefoxProfile::new("default-release", "Profiles/default-release", true);
    let _ = prof.set_pref("toolkit.telemetry.enabled", PrefValue::Bool(false));
    let _ = mgr.add_profile(prof);

    match cmd {
        "profiles-ini" => print!("{}", mgr.render_profiles_ini()),
        "user-js" => {
            let name = args.get(2).map(String::as_str).unwrap_or("default-release");
            match mgr.get_profile(name) {
                Ok(p) => print!("{}", p.render_user_js()),
                Err(e) => {
                    eprintln!("Error: {}", e);
                    process::exit(1);
                }
            }
        }
        _ => {
            println!("sigmaos-firefox - Firefox Profile & Extension Manager");
            println!("Usage:");
            println!("  sigmaos-firefox profiles-ini");
            println!("  sigmaos-firefox user-js [profile]");
        }
    }
}
