//! # Unknown message types
//!
//! A message whose `T` tag this version of the crate does not know decodes
//! to its feed's `Unknown` variant, and the rest of the frame still decodes.
//! serde reads the whole message into memory before it can skip it, so a
//! payload that copy cannot hold fails instead:
//!
//! - On the JSON feeds ([`StockStreamMessage`], [`CryptoStreamMessage`],
//!   [`NewsStreamMessage`]), a number too large for an [`f64`], an unpaired
//!   surrogate escape, or nesting past `serde_json`'s recursion limit fails
//!   the frame.
//! - On the MessagePack feed ([`OptionStreamMessage`]), nesting deep enough to
//!   exhaust the stack aborts the process, as it does for any message type.

/// Streaming stock market data message types.
pub mod stock;
pub use stock::{StockStreamMessage, StockSubscriptionList};

/// Streaming crypto market data message types.
pub mod crypto;
pub use crypto::{CryptoStreamMessage, CryptoSubscriptionList};

/// Streaming news message types.
pub mod news;
pub use news::{NewsStreamMessage, NewsSubscriptionList};

/// Streaming options market data message types.
pub mod option;
pub use option::{OptionStreamMessage, OptionSubscriptionList};

/// Streaming trade-updates (account/order events) message types.
pub mod trade_update;
pub use trade_update::TradeUpdate;
