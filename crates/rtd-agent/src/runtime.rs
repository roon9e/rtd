//! The command runtime that owns the synchronous client.
//!
//! A dedicated thread owns the connected client and multiplexes inbound frames
//! and outbound commands over one event channel, so no call blocks the receive
//! path. The runtime is filled in by the account and push milestones.
