//! Git data: branch names, commit SHAs, commit messages, tags, and
//! repository names.
//!
//! Commit messages follow the Conventional Commits style
//! (`feat(api): add user session handling`). SHAs are random hex,
//! not hashes of any real object.

use crate::locale::Locale;
use crate::rng::DeterministicRng;
use crate::util::{digits, pick, slugify};
use alloc::format;
use alloc::string::String;

/// Branch prefixes other than `feature`, which is weighted heavier
/// in [`Git::branch_name`].
const BRANCH_PREFIXES: &[&str] = &[
    "fix",
    "hotfix",
    "chore",
    "docs",
    "refactor",
    "test",
    "release",
    "bugfix",
    "experiment",
];

/// Verbs used in branch slugs.
const BRANCH_VERBS: &[&str] = &[
    "add",
    "fix",
    "update",
    "remove",
    "improve",
    "refactor",
    "implement",
    "support",
    "enable",
    "disable",
    "optimize",
    "simplify",
    "migrate",
    "replace",
    "extract",
    "introduce",
    "handle",
    "validate",
    "cache",
    "retry",
    "log",
    "document",
    "test",
    "configure",
];

/// Noun slugs used in branch names.
const BRANCH_NOUNS: &[&str] = &[
    "user-auth",
    "session-cache",
    "api-client",
    "database-schema",
    "search-index",
    "file-upload",
    "email-queue",
    "payment-flow",
    "report-export",
    "config-loader",
    "log-rotation",
    "rate-limiter",
    "token-refresh",
    "password-reset",
    "profile-page",
    "admin-panel",
    "billing-sync",
    "data-import",
    "webhook-handler",
    "notification-service",
    "image-resizer",
    "audit-trail",
    "feature-flag",
    "metrics-dashboard",
    "backup-job",
    "access-control",
    "order-history",
    "inventory-sync",
    "comment-thread",
    "media-library",
    "checkout-flow",
    "health-check",
];

/// Conventional Commits types.
const COMMIT_TYPES: &[&str] = &[
    "feat", "fix", "docs", "style", "refactor", "perf", "test", "build", "ci", "chore", "revert",
];

/// Conventional Commits scopes.
const COMMIT_SCOPES: &[&str] = &[
    "api", "auth", "ui", "db", "cache", "config", "docs", "core", "deps", "parser", "worker",
    "billing", "search", "cli", "storage", "metrics",
];

/// Verbs that start a commit-message description.
const COMMIT_VERBS: &[&str] = &[
    "add",
    "fix",
    "update",
    "remove",
    "improve",
    "refactor",
    "implement",
    "support",
    "enable",
    "optimize",
    "simplify",
    "migrate",
    "replace",
    "introduce",
    "handle",
    "validate",
];

/// Objects that complete a commit-message description.
const COMMIT_OBJECTS: &[&str] = &[
    "user session handling",
    "cache invalidation",
    "search result ranking",
    "file upload validation",
    "email delivery retries",
    "payment reconciliation",
    "report export formatting",
    "configuration loading",
    "log rotation",
    "rate limiting",
    "token refresh flow",
    "password reset emails",
    "profile page loading",
    "billing synchronization",
    "data import checks",
    "webhook delivery",
    "notification preferences",
    "image resizing",
    "audit trail entries",
    "feature flag evaluation",
    "metrics aggregation",
    "backup scheduling",
    "access control checks",
    "checkout flow",
];

/// Adjectives used to build repository names.
const REPO_ADJECTIVES: &[&str] = &[
    "agile", "amber", "atomic", "bold", "brave", "bright", "cosmic", "crimson", "crystal",
    "curious", "digital", "eager", "electric", "golden", "happy", "hidden", "lunar", "mellow",
    "noble", "playful", "rapid", "silent", "solar", "velvet",
];

/// Nouns used to build repository names.
const REPO_NOUNS: &[&str] = &[
    "anchor", "atlas", "beacon", "breeze", "canyon", "cedar", "comet", "compass", "delta", "ember",
    "falcon", "fjord", "glacier", "harbor", "island", "juniper", "lagoon", "lantern", "maple",
    "meadow", "mosaic", "oasis", "onyx", "quartz",
];

/// Indonesian-flavoured words for `id_ID` repository names.
const ID_WORDS: &[&str] = &[
    "angin", "bintang", "bulan", "cahaya", "danau", "embun", "gunung", "melati", "ombak",
    "pelangi", "senja", "sungai",
];

/// Lowercase hexadecimal digits, for commit SHAs.
const HEX_DIGITS: &[u8] = b"0123456789abcdef";

/// Git generator. Obtain via the `Faker` accessor for this module.
#[derive(Debug)]
pub struct Git<'a> {
    rng: &'a mut DeterministicRng,
    locale: Locale,
}

impl<'a> Git<'a> {
    pub(crate) fn new(rng: &'a mut DeterministicRng, locale: Locale) -> Self {
        Self { rng, locale }
    }

    /// A branch name in `feature/slug` shape, such as
    /// `feature/add-user-auth` or `fix/4821-cache-session-cache`.
    /// `feature` is the most common prefix; a ticket number appears
    /// sometimes.
    #[must_use]
    pub fn branch_name(&mut self) -> String {
        let prefix = if self.rng.next_below(10) < 4 {
            "feature"
        } else {
            pick(self.rng, BRANCH_PREFIXES)
        };
        let verb = pick(self.rng, BRANCH_VERBS);
        let noun = pick(self.rng, BRANCH_NOUNS);
        let mut slug = if self.rng.next_below(3) == 0 {
            format!("{}-{verb}-{noun}", digits(self.rng, 4))
        } else {
            format!("{verb}-{noun}")
        };
        if self.rng.next_below(4) == 0 {
            let extra = pick(self.rng, BRANCH_NOUNS);
            slug = format!("{slug}-{extra}");
        }
        format!("{prefix}/{}", slugify(&slug))
    }

    /// A commit SHA: 40 lowercase hexadecimal characters. Random
    /// hex, not the hash of any real object.
    #[must_use]
    pub fn commit_sha(&mut self) -> String {
        let mut sha = String::with_capacity(40);
        for _ in 0..40 {
            let index = usize::try_from(self.rng.next_below(16)).unwrap_or(0);
            sha.push(char::from(HEX_DIGITS[index]));
        }
        sha
    }

    /// A Conventional Commits message such as
    /// `feat(api): add user session handling`. The scope is
    /// sometimes omitted and a breaking-change `!` appears rarely.
    #[must_use]
    pub fn commit_message(&mut self) -> String {
        let kind = pick(self.rng, COMMIT_TYPES);
        let verb = pick(self.rng, COMMIT_VERBS);
        let object = pick(self.rng, COMMIT_OBJECTS);
        let breaking = if self.rng.next_below(10) == 0 {
            "!"
        } else {
            ""
        };
        if self.rng.next_below(4) == 0 {
            format!("{kind}{breaking}: {verb} {object}")
        } else {
            let scope = pick(self.rng, COMMIT_SCOPES);
            format!("{kind}({scope}){breaking}: {verb} {object}")
        }
    }

    /// A version tag in `vX.Y.Z` shape, such as `v1.4.2`.
    #[must_use]
    pub fn tag_name(&mut self) -> String {
        let major = self.rng.next_below(10);
        let minor = self.rng.next_below(21);
        let patch = self.rng.next_below(31);
        format!("v{major}.{minor}.{patch}")
    }

    /// A repository name as a two- or three-word slug, such as
    /// `swift-falcon` or `cosmic-quartz-harbor`. For `id_ID`,
    /// Indonesian words appear often.
    #[must_use]
    pub fn repository_name(&mut self) -> String {
        let first = if self.locale.code() == "id_ID" && self.rng.next_below(2) == 0 {
            pick(self.rng, ID_WORDS)
        } else {
            pick(self.rng, REPO_ADJECTIVES)
        };
        let second = pick(self.rng, REPO_NOUNS);
        if self.rng.next_below(4) == 0 {
            let third = pick(self.rng, REPO_NOUNS);
            slugify(&format!("{first} {second} {third}"))
        } else {
            slugify(&format!("{first} {second}"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Git, COMMIT_TYPES};
    use crate::locale::Locale;
    use crate::rng::DeterministicRng;

    #[test]
    fn branch_name_shape() {
        let mut rng = DeterministicRng::from_seed(42);
        let mut git = Git::new(&mut rng, Locale::default());
        let mut saw_feature = false;
        for _ in 0..500 {
            let branch = git.branch_name();
            let (prefix, slug) = branch.split_once('/').unwrap();
            assert!(!prefix.is_empty(), "bad branch: {branch}");
            assert!(
                !slug.is_empty()
                    && slug
                        .chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'),
                "bad branch slug: {branch}"
            );
            saw_feature |= prefix == "feature";
        }
        assert!(saw_feature, "no feature branch in 500 draws");
    }

    #[test]
    fn commit_sha_is_40_lowercase_hex() {
        let mut rng = DeterministicRng::from_seed(7);
        let mut git = Git::new(&mut rng, Locale::default());
        for _ in 0..500 {
            let sha = git.commit_sha();
            assert_eq!(sha.len(), 40, "bad sha: {sha}");
            assert!(
                sha.chars()
                    .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c)),
                "bad sha charset: {sha}"
            );
        }
    }

    #[test]
    fn commit_message_is_conventional() {
        let mut rng = DeterministicRng::from_seed(9);
        let mut git = Git::new(&mut rng, Locale::default());
        for _ in 0..500 {
            let message = git.commit_message();
            let (header, description) = message.split_once(": ").unwrap();
            assert!(!description.is_empty(), "bad message: {message}");
            let kind = header.split(['(', '!']).next().unwrap_or_default();
            assert!(
                COMMIT_TYPES.contains(&kind),
                "bad commit type in: {message}"
            );
        }
        assert_eq!(COMMIT_TYPES.len(), 11);
    }

    #[test]
    fn tag_and_repository_shapes() {
        let mut rng = DeterministicRng::from_seed(11);
        let mut git = Git::new(&mut rng, Locale::default());
        for _ in 0..500 {
            let tag = git.tag_name();
            assert!(tag.starts_with('v'), "bad tag: {tag}");
            assert_eq!(tag[1..].split('.').count(), 3, "bad tag: {tag}");
            for part in tag[1..].split('.') {
                assert!(part.parse::<u32>().is_ok(), "bad tag part: {tag}");
            }
            let repo = git.repository_name();
            assert!(
                repo.matches('-').count() >= 1
                    && repo.chars().all(|c| c.is_ascii_lowercase() || c == '-'),
                "bad repository name: {repo}"
            );
        }
    }

    #[test]
    fn same_seed_same_sequence() {
        let mut rng_a = DeterministicRng::from_seed(123);
        let mut rng_b = DeterministicRng::from_seed(123);
        let mut a = Git::new(&mut rng_a, Locale::default());
        let mut b = Git::new(&mut rng_b, Locale::default());
        for _ in 0..50 {
            assert_eq!(a.branch_name(), b.branch_name());
            assert_eq!(a.commit_sha(), b.commit_sha());
            assert_eq!(a.commit_message(), b.commit_message());
            assert_eq!(a.tag_name(), b.tag_name());
            assert_eq!(a.repository_name(), b.repository_name());
        }
    }
}
