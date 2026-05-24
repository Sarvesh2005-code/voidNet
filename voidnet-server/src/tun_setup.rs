use anyhow::Result;

#[cfg(target_os = "linux")]
pub fn setup_tun() -> Result<tun::AsyncDevice> {
    let mut config = tun::Configuration::default();
    config
        .address((10, 0, 0, 1))
        .netmask((255, 255, 255, 0))
        .mtu(1300)
        .up();

    config.platform(|config| {
        config.packet_information(false);
    });

    let dev = tun::create_as_async(&config)?;
    tracing::info!("TUN interface created on Linux.");
    Ok(dev)
}

#[cfg(not(target_os = "linux"))]
pub fn setup_tun() -> Result<tun::AsyncDevice> {
    let mut config = tun::Configuration::default();
    config
        .address((10, 0, 0, 1))
        .netmask((255, 255, 255, 0))
        .mtu(1300)
        .up();

    let dev = tun::create_as_async(&config)?;
    tracing::info!("TUN interface created (Non-Linux).");
    Ok(dev)
}
