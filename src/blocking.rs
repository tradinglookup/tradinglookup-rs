//! Synchronous (blocking) HTTP client for TradingLookup open financial datasets.
//!
//! Enabled by default via the `blocking` Cargo feature.
//!
//! # Example
//!
//! ```no_run
//! use tradinglookup::{BlockingClient, PropMarket};
//!
//! fn main() -> tradinglookup::Result<()> {
//!     let client = BlockingClient::new()?;
//!     let futures = client.prop_plans(PropMarket::Futures)?;
//!     let uk_crypto = client.uk_crypto_licence_tracker()?;
//!     println!("Plans: {}, UK crypto platforms: {}", futures.plans.len(), uk_crypto.len());
//!     Ok(())
//! }
//! ```

use std::time::Duration;

use crate::error::{Error, Result};
use crate::models::{
    parse_catalog, parse_cfd_loss_rates, parse_economic_calendar, parse_market_hours,
    parse_prop_plans, parse_uk_crypto_licence_csv, parse_uk_crypto_licence_summary,
    CatalogResponse, CfdLossRatesResponse, EconomicCalendarResponse, MarketHoursResponse,
    PropMarket, PropPlansResponse, UkCryptoLicenceEntry, UkCryptoLicenceSummary,
};
use crate::{
    normalize_base_url, truncate_snippet, DEFAULT_BASE_URL, DEFAULT_USER_AGENT, PATH_CATALOG,
    PATH_CFD_LOSS_RATES, PATH_ECONOMIC_CALENDAR, PATH_MARKET_HOURS, PATH_UK_CRYPTO_LICENCE_CSV,
    PATH_UK_CRYPTO_LICENCE_SUMMARY,
};

const DEFAULT_TIMEOUT: Duration = Duration::from_secs(20);

/// Synchronous read-only client for TradingLookup CC BY 4.0 open datasets.
///
/// Documentation and catalog links:
/// - <https://tradinglookup.com/data/>
/// - <https://tradinglookup.com/for-ai-agents/>
#[derive(Debug, Clone)]
pub struct BlockingClient {
    base_url: String,
    http: reqwest::blocking::Client,
}

/// Builder for configuring a synchronous [`BlockingClient`].
#[derive(Debug, Clone)]
pub struct BlockingClientBuilder {
    base_url: String,
    timeout: Duration,
    user_agent: String,
    http: Option<reqwest::blocking::Client>,
}

impl Default for BlockingClientBuilder {
    fn default() -> Self {
        Self {
            base_url: DEFAULT_BASE_URL.to_owned(),
            timeout: DEFAULT_TIMEOUT,
            user_agent: DEFAULT_USER_AGENT.to_owned(),
            http: None,
        }
    }
}

impl BlockingClientBuilder {
    /// Sets a custom base URL (defaults to `https://tradinglookup.com`).
    pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into();
        self
    }

    /// Sets the per-request timeout (defaults to 20 seconds).
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Sets a custom `User-Agent` header value.
    pub fn user_agent(mut self, user_agent: impl Into<String>) -> Self {
        self.user_agent = user_agent.into();
        self
    }

    /// Supplies a pre-configured `reqwest::blocking::Client` instance.
    pub fn http_client(mut self, client: reqwest::blocking::Client) -> Self {
        self.http = Some(client);
        self
    }

    /// Builds the configured [`BlockingClient`].
    pub fn build(self) -> Result<BlockingClient> {
        let base_url = normalize_base_url(&self.base_url)?;
        let http = match self.http {
            Some(client) => client,
            None => reqwest::blocking::Client::builder()
                .timeout(self.timeout)
                .user_agent(self.user_agent)
                .build()?,
        };
        Ok(BlockingClient { base_url, http })
    }
}

impl BlockingClient {
    /// Creates a new synchronous client targeting `https://tradinglookup.com`.
    pub fn new() -> Result<Self> {
        Self::builder().build()
    }

    /// Returns a [`BlockingClientBuilder`] for custom timeouts, base URLs, or HTTP clients.
    pub fn builder() -> BlockingClientBuilder {
        BlockingClientBuilder::default()
    }

    /// Creates a new synchronous client targeting a custom base URL (useful for local tests).
    pub fn with_base_url(base_url: impl Into<String>) -> Result<Self> {
        Self::builder().base_url(base_url).build()
    }

    /// Returns the normalized base URL configured on this client.
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    fn get_text(&self, path: &str, accept: &str) -> Result<String> {
        let clean = if path.starts_with('/') {
            path.to_owned()
        } else {
            format!("/{path}")
        };
        let url = format!("{}{clean}", self.base_url);
        let response = self.http.get(&url).header("Accept", accept).send()?;
        let status = response.status();
        let text = response.text()?;
        if !status.is_success() {
            return Err(Error::Status {
                status: status.as_u16(),
                url,
                body: truncate_snippet(&text, 400),
            });
        }
        Ok(text)
    }

    /// Fetches priced prop firm plans and firm rules for `futures`, `forex`, or `crypto`.
    ///
    /// Endpoint: `/data/agent/prop-plans/{market}.json`.
    /// Canonical pages: <https://tradinglookup.com/prop-firms/> and
    /// <https://tradinglookup.com/prop-firms/tools/>.
    pub fn prop_plans(&self, market: PropMarket) -> Result<PropPlansResponse> {
        let body = self.get_text(market.endpoint_path(), "application/json")?;
        parse_prop_plans(&body)
    }

    /// Fetches retail CFD account loss rates with the mandatory FCA COBS 22.5 warning.
    ///
    /// Endpoint: `/data/agent/cfd-loss-rates.json`.
    /// Canonical page: <https://tradinglookup.com/brokers/cfd-loss-rates/>.
    pub fn cfd_loss_rates(&self) -> Result<CfdLossRatesResponse> {
        let body = self.get_text(PATH_CFD_LOSS_RATES, "application/json")?;
        parse_cfd_loss_rates(&body)
    }

    /// Fetches scheduled central bank policy decisions and macro economic releases.
    ///
    /// Endpoint: `/data/agent/economic-releases.json`.
    /// Canonical page: <https://tradinglookup.com/economic-calendar/>.
    pub fn economic_calendar(&self) -> Result<EconomicCalendarResponse> {
        let body = self.get_text(PATH_ECONOMIC_CALENDAR, "application/json")?;
        parse_economic_calendar(&body)
    }

    /// Fetches global exchange trading sessions, holidays, and early-close schedules.
    ///
    /// Endpoint: `/data/market-hours.json`.
    /// Canonical pages: <https://tradinglookup.com/market-hours/> and
    /// <https://tradinglookup.com/markets/>.
    pub fn market_hours(&self) -> Result<MarketHoursResponse> {
        let body = self.get_text(PATH_MARKET_HOURS, "application/json")?;
        parse_market_hours(&body)
    }

    /// Fetches all platform rows from the UK Crypto Licence Tracker CSV dataset.
    ///
    /// Endpoint: `/data/crypto-licence-uk.csv`.
    /// Canonical page: <https://tradinglookup.com/crypto-exchanges/uk-licence-tracker/>.
    pub fn uk_crypto_licence_tracker(&self) -> Result<Vec<UkCryptoLicenceEntry>> {
        let body = self.get_text(PATH_UK_CRYPTO_LICENCE_CSV, "text/csv, text/plain;q=0.9")?;
        parse_uk_crypto_licence_csv(&body)
    }

    /// Fetches aggregate summary metrics and FCA regime gateway dates for the UK Crypto Licence Tracker.
    ///
    /// Endpoint: `/data/crypto-licence-uk-summary.json`.
    /// Canonical page: <https://tradinglookup.com/crypto-exchanges/uk-licence-tracker/>.
    pub fn uk_crypto_licence_summary(&self) -> Result<UkCryptoLicenceSummary> {
        let body = self.get_text(PATH_UK_CRYPTO_LICENCE_SUMMARY, "application/json")?;
        parse_uk_crypto_licence_summary(&body)
    }

    /// Fetches the master CC BY 4.0 open data catalog.
    ///
    /// Endpoint: `/data/catalog.json`.
    /// Canonical page: <https://tradinglookup.com/data/>.
    pub fn catalog(&self) -> Result<CatalogResponse> {
        let body = self.get_text(PATH_CATALOG, "application/json")?;
        parse_catalog(&body)
    }
}
