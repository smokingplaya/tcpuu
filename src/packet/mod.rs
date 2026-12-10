mod builder;
mod field;
mod reader;

pub use field::PacketFieldType;
pub use builder::PacketStructureBuilder;
pub use reader::TcpPacketReader;

use std::{collections::BTreeMap, net::TcpStream, ops::ControlFlow};
use crate::tcphandler::JunkXProtocol;

pub struct Packet {
  name: String,
  stream: TcpStream,
  fields: PacketFieldsInternal
}

pub(super) type PacketFieldsInternal = BTreeMap<String, String>;

impl Packet {
  pub fn name(&self) -> &String {
    &self.name
  }

  pub fn read(&self, field: &str) -> Option<&String> {
    self.fields.get(field)
  }
}

#[derive(Clone, Debug)]
pub(crate) struct PacketStructureFieldWrapper {
  field_type: PacketFieldType,
  is_optional: bool
}

// map with order saving
// ideal
pub(super) type PacketStructureFieldsInternal = BTreeMap<String, PacketStructureFieldWrapper>;

///
#[derive(Clone, Debug)]
pub struct PacketStructure {
  fields: PacketStructureFieldsInternal
}

impl PacketStructure {
  pub fn new(fields: PacketStructureFieldsInternal) -> Self {
    Self { fields }
  }
}

impl PacketStructure {
  pub fn serialize(&self, protocol: &dyn JunkXProtocol, buffer: &[u8], buffer_actual_len: usize) -> ControlFlow<Packet> {
    todo!()
  }
}