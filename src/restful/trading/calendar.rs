use crate::restful::TradingClient;
use jiff::civil::{Date, Time};
use reqwest::Method;
use serde::{Deserialize, Serialize};

/// A market trading day.
#[derive(Clone, Debug, Deserialize)]
#[non_exhaustive]
pub struct MarketDay {
    /// Calendar date.
    pub date: Date,
    /// Market open time (`HH:MM`).
    #[serde(deserialize_with = "deserialize_hhmm")]
    pub open: Time,
    /// Market close time (`HH:MM`).
    #[serde(deserialize_with = "deserialize_hhmm")]
    pub close: Time,
    /// Session (extended-hours) open time (`HHMM`).
    #[serde(default, deserialize_with = "deserialize_opt_hhmm_compact")]
    pub session_open: Option<Time>,
    /// Session (extended-hours) close time (`HHMM`).
    #[serde(default, deserialize_with = "deserialize_opt_hhmm_compact")]
    pub session_close: Option<Time>,
    /// Settlement date.
    #[serde(default)]
    pub settlement_date: Option<Date>,
}

fn deserialize_hhmm<'de, D>(deserializer: D) -> Result<Time, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let raw = String::deserialize(deserializer)?;
    Time::strptime("%H:%M", &raw).map_err(serde::de::Error::custom)
}

fn deserialize_opt_hhmm_compact<'de, D>(deserializer: D) -> Result<Option<Time>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let opt = Option::<String>::deserialize(deserializer)?;
    match opt {
        Some(raw) => Time::strptime("%H%M", &raw)
            .map(Some)
            .map_err(serde::de::Error::custom),
        None => Ok(None),
    }
}

/// Whether calendar days are filtered by trading date or settlement date.
#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "UPPERCASE")]
#[non_exhaustive]
pub enum CalendarDateType {
    /// Filter by trading date.
    Trading,
    /// Filter by settlement date.
    Settlement,
}

/// Builder for requesting the market calendar.
#[derive(Debug, Serialize)]
#[must_use]
pub struct CalendarRequest<'a> {
    #[serde(skip)]
    client: &'a TradingClient,
    #[serde(skip_serializing_if = "Option::is_none")]
    start: Option<Date>,
    #[serde(skip_serializing_if = "Option::is_none")]
    end: Option<Date>,
    #[serde(skip_serializing_if = "Option::is_none")]
    date_type: Option<CalendarDateType>,
}

impl CalendarRequest<'_> {
    /// Filter calendar days starting from this date.
    pub fn start(mut self, start: Date) -> Self {
        self.start = Some(start);
        self
    }

    /// Filter calendar days up to this date.
    pub fn end(mut self, end: Date) -> Self {
        self.end = Some(end);
        self
    }

    /// Filter by trading date or settlement date (defaults to trading).
    pub fn date_type(mut self, date_type: CalendarDateType) -> Self {
        self.date_type = Some(date_type);
        self
    }

    /// Execute the request.
    pub async fn execute(self) -> crate::Result<Vec<MarketDay>> {
        let request = self
            .client
            .request(Method::GET, "v2/calendar")?
            .query(&self);
        self.client.send_and_deserialize(request).await
    }
}

impl TradingClient {
    /// Get the market calendar with optional date range.
    ///
    /// ```ignore
    /// let days = client.get_calendar()
    ///     .start(jiff::civil::date(2024, 1, 1))
    ///     .end(jiff::civil::date(2024, 1, 31))
    ///     .execute().await?;
    /// ```
    pub fn get_calendar(&self) -> CalendarRequest<'_> {
        CalendarRequest {
            client: self,
            start: None,
            end: None,
            date_type: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::AccountType;
    use serial_test::serial;
    use std::env;

    fn paper_client() -> TradingClient {
        unsafe {
            if env::var("ALPACA_PAPER_API_KEY_ID").is_err() {
                env::set_var("ALPACA_PAPER_API_KEY_ID", "test_key_id");
            }
            if env::var("ALPACA_PAPER_API_SECRET_KEY").is_err() {
                env::set_var("ALPACA_PAPER_API_SECRET_KEY", "test_secret_key");
            }
        }
        TradingClient::new(AccountType::Paper).unwrap()
    }

    #[test]
    fn deserializes_market_day_with_session_times() {
        let json = r#"{
            "date": "2025-01-02",
            "open": "09:30",
            "close": "16:00",
            "session_open": "0400",
            "session_close": "2000",
            "settlement_date": "2025-01-03"
        }"#;
        let day: MarketDay = serde_json::from_str(json).unwrap();
        assert_eq!(day.open, jiff::civil::time(9, 30, 0, 0));
        assert_eq!(day.session_open, Some(jiff::civil::time(4, 0, 0, 0)));
        assert_eq!(day.session_close, Some(jiff::civil::time(20, 0, 0, 0)));
    }

    #[test]
    #[serial]
    fn date_type_serializes_to_query() {
        let client = paper_client();
        let request = client
            .get_calendar()
            .date_type(CalendarDateType::Settlement);
        let query = serde_urlencoded::to_string(&request).unwrap();
        assert_eq!(query, "date_type=SETTLEMENT");
    }
}
