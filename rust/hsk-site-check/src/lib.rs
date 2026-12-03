//! Site blocking check library (desktop OnCheckSiteBlocking factual report).

pub mod classify;
pub mod cloudflare;
pub mod collect;
pub mod connect;
pub mod constants;
pub mod dns;
pub mod hosts;
pub mod report;
pub mod target;
pub mod traceroute;
pub mod types;

pub use collect::analyze;
pub use constants::DEFAULT_URL;
pub use target::parse_target;
pub use types::{BlockingFacts, ConnectProbe, DnsLookup, Report, Target, TraceHop, Verdict};
