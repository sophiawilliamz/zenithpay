use soroban_sdk::{Env, Symbol, Address};

pub fn publish_stream_created(e: &Env, id: u64, employer: &Address, employee: &Address, token: &Address, deposit: i128, rate_per_second: i128) {
    let topics = (Symbol::new(&e, "stream_created"), id, employer.clone(), employee.clone());
    let data = (token.clone(), deposit, rate_per_second);
    e.events().publish(topics, data);
}

pub fn publish_stream_withdrawn(e: &Env, id: u64, employee: &Address, amount: i128) {
    let topics = (Symbol::new(&e, "stream_withdrawn"), id, employee.clone());
    e.events().publish(topics, amount);
}

pub fn publish_stream_topped_up(e: &Env, id: u64, employer: &Address, amount: i128) {
    let topics = (Symbol::new(&e, "stream_topped_up"), id, employer.clone());
    e.events().publish(topics, amount);
}

pub fn publish_stream_paused(e: &Env, id: u64, employer: &Address) {
    let topics = (Symbol::new(&e, "stream_paused"), id, employer.clone());
    e.events().publish(topics, ());
}

pub fn publish_stream_resumed(e: &Env, id: u64, employer: &Address) {
    let topics = (Symbol::new(&e, "stream_resumed"), id, employer.clone());
    e.events().publish(topics, ());
}

pub fn publish_stream_cancelled(e: &Env, id: u64, employer: &Address, employee_paid: i128, employer_refunded: i128) {
    let topics = (Symbol::new(&e, "stream_cancelled"), id, employer.clone());
    let data = (employee_paid, employer_refunded);
    e.events().publish(topics, data);
}
