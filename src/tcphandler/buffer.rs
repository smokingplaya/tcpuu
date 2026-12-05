pub const TCP_PACKET_LENGTH: usize = 1024;

/// TCP 
pub struct TcpHandlerBuffer {
  packet_buffer: Vec<u8>,
  current_packet: Option<String>,
}

impl TcpHandlerBuffer {
  pub fn new() -> Self {
    Self {
      packet_buffer: Vec::with_capacity(TCP_PACKET_LENGTH * 4), // allocating memory for approx 4 packets initially
      current_packet: None
    }
  }
}