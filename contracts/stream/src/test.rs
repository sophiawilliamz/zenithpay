#![cfg(test)]

use super::*;
use soroban_sdk::{Env, Address, Vec};
use soroban_sdk::testutils::{Address as _, Ledger};
use crate::types::{CreateStreamParams, StreamStatus};
use flow_escrow_token::Token;

#[test]
fn test_stream_lifecycle() {
    let e = Env::default();
    e.mock_all_auths();

    // Set initial timestamp to 1000
    e.ledger().set_timestamp(1000);

    let admin = Address::generate(&e);
    let employer = Address::generate(&e);
    let employee = Address::generate(&e);

    // Register token contract
    let token_id = e.register(Token, ());
    let token_client = flow_escrow_token::TokenClient::new(&e, &token_id);
    token_client.initialize(
        &admin,
        &7,
        &soroban_sdk::String::from_str(&e, "FlowEscrow USD"),
        &soroban_sdk::String::from_str(&e, "FEUSD"),
    );

    // Register stream contract
    let stream_id = e.register(StreamContract, ());
    let stream_client = StreamContractClient::new(&e, &stream_id);
    stream_client.initialize(&admin);

    // Mint tokens to employer
    token_client.mint(&employer, &10000);
    assert_eq!(token_client.balance(&employer), 10000);

    // Create stream: deposit 1000, rate 10 per second, no stop time
    let s_id = stream_client.create_stream(&employer, &employee, &token_id, &1000, &10, &0);
    assert_eq!(s_id, 1);
    assert_eq!(stream_client.stream_count(), 1);
    assert_eq!(token_client.balance(&employer), 9000);
    assert_eq!(token_client.balance(&stream_id), 1000);

    // Check initial claimable
    assert_eq!(stream_client.claimable(&1), 0);

    // Advance time by 10 seconds (now 1010)
    e.ledger().set_timestamp(1010);
    assert_eq!(stream_client.claimable(&1), 100);

    // Withdraw 100
    stream_client.withdraw(&employee, &1);
    assert_eq!(token_client.balance(&employee), 100);
    assert_eq!(token_client.balance(&stream_id), 900);
    assert_eq!(stream_client.claimable(&1), 0);

    // Advance time by 20 seconds (now 1030)
    e.ledger().set_timestamp(1030);
    assert_eq!(stream_client.claimable(&1), 200);

    // Pause stream
    stream_client.pause_stream(&employer, &1);
    let s_state = stream_client.get_stream(&1);
    assert_eq!(s_state.status, StreamStatus::Paused);

    // Advance time while paused (now 1050)
    e.ledger().set_timestamp(1050);
    // Claimable should still be 200 (accrued capped before last update minus withdrawn)
    assert_eq!(stream_client.claimable(&1), 200);

    // Resume stream
    stream_client.resume_stream(&employer, &1);
    let s_state = stream_client.get_stream(&1);
    assert_eq!(s_state.status, StreamStatus::Active);

    // Advance time by 10 seconds (now 1060)
    e.ledger().set_timestamp(1060);
    // Claimable should be 200 (pre-pause) + 10 * 10 (post-resume) = 300
    assert_eq!(stream_client.claimable(&1), 300);

    // Top up stream by 500
    token_client.mint(&employer, &500);
    stream_client.top_up(&employer, &1, &500);
    let s_state = stream_client.get_stream(&1);
    assert_eq!(s_state.deposit, 1500);
    assert_eq!(token_client.balance(&stream_id), 1400); // 900 - 0 (already withdrawn 100) + 500 = 1400

    // Advance time by 20 seconds (now 1080)
    e.ledger().set_timestamp(1080);
    // Claimable: 300 (pre-topup) + 20 * 10 = 500
    assert_eq!(stream_client.claimable(&1), 500);

    // Cancel stream
    // Accrued is 100 (withdrawn) + 500 (claimable) = 600.
    // Employer should get back 1500 (total deposit) - 600 (accrued) = 900.
    // Employee should get 500 (claimable).
    let employer_bal_before = token_client.balance(&employer);
    let employee_bal_before = token_client.balance(&employee);

    stream_client.cancel_stream(&employer, &1);

    assert_eq!(token_client.balance(&employee), employee_bal_before + 500);
    assert_eq!(token_client.balance(&employer), employer_bal_before + 900);
    assert_eq!(token_client.balance(&stream_id), 0);

    let final_state = stream_client.get_stream(&1);
    assert_eq!(final_state.status, StreamStatus::Cancelled);
    assert_eq!(stream_client.claimable(&1), 0);
}

#[test]
fn test_batch_creation() {
    let e = Env::default();
    e.mock_all_auths();
    e.ledger().set_timestamp(1000);

    let admin = Address::generate(&e);
    let employer = Address::generate(&e);
    let employee1 = Address::generate(&e);
    let employee2 = Address::generate(&e);

    let token_id = e.register(Token, ());
    let token_client = flow_escrow_token::TokenClient::new(&e, &token_id);
    token_client.initialize(
        &admin,
        &7,
        &soroban_sdk::String::from_str(&e, "FlowEscrow USD"),
        &soroban_sdk::String::from_str(&e, "FEUSD"),
    );

    let stream_id = e.register(StreamContract, ());
    let stream_client = StreamContractClient::new(&e, &stream_id);
    stream_client.initialize(&admin);

    token_client.mint(&employer, &10000);

    let mut params = Vec::new(&e);
    params.push_back(CreateStreamParams {
        employee: employee1.clone(),
        token: token_id.clone(),
        deposit: 1000,
        rate_per_second: 10,
        stop_time: 0,
    });
    params.push_back(CreateStreamParams {
        employee: employee2.clone(),
        token: token_id.clone(),
        deposit: 2000,
        rate_per_second: 20,
        stop_time: 1100, // stops at 1100
    });

    let ids = stream_client.create_streams_batch(&employer, &params);
    assert_eq!(ids.len(), 2);
    assert_eq!(ids.get(0).unwrap(), 1);
    assert_eq!(ids.get(1).unwrap(), 2);
    assert_eq!(stream_client.stream_count(), 2);

    assert_eq!(token_client.balance(&employer), 7000);
    assert_eq!(token_client.balance(&stream_id), 3000);

    // Advance to 1050
    e.ledger().set_timestamp(1050);
    assert_eq!(stream_client.claimable(&1), 500);
    assert_eq!(stream_client.claimable(&2), 1000);

    // Advance to 1200 (past stream 2 stop_time which is 1100)
    e.ledger().set_timestamp(1200);
    // Stream 1: (1200 - 1000) * 10 = 2000, but capped at deposit (1000)
    assert_eq!(stream_client.claimable(&1), 1000);
    // Stream 2: stops at 1100. (1100 - 1000) * 20 = 2000, capped at deposit (2000)
    assert_eq!(stream_client.claimable(&2), 2000);
}
