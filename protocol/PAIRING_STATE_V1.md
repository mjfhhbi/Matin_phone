# MPHN v1 pairing authorization state

Status: platform-independent state-machine contract. This is not a cryptographic implementation and does not authorize any application message by itself.

## Preconditions

- `acceptVerifiedHandshake` may be called only after a reviewed Noise implementation has successfully completed and authenticated the complete handshake.
- `acceptAuthenticatedPeerConfirmation` may be called only for a peer confirmation received inside that authenticated Noise transport session.
- A six-digit SAS must be computed from the full Noise handshake transcript by the selected reviewed implementation/integration. This state machine does not derive, hash, compare, or authenticate it.
- Never connect these methods directly to unauthenticated BLE callbacks or raw GATT writes.

## States

| State | Private application data |
|---|---|
| `DISCONNECTED` | Blocked |
| `HANDSHAKING` | Blocked |
| `AWAITING_CONFIRMATION` | Blocked |
| `AUTHORIZED` | Permitted only inside the same live authenticated Noise session |
| `FAILED` | Blocked |

## Transition contract

1. A new BLE connection enters `HANDSHAKING`.
2. Only a verified Noise XX result with exactly six decimal SAS digits may enter `AWAITING_CONFIRMATION`.
3. Local user confirmation and authenticated peer confirmation may arrive in either order.
4. Only when both confirmations match the locally displayed SAS does the state become `AUTHORIZED`.
5. Any mismatch or explicit abort enters `FAILED`, clears the displayed SAS and blocks private data.
6. Disconnect clears all confirmation state and returns to `DISCONNECTED`. A reconnect must create a new Noise session and repeat the process.
7. Events in invalid states or invalid order are rejected.

## Required invariants

- The default state is disconnected and private-data access is false.
- One confirmation alone never authorizes private data.
- Invalid SAS, mismatched SAS, abort, and disconnect never leave the state authorized.
- A prior session's confirmation cannot authorize a later connection.
- No pairing record is persisted by this state machine.
- Authorization does not survive disconnect and must be bound to the exact live Noise transport instance.

## Implementation boundary

Kotlin and Swift implementations are intentionally limited to deterministic authorization-state transitions. They do not perform cryptography, peer storage, BLE transport, SMS/call access, or key management. Until a reviewed Noise adapter is selected and integrated, the app must keep private-data features disabled.
