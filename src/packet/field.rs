#[derive(Debug, Clone)]
pub enum PacketFieldType {
  String,
  U8,
  U16,
  U32,
  U64,
  U128,
  I8,
  I16,
  I32,
  I64,
  I128,
  F32,
  F64,
  F128,
  Bool
}