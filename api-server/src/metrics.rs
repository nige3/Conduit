use lazy_static::lazy_static;
use prometheus::{Encoder, TextEncoder, register_counter, register_histogram, Counter, Histogram};

lazy_static! {
    pub static ref REQUEST_COUNT: Counter = register_counter!(
        "conduit_requests_total",
        "Total number of requests"
    ).unwrap();

    pub static ref REQUEST_LATENCY: Histogram = register_histogram!(
        "conduit_request_duration_seconds",
        "Request latency in seconds"
    ).unwrap();
}

pub fn encode_metrics() -> Result<String, Box<dyn std::error::Error>> {
    let encoder = TextEncoder::new();
    let metric_families = prometheus::gather();
    let mut buffer = Vec::new();
    encoder.encode(&metric_families, &mut buffer)?;
    Ok(String::from_utf8(buffer)?)
}