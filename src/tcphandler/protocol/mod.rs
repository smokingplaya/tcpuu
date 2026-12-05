mod proto1;

// todo Protocol (TcpuuProtocol) trait

pub use proto1::TcpuuProtocolV1;

// сколько байтов уходит под
// обеспечивает 2^8 - 1 возможных вариаций версий, оч много крч
pub type ProtocolVersion = u8;

// чото типа конфига
pub const STABLE_PROTOCOL_VERSION: ProtocolVersion = 1;
pub const SUPPORTED_PROTOCOL_VERSIONS: [u8; 1] = [1];

#[derive(Debug, Clone)]
pub struct TcpHandlerProtocolData {
  current_protocol_version: ProtocolVersion,
  supported_procotol_versions: &'static [u8]
}

// constructor
impl TcpHandlerProtocolData {
  #[inline]
  #[must_use] // ⚞^◕⩊◕^⚟
  pub fn new() -> Self {
    Self {
      current_protocol_version: STABLE_PROTOCOL_VERSION,
      supported_procotol_versions: &SUPPORTED_PROTOCOL_VERSIONS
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
  pub fn supported_procotol_versions<'a>(&'a self) -> &'a [u8] { // а разрабам не обязательно знать што это статик ну тип
    self.supported_procotol_versions // ну оно по лайфтайму статик очевидно что оно покроет 'a
  }
}

// misc funcs
impl TcpHandlerProtocolData {
  pub fn is_protocol_supported(&self, version: ProtocolVersion) -> bool {
    self.supported_procotol_versions.contains(&version)
  }
}