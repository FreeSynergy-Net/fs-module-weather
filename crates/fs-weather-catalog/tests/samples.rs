//! The sample set is the one the programs point to: its source id, one forecast, rising time steps, each quantity once per step.
use toml::Table;

fn set() -> Table {
    // The sample set is DATA at the package root (`samples.toml`, S1), not part of a code crate.
    std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../samples.toml"))
        .expect("samples.toml at the package root")
        .parse()
        .expect("the samples are TOML")
}

#[test]
fn the_set_has_the_id_the_programs_point_to() {
    assert_eq!(set()["source"].as_str(), Some("weather.sample"));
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

/// T3 (advisor row 23.12.): the cell of a forecast is never finer than the standard's floor (0.01 degree = grid 1 hundredth of a degree)
/// and its row/column lie inside the world (latitude -90..90, longitude -180..180, in cells of `grid` hundredths of a degree).
#[test]
fn the_cell_is_not_finer_than_the_floor_and_lies_inside_the_world() {
    let t = set();
    for f in t["forecast"].as_array().expect("forecasts") {
        let grid = f["grid"].as_integer().expect("grid");
        assert!(grid >= 1, "a grid finer than 0.01 degree: {grid}");
        let south = f["south"].as_integer().expect("south");
        let west = f["west"].as_integer().expect("west");
        // a cell [i * grid, (i + 1) * grid) hundredths of a degree must start inside -9000..9000 (lat) and -18000..18000 (lon)
        assert!(
            (-9000..9000).contains(&(south * grid)),
            "south outside the world"
        );
        assert!(
            (-18000..18000).contains(&(west * grid)),
            "west outside the world"
        );
    }
}
