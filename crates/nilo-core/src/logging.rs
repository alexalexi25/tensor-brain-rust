/// Centralized Logging Module
/// Provides structured logging across the entire workspace
use std::sync::OnceLock;

static LOGGER_INITIALIZED: OnceLock<()> = OnceLock::new();

pub fn init_logging(level: &str) -> Result<(), Box<dyn std::error::Error>> {
    LOGGER_INITIALIZED.get_or_try_init(|| {
        env_logger::Builder::from_default_env()
            .filter_level(parse_log_level(level))
            .format_timestamp_millis()
            .try_init()?;
        Ok::<(), Box<dyn std::error::Error>>(())
    })?;
    Ok(())
}

fn parse_log_level(level: &str) -> log::LevelFilter {
    match level.to_lowercase().as_str() {
        "trace" => log::LevelFilter::Trace,
        "debug" => log::LevelFilter::Debug,
        "info" => log::LevelFilter::Info,
        "warn" => log::LevelFilter::Warn,
        "error" => log::LevelFilter::Error,
        _ => log::LevelFilter::Info,
    }
}

pub fn log_performance(operation: &str, duration_ms: u128, success: bool) {
    let status = if success { "SUCCESS" } else { "FAILED" };
    log::info!(
        "[PERF] {} took {}ms - Status: {}",
        operation,
        duration_ms,
        status
    );
}

pub fn log_error(context: &str, error: &str) {
    log::error!("[{}] Error: {}", context, error);
}

pub fn log_debug(message: &str) {
    log::debug!("{}", message);
}

pub fn log_info(message: &str) {
    log::info!("{}", message);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_log_level() {
        assert_eq!(parse_log_level("debug"), log::LevelFilter::Debug);
        assert_eq!(parse_log_level("info"), log::LevelFilter::Info);
        assert_eq!(parse_log_level("unknown"), log::LevelFilter::Info);
    }
}
