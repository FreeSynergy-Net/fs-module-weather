# Checklist: fs-module-weather

Idea: the weather module = a service (kind of the shared module standard) that answers weather facts for a coarsened cell and a time window.

These are the open items for this repo.

- [ ] Remove the placeholder `scaffold.toml` in the same commit that adds the first `Cargo.toml` (it only lets the gates run in data mode until then).
- [ ] WX-3: the service: commands `weather.forecast` (place or point + window; answer carries the attribution), `weather.now`, `weather.sources` (read); DB cache of forecasts (AS2 object `WeatherForecast`, expiry from the source's `Expires`, never longer than the settings value); active sources from a settings profile list (default `met-norway`, data); coarsening to a grid from the profile (default 0.1 degree, floor 0.01 degree, never finer); only the cell leaves the machine, no person id, no place name; nothing is fetched without a request. Waits for WX-1 (source interface) and WX-2 (first source adapter).
- [ ] WX-5: crate `fs-weather-conditions` (client of this module): leaf condition kinds `weather.quantity` and `weather.code` answering Yes / No / Open; shipped data specs such as `condition.frost`. The place and time come from the released `ConditionSpec::about` facts bound by planning/event, the kind never reads a task or event itself.
- [ ] Privacy check of the cell coarsening (reviewer) before the first release.
- [ ] Peer-shared cell forecasts first, provider as fallback (public facts per cell; respects the provider's rate rule): later card.
- [ ] Release caller (package build) once WX-3 has content.

Prepared with the help of an AI assistant (Claude).
