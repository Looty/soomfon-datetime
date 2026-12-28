#![windows_subsystem = "windows"]

fn main() {
    match deck_plugin_sdk::connect() {
        Ok((host, events)) => soomfon_datetime::run(host, events),
        Err(e) => {
            deck_plugin_sdk::log(&format!("connect: {e:#}"));
            std::process::exit(1);
        }
    }
}
