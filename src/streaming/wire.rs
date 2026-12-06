use serde::{Deserialize, Serialize};

use crate::wire_enum::wire_enum;

wire_enum! {
    /// Server control message indicating connection or authentication success.
    pub enum ControlMessage {
        /// Connection to the streaming server was successful.
        Connected => "connected",
        /// Authentication was successful.
        Authenticated => "authenticated",
    }
}

/// A streaming error code this version of the crate does not recognize, kept
/// exactly as Alpaca sent it. Only decoding creates one. It is opaque: read
/// the code through [`StreamErrorCode::code`].
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct UnrecognizedCode(u16);

/// Declares [`StreamErrorCode`] from one variant-to-code table, so the
/// encode and decode directions cannot disagree.
macro_rules! stream_error_codes {
    ($($(#[$vmeta:meta])* $variant:ident => $code:literal,)+) => {
        /// Error codes returned by the streaming API.
        ///
        /// An unrecognized code that fits in a [`u16`] decodes to
        /// [`StreamErrorCode::Other`] with the number intact, so the
        /// surrounding [`StreamError`] still reaches the caller. A code
        /// outside that range is a decode error.
        #[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
        #[non_exhaustive]
        pub enum StreamErrorCode {
            $($(#[$vmeta])* $variant,)+
            /// A code not listed above, kept exactly as Alpaca sent it.
            Other(UnrecognizedCode),
        }

        impl StreamErrorCode {
            /// The numeric code Alpaca uses on the wire.
            #[must_use]
            pub const fn code(self) -> u16 {
                match self {
                    $(Self::$variant => $code,)+
                    Self::Other(code) => code.0,
                }
            }

            const fn from_code(code: u16) -> Self {
                match code {
                    $($code => Self::$variant,)+
                    other => Self::Other(UnrecognizedCode(other)),
                }
            }
        }
    };
}

stream_error_codes! {
    /// The request had invalid syntax.
    InvalidSyntax => 400,
    /// The client is not authenticated.
    NotAuthenticated => 401,
    /// Authentication credentials were rejected.
    AuthFailed => 402,
    /// The client is already authorized.
    AlreadyAuthorized => 403,
    /// The client did not authenticate within the server's window.
    AuthTimeout => 404,
    /// Subscription would exceed the account's symbol limit.
    SymbolLimitExceeded => 405,
    /// The account already holds the maximum number of concurrent connections.
    ConnectionLimitExceeded => 406,
    /// The client is consuming messages too slowly and is being disconnected.
    SlowClient => 407,
    /// The account's data plan does not include v2 streaming.
    V2NotEnabled => 408,
    /// The account's subscription level does not include this data.
    InsufficientSubscription => 409,
    /// The requested subscribe action is not valid for this feed.
    InvalidSubscribeAction => 410,
    /// The API key does not have the scope required for this subscription.
    InsufficientScope => 411,
}

impl Serialize for StreamErrorCode {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u16(self.code())
    }
}

impl<'de> Deserialize<'de> for StreamErrorCode {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        u16::deserialize(deserializer).map(Self::from_code)
    }
}

/// Error message from the streaming API.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[non_exhaustive]
pub struct StreamError {
    /// Error code indicating the type of error.
    pub code: StreamErrorCode,
    /// Human-readable error message.
    #[serde(rename = "msg")]
    pub message: String,
}

#[cfg(test)]
mod tests {
    use super::{StreamError, StreamErrorCode, UnrecognizedCode};

    /// Round-trip every documented Alpaca streaming error code, so a typo in
    /// the code table is caught at test time.
    #[test]
    fn stream_error_code_round_trip_all_variants() {
        for (code, expected) in [
            (400u16, StreamErrorCode::InvalidSyntax),
            (401, StreamErrorCode::NotAuthenticated),
            (402, StreamErrorCode::AuthFailed),
            (403, StreamErrorCode::AlreadyAuthorized),
            (404, StreamErrorCode::AuthTimeout),
            (405, StreamErrorCode::SymbolLimitExceeded),
            (406, StreamErrorCode::ConnectionLimitExceeded),
            (407, StreamErrorCode::SlowClient),
            (408, StreamErrorCode::V2NotEnabled),
            (409, StreamErrorCode::InsufficientSubscription),
            (410, StreamErrorCode::InvalidSubscribeAction),
            (411, StreamErrorCode::InsufficientScope),
        ] {
            let json = code.to_string();
            let decoded: StreamErrorCode = serde_json::from_str(&json)
                .unwrap_or_else(|e| panic!("failed to decode {code}: {e}"));
            assert_eq!(decoded, expected, "code {code} decoded to wrong variant");
            let reencoded = serde_json::to_string(&decoded).unwrap();
            assert_eq!(reencoded, json, "code {code} re-encoded to wrong number");
        }
    }

    #[test]
    fn unknown_stream_error_code_keeps_the_number() {
        let json = r#"{"code":499,"msg":"something new"}"#;
        let err: StreamError = serde_json::from_str(json).unwrap();
        assert_eq!(err.code, StreamErrorCode::Other(UnrecognizedCode(499)));
        assert_eq!(err.code.code(), 499);
        assert_eq!(serde_json::to_string(&err.code).unwrap(), "499");
    }

    #[test]
    fn stream_error_code_outside_u16_is_a_decode_error() {
        for json in [
            r#"{"code":70000,"msg":"x"}"#,
            r#"{"code":-1,"msg":"x"}"#,
            r#"{"code":400.5,"msg":"x"}"#,
        ] {
            assert!(serde_json::from_str::<StreamError>(json).is_err(), "{json}");
        }
    }

    #[test]
    fn stream_error_decodes_from_wire_payload() {
        // Mirrors what the per-feed message envelopes deliver after the
        // outer `{"T":"error", ...}` tag is consumed by serde.
        let json = r#"{"code":410,"msg":"invalid subscribe action"}"#;
        let err: StreamError = serde_json::from_str(json).unwrap();
        assert_eq!(err.code, StreamErrorCode::InvalidSubscribeAction);
        assert_eq!(err.message, "invalid subscribe action");
    }
}

/// Outgoing wire-protocol message used internally by the streaming
/// clients to talk to Alpaca. Crate-private; callers reach the same
/// behaviour through the client's `add_subscriptions` /
/// `remove_subscriptions` methods.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(tag = "action")]
pub(crate) enum Request<T> {
    /// Authenticate with API key and secret.
    #[serde(rename = "auth")]
    AuthMessage {
        /// API key ID.
        key: String,
        /// API secret key.
        secret: String,
    },
    /// Subscribe to streaming channels.
    #[serde(rename = "subscribe")]
    Subscribe(T),
    /// Unsubscribe from streaming channels.
    #[serde(rename = "unsubscribe")]
    Unsubscribe(T),
}
