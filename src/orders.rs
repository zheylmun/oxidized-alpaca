//! Order domain types shared between the REST trading API and the
//! streaming trade-updates feed.

use jiff::Timestamp;
use rust_decimal::Decimal;
use serde::{Deserialize, Deserializer};

use crate::serde_helpers::{null_def_vec, string_as_decimal, string_as_optional_decimal};
use crate::wire_enum::wire_enum;
use crate::{AssetClass, AssetId, ClientOrderId, OrderId};

pub(crate) fn empty_string_as_none_order_class<'de, D>(
    deserializer: D,
) -> Result<Option<OrderClass>, D::Error>
where
    D: Deserializer<'de>,
{
    let opt = Option::<String>::deserialize(deserializer)?;
    match opt.as_deref() {
        None | Some("") => Ok(None),
        Some(s) => {
            OrderClass::deserialize(serde::de::value::StrDeserializer::<D::Error>::new(s)).map(Some)
        }
    }
}

wire_enum! {
    /// Side determines whether an order is a buy or sell order.
    pub enum Side {
        /// Buy order.
        Buy => "buy",
        /// Sell order.
        Sell => "sell",
    }
}

wire_enum! {
    /// Order type determines how an order should be executed.
    pub enum OrderType {
        /// Market order executed at current price.
        Market => "market",
        /// Limit order executed at specified price or better.
        Limit => "limit",
        /// Stop order triggered at a specified price.
        Stop => "stop",
        /// Stop limit order combining stop and limit prices.
        StopLimit => "stop_limit",
        /// Trailing stop order with a dynamic stop price.
        TrailingStop => "trailing_stop",
    }
}

wire_enum! {
    /// Time in force determines how long an order should remain active.
    pub enum TimeInForce {
        /// Valid for the trading day only.
        Day => "day",
        /// Good until canceled.
        Gtc => "gtc",
        /// Market on Open / Limit on Open.
        Opg => "opg",
        /// Market on Close / Limit on Close.
        Cls => "cls",
        /// Immediate or Cancel.
        Ioc => "ioc",
        /// Fill or Kill.
        Fok => "fok",
        /// Good till date. Event contracts only.
        Gtd => "gtd",
    }
}

wire_enum! {
    /// Order class for advanced order types.
    pub enum OrderClass {
        /// Simple single-leg order.
        Simple => "simple",
        /// Bracket order with take profit and stop loss.
        Bracket => "bracket",
        /// One-cancels-other order.
        Oco => "oco",
        /// One-triggers-other order.
        Oto => "oto",
        /// Multi-leg options order (2–4 option legs).
        Mleg => "mleg",
    }
}

wire_enum! {
    /// Per-leg position-intent for multi-leg options orders. Also reported on
    /// individual [`Order`] responses so callers can tell whether each fill is
    /// opening or closing a position.
    pub enum PositionIntent {
        /// Open a long position by buying.
        BuyToOpen => "buy_to_open",
        /// Close a short position by buying.
        BuyToClose => "buy_to_close",
        /// Open a short position by selling.
        SellToOpen => "sell_to_open",
        /// Close a long position by selling.
        SellToClose => "sell_to_close",
    }
}

wire_enum! {
    decode_only:
    /// Status of an order.
    pub enum OrderStatus {
        /// Order has been received and is new.
        New => "new",
        /// Order has been partially filled.
        PartiallyFilled => "partially_filled",
        /// Order has been completely filled.
        Filled => "filled",
        /// Order is done for the day.
        DoneForDay => "done_for_day",
        /// Order has been canceled.
        Canceled => "canceled",
        /// Order has expired.
        Expired => "expired",
        /// Order has been replaced.
        Replaced => "replaced",
        /// Order cancellation is pending.
        PendingCancel => "pending_cancel",
        /// Order replacement is pending.
        PendingReplace => "pending_replace",
        /// New order is pending acceptance.
        PendingNew => "pending_new",
        /// Order is waiting for review; once approved it can move to accepted,
        /// new, or a fill state. Rare.
        PendingReview => "pending_review",
        /// Order has been accepted.
        Accepted => "accepted",
        /// Order has been accepted for bidding.
        AcceptedForBidding => "accepted_for_bidding",
        /// Order has been stopped.
        Stopped => "stopped",
        /// Order has been rejected.
        Rejected => "rejected",
        /// Order has been suspended.
        Suspended => "suspended",
        /// Order has been calculated.
        Calculated => "calculated",
        /// Order is held.
        Held => "held",
    }
}

/// An order as returned by the Alpaca API.
#[derive(Clone, Debug, Deserialize)]
#[non_exhaustive]
pub struct Order {
    /// Order ID.
    pub id: OrderId,
    /// Client-specified order ID.
    pub client_order_id: ClientOrderId,
    /// Timestamp when the order was created.
    pub created_at: Timestamp,
    /// Timestamp when the order was last updated.
    pub updated_at: Option<Timestamp>,
    /// Timestamp when the order was submitted.
    pub submitted_at: Option<Timestamp>,
    /// Timestamp when the order was filled.
    pub filled_at: Option<Timestamp>,
    /// Timestamp when the order expired.
    pub expired_at: Option<Timestamp>,
    /// Timestamp when the order was canceled.
    pub canceled_at: Option<Timestamp>,
    /// Timestamp when cancellation of this order was requested.
    /// Populated on streaming trade-updates events; absent on REST responses.
    #[serde(default)]
    pub cancel_requested_at: Option<Timestamp>,
    /// Timestamp when the order failed (e.g. rejection by the venue).
    #[serde(default)]
    pub failed_at: Option<Timestamp>,
    /// Timestamp when the order was replaced by a successor order.
    #[serde(default)]
    pub replaced_at: Option<Timestamp>,
    /// ID of the order that replaced this one, if any.
    #[serde(default)]
    pub replaced_by: Option<OrderId>,
    /// ID of the order that this order replaces, if any.
    #[serde(default)]
    pub replaces: Option<OrderId>,
    /// Asset ID for the order.
    pub asset_id: AssetId,
    /// Asset class. Populated on streaming trade-updates events; may be
    /// absent on REST responses.
    #[serde(default)]
    pub asset_class: Option<AssetClass>,
    /// Ticker symbol.
    pub symbol: String,
    /// Quantity of shares to trade.
    #[serde(
        default,
        deserialize_with = "string_as_optional_decimal",
        skip_serializing_if = "Option::is_none"
    )]
    pub qty: Option<Decimal>,
    /// Notional (dollar) amount of the order.
    #[serde(
        default,
        deserialize_with = "string_as_optional_decimal",
        skip_serializing_if = "Option::is_none"
    )]
    pub notional: Option<Decimal>,
    /// Quantity of shares filled so far.
    #[serde(deserialize_with = "string_as_decimal")]
    pub filled_qty: Decimal,
    /// Average price at which shares were filled.
    #[serde(
        default,
        deserialize_with = "string_as_optional_decimal",
        skip_serializing_if = "Option::is_none"
    )]
    pub filled_avg_price: Option<Decimal>,
    /// Order type (market, limit, etc.).
    #[serde(rename = "type")]
    pub order_type: OrderType,
    /// Buy or sell side.
    pub side: Side,
    /// Time in force for the order.
    pub time_in_force: TimeInForce,
    /// Current order status.
    pub status: OrderStatus,
    /// Limit price for limit and stop-limit orders.
    #[serde(
        default,
        deserialize_with = "string_as_optional_decimal",
        skip_serializing_if = "Option::is_none"
    )]
    pub limit_price: Option<Decimal>,
    /// Stop price for stop and stop-limit orders.
    #[serde(
        default,
        deserialize_with = "string_as_optional_decimal",
        skip_serializing_if = "Option::is_none"
    )]
    pub stop_price: Option<Decimal>,
    /// Trail price for trailing stop orders.
    #[serde(
        default,
        deserialize_with = "string_as_optional_decimal",
        skip_serializing_if = "Option::is_none"
    )]
    pub trail_price: Option<Decimal>,
    /// Trail percent for trailing stop orders.
    #[serde(
        default,
        deserialize_with = "string_as_optional_decimal",
        skip_serializing_if = "Option::is_none"
    )]
    pub trail_percent: Option<Decimal>,
    /// High-water mark for trailing stop orders (the highest favorable price
    /// reached since the order was submitted).
    #[serde(
        default,
        deserialize_with = "string_as_optional_decimal",
        skip_serializing_if = "Option::is_none"
    )]
    pub hwm: Option<Decimal>,
    /// Whether extended hours trading is enabled.
    #[serde(default)]
    pub extended_hours: bool,
    /// Order class (simple, bracket, etc.).
    #[serde(default, deserialize_with = "empty_string_as_none_order_class")]
    pub order_class: Option<OrderClass>,
    /// Position intent reported per child order on multi-leg orders. Absent
    /// on legacy orders that pre-date Alpaca exposing this field.
    #[serde(default)]
    pub position_intent: Option<PositionIntent>,
    /// Legs of a multi-leg order. Empty for single-leg orders.
    #[serde(default, deserialize_with = "null_def_vec")]
    pub legs: Vec<Order>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn order_status_decodes_pending_review() {
        let parsed: OrderStatus = serde_json::from_str("\"pending_review\"").unwrap();
        assert_eq!(parsed, OrderStatus::PendingReview);
    }

    #[test]
    fn time_in_force_round_trips_gtd() {
        let parsed: TimeInForce = serde_json::from_str("\"gtd\"").unwrap();
        assert_eq!(parsed, TimeInForce::Gtd);
        assert_eq!(serde_json::to_string(&parsed).unwrap(), "\"gtd\"");
    }
}
