<div align="center">
  <h1>👻 VoidNet</h1>
  <p><strong>The ICMP Ghost Protocol. Unstoppable network tunneling through pure Ping packets.</strong></p>
  
  [![Rust](https://img.shields.io/badge/Made_with-Rust-orange?style=for-the-badge&logo=rust)](#)
  [![License](https://img.shields.io/badge/License-MIT-blue?style=for-the-badge)](#)
  [![Cross Platform](https://img.shields.io/badge/Platform-Linux%20%7C%20Windows%20%7C%20macOS-lightgrey?style=for-the-badge)](#)

  <p><i>Bypass captive portals, strictly firewalled corporate networks, and authoritarian ISPs by disguising your entire internet connection as standard network diagnostic traffic.</i></p>
</div>

<br>

## 🚀 What is VoidNet?
Strict network environments often use Deep Packet Inspection (DPI) to instantly kill standard VPN connections (OpenVPN, WireGuard) and block all outbound TCP/UDP ports. However, they almost always leave ICMP (Ping) open for diagnostic purposes.

VoidNet intercepts your machine's outgoing IP traffic, wraps it inside highly optimized, encrypted **ICMP Echo Requests**, and sends it to a relay server. The server unpacks it, sends it to the internet, and returns the response wrapped in **ICMP Echo Replies**. 

To the network administrator, it just looks like you're aggressively pinging a server. To you, it's a seamless 1080p YouTube stream.

## ✨ Features
* 🔒 **Military-Grade Crypto**: Built-in `ChaCha20-Poly1305` authenticated encryption ensures your traffic cannot be read or tampered with.
* 🥷 **Ping Steganography**: Built-in `--jitter` and `--padding` support! Randomize packet sizes and transmission timing to evade sophisticated DPI systems looking for ping-floods.
* ⚡ **Blazing Fast**: Written purely in Rust using `tokio` for async I/O. Achieves near-native speeds with minimal overhead.
* 🛡️ **NAT Traversal**: Seamlessly handles multiple clients behind the same NAT router using encrypted payload authentication.
* 🌐 **Dynamic MTU Clamping**: Virtual network interfaces are automatically clamped to an MTU of 1300 to prevent ICMP packet fragmentation across the internet.
* 🎒 **Dependency-Lite**: Zero reliance on bloated C-libraries like `libpcap`/`WinPcap` for packet injection. VoidNet manually crafts raw ICMP headers for true cross-platform portability.

## 🛠️ Architecture
```text
[ Your Laptop ]                         [ Strict Firewall ]                           [ VoidNet Relay Server ]
  ┌─────────┐                                                                             ┌─────────┐
  │ Browser │ ── TCP ──┐                                                               ┌──│ Internet│
  └─────────┘          ▼                                                               │  └─────────┘
                 (TUN Interface)                                                       │ (TUN Interface)
                       │                                                               ▼       ▲
  ┌─────────┐          │   Encrypted IP Packet                               ┌─────────┐       │
  │ VoidNet │ ◄────────┘   inside ICMP Ping                                  │ VoidNet │ ──────┘
  │ Client  │ ─────────────────────────────────► ( DROP TCP/UDP ) ─────────► │ Server  │
  └─────────┘                  ICMP              ( ALLOW ICMP   )            └─────────┘
```

## ⚙️ Usage

> **Note**: Both the client and server must be run with `root` or `Administrator` privileges in order to bind to raw sockets and create virtual network interfaces.

### 1. The Relay Server
Run this on a VPS outside the restricted network (e.g., Ubuntu on DigitalOcean or AWS).
```bash
# Start the server daemon
sudo cargo run --release --bin voidnet-server -- --key "your_secret_32_byte_key_here!!!!!"

# Enable IP Forwarding & NAT so the TUN interface can reach the internet
sudo sysctl -w net.ipv4.ip_forward=1
sudo iptables -t nat -A POSTROUTING -s 10.0.0.0/24 -j MASQUERADE
```

### 2. The Client
Run this on your laptop inside the restricted network.
```bash
sudo cargo run --release --bin voidnet-client -- \
    --server <YOUR_VPS_PUBLIC_IP> \
    --key "your_secret_32_byte_key_here!!!!!" \
    --target 8.8.8.8/32 \
    --jitter 10 \
    --padding 50
```

* **`--target`**: The subnet you want to route through the tunnel. Set to `0.0.0.0/0` to route *all* your internet traffic through the pings!
* **`--jitter`**: Adds up to X milliseconds of random delay between packets (evades timing analysis).
* **`--padding`**: Appends up to X bytes of random noise to packets (evades size analysis).

## ⚠️ Disclaimer
VoidNet is built for educational and research purposes. Do not use this tool to violate the terms of service of your network provider. The authors are not responsible for any misuse.
