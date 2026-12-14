use jiff::{Timestamp, tz::TimeZone};

pub fn friendly_timestamp(timestamp_ms: i64, twelve_hour: bool) -> Result<String, jiff::Error> {
    let time_zone = TimeZone::system();
    let timestamp = Timestamp::from_millisecond(timestamp_ms)?.to_zoned(time_zone.clone());
    let today = Timestamp::now().to_zoned(time_zone).date();
    let date = timestamp.date();
    let hour = timestamp.hour();
    let minute = timestamp.minute();
    let time = if twelve_hour {
        let hour_12 = match hour % 12 {
            0 => 12,
            hour => hour,
        };
        let period = if hour < 12 { "am" } else { "pm" };
        format!("{hour_12:02}:{minute:02} {period}")
    } else {
        format!("{hour:02}:{minute:02}")
    };

    if date == today {
        Ok(time)
    } else if date == today.yesterday()? {
        Ok(format!("Yesterday at {time}"))
    } else {
        Ok(format!(
            "{:02}/{:02}/{:04} at {time}",
            date.day(),
            date.month(),
            date.year()
        ))
    }
}
