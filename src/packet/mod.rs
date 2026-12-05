mod builder;
mod field;

use std::collections::BTreeMap;

pub use field::{PacketFieldType};
pub use builder::PacketStructureBuilder;

#[derive(Clone, Debug)]
struct PacketStructureFieldWrapper {
  field_type: PacketFieldType,
  is_optional: bool
}

// map with order saving
// ideal
pub(super) type PacketStructureFieldsInternal = BTreeMap<String, PacketStructureFieldWrapper>;

#[derive(Clone, Debug)]
pub struct PacketStructure {
  fields: PacketStructureFieldsInternal
}

impl PacketStructure {
  pub fn new(fields: PacketStructureFieldsInternal) -> Self {
    Self { fields }
  }
}