use std::error::Error;

#[derive(Debug)]
pub struct OpenWeatherError(Box<dyn Error + Send + Sync>);

pub type Result<T, E = OpenWeatherError> = std::result::Result<T, E>;

impl From<reqwest::Error> for OpenWeatherError {
    fn from(value: reqwest::Error) -> Self {
        Self(Box::new(value))
    }
}

impl From<serde_json::Error> for OpenWeatherError {
    fn from(value: serde_json::Error) -> Self {
        Self(Box::new(value))
    }
}

impl From<std::io::Error> for OpenWeatherError {
    fn from(value: std::io::Error) -> Self {
        Self(Box::new(value))
    }
}

impl std::fmt::Display for OpenWeatherError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for OpenWeatherError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.0.source()
    }
}
