# Changelog

Version = tag.

## Unreleased

## 0.0.1

**Working version, only lightly tested, may change.** Sheet only, no import, the sample is shown read-only, no live forecast can arrive yet.

- Sample set: it is data at the package root (`samples.toml`, S1: no sample data inside a code crate), its id is `weather.sample` (the host serves `fixed=<module>.sample`); `fs_weather_catalog::SAMPLES` does not exist. Before: moved from the catalog crate to `samples.toml` at the package root (S1: no sample data inside a code crate) and its id is now `weather.sample` (the host serves `fixed=<module>.sample`); `fs_weather_catalog::SAMPLES` is removed. The unknown icon is `dialog-question`. Working version, only lightly tested.

- First slice: the read-only Forecast kind sheet, its catalog crate, the sample set `weather.sample`, the icon table.
