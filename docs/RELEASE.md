# UniFake release preparation

This is a dry-run workflow. It does not create tags, request publishing
credentials, upload packages to registries, publish a GitHub release, or
merge code. All target versions align with the Rust workspace version.

| Target | Candidate destination | First public release requirements |
| --- | --- | --- |
| Rust | crates.io: `unifake` | Verify name and account, review packaged files, then approve publishing the tested crate. |
| Go | `github.com/ahmadfirmasnyah/unifake/bindings/go` | Approve the tag `bindings/go/v0.1.0` on the tested commit; check module proxy/docs after the tag. |
| Python | PyPI: `unifake` | Validate supported OS/arch wheels, clean installs and package metadata; configure authorized publishing. |
| Node/Bun | npm: `unifake` | Build and test native packages for each OS/arch; choose the platform package layout and verify resolution from a clean install. |
| Java + Kotlin JVM | Maven Central | Verify the proposed `io.github.ahmadfirmasnyah:unifake` namespace; define and test native distributions, then configure signing and publish access. |
| PHP | Packagist/Composer | Confirm `ahmadfirmasnyah/unifake`, publish from root Composer metadata, test clean installation, and distribute matching native libraries. |

The proposed names are not reserved until their registries confirm
ownership. Do not publish placeholder packages merely to hold a name.
Kotlin/JVM uses the Java binding; Kotlin/Native and Android require their
own platform work and are outside this candidate. PHP requires the FFI
extension, explicit local configuration, and a compatible shared library.

## Acceptance gates

1. Run `python3 scripts/sync_release_notices.py --check`, Rust fmt/Clippy/
   workspace tests, dataset validation, and compare the seeded conformance
   vectors. If a notice changed, sync it and review the diff.
2. Run `cargo package --locked -p unifake` in a clean checkout. Inspect the
   package for README, license files, attribution and the four locale data
   and provenance sets.
3. Rebuild the Go WASM from the release source with `bindings/go/build_wasm.sh`.
   Run `go vet ./...` and `go test ./...` in the nested module. Verify that
   the eventual tagged commit itself contains the tested WASM; rebuilding
   only in CI is not sufficient. Record its checksum. Keep
   `bindings/go/testdata/vectors.json` identical to the canonical vectors so
   tests also run from a downloaded module.
4. Run the binding tests against the same version and the same conformance
   vectors. Test packing and clean installation separately from in-repo
   compilation. One Linux artifact is a preview, not a portability claim.
5. Review the evidence, verify registry ownership requirements, then get
   explicit approval before tag creation or publish. A tag or partial
   publication can make an incomplete version publicly installable.

Source for package notices and naming datasets lives at the repository root.
Copies in the package directories are intentional and are checked in CI.


## Publishing account setup (outside this dry run)

- [crates.io / Cargo](https://doc.rust-lang.org/cargo/reference/publishing.html):
  require an authorized maintainer and access to the crate name before any
  upload. First check the verified artifact and the name; never send tokens
  or two-factor codes through chat.
- [GitHub Go tag](https://go.dev/ref/mod#vcs-version): authorizing a public
  version is separate from the read-only candidate workflow.
- [PyPI pending trusted publisher](https://docs.pypi.org/trusted-publishers/creating-a-project-through-oidc/)
  and [npm trusted publisher](https://docs.npmjs.com/trusted-publishers/):
  complete registry-side setup tied to the designated release workflow and
  environment before publishing. Do not point them at this dry-run workflow.
- [Maven Central namespace](https://central.sonatype.org/register/namespace/):
  verify namespace ownership and signing. Complete the native platform
  matrix and artifact checks before distributing.
- [Packagist](https://packagist.org/about): authorize the repository listing
  and confirm Composer installation plus native binary availability before
  tagging a PHP release.
