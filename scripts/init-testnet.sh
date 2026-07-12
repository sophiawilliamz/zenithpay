#!/bin/bash
set -e

if [ -z "$TOKEN_CONTRACT_ID" ] || [ -z "$STREAM_CONTRACT_ID" ] || [ -z "$STELLAR_ADMIN_ADDRESS" ]; then
    echo "Error: Missing required environment variables."
    echo "Make sure TOKEN_CONTRACT_ID, STREAM_CONTRACT_ID, and STELLAR_ADMIN_ADDRESS are set."
    exit 1
fi

echo "Initializing contracts on Testnet..."
echo "Token Contract: $TOKEN_CONTRACT_ID"
echo "Stream Contract: $STREAM_CONTRACT_ID"
echo "Admin Address: $STELLAR_ADMIN_ADDRESS"

# Initialize Token contract
echo "Initializing Token Contract..."
stellar contract invoke \
    --id "$TOKEN_CONTRACT_ID" \
    --source deployer \
    --network testnet \
    -- \
    initialize \
    --admin "$STELLAR_ADMIN_ADDRESS" \
    --decimals 7 \
    --name "FlowEscrow USD" \
    --symbol "FEUSD"

# Initialize Stream contract
echo "Initializing Stream Contract..."
stellar contract invoke \
    --id "$STREAM_CONTRACT_ID" \
    --source deployer \
    --network testnet \
    -- \
    initialize \
    --admin "$STELLAR_ADMIN_ADDRESS"

echo "Initialization successful!"
