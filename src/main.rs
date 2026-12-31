struct Aircraft {
    hex: String,
    flight: String,
    latitude: f64,
    longitude: f64
}

fn main() -> Result<(), ureq::Error> {
    let response: serde_json::Value = ureq::get("https://opendata.adsb.fi/api/v3/lat/52.240515/lon/6.901804/dist/27")
        .call()?
        .body_mut()
        .read_json()?;

    let mut aircraft_list = Vec::new();
    if let Some(aircraft) = response["ac"].as_array() {
        for a in aircraft {
            aircraft_list.push(Aircraft {
                hex: a["hex"].as_str().unwrap_or("?").to_string(),
                flight: a["flight"].as_str().unwrap_or("?").trim().to_string(),
                latitude: a["lat"].as_f64().unwrap_or(0.0),
                longitude: a["lon"].as_f64().unwrap_or(0.0)
            })
        }
    }

    println!("HEX\t\tFLIGHT\t\tLOC");
    for aircraft in aircraft_list {
        println!("{}\t\t{}\t\t{}, {}", aircraft.hex, aircraft.flight, aircraft.latitude, aircraft.longitude)
    }

    Ok(())
}