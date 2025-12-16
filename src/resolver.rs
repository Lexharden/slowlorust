use std::net::SocketAddr;
use tokio::net::lookup_host;

pub async fn resolve_target(target: &str) -> Result<Vec<SocketAddr>, Box<dyn std::error::Error + Send + Sync>> {
    // Intentar parsear directamente como SocketAddr
    if let Ok(addr) = target.parse::<SocketAddr>() {
        return Ok(vec![addr]);
    }

    // Resolver DNS
    let addrs: Vec<SocketAddr> = lookup_host(target).await?.collect();

    if addrs.is_empty() {
        return Err(format!("Could not resolve: {}", target).into());
    }

    Ok(addrs)
}