use crate::types::{AllowanceData, DataKey};
use soroban_sdk::{Env, Address};

pub fn has_admin(e: &Env) -> bool {
    e.storage().instance().has(&DataKey::Admin)
}

pub fn get_admin(e: &Env) -> Address {
    e.storage().instance().get(&DataKey::Admin).unwrap()
}

pub fn set_admin(e: &Env, admin: &Address) {
    e.storage().instance().set(&DataKey::Admin, admin);
}

pub fn get_decimals(e: &Env) -> u32 {
    e.storage().instance().get(&DataKey::Decimals).unwrap_or(7)
}

pub fn set_decimals(e: &Env, decimals: u32) {
    e.storage().instance().set(&DataKey::Decimals, &decimals);
}

pub fn get_name(e: &Env) -> soroban_sdk::String {
    e.storage().instance().get(&DataKey::Name).unwrap()
}

pub fn set_name(e: &Env, name: &soroban_sdk::String) {
    e.storage().instance().set(&DataKey::Name, name);
}

pub fn get_symbol(e: &Env) -> soroban_sdk::String {
    e.storage().instance().get(&DataKey::Symbol).unwrap()
}

pub fn set_symbol(e: &Env, symbol: &soroban_sdk::String) {
    e.storage().instance().set(&DataKey::Symbol, symbol);
}

pub fn get_balance(e: &Env, addr: &Address) -> i128 {
    let key = DataKey::Balance(addr.clone());
    e.storage().persistent().get(&key).unwrap_or(0)
}

pub fn set_balance(e: &Env, addr: &Address, amount: i128) {
    let key = DataKey::Balance(addr.clone());
    e.storage().persistent().set(&key, &amount);
    // Bump persistent entry
    e.storage().persistent().extend_ttl(&key, 6000, 10000);
}

pub fn get_allowance(e: &Env, from: &Address, spender: &Address) -> AllowanceData {
    let key = DataKey::Allowance(from.clone(), spender.clone());
    if let Some(allowance) = e.storage().temporary().get::<_, AllowanceData>(&key) {
        if allowance.expiration_ledger < e.ledger().sequence() {
            AllowanceData { amount: 0, expiration_ledger: 0 }
        } else {
            allowance
        }
    } else {
        AllowanceData { amount: 0, expiration_ledger: 0 }
    }
}

pub fn set_allowance(e: &Env, from: &Address, spender: &Address, amount: i128, expiration_ledger: u32) {
    let key = DataKey::Allowance(from.clone(), spender.clone());
    let allowance = AllowanceData { amount, expiration_ledger };
    e.storage().temporary().set(&key, &allowance);
    // Bump temporary entry
    let live_until = expiration_ledger.saturating_sub(e.ledger().sequence());
    if live_until > 0 {
        e.storage().temporary().extend_ttl(&key, live_until, live_until);
    }
}
