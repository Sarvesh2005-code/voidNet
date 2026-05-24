use anyhow::Result;

#[cfg(target_os = "linux")]
pub fn setup_tun(_target_subnet: &str) -> Result<tun::AsyncDevice> {
    let mut config = tun::Configuration::default();
    config
        .address((10, 0, 0, 2))
        .netmask((255, 255, 255, 0))
        .destination((10, 0, 0, 1))
        .mtu(1300)
        .up();

    config.platform(|config| {
        config.packet_information(false); // We want raw IP packets without PI header
    });

    let dev = tun::create_as_async(&config)?;
    tracing::info!("TUN interface created on Linux.");
    // Manual routing step would go here (e.g., ip route add target_subnet dev tun0)
    Ok(dev)
}

#[cfg(not(target_os = "linux"))]
pub fn setup_tun(_target_subnet: &str) -> Result<tun::AsyncDevice> {
    let mut config = tun::Configuration::default();
    config
        .address((10, 0, 0, 2))
        .netmask((255, 255, 255, 0))
        .mtu(1300)
        .up();

    let dev = tun::create_as_async(&config)?;
    tracing::info!("TUN interface created (Non-Linux).");
    Ok(dev)
}
