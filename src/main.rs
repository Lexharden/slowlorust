mod cli;
mod stats;
mod http;
mod connection;
mod agent;
mod resolver;
mod tls;

use std::sync::{Arc, atomic::{AtomicBool, Ordering}};
use tokio::time::{sleep, Duration};
use clap::Parser;

use cli::Args;
use stats::Stats;

#[tokio::main]
async fn main() {
    let args = Arc::new(Args::parse());

    // Resolver target (DNS + IPv6)
    let addrs = match resolver::resolve_target(&args.target).await {
        Ok(addrs) => addrs,
        Err(e) => {
            eprintln!("Error resolving target '{}': {}", args.target, e);
            std::process::exit(1);
        }
    };

    let target_addr = addrs[0];
    let host = args.target.split(':').next().unwrap_or(&args.target).to_string();

    let running = Arc::new(AtomicBool::new(true));
    let stats = Arc::new(Stats::new());

    // Configurar manejador de señales
    let r = running.clone();
    let s = stats.clone();
    let args_clone = args.clone();
    tokio::spawn(async move {
        tokio::signal::ctrl_c().await.expect("Failed to listen for Ctrl+C");
        println!("\n\nShutting down gracefully...");
        r.store(false, Ordering::SeqCst);
        s.print();

        // Export metrics
        if let Some(ref path) = args_clone.export_json {
            let _ = s.export_json(path);
        }
        if let Some(ref path) = args_clone.export_csv {
            let _ = s.export_csv(path);
        }

        std::process::exit(0);
    });

    println!("Starting {} agents targeting {} (resolved to {})",
             args.agents, args.target, target_addr);
    println!("Method: {} | Path: {} | Interval: {}ms | HTTPS: {}",
             args.method.as_str(), args.path, args.interval, args.https);
    println!("Press Ctrl+C to stop\n");

    let mut handles = vec![];

    // Lanzar agentes
    for agent_id in 0..args.agents {
        let running = Arc::clone(&running);
        let stats = Arc::clone(&stats);
        let args = Arc::clone(&args);
        let host = host.clone();

        let handle = tokio::spawn(async move {
            agent::agent_worker(agent_id, target_addr, args, running, stats, host).await;
        });

        handles.push(handle);
        sleep(Duration::from_millis(50)).await;
    }

    // Monitor
    let stats_monitor = Arc::clone(&stats);
    let running_monitor = Arc::clone(&running);
    tokio::spawn(async move {
        while running_monitor.load(Ordering::Relaxed) {
            sleep(Duration::from_secs(10)).await;
            if running_monitor.load(Ordering::Relaxed) {
                stats_monitor.print();
            }
        }
    });

    // Esperar agentes
    for handle in handles {
        let _ = handle.await;
    }

    stats.print();

    // Export final
    if let Some(ref path) = args.export_json {
        let _ = stats.export_json(path);
    }
    if let Some(ref path) = args.export_csv {
        let _ = stats.export_csv(path);
    }
}