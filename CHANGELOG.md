# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [2.0.4](https://github.com/wielorzeczownik/ahe-ics/compare/v2.0.3...v2.0.4) - 2026-12-07

### Refactoring

- Simplify api, config and routing; fix link errors and previous-year exams (#283) ([b06fec9](https://github.com/wielorzeczownik/ahe-ics/commit/b06fec9668a501fb192e1584e10d03cfdb1c95ae))

### Documentation

- Rename title to AHE Calendar ([00cf6cf](https://github.com/wielorzeczownik/ahe-ics/commit/00cf6cf26a94c4b99c2043c228590bf35e83646c))

### CI/CD

- Run label and assign on pull_request now that pull_request_target is blocked (#287) ([f64a097](https://github.com/wielorzeczownik/ahe-ics/commit/f64a097278209bacbb8602e572996eac443bee9e))
- Update dtolnay/rust-toolchain digest to 3900882 (#267) ([e8fd09a](https://github.com/wielorzeczownik/ahe-ics/commit/e8fd09ab27b6aa15a7e23bebe70bb10eb302b80d))
- Update dependency prettier to v3.10.2 (#279) ([fc1244a](https://github.com/wielorzeczownik/ahe-ics/commit/fc1244abe1b6660a456bf01254adbc8cb39da592))
- Update anchore/sbom-action action to v0.24.4 (#278) ([7bd2919](https://github.com/wielorzeczownik/ahe-ics/commit/7bd29192007e001fca845e40254abf771dbebf00))
- Update softprops/action-gh-release action to v3.0.5 (#280) ([065a588](https://github.com/wielorzeczownik/ahe-ics/commit/065a5884e1e983e42dc2b5662119017553a4a36b))
- Update taiki-e/install-action action to v2.90.11 (#281) ([4580909](https://github.com/wielorzeczownik/ahe-ics/commit/45809095645c086eb4b5acad6c36778a34905569))

### Dependencies

- Lock file maintenance (#286) ([18b003b](https://github.com/wielorzeczownik/ahe-ics/commit/18b003b20c641ba7d72965c9038f46bc09b0e325))
- Update alpine docker tag to v3.25 (#285) ([290696e](https://github.com/wielorzeczownik/ahe-ics/commit/290696e4dc14bd41955e170252aea247c99ff56c))
- Lock file maintenance (#282) ([cf67ccf](https://github.com/wielorzeczownik/ahe-ics/commit/cf67ccfee92f335b624b5a4acb5a8e84172a7331))
- Update rust base image (#277) ([831cd63](https://github.com/wielorzeczownik/ahe-ics/commit/831cd631f43756554ddd1b98650fa482e056e626))

## [2.0.3](https://github.com/wielorzeczownik/ahe-ics/compare/v2.0.2...v2.0.3) - 2026-12-01

### Documentation

- Link tech badges to their homepages ([a309e0f](https://github.com/wielorzeczownik/ahe-ics/commit/a309e0fc9215440983d72dd7a1cfa514619b82e3))
- Move logo above title and tidy badges ([4709e21](https://github.com/wielorzeczownik/ahe-ics/commit/4709e210030583a9f0697a2f396ae833b050eb3c))

### CI/CD

- Update davidanson/markdownlint-cli2-action action to v25.1.0 (#275) ([7b0be47](https://github.com/wielorzeczownik/ahe-ics/commit/7b0be473c1b42998c62da2712832ce6988a182a9))
- Update taiki-e/install-action action to v2.90.8 (#274) ([e7d7d11](https://github.com/wielorzeczownik/ahe-ics/commit/e7d7d11b41373b53afbeb1ffb1c154c4a791b9b7))

### Dependencies

- Lock file maintenance (#276) ([b39002d](https://github.com/wielorzeczownik/ahe-ics/commit/b39002d69f9343e495f4fec4206f8d7d8aae363b))
- Update debian:trixie-slim docker digest to 8aa5a7b (#272) ([92b0d07](https://github.com/wielorzeczownik/ahe-ics/commit/92b0d0747704a610c3b15d83cc324395b1ab8168))
- Update rust:1.100-trixie docker digest to e840680 (#271) ([d9aa207](https://github.com/wielorzeczownik/ahe-ics/commit/d9aa2071671a52fa0edbb831b5cdeb94a21383db))

## [2.0.2](https://github.com/wielorzeczownik/ahe-ics/compare/v2.0.1...v2.0.2) - 2026-11-23

### Documentation

- Make contributing, security and issue forms friendlier (#270) ([95c6f2a](https://github.com/wielorzeczownik/ahe-ics/commit/95c6f2a50761d7ab4f682bae2a92106491950cc5))
- Rewrite readme and switch to an svg logo (#264) ([10f7790](https://github.com/wielorzeczownik/ahe-ics/commit/10f7790542efe3d4a8c397fb80e49a92659cb237))

### CI/CD

- Update taiki-e/install-action action to v2.90.5 (#268) ([ba0ae11](https://github.com/wielorzeczownik/ahe-ics/commit/ba0ae114d7c59655f324b3f9fc99ac9ba374db86))
- Update taiki-e/install-action action to v2.90.3 (#262) ([8cc4b42](https://github.com/wielorzeczownik/ahe-ics/commit/8cc4b42e012e42ce58bcc5f408ceb056ff5b2d89))
- Update docker/login-action action to v4.8.0 (#261) ([464c2a3](https://github.com/wielorzeczownik/ahe-ics/commit/464c2a329228225455d9a41ee4de1649a5eb6a7b))
- Update dependency prettier to v3.10.1 (#260) ([3928035](https://github.com/wielorzeczownik/ahe-ics/commit/39280352d2257a47c57b09f4dc5e2dbfd29ef7a6))
- Update softprops/action-gh-release action to v3.0.4 (#258) ([cb77dc3](https://github.com/wielorzeczownik/ahe-ics/commit/cb77dc3c49763faa55fa79925508966a24bebb03))

### Dependencies

- Lock file maintenance (#269) ([5b7c6fd](https://github.com/wielorzeczownik/ahe-ics/commit/5b7c6fd2bfe39b263b0f02c5a5d3f089561344a3))
- Update rust base image (#266) ([793bab4](https://github.com/wielorzeczownik/ahe-ics/commit/793bab4c973edd5c5f641cf523a023992b597b7c))
- Lock file maintenance (#263) ([b91377e](https://github.com/wielorzeczownik/ahe-ics/commit/b91377e1171b53f3addc7a498fc9a76b2b8d2f29))
- Update rust docker tag to v1.100 (#259) ([48f9635](https://github.com/wielorzeczownik/ahe-ics/commit/48f963587bddaed5d2e149a4bcdabb4411ed45a1))

### Miscellaneous

- Optimize logo svg with svgo (#265) ([a6b85a2](https://github.com/wielorzeczownik/ahe-ics/commit/a6b85a2c6bbfabcb16a4ba5fd37db4c44907a603))

## [2.0.1](https://github.com/wielorzeczownik/ahe-ics/compare/v2.0.0...v2.0.1) - 2026-11-09

### CI/CD

- Update taiki-e/install-action action to v2.89.0 (#256) ([c0075d1](https://github.com/wielorzeczownik/ahe-ics/commit/c0075d10163aaeaecc12b36756042a929ec844c2))
- Create lightweight tags ([ff7dade](https://github.com/wielorzeczownik/ahe-ics/commit/ff7dade6cb1029a3503e9d5288361dc368a4cc9b))

### Dependencies

- Update debian:trixie-slim docker digest to a72b443 (#255) ([dd478fc](https://github.com/wielorzeczownik/ahe-ics/commit/dd478fcadd59a0a86a6e81d3a7938aa44fc5181c))
- Lock file maintenance (#257) ([072404f](https://github.com/wielorzeczownik/ahe-ics/commit/072404fc334f7abc0f0577e0904230adf398a0ce))
- Update alpine:3.24 docker digest to f59abe6 (#254) ([c50db7f](https://github.com/wielorzeczownik/ahe-ics/commit/c50db7fea1a1ed13dd48179144d073ba7fc3adc3))
- Update rust base image (#253) ([de379f0](https://github.com/wielorzeczownik/ahe-ics/commit/de379f0596ba6a3eabcea6a9793d49943e542bee))
- Update rust base image (#246) ([3e35b7e](https://github.com/wielorzeczownik/ahe-ics/commit/3e35b7e354d3184cb19ceb7276a877dfece754d4))
- Update alpine:3.24 docker digest to be26560 (#241) ([7f32acb](https://github.com/wielorzeczownik/ahe-ics/commit/7f32acb8d5bc7464665efa0f46980eada44c816e))

## [2.0.0](https://github.com/wielorzeczownik/ahe-ics/compare/v1.4.0...v2.0.0) - 2026-11-02

### Breaking Changes

- Drop plain username/password params and require AHE_LINK_KEY (#238) ([25f041c](https://github.com/wielorzeczownik/ahe-ics/commit/25f041c072de3ee8e35c011a638213187b1b9b3e))

### Documentation

- Update python docker tag to v3.15 (#243) ([85d5b0a](https://github.com/wielorzeczownik/ahe-ics/commit/85d5b0a54efb28de5a035ab751dadd377dafccbb))

### CI/CD

- Update taiki-e/install-action action to v2.87.31 (#249) ([634dcdb](https://github.com/wielorzeczownik/ahe-ics/commit/634dcdbd9ce0b4f780442c496f56ee73ae4f138b))
- Update docker/login-action action to v4.7.0 (#250) ([20b62a7](https://github.com/wielorzeczownik/ahe-ics/commit/20b62a7365353e25ad5ada0a57bb610eaf552439))
- Update pozil/auto-assign-issue action to v4.1.0 (#251) ([6936a6c](https://github.com/wielorzeczownik/ahe-ics/commit/6936a6c29b4c52cdd80fdbcace05af6372daa3d1))
- Update davidanson/markdownlint-cli2-action action to v25 (#252) ([5061b47](https://github.com/wielorzeczownik/ahe-ics/commit/5061b47c1ac9af47387ae63f5b9f6068faa586e5))
- Update swatinem/rust-cache action to v2.9.3 (#248) ([ff99872](https://github.com/wielorzeczownik/ahe-ics/commit/ff9987269cc83f9fa525d13f9db884f87ece2b11))
- Update taiki-e/install-action action to v2.87.29 (#242) ([488fdfc](https://github.com/wielorzeczownik/ahe-ics/commit/488fdfcb8fbbe438ebde436b57f359bf24fa6d61))

### Dependencies

- Lock file maintenance (#245) ([7964818](https://github.com/wielorzeczownik/ahe-ics/commit/7964818577c273e4434dd2f7a2586f27c82810d3))
- Update rust crate icalendar to v0.17.17 (#247) ([6a0a396](https://github.com/wielorzeczownik/ahe-ics/commit/6a0a39622346388a0b94d0a4aa82b29621045cfa))

## [1.4.0](https://github.com/wielorzeczownik/ahe-ics/compare/v1.3.35...v1.4.0) - 2026-10-26

### Security

- Update rust crate tokio to v1.54.1 [security] (#231) ([a810312](https://github.com/wielorzeczownik/ahe-ics/commit/a8103125ef491aceec02bc289944c93e28bfcd56))

### Features

- Socks5 proxy support for wps requests (#237) ([359a11f](https://github.com/wielorzeczownik/ahe-ics/commit/359a11f9c9fb20b6fd07c10cc78020c2addfa5bd))
- Encrypted subscription links via POST /link (#234) ([e14b476](https://github.com/wielorzeczownik/ahe-ics/commit/e14b476d9418bbb6596b148506648ab2b7091d21))

### Bug Fixes

- Draft releases before uploading assets (#236) ([474db9d](https://github.com/wielorzeczownik/ahe-ics/commit/474db9d05dcdbac64485b3357a19712302de91cd))

### CI/CD

- Update dtolnay/rust-toolchain digest to b725eda (#240) ([84fa0fd](https://github.com/wielorzeczownik/ahe-ics/commit/84fa0fd8d9275e8174845d70775a50e0c7fb6993))
- Cut release candidates on push and stable releases weekly (#232) ([689eb6a](https://github.com/wielorzeczownik/ahe-ics/commit/689eb6ae21faf1685cc8415e63e1b8fe4a60d6eb))

### Dependencies

- Update rust base image (#239) ([c4a308f](https://github.com/wielorzeczownik/ahe-ics/commit/c4a308f1f0502992b6b3d511895986a8ebd0a948))
- Lock file maintenance (#226) ([e8bf0a5](https://github.com/wielorzeczownik/ahe-ics/commit/e8bf0a5b8048698a03548281d38a8d8719b3d1a8))

## [1.3.35](https://github.com/wielorzeczownik/ahe-ics/compare/v1.3.34...v1.3.35) - 2026-10-19

### Bug Fixes

- Match breaking changes by field so they get their own section ([370fe1a](https://github.com/wielorzeczownik/ahe-ics/commit/370fe1adc1bc162af23340583045e98a886a5b9f))
- Group fix(deps) updates under dependencies ([ee229f0](https://github.com/wielorzeczownik/ahe-ics/commit/ee229f04b9210462e2455be607b0c08e5638ff14))

### Documentation

- Explain how to verify attestations in release notes ([8976f7e](https://github.com/wielorzeczownik/ahe-ics/commit/8976f7e91d0f0635eba7b42a8d7afec33f3fd401))
- Use shared pull request template from .github ([c0b7cb7](https://github.com/wielorzeczownik/ahe-ics/commit/c0b7cb74899aaa179853af1dc4f03117910195c5))
- Use shared code of conduct from .github ([a9d2b56](https://github.com/wielorzeczownik/ahe-ics/commit/a9d2b56d126dba078064a0d15dc280ed6115e54f))

### Build System

- One dockerfile per base image and a versioned alpine tag (#229) ([31f195f](https://github.com/wielorzeczownik/ahe-ics/commit/31f195f9e03ecc6e2a1b111d0b032b8b5d897490))
- Drop rules covered by shared preset ([d12fcca](https://github.com/wielorzeczownik/ahe-ics/commit/d12fccaad9fa8962cc12c690cd2abca0acaa799b))
- Drop rules covered by shared preset ([cdbfe36](https://github.com/wielorzeczownik/ahe-ics/commit/cdbfe365c6164e153e2ec3ff3619f888dcf1267c))
- Migrate fileMatch to managerFilePatterns ([ee6736a](https://github.com/wielorzeczownik/ahe-ics/commit/ee6736a781a27db504e6f153d7abe73689a6d090))
- Drop rules covered by shared preset ([2d42f07](https://github.com/wielorzeczownik/ahe-ics/commit/2d42f070e2f67cda30d9263ec7201b9930642cae))
- Drop rules that match nothing ([ada60ac](https://github.com/wielorzeczownik/ahe-ics/commit/ada60ac0941c89c8898aa8070c22a0e16db8d9c5))
- Extend shared preset from .github ([5561670](https://github.com/wielorzeczownik/ahe-ics/commit/556167075ed6fef47fbe3a318eee515e13d66c62))
- Open one pull request per dependency (#227) ([89ffa57](https://github.com/wielorzeczownik/ahe-ics/commit/89ffa5775ade1147cdf7f096e1a33d05dff38be2))

### CI/CD

- Attach an spdx sbom to releases ([a1e94eb](https://github.com/wielorzeczownik/ahe-ics/commit/a1e94eb58fd1cf5160aebe6cc046bcbf31554b05))
- Move pinned tool versions to workflow env ([8d69c23](https://github.com/wielorzeczownik/ahe-ics/commit/8d69c236465715f3ddd2f581ba1ecdabc0464bb8))
- Hand dependency fixes to renovate (#225) ([2bba6fd](https://github.com/wielorzeczownik/ahe-ics/commit/2bba6fd1de61032336f3869b2d331e77cf47c1e2))
- Ship a universal macOS binary and build images in parallel (#224) ([5c7fd04](https://github.com/wielorzeczownik/ahe-ics/commit/5c7fd04e168f9654a6d15b5c9413f916e60954c0))
- Merge light checks into one job and render audit reports ([da87698](https://github.com/wielorzeczownik/ahe-ics/commit/da876981a5ebb9797b7aec0673a44f8052b61998))
- Update taiki-e/install-action action to v2.87.27 (#221) ([5b9210e](https://github.com/wielorzeczownik/ahe-ics/commit/5b9210ec304f2b767ba28e40eb3bc24609fccf99))
- Batch updates weekly and skip bot PRs in label/assign ([78db365](https://github.com/wielorzeczownik/ahe-ics/commit/78db36559f9a024cb58ae37166a4cfa5a9c71158))

## [1.3.34](https://github.com/wielorzeczownik/ahe-ics/compare/v1.3.33...v1.3.34) - 2026-10-17

### Dependencies

- Update rust crate icalendar to v0.17.15 (#222) ([8e7b2a9](https://github.com/wielorzeczownik/ahe-ics/commit/8e7b2a95160bca690ed58df75223eae5c2d8ca10))
- Resolve audit advisories ([7e3433e](https://github.com/wielorzeczownik/ahe-ics/commit/7e3433e30ee5bcec25b3daf51e7c80f7b6f8a4dd))

## [1.3.33](https://github.com/wielorzeczownik/ahe-ics/compare/v1.3.32...v1.3.33) - 2026-10-17

### Dependencies

- Update rust crate tokio to v1.53.3 (#220) ([7cd4e51](https://github.com/wielorzeczownik/ahe-ics/commit/7cd4e514272922b4bab4165962defe9a91bf055e))

## [1.3.32](https://github.com/wielorzeczownik/ahe-ics/compare/v1.3.31...v1.3.32) - 2026-10-15

### Dependencies

- Update rust crate sha2 to v0.11.1 (#219) ([5d2fe7c](https://github.com/wielorzeczownik/ahe-ics/commit/5d2fe7cb98b4f3fe5b703806c79ca29df1b16e97))

## [1.3.31](https://github.com/wielorzeczownik/ahe-ics/compare/v1.3.30...v1.3.31) - 2026-10-15

### Dependencies

- Update rust crate winresource to v0.1.34 (#218) ([1f3cbfe](https://github.com/wielorzeczownik/ahe-ics/commit/1f3cbfe944de0bafd3fce1f5c932b3555b0f36f0))

## [1.3.30](https://github.com/wielorzeczownik/ahe-ics/compare/v1.3.29...v1.3.30) - 2026-10-14

### Build System

- Update rust docker tag to v1.99 (#201) ([8564fb9](https://github.com/wielorzeczownik/ahe-ics/commit/8564fb9f4a76d02fbe1bf14d8e8d32476b0aa633))

### CI/CD

- Update artifact actions (#216) ([88b2169](https://github.com/wielorzeczownik/ahe-ics/commit/88b2169168fc019f133d8d59638603d6e81f2665))
- Update github actions (#213) ([766b181](https://github.com/wielorzeczownik/ahe-ics/commit/766b1813d3389cb75b1f55b63358cdc4a1eda3da))

### Dependencies

- Update rust crate serde_json to v1.0.154 (#217) ([aeec7f0](https://github.com/wielorzeczownik/ahe-ics/commit/aeec7f036776ce63c7c8df4a96025ba50624c710))

## [1.3.29](https://github.com/wielorzeczownik/ahe-ics/compare/v1.3.28...v1.3.29) - 2026-10-13

### CI/CD

- Update github actions (#211) ([0613ea0](https://github.com/wielorzeczownik/ahe-ics/commit/0613ea02ef016d79cdeb145821eb015f6951f6a4))

### Dependencies

- Update rust crate serde_json to v1.0.152 (#215) ([8d4e3bf](https://github.com/wielorzeczownik/ahe-ics/commit/8d4e3bf14b4625a14c543cab364ba40beacb5a86))
- Update dependency prettier to v3.9.10 (#214) ([62cc4ee](https://github.com/wielorzeczownik/ahe-ics/commit/62cc4eec3babe53f692c7ff7e153924880732fb2))
- Resolve audit advisories ([46a174e](https://github.com/wielorzeczownik/ahe-ics/commit/46a174ead1f28e94fc293a870b40f5c1bd745bde))
- Resolve audit advisories ([76fc7af](https://github.com/wielorzeczownik/ahe-ics/commit/76fc7af072cce59a7eb93d14cad9957e8c1c0e95))

## [1.3.28](https://github.com/wielorzeczownik/ahe-ics/compare/v1.3.27...v1.3.28) - 2026-10-07

### CI/CD

- Update taiki-e/install-action action to v2.87.21 (#210) ([2c0f783](https://github.com/wielorzeczownik/ahe-ics/commit/2c0f783bfcf4093f4f4738c2e071afe21ff1f0e3))
- Update github actions (#196) ([4c38b35](https://github.com/wielorzeczownik/ahe-ics/commit/4c38b354ea66cc2f02fa18dc28b7d5b490c9235d))

### Dependencies

- Update rust crate tokio to v1.53.2 (#212) ([219c40b](https://github.com/wielorzeczownik/ahe-ics/commit/219c40b00fe43bd35882fef6e763aba1e8279edb))

## [1.3.27](https://github.com/wielorzeczownik/ahe-ics/compare/v1.3.26...v1.3.27) - 2026-10-03

### Build System

- Update rust base image (#189) ([f0fbe9a](https://github.com/wielorzeczownik/ahe-ics/commit/f0fbe9adae1a2784a57fc904605d2f74b31cbbc1))

### CI/CD

- Cache Docker layers for release image builds (#205) ([0112799](https://github.com/wielorzeczownik/ahe-ics/commit/0112799e236fa086e0e3959116b53a8805156350))
- Update docker/setup-buildx-action action to v4.4.1 (#203) ([d41a0fa](https://github.com/wielorzeczownik/ahe-ics/commit/d41a0fa3d05f0819ffc695fa82cef5547ea6ba8b))
- Update docker actions (#202) ([8bdb86b](https://github.com/wielorzeczownik/ahe-ics/commit/8bdb86b06980405cf146e21e800b5eb88a123686))

### Dependencies

- Update rust crate icalendar to v0.17.14 (#209) ([4db810a](https://github.com/wielorzeczownik/ahe-ics/commit/4db810afd71f32b6dcdcb5db28885ca4903156bc))
- Update dependency prettier to v3.9.9 (#204) ([9267225](https://github.com/wielorzeczownik/ahe-ics/commit/926722535c6a49adde284d8a1bcf3cc73909bbe9))
- Update dependency prettier to v3.9.8 (#200) ([3260f73](https://github.com/wielorzeczownik/ahe-ics/commit/3260f737d4b9da9bd311acb4fe2cf351b4f8aa29))
- Update dependency prettier to v3.9.7 (#199) ([0ac3467](https://github.com/wielorzeczownik/ahe-ics/commit/0ac34674385546d44e0dddf4b92f9f6477b97b1d))
- Resolve audit advisories ([2b164ee](https://github.com/wielorzeczownik/ahe-ics/commit/2b164ee698c9b24ca5b5d79eb27a460023066d64))

### Miscellaneous

- Enable vulnerabilityAlerts (#208) ([49c2607](https://github.com/wielorzeczownik/ahe-ics/commit/49c26072530421a7f7312627f47c277fd2750ea8))

## [1.3.26](https://github.com/wielorzeczownik/ahe-ics/compare/v1.3.25...v1.3.26) - 2026-09-12

### CI/CD

- Update taiki-e/install-action action to v2.87.4 (#195) ([89a3955](https://github.com/wielorzeczownik/ahe-ics/commit/89a39552986a86707f778ce7707a9be6a70ac196))
- Update github actions (#194) ([d353c30](https://github.com/wielorzeczownik/ahe-ics/commit/d353c30701f82b3acdcf5167e7b7be5937f9045b))
- Update docker/setup-qemu-action action to v4.3.0 (#193) ([6f2f5c6](https://github.com/wielorzeczownik/ahe-ics/commit/6f2f5c68a8c09f0e06b4fb1aa38e5e3e7bc270ec))
- Update taiki-e/install-action action to v2.87.2 (#192) ([c186da2](https://github.com/wielorzeczownik/ahe-ics/commit/c186da296c3aabd1ce3fc5c6a91b6bdd88ae13f1))
- Update softprops/action-gh-release action to v3.0.3 (#191) ([9431746](https://github.com/wielorzeczownik/ahe-ics/commit/9431746a58b3a11d91d79cb30e99a6801f539174))
- Update taiki-e/install-action action to v2.87.1 (#190) ([fd15e4c](https://github.com/wielorzeczownik/ahe-ics/commit/fd15e4cea3ad37bace2ddf7ffaf459bfa888fab9))

### Dependencies

- Update rust crate reqwest to v0.13.5 (#197) ([877f9c3](https://github.com/wielorzeczownik/ahe-ics/commit/877f9c3f1b450e74375c5c0ef9c3fc66341e1f83))

## [1.3.25](https://github.com/wielorzeczownik/ahe-ics/compare/v1.3.24...v1.3.25) - 2026-09-01

### Dependencies

- Update debian:trixie-slim docker digest to d7e1218 (#185) ([d1df608](https://github.com/wielorzeczownik/ahe-ics/commit/d1df60861e0e1c848fbad561df8b059998a22edb))

## [1.3.24](https://github.com/wielorzeczownik/ahe-ics/compare/v1.3.23...v1.3.24) - 2026-08-28

### Build System

- Update rust docker tag to v1.98 (#186) ([4924f6e](https://github.com/wielorzeczownik/ahe-ics/commit/4924f6efbd19c884eb3fcbc4b0b72b32853b1da2))
- Update rust docker tag to v1.98 (#182) ([9846ebc](https://github.com/wielorzeczownik/ahe-ics/commit/9846ebc810abfbbba97bee450bf95370bd96fe23))
- Update rust:1.97-trixie docker digest to b1b3c9c (#170) ([f6ac927](https://github.com/wielorzeczownik/ahe-ics/commit/f6ac9279dfb3b6935a80bafa5a598f58c9b30cdc))

### CI/CD

- Update github actions (#188) ([f2f23ee](https://github.com/wielorzeczownik/ahe-ics/commit/f2f23eeafe9660d799f63e375ae1fc0e8e6cef10))
- Update taiki-e/install-action action to v2.86.4 (#184) ([9ec4999](https://github.com/wielorzeczownik/ahe-ics/commit/9ec49992a7c6afd28e4254ba89951005d860ccdc))
- Update taiki-e/install-action action to v2.86.3 (#181) ([315d356](https://github.com/wielorzeczownik/ahe-ics/commit/315d356c0d4396af58bd9fc76f007ab63969b073))
- Update docker/setup-buildx-action action to v4.3.0 (#183) ([c4c4f81](https://github.com/wielorzeczownik/ahe-ics/commit/c4c4f81ca396f02a033922612375734aa088df92))
- Update taiki-e/install-action action to v2.85.13 (#180) ([ab821ab](https://github.com/wielorzeczownik/ahe-ics/commit/ab821abc681b026304a68942c2a544221a739f25))
- Update taiki-e/install-action action to v2.85.12 (#179) ([b9fb4fa](https://github.com/wielorzeczownik/ahe-ics/commit/b9fb4fa500aa7272acc1faa7ea88aa610654d649))
- Update taiki-e/install-action action to v2.85.11 (#177) ([a0b7e24](https://github.com/wielorzeczownik/ahe-ics/commit/a0b7e245c233be4dd216769db4becc5849fb9253))
- Update taiki-e/install-action action to v2.85.10 (#176) ([7b06dfd](https://github.com/wielorzeczownik/ahe-ics/commit/7b06dfdb58b4499e3ffc7bd95c60fd4a77b39e64))
- Update actions/attest-build-provenance action to v4.2.2 (#175) ([079dfd4](https://github.com/wielorzeczownik/ahe-ics/commit/079dfd470e123e7d6ab677717d34f36106565125))
- Update taiki-e/install-action action to v2.85.9 (#174) ([2b64e17](https://github.com/wielorzeczownik/ahe-ics/commit/2b64e17b07d55b1e2244104cfa40822d868e6a2b))

### Dependencies

- Update rust crate argon2 to 0.6.0 (#187) ([35196a0](https://github.com/wielorzeczownik/ahe-ics/commit/35196a0b21dd6737dd653b7d47b1a97bf7af79e9))
- Resolve audit advisories ([e159e15](https://github.com/wielorzeczownik/ahe-ics/commit/e159e153c2dbd3f3a0a7ac553130c75e252e4a66))

## [1.3.23](https://github.com/wielorzeczownik/ahe-ics/compare/v1.3.22...v1.3.23) - 2026-08-13

### CI/CD

- Update swatinem/rust-cache action to v2.9.2 (#173) ([6a0f773](https://github.com/wielorzeczownik/ahe-ics/commit/6a0f773c58bc5b6c199820e866a1dea502b2b199))
- Attest the container images and serialize the docker matrix (#172) ([198f883](https://github.com/wielorzeczownik/ahe-ics/commit/198f883affb164a4af471c7a348eb3bdf4f9538a))
- Update github actions (#169) ([5edb039](https://github.com/wielorzeczownik/ahe-ics/commit/5edb03977d3cad42d9e4b8fbddb80b420f32f5f4))

### Dependencies

- Update rust crate moka to v0.12.16 (#171) ([54afbb2](https://github.com/wielorzeczownik/ahe-ics/commit/54afbb207857ec9bfcaf4334e57dbc514a460e61))

## [1.3.22](https://github.com/wielorzeczownik/ahe-ics/compare/v1.3.21...v1.3.22) - 2026-08-06

### Bug Fixes

- Restore plain @mentions for human authors so avatars render ([4b91b1b](https://github.com/wielorzeczownik/ahe-ics/commit/4b91b1bee5da42ac0f2c0963caa688ae4b0d3d42))
- Link bot authors and pull requests in the release notes ([190d271](https://github.com/wielorzeczownik/ahe-ics/commit/190d2719d840184227afab2184d52b09f701f77c))
- Cover every dependency manifest in the label rules ([03180eb](https://github.com/wielorzeczownik/ahe-ics/commit/03180eb2d88fef558ee27c737947df5b726073c5))

### Refactoring

- Collapse the two assign steps into one ([f83a5cc](https://github.com/wielorzeczownik/ahe-ics/commit/f83a5cc5c1c6a59501d961f7a546e5acedde5a1e))

### Documentation

- Drop the redundant comment above commit_preprocessors ([8795d1a](https://github.com/wielorzeczownik/ahe-ics/commit/8795d1a1f6bdeae217096cd7a0eb7f3a1d57a923))

### Styling

- Drop the no-op whitespace trim inside the profile url ([a21344b](https://github.com/wielorzeczownik/ahe-ics/commit/a21344bdcea3108209a91f890cb1e4deef4814d5))

### Build System

- Update rust:1.97-trixie docker digest to f1400ab (#167) ([9abe034](https://github.com/wielorzeczownik/ahe-ics/commit/9abe0344de50df47250c44f6e84a2f31deeb6876))

### CI/CD

- Update taiki-e/install-action action to v2.85.4 (#166) ([dcdff42](https://github.com/wielorzeczownik/ahe-ics/commit/dcdff429e372634c766e7ccf399e4cfa936ebf79))
- Update docker/login-action action to v4.6.0 (#165) ([e93ff9e](https://github.com/wielorzeczownik/ahe-ics/commit/e93ff9ea698fc2ebb83eb1857be1182cc52c6c02))
- Publish through a deployment environment ([d1de371](https://github.com/wielorzeczownik/ahe-ics/commit/d1de3710880d831f14ef04a66411f0e5e9dcbd72))
- Update taiki-e/install-action action to v2.85.3 (#163) ([90db556](https://github.com/wielorzeczownik/ahe-ics/commit/90db556adf924057395b0c33d1a6ef128e9d8185))
- Update docker/login-action action to v4.5.2 (#162) ([dd9b634](https://github.com/wielorzeczownik/ahe-ics/commit/dd9b6344ff88b7f0aafd63b540899604b6184992))
- Update taiki-e/install-action action to v2.85.2 (#161) ([33692ba](https://github.com/wielorzeczownik/ahe-ics/commit/33692ba442919b609c61b558afa0f04d8c9a68d2))
- Update taiki-e/install-action action to v2.85.1 (#160) ([11cadda](https://github.com/wielorzeczownik/ahe-ics/commit/11cadda869a7ebf2d64d8e87dd1a99636839f9d5))

### Dependencies

- Update debian:trixie-slim docker digest to 3a39a05 (#168) ([3b27f54](https://github.com/wielorzeczownik/ahe-ics/commit/3b27f546edef690f8d17c1b72589d165d21c849a))

### Other

- Ci/release notes and bump (#164) ([57d7008](https://github.com/wielorzeczownik/ahe-ics/commit/57d7008fc90cde4e91bf4e65041dd858ed4954a7))

## [1.3.21](https://github.com/wielorzeczownik/ahe-ics/compare/v1.3.20...v1.3.21) - 2026-08-01

### CI/CD

- Update docker/login-action action to v4.5.1 (#158) ([777652c](https://github.com/wielorzeczownik/ahe-ics/commit/777652ceebb9cc9bf0397825bb59b0c6ab5f676a))
- Sign bot commits via GitHub API (qoomon create-commit/create-tag) ([95ad2c9](https://github.com/wielorzeczownik/ahe-ics/commit/95ad2c95a39414ec44dc2bb09078a3e7d452b52b))
- Update docker/login-action action to v4.5.0 ([e7de9cc](https://github.com/wielorzeczownik/ahe-ics/commit/e7de9cc48a996b3288e2c0553ecf52f1c2ae9f4a))
- Update taiki-e/install-action action to v2.85.0 ([e063ba9](https://github.com/wielorzeczownik/ahe-ics/commit/e063ba90b9c6bdac825b997a04fd5bf474bf1219))

### Dependencies

- Update rust crate icalendar to v0.17.13 (#159) ([bab9d45](https://github.com/wielorzeczownik/ahe-ics/commit/bab9d452f048de8bde097776b2de6e3534bb871e))

## [1.3.20](https://github.com/wielorzeczownik/ahe-ics/compare/v1.3.19...v1.3.20) - 2026-07-30

### CI/CD

- Audit the published images on a schedule ([0c2371e](https://github.com/wielorzeczownik/ahe-ics/commit/0c2371e751a1f93a9b916eb7d27abb6693c5848a))
- Smoke build the alpine image variants ([b168143](https://github.com/wielorzeczownik/ahe-ics/commit/b168143dc330a6284734562954fa0ff1a2346dcd))
- Warn instead of failing on image vulnerabilities ([29713b4](https://github.com/wielorzeczownik/ahe-ics/commit/29713b4c575c0888960a7a56dc87de14e72467fe))
- Lint every Dockerfile with hadolint ([cdbfafd](https://github.com/wielorzeczownik/ahe-ics/commit/cdbfafdb556d6cba7ce3afdbe8f229034d7cd1d4))
- Pin runner images to ubuntu-24.04 ([aa9deca](https://github.com/wielorzeczownik/ahe-ics/commit/aa9deca678c6138ed9f01aca1ca667f698ddb3f6))

## [1.3.19](https://github.com/wielorzeczownik/ahe-ics/compare/v1.3.18...v1.3.19) - 2026-07-30

### Bug Fixes

- Disable cargo audit colour so the advisory report stays readable ([a8ae137](https://github.com/wielorzeczownik/ahe-ics/commit/a8ae13771d2ac8eb799a1a43365e7362d38722fa))

### CI/CD

- Update taiki-e/install-action action to v2.84.1 (#155) ([9275634](https://github.com/wielorzeczownik/ahe-ics/commit/927563442f8a77ab6a9692fcca8c690c2286553e))
- Capture cargo audit stderr in the job summary ([f97e5fb](https://github.com/wielorzeczownik/ahe-ics/commit/f97e5fb6f46f35cb30862a823aa594d9dda652f6))

## [1.3.18](https://github.com/wielorzeczownik/ahe-ics/compare/v1.3.17...v1.3.18) - 2026-07-29

### Bug Fixes

- Repair the security advisory issue template ([9d2ae82](https://github.com/wielorzeczownik/ahe-ics/commit/9d2ae82628afd3baa5129a04f2b2078693737b3c))

### CI/CD

- Install actionlint from its own action ([8fc2fd8](https://github.com/wielorzeczownik/ahe-ics/commit/8fc2fd8767523cdefd71e12d3447fde103cf0942))

## [1.3.17](https://github.com/wielorzeczownik/ahe-ics/compare/v1.3.16...v1.3.17) - 2026-07-28

### Bug Fixes

- Redact secrets from Debug output ([be0b0db](https://github.com/wielorzeczownik/ahe-ics/commit/be0b0db577c19f8e2dcddf2af9d1cc889c1a619a))
- Make the liveness probe independent of the AHE API ([ad1d390](https://github.com/wielorzeczownik/ahe-ics/commit/ad1d3902c0b395f161e59e49c102dd0cab4e56c4))

### CI/CD

- Pin the Windows runners to windows-2025 ([fb43cb1](https://github.com/wielorzeczownik/ahe-ics/commit/fb43cb1356029bb82699dd637cbd2bbd9def1ee9))
- Publish one SHA256SUMS manifest ([f5bbe42](https://github.com/wielorzeczownik/ahe-ics/commit/f5bbe4242cc9776887a64c1856feb4e9ffab9592))

## [1.3.16](https://github.com/wielorzeczownik/ahe-ics/compare/v1.3.15...v1.3.16) - 2026-07-28

### Build System

- Embed the application icon in the Windows executables ([83c9a4e](https://github.com/wielorzeczownik/ahe-ics/commit/83c9a4edb821767b0be406aa71a83fa2e9a1f527))

## [1.3.15](https://github.com/wielorzeczownik/ahe-ics/compare/v1.3.14...v1.3.15) - 2026-07-28

### Bug Fixes

- Stop exporting the raw student id in event UIDs ([44b7f4f](https://github.com/wielorzeczownik/ahe-ics/commit/44b7f4f4346ed11324f717a37c96318d19d6b9c2))
- Stop relaying upstream error bodies to callers ([4229220](https://github.com/wielorzeczownik/ahe-ics/commit/4229220e625b7790834a8863dc82a9d800508996))

## [1.3.14](https://github.com/wielorzeczownik/ahe-ics/compare/v1.3.13...v1.3.14) - 2026-07-28

### Bug Fixes

- Compare tokens in constant time and drop container privileges ([1709d09](https://github.com/wielorzeczownik/ahe-ics/commit/1709d09f4b27372dc4cb819024a5c201cc423836))
- Bind cached sessions to the password, not just the username ([afbb68a](https://github.com/wielorzeczownik/ahe-ics/commit/afbb68afe4b752a4cf84fb09250d37ca1a3683fc))

### CI/CD

- Build release binaries with --locked ([e564107](https://github.com/wielorzeczownik/ahe-ics/commit/e56410724b3a42fb556fc92eee556bc6e6ab6c71))

### Dependencies

- Group the crypto dependencies together ([1f358e7](https://github.com/wielorzeczownik/ahe-ics/commit/1f358e7d16310294c21bdfd01fa946482a04c343))

## [1.3.13](https://github.com/wielorzeczownik/ahe-ics/compare/v1.3.12...v1.3.13) - 2026-07-28

### Build System

- Group related updates into single pull requests ([91b50a8](https://github.com/wielorzeczownik/ahe-ics/commit/91b50a8f2a3ae8dfd2c9544623f4a10047d566fb))

### CI/CD

- Lint shell scripts and workflows ([f5a67d3](https://github.com/wielorzeczownik/ahe-ics/commit/f5a67d3d1c04e1e6a42666fdd8f4bda0251d9ca6))
- Pin actions to commit SHAs and name every job ([5de0d62](https://github.com/wielorzeczownik/ahe-ics/commit/5de0d6202b6147ca1c50dc6c7ad68255e47dc22e))

## [1.3.12](https://github.com/wielorzeczownik/ahe-ics/compare/v1.3.11...v1.3.12) - 2026-07-28

### Styling

- Bring YAML, JSON and Markdown under Prettier ([ff63fed](https://github.com/wielorzeczownik/ahe-ics/commit/ff63fedbed31c9b84ce68788d94fffa3389a69cb))

### CI/CD

- Drop redundant setup from validate and release jobs ([9380a73](https://github.com/wielorzeczownik/ahe-ics/commit/9380a730878f23a1bc3e6db76c329f5456bb44d1))
- Gate validate jobs on changed paths and drop redundant check ([70c7fc7](https://github.com/wielorzeczownik/ahe-ics/commit/70c7fc77765084d44b57a92d033ec3366f079f90))
- Build both binaries in one job per target ([891d8be](https://github.com/wielorzeczownik/ahe-ics/commit/891d8be95c327904bae1d9554fb973b8393c1056))

## [1.3.11](https://github.com/wielorzeczownik/ahe-ics/compare/v1.3.10...v1.3.11) - 2026-07-28

### Bug Fixes

- Reject Argon2id token hashes without a digest ([44ebf01](https://github.com/wielorzeczownik/ahe-ics/commit/44ebf0136a8d4ed1e5a75ce0dc132e397919237c))

### Testing

- Cover exam matching, config parsing and ICS rendering ([86d1a70](https://github.com/wielorzeczownik/ahe-ics/commit/86d1a7054baf8e8a88b7f7f71376d2fb4d819432))

### CI/CD

- Update taiki-e/install-action action to v2.84.0 (#152) ([909e596](https://github.com/wielorzeczownik/ahe-ics/commit/909e596ac683a8300359c65ec7f38a1bc7913b88))
- Update actions/checkout action to v7.0.1 (#151) ([70f9979](https://github.com/wielorzeczownik/ahe-ics/commit/70f997902a3199eb52303048b1fe85418b1608ad))
- Update davidanson/markdownlint-cli2-action action to v24.1.0 (#150) ([7e9f982](https://github.com/wielorzeczownik/ahe-ics/commit/7e9f98280eb96622fe056f078a58ca137fb23e35))
- Update taiki-e/install-action action to v2.83.4 (#149) ([ce493b8](https://github.com/wielorzeczownik/ahe-ics/commit/ce493b8e889498c981916b573c21029c967792dc))
- Push to ghcr with the built-in GITHUB_TOKEN ([769d193](https://github.com/wielorzeczownik/ahe-ics/commit/769d193eec7ae48574740ecab14d67738b71c13c))
- Stop releasing on development-only Dockerfile changes ([a468227](https://github.com/wielorzeczownik/ahe-ics/commit/a4682278c383191883fbf32880d5018f0fe2c265))

## [1.3.10](https://github.com/wielorzeczownik/ahe-ics/compare/v1.3.9...v1.3.10) - 2026-07-24

### Build System

- Update rust:1.97-trixie docker digest to 1bcff4b ([c1e25d1](https://github.com/wielorzeczownik/ahe-ics/commit/c1e25d19e44e31733dc20e96414d40e4dee66ab7))

### CI/CD

- Update micalevisk/last-issue-action action to v2.3.0 ([0607456](https://github.com/wielorzeczownik/ahe-ics/commit/06074564fe4d0ccf4031204b1af9817a7251d2e4))
- Fall back to a note when release notes are empty ([c9c775d](https://github.com/wielorzeczownik/ahe-ics/commit/c9c775d246fe4fe66a750cfa65f81fc75bc0e44a))
- Close the advisory issue once advisories are resolved ([9eac845](https://github.com/wielorzeczownik/ahe-ics/commit/9eac84512d7d96cc9398b7ceb1c125b126925381))

## [1.3.9](https://github.com/wielorzeczownik/ahe-ics/compare/v1.3.8...v1.3.9) - 2026-07-24

### Documentation

- Document the release image pipeline ([2dedab1](https://github.com/wielorzeczownik/ahe-ics/commit/2dedab1eef07926fa86a0e74ea13572e5af0f130))

### CI/CD

- Open a tracking issue instead of failing ([008b8d1](https://github.com/wielorzeczownik/ahe-ics/commit/008b8d1d583c09fbcbf8f09e0eebfa568f52f071))
- Report audit advisories as warnings ([d6fcc41](https://github.com/wielorzeczownik/ahe-ics/commit/d6fcc41992558b2e38ed289bbef2a9ee7f19e2d5))
- Assemble images from prebuilt binaries ([7d028cf](https://github.com/wielorzeczownik/ahe-ics/commit/7d028cf4c8d1eb3223cb38bf6d11aa46cddb6627))

### Miscellaneous

- Ignore generated build context and audit report ([13b7dcc](https://github.com/wielorzeczownik/ahe-ics/commit/13b7dccae98a7297afaebdb0a948ae7df802ffcd))

## [1.3.8](https://github.com/wielorzeczownik/ahe-ics/compare/v1.3.7...v1.3.8) - 2026-07-24

### CI/CD

- Update taiki-e/install-action action to v2.83.3 (#146) ([91945e6](https://github.com/wielorzeczownik/ahe-ics/commit/91945e6cc98715357874ded57403e63a9c59485f))

### Dependencies

- Update rust crate tokio to v1.53.1 (#147) ([d00ee35](https://github.com/wielorzeczownik/ahe-ics/commit/d00ee35c5bd43b147e5eb823f9f90589b2631508))

## [1.3.7](https://github.com/wielorzeczownik/ahe-ics/compare/v1.3.6...v1.3.7) - 2026-07-23

### Dependencies

- Update rust crate serde_json to v1.0.151 ([f3a4672](https://github.com/wielorzeczownik/ahe-ics/commit/f3a46724420611e5a474fe4ab17dcc4b59a00661))

## [1.3.6](https://github.com/wielorzeczownik/ahe-ics/compare/v1.3.5...v1.3.6) - 2026-07-22

### Dependencies

- Update rust crate serde to v1.0.229 ([fe79ce6](https://github.com/wielorzeczownik/ahe-ics/commit/fe79ce6a7cd1007fb7d9753a1bf6411a58b652f7))

## [1.3.5](https://github.com/wielorzeczownik/ahe-ics/compare/v1.3.4...v1.3.5) - 2026-07-22

### CI/CD

- Update softprops/action-gh-release action to v3.0.2 ([bf0c560](https://github.com/wielorzeczownik/ahe-ics/commit/bf0c5601f246dcdd25e627a571abc3a4f65ef436))

### Dependencies

- Update rust crate anyhow to v1.0.104 (#143) ([8a395da](https://github.com/wielorzeczownik/ahe-ics/commit/8a395da650bd335e9624a5572d5b20d162b885e6))

## [1.3.4](https://github.com/wielorzeczownik/ahe-ics/compare/v1.3.3...v1.3.4) - 2026-07-20

### Dependencies

- Update rust crate tokio to v1.53.0 ([da7b79c](https://github.com/wielorzeczownik/ahe-ics/commit/da7b79c1377de8a2f7e9e13ba06bca941fd8bfe5))

## [1.3.3](https://github.com/wielorzeczownik/ahe-ics/compare/v1.3.2...v1.3.3) - 2026-07-20

### Build System

- Update rust:1.97-trixie docker digest to 9a2cd30 ([6177be6](https://github.com/wielorzeczownik/ahe-ics/commit/6177be6e7c5d073066f164a92dddf041d044fa22))
- Update rust:1.97-alpine docker digest to 3c38f3f ([363fa60](https://github.com/wielorzeczownik/ahe-ics/commit/363fa602bc562f810ddbc65a88381db6db86658c))

### Dependencies

- Update debian:trixie-slim docker digest to 020c0d2 ([c71bf25](https://github.com/wielorzeczownik/ahe-ics/commit/c71bf251035bf6d33ef4b936e5bb71d9a170d928))

## [1.3.2](https://github.com/wielorzeczownik/ahe-ics/compare/v1.3.1...v1.3.2) - 2026-07-19

### CI/CD

- Update taiki-e/install-action action to v2.83.2 (#138) ([d3e31ac](https://github.com/wielorzeczownik/ahe-ics/commit/d3e31ac6ad55ffc88e184e50b9c4869608be532c))
- Update taiki-e/install-action action to v2.83.1 (#137) ([5a1abe9](https://github.com/wielorzeczownik/ahe-ics/commit/5a1abe9c51444f7a5667033e868695e113786500))
- Update taiki-e/install-action action to v2.83.0 ([b9c784e](https://github.com/wielorzeczownik/ahe-ics/commit/b9c784ed63fe846cd606b63d90c57f24b05f9ea2))
- Update taiki-e/install-action action to v2.82.11 (#134) ([afa3fda](https://github.com/wielorzeczownik/ahe-ics/commit/afa3fda2fb159f0d647d9752987aca7ef347c328))
- Update taiki-e/install-action action to v2.82.10 (#131) ([fe74fec](https://github.com/wielorzeczownik/ahe-ics/commit/fe74fecd41f4ca8caf5e485684fa54229f5f7bd9))

### Dependencies

- Update rust crate tokio to v1.52.4 (#139) ([a4dcd3f](https://github.com/wielorzeczownik/ahe-ics/commit/a4dcd3f4268b59627863a18c6959b7941edf9b74))

## [1.3.1](https://github.com/wielorzeczownik/ahe-ics/compare/v1.3.0...v1.3.1) - 2026-07-13

### Performance

- Compress logo from 88 KB to 8.6 KB ([0038164](https://github.com/wielorzeczownik/ahe-ics/commit/0038164f9c689f73613d86fc7737b8186b01629a))

### Build System

- Update rust docker tag to v1.97 (#130) ([7e881c9](https://github.com/wielorzeczownik/ahe-ics/commit/7e881c967325491b1a78e12c4d3c0084854eaba4))

### CI/CD

- Update taiki-e/install-action action to v2.82.9 (#129) ([655424f](https://github.com/wielorzeczownik/ahe-ics/commit/655424fcae6a8083283fcc81ab3eaea28704ba84))
- Update davidanson/markdownlint-cli2-action action to v24 ([de1010b](https://github.com/wielorzeczownik/ahe-ics/commit/de1010b0af95c13b7224c2ff61aff241f1fb0afe))
- Update taiki-e/install-action action to v2.82.8 (#127) ([61ef50b](https://github.com/wielorzeczownik/ahe-ics/commit/61ef50b526cd825557f598d39457b9f951f1183b))
- Update docker/login-action action to v4.4.0 (#126) ([2b7e92a](https://github.com/wielorzeczownik/ahe-ics/commit/2b7e92a34d8355fe831ccf88a4aba5283b824568))
- Set OCI image description on multi-arch manifests ([045509f](https://github.com/wielorzeczownik/ahe-ics/commit/045509fd10ecd48a3f9c2fc3556b3df3dfd1dfbf))
- Update docker actions ([beed3be](https://github.com/wielorzeczownik/ahe-ics/commit/beed3be22f4ddbc1ced789ff9f5573f8d593ae9d))

## [1.3.0](https://github.com/wielorzeczownik/ahe-ics/compare/v1.2.7...v1.3.0) - 2026-07-09

### Features

- Add event colours, reminders, status and categories ([88786f1](https://github.com/wielorzeczownik/ahe-ics/commit/88786f1153f2f459b8609f4720817e5b3982a707))
- Label resits and filter exams by student section ([ca22bcc](https://github.com/wielorzeczownik/ahe-ics/commit/ca22bcc0ff215f4b6acc655a6968514109ad7f5e))

### Refactoring

- Inline single-use constants and drop constants.rs ([1ec6879](https://github.com/wielorzeczownik/ahe-ics/commit/1ec6879f33be444a3e2d3497d4cf8ff4574ce4ff))

### CI/CD

- Update docker actions (#124) ([50ec83f](https://github.com/wielorzeczownik/ahe-ics/commit/50ec83f83db357c67dae30398ad6ec291c481a6f))
- Update taiki-e/install-action action to v2.82.7 (#123) ([74e7829](https://github.com/wielorzeczownik/ahe-ics/commit/74e782937c7bf534cca9e7e9e180190894e9d2d0))

### Dependencies

- Resolve audit advisories ([5eda8f4](https://github.com/wielorzeczownik/ahe-ics/commit/5eda8f4ac2ed5f1db2c3c5772243582038c82894))

## [1.2.7](https://github.com/wielorzeczownik/ahe-ics/compare/v1.2.6...v1.2.7) - 2026-07-06

### CI/CD

- Exclude auto-generated CHANGELOG.md ([b392c18](https://github.com/wielorzeczownik/ahe-ics/commit/b392c181fd4acba6069f74ee181b6e5df8f56a39))
- Update taiki-e/install-action action to v2.82.6 (#122) ([6b4ff22](https://github.com/wielorzeczownik/ahe-ics/commit/6b4ff2238e9748536cd5db34a6ecb7fe095662eb))
- Update taiki-e/install-action action to v2.82.5 (#121) ([59de044](https://github.com/wielorzeczownik/ahe-ics/commit/59de044bd761d673b1a92e17ed9288752e318543))
- Update taiki-e/install-action action to v2.82.4 (#120) ([66f6378](https://github.com/wielorzeczownik/ahe-ics/commit/66f6378beee3b80e071a18a69ad80eb2268bdcf0))
- Update taiki-e/install-action action to v2.82.3 (#119) ([4e69b51](https://github.com/wielorzeczownik/ahe-ics/commit/4e69b51698ebc1bfbab4f2dc0d4a9bbcc37dfd93))

### Miscellaneous

- Enable strict clippy pedantic lints ([a28de28](https://github.com/wielorzeczownik/ahe-ics/commit/a28de280d5eda1cf0f97d797260e54244080cacf))

## [1.2.6](https://github.com/wielorzeczownik/ahe-ics/compare/v1.2.5...v1.2.6) - 2026-06-29

### CI/CD

- Update taiki-e/install-action action to v2.82.2 (#115) ([25db76c](https://github.com/wielorzeczownik/ahe-ics/commit/25db76c02f50119fd343a84b82930921d748e75c))

### Dependencies

- Update rust crate anyhow to v1.0.103 (#116) ([d5b9590](https://github.com/wielorzeczownik/ahe-ics/commit/d5b95909ed084254e83f41edca7d55c640ad9a68))

## [1.2.5](https://github.com/wielorzeczownik/ahe-ics/compare/v1.2.4...v1.2.5) - 2026-06-28

### CI/CD

- Update taiki-e/install-action action to v2.82.1 (#113) ([c42f2e8](https://github.com/wielorzeczownik/ahe-ics/commit/c42f2e8bc74d76982ed10276564b97ec949740bc))

### Dependencies

- Update rust crate icalendar to v0.17.12 (#114) ([16fb7c0](https://github.com/wielorzeczownik/ahe-ics/commit/16fb7c0669757536bc8a072f3957a172452d97b4))

## [1.2.4](https://github.com/wielorzeczownik/ahe-ics/compare/v1.2.3...v1.2.4) - 2026-06-27

### Dependencies

- Update debian:trixie-slim docker digest to 28de087 ([612df98](https://github.com/wielorzeczownik/ahe-ics/commit/612df98d4b23aaaa2a923b71613946158d887838))

## [1.2.3](https://github.com/wielorzeczownik/ahe-ics/compare/v1.2.2...v1.2.3) - 2026-06-27

### Build System

- Update alpine:latest docker digest to 28bd5fe ([54af439](https://github.com/wielorzeczownik/ahe-ics/commit/54af43932adb8bbf0ffec9b947990a0c3c8409ab))
- Update rust:1.96-alpine docker digest to f87aa87 ([d26c71d](https://github.com/wielorzeczownik/ahe-ics/commit/d26c71dea61bb8d4cf36b7d5d6c152007f163fcc))
- Update rust:1.96-trixie docker digest to 6df234c ([98a6e14](https://github.com/wielorzeczownik/ahe-ics/commit/98a6e14d3484d53e98d474a9970ae32f998c918f))
- Update alpine:latest docker digest to a2d49ea ([7e34042](https://github.com/wielorzeczownik/ahe-ics/commit/7e34042ee69f48d99294554bfb16a9a558e039dc))
- Update rust:1.96-trixie docker digest to 4fd8406 ([bb19b8b](https://github.com/wielorzeczownik/ahe-ics/commit/bb19b8b48bc1805098f23488bc38143d3e6c2cd8))
- Update rust:1.96-alpine docker digest to 2ea3db1 ([9adc3d2](https://github.com/wielorzeczownik/ahe-ics/commit/9adc3d262fda88db0487e21582ef95085287f078))

### CI/CD

- Update softprops/action-gh-release action to v3.0.1 (#112) ([288be3e](https://github.com/wielorzeczownik/ahe-ics/commit/288be3e0e8de3f28e1f26c9020fc54e1c6b3c532))
- Update actions/checkout action to v7 ([27d10d3](https://github.com/wielorzeczownik/ahe-ics/commit/27d10d3983d9adab2cc20aacd29254d03410ec6e))
- Update taiki-e/install-action action to v2.82.0 (#111) ([c129fac](https://github.com/wielorzeczownik/ahe-ics/commit/c129fac2ab02393c525886c2649f7864532d6662))
- Update taiki-e/install-action action to v2.81.11 ([1d26e20](https://github.com/wielorzeczownik/ahe-ics/commit/1d26e20f1cd61e1e3e480e385c44f6773efb9a23))
- Update taiki-e/install-action action to v2.81.10 (#107) ([0f7d96d](https://github.com/wielorzeczownik/ahe-ics/commit/0f7d96d9f97ee480da3c17b480ceabd668292a51))
- Update taiki-e/install-action action to v2.81.9 (#106) ([cb78ce7](https://github.com/wielorzeczownik/ahe-ics/commit/cb78ce7b35835d76a6c706aec3f985a8023eff68))
- Update taiki-e/install-action action to v2.81.8 (#103) ([2402800](https://github.com/wielorzeczownik/ahe-ics/commit/240280004e6704cfa5d4195ad2f6fb205d08ec81))
- Update taiki-e/install-action action to v2.81.7 (#102) ([97d5b3b](https://github.com/wielorzeczownik/ahe-ics/commit/97d5b3bffb2062ed120fbaae008070a871bed694))
- Update taiki-e/install-action action to v2.81.6 (#101) ([50d205d](https://github.com/wielorzeczownik/ahe-ics/commit/50d205d0bc58a69a32087cc37bc169ae8d296c83))
- Update taiki-e/install-action action to v2.81.5 (#100) ([8578a6d](https://github.com/wielorzeczownik/ahe-ics/commit/8578a6d8ab47f5aff1acbdbff7735957cddf5eed))
- Update taiki-e/install-action action to v2.81.3 (#96) ([5e531b8](https://github.com/wielorzeczownik/ahe-ics/commit/5e531b8c1108022d10499ba1fd7f94e57e1fd968))
- Update actions/checkout action to v6.0.3 (#94) ([2a44598](https://github.com/wielorzeczownik/ahe-ics/commit/2a44598e5df0982fb443c17e08b11fe792beb5f7))
- Update taiki-e/install-action action to v2.81.2 (#93) ([a2519a6](https://github.com/wielorzeczownik/ahe-ics/commit/a2519a68396e098d4c896b135967ac7adb682378))
- Update taiki-e/install-action action to v2.81.1 (#92) ([0182351](https://github.com/wielorzeczownik/ahe-ics/commit/0182351b543a8637a683be2914fe5c0069c5746f))

### Dependencies

- Resolve audit advisories ([1e92bab](https://github.com/wielorzeczownik/ahe-ics/commit/1e92babcded8ff2340f0f42dc68b77ded1f5a2ac))

## [1.2.2](https://github.com/wielorzeczownik/ahe-ics/compare/v1.2.1...v1.2.2) - 2026-06-07

### CI/CD

- Update taiki-e/install-action action to v2.81.0 ([5592920](https://github.com/wielorzeczownik/ahe-ics/commit/559292052eba98c0278be0a237c827cfb9ba3029))
- Update taiki-e/install-action action to v2.80.0 (#89) ([14d0c9e](https://github.com/wielorzeczownik/ahe-ics/commit/14d0c9ecaa62217ece15fda965e9dd235ecfae92))
- Update taiki-e/install-action action to v2.79.15 (#88) ([73d7a90](https://github.com/wielorzeczownik/ahe-ics/commit/73d7a906ec35257b791616b6bda30287bdb189a8))

### Dependencies

- Update rust crate chrono to v0.4.45 ([9597748](https://github.com/wielorzeczownik/ahe-ics/commit/9597748ef718e6ad209bfda917efa049dfccef1d))

## [1.2.1](https://github.com/wielorzeczownik/ahe-ics/compare/v1.2.0...v1.2.1) - 2026-06-06

### Documentation

- Docs: allow sibling duplicate headings in markdownlint ([8163a88](https://github.com/wielorzeczownik/ahe-ics/commit/8163a88ea0c04339f712d2dc641952d3023ead5e))

### Build System

- Update rust docker tag to v1.96 ([6c55851](https://github.com/wielorzeczownik/ahe-ics/commit/6c5585121c8f4629bd8a609d0afdd303986a014d))
- Update rust:1.95-trixie docker digest to f49565f ([b6de8bd](https://github.com/wielorzeczownik/ahe-ics/commit/b6de8bde3b1af0fcc1af5f551dda05dff92f2ab1))

### CI/CD

- Update taiki-e/install-action action to v2.79.14 ([db7a355](https://github.com/wielorzeczownik/ahe-ics/commit/db7a355b93c52917b2137d71ce91c008703d413d))
- Update taiki-e/install-action action to v2.79.13 (#85) ([1b5d8ec](https://github.com/wielorzeczownik/ahe-ics/commit/1b5d8ec11a1efccc439387f7e8b3db41df1e966f))
- Update taiki-e/install-action action to v2.79.12 (#84) ([fbc1b98](https://github.com/wielorzeczownik/ahe-ics/commit/fbc1b9859aada0710947d6d62bf2b734c06cdf4a))
- Update taiki-e/install-action action to v2.79.11 (#83) ([ee335af](https://github.com/wielorzeczownik/ahe-ics/commit/ee335af653dd39dae6f5ee73b1e8520336d71b1b))
- Update docker actions to v4.1.0 (#82) ([e0d6a71](https://github.com/wielorzeczownik/ahe-ics/commit/e0d6a71f670e7c46317d06f189fcbd5a2c361832))
- Update taiki-e/install-action action to v2.79.10 (#81) ([7337141](https://github.com/wielorzeczownik/ahe-ics/commit/7337141102522ace35bcebf06884c48edfb85149))
- Update taiki-e/install-action action to v2.79.9 (#80) ([7afcffb](https://github.com/wielorzeczownik/ahe-ics/commit/7afcffbcf85d9288530f4a1048ce248d5925ee74))
- Update renovate.json ([f4d7b12](https://github.com/wielorzeczownik/ahe-ics/commit/f4d7b12e532a4bcf7aece3ff18574e2a5ca6ca98))
- Update taiki-e/install-action action to v2.79.8 (#79) ([e7f532f](https://github.com/wielorzeczownik/ahe-ics/commit/e7f532f37a00a60ce513a5a1a86ecdd390361155))
- Update taiki-e/install-action action to v2.79.7 (#77) ([40ca174](https://github.com/wielorzeczownik/ahe-ics/commit/40ca1748b7c306160b27b6f9dfb8a306acf4da6e))
- Update taiki-e/install-action action to v2.79.6 (#76) ([2cb25b9](https://github.com/wielorzeczownik/ahe-ics/commit/2cb25b9c8bded91b376b9c96a6d8bded88c4d70a))

### Dependencies

- Update rust crate icalendar to v0.17.11 (#87) ([2425dd6](https://github.com/wielorzeczownik/ahe-ics/commit/2425dd6b6e1f02351170267c08c52b3ae5e03362))

## [1.2.0](https://github.com/wielorzeczownik/ahe-ics/compare/v1.1.11...v1.2.0) - 2026-05-30

### Features

- Add shared multi-user stateless variant (ahe-ics-shared) ([967600a](https://github.com/wielorzeczownik/ahe-ics/commit/967600ad9dccb3c421e503d909795309ad0253e9))

### CI/CD

- Update taiki-e/install-action action to v2.79.5 (#75) ([24b4a29](https://github.com/wielorzeczownik/ahe-ics/commit/24b4a29cfbc083186c152796e059dfe8bf794ac7))
- Update docker actions (#71) ([95d73bc](https://github.com/wielorzeczownik/ahe-ics/commit/95d73bc5538d91f8d3ffe1472533a22f8979e0c8))
- Update taiki-e/install-action action to v2.79.4 (#74) ([c503a02](https://github.com/wielorzeczownik/ahe-ics/commit/c503a0245f807635948e06edb770268ff577c7fb))

## [1.1.11](https://github.com/wielorzeczownik/ahe-ics/compare/v1.1.10...v1.1.11) - 2026-05-29

### CI/CD

- Suppress DL3008 inline in Dockerfile ([aa0c5ef](https://github.com/wielorzeczownik/ahe-ics/commit/aa0c5eff6a6306b725204ba51d3cdcfe4ebedf4b))
- Suppress DL3008 inline in Dockerfile ([04fa6fb](https://github.com/wielorzeczownik/ahe-ics/commit/04fa6fba8e5ac7c5221e48e260b2fe12c1b59f5e))
- Suppress DL3008 inline in Dockerfile ([40617d8](https://github.com/wielorzeczownik/ahe-ics/commit/40617d8fa6772b8a1d25d719711c2a5fb2bd591d))

### Dependencies

- Update rust crate reqwest to v0.13.4 (#73) ([1d4d7a9](https://github.com/wielorzeczownik/ahe-ics/commit/1d4d7a9445601b3e4d14c51fd3443d60c4f5d17a))

### Other

- Update Dockerfile.alpine ([4be1c32](https://github.com/wielorzeczownik/ahe-ics/commit/4be1c323ce9dc35bbd6ccd4ec01bb451ce89c906))

## [1.1.10](https://github.com/wielorzeczownik/ahe-ics/compare/v1.1.9...v1.1.10) - 2026-05-24

### Build System

- Update rust:1.95-trixie docker digest to 0861191 ([3b331dd](https://github.com/wielorzeczownik/ahe-ics/commit/3b331dd99459daadba87397243b34d1978255dad))
- Update dependency alpine_3_23/curl to v8.19.0-r0 ([913bf5b](https://github.com/wielorzeczownik/ahe-ics/commit/913bf5b0e9ffa06f84f45f1bc16edab001957e39))
- Update dependency debian_13/curl to v8.14.1-2+deb13u3 ([e0e975c](https://github.com/wielorzeczownik/ahe-ics/commit/e0e975c085770c643cd3de02819ff0327ff50f00))
- Update rust:1.95-trixie docker digest to 39d8cb3 ([cad611e](https://github.com/wielorzeczownik/ahe-ics/commit/cad611eb45c0f65d9e817425c4bed0eab73849a1))

### CI/CD

- Update taiki-e/install-action action to v2.79.0 ([5324f8e](https://github.com/wielorzeczownik/ahe-ics/commit/5324f8e0aefd2b3e7557e2afd7b6dfb316a7d30d))
- Update taiki-e/install-action action to v2.77.5 ([5487691](https://github.com/wielorzeczownik/ahe-ics/commit/5487691099541dba8a89c48577084da788375823))
- Update taiki-e/install-action action to v2.77.4 ([3a5af87](https://github.com/wielorzeczownik/ahe-ics/commit/3a5af870e8e1b736cbb1dc79e47efe136c214873))
- Update taiki-e/install-action action to v2.77.3 ([b3324ef](https://github.com/wielorzeczownik/ahe-ics/commit/b3324efb49585ceb04b767483b91549a5e3e5f2c))
- Update taiki-e/install-action action to v2.77.1 (#60) ([0f10054](https://github.com/wielorzeczownik/ahe-ics/commit/0f1005439f091ba2fc0621d8c98a7a16dd2c0b5e))
- Update taiki-e/install-action action to v2.77.0 (#59) ([5453f02](https://github.com/wielorzeczownik/ahe-ics/commit/5453f02c7cf756cc2597e173c2512426102cf982))

### Dependencies

- Update debian:trixie-slim docker digest to b6e2a15 ([51b6332](https://github.com/wielorzeczownik/ahe-ics/commit/51b6332f74df28031d6e13e170cfd2ee64cac4dc))
- Update rust crate serde_json to v1.0.150 ([b7d8900](https://github.com/wielorzeczownik/ahe-ics/commit/b7d890034f1925d5b344a0556be27c9bc8cc4dd8))

## [1.1.9](https://github.com/wielorzeczownik/ahe-ics/compare/v1.1.8...v1.1.9) - 2026-05-11

### CI/CD

- Update davidanson/markdownlint-cli2-action action to v23.2.0 ([83c616e](https://github.com/wielorzeczownik/ahe-ics/commit/83c616e15fbf387630f661ee6beb0af7b999d74e))

### Dependencies

- Update rust crate tokio to v1.52.3 (#58) ([363c322](https://github.com/wielorzeczownik/ahe-ics/commit/363c3229778b507efe89b3b26dc69347134ef1b1))

## [1.1.8](https://github.com/wielorzeczownik/ahe-ics/compare/v1.1.7...v1.1.8) - 2026-05-10

### Build System

- Update rust:1.95-trixie docker digest to 5b1e348 ([facffa7](https://github.com/wielorzeczownik/ahe-ics/commit/facffa7a41faeaccd56d26f57cfb14963b85aaf1))
- Update rust:1.95-trixie docker digest to 1ce09ea ([f53e538](https://github.com/wielorzeczownik/ahe-ics/commit/f53e53871d65be1effcf62e681ae7adb29c2eaad))

### CI/CD

- Update taiki-e/install-action action to v2.75.30 (#57) ([f552f26](https://github.com/wielorzeczownik/ahe-ics/commit/f552f269c1bcd8182ccef280821bf4aa23951e85))
- Update taiki-e/install-action action to v2.75.29 (#56) ([48c6461](https://github.com/wielorzeczownik/ahe-ics/commit/48c6461e2a81eb6cb550eb72e526f8f003e1ee9d))
- Update taiki-e/install-action action to v2.75.28 (#52) ([d635908](https://github.com/wielorzeczownik/ahe-ics/commit/d6359083c088b76320372720c186b3069a23da6d))

### Dependencies

- Update debian:trixie-slim docker digest to 109e2c6 ([ebdda7b](https://github.com/wielorzeczownik/ahe-ics/commit/ebdda7bc323516d11d5302374e3a7aa155a34dbd))

## [1.1.7](https://github.com/wielorzeczownik/ahe-ics/compare/v1.1.6...v1.1.7) - 2026-05-07

### Documentation

- Simplify PR template ([ff55c6a](https://github.com/wielorzeczownik/ahe-ics/commit/ff55c6aae5a2cf5272aaf73a118bc56e353a8f92))
- Rewrite contributing guide ([6aeec99](https://github.com/wielorzeczownik/ahe-ics/commit/6aeec9983e6d8265db24ba59971637ce6d5579a7))
- Update pull_request_template.md ([51ccc3a](https://github.com/wielorzeczownik/ahe-ics/commit/51ccc3a2de28416b52393e42e84683d5c07322bc))
- Update enforcement contact in CODE_OF_CONDUCT ([658f576](https://github.com/wielorzeczownik/ahe-ics/commit/658f5762e9fed7406bf803ac7147dcdf6366b48a))

### Build System

- Update rust:1.95-trixie docker digest to a9cfb75 ([7114c3b](https://github.com/wielorzeczownik/ahe-ics/commit/7114c3b2034aed02cf64d6d2ca4c4d43155b6c28))

### CI/CD

- Update taiki-e/install-action action to v2.75.27 (#49) ([78206da](https://github.com/wielorzeczownik/ahe-ics/commit/78206da7bcaaf58bdee0e97e820399592834c68c))
- Update taiki-e/install-action action to v2.75.26 (#48) ([e31e22e](https://github.com/wielorzeczownik/ahe-ics/commit/e31e22e34a6c0c684914b7fcedf6dfb3073c4500))
- Update davidanson/markdownlint-cli2-action action to v23.1.0 (#47) ([75d476b](https://github.com/wielorzeczownik/ahe-ics/commit/75d476b27086c5c1687975025e3b9194b6ad6cbb))
- Update taiki-e/install-action action to v2.75.25 (#46) ([6ff75df](https://github.com/wielorzeczownik/ahe-ics/commit/6ff75df04805a9a4748e0aad6f7b580099105091))
- Update taiki-e/install-action action to v2.75.24 (#45) ([adbd315](https://github.com/wielorzeczownik/ahe-ics/commit/adbd315710cdf92bcdc68961e34daa83af2a9a1e))
- Remove persist-credentials to allow audit workflow to push ([b9c7d90](https://github.com/wielorzeczownik/ahe-ics/commit/b9c7d9018cf5c78e483ec91cf97255b8e9bfed45))
- Scope Docker cache per matrix ([7288836](https://github.com/wielorzeczownik/ahe-ics/commit/728883615e3b0e66b1764918bd1abb43605d8817))
- Update aquasecurity/trivy-action action to v0.36.0 (#44) ([5dcc866](https://github.com/wielorzeczownik/ahe-ics/commit/5dcc866c73a0ad2d38a7d3a35db948820d39aa09))

### Dependencies

- Update rust crate tokio to v1.52.2 (#50) ([ac0c7ab](https://github.com/wielorzeczownik/ahe-ics/commit/ac0c7aba8a7a3c7fc85cebd47f9edc109d451ad6))

## [1.1.6](https://github.com/wielorzeczownik/ahe-ics/compare/v1.1.5...v1.1.6) - 2026-04-27

### Documentation

- Update Polish README ([2b198dd](https://github.com/wielorzeczownik/ahe-ics/commit/2b198dd881a43ee7e9b513a3fc3e273fc94736cf))
- Fix MD032 blanks-around-lists in README files ([ba6c2d3](https://github.com/wielorzeczownik/ahe-ics/commit/ba6c2d3fc19e4b39642fb737426a863e9b73b962))
- Update CONTRIBUTING and PR template to reflect new CI checks ([99d1e87](https://github.com/wielorzeczownik/ahe-ics/commit/99d1e87553ae1a69b42a0983cb2a5e3b50fb8a84))

### Build System

- Add repology package version tracking via renovate ARG pattern ([232e92d](https://github.com/wielorzeczownik/ahe-ics/commit/232e92dcac55221e28fcc21c233a40e87e994b2b))
- Pin apk package versions in Dockerfile.alpine ([0a9c082](https://github.com/wielorzeczownik/ahe-ics/commit/0a9c0820bc633c0531e39a130ff133aec8bfc4f4))
- Pin apt package versions in Dockerfile ([77d2609](https://github.com/wielorzeczownik/ahe-ics/commit/77d260918a8fb74234b3c418acbbdc5f46174a0a))
- Update rust:1.95-trixie docker digest to e4f09e8 ([c83c940](https://github.com/wielorzeczownik/ahe-ics/commit/c83c940662b6b0a313cc3fe38b10374812e93d52))

### CI/CD

- Pin action versions to exact semver ([a4b2415](https://github.com/wielorzeczownik/ahe-ics/commit/a4b2415095e5270245e9115120be3a0d16d5a04c))
- Add minimumReleaseAge and group docker and artifact actions in renovate ([dc5a56a](https://github.com/wielorzeczownik/ahe-ics/commit/dc5a56acb84816afdd52be03d112edf090383d06))
- Harden audit workflow with permissions, timeout and persist-credentials ([15d3de2](https://github.com/wielorzeczownik/ahe-ics/commit/15d3de29d97ec343e068b7776c3755b47d2cc3b3))
- Harden release workflow with permissions, timeouts, persist-credentials and provenance ([425c144](https://github.com/wielorzeczownik/ahe-ics/commit/425c14466c34b76a1468b93678e0c6b8b5ab2e71))
- Split validate into named jobs with timeouts, shfmt, markdownlint and smoke-build with Trivy ([1376a6e](https://github.com/wielorzeczownik/ahe-ics/commit/1376a6eb79ac3ff30110184036a78b364d059939))
- Extract bump-version inline script to scripts/bump-version.sh ([59cdb5c](https://github.com/wielorzeczownik/ahe-ics/commit/59cdb5c6586c036b0c131711639ee3d5137aefa3))

### Dependencies

- Update rust crate reqwest to v0.13.3 ([6825e64](https://github.com/wielorzeczownik/ahe-ics/commit/6825e642410cbf063489711da81da5d765ccf9de))

### Miscellaneous

- Rename .prettierrc.json to .prettierrc ([09c468f](https://github.com/wielorzeczownik/ahe-ics/commit/09c468f1ac4d1b726e1b5a4603b62fd52eb16e27))
- Remove unused MD028 from markdownlint config ([b24b46f](https://github.com/wielorzeczownik/ahe-ics/commit/b24b46fafeb4a18f8b8e237d2a8f9f34835ef33b))
- Add MD028 to markdownlint config ([13cccfc](https://github.com/wielorzeczownik/ahe-ics/commit/13cccfcb74b85438328dc36f51c573304190f0a4))

## [1.1.5](https://github.com/wielorzeczownik/ahe-ics/compare/v1.1.4...v1.1.5) - 2026-04-22

### Dependencies

- Migrate base images from bookworm to trixie ([0c637f6](https://github.com/wielorzeczownik/ahe-ics/commit/0c637f6ed47c1defa8d4781231bfbd636a05357b))

## [1.1.4](https://github.com/wielorzeczownik/ahe-ics/compare/v1.1.3...v1.1.4) - 2026-04-22

### Build System

- Update rust:1.95-bookworm docker digest to 6bb82db ([d2eaefe](https://github.com/wielorzeczownik/ahe-ics/commit/d2eaefec5345582e994301bc749a5d8001b37772))
- Update rust:1.95-bookworm docker digest to f245d2f ([a986914](https://github.com/wielorzeczownik/ahe-ics/commit/a9869141792af1824863d501cf53e7b258568371))

### Dependencies

- Resolve audit advisories ([83a8a87](https://github.com/wielorzeczownik/ahe-ics/commit/83a8a87326b1541774d595b24d5ad4949dcc0e07))

## [1.1.3](https://github.com/wielorzeczownik/ahe-ics/compare/v1.1.2...v1.1.3) - 2026-04-22

### Dependencies

- Update debian:bookworm-slim docker digest to f9c6a2f ([50b25cb](https://github.com/wielorzeczownik/ahe-ics/commit/50b25cbab1b9f078448ce907610a892742f4b866))

## [1.1.2](https://github.com/wielorzeczownik/ahe-ics/compare/v1.1.1...v1.1.2) - 2026-04-17

### Bug Fixes

- Cargo meta fix ([27ba0f2](https://github.com/wielorzeczownik/ahe-ics/commit/27ba0f2225a4849343d3b5448c697f2d3ed158a7))

### Documentation

- Add armv7 and i686-linux download links ([3c10895](https://github.com/wielorzeczownik/ahe-ics/commit/3c10895208a62ac4b6cab798775c401172acf648))

### Build System

- Update rust:1.95-bookworm docker digest to 225aa82 ([ace9663](https://github.com/wielorzeczownik/ahe-ics/commit/ace9663b3a2d07627fadc8e6935780946c40f09d))
- Update rust docker tag to v1.95 ([9b2832e](https://github.com/wielorzeczownik/ahe-ics/commit/9b2832e78c0444c16ea0fcd678b60e9938d11b50))

### CI/CD

- Add armv7 and i686-linux build targets ([9406db7](https://github.com/wielorzeczownik/ahe-ics/commit/9406db7c271163fd0bcd658cfe2ca1703350822d))

### Miscellaneous

- Add OCI image labels ([61fe07d](https://github.com/wielorzeczownik/ahe-ics/commit/61fe07dbfef4acbfdeb148c16b41f2e0e5a745cc))

## [1.1.1](https://github.com/wielorzeczownik/ahe-ics/compare/v1.1.0...v1.1.1) - 2026-04-17

### Dependencies

- Update rust crate tokio to v1.52.1 (#35) ([d6624d2](https://github.com/wielorzeczownik/ahe-ics/commit/d6624d249913ae368c9d0c5dbce6693cc4de4cad))

## [1.1.0](https://github.com/wielorzeczownik/ahe-ics/compare/v1.0.4...v1.1.0) - 2026-04-16

### Features

- Add Alpine variant and expand platform support ([67209be](https://github.com/wielorzeczownik/ahe-ics/commit/67209bebaf9c804ebd03ae2af03dea9bb09949de))
- Add Alpine variant and expand platform support ([5f43a76](https://github.com/wielorzeczownik/ahe-ics/commit/5f43a7690e72ec9c09df9d8301b4db52a3e6dfd8))
- Add Alpine variant ([b1edde6](https://github.com/wielorzeczownik/ahe-ics/commit/b1edde6e8cc72eb1ad29e5b5df51b52f49d2066a))

### Documentation

- Logo change ([87bbfbc](https://github.com/wielorzeczownik/ahe-ics/commit/87bbfbc03d8de4fe5b5c41781004285038c08a2e))

### Dependencies

- Resolve audit advisories ([e8512e9](https://github.com/wielorzeczownik/ahe-ics/commit/e8512e9bca426d97a1d60c470849cad130fd4a67))

## [1.0.4](https://github.com/wielorzeczownik/ahe-ics/compare/v1.0.3...v1.0.4) - 2026-04-15

### Dependencies

- Update rust crate tokio to v1.52.0 (#34) ([5b23baf](https://github.com/wielorzeczownik/ahe-ics/commit/5b23baf482e9e3b8ccffad16c309682c5d3d58d8))

## [1.0.3](https://github.com/wielorzeczownik/ahe-ics/compare/v1.0.2...v1.0.3) - 2026-04-14

### CI/CD

- Update softprops/action-gh-release action to v3 ([2ffabea](https://github.com/wielorzeczownik/ahe-ics/commit/2ffabea0bc4e056682287513f4bf09b86b490e46))

### Dependencies

- Update rust crate axum to v0.8.9 (#33) ([3d157df](https://github.com/wielorzeczownik/ahe-ics/commit/3d157df8dface66bf2fee78339eadc1cbc212635))

## [1.0.2](https://github.com/wielorzeczownik/ahe-ics/compare/v1.0.1...v1.0.2) - 2026-04-08

### Build System

- Update rust:1.94-bookworm docker digest to 6ae102b ([07b9bcc](https://github.com/wielorzeczownik/ahe-ics/commit/07b9bcc30b171da98a32aae54c83a0b369ad0370))
- Update rust:1.94-bookworm docker digest to 1685eb7 ([79af1d9](https://github.com/wielorzeczownik/ahe-ics/commit/79af1d96d2435bda56a7f2ef94275261d216f3fc))
- Update rust:1.94-bookworm docker digest to 19addcc ([638ff0b](https://github.com/wielorzeczownik/ahe-ics/commit/638ff0bd54f02dd70fb113f8f0c71b0ad4c863f1))

### Dependencies

- Update rust crate tokio to v1.51.1 ([cf5cbfa](https://github.com/wielorzeczownik/ahe-ics/commit/cf5cbfa5c708f1cb82fd567941d35938a11e7b18))

## [1.0.1](https://github.com/wielorzeczownik/ahe-ics/compare/v1.0.0...v1.0.1) - 2026-04-07

### Build System

- Pin docker digest ([0bc2b0c](https://github.com/wielorzeczownik/ahe-ics/commit/0bc2b0c8533ff58376e40b38b8937a0becdc5e39))

### Dependencies

- Update debian:bookworm-slim docker digest to 4724b8c ([89455d4](https://github.com/wielorzeczownik/ahe-ics/commit/89455d4ceab3acf59994ac304adc2bc57394bd9c))

### Other

- Pin base image to digest ([443602a](https://github.com/wielorzeczownik/ahe-ics/commit/443602af9a812cb01359c0890d8edd186b9dc982))

## [1.0.0](https://github.com/wielorzeczownik/ahe-ics/compare/v0.5.12...v1.0.0) - 2026-04-05

### Breaking Changes

- Remove /openapi.json endpoint and AHE_OPENAPI_ENABLED config ([ad9e72f](https://github.com/wielorzeczownik/ahe-ics/commit/ad9e72fd7414b24ca804e228d75cd4f6ae0d453a))

### Bug Fixes

- Install cargo-audit with fix feature ([7f4d948](https://github.com/wielorzeczownik/ahe-ics/commit/7f4d948148b2800aecf39f46318aab468a2c0c33))

### Documentation

- Remove openapi references from README and .env.example ([0b2e3b1](https://github.com/wielorzeczownik/ahe-ics/commit/0b2e3b1f55f8fe77c010bf1fd4253a041a53310d))

### Miscellaneous

- Remove utoipa dependency ([fbe4d0a](https://github.com/wielorzeczownik/ahe-ics/commit/fbe4d0aef236a1b0fa06cc3633d8f62a90678570))

## [0.5.12](https://github.com/wielorzeczownik/ahe-ics/compare/v0.5.11...v0.5.12) - 2026-04-04

### Documentation

- Document new build targets and update Apple Silicon to M4 ([ab60c6f](https://github.com/wielorzeczownik/ahe-ics/commit/ab60c6f5319aebcd5a33f09f9beffbfe2130afdf))

### CI/CD

- Add musl, Windows ARM64, and i686 targets ([a8a3242](https://github.com/wielorzeczownik/ahe-ics/commit/a8a324222489addc8f8982cfb63ac33f099a2d44))

### Dependencies

- Add package metadata to Cargo.toml ([b6795bc](https://github.com/wielorzeczownik/ahe-ics/commit/b6795bc23845769bff567de1bf8a96f04bc8a782))

## [0.5.11](https://github.com/wielorzeczownik/ahe-ics/compare/v0.5.10...v0.5.11) - 2026-04-04

### Documentation

- Replace hyphens ([adf0a39](https://github.com/wielorzeczownik/ahe-ics/commit/adf0a39cc898e89c52bc4e255a7be3c77699bdba))
- Update python docker tag to v3.14 ([e244876](https://github.com/wielorzeczownik/ahe-ics/commit/e2448769a4ff69a59b5bc6fdc5b433644a060d45))
- SEO improvements ([b910943](https://github.com/wielorzeczownik/ahe-ics/commit/b9109431bf84dcb2260197b3c5e7c65321c488c5))
- Add Polish README, SEO improvements, and direct download links ([66332c2](https://github.com/wielorzeczownik/ahe-ics/commit/66332c2c22eedd9203b95c32be018113f232fe60))

### CI/CD

- Remove [skip ci] ([f8d3a06](https://github.com/wielorzeczownik/ahe-ics/commit/f8d3a065fe2f7681bdaf84f2afc251d4df286ef0))
- Track python image version in README ([0dc4107](https://github.com/wielorzeczownik/ahe-ics/commit/0dc41075426aa2b85165d2ab8db3e2364b27ad35))
- Add security audit workflow with targeted fix and skip-ci guard ([2498987](https://github.com/wielorzeczownik/ahe-ics/commit/249898779357ab1ebb5ff1fc0e97df2107ffdd3a))
- Remove version from release artifact names ([04ec6c6](https://github.com/wielorzeczownik/ahe-ics/commit/04ec6c65bec5df012d12a10ed1edcffd34212117))
- Align renovate config and drop skip-ci guard from release ([bf4d11e](https://github.com/wielorzeczownik/ahe-ics/commit/bf4d11e46f91da9f4a218ce0e2e41c45d923aa07))
- Add daily security audit workflow with auto-fix ([59fba8a](https://github.com/wielorzeczownik/ahe-ics/commit/59fba8af7f68b3ba837d2f1a6c4cab8e8b9385a8))
- Rename cargo-check workflow to validate ([e545173](https://github.com/wielorzeczownik/ahe-ics/commit/e54517346dedad911af30be340107a731acbd253))

### Dependencies

- Update rust crate icalendar to v0.17.10 ([f8e9de7](https://github.com/wielorzeczownik/ahe-ics/commit/f8e9de7732715e6c58736cc64f442d15a9d37f5f))
- Update Cargo.lock to resolve audit advisories ([cd89aa7](https://github.com/wielorzeczownik/ahe-ics/commit/cd89aa70107261253d10b7690a6e410e3acd4933))

## [0.5.10](https://github.com/wielorzeczownik/ahe-ics/compare/v0.5.9...v0.5.10) - 2026-03-31

### Dependencies

- Update rust crate icalendar to v0.17.8 ([80029e1](https://github.com/wielorzeczownik/ahe-ics/commit/80029e18c04d06b99fdff6e12dbe7d3c2404256e))
- Update endbug/add-and-commit action to v10 ([80a7d22](https://github.com/wielorzeczownik/ahe-ics/commit/80a7d226190a45282a3dc8ff1e2dd7dfa0415f97))

## [0.5.9](https://github.com/wielorzeczownik/ahe-ics/compare/v0.5.8...v0.5.9) - 2026-03-22

### Dependencies

- Update rust crate moka to v0.12.15 ([ba29ddb](https://github.com/wielorzeczownik/ahe-ics/commit/ba29ddbe9f09c1816431588cb2ebb69c5f8164cf))

## [0.5.8](https://github.com/wielorzeczownik/ahe-ics/compare/v0.5.7...v0.5.8) - 2026-03-13

### Dependencies

- Update rust crate tracing-subscriber to v0.3.23 ([ae3fe5f](https://github.com/wielorzeczownik/ahe-ics/commit/ae3fe5f1347dc548a6bffdee7b0b2256b04007ae))

## [0.5.7](https://github.com/wielorzeczownik/ahe-ics/compare/v0.5.6...v0.5.7) - 2026-03-09

### Bug Fixes

- Resolve clippy warnings (needless_question_mark, collapsible_if) ([09f4360](https://github.com/wielorzeczownik/ahe-ics/commit/09f4360d274be3c4fdac90851609549938109eeb))
- Sync cliff.toml fixes and add downgrade guard ([088b85a](https://github.com/wielorzeczownik/ahe-ics/commit/088b85a6eb3b49526558ea404db0cb1e02e9db71))

### Documentation

- Add CONTRIBUTING, SECURITY and CODE_OF_CONDUCT ([a154e0d](https://github.com/wielorzeczownik/ahe-ics/commit/a154e0da4a2ac2439cf18623787366fa57e556cb))

### CI/CD

- Add Cargo and Docker layer cache to release workflow ([fe3559a](https://github.com/wielorzeczownik/ahe-ics/commit/fe3559a1b1591892afe1cb74f8cebe7904f4c702))
- Add clippy, cargo-audit and Cargo cache to PR workflow ([8d64456](https://github.com/wielorzeczownik/ahe-ics/commit/8d64456d3acbba675e0ed972f5ae3ae59c638c02))

### Dependencies

- Update actions/checkout action to v6 ([d2f6df9](https://github.com/wielorzeczownik/ahe-ics/commit/d2f6df9fa7fc00b199ec30bfe7a9c5ec74bd90f2))
- Update docker/metadata-action action to v6 ([0fa3027](https://github.com/wielorzeczownik/ahe-ics/commit/0fa3027f6b6e2a2fb4bad81865f20a5e7582b1b9))
- Update docker/build-push-action action to v7 ([bc27b70](https://github.com/wielorzeczownik/ahe-ics/commit/bc27b7082526d0a377c48597a0e61ef4b62a3aa4))
- Update rust docker tag to v1.94 (#18) ([4f93914](https://github.com/wielorzeczownik/ahe-ics/commit/4f939140971398f8072741b69d18c23d2aac7cee))
- Update docker/setup-buildx-action action to v4 ([32529c3](https://github.com/wielorzeczownik/ahe-ics/commit/32529c304f0a9dbdb0a59617998024fe4a3cbe58))
- Update docker/login-action action to v4 ([cfd8967](https://github.com/wielorzeczownik/ahe-ics/commit/cfd896714668d164796eae056e23bea1076dc2f2))
- Update docker/setup-qemu-action action to v4 ([b1f6a06](https://github.com/wielorzeczownik/ahe-ics/commit/b1f6a0687d9004d49b3c6c933376d224118c61de))

### Miscellaneous

- Add GitHub issue templates, PR template and CODEOWNERS ([5d26576](https://github.com/wielorzeczownik/ahe-ics/commit/5d265761257ae7bd6cc239de358b03697b27d28e))
- Set MSRV to 1.88 in Cargo.toml ([8401ebd](https://github.com/wielorzeczownik/ahe-ics/commit/8401ebd06f6a68117bfced750f23593bebe7e1bf))
- Add PR cargo check workflow ([4906370](https://github.com/wielorzeczownik/ahe-ics/commit/490637017f2bef00e546ec02769faacf7259b334))
- Improve changelog template and commit filtering ([ef6f53a](https://github.com/wielorzeczownik/ahe-ics/commit/ef6f53a63ce959c7bd89afa6b8b08a416da455c1))

## [0.5.6](https://github.com/wielorzeczownik/ahe-ics/compare/v0.5.5...v0.5.6) - 2026-03-03

### Refactoring

- Unify i18n style with pub mod and named statics ([e6bb69c](https://github.com/wielorzeczownik/ahe-ics/commit/e6bb69c624df49d7c1756d53eaae1f3adc0732ab))
- Simplify cache, models and exam subject resolution ([27830e3](https://github.com/wielorzeczownik/ahe-ics/commit/27830e3aaf2156d97f36e529f8e2ff542386c5b4))
- Flatten module hierarchy in web and ics ([bf209bc](https://github.com/wielorzeczownik/ahe-ics/commit/bf209bc498c010c8606a632a2540098251cdc856))

### Styling

- Apply cargo fmt ([4201729](https://github.com/wielorzeczownik/ahe-ics/commit/4201729c323841ba10d346df6e5abc4c41b02173))

### CI/CD

- Remove fallback patch bump, rely solely on git-cliff ([b97847d](https://github.com/wielorzeczownik/ahe-ics/commit/b97847da5f7dad9d8f92059aafd26f8267174b4d))

## [0.5.5](https://github.com/wielorzeczownik/ahe-ics/compare/v0.5.4...v0.5.5) - 2026-03-03

### Dependencies

- Update rust crate tokio to v1.50.0 ([1a0e7dd](https://github.com/wielorzeczownik/ahe-ics/commit/1a0e7ddc7c43b3b5bec2fee9b731a50312210093))

## [0.5.4](https://github.com/wielorzeczownik/ahe-ics/compare/v0.5.3...v0.5.4) - 2026-03-02

### Documentation

- Update badges ([3692153](https://github.com/wielorzeczownik/ahe-ics/commit/3692153ca86346e6a5c9aa36433ef07eedb72c38))

### CI/CD

- Set default workflow permissions ([c904036](https://github.com/wielorzeczownik/ahe-ics/commit/c90403629b44e816119eb67c9ce05759751b3a1b))

### Dependencies

- Update rust crate moka to v0.12.14 (#11) ([92de0ef](https://github.com/wielorzeczownik/ahe-ics/commit/92de0efda634399ef043e5cd05fb98780a638a92))
- Update actions/download-artifact action to v8 ([714afc1](https://github.com/wielorzeczownik/ahe-ics/commit/714afc1b4daa69926974050fc0f46704d4be69a2))
- Update actions/upload-artifact action to v7 ([bbad986](https://github.com/wielorzeczownik/ahe-ics/commit/bbad986dae2456c6bb5fb826c29452e624d68098))

## [0.5.3](https://github.com/wielorzeczownik/ahe-ics/compare/v0.5.2...v0.5.3) - 2026-02-23

### Dependencies

- Update rust crate chrono to v0.4.44 ([10e8680](https://github.com/wielorzeczownik/ahe-ics/commit/10e868042c71a55a11941a198fc139742186d396))

## [0.5.2](https://github.com/wielorzeczownik/ahe-ics/compare/v0.5.1...v0.5.2) - 2026-02-20

### Dependencies

- Update rust crate anyhow to v1.0.102 ([1958a85](https://github.com/wielorzeczownik/ahe-ics/commit/1958a85cf7dcd32cc0da9b426992ba6755096c6e))

## [0.5.1](https://github.com/wielorzeczownik/ahe-ics/compare/v0.5.0...v0.5.1) - 2026-02-08

### Bug Fixes

- Use CMD for healthcheck ([9b96246](https://github.com/wielorzeczownik/ahe-ics/commit/9b96246d3a819231434348db75c7665efb3ebca7))
- Use CMD for healthcheck ([15cddcc](https://github.com/wielorzeczownik/ahe-ics/commit/15cddccbf66909208c3f0d0a1311670bc0f0d15c))

## [0.5.0](https://github.com/wielorzeczownik/ahe-ics/compare/v0.4.1...v0.5.0) - 2026-02-08

### Features

- Add upstream health check ([1db5879](https://github.com/wielorzeczownik/ahe-ics/commit/1db5879b61ac0b998ab654060e74f342641b930b))
- Add real ip header support ([10719c5](https://github.com/wielorzeczownik/ahe-ics/commit/10719c574347cd2b488bf4da18179feebabb46b4))

### Refactoring

- Move real ip helper ([da08278](https://github.com/wielorzeczownik/ahe-ics/commit/da0827806dbabf6399a4be2cc2468221b2101c4d))

## [0.4.1](https://github.com/wielorzeczownik/ahe-ics/compare/v0.4.0...v0.4.1) - 2026-02-07

### Dependencies

- Update rust crate reqwest to v0.13.2 ([c3ab51a](https://github.com/wielorzeczownik/ahe-ics/commit/c3ab51a56497496309d1253e4f60d68461242162))
- Update rust crate anyhow to v1.0.101 ([dfe0149](https://github.com/wielorzeczownik/ahe-ics/commit/dfe01491334075d177731bf1950358772ee48562))

## [0.4.0](https://github.com/wielorzeczownik/ahe-ics/compare/v0.3.0...v0.4.0) - 2026-02-03

### Features

- Support Argon2id calendar token verification ([70293ab](https://github.com/wielorzeczownik/ahe-ics/commit/70293ab3ff49e9df1171d8223fc60f7c322a90de))

### Bug Fixes

- Move version title into changelog body template ([f3a0311](https://github.com/wielorzeczownik/ahe-ics/commit/f3a0311df83678af19e431c670fbbc3565728691))

### Documentation

- Document Argon2id token setup ([6367df1](https://github.com/wielorzeczownik/ahe-ics/commit/6367df15c35d172635b03d7a341e8edfa246ca6d))

## [0.3.0](https://github.com/wielorzeczownik/ahe-ics/compare/v0.2.1...v0.3.0) - 2026-02-02

### Features

- Cache student context and resolved index id ([c12275e](https://github.com/wielorzeczownik/ahe-ics/commit/c12275e41ab7739bfb87dd79c456984f4064654f))
- Add toggles for JSON and OpenAPI endpoints ([5223701](https://github.com/wielorzeczownik/ahe-ics/commit/522370115301e2225897f92ce58328e8d7bdf3d0))
- Add JSON endpoints with typed OpenAPI schema ([c1b9b52](https://github.com/wielorzeczownik/ahe-ics/commit/c1b9b529d2161c547d02b5440e21b1c54e836942))

### Refactoring

- Rename calendar_service module to calendar ([f1090a8](https://github.com/wielorzeczownik/ahe-ics/commit/f1090a8f389f6f5f4af9747e9ec26e2060c62606))

### Documentation

- Document JSON and OpenAPI env toggles ([145596d](https://github.com/wielorzeczownik/ahe-ics/commit/145596d5aae4a20e9866bcbb25d4696102e0fd59))
- Document JSON calendar endpoints ([d3c60c7](https://github.com/wielorzeczownik/ahe-ics/commit/d3c60c770958d51db665e47af31cc11831fe40fa))

## [0.2.1](https://github.com/wielorzeczownik/ahe-ics/compare/v0.2.0...v0.2.1) - 2026-02-02

### Build System

- Pin rust builder image to bookworm ([61f55fc](https://github.com/wielorzeczownik/ahe-ics/commit/61f55fc237309549dd6d33f45845c005af627c28))

### CI/CD

- Trigger on Dockerfile changes and pin linux builds to ubuntu-22.04 ([1c5ea5b](https://github.com/wielorzeczownik/ahe-ics/commit/1c5ea5b47325c729e87a40a7cb1e3aa302961220))

## [0.2.0](https://github.com/wielorzeczownik/ahe-ics/compare/v0.1.2...v0.2.0) - 2026-02-02

### Features

- Filter subjects by settlement and add toggle ([058b76b](https://github.com/wielorzeczownik/ahe-ics/commit/058b76ba79363d69ebe12ce3d31f51be10244500))
- Add exams feed and indeks fallback lookup ([09b5aa0](https://github.com/wielorzeczownik/ahe-ics/commit/09b5aa04a15d0958bf13cbcea1cb7f7220a92b91))

### Refactoring

- English field names and shared year response model ([a1987ae](https://github.com/wielorzeczownik/ahe-ics/commit/a1987aeb54801048c199624b932063e6e03f2c86))
- Rename student and plan fields to english ([0838258](https://github.com/wielorzeczownik/ahe-ics/commit/0838258e7ef438694beb66e3aea28fd400f1dd80))

### Documentation

- Improve setup guide and platform notes ([7e274f9](https://github.com/wielorzeczownik/ahe-ics/commit/7e274f9e0fce8eb6840776e590076343934216b2))
- Clarify exam-disable index resolution ([c20a2fe](https://github.com/wielorzeczownik/ahe-ics/commit/c20a2fe05ab64160b62cff2baf98ecc55e6487f6))
- Add rustdoc for exam-fetching helpers ([1bbc852](https://github.com/wielorzeczownik/ahe-ics/commit/1bbc8520d73e2de5f6f3784244d00beb0f314ef4))
- Add AHE_CAL_EXAMS_ENABLED examples ([6899cbf](https://github.com/wielorzeczownik/ahe-ics/commit/6899cbfae7f214dbbe8240c2258b15a3236159af))

### Styling

- Set 2-space indentation and reformat ([6c7dfe7](https://github.com/wielorzeczownik/ahe-ics/commit/6c7dfe7c1fdc4da03f3359eb0914c224ae359752))

### CI/CD

- Refine git-cliff release notes format ([0e0bc77](https://github.com/wielorzeczownik/ahe-ics/commit/0e0bc7755250efb5a3e765f3e4b6729e1a30d231))
- Scope triggers and cancel in-progress runs ([d89297a](https://github.com/wielorzeczownik/ahe-ics/commit/d89297ab6d719e5802a0211ae4932d32fc73524f))

### Miscellaneous

- Ignore src directory ([5ede4a8](https://github.com/wielorzeczownik/ahe-ics/commit/5ede4a81c620241413f2b1dac20ce35df67f8dc5))

## [0.1.2](https://github.com/wielorzeczownik/ahe-ics/compare/v0.1.1...v0.1.2) - 2026-02-01

### Dependencies

- Update actions/download-artifact action to v7 ([1ac0c8a](https://github.com/wielorzeczownik/ahe-ics/commit/1ac0c8ada76d5e1e8812d12de6524687389e6090))
- Update actions/upload-artifact action to v6 ([c031a62](https://github.com/wielorzeczownik/ahe-ics/commit/c031a62522124ec621517a85295fc98d7e606c91))
- Update rust docker tag to v1.93 ([31eede6](https://github.com/wielorzeczownik/ahe-ics/commit/31eede6ee3bee440ef547d27c09e02fc306a12c9))

## [0.1.1](https://github.com/wielorzeczownik/ahe-ics/compare/v0.1.0...v0.1.1) - 2026-02-01

### Dependencies

- Update actions/checkout action to v6 ([4c95170](https://github.com/wielorzeczownik/ahe-ics/commit/4c95170ffa5d12a243355614349fe1d8ca2eff8f))

## [0.1.0] - 2026-02-01

### Features

- Implement AHE ICS service and API integration ([13b5963](https://github.com/wielorzeczownik/ahe-ics/commit/13b59636a858b370fbc47e20ae0e6a78ae1e9e39))

### Bug Fixes

- Migrate macOS release runners to v15 images ([811435d](https://github.com/wielorzeczownik/ahe-ics/commit/811435dffa00fdda06328f7d53013f440c3cf28b))
- Improve release bump fallback and initial tag handling ([c063975](https://github.com/wielorzeczownik/ahe-ics/commit/c0639751e3c4f2ce6db1d09edaac0a4c0a83c35e))

### Documentation

- Clarify windows support as unverified ([905657f](https://github.com/wielorzeczownik/ahe-ics/commit/905657fd4dd647ff4a4576d268940ba3f0869a99))
- Add README, license, and container runtime setup ([ff007ba](https://github.com/wielorzeczownik/ahe-ics/commit/ff007baca90447bbd74918f3be7a0cf987f0bf31))

### CI/CD

- Add automated release workflow and project tooling configs ([a3b4087](https://github.com/wielorzeczownik/ahe-ics/commit/a3b4087bf7ae26819e612c82c173730ef50663c8))

### Miscellaneous

- Remove unreleased section from changelog template ([708a8ec](https://github.com/wielorzeczownik/ahe-ics/commit/708a8ec0024495f24c60068acf1fe6e5afb985f1))

