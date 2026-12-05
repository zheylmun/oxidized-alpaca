use socketeer::JsonCodec;

use crate::{
    AccountType, Error,
    env::ApiKey,
    streaming::{
        client::{StreamProtocol, StreamProtocolCodec, StreamingClient, sealed},
        messages::{NewsStreamMessage, NewsSubscriptionList},
        wire::{ControlMessage, Request, StreamError},
    },
};

const NEWS_LIVE_URL: &str = "wss://stream.data.alpaca.markets/v1beta1/news";

/// Marker type wiring [`NewsStreamMessage`] / [`NewsSubscriptionList`] into the
/// shared [`StreamingClient`].
#[derive(Debug)]
pub struct NewsProtocol;

impl sealed::Sealed for NewsProtocol {}

impl StreamProtocol for NewsProtocol {
    type Message = NewsStreamMessage;
    type Subscriptions = NewsSubscriptionList;

    fn control(message: &Self::Message) -> Option<&ControlMessage> {
        message.control()
    }

    fn stream_error(message: &Self::Message) -> Option<&StreamError> {
        message.stream_error()
    }

    fn take_subscription_update(
        message: Self::Message,
    ) -> Result<Self::Subscriptions, Self::Message> {
        match message {
            NewsStreamMessage::Subscription(updated) => Ok(updated),
            other => Err(other),
        }
    }
}

impl StreamProtocolCodec for NewsProtocol {
    type Codec = JsonCodec<Vec<NewsStreamMessage>, Request<NewsSubscriptionList>>;
}

/// Client for streaming real-time news articles over a WebSocket connection.
pub type StreamingNewsClient = StreamingClient<NewsProtocol>;

impl StreamingNewsClient {
    /// Connect to Alpaca's news streaming feed using credentials loaded from
    /// the environment for `account_type`.
    pub async fn new(account_type: AccountType) -> Result<Self, Error> {
        let api_key = ApiKey::from_env(&account_type)?;
        Self::new_with_credentials(account_type, api_key).await
    }

    /// Connect to Alpaca's news streaming feed using explicitly supplied
    /// credentials.
    ///
    /// Paper and live accounts both stream news from the production host;
    /// `account_type` does not change the URL.
    pub async fn new_with_credentials(
        account_type: AccountType,
        api_key: ApiKey,
    ) -> Result<Self, Error> {
        Self::connect(api_key, news_url(account_type)).await
    }
}

/// Paper-trading keys stream from production: the `stream.data.sandbox`
/// host belongs to Alpaca's Broker API and rejects them.
fn news_url(_account_type: AccountType) -> &'static str {
    NEWS_LIVE_URL
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn news_stream_uses_production_host_for_every_account() {
        let live = news_url(AccountType::Live);
        assert_eq!(
            news_url(AccountType::Paper),
            live,
            "news must yield the same URL for live and paper accounts",
        );
        assert_eq!(live, "wss://stream.data.alpaca.markets/v1beta1/news");
    }
}
