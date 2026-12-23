// ! The user's own name for an account, shown inside the app and in its notifications in place of
// the platform's, which it never overwrites.

// ! In UTF-16 units, as a browser's field counts them.
pub const NICKNAME_MAX_LENGTH: usize = 30;

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum NicknameError {
    #[error("the nickname is longer than {NICKNAME_MAX_LENGTH} characters")]
    TooLong,
    #[error("the nickname holds a control character")]
    ControlCharacter,
}

// ! Trimmed; empty is no nickname.
pub fn normalized(value: Option<&str>) -> Result<Option<String>, NicknameError> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };

    if value.chars().any(char::is_control) {
        return Err(NicknameError::ControlCharacter);
    }

    if value.encode_utf16().count() > NICKNAME_MAX_LENGTH {
        return Err(NicknameError::TooLong);
    }

    Ok(Some(value.to_owned()))
}
