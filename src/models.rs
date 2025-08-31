use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct WeatherResponse {
    pub list: Vec<WeatherRecord>,
}

#[derive(Debug, Deserialize)]
pub struct WeatherRecord {
    pub dt: u64,
    pub rain: Option<RainData>,
}

#[derive(Debug, Deserialize)]
pub struct RainData {
    #[serde(default, rename = "1h")]
    pub one_hour: f32,
    #[serde(default, rename = "3h")]
    pub three_hour: f32,
}
