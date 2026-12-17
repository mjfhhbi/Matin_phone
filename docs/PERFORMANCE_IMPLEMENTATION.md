# Performance and stability implementation notes

These are acceptance targets, not guarantees:
- Saved-pair reconnect p95 <= 3 seconds in foreground.
- SMS event to visible receiver p95 <= 1.5 seconds.
- 30-minute continuous link without crash, ANR, unbounded queue growth or UI freeze.
- 30 reconnect cycles without QR re-pair.
- 5,000-message sync without main-thread database or crypto work.

Preserve the upstream authenticated BLE protocol, QR credential enrollment, MTU-aware fragmentation and request correlation. Never invent a parallel protocol or change frame limits without updating both peers and compatibility tests.

Implementation requirements:
- Keep BLE, database, parsing and cryptography off the main/UI thread.
- Use bounded queues and back-pressure; fail stale commands explicitly rather than growing memory indefinitely.
- Persist the last complete sync snapshot and commit new snapshots transactionally.
- Use callback-driven scan/connect/write/notify, not busy loops.
- Reconnect to a saved peer first; scan only after bounded direct reconnect attempts.
- Use capped exponential retry with jitter and reset the backoff after a stable session.
- Keep local BLE as the offline transport; never silently fall back to public relays.
- Instrument monotonic timestamps for scan, GATT connect, authenticated session, first ping and first SMS render. Never log SMS bodies, phone numbers, contacts, QR secrets or pairing keys.

Background behavior must be tested separately. Android Force Stop and iOS force-quit can prevent normal automatic relaunch; don't claim otherwise.
