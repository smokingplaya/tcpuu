use std::{io::Read, net::{IpAddr, SocketAddr, TcpListener, TcpStream}};
use crate::{packet::{Packet, TcpPacketReader, PacketStructure}, tcphandler::protocol::{ProtocolVersion, TcpHandlerProtocolData}};

mod protocol;

pub(crate) use protocol::TcpuuProtocol;

pub struct TcpHandler {
  addr: IpAddr,
  listener: TcpListener,
  protocol: TcpHandlerProtocolData,
  reader: TcpPacketReader
}

impl TcpHandler {
  #[inline]
  #[must_use]
  pub fn new(addr: IpAddr, port: u16) -> std::io::Result<Self> {
    let listener = TcpListener::bind((addr, port))?;

    Ok(Self {
      addr,
      listener,
      protocol: TcpHandlerProtocolData::new(),
      reader: TcpPacketReader::new()
    })
  }
}

impl TcpHandler {
  #[inline]
  pub fn register_packet_type(
    &mut self,
    packet_name: &str,
    packet_structure: PacketStructure
  ) -> Option<PacketStructure> {
    self.reader.register_packet_type(packet_name, packet_structure)
  }

  #[inline]
  pub fn get_packet_type(&self, packet_name: &str) -> Option<&PacketStructure> {
    self.reader.get_packet_type(packet_name)
  }
}

impl TcpHandler {
  #[inline]
  pub fn serve(&mut self) -> std::io::Result<Packet> {
    match self.listener.accept() {
      Ok((socket, _)) => self.handle_connection(socket),
      Err(e) => Err(e)
    }
  }
}

impl TcpHandler {
  fn handle_connection(&mut self, mut socket: TcpStream) -> std::io::Result<Packet> {
    let peer_addr = socket.peer_addr()?;

    log::trace!("new tcp connection {peer_addr} estabilished successfully");

    let protocol_version = self.check_protocol_version(&mut socket, &peer_addr)?; // todo сделать сдвиг на 1 байт вправо ибо мы ну прочитали уже 1 байт ну бля

    log::trace!("client {peer_addr} using protocol version {protocol_version}");

    let protocol = *self.protocol.get_instance(protocol_version)
      .ok_or(std::io::Error::from(std::io::ErrorKind::Unsupported))?;

    let packet = self.reader.read(protocol, socket)?;

    Ok(packet)
  }

  // 
  fn check_protocol_version(
    &self,
    socket: &mut TcpStream,
    peer_addr: &SocketAddr
  ) -> std::io::Result<ProtocolVersion> {
    // начальный первый байт всегда уходит под версию протокола
    // што обеспечиваем нам где-то ну где-то примерно ближе к 256-1 (-1 уходит потомушто 0 как версию использовать кринж ик) возможным версиям
    // што очевидно много ദ്ദി˙∇˙)ว очень 
    let mut protocol_version_buf = [0u8; 1]; // b'0'
    socket.read(&mut protocol_version_buf)?;

    let protocol_version = u8::from(protocol_version_buf[0]);

    if !self.protocol.is_protocol_supported(protocol_version) {
      // todo close connection with error
      log::error!("connection {peer_addr} failed: protocol version '{protocol_version}' unsupported");

      return Err(std::io::Error::from(std::io::ErrorKind::Unsupported))
    }

    Ok(protocol_version)
  }
}