use soroban_sdk::{contracttype, Address, String, Vec};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[contracttype]
#[repr(u32)]
pub enum PaymentStatus {
    Completed = 0,
    PartiallyRefunded = 1,
    FullyRefunded = 2,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[contracttype]
#[repr(u32)]
pub enum FilterStatus {
    Any = 0,
    Completed = 1,
    PartiallyRefunded = 2,
    FullyRefunded = 3,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct PaymentRecord {
    pub order_id: String,
    pub payer: Address,
    pub merchant_address: Address,
    pub token: Address,
    pub amount: i128,
    pub refunded_amount: i128,
    pub status: PaymentStatus,
    pub paid_at: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct Order {
    pub order_id: String,
    pub merchant_address: Address,
    pub token: Address,
    pub amount: i128,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct Merchant {
    pub merchant_address: Address,
    pub name: String,
    pub description: String,
    pub contact_info: String,
    pub category: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[contracttype]
#[repr(u32)]
pub enum RefundStatus {
    Pending = 0,
    Approved = 1,
    Rejected = 2,
    Completed = 3,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct Refund {
    pub refund_id: String,
    pub order_id: String,
    pub initiator: Address,
    pub amount: i128,
    pub reason: String,
    pub status: RefundStatus,
    pub created_at: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct MultisigPayment {
    pub id: u64,
    pub payer: Address,
    pub order: Order,
    pub signers: Vec<Address>,
    pub approvals: Vec<Address>,
    pub threshold: u32,
    pub executed: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct PaymentFilter {
    pub amount_min: Option<i128>,
    pub amount_max: Option<i128>,
    pub token: Option<Address>,
    pub status: FilterStatus,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[contracttype]
#[repr(u32)]
pub enum SortField {
    Date = 0,
    Amount = 1,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[contracttype]
#[repr(u32)]
pub enum SortOrder {
    Ascending = 0,
    Descending = 1,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct GlobalStats {
    pub total_processed: i128,
    pub total_payments: u64,
    pub total_refunds: i128,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct QueryResult {
    pub records: Vec<PaymentRecord>,
    pub next_cursor: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub enum DataKey {
    Admin,
    CleanupPeriod,
    Merchant(Address),
    Payment(String),
    Refund(String),
    Multisig(u64),
    MultisigCount,
    PayerHistory(Address),
    MerchantHistory(Address),
    GlobalHistory,
}
