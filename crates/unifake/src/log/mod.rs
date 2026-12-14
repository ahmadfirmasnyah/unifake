//! Log-line and error generators: HTTP access logs, authentication
//! logs, syslog lines, error messages/codes, and stack traces.
//!
//! Generated lines follow the shapes of widely used formats (nginx
//! combined access log, OpenSSH `sshd` auth log, BSD-style syslog)
//! so parsers and log pipelines can be exercised against realistic
//! input. Everything identifying is fictional: IP addresses come
//! from the RFC 5737 documentation ranges (`192.0.2.0/24`,
//! `198.51.100.0/24`, `203.0.113.0/24`), hostnames and usernames are
//! invented, referers use the reserved `example.com` domain, and
//! stack-trace frames name invented functions in an invented `app`
//! crate.
//!
//! Timestamps are generated from RNG ranges (years 2020..=2030, days
//! capped at 28 so every date is valid) rather than read from a
//! clock: the core is `no_std` and deterministic, so a seed always
//! reproduces the same lines. Log formats are conventionally English
//! regardless of locale, so this module ignores the faker's locale.
//!
//! Provenance: every word list in this file is a curated set of
//! generic terms written for unifake; no real log excerpts, host
//! names, or user agents of specific products are reproduced.

use crate::locale::Locale;
use crate::rng::DeterministicRng;
use crate::util::{digits, lower_letters, pattern, pick, slugify, upper_letters};
use alloc::format;
use alloc::string::String;
use core::fmt::Write as _;

/// Log levels, most to least verbose.
const LEVELS: &[&str] = &["TRACE", "DEBUG", "INFO", "WARN", "ERROR", "FATAL"];

/// Month abbreviations, January first, for log timestamps.
const MONTHS: &[&str] = &[
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// RFC 5737 documentation network prefixes for generated IPs.
const DOC_IP_PREFIXES: &[&str] = &["192.0.2", "198.51.100", "203.0.113"];

/// HTTP methods, weighted toward `GET` by repetition.
const HTTP_METHODS: &[&str] = &["GET", "GET", "GET", "GET", "POST", "PUT", "PATCH", "DELETE"];

/// HTTP status codes, weighted toward success by repetition.
const HTTP_STATUSES: &[u16] = &[
    200, 200, 200, 200, 201, 204, 301, 302, 304, 400, 401, 403, 404, 500, 502, 503,
];

/// URL path segments for generated request paths.
const PATH_SEGMENTS: &[&str] = &[
    "api", "users", "orders", "products", "assets", "static", "images", "docs", "blog", "search",
    "login", "profile", "settings", "reports", "health", "metrics", "v1", "v2",
];

/// Invented user-agent strings (no real product identifiers).
const USER_AGENTS: &[&str] = &[
    "ExampleBrowser/2.0 (X11; Linux x86_64)",
    "ExampleBrowser/2.0 (Windows NT 10.0; Win64; x64)",
    "ExampleMobile/3.1 (Android 14)",
    "ExampleMobile/3.1 (iPhone; CPU OS 17_0)",
    "unifake-client/0.1",
    "curl/8.0.0",
];

/// Username stems for auth and access logs.
const USERNAME_STEMS: &[&str] = &[
    "alice", "bob", "carol", "dave", "erin", "frank", "grace", "heidi", "ivan", "judy", "admin",
    "deploy", "backup", "operator", "guest", "svc-app",
];

/// Hostname stems for auth and syslog lines.
const HOST_STEMS: &[&str] = &[
    "web server",
    "api node",
    "db primary",
    "cache node",
    "worker node",
    "gateway",
    "build runner",
    "mail relay",
];

/// Application names for syslog tags.
const APP_NAMES: &[&str] = &[
    "app",
    "api-server",
    "worker",
    "scheduler",
    "gateway",
    "authd",
];

/// Resources that error messages can fail on.
const ERROR_RESOURCES: &[&str] = &[
    "database connection",
    "cache lookup",
    "upstream service",
    "message queue",
    "file upload",
    "payment gateway",
    "search index",
    "session store",
    "object storage",
    "email relay",
];

/// Actions that error messages can fail to perform.
const ERROR_ACTIONS: &[&str] = &[
    "connect to",
    "read from",
    "write to",
    "authenticate with",
    "synchronize",
    "validate",
    "serialize",
    "resolve",
];

/// Causes appended to composed error messages.
const ERROR_CAUSES: &[&str] = &[
    "connection timed out",
    "connection refused",
    "permission denied",
    "resource not found",
    "invalid response format",
    "quota exceeded",
    "service unavailable",
    "checksum mismatch",
    "deadline exceeded",
    "too many open connections",
];

/// Informational syslog message templates' verbs.
const SYSLOG_ACTIONS: &[&str] = &[
    "request",
    "background job",
    "cache warmup",
    "health check",
    "data sync",
    "scheduled backup",
    "session cleanup",
    "index rebuild",
];

/// Invented module names for stack-trace frames.
const FRAME_MODULES: &[&str] = &[
    "handlers", "services", "storage", "workers", "api", "core", "auth", "billing",
];

/// Invented function names for stack-trace frames.
const FRAME_FUNCTIONS: &[&str] = &[
    "process_request",
    "load_record",
    "validate_input",
    "render_response",
    "sync_batch",
    "parse_payload",
    "open_connection",
    "flush_buffer",
    "apply_update",
    "dispatch_event",
];

/// Log and error generator. Obtain via the `Faker` accessor for
/// this module.
#[derive(Debug)]
pub struct Log<'a> {
    rng: &'a mut DeterministicRng,
    // Log formats are conventionally English; the locale is kept for
    // contract uniformity with the other generator modules.
    #[allow(dead_code)]
    locale: Locale,
}

impl<'a> Log<'a> {
    pub(crate) fn new(rng: &'a mut DeterministicRng, locale: Locale) -> Self {
        Self { rng, locale }
    }

    /// A log level: `TRACE`, `DEBUG`, `INFO`, `WARN`, `ERROR`, or
    /// `FATAL`.
    #[must_use]
    pub fn log_level(&mut self) -> &'static str {
        pick(self.rng, LEVELS)
    }

    /// An nginx-style combined HTTP access-log line, e.g.
    /// `192.0.2.14 - alice42 [14/Dec/2026:08:09:07 +0000] "GET
    /// /api/users HTTP/1.1" 200 1234 "https://example.com/"
    /// "ExampleBrowser/2.0 (X11; Linux x86_64)"`.
    ///
    /// The client IP is always in an RFC 5737 documentation range
    /// and the timestamp is generated (UTC), never read from a clock.
    #[must_use]
    pub fn http_access_log(&mut self) -> String {
        let ip = self.documentation_ip();
        let user = self.username();
        let (year, month, day, hour, minute, second) = self.timestamp_parts();
        let method = pick(self.rng, HTTP_METHODS);
        let path = self.request_path();
        let status = HTTP_STATUSES[self.rng.next_index(HTTP_STATUSES.len())];
        let bytes = if status == 204 || status == 304 {
            0
        } else {
            128 + self.rng.next_below(65_408)
        };
        let referer = if self.rng.next_below(3) == 0 {
            String::from("-")
        } else {
            format!(
                "https://example.com/{}/",
                slugify(pick(self.rng, PATH_SEGMENTS))
            )
        };
        let agent = pick(self.rng, USER_AGENTS);
        format!(
            "{ip} - {user} [{day:02}/{month}/{year}:{hour:02}:{minute:02}:{second:02} +0000] \
             \"{method} {path} HTTP/1.1\" {status} {bytes} \"{referer}\" \"{agent}\""
        )
    }

    /// An OpenSSH-style authentication log line, e.g.
    /// `Dec 14 08:09:07 web-server sshd[1234]: Accepted password for
    /// alice42 from 192.0.2.14 port 51234 ssh2`. Failed attempts use
    /// `Failed password` / `Failed publickey` instead.
    #[must_use]
    pub fn auth_log(&mut self) -> String {
        let (_year, month, day, hour, minute, second) = self.timestamp_parts();
        let host = self.hostname();
        let pid = 1_000 + self.rng.next_below(60_000);
        let outcome = pick(
            self.rng,
            &[
                "Accepted password",
                "Accepted publickey",
                "Failed password",
                "Failed publickey",
            ],
        );
        let user = self.username();
        let ip = self.documentation_ip();
        let port = 10_000 + self.rng.next_below(55_536);
        format!(
            "{month} {day:2} {hour:02}:{minute:02}:{second:02} {host} sshd[{pid}]: \
             {outcome} for {user} from {ip} port {port} ssh2"
        )
    }

    /// A composed error message such as `Failed to connect to
    /// database connection: connection timed out (after 3000 ms)`,
    /// assembled from resource, action, and cause lists.
    #[must_use]
    pub fn error_message(&mut self) -> String {
        let resource = pick(self.rng, ERROR_RESOURCES);
        let cause = pick(self.rng, ERROR_CAUSES);
        let millis = 100 + self.rng.next_below(29_900);
        match self.rng.next_below(4) {
            0 => {
                let action = pick(self.rng, ERROR_ACTIONS);
                format!("Failed to {action} {resource}: {cause} (after {millis} ms)")
            }
            1 => format!("{resource} unavailable: {cause}"),
            2 => format!("Timeout while accessing {resource} after {millis} ms: {cause}"),
            _ => format!("Unexpected failure in {resource}: {cause}"),
        }
    }

    /// A pattern-based error code such as `ERR-KQXZ-4839`.
    #[must_use]
    pub fn error_code(&mut self) -> String {
        format!("ERR-{}", pattern(self.rng, "????-####"))
    }

    /// A fake multi-line stack trace with invented frames, e.g.
    ///
    /// ```text
    /// Error: database connection unavailable: connection refused [ERR-KQXZ-4839]
    ///     at app::handlers::process_request (src/handlers.rs:123:9)
    ///     at app::core::dispatch_event (src/core.rs:45:5)
    ///     at app::main (src/main.rs:12:5)
    /// ```
    ///
    /// Frame function and module names are invented; no real code
    /// is referenced. Lines are separated by `\n` with no trailing
    /// newline.
    #[must_use]
    pub fn stack_trace(&mut self) -> String {
        let message = self.error_message();
        let code = self.error_code();
        let mut trace = format!("Error: {message} [{code}]");
        let frames = 3 + self.rng.next_index(4);
        for _ in 0..frames {
            let module = pick(self.rng, FRAME_MODULES);
            let function = pick(self.rng, FRAME_FUNCTIONS);
            let line = 1 + self.rng.next_below(900);
            let column = 1 + self.rng.next_below(80);
            let _ = write!(
                trace,
                "\n    at app::{module}::{function} (src/{module}.rs:{line}:{column})"
            );
        }
        let main_line = 1 + self.rng.next_below(60);
        let _ = write!(trace, "\n    at app::main (src/main.rs:{main_line}:5)");
        trace
    }

    /// A BSD-style syslog line with priority, e.g.
    /// `<134>Dec 14 08:09:07 web-server app[1234]: request completed
    /// in 42 ms (request AB12CD)`.
    #[must_use]
    pub fn syslog_line(&mut self) -> String {
        // Facility 16 (local0) * 8 + severity 6 (info) = 134; vary
        // the severity across info/notice/warning.
        let priority = 132 + self.rng.next_below(3);
        let (_year, month, day, hour, minute, second) = self.timestamp_parts();
        let host = self.hostname();
        let app = pick(self.rng, APP_NAMES);
        let pid = 1_000 + self.rng.next_below(60_000);
        let action = pick(self.rng, SYSLOG_ACTIONS);
        let millis = 1 + self.rng.next_below(5_000);
        let request_id = format!("{}{}", upper_letters(self.rng, 2), digits(self.rng, 4));
        format!(
            "<{priority}>{month} {day:2} {hour:02}:{minute:02}:{second:02} {host} \
             {app}[{pid}]: {action} completed in {millis} ms (request {request_id})"
        )
    }

    /// An IP address in an RFC 5737 documentation range.
    fn documentation_ip(&mut self) -> String {
        let prefix = pick(self.rng, DOC_IP_PREFIXES);
        let host = 1 + self.rng.next_below(254);
        format!("{prefix}.{host}")
    }

    /// An invented username such as `alice42`.
    fn username(&mut self) -> String {
        if self.rng.next_below(4) == 0 {
            format!("{}{}", lower_letters(self.rng, 6), digits(self.rng, 2))
        } else {
            format!("{}{}", pick(self.rng, USERNAME_STEMS), digits(self.rng, 2))
        }
    }

    /// An invented hostname such as `web-server-03`.
    fn hostname(&mut self) -> String {
        format!(
            "{}-{}",
            slugify(pick(self.rng, HOST_STEMS)),
            digits(self.rng, 2)
        )
    }

    /// A request path such as `/api/users/4839` or `/search?q=report`.
    fn request_path(&mut self) -> String {
        let first = slugify(pick(self.rng, PATH_SEGMENTS));
        match self.rng.next_below(3) {
            0 => format!("/{first}/{}", digits(self.rng, 4)),
            1 => {
                let second = slugify(pick(self.rng, PATH_SEGMENTS));
                format!("/{first}/{second}")
            }
            _ => format!("/{first}?q={}", lower_letters(self.rng, 6)),
        }
    }

    /// Generated timestamp parts: `(year, month_abbr, day, hour,
    /// minute, second)` with year in 2020..=2030 and day in 1..=28
    /// so every generated date is valid.
    fn timestamp_parts(&mut self) -> (u64, &'static str, u64, u64, u64, u64) {
        let year = 2_020 + self.rng.next_below(11);
        let month = MONTHS[self.rng.next_index(MONTHS.len())];
        let day = 1 + self.rng.next_below(28);
        let hour = self.rng.next_below(24);
        let minute = self.rng.next_below(60);
        let second = self.rng.next_below(60);
        (year, month, day, hour, minute, second)
    }
}

#[cfg(test)]
mod tests {
    use super::{Log, DOC_IP_PREFIXES, LEVELS};
    use crate::locale::Locale;
    use crate::rng::DeterministicRng;

    fn has_documentation_ip(line: &str) -> bool {
        DOC_IP_PREFIXES.iter().any(|prefix| line.contains(prefix))
    }

    #[test]
    fn log_levels_are_known() {
        let mut rng = DeterministicRng::from_seed(42);
        let mut log = Log::new(&mut rng, Locale::default());
        for _ in 0..200 {
            assert!(LEVELS.contains(&log.log_level()));
        }
    }

    #[test]
    fn http_access_log_shape() {
        let mut rng = DeterministicRng::from_seed(7);
        let mut log = Log::new(&mut rng, Locale::default());
        for _ in 0..200 {
            let line = log.http_access_log();
            assert!(has_documentation_ip(&line), "non-doc IP: {line}");
            assert!(line.contains(" +0000] \""), "bad timestamp: {line}");
            assert!(line.contains(" HTTP/1.1\" "), "bad request: {line}");
            assert!(line.contains("example.com") || line.contains("\"-\""));
            // Status and byte count are numeric fields after the
            // quoted request.
            let tail = line.rsplit("HTTP/1.1\" ").next().unwrap();
            let mut fields = tail.split_whitespace();
            let status: u16 = fields.next().unwrap().parse().unwrap();
            assert!((100..=599).contains(&status), "bad status: {line}");
            let _bytes: u64 = fields.next().unwrap().parse().unwrap();
        }
    }

    #[test]
    fn auth_log_shape() {
        let mut rng = DeterministicRng::from_seed(9);
        let mut log = Log::new(&mut rng, Locale::default());
        for _ in 0..200 {
            let line = log.auth_log();
            assert!(line.contains(" sshd["), "bad auth log: {line}");
            assert!(
                line.contains("Accepted password")
                    || line.contains("Accepted publickey")
                    || line.contains("Failed password")
                    || line.contains("Failed publickey"),
                "bad outcome: {line}"
            );
            assert!(has_documentation_ip(&line), "non-doc IP: {line}");
            assert!(line.ends_with(" ssh2"), "bad suffix: {line}");
            assert!(line.contains(" port "), "missing port: {line}");
        }
    }

    #[test]
    fn error_message_and_code_shape() {
        let mut rng = DeterministicRng::from_seed(11);
        let mut log = Log::new(&mut rng, Locale::default());
        for _ in 0..200 {
            let message = log.error_message();
            assert!(message.len() > 20, "too short: {message}");
            assert!(message.contains(": "), "not composed: {message}");

            let code = log.error_code();
            assert_eq!(code.len(), 13, "bad code: {code}");
            assert!(code.starts_with("ERR-"), "bad code: {code}");
            assert!(
                code[4..8].chars().all(|c| c.is_ascii_uppercase()),
                "bad code letters: {code}"
            );
            assert_eq!(&code[8..9], "-");
            assert!(
                code[9..].chars().all(|c| c.is_ascii_digit()),
                "bad code digits: {code}"
            );
        }
    }

    #[test]
    fn stack_trace_shape() {
        let mut rng = DeterministicRng::from_seed(13);
        let mut log = Log::new(&mut rng, Locale::default());
        for _ in 0..100 {
            let trace = log.stack_trace();
            let lines: alloc::vec::Vec<&str> = trace.lines().collect();
            // Header + 3..=6 frames + main frame.
            assert!((5..=8).contains(&lines.len()), "bad trace: {trace}");
            assert!(lines[0].starts_with("Error: "), "bad header: {trace}");
            assert!(lines[0].contains("[ERR-"), "missing code: {trace}");
            for frame in &lines[1..] {
                assert!(frame.starts_with("    at app::"), "bad frame: {frame}");
                assert!(frame.contains(" (src/"), "bad frame: {frame}");
                assert!(frame.ends_with(')'), "bad frame: {frame}");
            }
            assert!(
                lines[lines.len() - 1].contains("app::main (src/main.rs:"),
                "missing main frame: {trace}"
            );
            assert!(!trace.ends_with('\n'));
        }
    }

    #[test]
    fn syslog_line_shape() {
        let mut rng = DeterministicRng::from_seed(17);
        let mut log = Log::new(&mut rng, Locale::default());
        for _ in 0..200 {
            let line = log.syslog_line();
            assert!(line.starts_with('<'), "missing priority: {line}");
            let close = line.find('>').unwrap();
            let priority: u64 = line[1..close].parse().unwrap();
            assert!((132..=134).contains(&priority), "bad priority: {line}");
            assert!(line.contains(" completed in "), "bad message: {line}");
            assert!(line.contains(" ms (request "), "bad message: {line}");
            assert!(line.ends_with(')'), "bad suffix: {line}");
        }
    }

    #[test]
    fn same_seed_same_sequence() {
        let mut rng_a = DeterministicRng::from_seed(123);
        let mut rng_b = DeterministicRng::from_seed(123);
        let mut a = Log::new(&mut rng_a, Locale::default());
        let mut b = Log::new(&mut rng_b, Locale::default());
        for _ in 0..50 {
            assert_eq!(a.http_access_log(), b.http_access_log());
            assert_eq!(a.auth_log(), b.auth_log());
            assert_eq!(a.error_message(), b.error_message());
            assert_eq!(a.error_code(), b.error_code());
            assert_eq!(a.stack_trace(), b.stack_trace());
            assert_eq!(a.syslog_line(), b.syslog_line());
            assert_eq!(a.log_level(), b.log_level());
        }
    }
}
