# Checklist: fs-module-weather

Idea: the weather module = a service (kind of the shared module standard) that answers weather facts for a coarsened cell and a time window.

These are the open items for this repo.

- [ ] Licence check before shipping vocabularies: the CF standard-names table has no licence found and the WMO 4677 / WW code table carries only a 2010 WMO copyright notice, so do not ship their table text; ship only our own names and numeric codes, and ask the owners for permission or a licence (or use another open code list) before listing them as data.
- [ ] MET Norway terms for the first source: data is CC BY 4.0 (credit with a link to the licence), a User-Agent naming the program and version is required, fewer than 20 requests per second, never repeat a request before the `Expires` time, and the service name and logo must not use "Yr"; commercial use is not addressed in the terms, so confirm it before the first release. DWD data: CC BY 4.0 with source credit. MeteoAlarm terms: not verified yet.
- [ ] Source adapter: no maintained MET Norway client crate exists (closest is stale), so write a thin adapter ourselves in its own repo named with the family word (for example `fs-weather-source-metno`); the repo is created when WX-1 is ordered.
- [ ] Remove the placeholder `scaffold.toml` in the same commit that adds the first `Cargo.toml` (it only lets the gates run in data mode until then).
- [ ] WX-3: the service: commands `weather.forecast` (place or point + window; answer carries the attribution), `weather.now`, `weather.sources` (read); DB cache of forecasts (AS2 object `WeatherForecast`, expiry from the source's `Expires`, never longer than the settings value); active sources from a settings profile list (default `met-norway`, data); coarsening to a grid from the profile (default 0.1 degree, floor 0.01 degree, never finer); only the cell leaves the machine, no person id, no place name; nothing is fetched without a request. Waits for WX-1 (source interface) and WX-2 (first source adapter).
- [ ] WX-5: crate `fs-weather-conditions` (client of this module): leaf condition kinds `weather.quantity` and `weather.code` answering Yes / No / Open; shipped data specs such as `condition.frost`. The place and time come from the released `ConditionSpec::about` facts bound by planning/event, the kind never reads a task or event itself.
- [ ] Privacy check of the cell coarsening (reviewer) before the first release.
- [ ] Peer-shared cell forecasts first, provider as fallback (public facts per cell; respects the provider's rate rule): later card.
- [ ] Release caller (package build) once WX-3 has content.

Prepared with the help of an AI assistant (Claude).
- [ ] 21.12. Coarse cell floor for privacy · Default grid 0.1 degree, never finer than 0.01 degree; only the cell leaves the machine; a privacy check before the module is built
- [ ] 21.12. Confirm MET Norway terms for commercial use · Data is CC BY 4.0 with credit and link; User-Agent naming program and version; under 20 requests per second; never repeat before Expires; name and logo must not use "Yr"; confirm before first release
- [ ] 21.12. Licence check for vocabularies before shipping · CF standard names have no found licence; WMO code table carries a 2010 copyright notice; ship only own names and numeric codes, or get permission
- [ ] 21.12. Peers share cached cell forecasts · Later: peers share forecasts per cell first and the provider is the fallback, respecting the provider's rate rule
- [ ] 21.12. Privacy check of cell coarsening · Reviewer check before first release
- [ ] 21.12. Release caller once WX-3 has content
- [ ] 21.12. Remove the placeholder scaffold.toml · In the same commit that adds the first Cargo.toml
- [ ] 21.12. Thin adapter for MET Norway in its own repo · No maintained client crate exists; name the repo with the family word; created when WX-1 is ordered
- [ ] 21.12. Verify DWD and MeteoAlarm terms · DWD is CC BY 4.0 with source credit; MeteoAlarm terms not verified yet
- [ ] 21.12. Weather naming rule from MET terms · The MET terms forbid the word for their brand in a service or program name; no adapter or program may contain it (decision needed)
- [ ] 21.12. Weather: alerts terms not verified · The terms of the alert feeds (MeteoAlarm) were not read to the end; needed before the alert step
- [ ] 21.12. Weather: old alert types library stale · The alert types library is from 2022 with one publisher; the cut says use it and help upstream; note its staleness
- [ ] 21.12. WX-3: weather service · Commands weather.forecast, weather.now and weather.sources; forecast cache as AS2 objects with expiry from the source; coarsening grid from the profile (default 0.1 degree, floor 0.01); only the cell leaves the machine
- [ ] 21.12. WX-5: conditions crate fs-weather-conditions · Leaf kinds weather.quantity and weather.code answer Yes, No or Open; place and time from the released ConditionSpec facts
- [ ] 22.12. Icon table (c10, local branch c10/icon-table): `data/icons.toml` maps our weather code and part of the day to freedesktop icon names (done as data); next: the `weather-icon` component on the looks base of C14 (crate fs-components-looks, branch c14/looks-base) reads it; text ids for the accessible names; both need DayPart (fs-types additive, advisors agreed, not built)

- [ ] 23.12. First slice (c10, local branch c10/forecast-sheet, not pushed): `commands.toml` (Forecast, ForecastSample, ForecastReading as read-only kinds), generated `catalog/commands.json`, crate `fs-weather-catalog` (CATALOG, SAMPLES), `texts/en.mf2`, `data/samples.toml` (set `weather.forecast.sample`), `data/icons.toml`; 5 rows. Needs two advisor rows, then one push, a first tag and the catalog entries in fs-tool-release (capability `weather`, `[[module]] weather`, branch of C11).
- [ ] The import path: the host's `import` for a format package, the workflow `source.fetch` (one all-or-nothing write unit incl. replace by cell + source, only under the import run), the source entry from the connections module; `wasDerivedFrom` and the attribution on every record (NOTE-weather-kind.md §2, §9).
- [ ] The sheet has no `measure` field without a fixed dimension: a reading's `value` is exact decimal text + `unit` (UCUM) today; a per-row dimension (from the quantity) replaces the pair.
- [ ] license and credit are copied into every record; once the connections entry exists, reference its attribution text object instead (Advisor1 card).
- [ ] The German texts file (`texts/de.mf2`): Haiku translation card.
- [ ] Facets: switch to `extends = ["Object", "Readable"]` at host F3 (no Standard: no clone, no merge).
- [ ] TAG GATES (Advisor3 row, 23.12.): before the first tag T1 a host release with owned parts (C5's 4f7c1458 line) serves samples and readings; T2 the import's write path exists as ONE word or native with its own right (a run of source.fetch only, never a person or AI typing a forecast) and one all-or-nothing unit; T3 kit rows grid >= 1 (0.01 degree floor) and south/west inside the world. Cards: license text -> the shared licence reference (fs-kernel-license) once the sheet has that field kind. S1 (Strategy 22.12., PLAN-host-sample-set.md): the sample set moves from crates/fs-weather-catalog/data/samples.toml to `samples.toml` at the PACKAGE ROOT (no sample data inside a code crate); the host serves it as fixed=weather.sample once S1 lands. Define once (Advisor1, 22.12.): the icon table exists twice (data/icons.toml here and the include_str! copy in fs-kernel-components-weather); one owner, the other refers, BEFORE the first TAG.
- [ ] K1 (Advisor4 row on the MET format, 23.12.; due before the FIRST import uses the format `application/x.met.locationforecast-compact+json`): `echo.lat` / `echo.lon` carry the exact point of the person's request. Kit row here proving that the Forecast kind compares them with the cell the import step fills and DROPS them, and that the host stores no `echo.*` field (no stored field of that name; a Made that sets one is refused). Otherwise the precise location ends up stored.
- [ ] Sheet card for the format: an import-only `forecasts.create` command (no person or AI word) so `run_format` of the interfaces kit can run; kind rules: the echo check and a sample-count floor.
