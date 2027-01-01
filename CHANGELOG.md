# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.1](https://github.com/Holzhaus/vinylla/compare/v0.1.0...v0.1.1) - 2027-01-01

### Dependencies

- *(deps)* update rust docker tag to v1.101

## [0.1.0](https://github.com/Holzhaus/vinylla/compare/v0.0.1...v0.1.0) - 2026-12-28

### Dependencies

- *(deps)* update rust crate sdl2 to v0.39.0
- *(deps)* lock file maintenance ([#57](https://github.com/Holzhaus/vinylla/pull/57))

### Features

- Support no_std environments

### Performance

- *(bitstream)* Reduce size of lookup table from 19 MB to 8 KB

## [0.0.1](https://github.com/Holzhaus/vinylla/releases/tag/v0.0.1) - 2026-12-24

Initial release.

### Features

- Decode the absolute position from a timecode signal, including backwards playback
- Add timecode format definition for the Serato Control CD
- Add initial naive implementation of pitch detection
- Add timecode generator
- Support custom sample rates
- Add examples for reading, generating and visualizing timecode
