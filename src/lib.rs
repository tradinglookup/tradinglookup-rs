//! Read-only Rust client for [TradingLookup](https://tradinglookup.com/data/) open financial datasets.
//!
//! No API key or account is required. Every dataset is published under
//! [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) as reference data, not financial or
//! trading advice.
//!
//! # Canonical TradingLookup Surfaces
//!
//! | Surface | Canonical URL | Live Endpoint |
//! | --- | --- | --- |
//! | Open Data Catalog | <https://tradinglookup.com/data/> | `/data/catalog.json` |
//! | Global Markets Hub | <https://tradinglookup.com/markets/> | `/data/market-hours.json` |
//! | Global Market Hours | <https://tradinglookup.com/market-hours/> | `/data/market-hours.json` |
//! | Economic Calendar | <https://tradinglookup.com/economic-calendar/> | `/data/agent/economic-releases.json` |
//! | Retail CFD Loss Rates | <https://tradinglookup.com/brokers/cfd-loss-rates/> | `/data/agent/cfd-loss-rates.json` |
//! | Prop Firm Ledger | <https://tradinglookup.com/prop-firms/> | `/data/agent/prop-plans/futures.json` |
//! | Prop Firm Tools | <https://tradinglookup.com/prop-firms/tools/> | `/data/agent/prop-plans/forex.json` |
//! | UK Crypto Licence Tracker | <https://tradinglookup.com/crypto-exchanges/uk-licence-tracker/> | `/data/crypto-licence-uk.csv` |
//! | AI Agents and SDK Docs | <https://tradinglookup.com/for-ai-agents/> | `/openapi.json` |
//! | Read-Only MCP Server | <https://tradinglookup.com/mcp> | `POST /mcp` |
//!
//! # Async Example
//!
//! ```no_run
//! use tradinglookup::{Client, PropMarket};
//!
//! # async fn run() -> tradinglookup::Result<()> {
//! let client = Client::new()?;
//!
//! let futures = client.prop_plans(PropMarket::Futures).await?;
//! let cfd = client.cfd_loss_rates().await?;
//! let calendar = client.economic_calendar().await?;
//! let hours = client.market_hours().await?;
//! let uk_crypto = client.uk_crypto_licence_tracker().await?;
//!
//! println!("Futures plans: {}", futures.plans.len());
//! println!("CFD warning: {}", cfd.risk_warning);
//! println!("Economic releases: {}", calendar.releases.len());
//! println!("Exchanges: {}", hours.exchanges.len());
//! println!("UK crypto platforms: {}", uk_crypto.len());
//! # Ok(())
//! # }
//! ```
//!
//! # Synchronous Client
//!
//! Enable the default `blocking` feature to use [`BlockingClient`] without an async runtime.
//! Disable default features (`default-features = false`) for an async-only build.
//!
//! # CFD Risk Warning (FCA COBS 22.5)
//!
//! Whenever displaying or redistributing retail CFD loss-rate figures from TradingLookup, include
//! the verbatim FCA COBS 22.5 risk sentence exported as [`CFD_RISK_WARNING`]:
//!
//! > CFDs are complex instruments and come with a high risk of losing money rapidly due to leverage.
//!
//! # License and Data Attribution
//!
//! - Crate code: MIT License.
//! - Open datasets: Creative Commons Attribution 4.0 International
//!   (<https://creativecommons.org/licenses/by/4.0/>). Credit TradingLookup and link to the
//!   canonical dataset page (for example <https://tradinglookup.com/data/>).

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod client;
pub mod error;
pub mod models;

#[cfg(feature = "blocking")]
pub mod blocking;

#[cfg(feature = "blocking")]
pub use blocking::{BlockingClient, BlockingClientBuilder};
pub use client::{Client, ClientBuilder};
pub use error::{Error, Result};
pub use models::{
    parse_catalog, parse_cfd_loss_rates, parse_economic_calendar, parse_market_hours,
    parse_prop_plans, parse_uk_crypto_licence_csv, parse_uk_crypto_licence_summary,
    CatalogDataset, CatalogFile, CatalogPublisher, CatalogResponse, CfdBrokerLossRate,
    CfdLossRatesResponse, ClearingHoliday, CountryCheck, EarlyClose, EconomicCalendarResponse,
    EconomicEventType, EconomicRelease, ExchangeHours, FcaRegisterList, FcaSurveySubset,
    MarketFact, MarketHoliday, MarketHoursResponse, MarketPhase, NewsTradingRule, PropFirm,
    PropMarket, PropPlan, PropPlansResponse, SegmentDay, SpecialSession, TradingSession,
    UkCryptoLicenceEntry, UkCryptoLicenceSummary, UkCryptoRegime,
};

/// Default base origin for live TradingLookup open data endpoints.
pub const DEFAULT_BASE_URL: &str = "https://tradinglookup.com";

/// Default `User-Agent` header sent by [`Client`] and [`BlockingClient`].
pub const DEFAULT_USER_AGENT: &str = concat!("tradinglookup-rust/", env!("CARGO_PKG_VERSION"));

/// Verbatim FCA COBS 22.5 retail CFD risk warning sentence.
pub const CFD_RISK_WARNING: &str =
    "CFDs are complex instruments and come with a high risk of losing money rapidly due to leverage.";

/// Prefix used to verify that a CFD payload contains the required risk warning text.
pub(crate) const CFD_WARNING_PREFIX: &str =
    "CFDs are complex instruments and come with a high risk of losing money rapidly due to leverage";

/// Creative Commons Attribution 4.0 International license URL governing TradingLookup datasets.
pub const CC_BY_4_0_URL: &str = "https://creativecommons.org/licenses/by/4.0/";

/// Canonical TradingLookup Open Data Catalog page URL.
pub const CANONICAL_DATA_URL: &str = "https://tradinglookup.com/data/";

/// Canonical TradingLookup Global Markets hub URL.
pub const CANONICAL_MARKETS_URL: &str = "https://tradinglookup.com/markets/";

/// Canonical TradingLookup Global Market Hours page URL.
pub const CANONICAL_MARKET_HOURS_URL: &str = "https://tradinglookup.com/market-hours/";

/// Canonical TradingLookup Economic Calendar page URL.
pub const CANONICAL_ECONOMIC_CALENDAR_URL: &str = "https://tradinglookup.com/economic-calendar/";

/// Canonical TradingLookup Retail CFD Loss Rates page URL.
pub const CANONICAL_CFD_LOSS_RATES_URL: &str = "https://tradinglookup.com/brokers/cfd-loss-rates/";

/// Canonical TradingLookup Prop Firm Ledger page URL.
pub const CANONICAL_PROP_FIRMS_URL: &str = "https://tradinglookup.com/prop-firms/";

/// Canonical TradingLookup Prop Firm Tools hub URL.
pub const CANONICAL_PROP_FIRM_TOOLS_URL: &str = "https://tradinglookup.com/prop-firms/tools/";

/// Canonical TradingLookup UK Crypto Licence Tracker page URL.
pub const CANONICAL_UK_CRYPTO_LICENCE_URL: &str =
    "https://tradinglookup.com/crypto-exchanges/uk-licence-tracker/";

/// Canonical TradingLookup AI Agents and SDK documentation hub URL.
pub const CANONICAL_AI_AGENTS_URL: &str = "https://tradinglookup.com/for-ai-agents/";

/// Canonical TradingLookup read-only MCP endpoint URL.
pub const CANONICAL_MCP_URL: &str = "https://tradinglookup.com/mcp";

/// Relative path for the master open data catalog JSON endpoint.
pub const PATH_CATALOG: &str = "/data/catalog.json";

/// Relative path for the retail CFD loss-rate JSON endpoint.
pub const PATH_CFD_LOSS_RATES: &str = "/data/agent/cfd-loss-rates.json";

/// Relative path for the economic calendar JSON endpoint.
pub const PATH_ECONOMIC_CALENDAR: &str = "/data/agent/economic-releases.json";

/// Relative path for the exchange market hours JSON endpoint.
pub const PATH_MARKET_HOURS: &str = "/data/market-hours.json";

/// Relative path for the UK crypto licence tracker CSV endpoint.
pub const PATH_UK_CRYPTO_LICENCE_CSV: &str = "/data/crypto-licence-uk.csv";

/// Relative path for the UK crypto licence tracker summary JSON endpoint.
pub const PATH_UK_CRYPTO_LICENCE_SUMMARY: &str = "/data/crypto-licence-uk-summary.json";

pub(crate) fn normalize_base_url(base_url: &str) -> Result<String> {
    let trimmed = base_url.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        return Err(Error::InvalidArgument(
            "base_url must not be empty".to_owned(),
        ));
    }
    if !(trimmed.starts_with("https://") || trimmed.starts_with("http://")) {
        return Err(Error::InvalidArgument(
            "base_url must start with https:// or http://".to_owned(),
        ));
    }
    Ok(trimmed.to_owned())
}

pub(crate) fn truncate_snippet(body: &str, max_chars: usize) -> String {
    body.trim().chars().take(max_chars).collect()
}
