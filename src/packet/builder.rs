use std::collections::BTreeMap;
use crate::packet::{PacketStructure, PacketStructureFieldWrapper, PacketStructureFieldsInternal, field::PacketFieldType};

#[derive(Clone, Debug)]
pub struct PacketStructureBuilder {
  fields: PacketStructureFieldsInternal
}

impl PacketStructureBuilder {
  pub fn new() -> Self {
    Self {
      fields: BTreeMap::new()
    }
  }
}

impl PacketStructureBuilder {
  pub fn field(mut self, name: &str, field_type: PacketFieldType, is_optional: bool) -> Self {
    self.fields.insert(name.to_string(), PacketStructureFieldWrapper { field_type, is_optional });
    self
  }
}

impl PacketStructureBuilder {
  #[inline]
  #[must_use]
  pub fn build(self) -> PacketStructure {
    PacketStructure::new(self.fields)
  }
}