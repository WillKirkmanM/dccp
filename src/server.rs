use std::net::UdpSocket;

use crate::{DccpHeader, PacketType, DCCP_PORT, SERVER_ADDR};

pub fn serve() -> std::io::Result<()> {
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
        println!("Server is now in OPEN state.");
    } else {
        eprintln!("Invalid ACK received. Closing connection.");
    }

    Ok(())
}