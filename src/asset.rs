//! Asset domain types shared between the REST trading / market-data APIs
//! and the streaming trade-updates feed.

use serde::{Deserialize, Serialize};

/// `AssetClass` represents the category to which the asset belongs to.
/// It serves to identify the nature of the financial instrument.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum AssetClass {
    /// US equity securities.
    UsEquity,
    /// US options contracts.
    UsOption,
    /// Cryptocurrency.
    Crypto,
    /// Cryptocurrency perpetual futures.
    CryptoPerp,
    /// Treasury securities (`treasury`).
    Treasury,
    /// Prediction-market event contracts (paper trading only).
    EventContract,
    /// Asset class `corporate`, not yet described by Alpaca.
    Corporate,
    /// Asset class `global_equity`, not yet described by Alpaca.
    GlobalEquity,
    /// Index symbols such as SPX.
    UsIndex,
    /// Asset class `us_equity_chain`, not yet described by Alpaca.
    UsEquityChain,
    /// IPO indications of interest and orders.
    Ipo,
}

impl AssetClass {
    /// Wire value as sent to / received from the Alpaca API. Matches the
    /// `snake_case` serde serialization and is the single source of truth
    /// for hand-built query strings (e.g. comma-joined filter lists).
    pub(crate) fn as_wire(self) -> &'static str {
        match self {
            AssetClass::UsEquity => "us_equity",
            AssetClass::UsOption => "us_option",
            AssetClass::Crypto => "crypto",
            AssetClass::CryptoPerp => "crypto_perp",
            AssetClass::Treasury => "treasury",
            AssetClass::EventContract => "event_contract",
            AssetClass::Corporate => "corporate",
            AssetClass::GlobalEquity => "global_equity",
            AssetClass::UsIndex => "us_index",
            AssetClass::UsEquityChain => "us_equity_chain",
            AssetClass::Ipo => "ipo",
        }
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

    #[test]
    fn asset_class_as_wire_matches_serde() {
        for (wire, class) in ALL {
            assert_eq!(class.as_wire(), wire);
            assert_eq!(
                serde_json::to_string(&class).unwrap(),
                format!("\"{wire}\"")
            );
        }
    }
}
