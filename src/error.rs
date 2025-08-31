#[derive(Debug)]
pub struct OpenWeatherError(reqwest::Error);

pub type Result<T, E = OpenWeatherError> = std::result::Result<T, E>;

impl From<reqwest::Error> for OpenWeatherError {
    fn from(value: reqwest::Error) -> Self {
        Self(value)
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
