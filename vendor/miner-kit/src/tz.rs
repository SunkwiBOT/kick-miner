use jiff::tz::TimeZone;
use jiff::Timestamp;

// ! The display-only zone preference: the process's own zone. Never a valid
// zone for `parse`.
pub const AUTO: &str = "AUTO";

// ! A resolved IANA zone name, accepted only if jiff's time zone database
// knows it: the system's tzdata when there is one, else the copy each app
// compiles into its binary (`tzdb-bundle-always`), so a `FROM scratch` image
// resolves the same names.
pub fn parse(time_zone: &str) -> Option<TimeZone> {
    TimeZone::get(time_zone).ok()
}

// ! Minutes since local midnight in an already validated zone. An unparsable
// value falls back to UTC rather than the host's own zone, which would
// silently disagree with whatever zone the caller meant.
pub fn local_minutes_of_day(now: Timestamp, time_zone: &str) -> u16 {
    let zone = parse(time_zone).unwrap_or(TimeZone::UTC);
    let local = now.to_zoned(zone);

    (i32::from(local.hour()) * 60 + i32::from(local.minute())) as u16
}

// ! The first moment after `now` whose local time, in the same zone as `local_minutes_of_day`,
// is `minutes` past midnight: the end of a daily window under way.
pub fn next_minutes_of_day(now: Timestamp, time_zone: &str, minutes: u16) -> Option<Timestamp> {
    let local = now.to_zoned(parse(time_zone).unwrap_or(TimeZone::UTC));
    let time = jiff::civil::Time::new(
        i8::try_from(minutes / 60).ok()?,
        i8::try_from(minutes % 60).ok()?,
        0,
        0,
    )
    .ok()?;
    let today = local.with().time(time).build().ok()?;
    let next = if today.timestamp() > now {
        today
    } else {
        today.checked_add(jiff::Span::new().days(1)).ok()?
    };

    Some(next.timestamp())
}

// ! The zone exported reports are formatted in: `AUTO` is the process's own
// zone (`TZ`, else the system's), which is what makes a Docker image's `TZ=`
// reach the reports; any other value is an IANA name, UTC when unknown.
pub fn display(time_zone: &str) -> TimeZone {
    if time_zone == AUTO {
        TimeZone::system()
    } else {
        parse(time_zone).unwrap_or(TimeZone::UTC)
    }
}

// ! Carries the UTC offset so exported lines stay unambiguous across a
// daylight-saving change.
pub fn format_local(at: Timestamp, zone: &TimeZone) -> String {
    at.to_zoned(zone.clone())
        .strftime("%Y-%m-%d %H:%M:%S %:z")
        .to_string()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DateOrder {
    DayMonthYear,
    MonthDayYear,
    YearMonthDay,
}

// ! How a message the app sends writes a moment: as the dashboard does (`formatShortDateTime`),
// in the user's own zone, order and clock, the language's where none is chosen.
#[derive(Debug, Clone)]
pub struct MomentFormat {
    pub zone: TimeZone,
    pub order: Option<DateOrder>,
    pub hour12: Option<bool>,
}

impl MomentFormat {
    pub fn write(&self, language: &str, at: Timestamp) -> String {
        let date = match self.order {
            Some(DateOrder::DayMonthYear) => "%d/%m/%y",
            Some(DateOrder::MonthDayYear) => "%m/%d/%y",
            Some(DateOrder::YearMonthDay) => "%y-%m-%d",
            None => language_date(language),
        };
        let clock = if self.hour12.unwrap_or(language == "en") {
            "%I:%M %p"
        } else {
            "%H:%M"
        };

        at.to_zoned(self.zone.clone())
            .strftime(&format!("{date} {clock}"))
            .to_string()
    }
}

fn language_date(language: &str) -> &'static str {
    match language {
        "en" => "%m/%d/%y",
        "ja" | "zh-CN" | "zh-TW" => "%y/%m/%d",
        "ko" | "hu" => "%y. %m. %d.",
        "sv" => "%y-%m-%d",
        "nl" => "%d-%m-%y",
        "cs" => "%d. %m. %y",
        "da" | "de" | "fi" | "nb" | "pl" | "ro" | "ru" | "tr" | "uk" | "bg" => "%d.%m.%y",
        _ => "%d/%m/%y",
    }
}
