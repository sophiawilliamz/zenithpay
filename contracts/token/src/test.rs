#![cfg(test)]

use super::*;
use soroban_sdk::{Env, Address, String};
use soroban_sdk::testutils::Address as _;

#[test]
fn test_token_lifecycle() {
    let e = Env::default();
    e.mock_all_auths();

    let admin = Address::generate(&e);
    let user1 = Address::generate(&e);
    let user2 = Address::generate(&e);

    let contract_id = e.register(Token, ());
    let client = TokenClient::new(&e, &contract_id);

    client.initialize(&admin, &7, &String::from_str(&e, "Test Token"), &String::from_str(&e, "TST"));

    assert_eq!(client.name(), String::from_str(&e, "Test Token"));
    assert_eq!(client.symbol(), String::from_str(&e, "TST"));
    assert_eq!(client.decimals(), 7);

    // Mint tokens
    client.mint(&user1, &1000);
    assert_eq!(client.balance(&user1), 1000);

    // Transfer tokens
    client.transfer(&user1, &user2, &400);
    assert_eq!(client.balance(&user1), 600);
    assert_eq!(client.balance(&user2), 400);

    // Approve and TransferFrom
    client.approve(&user2, &user1, &200, &100);
    assert_eq!(client.allowance(&user2, &user1), 200);

    client.transfer_from(&user1, &user2, &admin, &150);
    assert_eq!(client.balance(&user2), 250);
    assert_eq!(client.balance(&admin), 150);
    assert_eq!(client.allowance(&user2, &user1), 50);

    // Burn tokens
    client.burn(&user1, &100);
    assert_eq!(client.balance(&user1), 500);
}
