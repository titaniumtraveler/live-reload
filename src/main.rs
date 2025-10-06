use axum::Router;
use clap::Parser;
use notify::{Event, EventKind, Watcher};
use std::{
    env,
    net::{IpAddr, Ipv4Addr, SocketAddr},
    path::{Path, PathBuf},
};
use tower_http::services::ServeDir;
use tower_livereload::LiveReloadLayer;

const DEFAULT_ADDR: SocketAddr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(0, 0, 0, 0)), 3000);

#[derive(Debug, Parser)]
struct Cli {
    #[arg(default_value_t = DEFAULT_ADDR)]
    addr: SocketAddr,
    #[arg(short,long, default_value = env::current_dir().unwrap().into_os_string())]
    path: PathBuf,
}

// Serves directory and live reloads it on save
// <https://github.com/leotaku/tower-livereload/blob/master/examples/axum-in-process/src/main.rs>
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let Cli { addr, path } = Cli::parse();
    let livereload = LiveReloadLayer::new();
    let reloader = livereload.reloader();
    let app = Router::new()
        .nest_service("/", ServeDir::new(Path::new(&path)))
        .layer(livereload);

    let mut watcher = notify::recommended_watcher(move |res| match res {
        Ok(Event { kind, paths, .. }) => {
            eprintln!("\x1B[38;2;0;255;0mInfo\x1B[m: {kind:?}");
            for path in paths {
                eprintln!("    {}", path.display());
            }
            match kind {
                EventKind::Create(_) | EventKind::Modify(_) => reloader.reload(),
                _ => (),
            }
        }
        Err(err) => eprintln!("\x1B[38;2;255;0;0m Error\x1B[m: {err}"),
    })?;
    watcher.watch(Path::new(&path), notify::RecursiveMode::Recursive)?;

    axum::Server::bind(&addr)
        .serve(app.into_make_service())
        .await?;

    Ok(())
}
