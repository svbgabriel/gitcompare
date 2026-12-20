//! Datas relativas ("3 days ago"), com os mesmos limites do Moment.js.

/// Descreve há quanto tempo ocorreu o instante ISO 8601 informado.
pub fn from_now(iso_date: &str) -> String {
    let elapsed_ms = js_sys::Date::now() - js_sys::Date::parse(iso_date);
    humanize(elapsed_ms / 1000.0)
}

fn humanize(seconds: f64) -> String {
    let seconds = seconds.max(0.0);
    let minutes = (seconds / 60.0).round();
    let hours = (seconds / 3600.0).round();
    let days = (seconds / 86_400.0).round();
    let months = (days / 30.44).round();
    let years = (days / 365.25).round();

    match () {
        _ if seconds < 45.0 => "a few seconds ago".into(),
        _ if seconds < 90.0 => "a minute ago".into(),
        _ if minutes < 45.0 => format!("{minutes} minutes ago"),
        _ if minutes < 90.0 => "an hour ago".into(),
        _ if hours < 22.0 => format!("{hours} hours ago"),
        _ if hours < 36.0 => "a day ago".into(),
        _ if days < 26.0 => format!("{days} days ago"),
        _ if days < 46.0 => "a month ago".into(),
        _ if days < 320.0 => format!("{months} months ago"),
        _ if days < 548.0 => "a year ago".into(),
        _ => format!("{years} years ago"),
    }
}

#[cfg(test)]
mod tests {
    use super::humanize;

    #[test]
    fn humanizes_elapsed_time() {
        const DAY: f64 = 86_400.0;
        assert_eq!(humanize(-5.0), "a few seconds ago");
        assert_eq!(humanize(600.0), "10 minutes ago");
        assert_eq!(humanize(3.0 * DAY), "3 days ago");
        assert_eq!(humanize(90.0 * DAY), "3 months ago");
        assert_eq!(humanize(800.0 * DAY), "2 years ago");
    }
}
