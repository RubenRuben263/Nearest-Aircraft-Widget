use std::f64::consts::PI;

const EARTH_RADIUS_KM: f64 = 6371.0088;

fn to_radians(degrees: f64) -> f64 {
    degrees * PI / 180.0
}

fn haversine(
    lat1: f64,
    lon1: f64,
    lat2: f64,
    lon2: f64,
) -> f64 {
    let lat1 = to_radians(lat1);
    let lon1 = to_radians(lon1);
    let lat2 = to_radians(lat2);
    let lon2 = to_radians(lon2);

    let dlat = lat2 - lat1;
    let dlon = lon2 - lon1;

    let a = (dlat / 2.0).sin().powi(2) + lat1.cos() * lat2.cos() * (dlon / 2.0).sin().powi(2);

    2.0 * EARTH_RADIUS_KM * a.sqrt().atan2((1.0 - a).sqrt())
}

fn bearing(
    lat1: f64,
    lon1: f64,
    lat2: f64,
    lon2: f64,
) -> f64 {
    let lat1 = to_radians(lat1);
    let lat2 = to_radians(lat2);
    let dlon = to_radians(lon2 - lon1);

    let y = dlon.sin() * lat2.cos();

    let x = lat1.cos() * lat2.sin()
        - lat1.sin() * lat2.cos() * dlon.cos();

    y.atan2(x)
}

pub fn calculate_route_progress(
    departure: (f64, f64),
    arrival: (f64, f64),
    current: (f64, f64),
) -> f64 {
    let total_distance = haversine(
        departure.0, departure.1,
        arrival.0, arrival.1,
    );

    let distance_to_current = haversine(
        departure.0, departure.1,
        current.0, current.1,
    );

    let theta12 = bearing(
        departure.0, departure.1,
        arrival.0, arrival.1,
    );

    let theta13 = bearing(
        departure.0, departure.1,
        current.0, current.1,
    );

    let delta13 = distance_to_current / EARTH_RADIUS_KM;

    let delta_theta = theta13 - theta12;

    let delta_at = (
        delta13.sin() * delta_theta.cos()
    ).atan2(delta13.cos());

    let distance_travelled = EARTH_RADIUS_KM * delta_at;

    let progress = if total_distance > 0.0 {
        distance_travelled / total_distance
    } else {
        0.0
    };

    progress
}