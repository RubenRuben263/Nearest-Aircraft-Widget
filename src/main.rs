#![windows_subsystem = "windows"]

use std::fs; 
use std::thread;
use std::cmp::Ordering;
use std::time::Duration;

mod ui;
mod math;

use windows::Devices::Geolocation::Geolocator;
use macroquad::prelude::*;

use crate::math::calculate_route_progress;
use crate::ui::*;

const RANGE: u64 = 250;
const ACCENT_COLOR: Color = Color { r: 0.0, g: 0.43, b: 0.94, a: 1.0 };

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
    o_lat: Option<f64>,
    o_lon: Option<f64>,
    d_country: Option<String>,
    d_municipality: Option<String>,
    d_airport: Option<String>,
    d_lat: Option<f64>,
    d_lon: Option<f64>
}

const ICON_PLANE: &[u8] = include_bytes!("../assets/plane.png");
const ICON_TAKEOFF: &[u8] = include_bytes!("../assets/takeoff.png");
const ICON_LAND: &[u8] = include_bytes!("../assets/land.png");
const ICON_CHEVRON: &[u8] = include_bytes!("../assets/chevron.png");

#[macroquad::main(window_conf)]
async fn main() {
    let font = load_ttf_font_from_bytes(include_bytes!("../assets/font.ttf")).unwrap();
    let icon_plane = Texture2D::from_file_with_format(ICON_PLANE,Some(ImageFormat::Png));
    let icon_takeoff = Texture2D::from_file_with_format(ICON_TAKEOFF,Some(ImageFormat::Png));
    let icon_land = Texture2D::from_file_with_format(ICON_LAND,Some(ImageFormat::Png));
    let icon_chevron = Texture2D::from_file_with_format(ICON_CHEVRON,Some(ImageFormat::Png));

    next_frame().await;
    #[cfg(windows)]
    make_overlay();

    loop {
        let aircraft_list = get_aircraft(RANGE).unwrap_or(Vec::new());
        let aircraft = aircraft_list[0].clone();
        let flight_data = get_flight_data(aircraft_list[0].clone()).unwrap_or(FlightData::default());
        let mut progress = -1.0;
        if let Some(o_lat) = flight_data.clone().o_lat
            && let Some(o_lon) = flight_data.clone().o_lon
            && let Some(d_lat) = flight_data.clone().d_lat
            && let Some(d_lon) = flight_data.clone().d_lon
            && let Some(lat) = aircraft.clone().latitude
            && let Some(lon) = aircraft.clone().longitude
        {
            progress = calculate_route_progress((o_lat, o_lon), (d_lat, d_lon), (lat, lon)).clamp(0.0, 1.0)
        };
        //print_aircraft_data(aircraft_list[0].clone(), flight_data);

        #[cfg(windows)]
        keep_on_top();

        clear_background(Color::from_rgba(30, 30, 30, 255));
        draw_text_ex( //flight
            format!("{}", aircraft.clone().flight.unwrap_or("?".to_string())), 
            10.0, 
            35.0, 
            TextParams {
                font: Some(&font),
                font_size: 30,
                color: WHITE,
                ..Default::default()
            },
        );
        draw_text_ex( //airline
            format!("{}  -  {}", flight_data.clone().airline.unwrap_or("no flight data found".to_string()), aircraft.clone().aircraft_type.unwrap_or("".to_string())), 
            10.0, 
            52.5, 
            TextParams {
                font: Some(&font),
                font_size: 15,
                color: LIGHTGRAY,
                ..Default::default()
            },
        );
        draw_text_ex( //departure
            format!("{}", flight_data.clone().o_municipality.unwrap_or("".to_string())), 
            10.0, 
            80.0, 
            TextParams {
                font: Some(&font),
                font_size: 15,
                color: LIGHTGRAY,
                ..Default::default()
            },
        );
        let dimensions = measure_text(flight_data.clone().d_municipality.unwrap_or("".to_string()), Some(&font), 15, 1.0);
        draw_text_ex( //destination
            flight_data.clone().d_municipality.unwrap_or("".to_string()),
            590.0 - dimensions.width,
            80.0,
            TextParams {
                font: Some(&font),
                font_size: 15,
                color: LIGHTGRAY,
                ..Default::default()
            },
        );
        draw_texture_ex( //takeoff icon
            &icon_takeoff,
            10.0,
            85.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(Vec2::new(25.0, 25.0)),
                ..Default::default()
            },
        );
        draw_texture_ex( //land icon
            &icon_land,
            screen_width() - 35.0,
            85.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(Vec2::new(25.0, 25.0)),
                ..Default::default()
            },
        );
        if progress != -1.0 {
            let bar_size = screen_width() - 80.0;

            draw_texture_ex( //plane icon
                &icon_plane,
                40.0 + (bar_size - 25.0) * progress as f32,
                85.0,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(Vec2::new(25.0, 25.0)),
                    ..Default::default()
                },
            );
            draw_rounded_line(
                45.0, 
                97.5, 
                30.0 + (bar_size - 25.0) * progress as f32, 
                97.5, 
                4.0, 
                ACCENT_COLOR
            );
            draw_rounded_line(
                75.0 + (bar_size - 25.0) * progress as f32,
                97.5,
                screen_width() - 45.0,
                97.5,
                4.0,
                LIGHTGRAY
            )
        } else {
            let bar_size = screen_width() - 80.0;

            let dimensions = measure_text("?", Some(&font), 30, 1.0);
            draw_text_ex(
                "?",
                screen_width() / 2.0 - dimensions.width / 2.0,
                97.5 + dimensions.height / 2.0,
                TextParams {
                    font: Some(&font),
                    font_size: 30,
                    color: LIGHTGRAY,
                    ..Default::default()
                },
            );
            draw_rounded_line(
                45.0, 
                97.5, 
                17.5 + bar_size * 0.5, 
                97.5, 
                4.0, 
                LIGHTGRAY
            );
            draw_rounded_line(
                62.5 + bar_size * 0.5,
                97.5,
                screen_width() - 45.0,
                97.5,
                4.0,
                LIGHTGRAY
            )
        }
        if let Some(o_airport) = flight_data.clone().o_airport && let Some(d_airport) = flight_data.clone().d_airport {
            let mut dimensions = measure_text(d_airport.clone(), Some(&font), 50, 1.0);
            draw_text_ex( //destination short
                d_airport,
                screen_width() - 10.0 - dimensions.width,
                50.0,
                TextParams {
                    font: Some(&font),
                    font_size: 50,
                    color: WHITE,
                    ..Default::default()
                },
            );
            dimensions.width += 50.0;
            draw_texture_ex( //chevron icon
                &icon_chevron,
                screen_width() - 10.0 - dimensions.width,
                10.0,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(Vec2::new(50.0, 50.0)),
                    ..Default::default()
                },
            );
            dimensions.width += measure_text(o_airport.clone(), Some(&font), 50, 1.0).width;
            draw_text_ex( //destination short
                o_airport,
                screen_width() - 10.0 - dimensions.width,
                50.0,
                TextParams {
                    font: Some(&font),
                    font_size: 50,
                    color: WHITE,
                    ..Default::default()
                },
            );
        }

        thread::sleep(Duration::from_secs(1));
        next_frame().await
    }
}

fn draw_rounded_line(x1: f32, y1: f32, x2: f32, y2: f32, thickness: f32, color: Color) {
    if x2 > x1 {
        draw_line(
            x1,
            y1,
            x2,
            y2,
            thickness,
            color
        );
        draw_circle(
            x1,
            y1,
            thickness / 2.0,
            color
        );
        draw_circle(
            x2,
            y2,
            thickness / 2.0,
            color
        )
    }
}

fn get_aircraft(range: u64) -> Result<Vec<Aircraft>, ureq::Error> {
    let user_location = Geolocator::new().unwrap().GetGeopositionAsync().unwrap().get().unwrap().Coordinate().unwrap().Point().unwrap().Position().unwrap();
    let url = format!("https://opendata.adsb.fi/api/v3/lat/{}/lon/{}/dist/{}", user_location.Latitude, user_location.Longitude, range.min(250));

    let response: serde_json::Value = ureq::get(url)
        .call()?
        .body_mut()
        .read_json()?;
    //fs::write("response.txt", serde_json::to_string_pretty(&response).unwrap()).unwrap();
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
    
    //fs::write("response2.txt", serde_json::to_string_pretty(&response).unwrap()).unwrap();

    let flight_data = FlightData {
        airline: response["response"]["flightroute"]["airline"]["name"].as_str().map(|s| s.trim().to_string()),
        o_country: response["response"]["flightroute"]["origin"]["country_name"].as_str().map(|s| s.trim().to_string()),
        o_municipality: response["response"]["flightroute"]["origin"]["municipality"].as_str().map(|s| s.trim().to_string()),
        o_airport: response["response"]["flightroute"]["origin"]["iata_code"].as_str().map(|s| s.trim().to_string()),
        o_lat: response["response"]["flightroute"]["origin"]["latitude"].as_f64(),
        o_lon: response["response"]["flightroute"]["origin"]["longitude"].as_f64(),
        d_country: response["response"]["flightroute"]["destination"]["country_name"].as_str().map(|s| s.trim().to_string()),
        d_municipality: response["response"]["flightroute"]["destination"]["municipality"].as_str().map(|s| s.trim().to_string()),
        d_airport: response["response"]["flightroute"]["destination"]["iata_code"].as_str().map(|s| s.trim().to_string()),
        d_lat: response["response"]["flightroute"]["destination"]["latitude"].as_f64(),
        d_lon: response["response"]["flightroute"]["destination"]["longitude"].as_f64(),
    };

    return Ok(flight_data)
}

fn print_aircraft_data(aircraft: Aircraft, flight_data: FlightData) {
    print!("{}[2J", 27 as char);
    println!("{:<9}{:<10}{:<10}{:<50}{:<24}{:<10}{:<20}{:<45}{:<45}", "HEX", "REG", "FLIGHT", "TYPE", "LOC", "DIST", "LINE", "DEPARTURE", "ARRIVAL");
    let location = match (aircraft.latitude, aircraft.longitude) {
        (Some(lat), Some(lon)) => format!("{:<12.5}{:<12.5}", lat, lon),
        _ => "?".to_string(),
    };
    println!(
        "{:<9}{:<10}{:<10}{:<49.49} {:<24}{:<10}{:<19.19} {:<19.19} {:<19.19} {:<4.4} {:<19.19} {:<19.19} {:<4.4}",
        aircraft.hex,
        aircraft.reg.as_deref().unwrap_or("?"),
        aircraft.flight.as_deref().unwrap_or("?"),
        aircraft.aircraft_type.as_deref().unwrap_or("?"),
        location,
        match aircraft.distance { Some(dist) => dist.to_string(), _ => "?".to_string() },
        flight_data.airline.as_deref().unwrap_or("?"),
        flight_data.o_country.as_deref().unwrap_or("?"),
        flight_data.o_municipality.as_deref().unwrap_or("?"),
        flight_data.o_airport.as_deref().unwrap_or("?"),
        flight_data.d_country.as_deref().unwrap_or("?"),
        flight_data.d_municipality.as_deref().unwrap_or("?"),
        flight_data.d_airport.as_deref().unwrap_or("?")
    );
}