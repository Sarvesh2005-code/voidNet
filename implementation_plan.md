# VoidNet (The ICMP Ghost Protocol)

VoidNet is an encrypted overlay network that tunnels a complete internet connection entirely through standard Ping packets (ICMP). It is designed to bypass captive portals, strict firewalls, and Deep Packet Inspection (DPI) by masquerading as standard network diagnostic traffic.

## User Review Required

- **Operating System Compatibility:** Intercepting local traffic and creating virtual network interfaces (TUN/TAP) behaves differently on Linux, Windows, and macOS. This plan assumes we will build the core protocol in Rust to be cross-platform, but the initial virtual interface setup might require OS-specific handling (e.g., `tun` on Linux, `wintun` on Windows). 
- **Root/Admin Privileges:** Both the client and server will require elevated privileges (root/administrator) to create TUN interfaces and bind to raw sockets to send/receive raw ICMP packets.

## Open Questions

1. **Target Platforms:** What are the primary operating systems you want to test the Client and the Server on first? (e.g., Client on Windows, Server on an Ubuntu VPS?)
2. **Authentication Setup:** For the MVP, is a Pre-Shared Key (PSK) sufficient for encrypting the traffic, or do you want a more complex handshake/session management system?
3. **Rust Preference:** Do you already have Rust installed, and are you comfortable with a multi-crate Rust workspace?

## Proposed Architecture

VoidNet will consist of two main components and a shared core, built using a Rust workspace for maximum performance, safety, and scalability.

### 1. The Client Daemon (`voidnet-client`)
- **Virtual Network Interface (TUN):** Creates a TUN interface (like a virtual ethernet cable) to intercept outbound local traffic.
- **Routing:** Modifies the OS routing table to direct targeted traffic through this TUN interface.
- **Packet Processor:** Reads raw IP packets from the TUN interface.
- **Encapsulator & Encryptor:** Encrypts the IP packet using a fast stream cipher (e.g., ChaCha20-Poly1305) and embeds it into the payload of an ICMP Echo Request.
- **Raw Socket Sender:** Sends the crafted ICMP packet to the Relay Server.
- **Receiver:** Listens for ICMP Echo Replies from the server, decrypts the payload, and injects the original IP packet back into the local OS via the TUN interface.

### 2. The Relay Server (`voidnet-server`)
- **Raw Socket Listener:** Listens for incoming ICMP Echo Requests on the external interface.
- **Decapsulator & Decryptor:** Extracts and decrypts the inner IP packet.
- **Virtual Network Interface (TUN):** Injects the decrypted IP packet into the server's network stack via a TUN interface.
- **NAT Routing:** Uses standard OS features (e.g., `iptables` or NAT rules) to forward the traffic to the actual internet.
- **Return Path:** Captures the response from the internet, encapsulates it in an ICMP Echo Reply, encrypts it, and sends it back to the client.

### 3. Core Protocol & Libraries (`voidnet-core`)
- **Async Runtime:** `tokio` for handling high-throughput, asynchronous packet processing.
- **Networking:** `tun` (or `wintun` for Windows) for interface setup, and `socket2` / `pnet` for raw ICMP manipulation.
- **Cryptography:** `chacha20poly1305` or `ring` for fast, secure authenticated encryption.

## Project Structure

We will use a Cargo workspace to keep the code organized and modular.

```text
voidnet/
├── Cargo.toml                (Workspace configuration)
├── voidnet-core/             (Shared logic: encryption, protocol definitions)
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs
│       ├── crypto.rs         (Encryption/Decryption logic)
│       └── packet.rs         (ICMP wrapper structures)
├── voidnet-client/           (Client daemon)
│   ├── Cargo.toml
│   └── src/
│       ├── main.rs
│       ├── tun_setup.rs      (Interface setup & OS routing)
│       └── engine.rs         (Main loop: read TUN -> encrypt -> send ICMP)
└── voidnet-server/           (Relay server)
    ├── Cargo.toml
    └── src/
        ├── main.rs
        ├── tun_setup.rs      (Interface setup & NAT configuration)
        └── engine.rs         (Main loop: read ICMP -> decrypt -> write TUN)
```

## Extra Features ("What else can I do in it?")

To make VoidNet the ultimate, robust circumvention tool, here are ideas we can implement in future phases:

1. **Ping Steganography (Obfuscation):** Smart firewalls might block ICMP if the payload size is consistently large or if the frequency is too high. We can implement "jitter" (randomized timing delay) and padding (randomized packet sizes) to make the traffic look like completely natural network diagnostics.
2. **Dynamic MTU Clamping:** Automatically adjust the Maximum Transmission Unit (MTU) so that our tunneled packets don't get too large and fragmented by routers along the way, ensuring reliable delivery.
3. **Session Multiplexing:** Allow multiple clients to connect to a single relay server simultaneously by utilizing the ICMP `Identifier` field as a unique session ID.
4. **Compression:** Implement lightweight compression (like LZ4) *before* encryption to reduce the ICMP payload size, significantly increasing throughput and streaming speed.
5. **Fallback Transports:** If ICMP is aggressively blocked, seamlessly fallback to DNS Tunneling (via TXT records).
6. **Web Dashboard:** A local web-based UI for the client to easily connect/disconnect, view real-time speeds, and monitor exactly how many "pings" have been sent.

## Verification Plan

### Automated Tests
- **Unit Tests:** Verify that encryption, decryption, and ICMP packet crafting in `voidnet-core` work flawlessly.
- **Integration Tests:** Simulate a client-server exchange in memory to ensure packets are wrapped and unwrapped correctly without needing real network interfaces.

### Manual Verification
1. **Local Loopback:** Run both the client and server locally. Route a test `curl` request through the VoidNet interface and ensure it resolves successfully.
2. **The "Wow" Demo:** Deploy the `voidnet-server` to a cloud VPS. On the client machine, create a local firewall rule that drops ALL outgoing TCP and UDP traffic (simulating a strict captive portal). Start VoidNet, open a browser, and verify we can load a 1080p YouTube video using only ICMP packets.
