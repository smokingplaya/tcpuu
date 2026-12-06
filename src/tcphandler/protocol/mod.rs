mod proto1;

pub use proto1::TcpuuProtocolV1;

// сколько байтов уходит под
// обеспечивает 2^8 - 1 возможных вариаций версий, оч много крч
pub type ProtocolVersion = u8;

// чото типа конфига

// current primary protocol
pub const STABLE_PROTOCOL_VERSION: ProtocolVersion = 1;
pub static SUPPORTED_PROTOCOL_LIST: [&'static dyn TcpuuProtocol; 1] = [
  &TcpuuProtocolV1
];

#[derive(Clone)]
pub struct TcpHandlerProtocolData {
  current_protocol_version: ProtocolVersion,
  supported_procotol_versions: Vec<u8>,
  supported_protocols: &'static [&'static dyn TcpuuProtocol] // ❍⩊❍
}

// constructor
impl TcpHandlerProtocolData {
  #[inline]
  #[must_use] // ⚞^◕⩊◕^⚟
  pub fn new() -> Self {
    let supported_protocols = &SUPPORTED_PROTOCOL_LIST;
    let supported_procotol_versions = supported_protocols.iter()
      .map(|a| a.version())
      .collect();

    Self {
      current_protocol_version: STABLE_PROTOCOL_VERSION,
      supported_procotol_versions,
      supported_protocols
    }
  }
}

// getters
impl TcpHandlerProtocolData {
  #[inline]
  pub fn current_protocol(&self) -> ProtocolVersion {
    self.current_protocol_version
  }

  #[inline]
  pub fn supported_procotol_versions(&self) -> &[u8] {
    &self.supported_procotol_versions
  }

  pub fn get_instance(&self, protocol_version: ProtocolVersion) -> Option<&&dyn TcpuuProtocol> {
    self.supported_protocols.iter()
      .find(|p| p.version() == protocol_version)
  }
}

// misc funcs
impl TcpHandlerProtocolData {
  pub fn is_protocol_supported(&self, version: ProtocolVersion) -> bool {
    self.supported_procotol_versions.contains(&version)
  }
}

// todo Protocol (TcpuuProtocol) trait
pub trait TcpuuProtocol: Sync {
  fn version(&self) -> ProtocolVersion;

  /// Reads bytes of `TcpStream` and tries to find name of the packet client sent
  /// 
  /// ## Important
  /// You've got only ~1024 bytes to read, if you unable to find [null-terminator]() byte you should return error. \
  /// Obviously
  fn serialize_packet_name(&self, bytes: &[u8]) -> std::io::Result<String>;
}