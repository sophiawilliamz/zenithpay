use soroban_sdk::{contracttype, Address};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[contracttype]
#[repr(u32)]
pub enum StreamStatus {
    Active = 0,
    Paused = 1,
    Cancelled = 2,
    Exhausted = 3,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct Stream {
    pub id: u64,
    pub employer: Address,
    pub employee: Address,
    pub token: Address,
    pub deposit: i128,
    pub rate_per_second: i128,
    pub stop_time: u64, // 0 for none
    pub withdrawn: i128,
    pub accrued_before_last_update: i128,
    pub last_update_time: u64,
    pub status: StreamStatus,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct CreateStreamParams {
    pub employee: Address,
    pub token: Address,
    pub deposit: i128,
    pub rate_per_second: i128,
    pub stop_time: u64, // 0 for none
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub enum DataKey {
    Admin,
    StreamCount,
    Stream(u64),
}
