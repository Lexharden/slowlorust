use crate::cli::Args;

pub fn build_request(args: &Args, host: &str) -> String {
    let connection_header = if args.keep_alive {
        "Connection: keep-alive"
    } else {
        "Connection: close"
    };

    let mut request = format!(
        "{} {} HTTP/1.1\r\n\
         Host: {}\r\n\
         User-Agent: {}\r\n\
         {}\r\n\
         Accept: */*\r\n",
        args.method.as_str(),
        args.path,
        host,
        args.user_agent,
        connection_header
    );

    // Headers custom
    if let Some(ref headers) = args.headers {
        for header in headers.split(',') {
            if let Some((key, value)) = header.split_once(':') {
                request.push_str(&format!("{}: {}\r\n", key.trim(), value.trim()));
            }
        }
    }

    // Body (para POST/PUT)
    if let Some(ref body) = args.body {
        request.push_str(&format!("Content-Length: {}\r\n", body.len()));
        request.push_str("Content-Type: application/json\r\n");
        request.push_str("\r\n");
        request.push_str(body);
    } else {
        request.push_str("\r\n");
    }

    request
}