use jiff::Timestamp;
use rust_decimal::Decimal;
use serde::de::{self, DeserializeSeed, IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

use crate::wire_enum::wire_enum;
use crate::{ExecutionId, OrderId, orders::Order, serde_helpers::string_as_optional_decimal};

/// Outgoing wire-protocol message used internally by the trade-updates
/// stream. Crate-private; callers reach the same behaviour through
/// [`crate::streaming::TradingUpdatesClient`].
#[derive(Clone, Debug, Serialize)]
#[serde(tag = "action")]
pub(crate) enum TradingUpdatesRequest {
    /// Authenticate with API key and secret.
    #[serde(rename = "auth")]
    Auth {
        /// API key ID.
        key: String,
        /// API secret key.
        secret: String,
    },
    /// Subscribe to streams (use `["trade_updates"]`).
    #[serde(rename = "listen")]
    Listen {
        /// Wrapper for the listen payload.
        data: ListenStreams,
    },
}

/// Body of the `listen` request. Crate-private wire-payload type.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct ListenStreams {
    /// Streams to subscribe to (only `trade_updates` is currently meaningful).
    pub streams: Vec<String>,
}

wire_enum! {
    decode_only:
    /// Authorization status returned in the `authorization` envelope.
    pub(crate) enum AuthorizationStatus {
        /// Credentials accepted.
        Authorized => "authorized",
        /// Credentials rejected.
        Unauthorized => "unauthorized",
    }
}

/// Payload of the `authorization` server envelope.
#[derive(Clone, Debug, Deserialize)]
pub(crate) struct Authorization {
    /// Authorization outcome.
    pub status: AuthorizationStatus,
}

/// Single execution leg reported alongside a multi-leg trade-update event.
#[derive(Clone, Debug, Deserialize)]
#[non_exhaustive]
pub struct TradeUpdateLeg {
    /// Execution ID for this leg.
    #[serde(default)]
    pub execution_id: Option<ExecutionId>,
    /// Order ID this leg belongs to.
    #[serde(default)]
    pub order_id: Option<OrderId>,
    /// Symbol for this leg.
    #[serde(default)]
    pub symbol: Option<String>,
    /// Quantity executed on this leg.
    #[serde(
        default,
        deserialize_with = "string_as_optional_decimal",
        skip_serializing_if = "Option::is_none"
    )]
    pub qty: Option<Decimal>,
    /// Execution price for this leg.
    #[serde(
        default,
        deserialize_with = "string_as_optional_decimal",
        skip_serializing_if = "Option::is_none"
    )]
    pub price: Option<Decimal>,
    /// Timestamp of this leg's execution.
    #[serde(default)]
    pub timestamp: Option<Timestamp>,
}

wire_enum! {
    /// Event types delivered on the `trade_updates` stream.
    pub enum TradeUpdateEvent {
        /// Order routed to exchanges.
        New => "new",
        /// Order accepted by the venue.
        Accepted => "accepted",
        /// Order is pending acceptance.
        PendingNew => "pending_new",
        /// Order completely filled.
        Fill => "fill",
        /// Partial fill.
        PartialFill => "partial_fill",
        /// Order canceled.
        Canceled => "canceled",
        /// Cancellation pending.
        PendingCancel => "pending_cancel",
        /// Cancel request rejected.
        OrderCancelRejected => "order_cancel_rejected",
        /// Order replaced.
        Replaced => "replaced",
        /// Replacement pending.
        PendingReplace => "pending_replace",
        /// Replace request rejected.
        OrderReplaceRejected => "order_replace_rejected",
        /// Order expired.
        Expired => "expired",
        /// Order rejected by the venue.
        Rejected => "rejected",
        /// Order stopped.
        Stopped => "stopped",
        /// Order suspended.
        Suspended => "suspended",
        /// Order done for the trading day.
        DoneForDay => "done_for_day",
        /// Order calculated.
        Calculated => "calculated",
    }
}

/// Payload of a `trade_updates` server envelope.
#[derive(Clone, Debug, Deserialize)]
#[non_exhaustive]
pub struct TradeUpdate {
    /// What happened to the order.
    pub event: TradeUpdateEvent,
    /// Unique execution identifier (present on fill / partial_fill).
    #[serde(default)]
    pub execution_id: Option<ExecutionId>,
    /// When the event occurred.
    pub timestamp: Timestamp,
    /// Fill price per share (present on fill / partial_fill).
    #[serde(
        default,
        deserialize_with = "string_as_optional_decimal",
        skip_serializing_if = "Option::is_none"
    )]
    pub price: Option<Decimal>,
    /// Quantity filled by this event.
    #[serde(
        default,
        deserialize_with = "string_as_optional_decimal",
        skip_serializing_if = "Option::is_none"
    )]
    pub qty: Option<Decimal>,
    /// Total position size after the event (positive = long, negative = short).
    #[serde(
        default,
        deserialize_with = "string_as_optional_decimal",
        skip_serializing_if = "Option::is_none"
    )]
    pub position_qty: Option<Decimal>,
    /// Server timestamp for multi-leg events.
    #[serde(default)]
    pub at: Option<Timestamp>,
    /// Unique event identifier for multi-leg events.
    #[serde(default)]
    pub event_id: Option<String>,
    /// Per-leg execution detail for multi-leg events.
    #[serde(default)]
    pub legs: Option<Vec<TradeUpdateLeg>>,
    /// The order this update applies to.
    pub order: Order,
}

/// Top-level envelope delivered by the trade-updates stream.
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Debug)]
pub(crate) enum TradingUpdatesMessage {
    /// Authentication outcome.
    Authorization(Authorization),
    /// Subscription confirmation.
    Listening,
    /// A trade update event.
    TradeUpdate(TradeUpdate),
    /// An envelope on a stream this version of the crate does not know.
    Other {
        /// The envelope's `stream` name, as Alpaca sent it.
        #[allow(
            dead_code,
            reason = "shown through Debug in the handshake's UnexpectedConnectionMessage"
        )]
        stream: String,
    },
}

impl<'de> Deserialize<'de> for TradingUpdatesMessage {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_struct(
            "TradingUpdatesMessage",
            &["stream", "data"],
            EnvelopeVisitor,
        )
    }
}

/// The streams whose `data` payload this crate decodes. As a seed it
/// decodes that payload into the matching message.
enum KnownStream {
    Authorization,
    Listening,
    TradeUpdates,
}

impl KnownStream {
    fn from_name(name: &str) -> Option<Self> {
        match name {
            "authorization" => Some(Self::Authorization),
            "listening" => Some(Self::Listening),
            "trade_updates" => Some(Self::TradeUpdates),
            _ => None,
        }
    }
}

impl<'de> DeserializeSeed<'de> for KnownStream {
    type Value = TradingUpdatesMessage;

    fn deserialize<D: serde::Deserializer<'de>>(self, data: D) -> Result<Self::Value, D::Error> {
        Ok(match self {
            Self::Authorization => {
                TradingUpdatesMessage::Authorization(Deserialize::deserialize(data)?)
            }
            Self::Listening => {
                IgnoredAny::deserialize(data)?;
                TradingUpdatesMessage::Listening
            }
            Self::TradeUpdates => {
                TradingUpdatesMessage::TradeUpdate(Deserialize::deserialize(data)?)
            }
        })
    }
}

/// The keys of a trade-updates envelope.
#[derive(Deserialize)]
#[serde(field_identifier, rename_all = "snake_case")]
enum EnvelopeField {
    Stream,
    Data,
    #[serde(other)]
    Other,
}

/// Decodes `data` straight into its payload type once `stream` is known.
/// A `data` that arrives before `stream` is kept as unparsed JSON text and
/// decoded the same way afterwards. Key order changes the result only at the
/// edges of what `serde_json` accepts: unparsed JSON text must be UTF-8, so
/// bytes that are not fail a `data` that comes first, even in a field the
/// payload ignores; and a `data` decoded in place counts the envelope's own
/// level against `serde_json`'s recursion limit, which unparsed text decoded
/// afterwards does not.
struct EnvelopeVisitor;

impl<'de> Visitor<'de> for EnvelopeVisitor {
    type Value = TradingUpdatesMessage;

    fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("a trade-updates envelope")
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
        let stream: String = seq
            .next_element()?
            .ok_or_else(|| de::Error::invalid_length(0, &self))?;
        if let Some(known) = KnownStream::from_name(&stream) {
            seq.next_element_seed(known)?
                .ok_or_else(|| de::Error::invalid_length(1, &self))
        } else {
            seq.next_element::<IgnoredAny>()?;
            Ok(TradingUpdatesMessage::Other { stream })
        }
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut stream: Option<String> = None;
        let mut decoded: Option<TradingUpdatesMessage> = None;
        let mut buffered: Option<Box<RawValue>> = None;
        while let Some(key) = map.next_key::<EnvelopeField>()? {
            match (key, &stream) {
                (EnvelopeField::Stream, Some(_)) => {
                    return Err(de::Error::duplicate_field("stream"));
                }
                (EnvelopeField::Data, _) if decoded.is_some() || buffered.is_some() => {
                    return Err(de::Error::duplicate_field("data"));
                }
                (EnvelopeField::Stream, None) => stream = Some(map.next_value()?),
                (EnvelopeField::Data, Some(name)) => {
                    decoded = Some(if let Some(known) = KnownStream::from_name(name) {
                        map.next_value_seed(known)?
                    } else {
                        map.next_value::<IgnoredAny>()?;
                        TradingUpdatesMessage::Other {
                            stream: name.clone(),
                        }
                    });
                }
                (EnvelopeField::Data, None) => buffered = Some(map.next_value()?),
                (EnvelopeField::Other, _) => {
                    map.next_value::<IgnoredAny>()?;
                }
            }
        }
        let stream = stream.ok_or_else(|| de::Error::missing_field("stream"))?;
        if let Some(message) = decoded {
            return Ok(message);
        }
        match KnownStream::from_name(&stream) {
            Some(known) => known
                .deserialize(buffered.as_deref().unwrap_or(RawValue::NULL))
                .map_err(de::Error::custom),
            None => Ok(TradingUpdatesMessage::Other { stream }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_stream_keeps_its_name() {
        let json = r#"{"stream":"account_updates","data":{"anything":true}}"#;
        match serde_json::from_str(json).unwrap() {
            TradingUpdatesMessage::Other { stream } => assert_eq!(stream, "account_updates"),
            other => panic!("expected Other, got {other:?}"),
        }
    }

    #[test]
    fn unknown_stream_payload_is_skipped_whatever_it_holds() {
        let deep = format!("{}{}", "[".repeat(200), "]".repeat(200));
        for data in ["1e400", r#""\ud800""#, deep.as_str()] {
            let json = format!(r#"{{"stream":"account_updates","data":{data}}}"#);
            let decoded = serde_json::from_str::<TradingUpdatesMessage>(&json);
            assert!(
                matches!(&decoded, Ok(TradingUpdatesMessage::Other { stream }) if stream == "account_updates"),
                "data = {}: {decoded:?}",
                &data[..data.len().min(12)]
            );
        }
    }

    #[test]
    fn a_repeated_envelope_key_is_an_error() {
        for json in [
            r#"{"stream":"account_updates","data":{},"stream":"trade_updates"}"#,
            r#"{"stream":"authorization","data":{"status":"authorized","action":"a"},"stream":"listening"}"#,
            r#"{"stream":"listening","data":{"streams":[]},"data":{"streams":[]}}"#,
            r#"{"data":{"streams":[]},"data":{"streams":[]},"stream":"listening"}"#,
        ] {
            let decoded = serde_json::from_str::<TradingUpdatesMessage>(json);
            assert!(decoded.is_err(), "{json}: {decoded:?}");
        }
    }

    #[test]
    fn array_form_envelope_decodes() {
        let json = r#"["listening",{"streams":["trade_updates"]}]"#;
        assert!(matches!(
            serde_json::from_str::<TradingUpdatesMessage>(json).unwrap(),
            TradingUpdatesMessage::Listening
        ));
        let json = r#"["account_updates",{"v":1e400}]"#;
        assert!(matches!(
            serde_json::from_str::<TradingUpdatesMessage>(json).unwrap(),
            TradingUpdatesMessage::Other { .. }
        ));
    }

    #[test]
    fn data_before_stream_still_decodes() {
        let json = r#"{"data":{"status":"authorized","x":1e400,"action":"authenticate"},"stream":"authorization"}"#;
        assert!(matches!(
            serde_json::from_str::<TradingUpdatesMessage>(json).unwrap(),
            TradingUpdatesMessage::Authorization(_)
        ));
        let json = r#"{"data":{"v":1e400,"s":"\ud800"},"stream":"account_updates"}"#;
        assert!(matches!(
            serde_json::from_str::<TradingUpdatesMessage>(json).unwrap(),
            TradingUpdatesMessage::Other { .. }
        ));
    }

    #[test]
    fn known_stream_with_a_bad_payload_is_still_an_error() {
        let json = r#"{"stream":"authorization","data":{"status":42}}"#;
        assert!(serde_json::from_str::<TradingUpdatesMessage>(json).is_err());
    }

    #[test]
    fn deserializes_authorization_authorized() {
        let json =
            r#"{"stream":"authorization","data":{"status":"authorized","action":"authenticate"}}"#;
        match serde_json::from_str(json).unwrap() {
            TradingUpdatesMessage::Authorization(auth) => {
                assert_eq!(auth.status, AuthorizationStatus::Authorized);
            }
            other => panic!("expected Authorization, got {other:?}"),
        }
    }

    #[test]
    fn deserializes_authorization_unauthorized() {
        let json = r#"{"stream":"authorization","data":{"status":"unauthorized","action":"authenticate"}}"#;
        match serde_json::from_str(json).unwrap() {
            TradingUpdatesMessage::Authorization(auth) => {
                assert_eq!(auth.status, AuthorizationStatus::Unauthorized);
            }
            other => panic!("expected Authorization, got {other:?}"),
        }
    }

    #[test]
    fn deserializes_listening() {
        let json = r#"{"stream":"listening","data":{"streams":["trade_updates"]}}"#;
        match serde_json::from_str(json).unwrap() {
            TradingUpdatesMessage::Listening => {}
            other => panic!("expected Listening, got {other:?}"),
        }
    }

    #[test]
    fn deserializes_fill_event() {
        let json = r#"{
            "stream":"trade_updates",
            "data":{
                "event":"fill",
                "execution_id":"2f63ea93-423d-4169-b3f6-3fdafc10c418",
                "timestamp":"2022-04-19T17:45:05.024916716Z",
                "price":"105.8988475",
                "qty":"1790.86",
                "position_qty":"0",
                "order":{
                    "id":"abc",
                    "client_order_id":"client-abc",
                    "created_at":"2022-04-19T17:45:00Z",
                    "updated_at":"2022-04-19T17:45:05Z",
                    "submitted_at":"2022-04-19T17:45:00Z",
                    "filled_at":"2022-04-19T17:45:05Z",
                    "expired_at":null,
                    "canceled_at":null,
                    "asset_id":"asset-1",
                    "symbol":"AAPL",
                    "qty":"1790.86",
                    "filled_qty":"1790.86",
                    "filled_avg_price":"105.8988475",
                    "type":"market",
                    "side":"buy",
                    "time_in_force":"day",
                    "status":"filled",
                    "extended_hours":false,
                    "order_class":"",
                    "legs":null
                }
            }
        }"#;
        match serde_json::from_str(json).unwrap() {
            TradingUpdatesMessage::TradeUpdate(update) => {
                assert_eq!(update.event, TradeUpdateEvent::Fill);
                assert_eq!(
                    update.execution_id.as_ref().map(ExecutionId::as_str),
                    Some("2f63ea93-423d-4169-b3f6-3fdafc10c418")
                );
                assert_eq!(update.qty, Some("1790.86".parse().unwrap()));
                assert_eq!(update.order.symbol, "AAPL");
            }
            other => panic!("expected TradeUpdate, got {other:?}"),
        }
    }

    #[test]
    fn deserializes_minimal_new_event_without_price_or_qty() {
        let json = r#"{
            "stream":"trade_updates",
            "data":{
                "event":"new",
                "timestamp":"2022-04-19T17:45:00Z",
                "order":{
                    "id":"abc",
                    "client_order_id":"client-abc",
                    "created_at":"2022-04-19T17:45:00Z",
                    "updated_at":null,
                    "submitted_at":null,
                    "filled_at":null,
                    "expired_at":null,
                    "canceled_at":null,
                    "asset_id":"asset-1",
                    "symbol":"AAPL",
                    "qty":"100",
                    "filled_qty":"0",
                    "type":"market",
                    "side":"buy",
                    "time_in_force":"day",
                    "status":"new",
                    "extended_hours":false
                }
            }
        }"#;
        match serde_json::from_str(json).unwrap() {
            TradingUpdatesMessage::TradeUpdate(update) => {
                assert_eq!(update.event, TradeUpdateEvent::New);
                assert!(update.price.is_none());
                assert!(update.qty.is_none());
                assert!(update.execution_id.is_none());
            }
            other => panic!("expected TradeUpdate, got {other:?}"),
        }
    }

    /// Unknown fields inside a known stream's payload are skipped by the
    /// parser, whatever they hold, as they were before the envelope was
    /// decoded by hand.
    #[test]
    fn known_stream_ignores_unknown_fields_the_parser_can_only_skip() {
        let deep = format!("{}{}", "[".repeat(200), "]".repeat(200));
        for extra in ["1e400", r#""\ud800""#, deep.as_str()] {
            let decoded = serde_json::from_slice::<TradingUpdatesMessage>(&envelope(
                "trade_updates",
                extra.as_bytes(),
                false,
            ));
            assert!(
                matches!(decoded, Ok(TradingUpdatesMessage::TradeUpdate(_))),
                "extra = {}: {decoded:?}",
                &extra[..extra.len().min(12)]
            );
        }
    }

    #[test]
    fn each_event_variant_round_trips_via_snake_case() {
        // Covers every event documented at
        // https://docs.alpaca.markets/docs/websocket-streaming. If Alpaca
        // renames or adds an event, this test should fail loudly.
        let cases = [
            (TradeUpdateEvent::New, "\"new\""),
            (TradeUpdateEvent::Accepted, "\"accepted\""),
            (TradeUpdateEvent::PendingNew, "\"pending_new\""),
            (TradeUpdateEvent::Fill, "\"fill\""),
            (TradeUpdateEvent::PartialFill, "\"partial_fill\""),
            (TradeUpdateEvent::Canceled, "\"canceled\""),
            (TradeUpdateEvent::PendingCancel, "\"pending_cancel\""),
            (
                TradeUpdateEvent::OrderCancelRejected,
                "\"order_cancel_rejected\"",
            ),
            (TradeUpdateEvent::Replaced, "\"replaced\""),
            (TradeUpdateEvent::PendingReplace, "\"pending_replace\""),
            (
                TradeUpdateEvent::OrderReplaceRejected,
                "\"order_replace_rejected\"",
            ),
            (TradeUpdateEvent::Expired, "\"expired\""),
            (TradeUpdateEvent::Rejected, "\"rejected\""),
            (TradeUpdateEvent::Stopped, "\"stopped\""),
            (TradeUpdateEvent::Suspended, "\"suspended\""),
            (TradeUpdateEvent::DoneForDay, "\"done_for_day\""),
            (TradeUpdateEvent::Calculated, "\"calculated\""),
        ];
        for (variant, expected) in cases {
            assert_eq!(serde_json::to_string(&variant).unwrap(), expected);
            let parsed: TradeUpdateEvent = serde_json::from_str(expected).unwrap();
            assert_eq!(parsed, variant);
        }
    }

    const ORDER: &str = r#"{"id":"abc","client_order_id":"c","created_at":"2022-04-19T17:45:00Z","updated_at":null,"submitted_at":null,"filled_at":null,"expired_at":null,"canceled_at":null,"asset_id":"a","symbol":"AAPL","qty":"1","filled_qty":"0","type":"market","side":"buy","time_in_force":"day","status":"new","extended_hours":false}"#;

    fn kind(r: &Result<TradingUpdatesMessage, serde_json::Error>) -> String {
        match r {
            Ok(TradingUpdatesMessage::TradeUpdate(_)) => "TradeUpdate".into(),
            Ok(TradingUpdatesMessage::Other { stream }) => format!("Other({stream})"),
            Ok(m) => format!("{m:?}"),
            Err(e) => format!("Err({e})"),
        }
    }

    fn envelope(stream: &str, extra: &[u8], data_first: bool) -> Vec<u8> {
        let stream = format!("\"stream\":\"{stream}\"");
        let data = [
            br#""data":{"event":"new","timestamp":"2022-04-19T17:45:00Z","extra":"#.as_slice(),
            extra,
            br#","order":"#,
            ORDER.as_bytes(),
            b"}",
        ]
        .concat();
        let (first, second) = if data_first {
            (data.as_slice(), stream.as_bytes())
        } else {
            (stream.as_bytes(), data.as_slice())
        };
        [b"{".as_slice(), first, b",", second, b"}"].concat()
    }

    fn decode(
        stream: &str,
        extra: &[u8],
        data_first: bool,
    ) -> Result<TradingUpdatesMessage, serde_json::Error> {
        serde_json::from_slice(&envelope(stream, extra, data_first))
    }

    /// The codec decodes frames with `serde_json::from_slice`, Text and
    /// Binary frames alike.
    #[test]
    fn key_order_never_changes_the_result_for_valid_json() {
        let deep = format!("{}{}", "[".repeat(200), "]".repeat(200));
        let extras: [&[u8]; 3] = [b"1e400", br#""\ud800""#, deep.as_bytes()];
        for extra in extras {
            for stream in ["trade_updates", "account_updates"] {
                let stream_first = kind(&decode(stream, extra, false));
                let data_first = kind(&decode(stream, extra, true));
                assert_eq!(stream_first, data_first, "stream={stream}");
            }
        }
    }

    #[test]
    fn non_utf8_bytes_fail_a_data_that_comes_first() {
        let extra = b"\"\xff\xfe\"";
        assert_eq!(kind(&decode("trade_updates", extra, false)), "TradeUpdate");
        assert!(decode("trade_updates", extra, true).is_err());
    }

    /// An order whose `legs` nest `depth` orders deep.
    fn nested_order(depth: usize) -> String {
        let fields = ORDER.strip_suffix('}').unwrap();
        let mut order = format!("{fields},\"legs\":[]}}");
        for _ in 0..depth {
            order = format!("{fields},\"legs\":[{order}]}}");
        }
        order
    }

    fn frame(depth: usize, data_first: bool) -> String {
        let data = format!(
            r#""data":{{"event":"new","timestamp":"2022-04-19T17:45:00Z","order":{}}}"#,
            nested_order(depth)
        );
        let stream = r#""stream":"trade_updates""#;
        if data_first {
            format!("{{{data},{stream}}}")
        } else {
            format!("{{{stream},{data}}}")
        }
    }

    #[test]
    fn only_a_data_decoded_in_place_counts_the_envelope_against_the_recursion_limit() {
        let decode = |depth, data_first| {
            serde_json::from_str::<TradingUpdatesMessage>(&frame(depth, data_first)).is_ok()
        };
        let limit = (0..128)
            .find(|&depth| !decode(depth, false))
            .expect("nested legs reach the recursion limit");
        for depth in 0..=limit {
            assert!(decode(depth, true), "depth {depth}");
        }
    }
}
