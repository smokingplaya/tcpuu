use std::net::IpAddr;
use anyhow::{Context, anyhow};
use crate::{packet::{PacketStructureBuilder, PacketFieldType}, tcphandler::TcpHandler};

mod packet;
mod tcphandler;

fn main() -> anyhow::Result<()> {
  env_logger::init();

  let args = std::env::args().collect::<Vec<String>>();
  let port = args.get(0)
    .context(anyhow!("server listener port (#1 argument) not provided"))?
    .parse::<u16>()
    .map_err(|e| anyhow!("invalid server listener port argument #1: {e}"))?;

  let ip = IpAddr::V4(format!("0.0.0.0").parse()?);
  let mut server_instance = TcpHandler::new(ip, port)?;

  //
  let packet_type = PacketStructureBuilder::new()
    .field("name", PacketFieldType::String, true)
    .build();

  dbg!(&packet_type);

  loop {
    if let Err(err) = server_instance.serve() {
      log::error!("TcpHandler runtime error: {err}");
      continue;
    }
  }
}