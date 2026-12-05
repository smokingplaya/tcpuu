use std::{collections::HashMap, io::Read, net::{IpAddr, TcpListener, TcpStream}};
use crate::{packet::PacketStructure, tcphandler::protocol::TcpHandlerProtocolData};

mod protocol;

// mod buffer;

#[derive(Debug)]
pub struct TcpHandler {
  addr: IpAddr,
  listener: TcpListener,
  known_packet_types: HashMap<String, PacketStructure>, // registered packet types
  protocol_data: TcpHandlerProtocolData
}

impl TcpHandler {
  #[inline]
  #[must_use]
  pub fn new(addr: IpAddr, port: u16) -> std::io::Result<Self> {
    let listener = TcpListener::bind((addr, port))?;

    Ok(Self {
      addr,
      listener,
      known_packet_types: HashMap::with_capacity(16),
      protocol_data: TcpHandlerProtocolData::new()
    })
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
    let peer_addr = socket.peer_addr()?;

    log::trace!("new tcp connection {peer_addr} estabilished successfully");

    // начальный первый байт всегда уходит под версию протокола
    // што обеспечиваем нам где-то ну где-то примерно ближе к 256-1 (-1 уходит потомушто 0 как версию использовать кринж ик) возможным версиям
    // што очевидно много ദ്ദി˙∇˙)ว очень 
    let mut protocol_version_buf = [0u8; 1]; // b'0'
    socket.read(&mut protocol_version_buf)?;

    let protocol_version = u8::from(protocol_version_buf[0]);

    if !self.protocol_data.is_protocol_supported(protocol_version) {
      // todo close connection with error
      log::error!("connection {peer_addr} failed: protocol versionh '{protocol_version}' unsupported")
    }

    Ok(())
  }
}