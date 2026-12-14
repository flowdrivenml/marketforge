//! Concrete declarations for Workshop tooling. Select families independently.
pub use marketforge_sdk_development::Declaration;

#[cfg(feature = "numerical")]
mod numerical;
#[cfg(feature = "numerical")]
pub use numerical::{decimal, fixed, ticks};

#[cfg(feature = "http")]
mod http;
#[cfg(feature = "http")]
pub use http::http;

#[cfg(feature = "websocket")]
mod websocket;
#[cfg(feature = "websocket")]
pub use websocket::websocket;

#[cfg(feature = "exchanges")]
mod exchanges;
#[cfg(feature = "exchanges")]
pub use exchanges::feed;

#[cfg(feature = "books")]
pub mod books;
