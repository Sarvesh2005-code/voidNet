# 📖 VoidNet Handbook: The ICMP Ghost Protocol Guide

Welcome to the VoidNet Handbook. This guide is designed to help you deploy, configure, and troubleshoot the VoidNet ICMP Tunneling protocol.

## 1. Prerequisites
VoidNet relies on **Raw Sockets** and **Virtual Network Interfaces (TUN)** to perform its magic. 
* **Server**: A Linux VPS (Ubuntu/Debian recommended) with a public IP.
* **Client**: A Linux, Windows, or macOS machine.
* **Privileges**: You **must** run both the client and server as `root` (Linux/macOS) or `Administrator` (Windows).

## 2. Server Deployment Guide
The server acts as your proxy, unpacking your pings and forwarding them to the internet.

1. SSH into your VPS.
2. Clone the VoidNet repository and build the server:
   ```bash
   git clone https://github.com/Sarvesh2005-code/voidNet.git
   cd voidNet
   cargo build --release --bin voidnet-server
   ```
3. Enable IP Forwarding so the decrypted traffic can leave the server:
   ```bash
   sudo sysctl -w net.ipv4.ip_forward=1
   ```
4. Set up NAT (Network Address Translation) using iptables:
   ```bash
   sudo iptables -t nat -A POSTROUTING -s 10.0.0.0/24 -j MASQUERADE
   ```
5. Run the server daemon:
   ```bash
   sudo ./target/release/voidnet-server --key "your_secret_32_byte_key_here!!!!!"
   ```

## 3. Client Deployment Guide
The client intercepts your local traffic and wraps it in Pings.

1. Clone the repository on your local machine:
   ```bash
   git clone https://github.com/Sarvesh2005-code/voidNet.git
   cd voidNet
   cargo build --release --bin voidnet-client
   ```
2. Run the client daemon:
   ```bash
   sudo ./target/release/voidnet-client \
       --server <VPS_PUBLIC_IP> \
       --key "your_secret_32_byte_key_here!!!!!" \
       --target 8.8.8.8/32 \
       --jitter 10 \
       --padding 50
   ```
   *(On Windows, run this in an Administrator PowerShell).*

### What does `--target` do?
The target defines which IP addresses will be routed through the VoidNet tunnel.
* `--target 8.8.8.8/32`: Only traffic going to Google's DNS will be tunneled (Great for testing).
* `--target 0.0.0.0/0`: **All** internet traffic leaving your machine will be tunneled through ICMP. 

## 4. Evading Deep Packet Inspection (DPI)
VoidNet includes steganography tools to hide its behavior.
* **`--jitter <MS>`**: DPI systems often look for ping floods (e.g., exactly 1 ping every 50ms). Jitter adds a random delay between 0 and X milliseconds to make the traffic look like a human typing or a natural diagnostic tool.
* **`--padding <BYTES>`**: Encrypted traffic size can sometimes give away what you are doing. Padding injects random noise bytes into the packet to obscure its true length.

## 5. Troubleshooting
* **"Permission Denied"**: You forgot to run with `sudo` or as Administrator.
* **"Cannot resolve DNS"**: When tunneling all traffic (`0.0.0.0/0`), ensure your local DNS server (e.g., `1.1.1.1`) is accessible through the tunnel, or manually set your DNS to `1.1.1.1`.
* **No internet on Client, but pings are sending**: You likely forgot to configure `iptables` NAT on the server. Run step #4 in the Server Deployment Guide.
