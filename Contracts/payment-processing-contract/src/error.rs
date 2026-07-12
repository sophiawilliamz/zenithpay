use soroban_sdk::contracterror;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum ContractError {
    NotAdmin = 1,
    MerchantAlreadyRegistered = 2,
    MerchantNotFound = 3,
    PaymentNotFound = 4,
    RefundNotFound = 5,
    RefundAlreadyProcessed = 6,
    RefundWindowExpired = 7,
    RefundAmountExceedsOriginal = 8,
    InvalidAmount = 9,
    InsufficientBalance = 10,
    SignatureVerificationFailed = 11,
    MultisigNotFound = 12,
    MultisigAlreadyExecuted = 13,
    ThresholdNotMet = 14,
    AlreadySigned = 15,
    NotAuthorized = 16,
    InvalidSignature = 17,
}
