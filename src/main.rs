use std::io::Cursor;
use byteorder::{BigEndian, ReadBytesExt, WriteBytesExt};
use std::net::UdpSocket;

pub mod client;
pub mod server;

pub const DCCP_PORT: u16 = 8675;
pub const SERVER_ADDR: &str = "127.0.0.1";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum PacketType {
    Request = 0,
    Response = 1,
    Data = 2,
    Ack = 3,
    // ... other types like Close, Reset, etc.
    Invalid = 255,
}

impl From<u8> for PacketType {
    fn from(val: u8) -> Self {
        match val {
            0 => PacketType::Request,
            1 => PacketType::Response,
            2 => PacketType::Data,
            3 => PacketType::Ack,
            _ => PacketType::Invalid,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct DccpHeader {
    pub src_port: u16,
    pub dst_port: u16,
    pub packet_type: PacketType,
    pub seq_num: u64, // Sequence number (48 bits in real DCCP)
    pub ack_num: u64,  // Acknowledgement number (48 bits in real DCCP)
}

impl DccpHeader {
    // We need 20 bytes for our simplified header.
    pub const SIZE: usize = 2 + 2 + 1 + 8 + 8;

    /// Serialises the header into a byte vector.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(Self::SIZE);
        bytes.write_u16::<BigEndian>(self.src_port).unwrap();
        bytes.write_u16::<BigEndian>(self.dst_port).unwrap();
        bytes.write_u8(self.packet_type as u8).unwrap();
        bytes.write_u64::<BigEndian>(self.seq_num).unwrap();
        bytes.write_u64::<BigEndian>(self.ack_num).unwrap();
        bytes
    }

    /// Deserialises a header from a byte slice.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, std::io::Error> {
        if bytes.len() < Self::SIZE {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "Not enough bytes for DccpHeader",
            ));
        }
        let mut reader = Cursor::new(bytes);
        let src_port = reader.read_u16::<BigEndian>()?;
        let dst_port = reader.read_u16::<BigEndian>()?;
        let packet_type = PacketType::from(reader.read_u8()?);
        let seq_num = reader.read_u64::<BigEndian>()?;
        let ack_num = reader.read_u64::<BigEndian>()?;

        Ok(DccpHeader {
            src_port,
            dst_port,
            packet_type,
            seq_num,
            ack_num,
        })
    }
}

fn main() -> std::io::Result<()> {
    // 1. Bind a UDP socket to listen for incoming connections.
    let listen_addr = format!("{}:{}", SERVER_ADDR, DCCP_PORT);
    let socket = UdpSocket::bind(&listen_addr)?;
    println!("DCCP Server listening on {}", listen_addr);

    let mut buf = [0u8; 1024];

    // --- State: LISTEN ---
    // 2. Wait for a DCCP-Request packet.
    let (num_bytes, src_addr) = socket.recv_from(&mut buf)?;
    println!("\nReceived {} bytes from {}", num_bytes, src_addr);

    let request_header = DccpHeader::from_bytes(&buf[..num_bytes])?;
    println!("-> Received Packet: {:?}", request_header);

    // 3. Validate the request.
    if request_header.packet_type != PacketType::Request {
        eprintln!("Expected a DCCP-Request, but got another packet type. Dropping.");
        return Ok(());
    }

    // --- State: RESPOND ---
    println!("\nValid DCCP-Request received. Sending DCCP-Response...");
    let server_seq = 100; // Server starts its own sequence number.

    let response_header = DccpHeader {
        src_port: DCCP_PORT,
        dst_port: request_header.src_port,
        packet_type: PacketType::Response,
        seq_num: server_seq,
        ack_num: request_header.seq_num, // Acknowledge the client's sequence number.
    };

    // 4. Send the DCCP-Response back to the client.
    socket.send_to(&response_header.to_bytes(), src_addr)?;
    println!("-> Sent Packet: {:?}", response_header);

    // --- State: OPEN (after receiving ACK) ---
    // 5. Wait for the final DCCP-Ack from the client.
    let (num_bytes, _) = socket.recv_from(&mut buf)?;
    let ack_header = DccpHeader::from_bytes(&buf[..num_bytes])?;
    println!("\nReceived {} bytes from {}", num_bytes, src_addr);
    println!("-> Received Packet: {:?}", ack_header);

    // 6. Validate the ACK.
    if ack_header.packet_type == PacketType::Ack && ack_header.ack_num == server_seq {
        println!("\nConnection Established! Handshake complete.");
        println!("Server Seq: {}, Client Seq: {}", server_seq, ack_header.seq_num);
        println!("Server is now in OPEN state (in a real implementation).");
    } else {
        eprintln!("Invalid ACK received. Closing connection.");
    }

    Ok(())
}