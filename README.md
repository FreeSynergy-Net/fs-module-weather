# fs-module-weather

The weather module: the one source of truth for weather facts at a coarsened place and a time, for every program. It asks the configured weather sources, keeps a cache keyed by the coarsened cell (never by person), and answers forecasts with their attribution. It is a kind of the shared module standard.

## Status

First slice: a sheet module (data only, no code): the READ-ONLY `Forecast` kind (shape of the weather-source standard: cell, issued, expires, attribution, samples with readings) and the fixed sample set `weather.sample` (one recorded forecast, MET Norway, CC BY 4.0, `samples.toml`). A forecast is made only by the import of a source (not built yet). No host shows the sample yet.

## Part of FreeSynergy

FreeSynergy is a family of programs that are free for everyone and keep your data yours. The documentation, the manifesto and the overall plan live in [fs-documentation](https://github.com/FreeSynergy-Net/fs-documentation).

## AI participation

This repo was prepared with the help of an AI assistant (Claude, by Anthropic). Texts and plans written by it are marked as such, and a person reviews what is published.
