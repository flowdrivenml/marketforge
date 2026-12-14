//! Capability contracts for statically composed MarketForge components.
//!
//! Concrete implementations choose their own representations and runtimes.
pub mod admission;
pub mod causal;
pub mod depth;
pub mod execution;
pub mod heartbeat;
pub mod http;
pub mod numerical;
pub mod observability;
pub mod ordering;
pub mod subscription;
pub mod websocket;

/// What a failed transport operation can establish about its outgoing payload.
///
/// A dropped operation cannot return an error. Once polled, treat cancellation
/// as uncertain unless the implementation can prove the payload was never sent.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Transmission {
    /// No part of this application payload could have reached the peer.
    NotSent,
    /// Some or all bytes may have reached the peer. Never replay automatically.
    Uncertain,
}
