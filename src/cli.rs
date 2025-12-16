use clap::{Parser, ValueEnum};

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
pub struct Args {
    /// Target host (e.g., example.com:80 or 127.0.0.1:8080)
    #[arg(short, long)]
    pub target: String,

    /// Number of concurrent agents
    #[arg(short, long, default_value_t = 10)]
    pub agents: usize,

    /// Request interval in milliseconds
    #[arg(short, long, default_value_t = 1000)]
    pub interval: u64,

    /// Connection timeout in seconds
    #[arg(short = 'c', long, default_value_t = 5)]
    pub timeout: u64,

    /// Maximum number of requests per agent (0 = unlimited)
    #[arg(short, long, default_value_t = 0)]
    pub max_requests: usize,

    /// HTTP method to use
    #[arg(short = 'm', long, default_value = "get")]
    pub method: HttpMethod,

    /// Custom User-Agent string
    #[arg(short, long, default_value = "RustAgent/2.0")]
    pub user_agent: String,

    /// Path to request
    #[arg(short, long, default_value = "/")]
    pub path: String,

    /// Enable verbose output
    #[arg(short, long)]
    pub verbose: bool,

    /// Enable keep-alive connections
    #[arg(short, long)]
    pub keep_alive: bool,

    /// Enable HTTPS/TLS
    #[arg(long)]
    pub https: bool,

    /// Request body (for POST/PUT)
    #[arg(short = 'b', long)]
    pub body: Option<String>,

    /// Custom headers (format: "Key:Value,Key2:Value2")
    #[arg(long)]
    pub headers: Option<String>,

    /// Export metrics to JSON file
    #[arg(long)]
    pub export_json: Option<String>,

    /// Export metrics to CSV file
    #[arg(long)]
    pub export_csv: Option<String>,
}

#[derive(Debug, Clone, ValueEnum)]
pub enum HttpMethod {
    Get,
    Post,
    Head,
    Put,
}

impl HttpMethod {
    pub fn as_str(&self) -> &str {
        match self {
            HttpMethod::Get => "GET",
            HttpMethod::Post => "POST",
            HttpMethod::Head => "HEAD",
            HttpMethod::Put => "PUT",
        }
    }
}