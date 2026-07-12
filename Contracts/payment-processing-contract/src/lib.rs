#![no_std]

pub mod types;
pub mod error;
pub mod storage;
pub mod helper;

#[cfg(test)]
mod test;

use crate::error::ContractError;
use crate::types::{
    Order, Merchant, PaymentRecord, Refund, MultisigPayment, PaymentFilter, QueryResult,
    SortField, SortOrder, GlobalStats, FilterStatus, PaymentStatus, RefundStatus
};
use crate::storage::{
    has_admin, get_admin, set_admin, get_cleanup_period, set_cleanup_period,
    has_merchant, set_merchant, has_payment, get_payment, set_payment, remove_payment,
    has_refund, get_refund, set_refund, get_multisig, set_multisig, get_multisig_count, set_multisig_count,
    get_payer_history, set_payer_history, get_merchant_history, set_merchant_history,
    get_global_history, set_global_history
};
use crate::helper::check_positive_amount;

use soroban_sdk::{contract, contractimpl, Address, Env, String, Vec, BytesN, Bytes};
use soroban_sdk::token::Client as TokenClient;
use soroban_sdk::xdr::ToXdr;

#[contract]
pub struct PaymentProcessingContract;

#[contractimpl]
impl PaymentProcessingContract {
    pub fn set_admin(e: Env, admin: Address) {
        if has_admin(&e) {
            let current = get_admin(&e).unwrap();
            current.require_auth();
        }
        set_admin(&e, &admin);
    }

    pub fn get_admin(e: Env) -> Address {
        get_admin(&e).unwrap()
    }

    pub fn register_merchant(
        e: Env,
        merchant_address: Address,
        name: String,
        description: String,
        contact_info: String,
        category: String,
    ) -> Result<(), ContractError> {
        merchant_address.require_auth();

        if has_merchant(&e, &merchant_address) {
            return Err(ContractError::MerchantAlreadyRegistered);
        }

        let merchant = Merchant {
            merchant_address: merchant_address.clone(),
            name,
            description,
            contact_info,
            category,
        };

        set_merchant(&e, &merchant_address, &merchant);

        e.events().publish(
            (soroban_sdk::Symbol::new(&e, "merchant_registered"), merchant_address),
            (),
        );

        Ok(())
    }

    pub fn process_payment_with_signature(
        e: Env,
        payer: Address,
        order: Order,
        signature: BytesN<64>,
        merchant_public_key: BytesN<32>,
    ) -> Result<(), ContractError> {
        payer.require_auth();

        check_positive_amount(order.amount)?;

        if !has_merchant(&e, &order.merchant_address) {
            return Err(ContractError::MerchantNotFound);
        }

        // Verify merchant signature of the order details
        let order_xdr = order.clone().to_xdr(&e);
        let hash = e.crypto().sha256(&order_xdr);
        let mut message = Bytes::new(&e);
        message.append(&hash.into());

        e.crypto().ed25519_verify(&merchant_public_key, &message, &signature);

        // Perform token transfer
        let token_client = TokenClient::new(&e, &order.token);
        token_client.transfer(&payer, &order.merchant_address, &order.amount);

        // Record payment
        let record = PaymentRecord {
            order_id: order.order_id.clone(),
            payer: payer.clone(),
            merchant_address: order.merchant_address.clone(),
            token: order.token.clone(),
            amount: order.amount,
            refunded_amount: 0,
            status: PaymentStatus::Completed,
            paid_at: e.ledger().timestamp(),
        };

        set_payment(&e, &order.order_id, &record);

        // Update queries index histories
        let mut payer_hist = get_payer_history(&e, &payer);
        payer_hist.push_back(order.order_id.clone());
        set_payer_history(&e, &payer, &payer_hist);

        let mut merch_hist = get_merchant_history(&e, &order.merchant_address);
        merch_hist.push_back(order.order_id.clone());
        set_merchant_history(&e, &order.merchant_address, &merch_hist);

        let mut glob_hist = get_global_history(&e);
        glob_hist.push_back(order.order_id.clone());
        set_global_history(&e, &glob_hist);

        e.events().publish(
            (soroban_sdk::Symbol::new(&e, "payment_processed"), order.order_id),
            (payer, order.merchant_address, order.amount),
        );

        Ok(())
    }

    pub fn initiate_multisig_payment(
        e: Env,
        payer: Address,
        order: Order,
        signers: Vec<Address>,
        threshold: u32,
    ) -> Result<u64, ContractError> {
        payer.require_auth();

        check_positive_amount(order.amount)?;

        if threshold == 0 || threshold > (signers.len() as u32) {
            return Err(ContractError::InvalidAmount);
        }

        let id = get_multisig_count(&e) + 1;
        set_multisig_count(&e, id);

        let multisig = MultisigPayment {
            id,
            payer,
            order,
            signers,
            approvals: Vec::new(&e),
            threshold,
            executed: false,
        };

        set_multisig(&e, id, &multisig);

        e.events().publish(
            (soroban_sdk::Symbol::new(&e, "multisig_payment_initiated"), id),
            (),
        );

        Ok(id)
    }

    pub fn approve_multisig_payment(e: Env, caller: Address, multisig_id: u64) -> Result<(), ContractError> {
        caller.require_auth();

        let mut multisig = get_multisig(&e, multisig_id)?;
        if multisig.executed {
            return Err(ContractError::MultisigAlreadyExecuted);
        }

        let mut is_signer = false;
        for i in 0..multisig.signers.len() {
            if multisig.signers.get(i).unwrap() == caller {
                is_signer = true;
                break;
            }
        }

        if !is_signer {
            return Err(ContractError::NotAuthorized);
        }

        for i in 0..multisig.approvals.len() {
            if multisig.approvals.get(i).unwrap() == caller {
                return Err(ContractError::AlreadySigned);
            }
        }

        multisig.approvals.push_back(caller.clone());
        set_multisig(&e, multisig_id, &multisig);

        e.events().publish(
            (soroban_sdk::Symbol::new(&e, "multisig_payment_approved"), multisig_id),
            caller,
        );

        Ok(())
    }

    pub fn execute_multisig_payment(e: Env, multisig_id: u64) -> Result<(), ContractError> {
        let mut multisig = get_multisig(&e, multisig_id)?;
        if multisig.executed {
            return Err(ContractError::MultisigAlreadyExecuted);
        }

        if (multisig.approvals.len() as u32) < multisig.threshold {
            return Err(ContractError::ThresholdNotMet);
        }

        // Execute token transfer using allowance
        let token_client = TokenClient::new(&e, &multisig.order.token);
        token_client.transfer_from(
            &e.current_contract_address(),
            &multisig.payer,
            &multisig.order.merchant_address,
            &multisig.order.amount,
        );

        // Record payment
        let record = PaymentRecord {
            order_id: multisig.order.order_id.clone(),
            payer: multisig.payer.clone(),
            merchant_address: multisig.order.merchant_address.clone(),
            token: multisig.order.token.clone(),
            amount: multisig.order.amount,
            refunded_amount: 0,
            status: PaymentStatus::Completed,
            paid_at: e.ledger().timestamp(),
        };

        set_payment(&e, &multisig.order.order_id, &record);

        // Update histories
        let mut payer_hist = get_payer_history(&e, &multisig.payer);
        payer_hist.push_back(multisig.order.order_id.clone());
        set_payer_history(&e, &multisig.payer, &payer_hist);

        let mut merch_hist = get_merchant_history(&e, &multisig.order.merchant_address);
        merch_hist.push_back(multisig.order.order_id.clone());
        set_merchant_history(&e, &multisig.order.merchant_address, &merch_hist);

        let mut glob_hist = get_global_history(&e);
        glob_hist.push_back(multisig.order.order_id.clone());
        set_global_history(&e, &glob_hist);

        multisig.executed = true;
        set_multisig(&e, multisig_id, &multisig);

        e.events().publish(
            (soroban_sdk::Symbol::new(&e, "multisig_payment_executed"), multisig_id),
            multisig.order.order_id,
        );

        Ok(())
    }

    pub fn initiate_refund(
        e: Env,
        caller: Address,
        refund_id: String,
        order_id: String,
        amount: i128,
        reason: String,
    ) -> Result<(), ContractError> {
        caller.require_auth();

        check_positive_amount(amount)?;

        let payment = get_payment(&e, &order_id)?;
        if caller != payment.payer && caller != payment.merchant_address {
            return Err(ContractError::NotAuthorized);
        }

        // Refund window is 30 days (2,592,000 seconds)
        if e.ledger().timestamp() > payment.paid_at + 2592000 {
            return Err(ContractError::RefundWindowExpired);
        }

        if payment.refunded_amount + amount > payment.amount {
            return Err(ContractError::RefundAmountExceedsOriginal);
        }

        if has_refund(&e, &refund_id) {
            return Err(ContractError::RefundAlreadyProcessed);
        }

        let refund = Refund {
            refund_id: refund_id.clone(),
            order_id,
            initiator: caller.clone(),
            amount,
            reason,
            status: RefundStatus::Pending,
            created_at: e.ledger().timestamp(),
        };

        set_refund(&e, &refund_id, &refund);

        e.events().publish(
            (soroban_sdk::Symbol::new(&e, "refund_initiated"), refund_id),
            (caller, amount),
        );

        Ok(())
    }

    pub fn approve_refund(e: Env, caller: Address, refund_id: String) -> Result<(), ContractError> {
        caller.require_auth();

        let mut refund = get_refund(&e, &refund_id)?;
        if refund.status != RefundStatus::Pending {
            return Err(ContractError::RefundAlreadyProcessed);
        }

        let payment = get_payment(&e, &refund.order_id)?;
        let admin = get_admin(&e)?;

        if caller != payment.merchant_address && caller != admin {
            return Err(ContractError::NotAuthorized);
        }

        refund.status = RefundStatus::Approved;
        set_refund(&e, &refund_id, &refund);

        e.events().publish(
            (soroban_sdk::Symbol::new(&e, "refund_approved"), refund_id),
            caller,
        );

        Ok(())
    }

    pub fn execute_refund(e: Env, refund_id: String) -> Result<(), ContractError> {
        let mut refund = get_refund(&e, &refund_id)?;
        if refund.status != RefundStatus::Approved {
            return Err(ContractError::RefundAlreadyProcessed);
        }

        let mut payment = get_payment(&e, &refund.order_id)?;

        // Ensure cumulative refunds don't exceed original payment amount
        if payment.refunded_amount + refund.amount > payment.amount {
            return Err(ContractError::RefundAmountExceedsOriginal);
        }

        // Execute transfer from merchant back to payer using allowance
        let token_client = TokenClient::new(&e, &payment.token);
        token_client.transfer_from(
            &e.current_contract_address(),
            &payment.merchant_address,
            &payment.payer,
            &refund.amount,
        );

        // Update payment record status
        payment.refunded_amount += refund.amount;
        if payment.refunded_amount == payment.amount {
            payment.status = PaymentStatus::FullyRefunded;
        } else {
            payment.status = PaymentStatus::PartiallyRefunded;
        }
        set_payment(&e, &refund.order_id, &payment);

        // Set refund as completed
        refund.status = RefundStatus::Completed;
        set_refund(&e, &refund_id, &refund);

        e.events().publish(
            (soroban_sdk::Symbol::new(&e, "refund_executed"), refund_id),
            (payment.merchant_address, payment.payer, refund.amount),
        );

        Ok(())
    }

    pub fn get_merchant_payment_history(
        e: Env,
        merchant: Address,
        cursor: Option<String>,
        limit: u32,
        filter: Option<PaymentFilter>,
        sort_field: SortField,
        sort_order: SortOrder,
    ) -> QueryResult {
        merchant.require_auth();
        let history = get_merchant_history(&e, &merchant);
        query_history(&e, history, cursor, limit, filter, sort_field, sort_order)
    }

    pub fn get_payer_payment_history(
        e: Env,
        payer: Address,
        cursor: Option<String>,
        limit: u32,
        filter: Option<PaymentFilter>,
        sort_field: SortField,
        sort_order: SortOrder,
    ) -> QueryResult {
        payer.require_auth();
        let history = get_payer_history(&e, &payer);
        query_history(&e, history, cursor, limit, filter, sort_field, sort_order)
    }

    pub fn get_payment_by_id(e: Env, caller: Address, order_id: String) -> Result<PaymentRecord, ContractError> {
        caller.require_auth();
        let payment = get_payment(&e, &order_id)?;
        let admin = get_admin(&e)?;

        if caller != payment.payer && caller != payment.merchant_address && caller != admin {
            return Err(ContractError::NotAuthorized);
        }

        Ok(payment)
    }

    pub fn get_global_payment_stats(
        e: Env,
        admin: Address,
        date_start: Option<u64>,
        date_end: Option<u64>,
    ) -> Result<GlobalStats, ContractError> {
        admin.require_auth();
        let registered_admin = get_admin(&e)?;
        if admin != registered_admin {
            return Err(ContractError::NotAdmin);
        }

        let history = get_global_history(&e);
        let mut total_processed = 0i128;
        let mut total_payments = 0u64;
        let mut total_refunds = 0i128;

        for i in 0..history.len() {
            let order_id = history.get(i).unwrap();
            if let Ok(record) = get_payment(&e, &order_id) {
                let mut in_range = true;
                if let Some(start) = date_start {
                    if record.paid_at < start {
                        in_range = false;
                    }
                }
                if let Some(end) = date_end {
                    if record.paid_at > end {
                        in_range = false;
                    }
                }

                if in_range {
                    total_processed += record.amount;
                    total_payments += 1;
                    total_refunds += record.refunded_amount;
                }
            }
        }

        Ok(GlobalStats {
            total_processed,
            total_payments,
            total_refunds,
        })
    }

    pub fn update_payment_status(
        e: Env,
        caller: Address,
        order_id: String,
        refunded_amount: i128,
    ) -> Result<(), ContractError> {
        caller.require_auth();

        let mut payment = get_payment(&e, &order_id)?;
        let admin = get_admin(&e)?;

        if caller != payment.merchant_address && caller != admin {
            return Err(ContractError::NotAuthorized);
        }

        if refunded_amount < 0 || refunded_amount > payment.amount {
            return Err(ContractError::InvalidAmount);
        }

        payment.refunded_amount = refunded_amount;
        if refunded_amount == payment.amount {
            payment.status = PaymentStatus::FullyRefunded;
        } else if refunded_amount > 0 {
            payment.status = PaymentStatus::PartiallyRefunded;
        } else {
            payment.status = PaymentStatus::Completed;
        }

        set_payment(&e, &order_id, &payment);

        Ok(())
    }

    pub fn archive_payment_record(e: Env, admin: Address, order_id: String) -> Result<(), ContractError> {
        admin.require_auth();
        let registered_admin = get_admin(&e)?;
        if admin != registered_admin {
            return Err(ContractError::NotAdmin);
        }

        if !has_payment(&e, &order_id) {
            return Err(ContractError::PaymentNotFound);
        }

        remove_payment(&e, &order_id);

        e.events().publish(
            (soroban_sdk::Symbol::new(&e, "payment_archived"), order_id),
            (),
        );

        Ok(())
    }

    pub fn set_payment_cleanup_period(e: Env, admin: Address, period: u64) -> Result<(), ContractError> {
        admin.require_auth();
        let registered_admin = get_admin(&e)?;
        if admin != registered_admin {
            return Err(ContractError::NotAdmin);
        }

        set_cleanup_period(&e, period);
        Ok(())
    }

    pub fn cleanup_expired_payments(e: Env, admin: Address) -> Result<(), ContractError> {
        admin.require_auth();
        let registered_admin = get_admin(&e)?;
        if admin != registered_admin {
            return Err(ContractError::NotAdmin);
        }

        let period = get_cleanup_period(&e);
        let now = e.ledger().timestamp();
        let history = get_global_history(&e);

        for i in 0..history.len() {
            let order_id = history.get(i).unwrap();
            if let Ok(record) = get_payment(&e, &order_id) {
                if record.paid_at + period < now {
                    remove_payment(&e, &order_id);
                }
            }
        }

        Ok(())
    }
}

fn query_history(
    e: &Env,
    history_ids: Vec<String>,
    cursor: Option<String>,
    limit: u32,
    filter: Option<PaymentFilter>,
    sort_field: SortField,
    sort_order: SortOrder,
) -> QueryResult {
    let mut records = Vec::new(e);

    // 1. Fetch and filter records
    for i in 0..history_ids.len() {
        let order_id = history_ids.get(i).unwrap();
        if let Ok(record) = get_payment(e, &order_id) {
            let mut matches = true;

            if let Some(ref f) = filter {
                if let Some(min_amt) = f.amount_min {
                    if record.amount < min_amt {
                        matches = false;
                    }
                }
                if let Some(max_amt) = f.amount_max {
                    if record.amount > max_amt {
                        matches = false;
                    }
                }
                if let Some(ref tok) = f.token {
                    if record.token != *tok {
                        matches = false;
                    }
                }
                match f.status {
                    FilterStatus::Any => {}
                    FilterStatus::Completed => {
                        if record.status != PaymentStatus::Completed {
                            matches = false;
                        }
                    }
                    FilterStatus::PartiallyRefunded => {
                        if record.status != PaymentStatus::PartiallyRefunded {
                            matches = false;
                        }
                    }
                    FilterStatus::FullyRefunded => {
                        if record.status != PaymentStatus::FullyRefunded {
                            matches = false;
                        }
                    }
                }
            }

            if matches {
                records.push_back(record);
            }
        }
    }

    // 2. Sort records using selection sort
    let n = records.len();
    for i in 0..n {
        let mut best_idx = i;
        for j in (i + 1)..n {
            let record_j = records.get(j).unwrap();
            let record_best = records.get(best_idx).unwrap();

            let should_swap = match sort_field {
                SortField::Date => {
                    match sort_order {
                        SortOrder::Ascending => record_j.paid_at < record_best.paid_at,
                        SortOrder::Descending => record_j.paid_at > record_best.paid_at,
                    }
                }
                SortField::Amount => {
                    match sort_order {
                        SortOrder::Ascending => record_j.amount < record_best.amount,
                        SortOrder::Descending => record_j.amount > record_best.amount,
                    }
                }
            };

            if should_swap {
                best_idx = j;
            }
        }
        if best_idx != i {
            let temp_i = records.get(i).unwrap();
            let temp_best = records.get(best_idx).unwrap();
            records.set(i, temp_best);
            records.set(best_idx, temp_i);
        }
    }

    // 3. Paginate
    let mut paginated_records = Vec::new(e);
    let mut start_idx = 0;

    if let Some(cursor_id) = cursor {
        for idx in 0..records.len() {
            if records.get(idx).unwrap().order_id == cursor_id {
                start_idx = idx + 1;
                break;
            }
        }
    }

    let bounded_limit = core::cmp::min(limit, 100);
    let end_idx = core::cmp::min(start_idx + (bounded_limit as u32), records.len());
    for idx in start_idx..end_idx {
        paginated_records.push_back(records.get(idx).unwrap());
    }

    let next_cursor = if end_idx < records.len() {
        Some(records.get(end_idx - 1).unwrap().order_id)
    } else {
        None
    };

    QueryResult {
        records: paginated_records,
        next_cursor,
    }
}
