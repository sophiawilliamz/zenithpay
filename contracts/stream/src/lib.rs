#![no_std]

pub mod storage;
pub mod types;
pub mod events;

#[cfg(test)]
mod test;

use soroban_sdk::{contract, contractimpl, Address, Env, Vec};
use soroban_sdk::token::Client as TokenClient;
use core::cmp::min;

use crate::types::{Stream, StreamStatus, CreateStreamParams};
use crate::storage::{
    has_admin, set_admin, get_stream_count, set_stream_count,
    get_stream, set_stream, calculate_claimable, calculate_total_accrued,
};
use crate::events::{
    publish_stream_created, publish_stream_withdrawn, publish_stream_topped_up,
    publish_stream_paused, publish_stream_resumed, publish_stream_cancelled,
};

#[contract]
pub struct StreamContract;

#[contractimpl]
impl StreamContract {
    pub fn initialize(e: Env, admin: Address) {
        if has_admin(&e) {
            panic!("already initialized");
        }
        set_admin(&e, &admin);
        set_stream_count(&e, 0);
    }

    pub fn create_stream(
        e: Env,
        employer: Address,
        employee: Address,
        token: Address,
        deposit: i128,
        rate_per_second: i128,
        stop_time: u64,
    ) -> u64 {
        employer.require_auth();

        if deposit <= 0 {
            panic!("deposit must be positive");
        }
        if rate_per_second <= 0 {
            panic!("rate must be positive");
        }
        if employer == employee {
            panic!("employer and employee cannot be the same address");
        }

        let now = e.ledger().timestamp();
        if stop_time > 0 && stop_time <= now {
            panic!("stop time must be in the future");
        }

        let id = get_stream_count(&e) + 1;
        set_stream_count(&e, id);

        // Transfer deposit to contract
        let token_client = TokenClient::new(&e, &token);
        token_client.transfer(&employer, &e.current_contract_address(), &deposit);

        let stream = Stream {
            id,
            employer: employer.clone(),
            employee: employee.clone(),
            token: token.clone(),
            deposit,
            rate_per_second,
            stop_time,
            withdrawn: 0,
            accrued_before_last_update: 0,
            last_update_time: now,
            status: StreamStatus::Active,
        };

        set_stream(&e, id, &stream);
        publish_stream_created(&e, id, &employer, &employee, &token, deposit, rate_per_second);

        id
    }

    pub fn create_streams_batch(
        e: Env,
        employer: Address,
        params: Vec<CreateStreamParams>,
    ) -> Vec<u64> {
        employer.require_auth();

        let mut ids = Vec::new(&e);
        let now = e.ledger().timestamp();
        let contract_address = e.current_contract_address();

        for i in 0..params.len() {
            let param = params.get(i).unwrap();

            if param.deposit <= 0 {
                panic!("deposit must be positive");
            }
            if param.rate_per_second <= 0 {
                panic!("rate must be positive");
            }
            if employer == param.employee {
                panic!("employer and employee cannot be the same address");
            }
            if param.stop_time > 0 && param.stop_time <= now {
                panic!("stop time must be in the future");
            }

            let id = get_stream_count(&e) + 1;
            set_stream_count(&e, id);

            let token_client = TokenClient::new(&e, &param.token);
            token_client.transfer(&employer, &contract_address, &param.deposit);

            let stream = Stream {
                id,
                employer: employer.clone(),
                employee: param.employee.clone(),
                token: param.token.clone(),
                deposit: param.deposit,
                rate_per_second: param.rate_per_second,
                stop_time: param.stop_time,
                withdrawn: 0,
                accrued_before_last_update: 0,
                last_update_time: now,
                status: StreamStatus::Active,
            };

            set_stream(&e, id, &stream);
            publish_stream_created(&e, id, &employer, &param.employee, &param.token, param.deposit, param.rate_per_second);
            ids.push_back(id);
        }

        ids
    }

    pub fn withdraw(e: Env, employee: Address, stream_id: u64) {
        employee.require_auth();

        let mut stream = get_stream(&e, stream_id).expect("stream not found");
        if stream.employee != employee {
            panic!("not the authorized employee for this stream");
        }

        let now = e.ledger().timestamp();
        let claimable_amount = calculate_claimable(&stream, now);
        if claimable_amount <= 0 {
            panic!("nothing to withdraw");
        }

        let total_accrued = calculate_total_accrued(&stream, now);
        let effective_now = if stream.stop_time > 0 {
            min(now, stream.stop_time)
        } else {
            now
        };

        stream.accrued_before_last_update = total_accrued;
        stream.last_update_time = if stream.status == StreamStatus::Active {
            effective_now
        } else {
            stream.last_update_time
        };
        stream.withdrawn += claimable_amount;

        if stream.withdrawn >= stream.deposit {
            stream.status = StreamStatus::Exhausted;
        }

        set_stream(&e, stream_id, &stream);

        let token_client = TokenClient::new(&e, &stream.token);
        token_client.transfer(&e.current_contract_address(), &employee, &claimable_amount);

        publish_stream_withdrawn(&e, stream_id, &employee, claimable_amount);
    }

    pub fn top_up(e: Env, employer: Address, stream_id: u64, amount: i128) {
        employer.require_auth();

        if amount <= 0 {
            panic!("top up amount must be positive");
        }

        let mut stream = get_stream(&e, stream_id).expect("stream not found");
        if stream.employer != employer {
            panic!("not the authorized employer for this stream");
        }

        match stream.status {
            StreamStatus::Cancelled => panic!("cannot top up cancelled stream"),
            _ => {}
        }

        let now = e.ledger().timestamp();
        let total_accrued = calculate_total_accrued(&stream, now);
        let effective_now = if stream.stop_time > 0 {
            min(now, stream.stop_time)
        } else {
            now
        };

        stream.accrued_before_last_update = total_accrued;
        stream.last_update_time = if stream.status == StreamStatus::Active {
            effective_now
        } else {
            stream.last_update_time
        };
        stream.deposit += amount;

        if stream.status == StreamStatus::Exhausted && stream.withdrawn < stream.deposit {
            stream.status = StreamStatus::Active;
        }

        set_stream(&e, stream_id, &stream);

        let token_client = TokenClient::new(&e, &stream.token);
        token_client.transfer(&employer, &e.current_contract_address(), &amount);

        publish_stream_topped_up(&e, stream_id, &employer, amount);
    }

    pub fn pause_stream(e: Env, employer: Address, stream_id: u64) {
        employer.require_auth();

        let mut stream = get_stream(&e, stream_id).expect("stream not found");
        if stream.employer != employer {
            panic!("not the authorized employer for this stream");
        }
        if stream.status != StreamStatus::Active {
            panic!("stream is not active");
        }

        let now = e.ledger().timestamp();
        let total_accrued = calculate_total_accrued(&stream, now);
        let effective_now = if stream.stop_time > 0 {
            min(now, stream.stop_time)
        } else {
            now
        };

        stream.accrued_before_last_update = total_accrued;
        stream.last_update_time = effective_now;
        stream.status = StreamStatus::Paused;

        set_stream(&e, stream_id, &stream);
        publish_stream_paused(&e, stream_id, &employer);
    }

    pub fn resume_stream(e: Env, employer: Address, stream_id: u64) {
        employer.require_auth();

        let mut stream = get_stream(&e, stream_id).expect("stream not found");
        if stream.employer != employer {
            panic!("not the authorized employer for this stream");
        }
        if stream.status != StreamStatus::Paused {
            panic!("stream is not paused");
        }

        let now = e.ledger().timestamp();
        stream.last_update_time = now;
        stream.status = StreamStatus::Active;

        set_stream(&e, stream_id, &stream);
        publish_stream_resumed(&e, stream_id, &employer);
    }

    pub fn cancel_stream(e: Env, employer: Address, stream_id: u64) {
        employer.require_auth();

        let mut stream = get_stream(&e, stream_id).expect("stream not found");
        if stream.employer != employer {
            panic!("not the authorized employer for this stream");
        }

        match stream.status {
            StreamStatus::Cancelled => panic!("stream is already cancelled"),
            StreamStatus::Exhausted => panic!("stream is already exhausted"),
            _ => {}
        }

        let now = e.ledger().timestamp();
        let total_accrued = calculate_total_accrued(&stream, now);

        let employee_share = total_accrued - stream.withdrawn;
        let employer_refund = stream.deposit - total_accrued;

        stream.status = StreamStatus::Cancelled;
        stream.withdrawn = total_accrued;
        stream.deposit = total_accrued;
        stream.accrued_before_last_update = total_accrued;
        stream.last_update_time = now;

        set_stream(&e, stream_id, &stream);

        let token_client = TokenClient::new(&e, &stream.token);
        let contract_address = e.current_contract_address();

        if employee_share > 0 {
            token_client.transfer(&contract_address, &stream.employee, &employee_share);
        }
        if employer_refund > 0 {
            token_client.transfer(&contract_address, &employer, &employer_refund);
        }

        publish_stream_cancelled(&e, stream_id, &employer, employee_share, employer_refund);
    }

    pub fn get_stream(e: Env, stream_id: u64) -> Stream {
        get_stream(&e, stream_id).expect("stream not found")
    }

    pub fn claimable(e: Env, stream_id: u64) -> i128 {
        let stream = get_stream(&e, stream_id).expect("stream not found");
        let now = e.ledger().timestamp();
        calculate_claimable(&stream, now)
    }

    pub fn stream_count(e: Env) -> u64 {
        get_stream_count(&e)
    }
}
