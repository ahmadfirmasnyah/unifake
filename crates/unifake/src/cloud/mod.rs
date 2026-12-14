//! Cloud data: providers, regions, instances, buckets, deployments.
//!
//! Provider and image-owner names are invented, and region and
//! instance-type values follow generic shapes, so generated fixtures
//! never claim to describe a real cloud account or resource.

use crate::locale::Locale;
use crate::rng::DeterministicRng;
use crate::util::{digits, lower_letters, pick, slugify};
use alloc::format;
use alloc::string::String;

/// Invented cloud provider names.
const PROVIDERS: &[&str] = &[
    "NimbusWorks",
    "Stratocore Cloud",
    "Vapora Cloud",
    "Cumulo Systems",
    "Altivault",
    "Zephyra Cloud",
    "OrbitNest",
    "Skyforge Cloud",
    "Aeralis Cloud",
    "Nebularis",
    "Cirrora Cloud",
    "Stratonest",
    "Altora Cloud",
    "Vireo Cloud",
    "Cumularis",
    "SkyNest Systems",
    "Orbitra Cloud",
    "Aervault",
    "NimbusNest",
    "Stratovault",
];

/// Two-letter geographic region prefixes.
const REGION_PREFIXES: &[&str] = &["us", "eu", "ap", "sa", "af", "me", "oc", "ca"];

/// Direction words used inside region names.
const REGION_DIRECTIONS: &[&str] = &[
    "central",
    "north",
    "south",
    "east",
    "west",
    "northeast",
    "southeast",
    "northwest",
    "southwest",
];

/// Invented instance-family codes.
const INSTANCE_FAMILIES: &[&str] = &[
    "gx", "cx", "mx", "rx", "tx", "nx", "vx", "ax", "px", "sx", "zx", "kx",
];

/// Instance size suffixes, smallest to largest.
const INSTANCE_SIZES: &[&str] = &[
    "nano", "micro", "small", "medium", "large", "xlarge", "2xlarge", "4xlarge", "8xlarge",
    "16xlarge", "metal",
];

/// Adjectives used to build bucket, resource, and namespace names.
const ADJECTIVES: &[&str] = &[
    "amber", "bold", "brave", "bright", "calm", "clever", "cosmic", "crimson", "curious", "daring",
    "eager", "electric", "fancy", "gentle", "golden", "happy", "hidden", "honest", "jolly", "kind",
    "lively", "lucky", "mellow", "mighty",
];

/// Nouns used to build bucket, resource, and namespace names.
const NOUNS: &[&str] = &[
    "anchor", "arrow", "atlas", "badger", "beacon", "birch", "breeze", "cactus", "canyon", "cedar",
    "comet", "compass", "coral", "coyote", "crane", "delta", "desert", "ember", "falcon", "fern",
    "fjord", "flame", "forest", "garnet", "glacier",
];

/// Indonesian-flavoured words for `id_ID` bucket names.
const ID_WORDS: &[&str] = &[
    "angin", "bintang", "bulan", "cahaya", "danau", "embun", "gunung", "melati", "ombak",
    "pelangi", "senja", "sungai",
];

/// Deployment environment names.
const ENVIRONMENTS: &[&str] = &[
    "dev",
    "development",
    "staging",
    "stage",
    "qa",
    "uat",
    "preprod",
    "prod",
    "production",
    "sandbox",
    "demo",
    "test",
    "integration",
    "canary",
    "preview",
    "perf",
];

/// Invented container-image owner names (slugs).
const IMAGE_OWNERS: &[&str] = &[
    "zylith", "kavora", "trunex", "velmo", "ondrix", "paxion", "ruvanto", "selkora", "mavendra",
    "quorix", "hexalume", "bravon", "tavira", "nolume", "kestara", "vantor",
];

/// Container-image repository names (slugs).
const IMAGE_NAMES: &[&str] = &[
    "api-server",
    "web-app",
    "worker",
    "scheduler",
    "gateway",
    "auth-service",
    "billing-api",
    "search-indexer",
    "cache-proxy",
    "queue-runner",
    "data-pipeline",
    "report-builder",
    "notification-service",
    "image-resizer",
    "file-storage",
    "metrics-agent",
    "log-collector",
    "config-service",
    "user-service",
    "order-api",
    "payment-worker",
    "email-sender",
    "backup-agent",
    "health-checker",
];

/// Cloud generator. Obtain via the `Faker` accessor for this module.
#[derive(Debug)]
pub struct Cloud<'a> {
    rng: &'a mut DeterministicRng,
    locale: Locale,
}

impl<'a> Cloud<'a> {
    pub(crate) fn new(rng: &'a mut DeterministicRng, locale: Locale) -> Self {
        Self { rng, locale }
    }

    /// An invented cloud provider name such as `NimbusWorks`.
    #[must_use]
    pub fn provider(&mut self) -> &'static str {
        pick(self.rng, PROVIDERS)
    }

    /// A region name in `xx-xxxx-1` shape, such as `eu-central-2`.
    #[must_use]
    pub fn region(&mut self) -> String {
        let prefix = pick(self.rng, REGION_PREFIXES);
        let direction = pick(self.rng, REGION_DIRECTIONS);
        let number = 1 + self.rng.next_below(3);
        format!("{prefix}-{direction}-{number}")
    }

    /// An instance type such as `gx7.large` or `cx9.2xlarge`.
    #[must_use]
    pub fn instance_type(&mut self) -> String {
        let family = pick(self.rng, INSTANCE_FAMILIES);
        let generation = 2 + self.rng.next_below(8);
        let size = pick(self.rng, INSTANCE_SIZES);
        format!("{family}{generation}.{size}")
    }

    /// A bucket name: a lowercase slug plus digits, such as
    /// `swift-falcon-482910`. For `id_ID`, Indonesian words appear
    /// often. Always a valid lowercase DNS-style label.
    #[must_use]
    pub fn bucket_name(&mut self) -> String {
        let first = if self.locale.code() == "id_ID" && self.rng.next_below(2) == 0 {
            pick(self.rng, ID_WORDS)
        } else {
            pick(self.rng, ADJECTIVES)
        };
        let second = pick(self.rng, NOUNS);
        slugify(&format!("{first} {second} {}", digits(self.rng, 6)))
    }

    /// A resource name prefixed with the slugified `kind`, such as
    /// `virtual-machine-swift-ab4821` for kind `"Virtual Machine"`.
    /// An empty or punctuation-only `kind` falls back to `resource`.
    #[must_use]
    pub fn resource_name(&mut self, kind: &str) -> String {
        let slug = slugify(kind);
        let prefix = if slug.is_empty() {
            String::from("resource")
        } else {
            slug
        };
        let adjective = pick(self.rng, ADJECTIVES);
        let suffix = format!("{}{}", lower_letters(self.rng, 2), digits(self.rng, 4));
        format!("{prefix}-{adjective}-{suffix}")
    }

    /// A deployment environment such as `staging` or `prod`.
    #[must_use]
    pub fn deployment_env(&mut self) -> &'static str {
        pick(self.rng, ENVIRONMENTS)
    }

    /// A Kubernetes namespace such as `swift-falcon-prod`. Always a
    /// valid lowercase DNS label.
    #[must_use]
    pub fn kubernetes_namespace(&mut self) -> String {
        let adjective = pick(self.rng, ADJECTIVES);
        let noun = pick(self.rng, NOUNS);
        let env = self.deployment_env();
        format!("{adjective}-{noun}-{env}")
    }

    /// A container image reference `owner/repository:tag` with an
    /// invented owner, such as `zylith/api-server:1.4.2`. The tag is
    /// usually a semantic version, sometimes `latest` or `stable`.
    #[must_use]
    pub fn docker_image(&mut self) -> String {
        let owner = pick(self.rng, IMAGE_OWNERS);
        let name = pick(self.rng, IMAGE_NAMES);
        let tag = match self.rng.next_below(5) {
            0 => String::from("latest"),
            1 => String::from("stable"),
            _ => self.semver(),
        };
        format!("{owner}/{name}:{tag}")
    }

    /// A semantic version `X.Y.Z` such as `1.4.2`.
    #[must_use]
    pub fn semver(&mut self) -> String {
        let major = self.rng.next_below(10);
        let minor = self.rng.next_below(21);
        let patch = self.rng.next_below(31);
        format!("{major}.{minor}.{patch}")
    }
}

#[cfg(test)]
mod tests {
    use super::{Cloud, ENVIRONMENTS, PROVIDERS};
    use crate::locale::Locale;
    use crate::rng::DeterministicRng;

    /// True for a lowercase DNS-style label: letters, digits, and
    /// single hyphens, never starting or ending with a hyphen.
    fn is_slug(text: &str) -> bool {
        !text.is_empty()
            && !text.starts_with('-')
            && !text.ends_with('-')
            && text
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    }

    #[test]
    fn picks_come_from_curated_lists() {
        let mut rng = DeterministicRng::from_seed(42);
        let mut cloud = Cloud::new(&mut rng, Locale::default());
        for _ in 0..500 {
            assert!(PROVIDERS.contains(&cloud.provider()));
            assert!(ENVIRONMENTS.contains(&cloud.deployment_env()));
        }
        assert_eq!(PROVIDERS.len(), 20);
        assert_eq!(ENVIRONMENTS.len(), 16);
    }

    #[test]
    fn composed_shapes() {
        let mut rng = DeterministicRng::from_seed(7);
        let mut cloud = Cloud::new(&mut rng, Locale::default());
        for _ in 0..500 {
            let region = cloud.region();
            let parts: alloc::vec::Vec<&str> = region.split('-').collect();
            assert_eq!(parts.len(), 3, "bad region: {region}");
            assert_eq!(parts[0].len(), 2, "bad region prefix: {region}");
            assert!(
                ["1", "2", "3"].contains(&parts[2]),
                "bad region number: {region}"
            );

            let instance = cloud.instance_type();
            let (family, size) = instance.split_once('.').unwrap();
            assert_eq!(family.len(), 3, "bad instance family: {instance}");
            assert!(!size.is_empty(), "bad instance size: {instance}");

            let bucket = cloud.bucket_name();
            assert!(is_slug(&bucket), "bad bucket name: {bucket}");
            assert!(
                bucket.chars().filter(char::is_ascii_digit).count() >= 6,
                "bucket name lacks digits: {bucket}"
            );

            let namespace = cloud.kubernetes_namespace();
            assert!(is_slug(&namespace), "bad namespace: {namespace}");
            assert!(
                namespace.matches('-').count() >= 2,
                "bad namespace: {namespace}"
            );

            let image = cloud.docker_image();
            let (repo, tag) = image.split_once(':').unwrap();
            assert!(repo.contains('/'), "bad image repo: {image}");
            assert!(
                tag == "latest" || tag == "stable" || tag.matches('.').count() == 2,
                "bad image tag: {image}"
            );

            let version = cloud.semver();
            assert_eq!(version.split('.').count(), 3, "bad semver: {version}");
            for part in version.split('.') {
                assert!(part.parse::<u32>().is_ok(), "bad semver part: {version}");
            }
        }
    }

    #[test]
    fn resource_name_uses_slugified_kind() {
        let mut rng = DeterministicRng::from_seed(9);
        let mut cloud = Cloud::new(&mut rng, Locale::default());
        for _ in 0..200 {
            let name = cloud.resource_name("Virtual Machine");
            assert!(name.starts_with("virtual-machine-"), "bad name: {name}");
            assert!(is_slug(&name), "bad name slug: {name}");
            let fallback = cloud.resource_name("  !!!  ");
            assert!(
                fallback.starts_with("resource-"),
                "bad fallback: {fallback}"
            );
        }
    }

    #[test]
    fn same_seed_same_sequence() {
        let mut rng_a = DeterministicRng::from_seed(123);
        let mut rng_b = DeterministicRng::from_seed(123);
        let mut a = Cloud::new(&mut rng_a, Locale::default());
        let mut b = Cloud::new(&mut rng_b, Locale::default());
        for _ in 0..50 {
            assert_eq!(a.provider(), b.provider());
            assert_eq!(a.region(), b.region());
            assert_eq!(a.instance_type(), b.instance_type());
            assert_eq!(a.bucket_name(), b.bucket_name());
            assert_eq!(a.resource_name("queue"), b.resource_name("queue"));
            assert_eq!(a.deployment_env(), b.deployment_env());
            assert_eq!(a.kubernetes_namespace(), b.kubernetes_namespace());
            assert_eq!(a.docker_image(), b.docker_image());
            assert_eq!(a.semver(), b.semver());
        }
    }
}
