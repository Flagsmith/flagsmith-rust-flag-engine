# Changelog

## [0.7.3](https://github.com/Flagsmith/flagsmith-rust-flag-engine/compare/v0.7.2...v0.7.3) (2027-01-01)


### Bug Fixes

* **engine:** Edge Server can pick different variants than Core when the environment document lists variants out of id order ([#55](https://github.com/Flagsmith/flagsmith-rust-flag-engine/issues/55)) ([90695ea](https://github.com/Flagsmith/flagsmith-rust-flag-engine/commit/90695ea520c8ad51579b32e73deb27c6e8d5f33f))

## [0.7.2](https://github.com/Flagsmith/flagsmith-rust-flag-engine/compare/v0.7.1...v0.7.2) (2026-12-18)


### Bug Fixes

* **engine:** Rust flag engine hashes an empty identity key as "" in percentage splits ([#53](https://github.com/Flagsmith/flagsmith-rust-flag-engine/issues/53)) ([226d332](https://github.com/Flagsmith/flagsmith-rust-flag-engine/commit/226d3325dd05b7865eb68731bc6239b8f94f18a2))

## [0.7.1](https://github.com/Flagsmith/flagsmith-rust-flag-engine/compare/v0.7.0...v0.7.1) (2026-12-04)


### CI

* add explicit GITHUB_TOKEN permissions to workflows ([#52](https://github.com/Flagsmith/flagsmith-rust-flag-engine/issues/52)) ([9f411fa](https://github.com/Flagsmith/flagsmith-rust-flag-engine/commit/9f411fa7281159b907eff69e84d60363d9aafb2a))
* **Releasing:** OIDC + version pinning + release environment ([#50](https://github.com/Flagsmith/flagsmith-rust-flag-engine/issues/50)) ([28cd0e9](https://github.com/Flagsmith/flagsmith-rust-flag-engine/commit/28cd0e9f3f2e3d78dd31a5f9eaa80d757e547ddf))


### Other

* remove release-please workflow ([#48](https://github.com/Flagsmith/flagsmith-rust-flag-engine/issues/48)) ([db18055](https://github.com/Flagsmith/flagsmith-rust-flag-engine/commit/db1805554ab5be35d8d337a28a6512ef235ff0a8))
* Use the shared Renovate preset ([#51](https://github.com/Flagsmith/flagsmith-rust-flag-engine/issues/51)) ([47b0ba9](https://github.com/Flagsmith/flagsmith-rust-flag-engine/commit/47b0ba9c59a24be2dc80de0a423e311535c4dfed))

## [0.7.0](https://github.com/Flagsmith/flagsmith-rust-flag-engine/compare/v0.6.1...v0.7.0) (2026-11-02)


### Features

* Evaluate flags that depend on other flags ([#44](https://github.com/Flagsmith/flagsmith-rust-flag-engine/issues/44)) ([e8b5eeb](https://github.com/Flagsmith/flagsmith-rust-flag-engine/commit/e8b5eeb4393e0a84f9ccbd81b443944157e4ca1b))

## [0.6.1](https://github.com/Flagsmith/flagsmith-rust-flag-engine/compare/v0.6.0...v0.6.1) (2026-10-30)


### Bug Fixes

* respect rule type for sub-rules in segment evaluation ([#36](https://github.com/Flagsmith/flagsmith-rust-flag-engine/issues/36)) ([1bafb07](https://github.com/Flagsmith/flagsmith-rust-flag-engine/commit/1bafb070a005d7fefa3e377b73f613dfbfebf4d8))


### CI

* track engine-test-data semver tags via Renovate ([#37](https://github.com/Flagsmith/flagsmith-rust-flag-engine/issues/37)) ([ba209c6](https://github.com/Flagsmith/flagsmith-rust-flag-engine/commit/ba209c6ab88e8ce89e622ab3b6c43e2188449113))


### Performance Improvements

* Serialise evaluation context and resolve JSONPaths once per evaluation ([#43](https://github.com/Flagsmith/flagsmith-rust-flag-engine/issues/43)) ([c57faee](https://github.com/Flagsmith/flagsmith-rust-flag-engine/commit/c57faee7a47f7b496f002537a4190f622a2e2df0))


### Other

* Remove amannn/action-semantic-pull-request workflow ([#34](https://github.com/Flagsmith/flagsmith-rust-flag-engine/issues/34)) ([eee20ee](https://github.com/Flagsmith/flagsmith-rust-flag-engine/commit/eee20ee3f680574d6b26105e9d82fabbfc3e8296))

## [0.6.0](https://github.com/Flagsmith/flagsmith-rust-flag-engine/compare/v0.5.1...v0.6.0) (2026-01-19)


### Features

* Add feature_type to FeatureMetadata ([#32](https://github.com/Flagsmith/flagsmith-rust-flag-engine/issues/32)) ([b8fc3d7](https://github.com/Flagsmith/flagsmith-rust-flag-engine/commit/b8fc3d787f2e2d5af720320fba717482d0b97d9b))

## [0.5.1](https://github.com/Flagsmith/flagsmith-rust-flag-engine/compare/v0.5.0...v0.5.1) (2025-12-02)


### Bug Fixes

* check-context-values-exists-or-return-false ([#28](https://github.com/Flagsmith/flagsmith-rust-flag-engine/issues/28)) ([579d0e5](https://github.com/Flagsmith/flagsmith-rust-flag-engine/commit/579d0e5f93ad04b6f1f51894e361f6cc08dc27d9))
* map-environment-name-and-tests ([#29](https://github.com/Flagsmith/flagsmith-rust-flag-engine/issues/29)) ([d5c1442](https://github.com/Flagsmith/flagsmith-rust-flag-engine/commit/d5c14429002d270993190c665c785b40022e5a22))


### Other

* bump engine-test-data to v3.5.0 ([#31](https://github.com/Flagsmith/flagsmith-rust-flag-engine/issues/31)) ([02422cf](https://github.com/Flagsmith/flagsmith-rust-flag-engine/commit/02422cfd96838f6c35c39d8463df200d057337ee))

## [0.5.0](https://github.com/Flagsmith/flagsmith-rust-flag-engine/compare/v0.4.0...v0.5.0) (2025-11-17)


### Features

* Add evaluation context ([#23](https://github.com/Flagsmith/flagsmith-rust-flag-engine/issues/23)) ([c655d52](https://github.com/Flagsmith/flagsmith-rust-flag-engine/commit/c655d52797eeeddf3b6ce43d62f2b3c9eb362e41))
* add segment source metadata enum and bump-engine-test-data ([#24](https://github.com/Flagsmith/flagsmith-rust-flag-engine/issues/24)) ([322b689](https://github.com/Flagsmith/flagsmith-rust-flag-engine/commit/322b689b78f2388c783888c1d7b5183e680b2db9))


### Bug Fixes

* **ci:** No `.release-please-manifest.json` present ([#18](https://github.com/Flagsmith/flagsmith-rust-flag-engine/issues/18)) ([b20a9b0](https://github.com/Flagsmith/flagsmith-rust-flag-engine/commit/b20a9b01fbe4db7fa0fd869218fd6892e31c9b31))


### CI

* add release please ([#15](https://github.com/Flagsmith/flagsmith-rust-flag-engine/issues/15)) ([2f17b1b](https://github.com/Flagsmith/flagsmith-rust-flag-engine/commit/2f17b1b873ab65200bdf5df147ebf852c10e5c76))


### Other

* add root CODEOWNERS ([#22](https://github.com/Flagsmith/flagsmith-rust-flag-engine/issues/22)) ([5402536](https://github.com/Flagsmith/flagsmith-rust-flag-engine/commit/5402536391dca2e05d09bc49304d5d4b4bcb217f))
* versioned test data ([#17](https://github.com/Flagsmith/flagsmith-rust-flag-engine/issues/17)) ([5459ba0](https://github.com/Flagsmith/flagsmith-rust-flag-engine/commit/5459ba0cc1f3c9f2d831da8b812436eb91a64589))

<a id="v0.4.0"></a>
## [v0.4.0](https://github.com/Flagsmith/flagsmith-rust-flag-engine/releases/tag/v0.4.0) - 2024-04-04

## What's Changed
* feat: Add identity overrides to Environment model by [@khvn26](https://github.com/khvn26) in [#12](https://github.com/Flagsmith/flagsmith-rust-flag-engine/pull/12)


**Full Changelog**: https://github.com/Flagsmith/flagsmith-rust-flag-engine/compare/v0.3.0...v0.4.0

[Changes][v0.4.0]


<a id="v0.3.0"></a>
## [v0.3.0](https://github.com/Flagsmith/flagsmith-rust-flag-engine/releases/tag/v0.3.0) - 2023-07-20

## What's Changed
* feat: implement the `IN` operator by [@khvn26](https://github.com/khvn26) in [#9](https://github.com/Flagsmith/flagsmith-rust-flag-engine/pull/9)

## New Contributors
* [@khvn26](https://github.com/khvn26) made their first contribution in [#9](https://github.com/Flagsmith/flagsmith-rust-flag-engine/pull/9)

**Full Changelog**: https://github.com/Flagsmith/flagsmith-rust-flag-engine/compare/v0.2.0...v0.3.0

[Changes][v0.3.0]


<a id="v0.2.0"></a>
## [v0.2.0](https://github.com/Flagsmith/flagsmith-rust-flag-engine/releases/tag/v0.2.0) - 2022-10-20

## What's Changed
* feat(modulo): Add modulo operator by [@gagantrivedi](https://github.com/gagantrivedi) in [#6](https://github.com/Flagsmith/flagsmith-rust-flag-engine/pull/6)
* feat(segment/operator): Add is_set and is_not_set by [@gagantrivedi](https://github.com/gagantrivedi) in [#7](https://github.com/Flagsmith/flagsmith-rust-flag-engine/pull/7)


**Full Changelog**: https://github.com/Flagsmith/flagsmith-rust-flag-engine/compare/v0.1.1...v0.2.0

[Changes][v0.2.0]


<a id="v0.1.1"></a>
## [v0.1.1](https://github.com/Flagsmith/flagsmith-rust-flag-engine/releases/tag/v0.1.1) - 2022-05-27

## What's Changed
* Implement flag engine v0.1.0 by [@gagantrivedi](https://github.com/gagantrivedi) in [#1](https://github.com/Flagsmith/flagsmith-rust-flag-engine/pull/1)
* Chore/add metadata by [@gagantrivedi](https://github.com/gagantrivedi) in [#3](https://github.com/Flagsmith/flagsmith-rust-flag-engine/pull/3)
* ci: Add workflow to publish package to cargo by [@gagantrivedi](https://github.com/gagantrivedi) in [#4](https://github.com/Flagsmith/flagsmith-rust-flag-engine/pull/4)
* Release 0.1.1 by [@gagantrivedi](https://github.com/gagantrivedi) in [#5](https://github.com/Flagsmith/flagsmith-rust-flag-engine/pull/5)


**Full Changelog**: https://github.com/Flagsmith/flagsmith-rust-flag-engine/commits/v0.1.1

[Changes][v0.1.1]


[v0.4.0]: https://github.com/Flagsmith/flagsmith-rust-flag-engine/compare/v0.3.0...v0.4.0
[v0.3.0]: https://github.com/Flagsmith/flagsmith-rust-flag-engine/compare/v0.2.0...v0.3.0
[v0.2.0]: https://github.com/Flagsmith/flagsmith-rust-flag-engine/compare/v0.1.1...v0.2.0
[v0.1.1]: https://github.com/Flagsmith/flagsmith-rust-flag-engine/tree/v0.1.1

<!-- Generated by https://github.com/rhysd/changelog-from-release v3.9.0 -->
