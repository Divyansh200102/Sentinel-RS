use bitcoin::p2p::message::{NetworkMessage, RawNetworkMessage};
use bitcoin::p2p::message_network::VersionMessage;
use bitcoin::p2p::message_blockdata::Inventory;
use bitcoin::p2p::ServiceFlags;
use bitcoin::p2p::address::Address;
use bitcoin::consensus::{Decodable, Encodable};
use bitcoin::Network;
use std::net::{SocketAddr, ToSocketAddrs};
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

const DNS_SEED: &str = "seed.bitcoin.sipa.be:8333";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("==========================================");
    println!("   SENTINEL-RS: Bitcoin P2P Monitor");
    println!("==========================================");

    let mut addrs_iter = DNS_SEED.to_socket_addrs()?;
    let peer_addr = match addrs_iter.next() {
        Some(addr) => addr,
        None => {
            eprintln!("Failed to resolve DNS seed.");
            return Ok(());
        }
    };
    println!("[+] Target Found: {}", peer_addr);

    let mut stream = TcpStream::connect(peer_addr).await?;
    println!("[+] Connected! Initiating Handshake...");

    let version_msg = build_version_message(peer_addr);
    send_message(&mut stream, NetworkMessage::Version(version_msg)).await?;

    loop {
        let mut header = [0u8; 24];
        if stream.read_exact(&mut header).await.is_err() {
            break;
        }

        let magic_bytes = &header[0..4];
        if magic_bytes != Network::Bitcoin.magic().to_bytes() {
            continue;
        }

        let command_bytes = &header[4..16];
        let command = String::from_utf8_lossy(command_bytes)
            .trim_matches(char::from(0))
            .to_string();

        let payload_len =
            u32::from_le_bytes(header[16..20].try_into().unwrap()) as usize;

        let mut payload_buf = vec![0u8; payload_len];
        stream.read_exact(&mut payload_buf).await?;

        match command.as_str() {
            "version" => {
                send_message(&mut stream, NetworkMessage::Verack).await?;
            }
            "verack" => {}
            "ping" => {
                if payload_buf.len() >= 8 {
                    let nonce =
                        u64::from_le_bytes(payload_buf[0..8].try_into().unwrap());
                    send_message(&mut stream, NetworkMessage::Pong(nonce)).await?;
                }
            }
            "inv" => {
                if let Ok(inv_vec) =
                    Vec::<Inventory>::consensus_decode(&mut &payload_buf[..])
                {
                    for item in inv_vec {
                        match item {
                            Inventory::Block(hash) => println!("{}", hash),
                            Inventory::Transaction(txid) => println!("{}", txid),
                            Inventory::WitnessTransaction(wtxid) => println!("{}", wtxid),
                            _ => {}
                        }
                    }
                }
            }
            "addr" => {}
            _ => {}
        }
    }

    Ok(())
}

fn build_version_message(address: SocketAddr) -> VersionMessage {
    let timestamp =
        SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() as i64;
    let services = ServiceFlags::NONE;
    let receiver = Address::new(&address, services);
    let sender = Address::new(&address, services);

    VersionMessage {
        version: 70016,
        services,
        timestamp,
        receiver,
        sender,
        nonce: 0,
        user_agent: "/Sentinel:0.1.0/".to_string(),
        start_height: 0,
        relay: false,
    }
}

async fn send_message(
    stream: &mut TcpStream,
    msg: NetworkMessage,
) -> Result<(), std::io::Error> {
    let raw = RawNetworkMessage::new(Network::Bitcoin.magic(), msg);

    let mut buffer = Vec::new();
    raw.consensus_encode(&mut buffer).unwrap();

    stream.write_all(&buffer).await?;
    stream.flush().await?;
    Ok(())
}
