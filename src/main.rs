use std::net::IpAddr;
use anyhow::{Context, anyhow};
use crate::{packet::{PacketStructureBuilder, PacketFieldType}, tcphandler::TcpHandler};

mod packet;
mod tcphandler;

fn main() -> anyhow::Result<()> {
  env_logger::init();

  let args = std::env::args().collect::<Vec<String>>();
  let port = args.get(1)
    .context(anyhow!("server listener port (#1 argument) not provided"))?
    .parse::<u16>()
    .map_err(|e| anyhow!("invalid server listener port argument #1: {e}"))?;

  let ip = IpAddr::V4(format!("0.0.0.0").parse()?);
  let mut server_instance = TcpHandler::new(ip, port)?;

  //
  let example_packet_type = PacketStructureBuilder::new()
    .field("name", PacketFieldType::String, true)
    .build();

  log::debug!("example_packet_type = {example_packet_type:?}");

  server_instance.register_packet_type("SacredPacket", example_packet_type);

  loop {
    let packet = match server_instance.serve() {
      Ok(packet) => packet,
      Err(err) => {
        log::error!("TcpHandler runtime error: {err}");
        continue
      }
    };

    match packet.name().as_str() {
      "SacredPacket" => {},
      _ => unreachable!()
    }
  }
}