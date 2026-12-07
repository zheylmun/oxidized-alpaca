//! Crypto domain types shared between the REST market data API and the
//! streaming crypto feed.

use crate::wire_enum::wire_enum;

wire_enum! {
    /// Side that initiated a crypto trade.
    ///
    /// Alpaca encodes this as the single-character `tks` field on both the
    /// REST and streaming trade payloads.
    pub enum CryptoTakerSide {
        /// Buyer was the taker.
        Buyer => "B",
        /// Seller was the taker.
        Seller => "S",
        /// The taker side is unknown.
        Unknown => "-",
    }
}

#[cfg(test)]
mod tests {
    use super::CryptoTakerSide;

    #[test]
    fn taker_side_round_trips_single_character_codes() {
        for (side, encoded) in [
            (CryptoTakerSide::Buyer, "\"B\""),
            (CryptoTakerSide::Seller, "\"S\""),
            (CryptoTakerSide::Unknown, "\"-\""),
        ] {
            assert_eq!(serde_json::to_string(&side).unwrap(), encoded);
            assert_eq!(
                serde_json::from_str::<CryptoTakerSide>(encoded).unwrap(),
                side
            );
        }
    }
}
