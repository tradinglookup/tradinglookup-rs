use tradinglookup::{Client, PropMarket, CFD_RISK_WARNING};

#[tokio::test]
#[ignore = "hits live https://tradinglookup.com endpoints"]
async fn live_smoke_all_five_datasets() {
    let client = Client::new().expect("create live client");

    let futures = client
        .prop_plans(PropMarket::Futures)
        .await
        .expect("fetch futures prop plans");
    assert!(!futures.firms.is_empty());
    assert!(!futures.plans.is_empty());

    let cfd = client.cfd_loss_rates().await.expect("fetch cfd loss rates");
    assert!(!cfd.brokers.is_empty());
    assert!(cfd.risk_warning.contains(&CFD_RISK_WARNING[..40]));

    let econ = client
        .economic_calendar()
        .await
        .expect("fetch economic calendar");
    assert!(!econ.releases.is_empty());

    let hours = client.market_hours().await.expect("fetch market hours");
    assert!(hours.find_exchange("nyse").is_some());

    let uk_rows = client
        .uk_crypto_licence_tracker()
        .await
        .expect("fetch uk crypto licence csv");
    assert!(!uk_rows.is_empty());

    let uk_summary = client
        .uk_crypto_licence_summary()
        .await
        .expect("fetch uk crypto licence summary");
    assert!(uk_summary.count > 0);
}
