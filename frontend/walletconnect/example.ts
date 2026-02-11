/**
 * WalletConnect escrow interaction example.
 * Per docs/developer-guide.md and docs/escrow-lifecycle.md Step 1.
 *
 * Flow:
 * 1. Connect participant's XRPL wallet via WalletConnect
 * 2. Request EscrowCreate params from engine
 * 3. Construct and sign EscrowCreate transaction
 * 4. Submit signed tx to XRPL
 */

// EscrowCreate params shape (matches backend EscrowCreateParams)
interface EscrowCreateParams {
  amount: string;
  destination: string;
  condition: string;
  cancel_after: number;
  finish_after?: number;
}

// Placeholder: fetch params from engine API
async function fetchEscrowCreateParams(
  engineUrl: string,
  amount: string,
  cancelAfter: number,
  finishAfter?: number
): Promise<EscrowCreateParams> {
  const res = await fetch(`${engineUrl}/api/escrow/params`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({
      amount,
      cancel_after: cancelAfter,
      finish_after: finishAfter,
    }),
  });
  if (!res.ok) throw new Error(`Engine API error: ${res.status}`);
  return res.json();
}

// Placeholder: build XRPL EscrowCreate transaction
// In production use xrpl.js or similar
function buildEscrowCreateTx(params: EscrowCreateParams, account: string): object {
  return {
    TransactionType: "EscrowCreate",
    Account: account,
    Amount: params.amount,
    Destination: params.destination,
    Condition: params.condition,
    CancelAfter: params.cancel_after,
    ...(params.finish_after && { FinishAfter: params.finish_after }),
  };
}

// Placeholder: sign via WalletConnect / Xumm / wallet SDK
async function signAndSubmit(
  tx: object,
  signer: { sign: (tx: object) => Promise<string> }
): Promise<string> {
  const signed = await signer.sign(tx);
  // Submit signed blob to XRPL (rippled / cluster)
  // Return tx hash on success
  return `tx_hash_placeholder_${Date.now()}`;
}

/**
 * End-to-end: participant creates escrow
 */
export async function createEscrow(
  engineUrl: string,
  participantAccount: string,
  amount: string,
  cancelAfter: number,
  finishAfter?: number,
  signer?: { sign: (tx: object) => Promise<string> }
): Promise<string> {
  const params = await fetchEscrowCreateParams(
    engineUrl,
    amount,
    cancelAfter,
    finishAfter
  );
  const tx = buildEscrowCreateTx(params, participantAccount);
  if (!signer) throw new Error("Signer required");
  const txHash = await signAndSubmit(tx, signer);
  return txHash;
}
