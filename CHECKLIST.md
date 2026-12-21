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
- [ ] 21.12. Weather-dependent work (idea, not to build now) · a work classified in the UN CPC collection gets a default weather condition (ConditionSpec as data on the CPC entry); a task or event inherits it and may untick it; when the forecast does not fit inside a lead time, a workflow `reschedule` (variants `suggest` = default, `auto` = own items only) proposes a new date; shared dates are never moved automatically; the weather source is asked with a coarsened place only. Owner: planning, after weather phase 1 and the CPC collection
