use crate::error::ContractError;
use crate::types::{DataKey, Merchant, PaymentRecord, Refund, MultisigPayment};
use soroban_sdk::{Env, Address, String, Vec};

pub fn has_admin(e: &Env) -> bool {
    e.storage().instance().has(&DataKey::Admin)
}

pub fn get_admin(e: &Env) -> Result<Address, ContractError> {
    e.storage().instance().get(&DataKey::Admin).ok_or(ContractError::NotAdmin)
}

pub fn set_admin(e: &Env, admin: &Address) {
    e.storage().instance().set(&DataKey::Admin, admin);
}

pub fn get_cleanup_period(e: &Env) -> u64 {
    e.storage().instance().get(&DataKey::CleanupPeriod).unwrap_or(2592000) // Default 30 days in seconds
}

pub fn set_cleanup_period(e: &Env, period: u64) {
    e.storage().instance().set(&DataKey::CleanupPeriod, &period);
}

pub fn has_merchant(e: &Env, merchant: &Address) -> bool {
    e.storage().persistent().has(&DataKey::Merchant(merchant.clone()))
}

pub fn get_merchant(e: &Env, merchant: &Address) -> Result<Merchant, ContractError> {
    let key = DataKey::Merchant(merchant.clone());
    e.storage().persistent().get(&key).ok_or(ContractError::MerchantNotFound)
}

pub fn set_merchant(e: &Env, merchant: &Address, record: &Merchant) {
    let key = DataKey::Merchant(merchant.clone());
    e.storage().persistent().set(&key, record);
    e.storage().persistent().extend_ttl(&key, 6000, 10000);
}

pub fn has_payment(e: &Env, order_id: &String) -> bool {
    e.storage().persistent().has(&DataKey::Payment(order_id.clone()))
}

pub fn get_payment(e: &Env, order_id: &String) -> Result<PaymentRecord, ContractError> {
    let key = DataKey::Payment(order_id.clone());
    e.storage().persistent().get(&key).ok_or(ContractError::PaymentNotFound)
}

pub fn set_payment(e: &Env, order_id: &String, record: &PaymentRecord) {
    let key = DataKey::Payment(order_id.clone());
    e.storage().persistent().set(&key, record);
    e.storage().persistent().extend_ttl(&key, 6000, 10000);
}

pub fn remove_payment(e: &Env, order_id: &String) {
    e.storage().persistent().remove(&DataKey::Payment(order_id.clone()));
}

pub fn has_refund(e: &Env, refund_id: &String) -> bool {
    e.storage().persistent().has(&DataKey::Refund(refund_id.clone()))
}

pub fn get_refund(e: &Env, refund_id: &String) -> Result<Refund, ContractError> {
    let key = DataKey::Refund(refund_id.clone());
    e.storage().persistent().get(&key).ok_or(ContractError::RefundNotFound)
}

pub fn set_refund(e: &Env, refund_id: &String, record: &Refund) {
    let key = DataKey::Refund(refund_id.clone());
    e.storage().persistent().set(&key, record);
    e.storage().persistent().extend_ttl(&key, 6000, 10000);
}

pub fn has_multisig(e: &Env, id: u64) -> bool {
    e.storage().persistent().has(&DataKey::Multisig(id))
}

pub fn get_multisig(e: &Env, id: u64) -> Result<MultisigPayment, ContractError> {
    let key = DataKey::Multisig(id);
    e.storage().persistent().get(&key).ok_or(ContractError::MultisigNotFound)
}

pub fn set_multisig(e: &Env, id: u64, record: &MultisigPayment) {
    let key = DataKey::Multisig(id);
    e.storage().persistent().set(&key, record);
    e.storage().persistent().extend_ttl(&key, 6000, 10000);
}

pub fn get_multisig_count(e: &Env) -> u64 {
    e.storage().instance().get(&DataKey::MultisigCount).unwrap_or(0)
}

pub fn set_multisig_count(e: &Env, count: u64) {
    e.storage().instance().set(&DataKey::MultisigCount, &count);
}

pub fn get_payer_history(e: &Env, payer: &Address) -> Vec<String> {
    let key = DataKey::PayerHistory(payer.clone());
    e.storage().persistent().get(&key).unwrap_or_else(|| Vec::new(e))
}

pub fn set_payer_history(e: &Env, payer: &Address, history: &Vec<String>) {
    let key = DataKey::PayerHistory(payer.clone());
    e.storage().persistent().set(&key, history);
    e.storage().persistent().extend_ttl(&key, 6000, 10000);
}

pub fn get_merchant_history(e: &Env, merchant: &Address) -> Vec<String> {
    let key = DataKey::MerchantHistory(merchant.clone());
    e.storage().persistent().get(&key).unwrap_or_else(|| Vec::new(e))
}

pub fn set_merchant_history(e: &Env, merchant: &Address, history: &Vec<String>) {
    let key = DataKey::MerchantHistory(merchant.clone());
    e.storage().persistent().set(&key, history);
    e.storage().persistent().extend_ttl(&key, 6000, 10000);
}

pub fn get_global_history(e: &Env) -> Vec<String> {
    let key = DataKey::GlobalHistory;
    e.storage().persistent().get(&key).unwrap_or_else(|| Vec::new(e))
}

pub fn set_global_history(e: &Env, history: &Vec<String>) {
    let key = DataKey::GlobalHistory;
    e.storage().persistent().set(&key, history);
    e.storage().persistent().extend_ttl(&key, 6000, 10000);
}
