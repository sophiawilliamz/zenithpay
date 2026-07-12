# FlowEscrow Stream Contract API Reference

This document provides a comprehensive API reference for the FlowEscrow Stream smart contract.

## Data Structures

### `StreamStatus`
Represents the current state of a stream.
```rust
pub enum StreamStatus {
    Active = 0,
    Paused = 1,
    Cancelled = 2,
    Exhausted = 3,
}
```

### `Stream`
Represents a created stream's state.
```rust
pub struct Stream {
    pub id: u64,
    pub employer: Address,
    pub employee: Address,
    pub token: Address,
    pub deposit: i128,
    pub rate_per_second: i128,
    pub stop_time: u64,
    pub withdrawn: i128,
    pub accrued_before_last_update: i128,
    pub last_update_time: u64,
    pub status: StreamStatus,
}
```

### `CreateStreamParams`
Parameters for batch stream creation.
```rust
pub struct CreateStreamParams {
    pub employee: Address,
    pub token: Address,
    pub deposit: i128,
    pub rate_per_second: i128,
    pub stop_time: u64,
}
```

---

## Functions

### `initialize`
Initializes the contract by setting the contract admin. Can only be called once.

- **Caller**: Admin
- **Parameters**:
  - `admin`: `Address` — The address of the contract administrator.
- **Returns**: `()`
- **Panics**:
  - If the contract has already been initialized.

---

### `create_stream`
Creates a salary stream and transfers the `deposit` amount of tokens from the employer's account to the contract escrow.

- **Caller**: Employer (`employer` must authorize)
- **Parameters**:
  - `employer`: `Address` — The funding employer.
  - `employee`: `Address` — The receiving employee.
  - `token`: `Address` — The contract address of the SEP-41 token used for the stream.
  - `deposit`: `i128` — Total tokens deposited. Must be positive.
  - `rate_per_second`: `i128` — Tokens accrued per second. Must be positive.
  - `stop_time`: `u64` — The UNIX timestamp when accrual stops. Use `0` for no hard stop time.
- **Returns**: `u64` — The generated unique `stream_id`.
- **Panics**:
  - If `deposit` or `rate_per_second` is less than or equal to `0`.
  - If `employer == employee`.
  - If `stop_time > 0` and is in the past.

---

### `create_streams_batch`
Creates multiple streams atomically. If any stream creation fails, the entire transaction reverts, saving on transaction fees.

- **Caller**: Employer (`employer` must authorize)
- **Parameters**:
  - `employer`: `Address` — The funding employer.
  - `params`: `Vec<CreateStreamParams>` — A vector containing the stream configurations.
- **Returns**: `Vec<u64>` — A vector containing the IDs of all created streams.
- **Panics**:
  - If any stream config has non-positive `deposit` or `rate_per_second`.
  - If `employer == employee` in any config.
  - If `stop_time` is in the past.

---

### `withdraw`
Withdraws all accrued, claimable earnings for the caller from the specified stream.

- **Caller**: Employee (`employee` must authorize)
- **Parameters**:
  - `employee`: `Address` — The employee receiving the tokens.
  - `stream_id`: `u64` — The ID of the stream.
- **Returns**: `()`
- **Panics**:
  - If the stream is not found.
  - If the caller `employee` does not match the stream's designated employee.
  - If there are zero claimable tokens available.

---

### `top_up`
Adds more tokens to a stream's remaining balance, extending the duration of the stream.

- **Caller**: Employer (`employer` must authorize)
- **Parameters**:
  - `employer`: `Address` — The funding employer.
  - `stream_id`: `u64` — The ID of the stream.
  - `amount`: `i128` — The number of tokens to add. Must be positive.
- **Returns**: `()`
- **Panics**:
  - If the stream is not found.
  - If the caller `employer` does not match the stream's designated employer.
  - If the stream status is `Cancelled`.
  - If `amount` is less than or equal to `0`.

---

### `pause_stream`
Pauses token accrual for the stream. While paused, the elapsed time does not increase the claimable balance.

- **Caller**: Employer (`employer` must authorize)
- **Parameters**:
  - `employer`: `Address` — The funding employer.
  - `stream_id`: `u64` — The ID of the stream.
- **Returns**: `()`
- **Panics**:
  - If the stream is not found.
  - If the caller `employer` does not match the stream's designated employer.
  - If the stream status is not `Active`.

---

### `resume_stream`
Resumes token accrual for a paused stream from the current ledger time.

- **Caller**: Employer (`employer` must authorize)
- **Parameters**:
  - `employer`: `Address` — The funding employer.
  - `stream_id`: `u64` — The ID of the stream.
- **Returns**: `()`
- **Panics**:
  - If the stream is not found.
  - If the caller `employer` does not match the stream's designated employer.
  - If the stream status is not `Paused`.

---

### `cancel_stream`
Cancels the stream immediately. It calculates the employee's earned share up to the current time, transfers that earned portion to the employee, and refunds any remaining unused funds back to the employer.

- **Caller**: Employer (`employer` must authorize)
- **Parameters**:
  - `employer`: `Address` — The funding employer.
  - `stream_id`: `u64` — The ID of the stream.
- **Returns**: `()`
- **Panics**:
  - If the stream is not found.
  - If the caller `employer` does not match the stream's designated employer.
  - If the stream is already `Cancelled` or `Exhausted`.

---

### `get_stream`
Returns the complete state of a stream.

- **Caller**: Anyone (Read-only)
- **Parameters**:
  - `stream_id`: `u64` — The ID of the stream.
- **Returns**: `Stream`
- **Panics**:
  - If the stream is not found.

---

### `claimable`
Calculates and returns the amount of tokens that can be withdrawn right now.

- **Caller**: Anyone (Read-only)
- **Parameters**:
  - `stream_id`: `u64` — The ID of the stream.
- **Returns**: `i128` — The withdrawable balance.
- **Panics**:
  - If the stream is not found.

---

### `stream_count`
Returns the total number of streams ever created.

- **Caller**: Anyone (Read-only)
- **Parameters**: None
- **Returns**: `u64`
