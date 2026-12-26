use std::sync::LazyLock;
static FINDER: LazyLock<tzf_rs::DefaultFinder> = LazyLock::new(tzf_rs::DefaultFinder::new);
/// The time zone of a spot, given as `[longitude, latitude]`.
pub fn at(p: [f64; 2]) -> String { FINDER.get_tz_name(p[0], p[1]).to_string() }
