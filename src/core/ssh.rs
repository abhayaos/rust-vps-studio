use super::connection::Server;
use std::{io::Read, net::{TcpStream, ToSocketAddrs}, time::Duration};
use ssh2::{Session, HashType};
pub fn execute(server: Server, command: String) -> Result<String, Box<dyn std::error::Error>> {
    let port: u16 = server.port.parse()?;
    let addr = (server.host.as_str(), port).to_socket_addrs()?.next().ok_or("Host not found")?;
    let tcp = TcpStream::connect_timeout(&addr, Duration::from_secs(10))?;
    let mut session = Session::new()?;
    session.set_tcp_stream(tcp);
    session.set_timeout(15000);
    session.handshake()?;
    let hash = session.host_key_hash(HashType::Sha256).ok_or("No host key")?;
    let fingerprint = hash.iter().map(|b| format!("{b:02x}")).collect::<Vec<_>>().join(":");
    if !fingerprint.eq_ignore_ascii_case(server.fingerprint.trim()) {
        return Err(format!("Host key not verified. Presented SHA256 hex: {fingerprint}. Verify independently before entering it.").into());
    }
    session.userauth_password(&server.user, &server.password)?;
    let mut channel = session.channel_session()?;
    channel.handle_extended_data(ssh2::ExtendedData::Merge)?;
    channel.exec(&command)?;
    let mut output = String::new();
    channel.read_to_string(&mut output)?;
    channel.wait_close()?;
    Ok(format!("{output}\nExit status: {}", channel.exit_status()?))
}
