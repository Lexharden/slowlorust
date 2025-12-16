use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::Mutex;
use hdrhistogram::Histogram;
use serde::{Serialize, Deserialize};
use std::time::Duration;

pub struct Stats {
    pub requests_sent: AtomicUsize,
    pub requests_failed: AtomicUsize,
    pub connections_established: AtomicUsize,
    pub connections_failed: AtomicUsize,
    pub total_bytes_received: AtomicU64,
    pub latencies: Mutex<Histogram<u64>>,
}

#[derive(Serialize, Deserialize)]
pub struct MetricsSnapshot {
    pub requests_sent: usize,
    pub requests_failed: usize,
    pub connections_established: usize,
    pub connections_failed: usize,
    pub total_bytes_received: u64,
    pub latency_p50_ms: f64,
    pub latency_p90_ms: f64,
    pub latency_p95_ms: f64,
    pub latency_p99_ms: f64,
    pub latency_max_ms: f64,
    pub latency_min_ms: f64,
}

impl Stats {
    pub fn new() -> Self {
        Stats {
            requests_sent: AtomicUsize::new(0),
            requests_failed: AtomicUsize::new(0),
            connections_established: AtomicUsize::new(0),
            connections_failed: AtomicUsize::new(0),
            total_bytes_received: AtomicU64::new(0),
            latencies: Mutex::new(Histogram::<u64>::new(3).unwrap()),
        }
    }

    pub fn record_latency(&self, duration: Duration) {
        let micros = duration.as_micros() as u64;
        if let Ok(mut hist) = self.latencies.lock() {
            let _ = hist.record(micros);
        }
    }

    pub fn add_bytes_received(&self, bytes: u64) {
        self.total_bytes_received.fetch_add(bytes, Ordering::Relaxed);
    }

    pub fn snapshot(&self) -> MetricsSnapshot {
        let hist = self.latencies.lock().unwrap();

        MetricsSnapshot {
            requests_sent: self.requests_sent.load(Ordering::Relaxed),
            requests_failed: self.requests_failed.load(Ordering::Relaxed),
            connections_established: self.connections_established.load(Ordering::Relaxed),
            connections_failed: self.connections_failed.load(Ordering::Relaxed),
            total_bytes_received: self.total_bytes_received.load(Ordering::Relaxed),
            latency_p50_ms: hist.value_at_quantile(0.50) as f64 / 1000.0,
            latency_p90_ms: hist.value_at_quantile(0.90) as f64 / 1000.0,
            latency_p95_ms: hist.value_at_quantile(0.95) as f64 / 1000.0,
            latency_p99_ms: hist.value_at_quantile(0.99) as f64 / 1000.0,
            latency_max_ms: hist.max() as f64 / 1000.0,
            latency_min_ms: hist.min() as f64 / 1000.0,
        }
    }

    pub fn print(&self) {
        let snapshot = self.snapshot();

        println!("\n=== Statistics ===");
        println!("Requests sent: {}", snapshot.requests_sent);
        println!("Requests failed: {}", snapshot.requests_failed);
        println!("Connections established: {}", snapshot.connections_established);
        println!("Connections failed: {}", snapshot.connections_failed);
        println!("Total bytes received: {} bytes", snapshot.total_bytes_received);
        println!("\n=== Latency (ms) ===");
        println!("Min: {:.2}", snapshot.latency_min_ms);
        println!("P50: {:.2}", snapshot.latency_p50_ms);
        println!("P90: {:.2}", snapshot.latency_p90_ms);
        println!("P95: {:.2}", snapshot.latency_p95_ms);
        println!("P99: {:.2}", snapshot.latency_p99_ms);
        println!("Max: {:.2}", snapshot.latency_max_ms);
    }

    pub fn export_json(&self, path: &str) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let snapshot = self.snapshot();
        let json = serde_json::to_string_pretty(&snapshot)?;
        std::fs::write(path, json)?;
        println!("Metrics exported to JSON: {}", path);
        Ok(())
    }

    pub fn export_csv(&self, path: &str) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let snapshot = self.snapshot();
        let mut wtr = csv::Writer::from_path(path)?;

        wtr.write_record(&[
            "metric", "value"
        ])?;

        wtr.write_record(&["requests_sent", &snapshot.requests_sent.to_string()])?;
        wtr.write_record(&["requests_failed", &snapshot.requests_failed.to_string()])?;
        wtr.write_record(&["connections_established", &snapshot.connections_established.to_string()])?;
        wtr.write_record(&["connections_failed", &snapshot.connections_failed.to_string()])?;
        wtr.write_record(&["total_bytes_received", &snapshot.total_bytes_received.to_string()])?;
        wtr.write_record(&["latency_p50_ms", &format!("{:.2}", snapshot.latency_p50_ms)])?;
        wtr.write_record(&["latency_p90_ms", &format!("{:.2}", snapshot.latency_p90_ms)])?;
        wtr.write_record(&["latency_p95_ms", &format!("{:.2}", snapshot.latency_p95_ms)])?;
        wtr.write_record(&["latency_p99_ms", &format!("{:.2}", snapshot.latency_p99_ms)])?;
        wtr.write_record(&["latency_max_ms", &format!("{:.2}", snapshot.latency_max_ms)])?;
        wtr.write_record(&["latency_min_ms", &format!("{:.2}", snapshot.latency_min_ms)])?;

        wtr.flush()?;
        println!("Metrics exported to CSV: {}", path);
        Ok(())
    }
}