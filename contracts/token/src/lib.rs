#![no_std]

pub mod storage;
pub mod types;

#[cfg(test)]
mod test;

use soroban_sdk::{contract, contractimpl, Address, Env, String};
use crate::storage::{
    get_admin, has_admin, set_admin, get_decimals, set_decimals,
    get_name, set_name, get_symbol, set_symbol, get_balance, set_balance,
    get_allowance, set_allowance,
};

#[contract]
pub struct Token;

#[contractimpl]
impl Token {
    pub fn initialize(e: Env, admin: Address, decimals: u32, name: String, symbol: String) {
        if has_admin(&e) {
            panic!("already initialized");
        }
        set_admin(&e, &admin);
        set_decimals(&e, decimals);
        set_name(&e, &name);
        set_symbol(&e, &symbol);
    }

    pub fn mint(e: Env, to: Address, amount: i128) {
        if amount <= 0 {
            panic!("amount must be positive");
        }
        let admin = get_admin(&e);
        admin.require_auth();

        let balance = get_balance(&e, &to);
        set_balance(&e, &to, balance + amount);
    }

    pub fn burn(e: Env, from: Address, amount: i128) {
        if amount <= 0 {
            panic!("amount must be positive");
        }
        from.require_auth();

        let balance = get_balance(&e, &from);
        if balance < amount {
            panic!("insufficient balance");
        }
        set_balance(&e, &from, balance - amount);
    }

    pub fn allowance(e: Env, from: Address, spender: Address) -> i128 {
        get_allowance(&e, &from, &spender).amount
    }

    pub fn approve(e: Env, from: Address, spender: Address, amount: i128, expiration_ledger: u32) {
        from.require_auth();
        if amount < 0 {
            panic!("amount must be non-negative");
        }
        if expiration_ledger <= e.ledger().sequence() {
            panic!("expiration ledger must be in the future");
        }
        set_allowance(&e, &from, &spender, amount, expiration_ledger);
    }

    pub fn balance(e: Env, id: Address) -> i128 {
        get_balance(&e, &id)
    }

    pub fn transfer(e: Env, from: Address, to: Address, amount: i128) {
        from.require_auth();
        if amount <= 0 {
            panic!("amount must be positive");
        }
        let balance_from = get_balance(&e, &from);
        if balance_from < amount {
            panic!("insufficient balance");
        }
        set_balance(&e, &from, balance_from - amount);
        let balance_to = get_balance(&e, &to);
        set_balance(&e, &to, balance_to + amount);
    }

    pub fn transfer_from(e: Env, spender: Address, from: Address, to: Address, amount: i128) {
        spender.require_auth();
        if amount <= 0 {
            panic!("amount must be positive");
        }
        let allowance = get_allowance(&e, &from, &spender);
        if allowance.amount < amount {
            panic!("insufficient allowance");
        }
        if allowance.expiration_ledger < e.ledger().sequence() {
            panic!("allowance expired");
        }

        let balance_from = get_balance(&e, &from);
        if balance_from < amount {
            panic!("insufficient balance");
        }

        set_allowance(&e, &from, &spender, allowance.amount - amount, allowance.expiration_ledger);
        set_balance(&e, &from, balance_from - amount);
        let balance_to = get_balance(&e, &to);
        set_balance(&e, &to, balance_to + amount);
    }

    pub fn decimals(e: Env) -> u32 {
        get_decimals(&e)
    }

    pub fn name(e: Env) -> String {
        get_name(&e)
    }

    pub fn symbol(e: Env) -> String {
        get_symbol(&e)
    }
}
