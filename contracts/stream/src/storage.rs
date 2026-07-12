use crate::types::{DataKey, Stream, StreamStatus};
use soroban_sdk::{Env, Address};
use core::cmp::min;

pub fn has_admin(e: &Env) -> bool {
    e.storage().instance().has(&DataKey::Admin)
}

pub fn get_admin(e: &Env) -> Address {
    e.storage().instance().get(&DataKey::Admin).expect("contract not initialized")
}

pub fn set_admin(e: &Env, admin: &Address) {
    e.storage().instance().set(&DataKey::Admin, admin);
}

pub fn get_stream_count(e: &Env) -> u64 {
    e.storage().instance().get(&DataKey::StreamCount).unwrap_or(0)
}

pub fn set_stream_count(e: &Env, count: u64) {
    e.storage().instance().set(&DataKey::StreamCount, &count);
}

pub fn get_stream(e: &Env, id: u64) -> Option<Stream> {
    let key = DataKey::Stream(id);
    if e.storage().persistent().has(&key) {
        let stream: Stream = e.storage().persistent().get(&key).unwrap();
        // Bump persistent entry
        e.storage().persistent().extend_ttl(&key, 6000, 10000);
        Some(stream)
    } else {
        None
    }
}

pub fn set_stream(e: &Env, id: u64, stream: &Stream) {
    let key = DataKey::Stream(id);
    e.storage().persistent().set(&key, stream);
    e.storage().persistent().extend_ttl(&key, 6000, 10000);
}

pub fn calculate_total_accrued(stream: &Stream, now: u64) -> i128 {
    match stream.status {
        StreamStatus::Cancelled => stream.accrued_before_last_update,
        StreamStatus::Exhausted => stream.deposit,
        StreamStatus::Paused => stream.accrued_before_last_update,
        StreamStatus::Active => {
            let effective_now = if stream.stop_time > 0 {
                min(now, stream.stop_time)
            } else {
                now
            };

            if effective_now <= stream.last_update_time {
                stream.accrued_before_last_update
            } else {
                let elapsed = (effective_now - stream.last_update_time) as i128;
                let additional_accrual = elapsed * stream.rate_per_second;
                min(stream.accrued_before_last_update + additional_accrual, stream.deposit)
            }
        }
    }
}

pub fn calculate_claimable(stream: &Stream, now: u64) -> i128 {
    let total_accrued = calculate_total_accrued(stream, now);
    total_accrued - stream.withdrawn
}
