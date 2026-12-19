// ! Both platforms build a category's address the same way: apostrophes
// dropped ("Assassin's Creed" is assassins-creed), accented letters written
// plainly ("Pokémon" is pokemon), any other run of symbols one dash.
pub fn category_slug(name: &str) -> String {
    let mut slug = String::with_capacity(name.len());
    let mut dash = false;

    for ch in name.chars() {
        if matches!(ch, '\'' | '\u{2019}') {
            continue;
        }

        let ch = fold_accent(ch);

        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            dash = false;
        } else if !dash && !slug.is_empty() {
            slug.push('-');
            dash = true;
        }
    }

    slug.trim_end_matches('-').to_owned()
}

fn fold_accent(ch: char) -> char {
    match ch {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'À' | 'Á' | 'Â' | 'Ã' | 'Ä' | 'Å' => 'a',
        'ç' | 'Ç' => 'c',
        'è' | 'é' | 'ê' | 'ë' | 'È' | 'É' | 'Ê' | 'Ë' => 'e',
        'ì' | 'í' | 'î' | 'ï' | 'Ì' | 'Í' | 'Î' | 'Ï' => 'i',
        'ñ' | 'Ñ' => 'n',
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'Ò' | 'Ó' | 'Ô' | 'Õ' | 'Ö' | 'Ø' => 'o',
        'ù' | 'ú' | 'û' | 'ü' | 'Ù' | 'Ú' | 'Û' | 'Ü' => 'u',
        'ý' | 'ÿ' | 'Ý' => 'y',
        _ => ch,
    }
}

// ! A lower-case Latin letter without the marks Unicode decomposes it with (NFKD), as the
// product sites fold names: Latin-1 and Latin Extended-A.
fn fold_latin(ch: char) -> char {
    match ch {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ă' | 'ą' => 'a',
        'ç' | 'ć' | 'ĉ' | 'ċ' | 'č' => 'c',
        'ď' => 'd',
        'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ĕ' | 'ė' | 'ę' | 'ě' => 'e',
        'ĝ' | 'ğ' | 'ġ' | 'ģ' => 'g',
        'ĥ' => 'h',
        'ì' | 'í' | 'î' | 'ï' | 'ĩ' | 'ī' | 'ĭ' | 'į' => 'i',
        'ĵ' => 'j',
        'ķ' => 'k',
        'ĺ' | 'ļ' | 'ľ' => 'l',
        'ñ' | 'ń' | 'ņ' | 'ň' => 'n',
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' | 'ŏ' | 'ő' => 'o',
        'ŕ' | 'ŗ' | 'ř' => 'r',
        'ś' | 'ŝ' | 'ş' | 'š' => 's',
        'ţ' | 'ť' => 't',
        'ù' | 'ú' | 'û' | 'ü' | 'ũ' | 'ū' | 'ŭ' | 'ů' | 'ű' | 'ų' => 'u',
        'ŵ' => 'w',
        'ý' | 'ÿ' | 'ŷ' => 'y',
        'ź' | 'ż' | 'ž' => 'z',
        _ => ch,
    }
}

const SITE_SLUG_MAX: usize = 80;
const BADGE_SLUG_FALLBACK: &str = "badge";
const BADGE_DEFAULT_VERSION: &str = "1";

// ! The product sites' own address of a name (`Pokémon Trading Card Game Live` is
// pokemon-trading-card-game-live): accents dropped, `&` read as « and », any other run of
// symbols one dash, at most 80 characters.
pub fn site_slug(name: &str) -> String {
    let mut slug = String::with_capacity(name.len());

    for ch in name
        .replace('&', " and ")
        .chars()
        .flat_map(char::to_lowercase)
    {
        let spelled = match ch {
            'ß' => "ss",
            'æ' => "ae",
            'œ' => "oe",
            'þ' => "th",
            'ð' | 'đ' => "d",
            'ł' => "l",
            _ => "",
        };

        if !spelled.is_empty() {
            slug.push_str(spelled);
            continue;
        }

        let ch = fold_latin(ch);

        if ch.is_ascii_alphanumeric() {
            slug.push(ch);
        } else if !slug.ends_with('-') {
            slug.push('-');
        }
    }

    let slug = slug.trim_matches('-');

    slug[..slug.len().min(SITE_SLUG_MAX)]
        .trim_end_matches('-')
        .to_owned()
}

// ! A badge's page on Twitch Alerts' site: its set, then its version unless it is `1`.
pub fn badge_slug(set_id: &str, version_id: &str) -> String {
    let set = Some(site_slug(set_id))
        .filter(|slug| !slug.is_empty())
        .unwrap_or_else(|| BADGE_SLUG_FALLBACK.to_owned());
    let version = site_slug(version_id);

    if version_id == BADGE_DEFAULT_VERSION || version.is_empty() {
        set
    } else {
        format!("{set}-{version}")
    }
}

// ! Exports open as-is in a spreadsheet: UTF-8 BOM, CRLF endings, RFC 4180
// escaping (a value touching a comma, quote or line break is quoted, with any
// quote inside doubled). A value starting with a formula prefix (titles and
// campaign names are set by others) is quoted with a leading `'` guard too,
// per https://owasp.org/www-community/attacks/CSV_Injection, also behind
// leading spaces, which a spreadsheet may trim on import.
pub const CSV_BOM: char = '\u{feff}';

pub fn push_csv_row<'a>(csv: &mut String, fields: impl IntoIterator<Item = &'a str>) {
    for (index, value) in fields.into_iter().enumerate() {
        if index > 0 {
            csv.push(',');
        }

        let formula = value.trim_start().starts_with(['=', '+', '-', '@']);
        let guarded = formula || value.starts_with(['\t', '\r']);

        if guarded || value.contains(['"', ',', '\n', '\r']) {
            csv.push('"');

            if guarded {
                csv.push('\'');
            }

            csv.push_str(&value.replace('"', "\"\""));
            csv.push('"');
        } else {
            csv.push_str(value);
        }
    }

    csv.push_str("\r\n");
}
