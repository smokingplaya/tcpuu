use crate::tcphandler::protocol::{ProtocolVersion, TcpuuProtocol};

pub struct TcpuuProtocolV1;

// todo impl Protocol (TcpuuProtocol) trait

impl TcpuuProtocol for TcpuuProtocolV1 {
  #[inline]
  fn version(&self) -> ProtocolVersion {
    1
  }
}