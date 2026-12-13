//! Typed data models and pure parsers for TradingLookup CC BY 4.0 datasets.
//!
//! Every struct matches the live public JSON or CSV schemas published under
//! <https://tradinglookup.com/data/>.

use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::{CFD_RISK_WARNING, CFD_WARNING_PREFIX};

/// Prop firm market segment served by `/data/agent/prop-plans/{market}.json`.
///
/// See <https://tradinglookup.com/prop-firms/> and
/// <https://tradinglookup.com/prop-firms/tools/>.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PropMarket {
    /// US and international futures prop firms (`/data/agent/prop-plans/futures.json`).
    Futures,
    /// Forex and CFD prop firms (`/data/agent/prop-plans/forex.json`).
    Forex,
    /// Crypto prop firms (`/data/agent/prop-plans/crypto.json`).
    Crypto,
}

impl PropMarket {
    /// Returns the lowercase path segment for this market.
    pub const fn as_str(self) -> &'static str {
        match self {
            PropMarket::Futures => "futures",
            PropMarket::Forex => "forex",
            PropMarket::Crypto => "crypto",
        }
    }

    /// Returns the relative endpoint path on `https://tradinglookup.com`.
    pub const fn endpoint_path(self) -> &'static str {
        match self {
            PropMarket::Futures => "/data/agent/prop-plans/futures.json",
            PropMarket::Forex => "/data/agent/prop-plans/forex.json",
            PropMarket::Crypto => "/data/agent/prop-plans/crypto.json",
        }
    }
}

impl fmt::Display for PropMarket {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Response from `/data/agent/prop-plans/{market}.json`.
///
/// Canonical pages: <https://tradinglookup.com/prop-firms/> and
/// <https://tradinglookup.com/prop-firms/tools/>.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PropPlansResponse {
    /// Dataset description and pricing methodology note.
    #[serde(default)]
    pub about: String,
    /// Data license notice (CC BY 4.0).
    #[serde(default)]
    pub licence: String,
    /// Market identifier (`futures`, `forex`, or `crypto`).
    #[serde(default)]
    pub market: String,
    /// ISO 8601 date of the most recent dataset update.
    #[serde(default)]
    pub updated: String,
    /// Map of ISO 3166-1 alpha-2 country codes to readable country names, when present.
    #[serde(default)]
    pub country_names: BTreeMap<String, String>,
    /// Methodology note explaining `country_check` fields, when present.
    #[serde(default)]
    pub country_check_note: Option<String>,
    /// Firm-level metadata keyed by firm slug.
    #[serde(default)]
    pub firms: BTreeMap<String, PropFirm>,
    /// Individual priced evaluation and instant-funding plans.
    #[serde(default)]
    pub plans: Vec<PropPlan>,
}

impl PropPlansResponse {
    /// Returns all plans belonging to a given firm slug, optionally filtered by account size in USD.
    pub fn plans_for_firm(&self, firm_slug: &str, account_size_usd: Option<u64>) -> Vec<&PropPlan> {
        let target = firm_slug.trim().to_ascii_lowercase();
        self.plans
            .iter()
            .filter(|plan| {
                let size_ok = match account_size_usd {
                    Some(size) => plan.account_size_usd == size,
                    None => true,
                };
                plan.firm.eq_ignore_ascii_case(&target) && size_ok
            })
            .collect()
    }
}

/// Firm-level terms and metadata from `/data/agent/prop-plans/{market}.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PropFirm {
    /// Stable lowercase firm identifier.
    #[serde(default)]
    pub slug: String,
    /// Display name of the prop firm.
    #[serde(default)]
    pub name: String,
    /// Market segment (`futures`, `forex`, or `crypto`).
    #[serde(default)]
    pub market: String,
    /// Firm website URL.
    #[serde(default)]
    pub website: String,
    /// Canonical TradingLookup facts page URL.
    #[serde(default)]
    pub facts_page: String,
    /// ISO 8601 date the firm's pages were last checked.
    #[serde(default)]
    pub checked: String,
    /// Summary of news-trading rules, if published.
    #[serde(default)]
    pub news_trading: Option<NewsTradingRule>,
    /// Published profit split summary.
    #[serde(default)]
    pub profit_split: Option<String>,
    /// Supported trading platforms.
    #[serde(default)]
    pub platforms: Option<String>,
    /// Drawdown model description.
    #[serde(default)]
    pub drawdown: Option<String>,
    /// Consistency rule summary.
    #[serde(default)]
    pub consistency_rule: Option<String>,
    /// Evaluation time limit summary.
    #[serde(default)]
    pub time_limit: Option<String>,
    /// US resident eligibility note.
    #[serde(default)]
    pub us_residents: Option<String>,
    /// Whether public on-chain payout proof records exist.
    #[serde(default)]
    pub has_onchain_payout_proof: bool,
    /// Country restriction metadata, when available.
    #[serde(default)]
    pub country_check: Option<CountryCheck>,
}

/// News-trading policy classification for a prop firm.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewsTradingRule {
    /// Policy bucket (for example `allowed`, `limits`, or `prohibited`).
    #[serde(default)]
    pub group: String,
    /// Plain-language summary of the firm's stated rule.
    #[serde(default)]
    pub words: String,
}

/// Country restriction record read from a firm's published terms.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CountryCheck {
    /// Scope of the published list (for example `full` or `partial`).
    #[serde(default)]
    pub list: String,
    /// ISO 3166-1 alpha-2 country codes named on the list.
    #[serde(default)]
    pub names: Vec<String>,
    /// ISO 8601 check date.
    #[serde(default)]
    pub checked: String,
    /// Source URL for the firm's country list, when published.
    #[serde(default)]
    pub source: Option<String>,
}

/// Priced evaluation or funded plan from `/data/agent/prop-plans/{market}.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PropPlan {
    /// Firm slug matching a key in [`PropPlansResponse::firms`].
    #[serde(default)]
    pub firm: String,
    /// Plan title as stated by the firm.
    #[serde(default)]
    pub plan: String,
    /// Nominal account size in USD.
    #[serde(default)]
    pub account_size_usd: u64,
    /// Advertised price in USD without promo codes.
    #[serde(default)]
    pub price_usd: f64,
    /// Standard list price in USD when a public sale is active.
    #[serde(default)]
    pub list_price_usd: Option<f64>,
    /// Whether the plan is currently listed at a public sale price.
    #[serde(default)]
    pub on_sale: bool,
    /// Billing cadence (`monthly`, `one-off`, etc.).
    #[serde(default)]
    pub billing: Option<String>,
    /// One-time activation fee in USD after passing, if applicable.
    #[serde(default)]
    pub activation_fee_usd: Option<f64>,
    /// Minimum total cost to reach a funded account in USD.
    #[serde(default)]
    pub cost_to_funded_usd: Option<f64>,
    /// Plan-specific drawdown summary.
    #[serde(default)]
    pub drawdown: Option<String>,
    /// Plan-specific profit split summary.
    #[serde(default)]
    pub profit_split: Option<String>,
    /// Evaluation structure (`1-step`, `2-step`, `instant`, etc.).
    #[serde(default)]
    pub steps: Option<String>,
}

/// Response from `/data/agent/cfd-loss-rates.json`.
///
/// Canonical page: <https://tradinglookup.com/brokers/cfd-loss-rates/>.
///
/// Whenever displaying or redistributing retail CFD loss-rate figures, include
/// the verbatim FCA COBS 22.5 warning in [`Self::risk_warning`] (also exported as
/// [`crate::CFD_RISK_WARNING`]).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CfdLossRatesResponse {
    /// Dataset description.
    #[serde(default)]
    pub about: String,
    /// Mandatory FCA COBS 22.5 risk warning sentence.
    #[serde(default)]
    pub risk_warning: String,
    /// Data license notice (CC BY 4.0).
    #[serde(default)]
    pub licence: String,
    /// ISO 8601 date of the latest update.
    #[serde(default)]
    pub updated: String,
    /// Canonical TradingLookup page URL.
    #[serde(default)]
    pub source_page: String,
    /// Number of broker records in [`Self::brokers`].
    #[serde(default)]
    pub count: usize,
    /// Individual broker loss-rate disclosures.
    #[serde(default)]
    pub brokers: Vec<CfdBrokerLossRate>,
}

/// Single broker entry from `/data/agent/cfd-loss-rates.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CfdBrokerLossRate {
    /// Broker brand name.
    #[serde(default)]
    pub broker: String,
    /// Stable lowercase broker slug.
    #[serde(default)]
    pub slug: String,
    /// Percentage of retail investor accounts that lose money trading CFDs.
    #[serde(default)]
    pub loss_pct: f64,
    /// Legal entity name associated with the disclosure.
    #[serde(default)]
    pub legal_entity: String,
    /// Whether the legal entity has been independently confirmed.
    #[serde(default)]
    pub entity_confirmed: bool,
    /// Supervising regulator name.
    #[serde(default)]
    pub regulator: String,
    /// Verbatim risk-warning text read from the broker's page.
    #[serde(default)]
    pub warning_text: String,
    /// ISO 8601 check date.
    #[serde(default)]
    pub checked: String,
    /// Broker page URL where the disclosure was read.
    #[serde(default)]
    pub source_url: String,
    /// Canonical TradingLookup broker page URL.
    #[serde(default)]
    pub page_url: String,
    /// Independent second-read verification status.
    #[serde(default)]
    pub second_read: String,
}

/// Response from `/data/agent/economic-releases.json`.
///
/// Canonical page: <https://tradinglookup.com/economic-calendar/>.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EconomicCalendarResponse {
    /// Dataset description.
    #[serde(default)]
    pub about: String,
    /// Data license notice (CC BY 4.0).
    #[serde(default)]
    pub licence: String,
    /// ISO 8601 date of the latest update.
    #[serde(default)]
    pub updated: String,
    /// Canonical TradingLookup page URL.
    #[serde(default)]
    pub source_page: String,
    /// Total number of scheduled releases.
    #[serde(default)]
    pub count: usize,
    /// Metadata for distinct recurring event series (FOMC, CPI, NFP, ECB, BoE, etc.).
    #[serde(default)]
    pub event_types: Vec<EconomicEventType>,
    /// Scheduled release dates and timestamps.
    #[serde(default)]
    pub releases: Vec<EconomicRelease>,
}

impl EconomicCalendarResponse {
    /// Filters scheduled releases by optional currency code (for example `"USD"`),
    /// impact tier (for example `"high"`), and event slug (for example `"fomc"`).
    pub fn filter(
        &self,
        currency: Option<&str>,
        impact: Option<&str>,
        event_slug: Option<&str>,
    ) -> Vec<&EconomicRelease> {
        self.releases
            .iter()
            .filter(|release| {
                let currency_ok = match currency {
                    Some(c) => release.currency.eq_ignore_ascii_case(c.trim()),
                    None => true,
                };
                let impact_ok = match impact {
                    Some(imp) => release.impact.eq_ignore_ascii_case(imp.trim()),
                    None => true,
                };
                let slug_ok = match event_slug {
                    Some(slug) => release.event_slug.eq_ignore_ascii_case(slug.trim()),
                    None => true,
                };
                currency_ok && impact_ok && slug_ok
            })
            .collect()
    }
}

/// Recurring macro event metadata from `/data/agent/economic-releases.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EconomicEventType {
    /// Stable event slug (for example `fomc`, `us-cpi`).
    #[serde(default)]
    pub slug: String,
    /// Full event name.
    #[serde(default)]
    pub name: String,
    /// Short label.
    #[serde(default)]
    pub short: String,
    /// Publishing central bank or statistical agency.
    #[serde(default)]
    pub agency: String,
    /// ISO 3166-1 alpha-2 country code.
    #[serde(default)]
    pub country: String,
    /// ISO 4217 currency code.
    #[serde(default)]
    pub currency: String,
    /// Canonical TradingLookup event page URL.
    #[serde(default)]
    pub page_url: String,
    /// Count of scheduled dates for this series.
    #[serde(default)]
    pub dates_count: usize,
}

/// Single scheduled central bank decision or macro release.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EconomicRelease {
    /// Unique identifier for this release instance.
    #[serde(default)]
    pub event_id: String,
    /// Scheduled release date (`YYYY-MM-DD`).
    #[serde(default)]
    pub date: String,
    /// Local release time (`HH:MM`), when published.
    #[serde(default)]
    pub time_local: Option<String>,
    /// IANA timezone identifier for `time_local`.
    #[serde(default)]
    pub tz: String,
    /// UTC timestamp in ISO 8601 format, when a release time is fixed.
    #[serde(default)]
    pub datetime_utc: Option<String>,
    /// Event series slug.
    #[serde(default)]
    pub event_slug: String,
    /// Full event name.
    #[serde(default)]
    pub event_name: String,
    /// Short display label.
    #[serde(default)]
    pub short: String,
    /// Publishing institution or agency.
    #[serde(default)]
    pub agency: String,
    /// ISO 3166-1 alpha-2 country code.
    #[serde(default)]
    pub country: String,
    /// ISO 4217 currency code.
    #[serde(default)]
    pub currency: String,
    /// Impact tier (`high`, `medium`, or `low`).
    #[serde(default)]
    pub impact: String,
    /// Reference period description.
    #[serde(default)]
    pub period: String,
    /// Primary agency source URL.
    #[serde(default)]
    pub official_source_url: String,
    /// Canonical TradingLookup event page URL.
    #[serde(default)]
    pub page_url: String,
    /// ISO 8601 verification date.
    #[serde(default)]
    pub checked: String,
}

/// Response from `/data/market-hours.json`.
///
/// Canonical pages: <https://tradinglookup.com/market-hours/> and
/// <https://tradinglookup.com/markets/>.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarketHoursResponse {
    /// ISO 8601 date of the schedule snapshot.
    #[serde(default)]
    pub as_of: String,
    /// Exchange schedules, sessions, holidays, and early closes.
    #[serde(default)]
    pub exchanges: Vec<ExchangeHours>,
}

impl MarketHoursResponse {
    /// Looks up an exchange by slug or short code (case-insensitive, for example `"nyse"` or `"LSE"`).
    pub fn find_exchange(&self, query: &str) -> Option<&ExchangeHours> {
        let q = query.trim();
        self.exchanges.iter().find(|ex| {
            ex.slug.eq_ignore_ascii_case(q)
                || ex.short.eq_ignore_ascii_case(q)
                || ex.name.eq_ignore_ascii_case(q)
        })
    }
}

/// Exchange schedule record from `/data/market-hours.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExchangeHours {
    /// Stable lowercase exchange slug (for example `nyse`, `lse`, `nse`).
    #[serde(default)]
    pub slug: String,
    /// Full exchange name.
    #[serde(default)]
    pub name: String,
    /// Exchange short code (for example `NYSE`, `LSE`).
    #[serde(default)]
    pub short: String,
    /// ISO 3166-1 alpha-2 country code.
    #[serde(default)]
    pub country: String,
    /// IANA timezone identifier (for example `America/New_York`).
    #[serde(default)]
    pub tz: String,
    /// Additional schedule notes, when applicable.
    #[serde(default)]
    pub hours_note: String,
    /// Trading weekday pattern note, when non-standard.
    #[serde(default)]
    pub weekdays: String,
    /// Regular trading sessions.
    #[serde(default)]
    pub sessions: Vec<TradingSession>,
    /// Official full-day market holidays.
    #[serde(default)]
    pub holidays: Vec<MarketHoliday>,
    /// Scheduled early-close dates.
    #[serde(default)]
    pub early_closes: Vec<EarlyClose>,
    /// Pre-market, auction, or post-close trading phases.
    #[serde(default)]
    pub phases: Vec<MarketPhase>,
    /// Special holiday trading sessions (for example Muhurat Trading).
    #[serde(default)]
    pub special_sessions: Vec<SpecialSession>,
    /// Segment-specific holiday overrides.
    #[serde(default)]
    pub segment_days: Vec<SegmentDay>,
    /// Settlement and clearing holidays where trading may still occur.
    #[serde(default)]
    pub clearing_holidays: Vec<ClearingHoliday>,
    /// Additional verified exchange facts and rules.
    #[serde(default)]
    pub facts: Vec<MarketFact>,
}

/// Regular trading session interval for an exchange.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TradingSession {
    /// Session name (for example `Core trading session`).
    #[serde(default)]
    pub name: String,
    /// Local opening time (`HH:MM`).
    #[serde(default)]
    pub open: String,
    /// Local closing time (`HH:MM`).
    #[serde(default)]
    pub close: String,
    /// Optional day-of-week qualifier.
    #[serde(default)]
    pub days: Option<String>,
    /// Source claim identifiers supporting this session.
    #[serde(default)]
    pub claims: Vec<String>,
}

/// Full-day exchange holiday entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarketHoliday {
    /// Holiday date (`YYYY-MM-DD`).
    #[serde(default)]
    pub date: String,
    /// Holiday name.
    #[serde(default)]
    pub name: String,
    /// Source claim identifier.
    #[serde(default)]
    pub claim: Option<String>,
}

/// Scheduled early-close session entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EarlyClose {
    /// Early-close date (`YYYY-MM-DD`).
    #[serde(default)]
    pub date: String,
    /// Local early closing time (`HH:MM`).
    #[serde(default)]
    pub close: String,
    /// Occasion name.
    #[serde(default)]
    pub name: String,
    /// Source claim identifier.
    #[serde(default)]
    pub claim: Option<String>,
}

/// Auction or extended trading phase for an exchange.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarketPhase {
    /// Phase name.
    #[serde(default)]
    pub name: String,
    /// Local start time (`HH:MM`).
    #[serde(default)]
    pub from: String,
    /// Local end time (`HH:MM`).
    #[serde(default)]
    pub to: String,
    /// Optional segment scope.
    #[serde(default)]
    pub scope: String,
    /// Source claim identifier.
    #[serde(default)]
    pub claim: Option<String>,
}

/// Special trading session on an otherwise closed holiday.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpecialSession {
    /// Date (`YYYY-MM-DD`).
    #[serde(default)]
    pub date: String,
    /// Local time window string.
    #[serde(default)]
    pub time: String,
    /// Session name.
    #[serde(default)]
    pub name: String,
    /// Source claim identifier.
    #[serde(default)]
    pub claim: Option<String>,
}

/// Segment-specific open or closed day entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SegmentDay {
    /// Date (`YYYY-MM-DD`).
    #[serde(default)]
    pub date: String,
    /// Exchange segment identifier.
    #[serde(default)]
    pub segment: String,
    /// State (`open`, `closed`, etc.).
    #[serde(default)]
    pub state: String,
    /// Holiday or event name.
    #[serde(default)]
    pub name: String,
    /// Source claim identifier.
    #[serde(default)]
    pub claim: Option<String>,
}

/// Clearing or settlement holiday entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClearingHoliday {
    /// Date (`YYYY-MM-DD`).
    #[serde(default)]
    pub date: String,
    /// Holiday name.
    #[serde(default)]
    pub name: String,
    /// Source claim identifier.
    #[serde(default)]
    pub claim: Option<String>,
}

/// Verified exchange rule or circuit-breaker fact.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarketFact {
    /// Fact label.
    #[serde(default)]
    pub label: String,
    /// Fact description.
    #[serde(default)]
    pub value: String,
    /// Source claim identifier.
    #[serde(default)]
    pub claim: Option<String>,
}

/// Platform row parsed from `/data/crypto-licence-uk.csv`.
///
/// Canonical page: <https://tradinglookup.com/crypto-exchanges/uk-licence-tracker/>.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UkCryptoLicenceEntry {
    /// Stable lowercase firm identifier.
    #[serde(default)]
    pub firm_slug: String,
    /// Platform display name.
    #[serde(default)]
    pub firm_name: String,
    /// Platform classification (for example `exchange`, `broker`, `wallet`).
    #[serde(default)]
    pub platform_type: String,
    /// Basis for inclusion in the UK tracker universe.
    #[serde(default)]
    pub universe_basis: String,
    /// Human-readable tracker status label.
    #[serde(default)]
    pub tracker_label: String,
    /// Machine-readable status code (for example `registered`, `not_registered`, `warning`).
    #[serde(default)]
    pub tracker_label_code: String,
    /// FCA Money Laundering Regulations (MLRs) cryptoasset register status.
    #[serde(default)]
    pub fca_mlr_status: String,
    /// Registered legal entity name on the FCA list, when present.
    #[serde(default)]
    pub fca_mlr_entity: String,
    /// FCA Firm Reference Number (FRN), when registered.
    #[serde(default)]
    pub fca_frn: String,
    /// Effective date of FCA MLR registration (`YYYY-MM-DD`), when registered.
    #[serde(default)]
    pub fca_mlr_effective_date: String,
    /// Direct FCA Financial Services Register firm URL, when registered.
    #[serde(default)]
    pub fca_register_url: String,
    /// Source URL for the FCA cryptoasset register check.
    #[serde(default)]
    pub fca_mlr_source_url: String,
    /// ISO 8601 date the FCA register was checked.
    #[serde(default)]
    pub fca_mlr_checked_at: String,
    /// Verbatim register evidence summary.
    #[serde(default)]
    pub fca_mlr_evidence: String,
    /// FCA Warning List status (`none_found` or matched warning status).
    #[serde(default)]
    pub fca_warning: String,
    /// Entity name on the FCA Warning List, if applicable.
    #[serde(default)]
    pub fca_warning_name: String,
    /// First published date of the FCA Warning List entry, if applicable.
    #[serde(default)]
    pub fca_warning_first_published: String,
    /// Direct URL to the FCA Warning List entry, if applicable.
    #[serde(default)]
    pub fca_warning_url: String,
    /// UK-facing legal entity named on the platform's site, if stated.
    #[serde(default)]
    pub uk_entity: String,
    /// Registered UK partner name, if applicable.
    #[serde(default)]
    pub uk_partner: String,
    /// FSMA section 21 financial promotion approver, if named.
    #[serde(default)]
    pub approver: String,
    /// Stated UK retail client access status.
    #[serde(default)]
    pub uk_access: String,
    /// Stated status under the FCA's new FSMA cryptoasset regime gateway.
    #[serde(default)]
    pub new_regime_application: String,
    /// UK market exit notice, if announced.
    #[serde(default)]
    pub uk_exit: String,
    /// FCA consumer warning or supervisory notice summary, if applicable.
    #[serde(default)]
    pub fca_notice: String,
    /// Additional researcher notes.
    #[serde(default)]
    pub notes: String,
    /// ISO 8601 date the platform record was last verified.
    #[serde(default)]
    pub checked_at: String,
}

impl UkCryptoLicenceEntry {
    /// Returns `true` when the platform is currently recorded as registered on the FCA cryptoasset register.
    pub fn is_fca_registered(&self) -> bool {
        self.fca_mlr_status.eq_ignore_ascii_case("registered")
    }

    /// Returns `true` when the platform has an FCA Warning List entry.
    pub fn has_fca_warning(&self) -> bool {
        !self.fca_warning.is_empty() && !self.fca_warning.eq_ignore_ascii_case("none_found")
    }
}

/// Summary response from `/data/crypto-licence-uk-summary.json`.
///
/// Canonical page: <https://tradinglookup.com/crypto-exchanges/uk-licence-tracker/>.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UkCryptoLicenceSummary {
    /// Dataset title.
    #[serde(default)]
    pub title: String,
    /// Dataset semantic version.
    #[serde(default)]
    pub version: String,
    /// Release status (`provisional`, `verified`, etc.).
    #[serde(default)]
    pub release_status: String,
    /// ISO 8601 snapshot date.
    #[serde(default)]
    pub as_of: String,
    /// Full factual headline sentence.
    #[serde(default)]
    pub headline: String,
    /// Concise headline sentence.
    #[serde(default)]
    pub headline_short: String,
    /// Total platforms tracked.
    #[serde(default)]
    pub count: usize,
    /// Count of platforms on the FCA cryptoasset register (MLRs).
    #[serde(default)]
    pub fca_registered: usize,
    /// Count of platforms not on the FCA cryptoasset register.
    #[serde(default)]
    pub not_on_fca_register: usize,
    /// Count of tracked platforms with an FCA Warning List entry.
    #[serde(default)]
    pub fca_warning_list: usize,
    /// Count of registered platforms that announced a UK exit.
    #[serde(default)]
    pub registered_uk_exit_announced: usize,
    /// Count of non-registered platforms using a named FSMA s21 approver.
    #[serde(default)]
    pub not_registered_with_named_approver: usize,
    /// Count breakdown by `tracker_label_code`.
    #[serde(default)]
    pub labels: BTreeMap<String, usize>,
    /// Subset statistics for platforms named in the FCA 2025 consumer research survey.
    #[serde(default)]
    pub fca_survey_subset: Option<FcaSurveySubset>,
    /// Aggregate counts from the official FCA cryptoasset register list.
    #[serde(default)]
    pub register_list: Option<FcaRegisterList>,
    /// Key dates for the FCA's FSMA cryptoasset authorisation gateway.
    #[serde(default)]
    pub regime: Option<UkCryptoRegime>,
    /// Data license string (`CC BY 4.0`).
    #[serde(default)]
    pub licence: String,
    /// Methodology and legal context notes.
    #[serde(default)]
    pub notes: Vec<String>,
}

/// Subset metrics for platforms included in FCA consumer research.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FcaSurveySubset {
    /// Total platforms in the survey subset.
    #[serde(default)]
    pub count: usize,
    /// Number of subset platforms on the FCA register.
    #[serde(default)]
    pub fca_registered: usize,
    /// Names of registered subset platforms.
    #[serde(default)]
    pub registered_names: Vec<String>,
    /// Number of subset platforms with an FCA Warning List entry.
    #[serde(default)]
    pub fca_warning_list: usize,
}

/// Aggregate counts read from the FCA cryptoasset register list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FcaRegisterList {
    /// Total entries on the FCA list.
    #[serde(default)]
    pub firms_on_list: usize,
    /// Currently registered cryptoasset firms.
    #[serde(default)]
    pub currently_registered: usize,
    /// Formerly registered cryptoasset firms.
    #[serde(default)]
    pub formerly_registered: usize,
    /// Official FCA Financial Services Register search URL.
    #[serde(default)]
    pub url: String,
}

/// Timeline dates for the UK FSMA cryptoasset regime gateway.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UkCryptoRegime {
    /// Date the FCA authorisation gateway opened (`YYYY-MM-DD`).
    #[serde(default)]
    pub gateway_opened: String,
    /// Date the transitional application period closes (`YYYY-MM-DD`).
    #[serde(default)]
    pub application_period_closes: String,
    /// Date the new FSMA cryptoasset regime starts (`YYYY-MM-DD`).
    #[serde(default)]
    pub regime_starts: String,
    /// Days remaining until `application_period_closes` as of snapshot date.
    #[serde(default)]
    pub days_to_application_period_close: Option<i64>,
    /// Explanatory note on the transitional period.
    #[serde(default)]
    pub note: String,
    /// Official FCA reference URLs keyed by source slug.
    #[serde(default)]
    pub sources: BTreeMap<String, String>,
}

/// Master dataset catalog returned by `/data/catalog.json`.
///
/// Canonical page: <https://tradinglookup.com/data/>.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CatalogResponse {
    /// Catalog title.
    #[serde(default)]
    pub name: String,
    /// Catalog description.
    #[serde(default)]
    pub description: String,
    /// Canonical catalog page URL.
    #[serde(default)]
    pub url: String,
    /// License URL (`https://creativecommons.org/licenses/by/4.0/`).
    #[serde(default)]
    pub licence: String,
    /// Publisher metadata.
    #[serde(default)]
    pub publisher: Option<CatalogPublisher>,
    /// ISO 8601 modification date.
    #[serde(default)]
    pub modified: String,
    /// Number of datasets in [`Self::datasets`].
    #[serde(default)]
    pub dataset_count: usize,
    /// List of published datasets.
    #[serde(default)]
    pub datasets: Vec<CatalogDataset>,
}

/// Publisher record inside [`CatalogResponse`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CatalogPublisher {
    /// Publisher name (`TradingLookup`).
    #[serde(default)]
    pub name: String,
    /// Publisher homepage URL.
    #[serde(default)]
    pub url: String,
}

/// Single dataset entry inside [`CatalogResponse`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CatalogDataset {
    /// Dataset slug identifier.
    #[serde(default)]
    pub id: String,
    /// Dataset title.
    #[serde(default)]
    pub name: String,
    /// Dataset description.
    #[serde(default)]
    pub description: String,
    /// Canonical TradingLookup HTML page URL.
    #[serde(default)]
    pub page: String,
    /// License URL.
    #[serde(default)]
    pub licence: String,
    /// Dataset semantic version.
    #[serde(default)]
    pub version: String,
    /// ISO 8601 modification date.
    #[serde(default)]
    pub modified: String,
    /// Downloadable CSV and JSON files belonging to this dataset.
    #[serde(default)]
    pub files: Vec<CatalogFile>,
}

/// File entry inside [`CatalogDataset`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CatalogFile {
    /// Direct download URL.
    #[serde(default)]
    pub url: String,
    /// File format (`csv` or `json`).
    #[serde(default)]
    pub format: String,
    /// Optional human-readable file label.
    #[serde(default)]
    pub title: Option<String>,
    /// File size in bytes, when published.
    #[serde(default)]
    pub bytes: Option<u64>,
    /// SHA-256 hex digest, when published.
    #[serde(default)]
    pub sha256: Option<String>,
    /// Row count for tabular CSV files.
    #[serde(default)]
    pub rows: Option<u64>,
}

/// Parses a `/data/agent/prop-plans/{market}.json` payload.
pub fn parse_prop_plans(json_text: &str) -> Result<PropPlansResponse> {
    Ok(serde_json::from_str(json_text)?)
}

/// Parses a `/data/agent/cfd-loss-rates.json` payload and guarantees the verbatim
/// FCA COBS 22.5 [`CFD_RISK_WARNING`] sentence is populated.
pub fn parse_cfd_loss_rates(json_text: &str) -> Result<CfdLossRatesResponse> {
    let mut parsed: CfdLossRatesResponse = serde_json::from_str(json_text)?;
    let trimmed = parsed.risk_warning.trim();
    if trimmed.is_empty() || !trimmed.contains(CFD_WARNING_PREFIX) || trimmed == CFD_WARNING_PREFIX {
        parsed.risk_warning = CFD_RISK_WARNING.to_owned();
    }
    Ok(parsed)
}

/// Parses a `/data/agent/economic-releases.json` payload.
pub fn parse_economic_calendar(json_text: &str) -> Result<EconomicCalendarResponse> {
    Ok(serde_json::from_str(json_text)?)
}

/// Parses a `/data/market-hours.json` payload.
pub fn parse_market_hours(json_text: &str) -> Result<MarketHoursResponse> {
    Ok(serde_json::from_str(json_text)?)
}

/// Parses a `/data/crypto-licence-uk.csv` payload (stripping any UTF-8 BOM).
pub fn parse_uk_crypto_licence_csv(csv_text: &str) -> Result<Vec<UkCryptoLicenceEntry>> {
    let cleaned = csv_text.trim_start_matches('\u{feff}');
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(true)
        .flexible(true)
        .from_reader(cleaned.as_bytes());
    let mut rows = Vec::new();
    for record in reader.deserialize::<UkCryptoLicenceEntry>() {
        rows.push(record?);
    }
    Ok(rows)
}

/// Parses a `/data/crypto-licence-uk-summary.json` payload.
pub fn parse_uk_crypto_licence_summary(json_text: &str) -> Result<UkCryptoLicenceSummary> {
    Ok(serde_json::from_str(json_text)?)
}

/// Parses a `/data/catalog.json` payload.
pub fn parse_catalog(json_text: &str) -> Result<CatalogResponse> {
    Ok(serde_json::from_str(json_text)?)
}
