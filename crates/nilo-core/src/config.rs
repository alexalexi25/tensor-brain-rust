/// Configuration Management Module
/// Centralizes all configuration instead of scattered env variables
use std::env;
use std::sync::OnceLock;

static CONFIG: OnceLock<Config> = OnceLock::new();

/// Main configuration struct
#[derive(Debug, Clone)]
pub struct Config {
    pub debug_mode: bool,
    pub max_workers: usize,
    pub memory_limit: usize,
    pub enable_gpu: bool,
    pub batch_size: usize,
    pub model_path: String,
    pub cache_size: usize,
    pub enable_logging: bool,
    pub log_level: String,
    pub timeout: u64,
    pub enable_telemetry: bool,
    pub api_port: u16,
    pub worker_threads: usize,
}

impl Config {
    pub fn new() -> Self {
        Config {
            debug_mode: env_bool("DEBUG_MODE", false),
            max_workers: env_usize("MAX_WORKERS", 8),
            memory_limit: env_usize("MEMORY_LIMIT_MB", 4096),
            enable_gpu: env_bool("ENABLE_GPU", true),
            batch_size: env_usize("BATCH_SIZE", 32),
            model_path: env::var("MODEL_PATH").unwrap_or_else(|_| "./models".to_string()),
            cache_size: env_usize("CACHE_SIZE_MB", 512),
            enable_logging: env_bool("ENABLE_LOGGING", true),
            log_level: env::var("LOG_LEVEL").unwrap_or_else(|_| "info".to_string()),
            timeout: env_usize("TIMEOUT_SECS", 300) as u64,
            enable_telemetry: env_bool("ENABLE_TELEMETRY", false),
            api_port: env_usize("API_PORT", 8080) as u16,
            worker_threads: env_usize("WORKER_THREADS", num_cpus::get()),
        }
    }

    pub fn global() -> &'static Config {
        CONFIG.get_or_init(Config::new)
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.max_workers == 0 {
            return Err("max_workers must be > 0".to_string());
        }
        if self.batch_size == 0 {
            return Err("batch_size must be > 0".to_string());
        }
        if self.memory_limit < 256 {
            return Err("memory_limit should be at least 256 MB".to_string());
        }
        Ok(())
    }
}

impl Default for Config {
    fn default() -> Self {
        Config::new()
    }
}

fn env_bool(key: &str, default: bool) -> bool {
    match env::var(key) {
        Ok(val) => matches!(val.to_lowercase().as_str(), "true" | "1" | "yes"),
        Err(_) => default,
    }
}

fn env_usize(key: &str, default: usize) -> usize {
    env::var(key)
        .ok()
        .and_then(|val| val.parse().ok())
        .unwrap_or(default)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_creation() {
        let config = Config::new();
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_config_defaults() {
        let config = Config::new();
        assert_eq!(config.api_port, 8080);
        assert!(config.enable_logging);
    }
}
