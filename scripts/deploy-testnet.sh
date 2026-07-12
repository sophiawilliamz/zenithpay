#!/bin/bash
set -e

echo "Deploying FlowEscrow contracts to Testnet..."

# Create deployer key if not present
stellar keys generate --global deployer --network testnet || true
DEPLOYER_ADDRESS=$(stellar keys address deployer)
echo "Deployer Address: $DEPLOYER_ADDRESS"

# Build contracts
./scripts/build.sh

# Deploy token contract
echo "Deploying Token contract..."
TOKEN_WASM="target/wasm32-unknown-unknown/release/flow_escrow_token.wasm"
TOKEN_CONTRACT_ID=$(stellar contract deploy --wasm "$TOKEN_WASM" --source deployer --network testnet)
echo "Token Contract ID: $TOKEN_CONTRACT_ID"

# Deploy stream contract
echo "Deploying Stream contract..."
STREAM_WASM="target/wasm32-unknown-unknown/release/flow_escrow_stream.wasm"
STREAM_CONTRACT_ID=$(stellar contract deploy --wasm "$STREAM_WASM" --source deployer --network testnet)
echo "Stream Contract ID: $STREAM_CONTRACT_ID"

echo "----------------------------------------"
echo "Deployment successful!"
echo "Token Contract ID: $TOKEN_CONTRACT_ID"
echo "Stream Contract ID: $STREAM_CONTRACT_ID"
echo "----------------------------------------"
echo "To initialize the contracts on testnet, run:"
echo "export TOKEN_CONTRACT_ID=$TOKEN_CONTRACT_ID"
echo "export STREAM_CONTRACT_ID=$STREAM_CONTRACT_ID"
echo "export STELLAR_ADMIN_ADDRESS=$DEPLOYER_ADDRESS"
echo "./scripts/init-testnet.sh"
