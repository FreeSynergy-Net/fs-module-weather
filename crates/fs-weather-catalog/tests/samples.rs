//! The sample set is the one the programs point to: its source id, one forecast, rising time steps, each quantity once per step.
use toml::Table;

fn set() -> Table {
    fs_weather_catalog::SAMPLES
        .parse()
        .expect("the samples are TOML")
}

#[test]
fn the_set_has_the_id_the_programs_point_to() {
    assert_eq!(set()["source"].as_str(), Some("weather.forecast.sample"));
}

#[test]
fn the_forecast_has_rising_steps_and_each_quantity_once() {
    let t = set();
    let f = &t["forecast"].as_array().expect("forecasts")[0];
    let steps = f["sample"].as_array().expect("steps");
    assert!(steps.len() >= 2);
    let times: Vec<&str> = steps
        .iter()
        .map(|s| s["at"].as_str().expect("at"))
        .collect();
    assert!(times.windows(2).all(|w| w[0] < w[1]), "{times:?}");
    for s in steps {
        let mut q: Vec<&str> = s["reading"]
            .as_array()
            .expect("readings")
            .iter()
            .map(|r| r["quantity"].as_str().expect("quantity"))
            .collect();
        let n = q.len();
        q.sort_unstable();
        q.dedup();
        assert_eq!(q.len(), n, "a quantity twice in one step");
    }
}
