use crate::AccountId;
use crate::restful::{TradingClient, string_as_decimal, string_as_optional_decimal};
use crate::wire_enum::wire_enum;
use jiff::{Timestamp, civil::Date};
use reqwest::Method;
use rust_decimal::Decimal;
use serde::Deserialize;

wire_enum! {
    decode_only:
    /// `AccountStatus` represents the current status of an Alpaca account.
    pub enum AccountStatus {
        /// The account is onboarding.
        Onboarding => "ONBOARDING",
        /// The account application submission failed for some reason.
        SubmissionFailed => "SUBMISSION_FAILED",
        /// The account has been submitted for review.
        Submitted => "SUBMITTED",
        /// The account information is being updated.
        Updated => "ACCOUNT_UPDATED",
        /// The final account approval is pending.
        ApprovalPending => "APPROVAL_PENDING",
        /// The account is active and ready for trading.
        Active => "ACTIVE",
        /// The account application has been rejected.
        Rejected => "REJECTED",
        /// An account status Alpaca lists but does not describe.
        Inactive => "INACTIVE",
        /// An account status Alpaca lists but does not describe.
        PaperOnly => "PAPER_ONLY",
        /// An account status Alpaca lists but does not describe.
        Approved => "APPROVED",
        /// An account status Alpaca lists but does not describe.
        AccountClosed => "ACCOUNT_CLOSED",
        /// An account status Alpaca lists but does not describe.
        AccountClosedPending => "ACCOUNT_CLOSED_PENDING",
        /// An account status Alpaca lists but does not describe.
        ActionRequired => "ACTION_REQUIRED",
        /// An account status Alpaca lists but does not describe.
        Limited => "LIMITED",
    }
}

wire_enum! {
    decode_only:
    /// Account base currency. Alpaca currently denominates every account in USD.
    pub enum Currency {
        /// US dollars.
        USD => "USD",
    }
}

/// `AccountDetails` is returned by the Alpaca API when requesting account information
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[non_exhaustive]
pub struct AccountDetails {
    /// Alpaca account ID
    pub id: AccountId,
    /// Alpaca account number
    pub account_number: String,
    /// Current status of the account
    pub status: AccountStatus,
    /// Default currency for account
    pub currency: Currency,
    /// Account cash balance
    #[serde(deserialize_with = "string_as_decimal")]
    pub cash: Decimal,
    /// Current available non-margin dollar buying power
    #[serde(deserialize_with = "string_as_decimal")]
    pub non_marginable_buying_power: Decimal,
    /// The fees collected.
    #[serde(deserialize_with = "string_as_decimal")]
    pub accrued_fees: Decimal,
    /// Whether or not the account has been flagged as a pattern day trader.
    ///
    /// `None` when Alpaca omits the field. Following changes to pattern day
    /// trading regulation in 2026, this and the other day-trading fields
    /// ([`daytrade_count`](Self::daytrade_count),
    /// [`daytrading_buying_power`](Self::daytrading_buying_power)) are not
    /// returned for accounts where they no longer apply.
    #[serde(default)]
    pub pattern_day_trader: Option<bool>,
    /// User setting. If true, the account is not allowed to place orders.
    pub trade_suspended_by_user: bool,
    /// If true, the account is not allowed to place orders.
    pub trading_blocked: bool,
    /// If true, the account is not allowed to request money transfers.
    pub transfers_blocked: bool,
    /// If true, account activity by user is prohibited.
    pub account_blocked: bool,
    /// Timestamp this account was created at
    pub created_at: Timestamp,
    /// Flag to denote whether or not the account is permitted to short
    pub shorting_enabled: bool,
    /// Real-time MtM value of all long positions held in the account
    #[serde(deserialize_with = "string_as_decimal")]
    pub long_market_value: Decimal,
    /// Real-time MtM value of all short positions held in the account
    #[serde(deserialize_with = "string_as_decimal")]
    pub short_market_value: Decimal,
    /// Cash + long_market_value + short_market_value
    #[serde(deserialize_with = "string_as_decimal")]
    pub equity: Decimal,
    /// Equity as of previous trading day at 16:00:00 ET
    #[serde(deserialize_with = "string_as_decimal")]
    pub last_equity: Decimal,
    /// Buying power multiplier that represents account margin classification;
    /// valid values:
    /// - 1 (standard limited margin account with 1x buying power)
    /// - 2 (reg T margin account with 2x intraday and overnight buying power; this is the default for all non-PDT accounts with $2,000 or more equity)
    /// - 4 (PDT account with 4x intraday buying power and 2x reg T overnight buying power)
    #[serde(deserialize_with = "string_as_decimal")]
    pub multiplier: Decimal,
    /// Current available $ buying power
    #[serde(deserialize_with = "string_as_decimal")]
    pub buying_power: Decimal,
    /// Reg T initial margin requirement (continuously updated value)
    #[serde(deserialize_with = "string_as_decimal")]
    pub initial_margin: Decimal,
    /// Maintenance margin requirement (continuously updated value)
    #[serde(deserialize_with = "string_as_decimal")]
    pub maintenance_margin: Decimal,
    /// Value of special memorandum account
    #[serde(deserialize_with = "string_as_decimal")]
    pub sma: Decimal,
    /// The current number of daytrades that have been made in the last 5 trading days (inclusive of today).
    ///
    /// `None` when Alpaca omits the field (see
    /// [`pattern_day_trader`](Self::pattern_day_trader)).
    #[serde(default)]
    pub daytrade_count: Option<u32>,
    /// The date of the snapshot for last_* fields
    pub balance_asof: Date,
    /// Account maintenance margin requirement on the previous trading day
    #[serde(deserialize_with = "string_as_decimal")]
    pub last_maintenance_margin: Decimal,
    /// Account buying power for day trades (continuously updated value).
    ///
    /// `None` when Alpaca omits the field (see
    /// [`pattern_day_trader`](Self::pattern_day_trader)).
    #[serde(deserialize_with = "string_as_optional_decimal", default)]
    pub daytrading_buying_power: Option<Decimal>,
    /// Account buying power under Regulation T
    #[serde(deserialize_with = "string_as_decimal")]
    pub regt_buying_power: Decimal,
    /// Account buying power for options trading
    #[serde(deserialize_with = "string_as_decimal", default)]
    pub options_buying_power: Decimal,
    /// The options trading level that was approved for this account.
    pub options_approved_level: u8,
    /// The effective options trading level of the account.
    pub options_trading_level: u8,
    /// The intraday adjustment by non_trade_activities such as fund deposit/withdraw.
    #[serde(deserialize_with = "string_as_decimal")]
    pub intraday_adjustments: Decimal,
    /// Pending regulatory fees for the account.
    #[serde(deserialize_with = "string_as_decimal")]
    pub pending_reg_taf_fees: Decimal,
    /// Cash pending transfer in.
    #[serde(deserialize_with = "string_as_optional_decimal", default)]
    pub pending_transfer_in: Option<Decimal>,
    /// Cash pending transfer out.
    #[serde(deserialize_with = "string_as_optional_decimal", default)]
    pub pending_transfer_out: Option<Decimal>,
}

impl TradingClient {
    /// Get the account information associated with the API key.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the response cannot be parsed.
    pub async fn get_account(&self) -> crate::Result<AccountDetails> {
        let request = self.request(Method::GET, "v2/account")?;
        self.send_and_deserialize(request).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_account_status_deserialization() {
        let json = r#"{
          "id": "ccd4e0fc-5416-4b75-bf7d-463c8dcad0fd",
          "admin_configurations": {},
          "user_configurations": null,
          "account_number": "PA3L2HG811OS",
          "status": "ACTIVE",
          "crypto_status": "ACTIVE",
          "options_approved_level": 2,
          "options_trading_level": 2,
          "currency": "USD",
          "buying_power": "189805.46",
          "regt_buying_power": "189805.46",
          "daytrading_buying_power": "0",
          "effective_buying_power": "189805.46",
          "non_marginable_buying_power": "94902.73",
          "options_buying_power": "94902.73",
          "bod_dtbp": "0",
          "cash": "94902.73",
          "accrued_fees": "0",
          "portfolio_value": "94902.73",
          "pattern_day_trader": true,
          "trading_blocked": false,
          "transfers_blocked": false,
          "account_blocked": false,
          "created_at": "2021-12-22T01:09:20.724911Z",
          "trade_suspended_by_user": false,
          "multiplier": "2",
          "shorting_enabled": true,
          "equity": "94902.73",
          "last_equity": "94902.73",
          "long_market_value": "0",
          "short_market_value": "0",
          "position_market_value": "0",
          "initial_margin": "0",
          "maintenance_margin": "0",
          "last_maintenance_margin": "0",
          "sma": "94902.73",
          "daytrade_count": 0,
          "balance_asof": "2024-12-30",
          "crypto_tier": 1,
          "intraday_adjustments": "0",
          "pending_reg_taf_fees": "0",
          "pending_transfer_in": "500.25",
          "pending_transfer_out": "0"
        }"#;
        let account: AccountDetails = serde_json::from_str(json).unwrap();
        assert_eq!(account.status, AccountStatus::Active);
        assert_eq!(account.cash, Decimal::from_str_exact("94902.73").unwrap());
        assert_eq!(
            account.pending_transfer_in,
            Some(Decimal::from_str_exact("500.25").unwrap())
        );
        assert_eq!(account.pending_transfer_out, Some(Decimal::ZERO));
        assert_eq!(account.pattern_day_trader, Some(true));
        assert_eq!(account.daytrade_count, Some(0));
        assert_eq!(
            account.daytrading_buying_power,
            Some(Decimal::from_str_exact("0").unwrap())
        );
    }

    /// As of mid-2026, following changes to pattern day trading regulation,
    /// Alpaca omits the `pattern_day_trader`, `daytrade_count`, and
    /// `daytrading_buying_power` fields for accounts where they no longer
    /// apply. `AccountDetails` must still deserialize such responses.
    #[tokio::test]
    async fn test_account_without_daytrading_fields() {
        let json = r#"{
          "id": "ccd4e0fc-5416-4b75-bf7d-463c8dcad0fd",
          "admin_configurations": {},
          "user_configurations": { "dtbp_check": "entry" },
          "account_number": "PA3L2HG811OS",
          "status": "ACTIVE",
          "crypto_status": "ACTIVE",
          "options_approved_level": 3,
          "options_trading_level": 3,
          "currency": "USD",
          "buying_power": "357947.64",
          "regt_buying_power": "178973.82",
          "effective_buying_power": "357947.64",
          "non_marginable_buying_power": "89486.91",
          "options_buying_power": "89486.91",
          "cash": "89486.91",
          "accrued_fees": "0",
          "portfolio_value": "94758.21",
          "trading_blocked": false,
          "transfers_blocked": false,
          "account_blocked": false,
          "created_at": "2021-12-22T01:09:20.724911Z",
          "trade_suspended_by_user": false,
          "multiplier": "4",
          "shorting_enabled": true,
          "equity": "94758.21",
          "last_equity": "94758.21",
          "long_market_value": "0",
          "short_market_value": "0",
          "position_market_value": "0",
          "initial_margin": "0",
          "maintenance_margin": "0",
          "last_maintenance_margin": "0",
          "sma": "94758.21",
          "balance_asof": "2026-07-10",
          "crypto_tier": 1,
          "intraday_adjustments": "0",
          "pending_reg_taf_fees": "0"
        }"#;
        let account: AccountDetails = serde_json::from_str(json).unwrap();
        assert_eq!(account.status, AccountStatus::Active);
        assert_eq!(account.pattern_day_trader, None);
        assert_eq!(account.daytrade_count, None);
        assert_eq!(account.daytrading_buying_power, None);
    }

    #[test]
    fn account_status_decodes_every_documented_value() {
        for (wire, expected) in [
            ("INACTIVE", AccountStatus::Inactive),
            ("PAPER_ONLY", AccountStatus::PaperOnly),
            ("ONBOARDING", AccountStatus::Onboarding),
            ("SUBMISSION_FAILED", AccountStatus::SubmissionFailed),
            ("SUBMITTED", AccountStatus::Submitted),
            ("ACCOUNT_UPDATED", AccountStatus::Updated),
            ("APPROVAL_PENDING", AccountStatus::ApprovalPending),
            ("ACTIVE", AccountStatus::Active),
            ("REJECTED", AccountStatus::Rejected),
            ("ACCOUNT_CLOSED", AccountStatus::AccountClosed),
            ("APPROVED", AccountStatus::Approved),
            (
                "ACCOUNT_CLOSED_PENDING",
                AccountStatus::AccountClosedPending,
            ),
            ("ACTION_REQUIRED", AccountStatus::ActionRequired),
            ("LIMITED", AccountStatus::Limited),
        ] {
            let parsed: AccountStatus = serde_json::from_str(&format!("\"{wire}\"")).unwrap();
            assert_eq!(parsed, expected, "{wire}");
        }
    }
}
