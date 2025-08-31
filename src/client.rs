use std::borrow::Cow;

use crate::{error::OpenWeatherError, models::WeatherResponse, utils::QueryBuilder};

pub struct OpenWeatherAPI {
    base_address: Cow<'static, str>,
    apikey: String,
    client: reqwest::Client,
}

impl OpenWeatherAPI {
    pub fn new(
        base_address: impl Into<Cow<'static, str>>,
        apikey: String,
    ) -> crate::error::Result<Self> {
        let client = reqwest::ClientBuilder::new().build()?;

        Ok(Self {
            base_address: base_address.into(),
            apikey,
            client,
        })
    }

    fn query(&self, endpoint: &str) -> QueryBuilder {
        QueryBuilder::new(&self.base_address, endpoint).with("appid", &self.apikey)
    }

    async fn get(&self, query: &QueryBuilder) -> crate::error::Result<reqwest::Response> {
        let response = self.client.get(query.as_str()).send().await?;

        if let Err(err) = response.error_for_status_ref() {
            // if let Ok(body) = response.text().await {
            //     std::fs::write("response.json", body)?;
            // }

            return Err(err.into());
        }

        Ok(response)
    }

    async fn get_json<T>(&self, query: &QueryBuilder) -> crate::error::Result<T>
    where
        T: serde::de::DeserializeOwned,
    {
        let response = self.get(&query).await?;

        let text = response.text().await?;

        match serde_json::from_str(&text) {
            Ok(t) => Ok(t),
            Err(err) => {
                // std::fs::write("response.json", &text).unwrap();

                Err(OpenWeatherError::from(err))
            }
        }
    }

    pub async fn five_day_forecast(
        &self,
        latitude: f64,
        longitude: f64,
        units: Units,
        cnt: Option<u64>,
    ) -> crate::error::Result<WeatherResponse> {
        let query = self
            .query("/forecast")
            .with("lat", latitude)
            .with("lon", longitude)
            .with("units", units)
            .maybe_with("cnt", cnt);

        let response = self.get_json(&query).await?;

        Ok(response)
    }

    pub async fn history(
        &self,
        latitude: f64,
        longitude: f64,
        start: Option<u64>,
        end: Option<HistoryEndSelection>,
    ) -> crate::error::Result<WeatherResponse> {
        let mut query = self
            .query("/history/city")
            .with("lat", latitude)
            .with("lon", longitude)
            .with("type", "hour")
            .maybe_with("start", start);

        match end {
            Some(HistoryEndSelection::Count(count)) => query.add("cnt", count),
            Some(HistoryEndSelection::Timestamp(end)) => query.add("end", end),
            None => &mut query,
        };

        let response = self.get_json(&query).await?;

        Ok(response)
    }
}

pub enum HistoryEndSelection {
    Timestamp(u64),
    Count(u64),
}

pub enum Units {
    Standard,
    Metric,
    Imperial,
}

impl std::fmt::Display for Units {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Units::Standard => f.write_str("standard"),
            Units::Metric => f.write_str("metric"),
            Units::Imperial => f.write_str("imperial"),
        }
    }
}
