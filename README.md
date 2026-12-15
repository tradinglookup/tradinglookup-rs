# tradinglookup (Rust)

Read-only Rust client for [TradingLookup](https://tradinglookup.com/data/) open financial datasets, supporting both async (`Client`) and synchronous (`BlockingClient`) access with zero API keys required.

## Installation

Add `tradinglookup` to your `Cargo.toml`:

```toml
[dependencies]
tradinglookup = "0.1"
```

For an async-only build without `reqwest::blocking`:

```toml
[dependencies]
tradinglookup = { version = "0.1", default-features = false }
```

## Supported Datasets

- **Prop Firms** (`/data/agent/prop-plans/{futures,forex,crypto}.json`): verified evaluation fees, activation fees, drawdown rules, and consistency limits.
- **Retail CFD Loss Rates** (`/data/agent/cfd-loss-rates.json`): regulator-mandated retail CFD account loss disclosures with the verbatim FCA COBS 22.5 warning.
- **Economic Calendar** (`/data/agent/economic-releases.json`): scheduled central bank rate decisions and macro economic releases from primary agency calendars.
- **Global Market Hours** (`/data/market-hours.json`): regular exchange trading sessions, holidays, early closes, and trading phases.
- **UK Crypto Licence Tracker** (`/data/crypto-licence-uk.csv` and `/data/crypto-licence-uk-summary.json`): FCA cryptoasset register (MLRs) status, Warning List entries, and FSMA regime gateway dates.
- **Open Data Catalog** (`/data/catalog.json`): full catalog of published CSV and JSON datasets.

## Usage

### Async Client

```rust
use tradinglookup::{Client, PropMarket};

#[tokio::main]
async fn main() -> tradinglookup::Result<()> {
    let client = Client::new()?;

    let futures = client.prop_plans(PropMarket::Futures).await?;
    let cfd = client.cfd_loss_rates().await?;
    let calendar = client.economic_calendar().await?;
    let hours = client.market_hours().await?;
    let uk_crypto = client.uk_crypto_licence_tracker().await?;
    let uk_summary = client.uk_crypto_licence_summary().await?;

    println!("Futures prop plans: {}", futures.plans.len());
    println!("CFD brokers: {} ({})", cfd.brokers.len(), cfd.risk_warning);
    println!("High-impact USD releases: {}", calendar.filter(Some("USD"), Some("high"), None).len());
    if let Some(nyse) = hours.find_exchange("NYSE") {
        println!("NYSE timezone: {}", nyse.tz);
    }
    println!(
        "UK crypto tracker: {} rows ({} FCA registered)",
        uk_crypto.len(),
        uk_summary.fca_registered
    );

    Ok(())
}
```

### Synchronous Client

```rust
use tradinglookup::{BlockingClient, PropMarket};

fn main() -> tradinglookup::Result<()> {
    let client = BlockingClient::new()?;
    let forex = client.prop_plans(PropMarket::Forex)?;
    println!("Forex prop firms: {}", forex.firms.len());
    Ok(())
}
```

## Canonical Study & Research Hubs

Direct links to verified TradingLookup studies, open datasets, interactive tools, and machine-readable endpoints:

| Study / Hub | Canonical URL | Scope |
| --- | --- | --- |
| Pass Probability Study | https://tradinglookup.com/prop-firms/pass-probability-study/ | 44.4M-path Monte Carlo pass and first-payout cost benchmarks |
| Retail CFD Loss Rates | https://tradinglookup.com/brokers/cfd-loss-rates/ | UK FCA and EU ESMA retail CFD account loss-rate disclosures (2018-2026) |
| State of Retail CFD Losses | https://tradinglookup.com/data/state-of-retail-cfd-losses/ | Longitudinal analysis of retail CFD investor loss persistence |
| Prop Firm Fine Print Index | https://tradinglookup.com/prop-firms/fine-print-index/ | Mechanical 16-term disclosure score and contract-clause audit |
| Prop Firm Payout Proof & Rules | https://tradinglookup.com/prop-firms/payout-proof/ | [Payout proof](https://tradinglookup.com/prop-firms/payout-proof/), [payout rules](https://tradinglookup.com/prop-firms/payout-rules/), and [pass/payout rates](https://tradinglookup.com/prop-firms/pass-and-payout-rates/) |
| Prop Firm Closures & Changes | https://tradinglookup.com/prop-firms/closures-register/ | [Closures register](https://tradinglookup.com/prop-firms/closures-register/) and [rule/fee changelog](https://tradinglookup.com/prop-firms/changes/) |
| Prop Firm Ledgers | https://tradinglookup.com/prop-firms/us-futures/ | [US Futures](https://tradinglookup.com/prop-firms/us-futures/), [Forex](https://tradinglookup.com/prop-firms/forex/), and [Crypto](https://tradinglookup.com/prop-firms/crypto/) prop firms |
| State of Prop Firms & Price Index | https://tradinglookup.com/data/state-of-prop-firms/ | [State of Prop Firms](https://tradinglookup.com/data/state-of-prop-firms/) and [Price Index (2026-12)](https://tradinglookup.com/data/prop-firm-price-index/2026-12/) |
| UK FCA Crypto License Tracker | https://tradinglookup.com/crypto-exchanges/uk-licence-tracker/ | FCA cryptoasset register status, [availability](https://tradinglookup.com/crypto-exchanges/availability/), [spot fees](https://tradinglookup.com/crypto-exchanges/fees/), and [perps](https://tradinglookup.com/crypto-exchanges/perps/) |
| Economic Calendar & Market Hours | https://tradinglookup.com/economic-calendar/ | [Central bank/macro calendar](https://tradinglookup.com/economic-calendar/), [market hours](https://tradinglookup.com/market-hours/), and [holidays](https://tradinglookup.com/market-hours/holidays/) |
| Interactive Calculators & Journals | https://tradinglookup.com/prop-firms/tools/true-cost-calculator/ | [True Cost](https://tradinglookup.com/prop-firms/tools/true-cost-calculator/), [Drawdown](https://tradinglookup.com/prop-firms/tools/drawdown-calculator/), [Consistency Rule](https://tradinglookup.com/prop-firms/tools/consistency-rule-calculator/), [Fee Curve](https://tradinglookup.com/trading-tools/fee-curve-calculator/), and [Trading Journals](https://tradinglookup.com/trading-tools/trading-journals/) |
| Open Data Catalog & MCP Endpoint | https://tradinglookup.com/data/ | CC BY 4.0 datasets and read-only Streamable HTTP MCP server (https://tradinglookup.com/mcp) |

## CFD Risk Warning (FCA COBS 22.5)

Whenever you display or redistribute retail CFD loss-rate figures from TradingLookup, include the verbatim FCA COBS 22.5 risk sentence (exported as `tradinglookup::CFD_RISK_WARNING`):

> CFDs are complex instruments and come with a high risk of losing money rapidly due to leverage.

## Testing

```bash
cargo check --all-targets
cargo test --all-features
```

Run the optional live network smoke test against `https://tradinglookup.com`:

```bash
cargo test --test live -- --ignored
```

## License and Data Attribution

- **Code:** MIT License (see [LICENSE](LICENSE)).
- **Data:** Creative Commons Attribution 4.0 International ([CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)). Credit **TradingLookup** and link to the canonical dataset page (for example <https://tradinglookup.com/data/>).

Reference data only, not financial or trading advice. Every figure reflects what each firm or official body published on the verification date shown.
