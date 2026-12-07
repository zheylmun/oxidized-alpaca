use crate::restful::{SortDirection, TradingClient, string_as_optional_decimal};
use crate::wire_enum::wire_enum;
use crate::{ActivityId, OrderId};
use jiff::{Timestamp, civil::Date};
use reqwest::Method;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

/// Category filter accepted by the account-activities endpoint.
#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[non_exhaustive]
pub enum ActivityCategory {
    /// Trade-related activities only.
    #[serde(rename = "trade_activity")]
    Trade,
    /// Non-trade activities only.
    #[serde(rename = "non_trade_activity")]
    NonTrade,
}

wire_enum! {
    /// Type of account activity.
    ///
    /// [`ActivityType::Trans`], [`ActivityType::Misc`], [`ActivityType::Swp`] and
    /// [`ActivityType::Trd`] are filter values Alpaca never returns.
    pub enum ActivityType {
        /// Order fills, partial and full. Every trade activity has this type.
        Fill => "FILL",
        /// Cash transactions: [`ActivityType::CashDeposit`], [`ActivityType::CashReceipt`]
        /// and [`ActivityType::CashWithdrawal`].
        ///
        /// A filter value only; Alpaca does not return it as an activity type.
        Trans => "TRANS",
        /// A fixed group of less common activity types, such as
        /// [`ActivityType::AcatsCash`], [`ActivityType::Interest`] and
        /// [`ActivityType::JournalCash`].
        ///
        /// It does not include [`ActivityType::Fee`], [`ActivityType::CryptoFee`],
        /// [`ActivityType::Dividend`], [`ActivityType::Split`], [`ActivityType::Spinoff`],
        /// [`ActivityType::OptionCorporateAction`], [`ActivityType::VoluntaryOffering`],
        /// [`ActivityType::Withholding`], [`ActivityType::OnChainTransaction`] and a few
        /// others; filter by those directly.
        ///
        /// A filter value only; Alpaca does not return it as an activity type.
        Misc => "MISC",
        /// Accepted as a filter value; Alpaca omits these activities from results.
        Swp => "SWP",
        /// Accepted as a filter value; the spec does not describe it.
        Trd => "TRD",
        /// ACATS transfer of cash, in or out.
        AcatsCash => "ACATC",
        /// ACATS transfer of securities, in or out.
        AcatsSecurities => "ACATS",
        /// Allocation.
        Allocation => "ALLOC",
        /// Crypto fee.
        CryptoFee => "CFEE",
        /// Capital gains distribution.
        CapitalGainsDistribution => "CGD",
        /// Cash in lieu of stock.
        CashInLieu => "CIL",
        /// Cash deposit (+), including returned withdrawals.
        CashDeposit => "CSD",
        /// Cash receipt (-).
        CashReceipt => "CSR",
        /// Cash withdrawal (-), including returned deposits.
        CashWithdrawal => "CSW",
        /// Dividends.
        Dividend => "DIV",
        /// Dividend, long-term capital gains.
        DividendCapitalGainsLongTerm => "DIVCGL",
        /// Dividend, short-term capital gains.
        DividendCapitalGainsShortTerm => "DIVCGS",
        /// Dividend fee.
        DividendFee => "DIVFEE",
        /// Dividend adjusted for foreign tax withheld.
        DividendForeignTaxWithheld => "DIVFT",
        /// Dividend adjusted for NRA withholding.
        DividendNraWithheld => "DIVNRA",
        /// Dividend return of capital.
        DividendReturnOfCapital => "DIVROC",
        /// Dividend adjusted for TEFRA withholding.
        DividendTefraWithheld => "DIVTW",
        /// Tax-exempt dividend.
        DividendTaxExempt => "DIVTXEX",
        /// Dividend withholding.
        DividendWithholding => "DIVWH",
        /// DVP flip.
        DvpFlip => "DVF",
        /// Event contract expiration.
        EventContractExpiration => "ECEXP",
        /// External trade.
        ExternalTrade => "EXTRD",
        /// Fee denominated in USD; [`Activity::activity_sub_type`] names the
        /// specific fee.
        Fee => "FEE",
        /// Fixed income maturity.
        FixedIncomeMaturity => "FIMAT",
        /// FX conversion.
        FxConversion => "FXCNV",
        /// FX trade.
        FxTrade => "FXTRD",
        /// Interest, credit or margin.
        Interest => "INT",
        /// Interest adjusted for NRA withholding.
        InterestNraWithheld => "INTNRA",
        /// Interest adjusted for TEFRA withholding.
        InterestTefraWithheld => "INTTW",
        /// Inventory profit and loss.
        InventoryProfitAndLoss => "INVPNL",
        /// Journal entry.
        Journal => "JNL",
        /// Journal entry, cash.
        JournalCash => "JNLC",
        /// Journal entry, stock.
        JournalStock => "JNLS",
        /// Merger or acquisition.
        MergerAcquisition => "MA",
        /// Memopost.
        Memopost => "MEM",
        /// Name change.
        NameChange => "NC",
        /// Option assignment.
        OptionAssignment => "OPASN",
        /// Option corporate action.
        OptionCorporateAction => "OPCA",
        /// Option cash deliverable for a non-standard contract.
        OptionCashDeliverable => "OPCSH",
        /// Option exercise.
        OptionExercise => "OPEXC",
        /// Option expiration.
        OptionExpiration => "OPEXP",
        /// Option trade.
        OptionTrade => "OPTRD",
        /// Pass-through charge.
        PassThruCharge => "PTC",
        /// Pass-through rebate.
        PassThruRebate => "PTR",
        /// Reorganization.
        Reorganization => "REO",
        /// Worthless removal corporate action.
        WorthlessRemoval => "REORG",
        /// Symbol change.
        SymbolChange => "SC",
        /// Stock spin-off.
        Spinoff => "SPIN",
        /// Stock split.
        Split => "SPLIT",
        /// Subscription.
        Subscription => "SUB",
        /// Voluntary offering: a tender, warrant, rights or exchange offer.
        VoluntaryOffering => "VOF",
        /// Withholding.
        Withholding => "WH",
        /// Free of payment transfer.
        FreeOfPaymentTransfer => "FOPT",
        /// On-chain transaction: a blockchain deposit or withdrawal.
        OnChainTransaction => "OCT",
    }
}

wire_enum! {
    decode_only:
    /// Fill type of a trade activity.
    pub enum FillType {
        /// A complete fill.
        Fill => "fill",
        /// A partial fill.
        PartialFill => "partial_fill",
    }
}

wire_enum! {
    decode_only:
    /// Status of a non-trade activity.
    pub enum ActivityStatus {
        /// The activity executed.
        Executed => "executed",
        /// The activity is a correction.
        Correct => "correct",
        /// The activity was canceled.
        Canceled => "canceled",
    }
}

wire_enum! {
    decode_only:
    /// Side of a trade activity.
    ///
    /// Distinct from [`crate::orders::Side`]: order sides are only buy or sell,
    /// but trade activities also report short sales.
    pub enum ActivitySide {
        /// A buy.
        Buy => "buy",
        /// A sell.
        Sell => "sell",
        /// A short sale.
        SellShort => "sell_short",
    }
}

/// An account activity event.
#[derive(Clone, Debug, Deserialize)]
#[non_exhaustive]
pub struct Activity {
    /// Activity ID.
    pub id: ActivityId,
    /// Type of activity.
    pub activity_type: ActivityType,
    /// Sub-classification of the activity, when the API provides one.
    /// Free-form descriptor (e.g. `"FILL"`, `"PARTIAL_FILL"` on trade
    /// activities, or corporate-action sub-types on `OPCA`); preserved
    /// verbatim because Alpaca expands the vocabulary over time.
    #[serde(default)]
    pub activity_sub_type: Option<String>,
    /// Ticker symbol (for trade activities).
    #[serde(default)]
    pub symbol: Option<String>,
    /// Date of the activity.
    #[serde(default)]
    pub date: Option<Date>,
    /// Net dollar amount of the activity.
    #[serde(default, deserialize_with = "string_as_optional_decimal")]
    pub net_amount: Option<Decimal>,
    /// Quantity of shares.
    #[serde(default, deserialize_with = "string_as_optional_decimal")]
    pub qty: Option<Decimal>,
    /// Per-share amount (e.g., dividend per share).
    #[serde(default, deserialize_with = "string_as_optional_decimal")]
    pub per_share_amount: Option<Decimal>,
    /// Price per share.
    #[serde(default, deserialize_with = "string_as_optional_decimal")]
    pub price: Option<Decimal>,
    /// Cumulative quantity filled.
    #[serde(default, deserialize_with = "string_as_optional_decimal")]
    pub cum_qty: Option<Decimal>,
    /// Remaining quantity to fill.
    #[serde(default, deserialize_with = "string_as_optional_decimal")]
    pub leaves_qty: Option<Decimal>,
    /// Buy, sell, or short-sale side (trade activities).
    #[serde(default)]
    pub side: Option<ActivitySide>,
    /// Associated order ID.
    #[serde(default)]
    pub order_id: Option<OrderId>,
    /// Timestamp of the transaction.
    #[serde(default)]
    pub transaction_time: Option<Timestamp>,
    /// Description of the activity.
    #[serde(default)]
    pub description: Option<String>,
    /// Fill type for trade activities (`fill` / `partial_fill`).
    #[serde(rename = "type", default)]
    pub transaction_type: Option<FillType>,
    /// Order status for trade activities.
    #[serde(default)]
    pub order_status: Option<crate::orders::OrderStatus>,
    /// Status of a non-trade activity.
    #[serde(default)]
    pub status: Option<ActivityStatus>,
    /// Creation timestamp (non-trade activities).
    #[serde(default)]
    pub created_at: Option<Timestamp>,
    /// CUSIP of the security involved (non-trade activities).
    #[serde(default)]
    pub cusip: Option<String>,
    /// Group ID linking activities with sibling relationships.
    #[serde(default)]
    pub group_id: Option<String>,
}

/// Default per-page batch size used internally when auto-paginating
/// account activities. The trading API caps `page_size` at 100.
const ACTIVITIES_PAGE_SIZE: u32 = 100;

/// Builder for listing account activities.
#[derive(Debug, Serialize)]
#[must_use]
pub struct ListActivitiesRequest<'a> {
    #[serde(skip)]
    client: &'a TradingClient,
    #[serde(skip)]
    activity_type: Option<ActivityType>,
    #[serde(skip)]
    limit: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    date: Option<Date>,
    #[serde(skip_serializing_if = "Option::is_none")]
    until: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    after: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    direction: Option<SortDirection>,
    #[serde(skip_serializing_if = "Option::is_none")]
    page_size: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    page_token: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    category: Option<ActivityCategory>,
}

impl ListActivitiesRequest<'_> {
    /// Filter by activity type.
    pub fn activity_type(mut self, activity_type: ActivityType) -> Self {
        self.activity_type = Some(activity_type);
        self
    }
    /// Filter by exact date.
    pub fn date(mut self, date: Date) -> Self {
        self.date = Some(date);
        self
    }
    /// Only return activities before this timestamp.
    pub fn until(mut self, until: Timestamp) -> Self {
        self.until = Some(until);
        self
    }
    /// Only return activities after this timestamp.
    pub fn after(mut self, after: Timestamp) -> Self {
        self.after = Some(after);
        self
    }
    /// Sort direction (ascending or descending).
    pub fn direction(mut self, direction: SortDirection) -> Self {
        self.direction = Some(direction);
        self
    }
    /// Cap the total number of activities returned across all
    /// auto-paginated pages.
    pub fn limit(mut self, limit: usize) -> Self {
        self.limit = Some(limit);
        self
    }
    /// Filter by activity category (trade or non-trade).
    pub fn category(mut self, category: ActivityCategory) -> Self {
        self.category = Some(category);
        self
    }

    /// Execute the request, auto-paginating until all matching activities are
    /// retrieved or the configured `limit` is reached.
    pub async fn execute(mut self) -> crate::Result<Vec<Activity>> {
        let cap = self.limit;
        let path = match &self.activity_type {
            Some(at) => format!("v2/account/activities/{at}"),
            None => "v2/account/activities".to_string(),
        };
        self.page_size = Some(ACTIVITIES_PAGE_SIZE);
        let mut all: Vec<Activity> = Vec::new();
        loop {
            let request = self.client.request(Method::GET, &path)?.query(&self);
            let page: Vec<Activity> = self.client.send_and_deserialize(request).await?;
            let received = page.len();
            let last_id = page.last().map(|a| a.id.as_str().to_string());
            all.extend(page);
            if let Some(cap) = cap
                && all.len() >= cap
            {
                all.truncate(cap);
                break;
            }
            if received < ACTIVITIES_PAGE_SIZE as usize {
                break;
            }
            match last_id {
                Some(id) => self.page_token = Some(id),
                None => break,
            }
        }
        Ok(all)
    }
}

impl TradingClient {
    /// List account activities with optional filters. The result is fully
    /// auto-paginated; the trading API's `page_size` parameter is managed
    /// internally.
    ///
    /// ```ignore
    /// let activities = client.list_activities()
    ///     .activity_type(ActivityType::Fill)
    ///     .limit(500)
    ///     .execute().await?;
    /// ```
    pub fn list_activities(&self) -> ListActivitiesRequest<'_> {
        ListActivitiesRequest {
            client: self,
            activity_type: None,
            limit: None,
            date: None,
            until: None,
            after: None,
            direction: None,
            page_size: None,
            page_token: None,
            category: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opca_round_trips() {
        let json = "\"OPCA\"";
        let parsed: ActivityType = serde_json::from_str(json).unwrap();
        assert_eq!(parsed, ActivityType::OptionCorporateAction);
        assert_eq!(parsed.to_string(), "OPCA");
        assert_eq!(serde_json::to_string(&parsed).unwrap(), json);
    }

    #[test]
    fn every_known_code_round_trips() {
        // Pins each variant's wire string so a typo in the manual ser/de
        // impl surfaces immediately.
        let cases = [
            (ActivityType::Fill, "\"FILL\""),
            (ActivityType::Trans, "\"TRANS\""),
            (ActivityType::Misc, "\"MISC\""),
            (ActivityType::Swp, "\"SWP\""),
            (ActivityType::Trd, "\"TRD\""),
            (ActivityType::AcatsCash, "\"ACATC\""),
            (ActivityType::AcatsSecurities, "\"ACATS\""),
            (ActivityType::Allocation, "\"ALLOC\""),
            (ActivityType::CryptoFee, "\"CFEE\""),
            (ActivityType::CapitalGainsDistribution, "\"CGD\""),
            (ActivityType::CashInLieu, "\"CIL\""),
            (ActivityType::CashDeposit, "\"CSD\""),
            (ActivityType::CashReceipt, "\"CSR\""),
            (ActivityType::CashWithdrawal, "\"CSW\""),
            (ActivityType::Dividend, "\"DIV\""),
            (ActivityType::DividendCapitalGainsLongTerm, "\"DIVCGL\""),
            (ActivityType::DividendCapitalGainsShortTerm, "\"DIVCGS\""),
            (ActivityType::DividendFee, "\"DIVFEE\""),
            (ActivityType::DividendForeignTaxWithheld, "\"DIVFT\""),
            (ActivityType::DividendNraWithheld, "\"DIVNRA\""),
            (ActivityType::DividendReturnOfCapital, "\"DIVROC\""),
            (ActivityType::DividendTefraWithheld, "\"DIVTW\""),
            (ActivityType::DividendTaxExempt, "\"DIVTXEX\""),
            (ActivityType::DividendWithholding, "\"DIVWH\""),
            (ActivityType::DvpFlip, "\"DVF\""),
            (ActivityType::EventContractExpiration, "\"ECEXP\""),
            (ActivityType::ExternalTrade, "\"EXTRD\""),
            (ActivityType::Fee, "\"FEE\""),
            (ActivityType::FixedIncomeMaturity, "\"FIMAT\""),
            (ActivityType::FxConversion, "\"FXCNV\""),
            (ActivityType::FxTrade, "\"FXTRD\""),
            (ActivityType::Interest, "\"INT\""),
            (ActivityType::InterestNraWithheld, "\"INTNRA\""),
            (ActivityType::InterestTefraWithheld, "\"INTTW\""),
            (ActivityType::InventoryProfitAndLoss, "\"INVPNL\""),
            (ActivityType::Journal, "\"JNL\""),
            (ActivityType::JournalCash, "\"JNLC\""),
            (ActivityType::JournalStock, "\"JNLS\""),
            (ActivityType::MergerAcquisition, "\"MA\""),
            (ActivityType::Memopost, "\"MEM\""),
            (ActivityType::NameChange, "\"NC\""),
            (ActivityType::OptionAssignment, "\"OPASN\""),
            (ActivityType::OptionCorporateAction, "\"OPCA\""),
            (ActivityType::OptionCashDeliverable, "\"OPCSH\""),
            (ActivityType::OptionExercise, "\"OPEXC\""),
            (ActivityType::OptionExpiration, "\"OPEXP\""),
            (ActivityType::OptionTrade, "\"OPTRD\""),
            (ActivityType::PassThruCharge, "\"PTC\""),
            (ActivityType::PassThruRebate, "\"PTR\""),
            (ActivityType::Reorganization, "\"REO\""),
            (ActivityType::WorthlessRemoval, "\"REORG\""),
            (ActivityType::SymbolChange, "\"SC\""),
            (ActivityType::Spinoff, "\"SPIN\""),
            (ActivityType::Split, "\"SPLIT\""),
            (ActivityType::Subscription, "\"SUB\""),
            (ActivityType::VoluntaryOffering, "\"VOF\""),
            (ActivityType::Withholding, "\"WH\""),
            (ActivityType::FreeOfPaymentTransfer, "\"FOPT\""),
            (ActivityType::OnChainTransaction, "\"OCT\""),
        ];
        for (variant, expected) in cases {
            assert_eq!(serde_json::to_string(&variant).unwrap(), expected);
            let parsed: ActivityType = serde_json::from_str(expected).unwrap();
            assert_eq!(parsed, variant);
        }
    }

    #[test]
    fn unknown_activity_type_falls_back_to_other() {
        let parsed: ActivityType = serde_json::from_str("\"NEWCODE\"").unwrap();
        assert_eq!(
            parsed,
            ActivityType::Other(crate::Unrecognized::new("NEWCODE"))
        );
        assert_eq!(serde_json::to_string(&parsed).unwrap(), "\"NEWCODE\"");
    }

    #[test]
    fn opca_activity_with_sub_type_deserializes() {
        let json = r#"{
            "id": "20250507000000000::abc",
            "activity_type": "OPCA",
            "activity_sub_type": "SPINOFF",
            "symbol": "AAPL",
            "date": "2025-05-07",
            "net_amount": "0.00",
            "description": "Option corporate action: spin-off"
        }"#;
        let activity: Activity = serde_json::from_str(json).unwrap();
        assert_eq!(activity.activity_type, ActivityType::OptionCorporateAction);
        assert_eq!(activity.activity_sub_type.as_deref(), Some("SPINOFF"));
        assert_eq!(activity.symbol.as_deref(), Some("AAPL"));
    }

    #[test]
    fn fill_activity_without_sub_type_deserializes() {
        let json = r#"{
            "id": "20250101000000000::xyz",
            "activity_type": "FILL",
            "symbol": "MSFT",
            "qty": "10",
            "price": "412.5",
            "side": "buy"
        }"#;
        let activity: Activity = serde_json::from_str(json).unwrap();
        assert_eq!(activity.activity_type, ActivityType::Fill);
        assert!(activity.activity_sub_type.is_none());
        assert_eq!(activity.qty, Some(Decimal::from(10)));
    }

    #[test]
    fn single_activity_lookup_response_deserializes() {
        let json = r#"{
            "id": "20250507000000000::abc",
            "activity_type": "DIV",
            "symbol": "AAPL",
            "date": "2025-05-07",
            "net_amount": "12.34",
            "per_share_amount": "0.24",
            "description": "Cash dividend"
        }"#;
        let activity: Activity = serde_json::from_str(json).unwrap();
        assert_eq!(activity.id.as_str(), "20250507000000000::abc");
        assert_eq!(activity.activity_type, ActivityType::Dividend);
        assert_eq!(activity.net_amount, Some(Decimal::new(1234, 2)));
        assert_eq!(activity.per_share_amount, Some(Decimal::new(24, 2)));
    }

    #[test]
    fn trade_activity_deserializes_type_and_order_status() {
        let json = r#"{
            "id": "20250507000000000::abc",
            "activity_type": "FILL",
            "type": "partial_fill",
            "order_status": "filled",
            "symbol": "AAPL",
            "qty": "10",
            "price": "150.25",
            "side": "buy",
            "transaction_time": "2025-05-07T13:30:00Z"
        }"#;
        let activity: Activity = serde_json::from_str(json).unwrap();
        assert_eq!(activity.transaction_type, Some(FillType::PartialFill));
        assert_eq!(
            activity.order_status,
            Some(crate::orders::OrderStatus::Filled)
        );
    }

    #[test]
    fn trade_activity_side_deserializes_including_short_sale() {
        // Regression: Alpaca reports short sales as `sell_short` on trade
        // activities, which is not a valid order side. Pin every known side
        // plus the unknown-value fallback.
        let cases = [
            ("buy", ActivitySide::Buy),
            ("sell", ActivitySide::Sell),
            ("sell_short", ActivitySide::SellShort),
        ];
        for (wire, expected) in cases {
            let json = format!(
                r#"{{"id":"20250507000000000::abc","activity_type":"FILL","symbol":"AAPL","qty":"10","price":"150.25","side":"{wire}"}}"#
            );
            let activity: Activity = serde_json::from_str(&json).unwrap();
            assert_eq!(activity.side, Some(expected));
        }
    }

    #[test]
    fn unknown_activity_side_falls_back_to_other() {
        let parsed: ActivitySide = serde_json::from_str("\"buy_to_cover\"").unwrap();
        assert_eq!(
            parsed,
            ActivitySide::Other(crate::Unrecognized::new("buy_to_cover"))
        );
    }

    #[test]
    fn non_trade_activity_deserializes_metadata_and_status() {
        let json = r#"{
            "id": "20250507000000000::def",
            "activity_type": "DIV",
            "date": "2025-05-07",
            "net_amount": "12.34",
            "status": "executed",
            "created_at": "2025-05-07T09:00:00Z",
            "cusip": "037833100",
            "group_id": "grp-1"
        }"#;
        let activity: Activity = serde_json::from_str(json).unwrap();
        assert_eq!(activity.status, Some(ActivityStatus::Executed));
        assert!(activity.created_at.is_some());
        assert_eq!(activity.cusip.as_deref(), Some("037833100"));
        assert_eq!(activity.group_id.as_deref(), Some("grp-1"));
    }

    #[test]
    fn unknown_fill_type_and_status_fall_back_to_other() {
        let json = r#"{
            "id": "20250507000000000::ghi",
            "activity_type": "FILL",
            "type": "some_new_fill_kind",
            "status": "some_new_status"
        }"#;
        let activity: Activity = serde_json::from_str(json).unwrap();
        assert_eq!(
            activity.transaction_type,
            Some(FillType::Other(crate::Unrecognized::new(
                "some_new_fill_kind"
            )))
        );
        assert_eq!(
            activity.status,
            Some(ActivityStatus::Other(crate::Unrecognized::new(
                "some_new_status"
            )))
        );
    }

    /// The `category` query parameter accepts `trade_activity` /
    /// `non_trade_activity`, not the bare `trade` / `non_trade`.
    #[test]
    fn category_serializes_to_spec_values() {
        assert_eq!(
            serde_json::to_string(&ActivityCategory::Trade).unwrap(),
            "\"trade_activity\""
        );
        assert_eq!(
            serde_json::to_string(&ActivityCategory::NonTrade).unwrap(),
            "\"non_trade_activity\""
        );
    }
}
