use std::fs;
use std::cmp::Ordering;

use windows::Devices::Geolocation::Geolocator;

const RANGE: u64 = 250;

#[derive(Clone)]
struct Aircraft {
    hex: String,
    flight: Option<String>,
    aircraft_type: Option<String>,
    icao_type: Option<String>,
    latitude: Option<f64>,
    longitude: Option<f64>,
    alt_baro: Option<i64>,
    alt_geom: Option<i64>,
    reg: Option<String>,
    distance: Option<f64>,
    v_ground: Option<f64>,
    v_ias: Option<f64>,
    v_tas: Option<f64>,
    mach: Option<f64>,
    track: Option<f64>,
    true_heading: Option<f64>,
    mag_heading: Option<f64>,
    roll: Option<f64>,
    emergency: Option<String>,
}

#[derive(Clone, Debug, Default)]
struct FlightData {
    airline: Option<String>,
    o_country: Option<String>,
    o_municipality: Option<String>,
    o_airport: Option<String>,
    d_country: Option<String>,
    d_municipality: Option<String>,
    d_airport: Option<String>
}

fn main() {
    let aircraft_list = get_aircraft(RANGE).unwrap_or(Vec::new());
    let aircraft_data = get_flight_data(aircraft_list[0].clone()).unwrap_or(FlightData::default());

    println!("Aircraft found: {}", aircraft_list.len());
    println!("{:<9}{:<10}{:<10}{:<50}{:<24}{:<10}", "HEX", "REG", "FLIGHT", "TYPE", "LOC", "DIST");
    for aircraft in aircraft_list {
        let location = match (aircraft.latitude, aircraft.longitude) {
            (Some(lat), Some(lon)) => format!("{:<12}{:<12}", lat, lon),
            _ => "?".to_string(),
        };

        println!(
            "{:<9}{:<10}{:<10}{:<50}{:<24}{:<10}",
            aircraft.hex,
            aircraft.reg.as_deref().unwrap_or("?"),
            aircraft.flight.as_deref().unwrap_or("?"),
            aircraft.aircraft_type.as_deref().unwrap_or("?"),
            location,
            match aircraft.distance { Some(dist) => dist.to_string(), _ => "?".to_string() }
        );
    }
    
    println!("\n{:<20}{:<45}{:<45}", "LINE", "DEPARTURE", "ARRIVAL");
    println!(
        "{:<20}{:<20}{:<20}{:<5}{:<20}{:<20}{:<5}",
        aircraft_data.airline.as_deref().unwrap_or("?"),
        aircraft_data.o_country.as_deref().unwrap_or("?"),
        aircraft_data.o_municipality.as_deref().unwrap_or("?"),
        aircraft_data.o_airport.as_deref().unwrap_or("?"),
        aircraft_data.d_country.as_deref().unwrap_or("?"),
        aircraft_data.d_municipality.as_deref().unwrap_or("?"),
        aircraft_data.d_airport.as_deref().unwrap_or("?")
    );
}

fn get_aircraft(range: u64) -> Result<Vec<Aircraft>, ureq::Error> {
    let user_location = Geolocator::new().unwrap().GetGeopositionAsync().unwrap().get().unwrap().Coordinate().unwrap().Point().unwrap().Position().unwrap();
    let url = format!("https://opendata.adsb.fi/api/v3/lat/{}/lon/{}/dist/{}", user_location.Latitude, user_location.Longitude, range.min(250));

    let response: serde_json::Value = ureq::get(url)
        .call()?
        .body_mut()
        .read_json()?;
    fs::write("response.txt", serde_json::to_string_pretty(&response).unwrap()).unwrap();
    let mut aircraft_list = Vec::new();
    if let Some(aircraft) = response["ac"].as_array() {
        for a in aircraft {
            if matches!(a["r"].as_str(), Some("GND" | "TWR")) {
                continue;
            }
            aircraft_list.push(Aircraft {
                hex: a["hex"].as_str().unwrap_or("?").to_string(),
                flight: a["flight"]
                    .as_str()
                    .map(|s| s.trim_matches(|c: char| c == '@' || c.is_whitespace()).to_string())
                    .filter(|s| !s.is_empty()),
                aircraft_type: a["desc"].as_str().map(|s| s.trim().to_string()),
                icao_type: a["t"].as_str().map(|s| s.trim().to_string()),
                latitude: a["lat"].as_f64(),
                longitude: a["lon"].as_f64(),
                alt_baro: a["alt_baro"].as_i64(),
                alt_geom: a["alt_geom"].as_i64(),
                reg: a["r"].as_str().map(|s| s.trim().to_string()),
                distance: a["dst"].as_f64(),
                v_ground: a["gs"].as_f64(),
                v_ias: a["ias"].as_f64(),
                v_tas: a["tas"].as_f64(),
                mach: a["mach"].as_f64(),
                track: a["track"].as_f64(),
                true_heading: a["true_heading"].as_f64(),
                mag_heading: a["mag_heading"].as_f64(),
                roll: a["roll"].as_f64(),
                emergency: a["emergency"].as_str().map(str::to_string),
            });
        }
    }

    aircraft_list.sort_by(|a, b| match (a.distance, b.distance) {
        (Some(x), Some(y)) => x.total_cmp(&y),
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
    });

    return Ok(aircraft_list)
}

fn get_flight_data(aircraft: Aircraft) -> Result<FlightData, ureq::Error> {
    let url = format!("https://api.adsbdb.com/v0/callsign/{}", match aircraft.flight { Some(flight) => flight, _ => "".to_string() });

    let response: serde_json::Value = ureq::get(url)
        .call()?
        .body_mut()
        .read_json()?;
    
    fs::write("response2.txt", serde_json::to_string_pretty(&response).unwrap()).unwrap();

    let flight_data = FlightData {
        airline: response["response"]["flightroute"]["airline"]["name"].as_str().map(|s| s.trim().to_string()),
        o_country: response["response"]["flightroute"]["origin"]["country_name"].as_str().map(|s| s.trim().to_string()),
        o_municipality: response["response"]["flightroute"]["origin"]["municipality"].as_str().map(|s| s.trim().to_string()),
        o_airport: response["response"]["flightroute"]["origin"]["iata_code"].as_str().map(|s| s.trim().to_string()),
        d_country: response["response"]["flightroute"]["destination"]["country_name"].as_str().map(|s| s.trim().to_string()),
        d_municipality: response["response"]["flightroute"]["destination"]["municipality"].as_str().map(|s| s.trim().to_string()),
        d_airport: response["response"]["flightroute"]["destination"]["iata_code"].as_str().map(|s| s.trim().to_string())
    };

    return Ok(flight_data)
}