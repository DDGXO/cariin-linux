mod agent;
mod cli;
mod ui;
mod engine;
mod json;
mod model;
mod native;
mod net;
mod store;
mod vault;

fn main() {
    // Media playback segfaults with the DMA-BUF renderer disabled on
    // some Wayland stacks, and DMA-BUF enabled hits a Wayland protocol
    // error there. X11 (XWayland) plays video fine, so prefer it
    // whenever an X display is reachable. On X11 the DMA-BUF renderer
    // must hand frames over in shared memory: GBM buffer allocation
    // fails on some GPU drivers there ("Failed to create GBM buffer:
    // Invalid argument") and the window stays white while audio and
    // the agent socket keep working.
    if std::env::var_os("GDK_BACKEND").is_none() {
        if std::env::var_os("DISPLAY").is_none() {
            if let Ok(entries) = std::fs::read_dir("/tmp/.X11-unix") {
                let mut displays: Vec<String> = entries
                    .filter_map(|e| e.ok())
                    .filter_map(|e| e.file_name().into_string().ok())
                    .filter(|name| name.len() > 1 && name.starts_with('X') && name[1..].chars().all(|c| c.is_ascii_digit()))
                    .collect();
                displays.sort();
                if let Some(last) = displays.last() {
                    std::env::set_var("DISPLAY", format!(":{}", &last[1..]));
                }
            }
        }
        if std::env::var_os("DISPLAY").is_some() {
            std::env::set_var("GDK_BACKEND", "x11");
        }
    }
    let on_x11 = std::env::var("GDK_BACKEND").map(|v| v == "x11").unwrap_or(false);
    let renderer_chosen = [
        "WEBKIT_DMABUF_RENDERER_FORCE_SHM",
        "WEBKIT_DISABLE_DMABUF_RENDERER",
        "WEBKIT_DISABLE_COMPOSITING_MODE",
    ]
    .iter()
    .any(|name| std::env::var_os(name).is_some());
    if on_x11 && !renderer_chosen {
        std::env::set_var("WEBKIT_DMABUF_RENDERER_FORCE_SHM", "1");
    }
    if !on_x11 && std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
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
