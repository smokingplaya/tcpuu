use std::{collections::HashMap, io::Read, net::{IpAddr, TcpListener, TcpStream}};
use anyhow::bail;

use crate::packet::PacketStructure;

// mod buffer;

#[derive(Debug)]
pub struct TcpHandler {
  addr: IpAddr,
  listener: TcpListener,
  known_packet_types: HashMap<String, PacketStructure>, // registered packet types
}

impl TcpHandler {
  #[inline]
  #[must_use]
  pub fn new(addr: IpAddr, port: u16) -> std::io::Result<Self> {
    let listener = TcpListener::bind((addr, port))?;

    Ok(Self { addr, listener, known_packet_types: HashMap::with_capacity(16) })
  }
}

impl TcpHandler {
  pub fn register_packet_type(
    &mut self,
    packet_name: String,
    packet_structure: PacketStructure
  ) -> Option<PacketStructure> {
    self.known_packet_types.insert(packet_name, packet_structure)
  }
}

impl TcpHandler {
  #[inline]
  pub fn serve(&mut self) -> std::io::Result<()> {
    match self.listener.accept() {
      Ok((socket, _)) => self.handle_connection(socket),
      Err(e) => Err(e)
    }
  }
}

impl TcpHandler {
  fn handle_connection(&mut self, mut socket: TcpStream) -> std::io::Result<()> {
    log::trace!("new tcp connection {} estabilished successfully", socket.peer_addr()?);

    Ok(())
  }
}