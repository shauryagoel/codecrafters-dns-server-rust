#[allow(unused_imports)]
#[allow(unused_variables)]
use std::net::UdpSocket;

struct Header {
    id: u16,
    qr: bool,
    opcode: [bool; 4],
    aa: bool,
    tc: bool,
    rd: bool,
    ra: bool,
    z: [bool; 3],
    rcode: [bool; 4],
    qdcount: u16,
    ancount: u16,
    nscount: u16,
    arcount: u16,
}
impl Header {
    pub fn new() -> Self {
        Self {
            id: 1234,
            qr: true,
            opcode: [false; 4],
            aa: false,
            tc: false,
            rd: false,
            ra: false,
            z: [false; 3],
            rcode: [false; 4],
            qdcount: 0,
            ancount: 0,
            nscount: 0,
            arcount: 0,
        }
    }
}

impl From<Header> for [u8; 12] {
    fn from(header: Header) -> Self {
        let mut output = [0; 12];
        output[0..2].clone_from_slice(&header.id.to_be_bytes()[..]);
        output[2] = (header.qr as u8) << 7;
        output[3] = 0;
        output[4..6].clone_from_slice(&header.qdcount.to_be_bytes()[..]);
        output[6..8].clone_from_slice(&header.ancount.to_be_bytes()[..]);
        output[8..10].clone_from_slice(&header.nscount.to_be_bytes()[..]);
        output[10..12].clone_from_slice(&header.arcount.to_be_bytes()[..]);
        output
    }
}

// struct Message {
//     header: Header,
// }

fn main() {
    let udp_socket = UdpSocket::bind("127.0.0.1:2053").expect("Failed to bind to address");
    let mut buf = [0; 512];

    loop {
        match udp_socket.recv_from(&mut buf) {
            Ok((size, source)) => {
                // println!("Received {} bytes from {}", size, source);
                let response_header = Header::new();
                let response: [u8; 12] = response_header.into();

                udp_socket
                    .send_to(&response, source)
                    .expect("Failed to send response");
            }
            Err(e) => {
                eprintln!("Error receiving data: {}", e);
                break;
            }
        }
    }
}
