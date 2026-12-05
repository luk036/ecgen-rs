# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Container-based generators matching the C++ API:
  - `combin::emk` for generating combinations of a concrete collection
  - `gray_code::brgc`, `gray_code::brgc_bool`, and `gray_code::brgc_with`
  - `perm::sjt` for generating permutations of a concrete collection
- Const-generic compile-time helpers: `combin::combination`,
  `perm::factorial_n`, `set_partition::stirling2nd_n`, and
  `set_bipart::stirling2nd2_n`
- `perm_old` module exposing the legacy list-based `sjt2` generator
- Edge-case and sequence tests mirroring the C++ test suite

