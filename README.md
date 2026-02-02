# Sentinel-RS: Async Bitcoin P2P Monitor

![Rust](https://img.shields.io/badge/Language-Rust-orange.svg)
![Tokio](https://img.shields.io/badge/Async-Tokio-blue.svg)
![Bitcoin](https://img.shields.io/badge/Protocol-Bitcoin_Core-grey.svg)
![License](https://img.shields.io/badge/License-MIT-green.svg)

**Sentinel-RS** is a high-performance, asynchronous network monitor that connects directly to the Bitcoin P2P network. Unlike RPC-based tools that query a local node, Sentinel-RS speaks the raw **Bitcoin Wire Protocol** over TCP.

It establishes a handshake with random nodes on the global network, maintains a persistent connection via `Ping/Pong` keep-alives, and listens for real-time `Inventory` (Inv) vectors—allowing you to see transaction and block propagation milliseconds before they appear on block explorers.

---

## 🚀 Features

* **Bare-Metal Networking**: Implements the Bitcoin handshake (`Version` -> `Verack`) from scratch using raw TCP streams.
* **Asynchronous I/O**: Built on **Tokio**, allowing the monitor to handle keep-alives and data streams concurrently without blocking.
* **Live Traffic Monitoring**: Decodes `Inv` messages to show real-time transactions (`MSG_TX`) and block announcements (`MSG_BLOCK`).
* **Automatic Keep-Alive**: autonomously handles `Ping` challenges from the connected node to prevent disconnection.

---

## 🛠️ Technical Architecture

The tool operates as a "Leech" node (SPV-like) with the following lifecycle:

1.  **DNS Seed Resolution**: Queries `seed.bitcoin.sipa.be` to discover active IP addresses.
2.  **Handshake**:
    * Sends `VersionMessage` (Protocol 70016).
    * Waits for `Verack`.
3.  **Event Loop**:
    * **Magic Byte Validation**: Ensures packets belong to Bitcoin Mainnet (`0xF9BEB4D9`).
    * **Payload Decoding**: deserializes packet headers and payloads securely.
    * **Concurrency**: Uses `tokio::io` to read the TCP stream asynchronously.

---

## 📦 Installation & Usage

### 1. Prerequisites
You need **Rust** installed.
```bash
curl --proto '=https' --tlsv1.2 -sSf [https://sh.rustup.rs](https://sh.rustup.rs) | sh

```

### 2. Setup

```bash
git clone [https://github.com/YOUR_USERNAME/sentinel-rs.git](https://github.com/YOUR_USERNAME/sentinel-rs.git)
cd sentinel-rs

```

### 3. Run

```bash
cargo run

```

---

## 🔧 Advanced Configuration

**Enable "Firehose" Mode:**
By default, `relay` is set to `false` to save bandwidth (only blocks and big announcements). To see **every single transaction** on the network (5-10/sec), modify `src/main.rs`:

```rust
// In build_version_message()
relay: true, // Change from false to true

```

---

## ⚠️ Troubleshooting

**"It hangs at 'Initiating Handshake'..."**

* **Cause**: The Bitcoin network is permissionless. Many nodes are busy, syncing, or configured to ignore new peers.
* **Fix**: Press `Ctrl + C` and run `cargo run` again. This forces a DNS re-resolution to find a new, friendlier node.
