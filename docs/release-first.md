# First release: the steps of the owner

No workflow runs by itself. Each tag below starts one workflow. Do each registry in this order.
Nothing here is done by the factory.

## 1. crates.io (tag `v<version>`)

1. On crates.io, make the crate `ricemath-czt`. Add a trusted publisher: this repository, the workflow
   `release.yml`, the environment `crates-io`.
2. In GitHub, make the environment `crates-io`.
3. Remove `publish = false` from `Cargo.toml` and set the version. Make the commit.
4. Start `release` by hand (workflow_dispatch). It runs the check job only.
5. Push the tag `v<version>`. The tag must equal `v` plus the version of `Cargo.toml`.
6. Check: `cargo info ricemath-czt`, or open `https://index.crates.io/ri/ce/ricemath-czt`.

## 2. npm (tag `npm-v<version>`)

1. Remove `"private": true` from `wasm/js/package.json` and set the version.
2. On npmjs.com, add a trusted publisher for `@ricemath/czt`: this repository, the workflow `npm.yml`,
   the environment `npm`. In GitHub, make the environment `npm`.
3. Start `npm` by hand. It is a dry run (`npm publish --dry-run`).
4. Push the tag `npm-v<version>`. It must equal `npm-v` plus the version of `wasm/js/package.json`.
5. Check: `npm view @ricemath/czt version` and `npm audit signatures` in a new folder after
   `npm install @ricemath/czt`.

## 3. CPAN (tag `perl-v<version>`)

1. Set `$VERSION` in `perl/lib/Math/RiceMath/Czt.pm`. Start `CPAN` by hand: it builds and tests the
   distribution only.
2. Push the tag `perl-v<version>`. The `release` job checks that the tag equals the version of the
   tarball and keeps the tarball `Math-RiceMath-Czt-<version>.tar.gz` as an artifact.
3. CPAN has no OpenID Connect login, and this repository stores no secret. Download the artifact and
   upload it on https://pause.perl.org.
4. Check: `https://metacpan.org/release/Math-RiceMath-Czt` and
   `cpanm Math::RiceMath::Czt` in a clean environment.

## 4. Go (tag `go/v<version>`)

1. The module path is `ricemath.com/czt`. The module is in the folder `go/`. Serve the path
   `ricemath.com/czt` with a `go-import` meta tag that points to this repository and the sub folder
   `go`. Go reads the tag `go/v<version>` for a module in a sub folder.
2. Push the tag `go/v<version>`.
3. Check: `GOFLAGS=-mod=mod go list -m ricemath.com/czt@v<version>` in a new folder, then open
   `https://pkg.go.dev/ricemath.com/czt`. The page shows the module when the licence files
   `go/LICENSE-MIT`, `go/LICENSE-APACHE` and `go/NOTICE` are present.
