use std::net::SocketAddr;
use tokio::time::{sleep, Duration};
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};

use crate::cli::Args;
use crate::stats::Stats;
use crate::connection;

pub async fn agent_worker(
    agent_id: usize,
    target_addr: SocketAddr,
    args: Arc<Args>,
    running: Arc<AtomicBool>,
    stats: Arc<Stats>,
    host: String,
) {
    let mut request_count = 0;

    while running.load(Ordering::Relaxed) {
        if args.max_requests > 0 && request_count >= args.max_requests {
            if args.verbose {
                println!("[Agent {}] Reached max requests limit", agent_id);
            }
            break;
        }

        match connection::establish_connection(agent_id, target_addr, &args, &stats, &host).await {
            Ok(mut stream) => {
                if args.keep_alive {
                    loop {
                        if !running.load(Ordering::Relaxed) {
                            break;
                        }

                        if args.max_requests > 0 && request_count >= args.max_requests {
                            break;
                        }

                        match connection::send_request(agent_id, &mut stream, &args, &stats, &host).await {
                            Ok(_) => {
                                request_count += 1;
                                sleep(Duration::from_millis(args.interval)).await;
                            }
                            Err(e) => {
                                if args.verbose {
                                    eprintln!("[Agent {}] Request failed: {}", agent_id, e);
                                }
                                break;
                            }
                        }
                    }
                } else {
                    if let Err(e) = connection::send_request(agent_id, &mut stream, &args, &stats, &host).await {
                        if args.verbose {
                            eprintln!("[Agent {}] Request failed: {}", agent_id, e);
                        }
                    } else {
                        request_count += 1;
                    }
                }
            }
            Err(e) => {
                if args.verbose {
                    eprintln!("[Agent {}] Connection failed: {}", agent_id, e);
                }
                sleep(Duration::from_secs(1)).await;
            }
        }

        if !args.keep_alive {
            sleep(Duration::from_millis(args.interval)).await;
        }
    }

    if args.verbose {
        println!("[Agent {}] Shutting down", agent_id);
    }
}