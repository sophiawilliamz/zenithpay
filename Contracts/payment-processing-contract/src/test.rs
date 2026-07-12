#![cfg(test)]

use super::*;
use crate::types::{Order, PaymentFilter, FilterStatus, SortField, SortOrder};
use soroban_sdk::{Env, Address, String, BytesN, Vec};
use soroban_sdk::testutils::{Address as _, Ledger};
use soroban_sdk::xdr::ToXdr;
use soroban_sdk::token::StellarAssetClient;
use ed25519_dalek::{SigningKey, Signer};

fn setup_token_and_contract(e: &Env) -> (Address, Address, Address, Address, PaymentProcessingContractClient) {
    let admin = Address::generate(e);
    let payer = Address::generate(e);
    let merchant = Address::generate(e);

    // Register built-in token contract
    let token_id = e.register_stellar_asset_contract(admin.clone());

    // Register payment processing contract
    let contract_id = e.register(PaymentProcessingContract, ());
    let client = PaymentProcessingContractClient::new(e, &contract_id);

    client.set_admin(&admin);

    (admin, payer, merchant, token_id, client)
}

#[test]
fn test_successful_payment_with_signature() {
    let e = Env::default();
    e.mock_all_auths();

    let (_admin, payer, merchant, token_id, client) = setup_token_and_contract(&e);

    // Initialize Token clients
    let token_admin_client = StellarAssetClient::new(&e, &token_id);
    token_admin_client.mint(&payer, &5000);

    let token_client = soroban_sdk::token::Client::new(&e, &token_id);

    // Register Merchant
    client.register_merchant(
        &merchant,
        &String::from_str(&e, "Zenith Store"),
        &String::from_str(&e, "Cosmic retail"),
        &String::from_str(&e, "contact@zenith.com"),
        &String::from_str(&e, "Retail"),
    );

    // Generate keys for merchant signature
    let mut rng = rand::thread_rng();
    let signing_key = SigningKey::generate(&mut rng);
    let verifying_key = signing_key.verifying_key();
    let public_key_bytes = verifying_key.to_bytes();

    let order = Order {
        order_id: String::from_str(&e, "ORDER_123"),
        merchant_address: merchant.clone(),
        token: token_id.clone(),
        amount: 1000,
    };

    // Serialize and hash order using Env crypto
    let order_xdr = order.clone().to_xdr(&e);
    let hash = e.crypto().sha256(&order_xdr);
    let hash_bytes = hash.to_array();

    let signature = signing_key.sign(&hash_bytes);
    let signature_bytes: [u8; 64] = signature.to_bytes();

    let sig_bytes_n = BytesN::from_array(&e, &signature_bytes);
    let pub_key_bytes_n = BytesN::from_array(&e, &public_key_bytes);

    client.process_payment_with_signature(&payer, &order, &sig_bytes_n, &pub_key_bytes_n);

    // Verify balances
    assert_eq!(token_client.balance(&payer), 4000);
    assert_eq!(token_client.balance(&merchant), 1000);

    // Verify record state
    let record = client.get_payment_by_id(&payer, &String::from_str(&e, "ORDER_123"));
    assert_eq!(record.amount, 1000);
    assert_eq!(record.refunded_amount, 0);
    assert!(matches!(record.status, PaymentStatus::Completed));
}

#[test]
fn test_successful_refund_flow() {
    let e = Env::default();
    e.mock_all_auths();
    e.ledger().set_timestamp(1000);

    let (_admin, payer, merchant, token_id, client) = setup_token_and_contract(&e);

    // Initialize Token clients
    let token_admin_client = StellarAssetClient::new(&e, &token_id);
    token_admin_client.mint(&payer, &5000);

    let token_client = soroban_sdk::token::Client::new(&e, &token_id);

    client.register_merchant(
        &merchant,
        &String::from_str(&e, "Zenith Store"),
        &String::from_str(&e, "Cosmic retail"),
        &String::from_str(&e, "contact@zenith.com"),
        &String::from_str(&e, "Retail"),
    );

    let mut rng = rand::thread_rng();
    let signing_key = SigningKey::generate(&mut rng);
    let verifying_key = signing_key.verifying_key();
    let public_key_bytes = verifying_key.to_bytes();

    let order = Order {
        order_id: String::from_str(&e, "ORDER_123"),
        merchant_address: merchant.clone(),
        token: token_id.clone(),
        amount: 1000,
    };

    let order_xdr = order.clone().to_xdr(&e);
    let hash = e.crypto().sha256(&order_xdr);
    let hash_bytes = hash.to_array();

    let signature = signing_key.sign(&hash_bytes);
    let signature_bytes: [u8; 64] = signature.to_bytes();

    client.process_payment_with_signature(
        &payer,
        &order,
        &BytesN::from_array(&e, &signature_bytes),
        &BytesN::from_array(&e, &public_key_bytes),
    );

    // Merchant approves contract to transfer refund amount on their behalf
    token_client.approve(&merchant, &client.address, &1000, &10000);

    // Initiate refund of 400
    client.initiate_refund(
        &payer,
        &String::from_str(&e, "REF_001"),
        &String::from_str(&e, "ORDER_123"),
        &400,
        &String::from_str(&e, "Returned item"),
    );

    // Approve refund by merchant
    client.approve_refund(&merchant, &String::from_str(&e, "REF_001"));

    // Execute refund
    client.execute_refund(&String::from_str(&e, "REF_001"));

    // Verify balances
    assert_eq!(token_client.balance(&payer), 4400); // 4000 + 400 refunded
    assert_eq!(token_client.balance(&merchant), 600); // 1000 - 400 refunded

    // Verify payment record state
    let record = client.get_payment_by_id(&payer, &String::from_str(&e, "ORDER_123"));
    assert_eq!(record.refunded_amount, 400);
    assert!(matches!(record.status, PaymentStatus::PartiallyRefunded));
}

#[test]
fn test_get_merchant_payment_history() {
    let e = Env::default();
    e.mock_all_auths();

    let (_admin, payer, merchant, token_id, client) = setup_token_and_contract(&e);

    // Initialize Token clients
    let token_admin_client = StellarAssetClient::new(&e, &token_id);
    token_admin_client.mint(&payer, &5000);

    client.register_merchant(
        &merchant,
        &String::from_str(&e, "Zenith Store"),
        &String::from_str(&e, "Cosmic retail"),
        &String::from_str(&e, "contact@zenith.com"),
        &String::from_str(&e, "Retail"),
    );

    let mut rng = rand::thread_rng();
    let signing_key = SigningKey::generate(&mut rng);
    let verifying_key = signing_key.verifying_key();
    let public_key_bytes = verifying_key.to_bytes();

    // Process two payments
    for i in 1..=2 {
        let order_id = if i == 1 {
            String::from_str(&e, "ORDER_1")
        } else {
            String::from_str(&e, "ORDER_2")
        };
        let amount = if i == 1 { 1000 } else { 2000 };

        let order = Order {
            order_id,
            merchant_address: merchant.clone(),
            token: token_id.clone(),
            amount,
        };

        let order_xdr = order.clone().to_xdr(&e);
        let hash = e.crypto().sha256(&order_xdr);
        let hash_bytes = hash.to_array();

        let signature = signing_key.sign(&hash_bytes);
        let signature_bytes: [u8; 64] = signature.to_bytes();

        client.process_payment_with_signature(
            &payer,
            &order,
            &BytesN::from_array(&e, &signature_bytes),
            &BytesN::from_array(&e, &public_key_bytes),
        );
    }

    // Query history
    let filter = PaymentFilter {
        amount_min: Some(1500),
        amount_max: None,
        token: None,
        status: FilterStatus::Any,
    };

    let result = client.get_merchant_payment_history(
        &merchant,
        &None,
        &10,
        &Some(filter),
        &SortField::Amount,
        &SortOrder::Descending,
    );

    assert_eq!(result.records.len(), 1);
    let record = result.records.get(0).unwrap();
    assert_eq!(record.order_id, String::from_str(&e, "ORDER_2"));
    assert_eq!(record.amount, 2000);
}

#[test]
fn test_initiate_multisig_payment_success() {
    let e = Env::default();
    e.mock_all_auths();

    let (_admin, payer, merchant, token_id, client) = setup_token_and_contract(&e);

    // Initialize Token clients
    let token_admin_client = StellarAssetClient::new(&e, &token_id);
    token_admin_client.mint(&payer, &5000);

    let token_client = soroban_sdk::token::Client::new(&e, &token_id);

    let signer1 = Address::generate(&e);
    let signer2 = Address::generate(&e);
    let signer3 = Address::generate(&e);

    let mut signers = Vec::new(&e);
    signers.push_back(signer1.clone());
    signers.push_back(signer2.clone());
    signers.push_back(signer3.clone());

    let order = Order {
        order_id: String::from_str(&e, "ORDER_MULTI"),
        merchant_address: merchant.clone(),
        token: token_id.clone(),
        amount: 3000,
    };

    // Payer approves contract to execute multisig payout
    token_client.approve(&payer, &client.address, &3000, &10000);

    // Initiate multisig payment with threshold = 2
    let multisig_id = client.initiate_multisig_payment(&payer, &order, &signers, &2);
    assert_eq!(multisig_id, 1);

    // Signers approve
    client.approve_multisig_payment(&signer1, &1);
    
    // Attempt execution (should fail since threshold = 2, only 1 approved)
    let res = client.try_execute_multisig_payment(&1);
    assert!(res.is_err());

    // Second signer approves
    client.approve_multisig_payment(&signer3, &1);

    // Execute successfully
    client.execute_multisig_payment(&1);

    // Verify balances
    assert_eq!(token_client.balance(&payer), 2000);
    assert_eq!(token_client.balance(&merchant), 3000);

    // Verify payment registered
    let record = client.get_payment_by_id(&payer, &String::from_str(&e, "ORDER_MULTI"));
    assert_eq!(record.amount, 3000);
}
