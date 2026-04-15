/// Application configuration loaded from environment variables.
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct AppConfig {
    pub host: String,
    pub port: u16,
    pub database_path: String,
    pub python_sidecar_url: String,
}

impl AppConfig {
    pub fn from_env() -> Self {
        Self {
            host: std::env::var("RAGEVAL_HOST").unwrap_or_else(|_| "0.0.0.0".to_string()),
            port: std::env::var("RAGEVAL_PORT")
                .ok()
                .and_then(|p| p.parse().ok())
                .unwrap_or(8080),
            database_path: std::env::var("RAGEVAL_DB_PATH")
                .unwrap_or_else(|_| "rageval.db".to_string()),
            python_sidecar_url: std::env::var("RAGEVAL_PYTHON_URL")
                .unwrap_or_else(|_| "http://localhost:8000".to_string()),
        }
    }

    pub fn listen_addr(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }
}
