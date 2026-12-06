//! String-valued enums whose value set Alpaca can grow without notice.
//!
//! `wire_enum!` declares the enum and its wire strings in one table, then
//! derives `as_str`, `Display`, `Deserialize` and, for enums the crate also
//! sends, `Serialize` from it, so encoding and decoding cannot disagree.
//! Every enum it builds ends in an `Other(Unrecognized<Self>)` variant that
//! keeps an unrecognized value verbatim instead of failing the whole response.
//! Only deserialization builds an [`Unrecognized`], only for a string no
//! variant of the enum being decoded has, and branded with that enum, so an
//! `Other` never holds a value its own enum models.
//! Prefix the enum with `decode_only:` when Alpaca only ever sends it.

use std::fmt;
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;

/// A wire value this version of the crate does not recognize, kept exactly
/// as Alpaca sent it, for the enum `E` it was decoded as.
///
/// Only deserialization creates one, and only for a string no variant of `E`
/// has. It is opaque: read the value through the enum's own `as_str`, which
/// returns the same string before and after a later release gives the value
/// its own variant. The brand keeps a value one enum did not recognize out of
/// another enum's `Other`:
///
/// ```compile_fail
/// use oxidized_alpaca::orders::{OrderStatus, Side};
///
/// fn moved(status: OrderStatus) -> Option<Side> {
///     match status {
///         OrderStatus::Other(raw) => Some(Side::Other(raw)),
///         _ => None,
///     }
/// }
/// ```
pub struct Unrecognized<E> {
    raw: String,
    of: PhantomData<fn() -> E>,
}

impl<E> Unrecognized<E> {
    pub(crate) fn new(raw: impl Into<String>) -> Self {
        Self {
            raw: raw.into(),
            of: PhantomData,
        }
    }

    pub(crate) fn as_str(&self) -> &str {
        &self.raw
    }
}

impl<E> Clone for Unrecognized<E> {
    fn clone(&self) -> Self {
        Self::new(self.raw.clone())
    }
}

impl<E> fmt::Debug for Unrecognized<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Unrecognized").field(&self.raw).finish()
    }
}

impl<E> PartialEq for Unrecognized<E> {
    fn eq(&self, other: &Self) -> bool {
        self.raw == other.raw
    }
}

impl<E> Eq for Unrecognized<E> {}

impl<E> Hash for Unrecognized<E> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.raw.hash(state);
    }
}

/// Declares an open string enum. See the module docs.
macro_rules! wire_enum {
    (decode_only: $(#[$meta:meta])* $vis:vis enum $name:ident $body:tt) => {
        $crate::wire_enum::wire_enum! { @define $(#[$meta])* $vis enum $name $body }
    };
    ($(#[$meta:meta])* $vis:vis enum $name:ident $body:tt) => {
        $crate::wire_enum::wire_enum! { @define $(#[$meta])* $vis enum $name $body }

        impl ::serde::Serialize for $name {
            fn serialize<S: ::serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_str(self.as_str())
            }
        }
    };
    (
        @define
        $(#[$meta:meta])*
        $vis:vis enum $name:ident {
            $(
                $(#[$vmeta:meta])*
                $variant:ident => $wire:literal,
            )+
        }
    ) => {
        $(#[$meta])*
        ///
        /// A value this version of the crate does not recognize decodes to
        #[doc = concat!("[`", stringify!($name), "::Other`]")]
        /// with the wire string intact.
        #[derive(Clone, Debug, PartialEq, Eq, Hash)]
        #[non_exhaustive]
        $vis enum $name {
            $(
                $(#[$vmeta])*
                ///
                #[doc = concat!("Wire value: `", $wire, "`.")]
                $variant,
            )+
            /// A value not listed above, kept exactly as Alpaca sent it; read it
            #[doc = concat!("through [`", stringify!($name), "::as_str`].")]
            Other($crate::Unrecognized<$name>),
        }

        impl $name {
            /// The string Alpaca uses for this value on the wire.
            #[must_use]
            pub fn as_str(&self) -> &str {
                match self {
                    $(Self::$variant => $wire,)+
                    Self::Other(raw) => raw.as_str(),
                }
            }

            /// Maps a wire string to a known variant, or `None` if it is not one.
            fn from_known(raw: &str) -> Option<Self> {
                match raw {
                    $($wire => Some(Self::$variant),)+
                    _ => None,
                }
            }
        }

        impl ::std::fmt::Display for $name {
            fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                f.write_str(self.as_str())
            }
        }

        impl<'de> ::serde::Deserialize<'de> for $name {
            fn deserialize<D: ::serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                struct Visitor;

                impl ::serde::de::Visitor<'_> for Visitor {
                    type Value = $name;

                    fn expecting(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                        f.write_str(concat!("a ", stringify!($name), " string"))
                    }

                    fn visit_str<E: ::serde::de::Error>(self, raw: &str) -> Result<$name, E> {
                        Ok($name::from_known(raw)
                            .unwrap_or_else(|| $name::Other($crate::Unrecognized::new(raw))))
                    }

                    fn visit_string<E: ::serde::de::Error>(self, raw: String) -> Result<$name, E> {
                        Ok($name::from_known(&raw)
                            .unwrap_or_else(|| $name::Other($crate::Unrecognized::new(raw))))
                    }
                }

                deserializer.deserialize_str(Visitor)
            }
        }
    };
}

pub(crate) use wire_enum;

#[cfg(test)]
mod tests {
    wire_enum! {
        /// Test enum.
        pub enum Fruit {
            /// An apple.
            Apple => "apple",
            /// A blood orange, spelled the way the wire spells it.
            BloodOrange => "BLOOD-orange",
        }
    }

    #[test]
    fn deserializing_builds_other_only_for_a_string_no_variant_has() {
        assert_eq!(
            serde_json::from_str::<Fruit>(r#""APPLE""#).unwrap(),
            Fruit::Other(super::Unrecognized::new("APPLE"))
        );
    }

    #[test]
    fn known_values_decode_to_their_variant() {
        assert_eq!(
            serde_json::from_str::<Fruit>(r#""apple""#).unwrap(),
            Fruit::Apple
        );
        assert_eq!(
            serde_json::from_str::<Fruit>(r#""BLOOD-orange""#).unwrap(),
            Fruit::BloodOrange
        );
    }

    #[test]
    fn unknown_values_decode_to_other_verbatim() {
        assert_eq!(
            serde_json::from_str::<Fruit>(r#""kiwi""#).unwrap(),
            Fruit::Other(super::Unrecognized::new("kiwi"))
        );
    }

    #[test]
    fn owned_string_input_decodes_the_same_way() {
        let known: Fruit = serde_json::from_value(serde_json::json!("apple")).unwrap();
        let unknown: Fruit = serde_json::from_value(serde_json::json!("kiwi")).unwrap();
        assert_eq!(known, Fruit::Apple);
        assert_eq!(unknown, Fruit::Other(super::Unrecognized::new("kiwi")));
    }

    #[test]
    fn values_round_trip_through_serialize() {
        for fruit in [
            Fruit::Apple,
            Fruit::BloodOrange,
            Fruit::Other(super::Unrecognized::new("kiwi")),
        ] {
            let json = serde_json::to_string(&fruit).unwrap();
            assert_eq!(json, format!("\"{}\"", fruit.as_str()));
            assert_eq!(serde_json::from_str::<Fruit>(&json).unwrap(), fruit);
        }
    }

    #[test]
    fn display_is_the_wire_string() {
        assert_eq!(Fruit::BloodOrange.to_string(), "BLOOD-orange");
        assert_eq!(
            Fruit::Other(super::Unrecognized::new("kiwi")).to_string(),
            "kiwi"
        );
    }

    #[test]
    fn non_string_input_is_still_an_error() {
        assert!(serde_json::from_str::<Fruit>("42").is_err());
    }

    /// Every enum decoded from an Alpaca response must accept a value this
    /// crate has never seen, rather than failing the whole response.
    #[test]
    fn every_response_enum_accepts_unknown_values() {
        macro_rules! assert_open {
            ($($ty:ty),+ $(,)?) => {$(
                let raw = "a_value_alpaca_added_later";
                let decoded: $ty = serde_json::from_str(&format!("\"{raw}\"")).unwrap_or_else(|e| {
                    panic!("{} rejected an unknown value: {e}", stringify!($ty))
                });
                assert_eq!(decoded.as_str(), raw, "{} lost the raw value", stringify!($ty));
            )+};
        }

        assert_open!(
            crate::AssetClass,
            crate::CryptoTakerSide,
            crate::orders::Side,
            crate::orders::OrderType,
            crate::orders::TimeInForce,
            crate::orders::OrderClass,
            crate::orders::PositionIntent,
            crate::orders::OrderStatus,
        );

        #[cfg(feature = "restful")]
        {
            use crate::restful::market_data::news::NewsImageSize;
            use crate::restful::trading::{
                account_activities::{ActivitySide, ActivityStatus, ActivityType, FillType},
                account_configurations::{DtbpCheck, PdtCheck, TradeConfirmEmail},
                accounts::{AccountStatus, Currency},
                assets::{AssetAttribute, BorrowStatus, Exchange, Status},
                options_contracts::{ContractStatus, OptionStyle, OptionType},
                portfolio_history::HistoryTimeFrame,
                positions::PositionSide,
            };
            assert_open!(
                NewsImageSize,
                ActivitySide,
                ActivityStatus,
                ActivityType,
                FillType,
                DtbpCheck,
                PdtCheck,
                TradeConfirmEmail,
                AccountStatus,
                Currency,
                AssetAttribute,
                BorrowStatus,
                Exchange,
                Status,
                ContractStatus,
                OptionStyle,
                OptionType,
                HistoryTimeFrame,
                PositionSide,
            );
        }

        #[cfg(feature = "streaming")]
        {
            use crate::streaming::ControlMessage;
            use crate::streaming::messages::{
                stock::TradeCancelAction,
                trade_update::{AuthorizationStatus, TradeUpdateEvent},
            };
            assert_open!(
                ControlMessage,
                TradeCancelAction,
                AuthorizationStatus,
                TradeUpdateEvent,
            );
        }
    }
}
