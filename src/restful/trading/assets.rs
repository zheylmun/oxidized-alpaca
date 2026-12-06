use crate::AssetId;
use crate::restful::{TradingClient, null_def_vec, string_as_optional_decimal};
use crate::wire_enum::wire_enum;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

pub use crate::asset::AssetClass;

wire_enum! {
    /// `Exchange` represents the exchange where the asset is traded.
    ///
    /// Alpaca sends an empty string when no exchange applies, for example for
    /// options contracts; fields typed `Option<Exchange>` decode that as `None`.
    pub enum Exchange {
        /// American Stock Exchange
        Amex => "AMEX",
        /// Archipelago Exchange
        Arca => "ARCA",
        /// Crypto perpetuals venue.
        Ascx => "ASCX",
        /// BATS (Better Alternative Trading System) Exchange
        Bats => "BATS",
        /// New York Stock Exchange
        Nyse => "NYSE",
        /// NASDAQ Exchange
        Nasdaq => "NASDAQ",
        /// NYSE Arca
        Nysearca => "NYSEARCA",
        /// Over-the-counter markets.
        Otc => "OTC",
        /// Cryptocurrency exchange.
        Crypto => "CRYPTO",
        /// Texas Stock Exchange.
        Txse => "TXSE",
        /// A crypto exchange Alpaca lists but does not describe.
        Ersx => "ERSX",
        /// A crypto exchange Alpaca lists but does not describe.
        Crxl => "CRXL",
        /// Artificial exchange for index symbols such as SPX.
        Index => "INDEX",
        /// Kalshi, the venue for event contracts.
        Kalshi => "kalshi",
    }
}

wire_enum! {
    /// `Status` represents whether an asset is active or inactive.
    pub enum Status {
        /// Asset is active and tradable.
        Active => "active",
        /// Asset is inactive.
        Inactive => "inactive",
    }
}

wire_enum! {
    /// Optional attribute flag attached to an [`Asset`].
    pub enum AssetAttribute {
        /// PTP no-exception trading enabled.
        PtpNoException => "ptp_no_exception",
        /// PTP with-exception trading enabled.
        PtpWithException => "ptp_with_exception",
        /// Asset is in IPO state.
        Ipo => "ipo",
        /// Underlying has tradable options.
        HasOptions => "has_options",
        /// Options late-close window is supported.
        OptionsLateClose => "options_late_close",
        /// Fractional shares supported in extended hours.
        FractionalEhEnabled => "fractional_eh_enabled",
        /// Eligible for overnight (24x5) trading in supported venues.
        OvernightTradable => "overnight_tradable",
        /// Eligible for overnight trading, but currently halted for overnight
        /// sessions.
        OvernightHalted => "overnight_halted",
    }
}

wire_enum! {
    decode_only:
    /// Borrowing status for a US equity asset.
    pub enum BorrowStatus {
        /// The asset is easy to borrow for shorting.
        EasyToBorrow => "easy_to_borrow",
        /// The asset is hard to borrow for shorting.
        HardToBorrow => "hard_to_borrow",
    }
}

/// An asset as returned by the Alpaca API.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[non_exhaustive]
pub struct Asset {
    /// Asset ID.
    pub id: AssetId,
    /// Asset class.
    pub class: AssetClass,
    /// Exchange the asset is traded on, or `None` when Alpaca reports no
    /// exchange.
    #[serde(deserialize_with = "crate::serde_helpers::empty_string_as_none")]
    pub exchange: Option<Exchange>,
    /// Ticker symbol.
    pub symbol: String,
    /// Asset name.
    pub name: String,
    /// Active or inactive status.
    pub status: Status,
    /// Whether the asset is tradable.
    pub tradable: bool,
    /// Whether the asset is marginable.
    pub marginable: bool,
    /// Whether the asset is shortable.
    pub shortable: bool,
    /// Whether the asset is easy to borrow for shorting.
    pub easy_to_borrow: bool,
    /// Borrowing status (easy or hard to borrow); supersedes the
    /// `easy_to_borrow` flag for US equities.
    #[serde(default)]
    pub borrow_status: Option<BorrowStatus>,
    /// Whether the asset supports fractional shares.
    pub fractionable: bool,
    /// The CUSIP of the asset (US equities).
    #[serde(default)]
    pub cusip: Option<String>,
    /// Maintenance margin requirement percentage (deprecated in favor of
    /// `margin_requirement_long` / `margin_requirement_short`).
    #[serde(default)]
    pub maintenance_margin_requirement: Option<f64>,
    /// Long margin requirement percentage.
    #[serde(deserialize_with = "string_as_optional_decimal", default)]
    pub margin_requirement_long: Option<Decimal>,
    /// Short margin requirement percentage.
    #[serde(deserialize_with = "string_as_optional_decimal", default)]
    pub margin_requirement_short: Option<Decimal>,
    /// Additional asset attributes.
    #[serde(default, deserialize_with = "null_def_vec")]
    pub attributes: Vec<AssetAttribute>,
}

/// Builder for filtering asset list requests.
#[derive(Clone, Debug, Serialize)]
#[must_use]
pub struct AssetRequest<'a> {
    #[serde(skip)]
    client: &'a TradingClient,
    #[serde(skip_serializing_if = "Option::is_none")]
    status: Option<Status>,
    #[serde(skip_serializing_if = "Option::is_none")]
    asset_class: Option<AssetClass>,
    #[serde(skip_serializing_if = "Option::is_none")]
    exchange: Option<Exchange>,
    #[serde(skip_serializing_if = "Option::is_none")]
    attributes: Option<String>,
}

impl AssetRequest<'_> {
    /// Filter by asset status.
    pub fn status(mut self, status: Status) -> Self {
        self.status = Some(status);
        self
    }
    /// Filter by asset class.
    pub fn asset_class(mut self, asset_class: AssetClass) -> Self {
        self.asset_class = Some(asset_class);
        self
    }
    /// Filter by exchange.
    pub fn exchange(mut self, exchange: Exchange) -> Self {
        self.exchange = Some(exchange);
        self
    }
    /// Filter by asset attributes. Multiple values are sent as a
    /// comma-joined `attributes=` query parameter.
    pub fn attributes(mut self, attributes: &[AssetAttribute]) -> Self {
        let joined = attributes
            .iter()
            .map(AssetAttribute::as_str)
            .collect::<Vec<_>>()
            .join(",");
        self.attributes = if joined.is_empty() {
            None
        } else {
            Some(joined)
        };
        self
    }

    /// Execute the request and return matching assets.
    pub async fn execute(self) -> crate::Result<Vec<Asset>> {
        let request = self
            .client
            .request(reqwest::Method::GET, "v2/assets")?
            .query(&self);
        self.client.send_and_deserialize(request).await
    }
}

impl TradingClient {
    /// List assets with optional filters.
    ///
    /// ```ignore
    /// let assets = client.list_assets()
    ///     .status(Status::Active)
    ///     .asset_class(AssetClass::UsEquity)
    ///     .execute().await?;
    /// ```
    pub fn list_assets(&self) -> AssetRequest<'_> {
        AssetRequest {
            client: self,
            status: None,
            asset_class: None,
            exchange: None,
            attributes: None,
        }
    }

    /// Get a specific asset by symbol or asset ID.
    pub async fn get_asset(&self, symbol_or_id: &str) -> crate::Result<Asset> {
        let request = self.request(reqwest::Method::GET, &format!("v2/assets/{symbol_or_id}"))?;
        self.send_and_deserialize(request).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_asset_deserialization() {
        let sample = r#"{
            "id": "931bb17d-f64d-4344-a7c8-af552886c3ff",
            "class": "us_equity",
            "exchange": "OTC",
            "symbol": "ISHHF",
            "name": "Ishares Plc Shs Exchange Traded Fund Eur (Ireland)",
            "status": "inactive",
            "tradable": false,
            "marginable": false,
            "maintenance_margin_requirement": 100,
            "margin_requirement_long": "100",
            "margin_requirement_short": "100",
            "shortable": false,
            "easy_to_borrow": false,
            "fractionable": false,
            "cusip": "464287655",
            "borrow_status": "hard_to_borrow",
            "attributes": []
            }"#;
        let asset: Asset = serde_json::from_str(sample).unwrap();
        assert_eq!(
            asset.margin_requirement_long,
            Some(Decimal::from_str_exact("100").unwrap())
        );
        assert_eq!(asset.maintenance_margin_requirement, Some(100.0));
        assert_eq!(asset.cusip.as_deref(), Some("464287655"));
        assert_eq!(asset.borrow_status, Some(BorrowStatus::HardToBorrow));
    }

    #[test]
    fn asset_attribute_known_codes_round_trip() {
        let cases = [
            (AssetAttribute::PtpNoException, "\"ptp_no_exception\""),
            (AssetAttribute::PtpWithException, "\"ptp_with_exception\""),
            (AssetAttribute::Ipo, "\"ipo\""),
            (AssetAttribute::HasOptions, "\"has_options\""),
            (AssetAttribute::OptionsLateClose, "\"options_late_close\""),
            (
                AssetAttribute::FractionalEhEnabled,
                "\"fractional_eh_enabled\"",
            ),
            (AssetAttribute::OvernightTradable, "\"overnight_tradable\""),
            (AssetAttribute::OvernightHalted, "\"overnight_halted\""),
        ];
        for (variant, expected) in cases {
            assert_eq!(serde_json::to_string(&variant).unwrap(), expected);
            let parsed: AssetAttribute = serde_json::from_str(expected).unwrap();
            assert_eq!(parsed, variant);
        }
    }

    #[test]
    fn asset_attribute_unknown_falls_back_to_other() {
        let parsed: AssetAttribute = serde_json::from_str("\"future_flag\"").unwrap();
        assert_eq!(
            parsed,
            AssetAttribute::Other(crate::Unrecognized::new("future_flag"))
        );
        assert_eq!(serde_json::to_string(&parsed).unwrap(), "\"future_flag\"");
    }

    #[test]
    fn asset_with_typed_attributes_deserializes() {
        let sample = r#"{
            "id": "id-1",
            "class": "us_equity",
            "exchange": "NASDAQ",
            "symbol": "AAPL",
            "name": "Apple Inc.",
            "status": "active",
            "tradable": true,
            "marginable": true,
            "shortable": true,
            "easy_to_borrow": true,
            "fractionable": true,
            "attributes": ["has_options", "fractional_eh_enabled", "future_flag"]
        }"#;
        let asset: Asset = serde_json::from_str(sample).unwrap();
        assert_eq!(
            asset.attributes,
            vec![
                AssetAttribute::HasOptions,
                AssetAttribute::FractionalEhEnabled,
                AssetAttribute::Other(crate::Unrecognized::new("future_flag")),
            ]
        );
    }

    #[test]
    fn exchange_decodes_every_documented_value() {
        for (wire, expected) in [
            ("AMEX", Exchange::Amex),
            ("ARCA", Exchange::Arca),
            ("ASCX", Exchange::Ascx),
            ("BATS", Exchange::Bats),
            ("NYSE", Exchange::Nyse),
            ("NASDAQ", Exchange::Nasdaq),
            ("NYSEARCA", Exchange::Nysearca),
            ("OTC", Exchange::Otc),
            ("CRYPTO", Exchange::Crypto),
            ("TXSE", Exchange::Txse),
            ("ERSX", Exchange::Ersx),
            ("CRXL", Exchange::Crxl),
            ("INDEX", Exchange::Index),
            ("kalshi", Exchange::Kalshi),
        ] {
            let json = format!("\"{wire}\"");
            let parsed: Exchange = serde_json::from_str(&json).unwrap();
            assert_eq!(parsed, expected, "{wire}");
            assert_eq!(serde_json::to_string(&parsed).unwrap(), json);
        }
    }

    #[test]
    fn asset_with_empty_exchange_has_no_exchange() {
        let sample = r#"{
            "id": "id-1",
            "class": "us_option",
            "exchange": "",
            "symbol": "AAPL250117C00150000",
            "name": "AAPL Jan 17 2025 150 Call",
            "status": "active",
            "tradable": true,
            "marginable": true,
            "shortable": false,
            "easy_to_borrow": false,
            "fractionable": false
        }"#;
        let asset: Asset = serde_json::from_str(sample).unwrap();
        assert_eq!(asset.exchange, None);
    }
}
