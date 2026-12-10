use std::{collections::HashMap, io::Read, net::TcpStream, ops::ControlFlow};
use crate::{packet::{Packet, PacketStructure}, tcphandler::JunkXProtocol};

pub const TCP_PACKET_SIZE: usize = 1024;

pub struct TcpPacketReader {
  recv_len: usize,
  // buffer for once read (recv)
  buffer: [u8; TCP_PACKET_SIZE],
  buffer_len: usize,
  // буфер который копит байты из нескольких пакетов
  shared_buffer: Vec<u8>,
  known_packet_types: HashMap<String, PacketStructure>, // registered packet types
}

// constructors
impl TcpPacketReader {
  #[inline]
  #[must_use]
  pub fn new() -> Self {
    Self::with_recv_len(TCP_PACKET_SIZE)
  }

  #[inline]
  #[must_use]
  pub fn with_recv_len(recv_len: usize) -> Self {
    Self {
      recv_len,
      buffer: [0; TCP_PACKET_SIZE],
      buffer_len: 0,
      shared_buffer: Vec::with_capacity(recv_len * 4), // up to 4 packets (4096) without ALLOCATIONS ╭∩╮( •̀_•́ )╭∩╮
      known_packet_types: HashMap::with_capacity(16),
    }
  }
}

// getters
impl TcpPacketReader {
  pub fn recv_len(&self) -> usize {
    self.recv_len
  }
}

impl TcpPacketReader {
  pub fn register_packet_type(
    &mut self,
    packet_name: &str,
    packet_structure: PacketStructure
  ) -> Option<PacketStructure> {
    self.known_packet_types.insert(packet_name.to_string(), packet_structure)
  }

  pub fn get_packet_type(&self, packet_name: &str) -> Option<&PacketStructure> {
    self.known_packet_types.get(packet_name)
  }
}

impl TcpPacketReader {
  pub fn read(
    &mut self,
    protocol: &dyn JunkXProtocol,
    mut stream: TcpStream
  ) -> std::io::Result<Packet> {
    let result_packet;
    let mut packet_name = None;

    self.buffer_len = 0;
    self.shared_buffer.clear();

    loop {
      self.read_chunk(&mut stream)?;

      if packet_name.is_none() {
        packet_name = Some(protocol.serialize_packet_name(&self.buffer)?);
      }

      let name = packet_name.as_ref().unwrap();

      log::trace!("client {} sended message '{name}'", stream.peer_addr()?);

      let packet_struct = self.get_packet_type(name)
        .ok_or(std::io::Error::from(std::io::ErrorKind::Unsupported))?;

      match packet_struct.serialize(protocol, &self.buffer, self.buffer_len) {
        ControlFlow::Break(packet) => {
          result_packet = packet;
          break
        },
        // continue receiving bytes
        ControlFlow::Continue(_) => continue
      }
    }

    Ok(result_packet)
  }
}

impl TcpPacketReader {
  // ▶︎ •၊၊||၊|။||||| 0:10
  fn read_chunk(&mut self, stream: &mut TcpStream) -> std::io::Result<()> {
    // iknowwhatimdoing Ltd. ( ͠° ͟ʖ ͡°)
    // self.buffer.fill(0); ( ͡• _•) поц мы перетираем байты и меняем buffer_len на актуальный так што это лишние операции
    self.buffer_len = stream.read(&mut self.buffer)?;
    self.shared_buffer.extend_from_slice(&self.buffer[..self.buffer_len]);

    Ok(())
  }
}