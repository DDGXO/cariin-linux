mod agent;
mod cli;
mod ui;
mod engine;
mod json;
mod model;
mod native;
mod net;
mod store;

fn main() {
    if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
        std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
    }
    let args: Vec<String> = std::env::args().collect();
    if let Some(first) = args.get(1) {
        if cli::is_cli_command(first) {
            std::process::exit(cli::run(&args[1..]));
        }
    }
    if args.iter().any(|a| a == "--smoke-check") {
        let s = store::load_state();
        println!("Cariin native WebKitGTK ready ({} profiles)", s.profiles.len());
        return;
    }
    let demo = args
        .iter()
        .position(|a| a == "--demo")
        .and_then(|i| args.get(i + 1))
        .map(String::as_str);
    native::run_native(demo);
}

#[cfg(test)]
mod tests;
