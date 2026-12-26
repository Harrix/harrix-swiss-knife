//! Coordinates from map links and photos, and short addresses for note titles.

use std::path::{Path, PathBuf};

use image::ImageDecoder as _;
use regex::Regex;

/// About one meter: smaller differences are noise of EXIF and formatting.
const COMPARE_TOLERANCE: f64 = 1e-5;
const TAG_GPS_IFD: u16 = 0x8825;

/// Whether two points are really different places.
pub fn coordinates_differ(first: (f64, f64), second: (f64, f64)) -> bool {
    (first.0 - second.0).abs() > COMPARE_TOLERANCE || (first.1 - second.1).abs() > COMPARE_TOLERANCE
}

/// GPS position of the first photo that has one.
pub fn coordinates_from_images(paths: &[PathBuf]) -> Option<(f64, f64)> {
    paths.iter().find_map(|path| coordinates_from_image(path))
}

fn coordinates_from_image(path: &Path) -> Option<(f64, f64)> {
    let reader = image::ImageReader::open(path)
        .ok()?
        .with_guessed_format()
        .ok()?;
    let exif = reader.into_decoder().ok()?.exif_metadata().ok()??;
    let tiff = exif.strip_prefix(b"Exif\0\0").unwrap_or(&exif);
    let (lat, lon) = Tiff::new(tiff)?.gps()?;
    valid_coordinate_pair(lat, lon).then_some((lat, lon))
}

/// Minimal reader of an EXIF block: only what the GPS position needs.
struct Tiff<'a> {
    data: &'a [u8],
    little_endian: bool,
}

struct TiffEntry {
    tag: u16,
    /// Offset of the value field inside the entry.
    value_at: usize,
}

impl<'a> Tiff<'a> {
    fn new(data: &'a [u8]) -> Option<Self> {
        let little_endian = match data.get(..2)? {
            b"II" => true,
            b"MM" => false,
            _ => return None,
        };
        Some(Self {
            data,
            little_endian,
        })
    }

    fn u16(&self, at: usize) -> Option<u16> {
        let bytes: [u8; 2] = self.data.get(at..at.checked_add(2)?)?.try_into().ok()?;
        Some(if self.little_endian {
            u16::from_le_bytes(bytes)
        } else {
            u16::from_be_bytes(bytes)
        })
    }

    fn u32(&self, at: usize) -> Option<u32> {
        let bytes: [u8; 4] = self.data.get(at..at.checked_add(4)?)?.try_into().ok()?;
        Some(if self.little_endian {
            u32::from_le_bytes(bytes)
        } else {
            u32::from_be_bytes(bytes)
        })
    }

    fn entries(&self, ifd: usize) -> Option<Vec<TiffEntry>> {
        let count = usize::from(self.u16(ifd)?);
        (0..count)
            .map(|index| {
                let at = ifd + 2 + index * 12;
                Some(TiffEntry {
                    tag: self.u16(at)?,
                    value_at: at + 8,
                })
            })
            .collect()
    }

    /// Degrees, minutes and seconds as three rational numbers.
    fn degrees(&self, value_at: usize) -> Option<f64> {
        let at = self.u32(value_at)? as usize;
        let mut result = 0.;
        for (index, divisor) in [1., 60., 3600.].into_iter().enumerate() {
            let top = f64::from(self.u32(at + index * 8)?);
            let bottom = f64::from(self.u32(at + index * 8 + 4)?);
            if bottom == 0. {
                return None;
            }
            result += top / bottom / divisor;
        }
        Some(result)
    }

    fn gps(&self) -> Option<(f64, f64)> {
        let root = self.entries(self.u32(4)? as usize)?;
        let gps = root.iter().find(|entry| entry.tag == TAG_GPS_IFD)?;
        let entries = self.entries(self.u32(gps.value_at)? as usize)?;
        let find = |tag: u16| entries.iter().find(|entry| entry.tag == tag);
        let signed = |reference: u16, value: u16| {
            let degrees = self.degrees(find(value)?.value_at)?;
            let letter = self.data.get(find(reference)?.value_at)?;
            Some(if matches!(letter.to_ascii_uppercase(), b'S' | b'W') {
                -degrees
            } else {
                degrees
            })
        };
        Some((signed(1, 2)?, signed(3, 4)?))
    }
}

/// Short `street, house` label from a full address and optional city.
pub fn shorten_address_for_title(address: &str, city: &str) -> String {
    let raw = address.trim();
    if raw.is_empty() {
        return String::new();
    }
    let parts: Vec<&str> = raw
        .split(',')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .collect();
    let filtered: Vec<&str> = parts
        .into_iter()
        .filter(|part| !is_postal_code(part) && !is_country_part(part) && !is_city_part(part, city))
        .collect();
    if filtered.is_empty() {
        return raw.to_string();
    }
    let mut street = String::new();
    let mut house = String::new();
    if filtered.len() == 1 {
        let (next_street, next_house) = split_single_address_part(filtered[0]);
        street = next_street;
        house = next_house;
    } else {
        for part in filtered {
            if house.is_empty() && is_house_number(part) {
                house = normalize_house_number(part);
            } else if street.is_empty() {
                street = strip_street_type(part);
            }
        }
    }
    street = street
        .trim_matches(|ch| matches!(ch, ' ' | ',' | '.'))
        .to_string();
    house = house.trim().to_string();
    if !street.is_empty() && !house.is_empty() {
        format!("{street}, {house}")
    } else if !street.is_empty() {
        street
    } else if !house.is_empty() {
        house
    } else {
        raw.to_string()
    }
}

/// Append `— street, house` to a title, replacing a previous suffix.
pub fn append_address_suffix_to_title(title: &str, short_address: &str) -> String {
    let cleaned_title = title.trim();
    let cleaned_address = short_address.trim();
    if cleaned_title.is_empty() || cleaned_address.is_empty() {
        return cleaned_title.to_string();
    }
    let separator = " — ";
    let suffix = format!("{separator}{cleaned_address}");
    if cleaned_title.ends_with(&suffix) {
        return cleaned_title.to_string();
    }
    if let Some((base, _)) = cleaned_title.rsplit_once(separator) {
        return format!("{}{separator}{cleaned_address}", base.trim_end());
    }
    format!("{cleaned_title}{separator}{cleaned_address}")
}

/// Parse `lat, lon` text.
pub fn parse_coordinates_text(text: &str) -> Option<(f64, f64)> {
    let pattern = Regex::new(r"^\s*(-?\d+(?:\.\d+)?)\s*[,;\s]\s*(-?\d+(?:\.\d+)?)\s*$").ok()?;
    let caps = pattern.captures(text)?;
    let lat = caps.get(1)?.as_str().parse().ok()?;
    let lon = caps.get(2)?.as_str().parse().ok()?;
    valid_coordinate_pair(lat, lon).then_some((lat, lon))
}

/// Parse latitude and longitude from a map URL or `lat, lon` text.
pub fn parse_coordinates_from_map_url(url: &str) -> Option<(f64, f64)> {
    if let Some(pair) = parse_coordinates_text(url) {
        return Some(pair);
    }
    let text = percent_decode(url.trim());
    if text.is_empty() {
        return None;
    }
    let parsers: [(&str, bool); 6] = [
        (r"!3d(-?\d+(?:\.\d+)?)!4d(-?\d+(?:\.\d+)?)", false),
        (r"@(-?\d+(?:\.\d+)?),(-?\d+(?:\.\d+)?)", false),
        (r"[?&]q=(-?\d+(?:\.\d+)?)[,+](-?\d+(?:\.\d+)?)", false),
        (
            r"[?&](?:ll|pt)=(-?\d+(?:\.\d+)?)[,%2C](-?\d+(?:\.\d+)?)",
            true,
        ),
        (r"[?&]m=(-?\d+(?:\.\d+)?)[,%2C](-?\d+(?:\.\d+)?)", true),
        (r"#map=\d+/(-?\d+(?:\.\d+)?)/(-?\d+(?:\.\d+)?)", false),
    ];
    for (pattern, lon_lat) in parsers {
        let Ok(regex) = Regex::new(pattern) else {
            continue;
        };
        let Some(caps) = regex.captures(&text) else {
            continue;
        };
        let first: f64 = caps.get(1)?.as_str().parse().ok()?;
        let second: f64 = caps.get(2)?.as_str().parse().ok()?;
        let (lat, lon) = if lon_lat {
            (second, first)
        } else {
            (first, second)
        };
        if valid_coordinate_pair(lat, lon) {
            return Some((lat, lon));
        }
    }
    parse_named_pair(&text, "mlat", "mlon").or_else(|| parse_named_pair(&text, "lat", "lon"))
}

/// Human-readable `lat, lon`.
pub fn format_coordinates(lat: f64, lon: f64) -> String {
    format!("{}, {}", trim_coord(lat), trim_coord(lon))
}

pub fn google_maps_url(lat: f64, lon: f64) -> String {
    format!("https://www.google.com/maps?q={lat},{lon}")
}

pub fn openstreetmap_url(lat: f64, lon: f64) -> String {
    format!("https://www.openstreetmap.org/?mlat={lat}&mlon={lon}#map=17/{lat}/{lon}")
}

pub fn yandex_maps_url(lat: f64, lon: f64) -> String {
    format!("https://yandex.ru/maps/?ll={lon}%2C{lat}&pt={lon},{lat}&z=17")
}

fn parse_named_pair(text: &str, lat_key: &str, lon_key: &str) -> Option<(f64, f64)> {
    let lat = query_number(text, lat_key)?;
    let lon = query_number(text, lon_key)?;
    valid_coordinate_pair(lat, lon).then_some((lat, lon))
}

fn query_number(text: &str, key: &str) -> Option<f64> {
    let pattern = format!(r"[?&]{key}=(-?\d+(?:\.\d+)?)");
    let regex = Regex::new(&pattern).ok()?;
    regex.captures(text)?.get(1)?.as_str().parse().ok()
}

fn valid_coordinate_pair(lat: f64, lon: f64) -> bool {
    (-90.0..=90.0).contains(&lat) && (-180.0..=180.0).contains(&lon)
}

fn trim_coord(value: f64) -> String {
    let text = format!("{value:.6}");
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            if let (Some(high), Some(low)) =
                (from_hex(bytes[index + 1]), from_hex(bytes[index + 2]))
            {
                out.push((high << 4) | low);
                index += 3;
                continue;
            }
        }
        out.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn from_hex(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn is_postal_code(part: &str) -> bool {
    let trimmed = part.trim();
    (trimmed.len() == 5 || trimmed.len() == 6) && trimmed.chars().all(|ch| ch.is_ascii_digit())
}

fn is_country_part(part: &str) -> bool {
    matches!(
        part.trim().trim_end_matches('.').to_lowercase().as_str(),
        "belarus" | "rf" | "russia" | "беларусь" | "россия" | "рф"
    )
}

fn is_city_part(part: &str, city: &str) -> bool {
    if city.trim().is_empty() {
        return false;
    }
    let Ok(prefix) = Regex::new(r"(?i)^(?:г\.?|город)\s+") else {
        return false;
    };
    prefix.replace(part.trim(), "").to_lowercase() == city.trim().to_lowercase()
}

fn is_house_number(part: &str) -> bool {
    house_number_re()
        .map(|regex| regex.is_match(&normalize_house_prefix(part)))
        .unwrap_or(false)
}

fn normalize_house_number(part: &str) -> String {
    normalize_house_prefix(part)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn normalize_house_prefix(part: &str) -> String {
    let trimmed = part.trim();
    let lower = trimmed.to_lowercase();
    for prefix in ["д.", "д ", "дом "] {
        if lower.starts_with(prefix) {
            return trimmed[prefix.len()..].trim().to_string();
        }
    }
    if lower == "д" {
        return String::new();
    }
    trimmed.to_string()
}

fn split_single_address_part(part: &str) -> (String, String) {
    let Ok(regex) = Regex::new(
        r"(?i)^(?P<street>.+?)\s+(?:(?:д\.?|дом)\s+)?(?P<house>\d+[а-яёa-z]?(?:[ксkc/]\d+[а-яёa-z]?)*)(?:\s+литера\s+[а-яёa-z])?$",
    ) else {
        return (strip_street_type(part), String::new());
    };
    if let Some(caps) = regex.captures(part.trim()) {
        let street = caps
            .name("street")
            .map(|m| strip_street_type(m.as_str()))
            .unwrap_or_default();
        let house = caps
            .name("house")
            .map(|m| m.as_str().to_string())
            .unwrap_or_default();
        return (street, house);
    }
    (strip_street_type(part), String::new())
}

fn strip_street_type(street: &str) -> String {
    const TOKENS: &[&str] = &[
        "ave",
        "avenue",
        "blvd",
        "boulevard",
        "dr",
        "drive",
        "lane",
        "rd",
        "road",
        "sq",
        "square",
        "st",
        "street",
        "аллея",
        "б-р",
        "бульвар",
        "линия",
        "наб",
        "набережная",
        "пер",
        "переулок",
        "пл",
        "площадь",
        "пр-кт",
        "пр-т",
        "проезд",
        "просп",
        "проспект",
        "тупик",
        "ул",
        "улица",
        "ш",
        "шоссе",
    ];
    let kept: Vec<&str> = street
        .split_whitespace()
        .filter(|token| {
            let cleaned = token.trim_end_matches('.').to_lowercase();
            !TOKENS.iter().any(|item| *item == cleaned)
        })
        .collect();
    let result = kept.join(" ");
    let result = result.trim_matches(|ch| matches!(ch, ' ' | ',' | '.'));
    if result.is_empty() {
        street.trim().to_string()
    } else {
        result.to_string()
    }
}

fn house_number_re() -> Option<Regex> {
    Regex::new(r"(?i)^\d+[а-яёa-z]?(?:[ксkc/]\d+[а-яёa-z]?)*(?:\s+литера\s+[а-яёa-z])?$").ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn address_is_shortened_for_a_title() {
        assert_eq!(
            shorten_address_for_title("Тверская улица, 12, Москва", "Москва"),
            "Тверская, 12"
        );
        assert_eq!(
            shorten_address_for_title(
                "190000, г. Санкт-Петербург, ул. Мира, д. 5",
                "Санкт-Петербург"
            ),
            "Мира, 5"
        );
        assert_eq!(
            append_address_suffix_to_title("Surf — Old, 1", "New, 2"),
            "Surf — New, 2"
        );
    }

    #[test]
    fn map_links_give_coordinates() {
        assert_eq!(
            parse_coordinates_from_map_url("https://www.google.com/maps?q=55.7558,37.6173"),
            Some((55.7558, 37.6173))
        );
        assert_eq!(
            parse_coordinates_from_map_url("https://yandex.ru/maps/?ll=37.6173%2C55.7558&z=17"),
            Some((55.7558, 37.6173))
        );
        assert_eq!(format_coordinates(55.755826, 37.6173), "55.755826, 37.6173");
    }

    #[test]
    fn exif_block_gives_gps() {
        let mut data = b"II\x2a\0\x08\0\0\0".to_vec();
        let entry = |tag: u16, kind: u16, count: u32, value: u32| {
            let mut bytes = tag.to_le_bytes().to_vec();
            bytes.extend(kind.to_le_bytes());
            bytes.extend(count.to_le_bytes());
            bytes.extend(value.to_le_bytes());
            bytes
        };
        // The root directory takes bytes 8..26, the GPS one 26..80.
        data.extend(1u16.to_le_bytes());
        data.extend(entry(TAG_GPS_IFD, 4, 1, 26));
        data.extend(0u32.to_le_bytes());
        data.extend(4u16.to_le_bytes());
        data.extend(entry(1, 2, 2, u32::from(b'S')));
        data.extend(entry(2, 5, 3, 80));
        data.extend(entry(3, 2, 2, u32::from(b'E')));
        data.extend(entry(4, 5, 3, 104));
        data.extend(0u32.to_le_bytes());
        for value in [10u32, 1, 30, 1, 0, 1, 20, 1, 15, 1, 36, 1] {
            data.extend(value.to_le_bytes());
        }
        let (lat, lon) = Tiff::new(&data).unwrap().gps().unwrap();
        assert!(!coordinates_differ((lat, lon), (-10.5, 20.26)));
    }
}
