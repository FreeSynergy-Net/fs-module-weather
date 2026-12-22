//! The catalog the crate carries is the sheet's catalog: it names the module and the read-only kinds, and nothing in it can change a forecast.
use serde_json::Value;

fn catalog() -> Value {
    serde_json::from_str(fs_weather_catalog::CATALOG).expect("the catalog is JSON")
}

#[test]
fn the_catalog_names_the_module_and_its_three_kinds() {
    let c = catalog();
    assert_eq!(c["module"], "weather");
    let kinds: Vec<&str> = c["kinds"]
        .as_array()
        .expect("kinds")
        .iter()
        .map(|k| k["kind"].as_str().expect("kind"))
        .collect();
    assert_eq!(
        kinds,
        ["forecasts", "forecast-samples", "forecast-readings"]
    );
}

#[test]
fn no_kind_joins_a_write_set_and_every_field_is_read_only() {
    let c = catalog();
    for k in c["kinds"].as_array().expect("kinds") {
        for s in k["sets"].as_array().expect("sets") {
            assert_eq!(s["set"], "records.read", "{} joins a write set", k["kind"]);
        }
        for f in k["fields"].as_array().expect("fields") {
            assert_eq!(
                f["read_only"], true,
                "{}.{} is writable",
                k["kind"], f["name"]
            );
        }
    }
}

#[test]
fn the_crate_copy_is_the_generated_catalog() {
    let generated = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../catalog/commands.json"
    ))
    .expect("the generated catalog");
    assert_eq!(
        fs_weather_catalog::CATALOG,
        generated,
        "run `fs-blueprint commands` and copy catalog/commands.json to crates/fs-weather-catalog/data/"
    );
}

#[test]
fn a_forecast_must_name_the_source_entry_it_was_derived_from() {
    let c = catalog();
    let forecast = &c["kinds"][0];
    let f = forecast["fields"]
        .as_array()
        .expect("fields")
        .iter()
        .find(|f| f["name"] == "derivedFrom")
        .expect("the derivedFrom field");
    assert_eq!(f["basic"], "reference");
    assert_eq!(
        f["required"], true,
        "an import without the source entry must be refused"
    );
    assert_eq!(f["read_only"], true);
}
