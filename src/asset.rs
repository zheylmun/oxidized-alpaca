//! Asset domain types shared between the REST trading / market-data APIs
//! and the streaming trade-updates feed.

use crate::wire_enum::wire_enum;

wire_enum! {
    /// `AssetClass` represents the category to which the asset belongs to.
    /// It serves to identify the nature of the financial instrument.
    pub enum AssetClass {
        /// US equity securities.
        UsEquity => "us_equity",
        /// US options contracts.
        UsOption => "us_option",
        /// Cryptocurrency.
        Crypto => "crypto",
        /// Cryptocurrency perpetual futures.
        CryptoPerp => "crypto_perp",
        /// Treasury securities.
        Treasury => "treasury",
        /// Prediction-market event contracts (paper trading only).
        EventContract => "event_contract",
        /// An asset class Alpaca lists but does not yet describe.
        Corporate => "corporate",
        /// An asset class Alpaca lists but does not yet describe.
        GlobalEquity => "global_equity",
        /// Index symbols such as SPX.
        UsIndex => "us_index",
        /// An asset class Alpaca lists but does not yet describe.
        UsEquityChain => "us_equity_chain",
        /// IPO indications of interest and orders.
        Ipo => "ipo",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [(&str, AssetClass); 11] = [
        ("us_equity", AssetClass::UsEquity),
        ("us_option", AssetClass::UsOption),
        ("crypto", AssetClass::Crypto),
        ("crypto_perp", AssetClass::CryptoPerp),
        ("treasury", AssetClass::Treasury),
        ("event_contract", AssetClass::EventContract),
        ("corporate", AssetClass::Corporate),
        ("global_equity", AssetClass::GlobalEquity),
        ("us_index", AssetClass::UsIndex),
        ("us_equity_chain", AssetClass::UsEquityChain),
        ("ipo", AssetClass::Ipo),
    ];

    #[test]
    fn asset_class_decodes_every_documented_value() {
        for (wire, expected) in ALL {
            let parsed: AssetClass = serde_json::from_str(&format!("\"{wire}\"")).unwrap();
            assert_eq!(parsed, expected, "{wire}");
        }
    }
}
