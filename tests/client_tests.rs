use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::thread;

use tradinglookup::{
    parse_cfd_loss_rates, parse_economic_calendar, parse_market_hours, parse_prop_plans,
    parse_uk_crypto_licence_csv, parse_uk_crypto_licence_summary, Client, Error, PropMarket,
    CFD_RISK_WARNING,
};

const PROP_PLANS_FIXTURE: &str = r#"{
  "about": "Futures prop firm plans as each firm's own pages state them.",
  "licence": "CC BY 4.0 (https://creativecommons.org/licenses/by/4.0/).",
  "market": "futures",
  "updated": "2026-12-08",
  "country_names": { "GB": "United Kingdom", "US": "United States" },
  "country_check_note": "Verified from published terms.",
  "firms": {
    "alpha-futures": {
      "slug": "alpha-futures",
      "name": "Alpha Futures",
      "market": "futures",
      "website": "https://alpha-futures.com/",
      "facts_page": "https://tradinglookup.com/prop-firms/alpha-futures/",
      "checked": "2026-12-08",
      "news_trading": { "group": "limits", "words": "Allowed with limits" },
      "profit_split": "90%",
      "platforms": "TradingView, Quantower",
      "drawdown": "EOD trailing",
      "consistency_rule": "40% funded",
      "time_limit": "None",
      "us_residents": "Allowed",
      "has_onchain_payout_proof": false,
      "country_check": {
        "list": "full",
        "names": ["CN", "TR"],
        "checked": "2026-12-01",
        "source": null
      }
    }
  },
  "plans": [
    {
      "firm": "alpha-futures",
      "plan": "Standard 50K",
      "account_size_usd": 50000,
      "price_usd": 99.0,
      "list_price_usd": 129.0,
      "on_sale": true,
      "billing": "monthly",
      "activation_fee_usd": 0,
      "cost_to_funded_usd": 99.0,
      "drawdown": "EOD trailing, $2,000",
      "profit_split": "90%",
      "steps": "1-step"
    }
  ]
}"#;

const CFD_LOSS_RATES_FIXTURE: &str = r#"{
  "about": "Retail CFD account loss rates published on UK and EU providers' own pages.",
  "risk_warning": "CFDs are complex instruments and come with a high risk of losing money rapidly due to leverage",
  "licence": "CC BY 4.0 (https://creativecommons.org/licenses/by/4.0/).",
  "updated": "2026-10-13",
  "source_page": "https://tradinglookup.com/brokers/cfd-loss-rates/",
  "count": 1,
  "brokers": [
    {
      "broker": "IG",
      "slug": "ig",
      "loss_pct": 68.5,
      "legal_entity": "IG Markets Ltd",
      "entity_confirmed": true,
      "regulator": "FCA",
      "warning_text": "68.5% of retail investor accounts lose money when trading CFDs with this provider",
      "checked": "2026-10-06",
      "source_url": "https://www.ig.com/uk",
      "page_url": "https://tradinglookup.com/brokers/cfd-loss-rates/ig/",
      "second_read": "matched"
    }
  ]
}"#;

const ECONOMIC_CALENDAR_FIXTURE: &str = r#"{
  "about": "Official scheduled central bank policy decisions and macro releases.",
  "licence": "CC BY 4.0 (https://creativecommons.org/licenses/by/4.0/).",
  "updated": "2026-12-08",
  "source_page": "https://tradinglookup.com/economic-calendar/",
  "count": 2,
  "event_types": [
    {
      "slug": "fomc",
      "name": "FOMC interest rate decision",
      "short": "Fed rate decision",
      "agency": "Federal Reserve",
      "country": "US",
      "currency": "USD",
      "page_url": "https://tradinglookup.com/economic-calendar/fomc/",
      "dates_count": 8
    }
  ],
  "releases": [
    {
      "event_id": "fomc-2026-12-16",
      "date": "2026-12-16",
      "time_local": "14:00",
      "tz": "America/New_York",
      "datetime_utc": "2026-12-16T19:00Z",
      "event_slug": "fomc",
      "event_name": "FOMC interest rate decision",
      "short": "Fed rate decision",
      "agency": "Federal Reserve",
      "country": "US",
      "currency": "USD",
      "impact": "high",
      "period": "December 2026 meeting",
      "official_source_url": "https://www.federalreserve.gov/monetarypolicy/fomccalendars.htm",
      "page_url": "https://tradinglookup.com/economic-calendar/fomc/",
      "checked": "2026-12-08"
    },
    {
      "event_id": "boe-2026-12-17",
      "date": "2026-12-17",
      "time_local": null,
      "tz": "Europe/London",
      "datetime_utc": null,
      "event_slug": "boe",
      "event_name": "Bank of England Bank Rate decision",
      "short": "BoE rate decision",
      "agency": "Bank of England",
      "country": "GB",
      "currency": "GBP",
      "impact": "high",
      "period": "December 2026 meeting",
      "official_source_url": "https://www.bankofengland.co.uk/monetary-policy/upcoming-mpc-dates",
      "page_url": "https://tradinglookup.com/economic-calendar/boe/",
      "checked": "2026-12-08"
    }
  ]
}"#;

const MARKET_HOURS_FIXTURE: &str = r#"{
  "as_of": "2026-12-01",
  "exchanges": [
    {
      "slug": "nyse",
      "name": "New York Stock Exchange",
      "short": "NYSE",
      "country": "US",
      "tz": "America/New_York",
      "hours_note": "",
      "weekdays": "",
      "sessions": [
        {
          "name": "Core trading session",
          "open": "09:30",
          "close": "16:00",
          "claims": ["c001"]
        }
      ],
      "holidays": [
        { "date": "2026-12-25", "name": "Christmas Day", "claim": "c010" }
      ],
      "early_closes": [
        { "date": "2026-12-24", "close": "13:00", "name": "Christmas Eve", "claim": "c011" }
      ],
      "phases": [],
      "special_sessions": [],
      "segment_days": [],
      "clearing_holidays": [],
      "facts": []
    }
  ]
}"#;

const UK_CRYPTO_CSV_FIXTURE: &str = "\u{feff}firm_slug,firm_name,platform_type,universe_basis,tracker_label,tracker_label_code,fca_mlr_status,fca_mlr_entity,fca_frn,fca_mlr_effective_date,fca_register_url,fca_mlr_source_url,fca_mlr_checked_at,fca_mlr_evidence,fca_warning,fca_warning_name,fca_warning_first_published,fca_warning_url,uk_entity,uk_partner,approver,uk_access,new_regime_application,uk_exit,fca_notice,notes,checked_at\n\
coinbase,Coinbase,exchange,fca_consumer_research_2025,On the FCA cryptoasset register (MLRs),registered,registered,CB Payments Ltd,900635,2025-02-03,https://register.fca.org.uk/s/firm?id=001b000003O1uMmAAJ,https://register.fca.org.uk/s/search?predefined=CA,2026-12-08,CB Payments Ltd | 900635,none_found,,,,,,,,no_public_statement_found,,,,2026-12-08\n\
example-warn,Example Warn,exchange,other,FCA Warning List entry,warning,not_on_list,,,,,https://register.fca.org.uk/s/search?predefined=CA,2026-12-08,No entry,warning_list,Example Warn,2026-01-15,https://www.fca.org.uk/news/warnings/example,,,,limited,no_public_statement_found,,,Sample note,2026-12-08\n";

const UK_CRYPTO_SUMMARY_FIXTURE: &str = r#"{
  "title": "UK Crypto Licence Tracker",
  "version": "0.1.0",
  "release_status": "provisional",
  "as_of": "2026-12-08",
  "headline": "26 of 54 crypto platforms are on the FCA cryptoasset register.",
  "headline_short": "26 of 54 platforms registered.",
  "count": 54,
  "fca_registered": 26,
  "not_on_fca_register": 28,
  "fca_warning_list": 8,
  "registered_uk_exit_announced": 2,
  "not_registered_with_named_approver": 4,
  "labels": { "registered": 24, "warning": 8 },
  "fca_survey_subset": {
    "count": 11,
    "fca_registered": 3,
    "registered_names": ["Coinbase", "Crypto.com", "Kraken"],
    "fca_warning_list": 2
  },
  "register_list": {
    "firms_on_list": 75,
    "currently_registered": 68,
    "formerly_registered": 7,
    "url": "https://register.fca.org.uk/s/search?predefined=CA"
  },
  "regime": {
    "gateway_opened": "2026-09-30",
    "application_period_closes": "2027-02-28",
    "regime_starts": "2027-10-25",
    "days_to_application_period_close": 82,
    "note": "Transitional period closes 28 Feb 2027.",
    "sources": {}
  },
  "licence": "CC BY 4.0",
  "notes": ["AML registration is not an endorsement."]
}"#;

const CATALOG_FIXTURE: &str = r#"{
  "name": "TradingLookup open data",
  "description": "Free CC BY 4.0 datasets.",
  "url": "https://tradinglookup.com/data/",
  "licence": "https://creativecommons.org/licenses/by/4.0/",
  "publisher": { "name": "TradingLookup", "url": "https://tradinglookup.com/" },
  "modified": "2026-12-12",
  "dataset_count": 1,
  "datasets": [
    {
      "id": "brokers-cfd-loss-rates",
      "name": "CFD loss-rate series",
      "description": "Retail CFD account loss rates.",
      "page": "https://tradinglookup.com/brokers/cfd-loss-rates/",
      "licence": "https://creativecommons.org/licenses/by/4.0/",
      "version": "1.0.0",
      "modified": "2026-10-13",
      "files": [
        {
          "url": "https://tradinglookup.com/data/cfd-loss-rates.csv",
          "format": "csv",
          "title": "Live figures (CSV)",
          "bytes": 20457,
          "rows": 31
        }
      ]
    }
  ]
}"#;

fn spawn_mock_server(max_requests: usize) -> (String, thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind local test port");
    let addr = listener.local_addr().expect("read local addr");
    let handle = thread::spawn(move || {
        for _ in 0..max_requests {
            let (mut stream, _) = listener.accept().expect("accept connection");
            let mut reader = BufReader::new(stream.try_clone().expect("clone stream"));
            let mut request_line = String::new();
            let _ = reader.read_line(&mut request_line);
            loop {
                let mut header = String::new();
                let n = reader.read_line(&mut header).unwrap_or(0);
                if n == 0 || header == "\r\n" || header == "\n" {
                    break;
                }
            }
            let path = request_line
                .split_whitespace()
                .nth(1)
                .unwrap_or("/");
            let (status, content_type, body) = match path {
                "/data/agent/prop-plans/futures.json" => {
                    ("200 OK", "application/json", PROP_PLANS_FIXTURE)
                }
                "/data/agent/cfd-loss-rates.json" => {
                    ("200 OK", "application/json", CFD_LOSS_RATES_FIXTURE)
                }
                "/data/agent/economic-releases.json" => {
                    ("200 OK", "application/json", ECONOMIC_CALENDAR_FIXTURE)
                }
                "/data/market-hours.json" => ("200 OK", "application/json", MARKET_HOURS_FIXTURE),
                "/data/crypto-licence-uk.csv" => ("200 OK", "text/csv", UK_CRYPTO_CSV_FIXTURE),
                "/data/crypto-licence-uk-summary.json" => {
                    ("200 OK", "application/json", UK_CRYPTO_SUMMARY_FIXTURE)
                }
                "/data/catalog.json" => ("200 OK", "application/json", CATALOG_FIXTURE),
                _ => ("404 Not Found", "text/plain", "not found"),
            };
            let response = format!(
                "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.write_all(response.as_bytes());
            let _ = stream.flush();
        }
    });
    (format!("http://{addr}"), handle)
}

#[test]
fn parses_all_fixture_payloads_and_helpers() {
    let prop = parse_prop_plans(PROP_PLANS_FIXTURE).expect("prop plans parse");
    assert_eq!(prop.market, "futures");
    assert_eq!(prop.plans_for_firm("alpha-futures", Some(50_000)).len(), 1);
    assert_eq!(prop.plans_for_firm("alpha-futures", Some(100_000)).len(), 0);

    let cfd = parse_cfd_loss_rates(CFD_LOSS_RATES_FIXTURE).expect("cfd parse");
    assert_eq!(cfd.risk_warning, CFD_RISK_WARNING);
    assert_eq!(cfd.brokers.len(), 1);
    assert_eq!(cfd.brokers[0].loss_pct, 68.5);

    let econ = parse_economic_calendar(ECONOMIC_CALENDAR_FIXTURE).expect("econ parse");
    assert_eq!(econ.filter(Some("USD"), Some("high"), Some("fomc")).len(), 1);
    assert_eq!(econ.filter(Some("GBP"), None, None).len(), 1);

    let hours = parse_market_hours(MARKET_HOURS_FIXTURE).expect("market hours parse");
    let nyse = hours.find_exchange("NYSE").expect("find NYSE");
    assert_eq!(nyse.tz, "America/New_York");
    assert_eq!(nyse.sessions[0].open, "09:30");

    let entries = parse_uk_crypto_licence_csv(UK_CRYPTO_CSV_FIXTURE).expect("uk crypto csv parse");
    assert_eq!(entries.len(), 2);
    assert!(entries[0].is_fca_registered());
    assert!(!entries[0].has_fca_warning());
    assert!(!entries[1].is_fca_registered());
    assert!(entries[1].has_fca_warning());

    let summary =
        parse_uk_crypto_licence_summary(UK_CRYPTO_SUMMARY_FIXTURE).expect("uk crypto summary");
    assert_eq!(summary.count, 54);
    assert_eq!(summary.fca_registered, 26);
}

#[test]
fn cfd_parser_restores_missing_warning() {
    let payload = r#"{"count": 0, "brokers": []}"#;
    let parsed = parse_cfd_loss_rates(payload).expect("parse empty cfd payload");
    assert_eq!(parsed.risk_warning, CFD_RISK_WARNING);
}

#[test]
fn rejects_invalid_base_url() {
    assert!(matches!(Client::with_base_url(""), Err(Error::InvalidArgument(_))));
    assert!(matches!(
        Client::with_base_url("ftp://tradinglookup.com"),
        Err(Error::InvalidArgument(_))
    ));
}

#[tokio::test]
async fn async_client_fetches_all_endpoints_against_mock_server() {
    let (base_url, handle) = spawn_mock_server(8);
    let client = Client::with_base_url(base_url).expect("create async client");

    let prop = client.prop_plans(PropMarket::Futures).await.expect("prop plans");
    assert_eq!(prop.plans.len(), 1);

    let cfd = client.cfd_loss_rates().await.expect("cfd");
    assert_eq!(cfd.risk_warning, CFD_RISK_WARNING);

    let econ = client.economic_calendar().await.expect("econ");
    assert_eq!(econ.releases.len(), 2);

    let hours = client.market_hours().await.expect("market hours");
    assert!(hours.find_exchange("nyse").is_some());

    let uk_rows = client.uk_crypto_licence_tracker().await.expect("uk csv");
    assert_eq!(uk_rows.len(), 2);
    assert_eq!(uk_rows[0].fca_frn, "900635");

    let uk_summary = client.uk_crypto_licence_summary().await.expect("uk summary");
    assert_eq!(uk_summary.fca_warning_list, 8);

    let catalog = client.catalog().await.expect("catalog");
    assert_eq!(catalog.dataset_count, 1);

    let err = client
        .prop_plans(PropMarket::Crypto)
        .await
        .expect_err("unmocked path returns 404");
    assert!(matches!(err, Error::Status { status: 404, .. }));

    handle.join().expect("mock server exited cleanly");
}

#[cfg(feature = "blocking")]
#[test]
fn blocking_client_fetches_all_endpoints_against_mock_server() {
    use tradinglookup::BlockingClient;

    let (base_url, handle) = spawn_mock_server(6);
    let client = BlockingClient::with_base_url(base_url).expect("create blocking client");

    let prop = client.prop_plans(PropMarket::Futures).expect("prop plans");
    assert_eq!(prop.firms.len(), 1);

    let cfd = client.cfd_loss_rates().expect("cfd");
    assert_eq!(cfd.brokers[0].slug, "ig");

    let econ = client.economic_calendar().expect("econ");
    assert_eq!(econ.count, 2);

    let hours = client.market_hours().expect("market hours");
    assert_eq!(hours.exchanges[0].short, "NYSE");

    let uk_rows = client.uk_crypto_licence_tracker().expect("uk csv");
    assert_eq!(uk_rows[0].firm_slug, "coinbase");

    let uk_summary = client.uk_crypto_licence_summary().expect("uk summary");
    assert_eq!(uk_summary.count, 54);

    handle.join().expect("mock server exited cleanly");
}
