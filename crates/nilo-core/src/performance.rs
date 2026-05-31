/// Performance Monitoring and Metrics Module
use std::time::{Duration, Instant};
use std::sync::Mutex;
use std::collections::HashMap;

pub struct MetricsCollector {
    metrics: Mutex<HashMap<String, Vec<Duration>>>,
}

impl MetricsCollector {
    pub fn new() -> Self {
        MetricsCollector {
            metrics: Mutex::new(HashMap::new()),
        }
    }

    pub fn record(&self, key: &str, duration: Duration) {
        if let Ok(mut metrics) = self.metrics.lock() {
            metrics
                .entry(key.to_string())
                .or_insert_with(Vec::new)
                .push(duration);
        }
    }

    pub fn average(&self, key: &str) -> Option<Duration> {
        if let Ok(metrics) = self.metrics.lock() {
            metrics.get(key).and_then(|durations| {
                if durations.is_empty() {
                    None
                } else {
                    let total: Duration = durations.iter().sum();
                    Some(total / durations.len() as u32)
                }
            })
        } else {
            None
        }
    }

    pub fn stats(&self, key: &str) -> Option<MetricStats> {
        if let Ok(metrics) = self.metrics.lock() {
            metrics.get(key).map(|durations| MetricStats {
                count: durations.len(),
                min: *durations.iter().min().unwrap_or(&Duration::from_secs(0)),
                max: *durations.iter().max().unwrap_or(&Duration::from_secs(0)),
                avg: {
                    let total: Duration = durations.iter().sum();
                    total / durations.len() as u32
                },
            })
        } else {
            None
        }
    }

    pub fn clear(&self) {
        if let Ok(mut metrics) = self.metrics.lock() {
            metrics.clear();
        }
    }
}

impl Default for MetricsCollector {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub struct MetricStats {
    pub count: usize,
    pub min: Duration,
    pub max: Duration,
    pub avg: Duration,
}

pub struct Timer {
    start: Instant,
    name: String,
}

impl Timer {
    pub fn new(name: impl Into<String>) -> Self {
        Timer {
            start: Instant::now(),
            name: name.into(),
        }
    }

    pub fn elapsed(&self) -> Duration {
        self.start.elapsed()
    }

    pub fn stop(self) -> Duration {
        let elapsed = self.elapsed();
        log::debug!("[TIMER] {} took {:?}", self.name, elapsed);
        elapsed
    }

    pub fn stop_and_record(self, collector: &MetricsCollector) -> Duration {
        let elapsed = self.elapsed();
        collector.record(&self.name, elapsed);
        elapsed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_metrics_collector() {
        let collector = MetricsCollector::new();
        collector.record("test", Duration::from_millis(100));
        collector.record("test", Duration::from_millis(200));
        let avg = collector.average("test").unwrap();
        assert_eq!(avg.as_millis(), 150);
    }

    #[test]
    fn test_timer() {
        let timer = Timer::new("test_op");
        std::thread::sleep(Duration::from_millis(10));
        let elapsed = timer.stop();
        assert!(elapsed.as_millis() >= 10);
    }
}
