mod engine;
mod tun_setup;

use clap::Parser;
use tracing::{info, Level};
use tracing_subscriber::FmtSubscriber;
use anyhow::Result;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Relay Server IP address
    #[arg(short, long)]
    server: String,

    /// 32-byte Pre-Shared Key
    #[arg(short, long, default_value = "default_key_must_be_32_bytes_long")]
    key: String,

    /// Target subnet to route through the tunnel
    #[arg(short = 'd', long, default_value = "8.8.8.8/32")]
    target: String,

    /// Max random delay between packets (in milliseconds) to evade DPI
    #[arg(short, long, default_value_t = 0)]
    jitter: u64,

    /// Max random padding (in bytes) added to each packet to evade size analysis
    #[arg(short, long, default_value_t = 0)]
    padding: usize,
}

#[tokio::main]
async fn main() -> Result<()> {
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .finish();
    tracing::subscriber::set_global_default(subscriber)?;

    let args = Args::parse();
    info!("Starting VoidNet Client... Connecting to {}", args.server);

    let key_bytes = {
        let mut b = [0u8; 32];
        let arg_bytes = args.key.as_bytes();
        let len = arg_bytes.len().min(32);
        b[..len].copy_from_slice(&arg_bytes[..len]);
        b
    };

    let tun_device = tun_setup::setup_tun(&args.target)?;
    engine::run(tun_device, args.server, key_bytes, args.jitter, args.padding).await?;

    Ok(())
}
