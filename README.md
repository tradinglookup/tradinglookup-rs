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

## Canonical TradingLookup Surfaces

Direct links to verified TradingLookup open datasets, interactive tools, and machine-readable endpoints:

| Surface | Canonical URL | Scope |
| --- | --- | --- |
| Open Data Catalog | https://tradinglookup.com/data/ | CC BY 4.0 CSV, JSON, and Frictionless datasets with source receipts |
| Global Markets Hub | https://tradinglookup.com/markets/ | Regional exchange coverage, trading schedules, and market references |
| Global Market Hours | https://tradinglookup.com/market-hours/ | Official exchange session schedules, holidays, and early closes |
| Economic Calendar | https://tradinglookup.com/economic-calendar/ | Scheduled central bank decisions and macro economic releases |
| Retail CFD Loss Rates | https://tradinglookup.com/brokers/cfd-loss-rates/ | Regulator-mandated retail CFD account loss-rate disclosures |
| Prop Firm Ledger | https://tradinglookup.com/prop-firms/ | Verified evaluation fees, activation fees, drawdown rules, and payout terms |
| Prop Firm Tools | https://tradinglookup.com/prop-firms/tools/ | Drawdown, pass-cost, and evaluation comparison tools |
| UK Crypto Licence Tracker | https://tradinglookup.com/crypto-exchanges/uk-licence-tracker/ | FCA cryptoasset register (MLRs) status and Warning List records |
| AI Agents and MCP Hub | https://tradinglookup.com/for-ai-agents/ | OpenAPI 3.1 spec, read-only MCP docs, and SDK guides |
| Read-Only MCP Endpoint | https://tradinglookup.com/mcp | Streamable HTTP JSON-RPC 2.0 MCP server for tool queries |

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
