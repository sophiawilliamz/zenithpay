#!/bin/bash
set -e

echo "Deploying FlowEscrow contracts to local network..."

# Create an identity for deployer if it doesn't exist
stellar keys generate --local deployer || true

# Deploy token contract
echo "Deploying Token contract..."
TOKEN_WASM="target/wasm32-unknown-unknown/release/flow_escrow_token.wasm"
TOKEN_CONTRACT_ID=$(stellar contract deploy --wasm "$TOKEN_WASM" --source deployer --network local)
echo "Token Contract ID: $TOKEN_CONTRACT_ID"

# Deploy stream contract
echo "Deploying Stream contract..."
STREAM_WASM="target/wasm32-unknown-unknown/release/flow_escrow_stream.wasm"
STREAM_CONTRACT_ID=$(stellar contract deploy --wasm "$STREAM_WASM" --source deployer --network local)
echo "Stream Contract ID: $STREAM_CONTRACT_ID"

# Export contract IDs
export TOKEN_CONTRACT_ID
export STREAM_CONTRACT_ID
