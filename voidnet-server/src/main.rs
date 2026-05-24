mod engine;
mod tun_setup;

use clap::Parser;
use tracing::{info, Level};
use tracing_subscriber::FmtSubscriber;
use anyhow::Result;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// 32-byte Pre-Shared Key
    #[arg(short, long, default_value = "default_key_must_be_32_bytes_long")]
    key: String,

    /// Interface to bind to (e.g. 0.0.0.0)
    #[arg(short, long, default_value = "0.0.0.0")]
    bind: String,
}

#[tokio::main]
async fn main() -> Result<()> {
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .finish();
    tracing::subscriber::set_global_default(subscriber)?;

    let args = Args::parse();
    info!("Starting VoidNet Server...");

    let key_bytes = {
        let mut b = [0u8; 32];
        let arg_bytes = args.key.as_bytes();
        let len = arg_bytes.len().min(32);
        b[..len].copy_from_slice(&arg_bytes[..len]);
        b
    };

    let tun_device = tun_setup::setup_tun()?;
    engine::run(tun_device, args.bind, key_bytes).await?;

    Ok(())
}
