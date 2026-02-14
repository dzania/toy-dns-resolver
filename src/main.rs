use crate::query::build_query;
use std::net::UdpSocket;

pub mod query;
pub mod types;

fn main() {
    let query = build_query("www.example.com", 1);
    let socket = UdpSocket::bind("0.0.0.0:0").expect("Failed to bind socket");
    let _ = socket.send_to(&query, "8.8.8.8:53");
    let _ = socket.recv_from(&mut [0u8; 512]);
}
