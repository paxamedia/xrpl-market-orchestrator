#!/usr/bin/env bash
# devnet-setup.sh — Local XRPL devnet setup for development and testing.
# Per docs/developer-guide.md.

set -e

echo "xrpl-market-orchestrator: devnet setup"

# Check for Docker (typical way to run rippled devnet)
if command -v docker &>/dev/null; then
  echo "Docker found. To run XRPL devnet:"
  echo "  docker run -d -p 6005:6005 -p 6006:6006 xrpllab/validator:latest"
  echo ""
  echo "Or use public testnet (no local setup):"
  echo "  export XRPL_WS_URL=wss://s.altnet.rippletest.net:51233"
  exit 0
fi

# No Docker: use public testnet
echo "Docker not found. Use public XRPL testnet:"
echo ""
echo "  export XRPL_WS_URL=wss://s.altnet.rippletest.net:51233"
echo "  export XRPL_PLATFORM_POOL_ADDRESS=<your-testnet-address>"
echo "  export XRPL_RELAYER_SEED=<your-testnet-secret>"
echo ""
echo "Generate testnet credentials at: https://faucet.altnet.rippletest.net/"
