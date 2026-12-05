use clap::Parser;
use std::net::SocketAddr;
use ubyte::ByteUnit;

#[derive(Debug, Parser)]
pub struct Args {
    #[clap(long)]
    #[clap(default_value = "127.0.0.1:8080")]
    pub listen: SocketAddr,

    /// Remote URL at which this service is installed; optional.
    ///
    /// It's used to prefix links shown to users, so that they know the entire
    /// download link at once instead of being shown just the randomized code.
    #[clap(long)]
    #[arg(value_parser = parse_remote)]
    pub remote: Option<String>,

    #[clap(long)]
    #[clap(default_value = "8GB")]
    #[arg(value_parser = parse_storage)]
    pub max_transfer_size: u64,

    #[clap(long)]
    #[clap(default_value = "1024")]
    pub max_connections: usize,
}

fn parse_remote(arg: &str) -> Result<String, String> {
    Ok(arg.trim_end_matches('/').to_owned())
}

fn parse_storage(arg: &str) -> Result<u64, String> {
    arg.parse::<ByteUnit>()
        .map(|u| u.as_u64())
        .map_err(|err| err.to_string())
}
