//! `event_sales_summary` aggregation (issue #733).

use super::*;

fn s(env: &Env, v: &str) -> String {
    String::from_str(env, v)
}

#[test]
fn event_sales_summary_reports_sold_revenue_and_active_supply() {
    let (env, client, _token, token_asset, _admin, organizer) = setup();
    make_event(&env, &client, &organizer, 1);
    let buyer = Address::generate(&env);
    token_asset.mint(&buyer, &10_000i128);
    client.set_tier_price(&organizer, &1, &s(&env, "GA"), &1_000i128);
    client.set_tier_price(&organizer, &1, &s(&env, "VIP"), &3_000i128);

    let ga = client.purchase_primary(&buyer, &1, &s(&env, "GA"), &s(&env, "A1"), &1_000i128);
    let _vip = client.purchase_primary(&buyer, &1, &s(&env, "VIP"), &s(&env, "B1"), &3_000i128);

    let summary = client.event_sales_summary(&1);
    assert_eq!(summary.tickets_sold, 2);
    assert_eq!(summary.revenue, 4_000);
    assert_eq!(summary.active_supply, 2);
    assert_eq!(summary.tiers.len(), 2);

    client.revoke_with_refund(&organizer, &ga, &true);
    let after = client.event_sales_summary(&1);
    assert_eq!(after.tickets_sold, 2);
    assert_eq!(after.revenue, 4_000);
    assert_eq!(after.active_supply, 1);
}

#[test]
fn event_sales_summary_breaks_down_each_tier() {
    let (env, client, _token, _token_asset, _admin, organizer) = setup();
    make_event(&env, &client, &organizer, 1);
    let buyer = Address::generate(&env);
    client.set_tier_capacity(&organizer, &1, &s(&env, "GA"), &Some(5u64));
    client.set_tier_capacity(&organizer, &1, &s(&env, "VIP"), &Some(2u64));

    client.issue_ticket(
        &organizer,
        &1,
        &buyer,
        &s(&env, "GA"),
        &s(&env, "1"),
        &1_000i128,
    );
    client.issue_ticket(
        &organizer,
        &1,
        &buyer,
        &s(&env, "GA"),
        &s(&env, "2"),
        &1_000i128,
    );
    client.issue_ticket(
        &organizer,
        &1,
        &buyer,
        &s(&env, "VIP"),
        &s(&env, "3"),
        &3_000i128,
    );

    let summary = client.event_sales_summary(&1);
    assert_eq!(summary.tiers.len(), 2);
    let ga = summary.tiers.get(0).unwrap();
    assert_eq!(ga.tier, s(&env, "GA"));
    assert_eq!(ga.issued, 2);
    assert_eq!(ga.capacity, Some(5));
    let vip = summary.tiers.get(1).unwrap();
    assert_eq!(vip.tier, s(&env, "VIP"));
    assert_eq!(vip.issued, 1);
    assert_eq!(vip.capacity, Some(2));
}

#[test]
fn event_sales_summary_of_an_unknown_event_is_not_found() {
    let (env, client, _token, _token_asset, _admin, _organizer) = setup();
    assert_eq!(
        client.try_event_sales_summary(&99),
        Err(Ok(Error::EventNotFound))
    );
}

#[test]
fn event_sales_summary_of_a_fresh_event_is_empty() {
    let (env, client, _token, _token_asset, _admin, organizer) = setup();
    make_event(&env, &client, &organizer, 1);
    let summary = client.event_sales_summary(&1);
    assert_eq!(summary.tickets_sold, 0);
    assert_eq!(summary.revenue, 0);
    assert_eq!(summary.active_supply, 0);
    assert_eq!(summary.tiers.len(), 0);
}
