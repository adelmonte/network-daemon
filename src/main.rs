//! network-daemon — a network manager that drives iwd for Wi-Fi and
//! configures everything else itself over netlink. Clients (network-tui and
//! its `status`/`up`/`down` commands) talk to it over a Unix socket.

mod daemon;
mod proto;

use clap::Parser;

#[derive(Parser, Debug)]
#[command(name = "network-daemon", version, about = "Network manager daemon: Wi-Fi via iwd, Ethernet, WireGuard, OpenVPN")]
struct Cli {
    /// Write a newline to this file descriptor once the socket is up
    #[arg(long, value_name = "FD")]
    ready_fd: Option<i32>,
    /// Verbose logging
    #[arg(short, long)]
    verbose: bool,
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    let cli = Cli::parse();
    tracing_subscriber::fmt()
        .with_max_level(if cli.verbose { tracing::Level::DEBUG } else { tracing::Level::INFO })
        .with_target(false)
        .with_ansi(false)
        .without_time()
        .with_writer(std::io::stderr)
        .init();
    daemon::run(cli.ready_fd).await
}
