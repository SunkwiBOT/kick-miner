use crate::api::KickPage;

// ! `popout/<login>/chat` is a channel's own pop-out chat.
const POPOUT: &str = "popout";

pub fn normalize_login(input: &str) -> Option<String> {
    let text = input.trim().to_ascii_lowercase();

    let login = match text.find("kick.com/") {
        Some(at) => {
            let mut parts = text[at + "kick.com/".len()..]
                .split(['/', '?', '#'])
                .filter(|part| !part.is_empty());
            match parts.next() {
                Some(POPOUT) => parts.next().unwrap_or(""),
                Some(page) if KickPage::ALL.iter().any(|kick| kick.name() == page) => "",
                Some(part) => part,
                None => "",
            }
        }
        None => text
            .trim_start_matches('@')
            .split('?')
            .next()
            .unwrap_or("")
            .trim_end_matches('/'),
    };

    let trimmed = login.to_owned();

    if trimmed.is_empty()
        || trimmed.len() > 25
        || !trimmed
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
    {
        return None;
    }

    Some(trimmed)
}
