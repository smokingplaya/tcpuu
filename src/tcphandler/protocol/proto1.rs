use crate::tcphandler::protocol::{ProtocolVersion, JunkXProtocol};

pub struct JunkXProtocolV1;

impl JunkXProtocol for JunkXProtocolV1 {
  #[inline]
  fn version(&self) -> ProtocolVersion {
    1
  }

  // todo возвращать или обновлять по ссылке
  //  * указатель на последний байт строки в `bytes`
  fn serialize_packet_name(&self, bytes: &[u8]) -> std::io::Result<String> {
    let cursor = bytes.iter().enumerate()
      .find(|(_, char)| **char == b'\0')
      .map(|(pos, _)| pos)
      .ok_or(std::io::Error::from(std::io::ErrorKind::InvalidData))?;

    let string = String::from_utf8(bytes[0..cursor].to_vec())
      .map_err(|_| std::io::Error::from(std::io::ErrorKind::InvalidData))?;

    Ok(string)
  }
}