//! Constants aligned with Python `check_site_blocking.py`.

pub const DEFAULT_URL: &str = "https://harrix.dev/";
pub const CONTROL_HOST: &str = "example.com";
pub const HTTPS_PORT: u16 = 443;
pub const HTTP_PORT: u16 = 80;
pub const DNS_PORT: u16 = 53;
pub const DNS_TIMEOUT_MS: u64 = 2000;
pub const DOH_TIMEOUT_MS: u64 = 4000;
pub const TCP_TIMEOUT_MS: u64 = 3500;
pub const HTTP_TIMEOUT_MS: u64 = 4000;
pub const HTTP_READ_LIMIT: usize = 8192;
pub const HTTP_CHUNK: usize = 2048;
pub const STATUS_OK: u16 = 200;
pub const STATUS_REDIRECT: u16 = 400;
pub const CF_ORIGIN_MIN: u16 = 520;
pub const CF_ORIGIN_MAX: u16 = 526;
pub const CF_FETCH_TIMEOUT_MS: u64 = 4000;
pub const CF_READ_LIMIT: usize = 65536;
pub const TRACE_HOPS: u32 = 8;
pub const TRACE_WAIT_MS: u32 = 400;
pub const TRACE_TIMEOUT_SECS: u64 = 20;
pub const MAX_PROBE_IPS: usize = 4;
pub const HEADER_LEN: usize = 12;
pub const QTYPE_A: u16 = 1;
pub const QTYPE_NS: u16 = 2;
pub const QTYPE_AAAA: u16 = 28;
pub const RCODE_MASK: u16 = 0xF;
pub const POINTER_MASK: u8 = 0xC0;
pub const LABEL_LENGTH_MASK: u8 = 0x3F;
pub const MAX_NAME_DEPTH: usize = 10;
pub const MAX_HOST_LENGTH: usize = 253;
pub const IPV4_LEN: usize = 4;
pub const IPV6_LEN: usize = 16;
pub const IPV4_DOTS: usize = 3;
pub const IPV6_MIN_COLONS: usize = 2;
pub const HOP_PAST_ROUTER: u32 = 2;
pub const SYSTEM_RESOLVER: &str = "System";
pub const DOH_RESOLVER: &str = "dns.google DoH";
pub const PUBLIC_RESOLVERS: &[&str] = &["8.8.8.8", "1.1.1.1", "9.9.9.9"];
pub const DECOY_SNI: &str = "example.com";
pub const USER_AGENT: &str = "harrix-swiss-knife";

pub const TLS_BREAKS: &[&str] = &["timeout", "reset", "protocol"];
pub const CF_POLICY: &[&str] = &["1003", "1006", "1007", "1008", "1010", "1015", "1020"];
pub const CF_ORIGIN: &[&str] = &["520", "521", "522", "523", "524", "525", "526"];
pub const RCODES: &[&str] = &[
    "NOERROR", "FORMERR", "SERVFAIL", "NXDOMAIN", "NOTIMP", "REFUSED",
];

pub const BLOCK_PAGE_MARKERS: &[&str] = &[
    "роскомнадзор",
    "доступ ограничен",
    "сайт заблокирован",
];

pub const FALLBACK_CF_CIDRS: &[&str] = &[
    "173.245.48.0/20",
    "103.21.244.0/22",
    "103.22.200.0/22",
    "103.31.4.0/22",
    "141.101.64.0/18",
    "108.162.192.0/18",
    "190.93.240.0/20",
    "188.114.96.0/20",
    "197.234.240.0/22",
    "198.41.128.0/17",
    "162.158.0.0/15",
    "104.16.0.0/13",
    "104.24.0.0/14",
    "172.64.0.0/13",
    "131.0.72.0/22",
    "2400:cb00::/32",
    "2606:4700::/32",
    "2803:f800::/32",
    "2405:b500::/32",
    "2405:8100::/32",
    "2a06:98c0::/29",
    "2c0f:f248::/32",
];

#[cfg(windows)]
pub mod win {
    pub const RESET: i32 = 10054;
    pub const REFUSED: i32 = 10061;
    pub const UNREACHABLE: &[i32] = &[10049, 10050, 10051, 10065];
    pub const TIMEOUT: i32 = 10060;
    pub const NOT_FOUND: i32 = 11001;
}
