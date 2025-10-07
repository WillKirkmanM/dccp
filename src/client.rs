use std::net::UdpSocket;

use crate::{DccpHeader, PacketType, DCCP_PORT, SERVER_ADDR};

#[allow(dead_code)]
pub fn request() -> std::io::Result<()> {
    // Bind to any available local port.
    let socket = UdpSocket::bind("127.0.0.1:0")?;
    let client_port = socket.local_addr()?.port();
    let server_addr = format!("{}:{}", SERVER_ADDR, DCCP_PORT);

    println!("DCCP Client starting from port {}", client_port);

    // --- State: REQUEST ---
    let client_seq = 42; // Client picks an initial sequence number.
    let request_header = DccpHeader {
        src_port: client_port,
        dst_port: DCCP_PORT,
        packet_type: PacketType::Request,
        seq_num: client_seq,
        ack_num: 0, // No ack number in the first request.
    };

    // 1. Send the DCCP-Request to the server.
    println!("\nSending DCCP-Request to {}", server_addr);
    socket.send_to(&request_header.to_bytes(), &server_addr)?;
    println!("-> Sent Packet: {:?}", request_header);

    // --- State: RESPOND (waiting for response) ---
    let mut buf = [0u8; 1024];
    // 2. Wait for the server's DCCP-Response.
    let (num_bytes, _) = socket.recv_from(&mut buf)?;
    let response_header = DccpHeader::from_bytes(&buf[..num_bytes])?;
    println!("\nReceived {} bytes from server", num_bytes);
    println!("-> Received Packet: {:?}", response_header);
    
    // 3. Validate the response.
    if response_header.packet_type != PacketType::Response || response_header.ack_num != client_seq {
        eprintln!("Invalid DCCP-Response. Aborting.");
        return Ok(());
    }

    // --- State: OPEN ---
    println!("\nValid DCCP-Response received. Sending final DCCP-Ack...");
    let ack_header = DccpHeader {
        src_port: client_port,
        dst_port: DCCP_PORT,
        packet_type: PacketType::Ack,
        seq_num: client_seq, // Continue with our sequence number
        ack_num: response_header.seq_num, // Acknowledge the server's sequence number
    };

    // 4. Send the final DCCP-Ack.
    socket.send_to(&ack_header.to_bytes(), &server_addr)?;
    println!("-> Sent Packet: {:?}", ack_header);

    println!("\nConnection Established! Handshake complete.");
    println!("Client is now in OPEN state.");
    
    Ok(())
}