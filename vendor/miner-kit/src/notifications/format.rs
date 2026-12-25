// ! How a notification reads: the full message, one compact line, or the
// user's own line per event, and the Drop progress milestones worth a
// message.

use std::borrow::Cow;
use std::collections::BTreeMap;

use percent_encoding::{utf8_percent_encode, AsciiSet, NON_ALPHANUMERIC};
use serde::{Deserialize, Serialize};

// ! A line, not a letter: the compact line stays short on a phone too.
pub const TEMPLATE_MAX_CHARS: usize = 300;
pub const MILESTONES_MAX: usize = 20;
const PERCENT_MAX: u8 = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(repr(enum = name)))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum NotificationMode {
    #[default]
    Normal,
    Compact,
    Custom,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[cfg_attr(
    feature = "ts",
    derive(ts_rs::TS),
    ts(rename = "NotificationFormatType")
)]
#[serde(default)]
pub struct NotificationFormat {
    pub mode: NotificationMode,
    // ! The picture beside a compact or custom line; the normal message always shows it.
    pub show_image: bool,
    // ! By the app's event key (`drop_progress`, `bonus_claimed`…), only the lines the user
    // edited: an event without one reads its default line, in the notifications' language.
    pub templates: BTreeMap<String, String>,
}

impl NotificationFormat {
    // ! Every template against the variables its event offers.
    pub fn check<'a>(
        &self,
        variables: impl Fn(&str) -> Option<&'a [&'a str]>,
    ) -> Result<(), FormatProblem> {
        for (event, template) in &self.templates {
            let Some(offered) = variables(event) else {
                return Err(FormatProblem {
                    event: event.clone(),
                    problem: TemplateProblem::UnknownEvent,
                });
            };

            check(template, offered).map_err(|problem| FormatProblem {
                event: event.clone(),
                problem,
            })?;
        }

        Ok(())
    }

    // ! The user's own line for the event, else the default one the app gives.
    pub fn template<'a>(
        &'a self,
        event: &str,
        default: impl FnOnce() -> Option<String>,
    ) -> Option<Cow<'a, str>> {
        if self.mode != NotificationMode::Custom {
            return None;
        }

        self.templates
            .get(event)
            .filter(|template| !template.trim().is_empty())
            .map(|template| Cow::Borrowed(template.as_str()))
            .or_else(|| default().map(Cow::Owned))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormatProblem {
    pub event: String,
    pub problem: TemplateProblem,
}

impl std::fmt::Display for FormatProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "the {} template ", self.event)?;

        match &self.problem {
            TemplateProblem::TooLong { max } => write!(f, "is longer than {max} characters"),
            TemplateProblem::Unclosed { at } => {
                write!(f, "opens a variable at {at} it never closes")
            }
            TemplateProblem::Lone { at } => write!(f, "has a lone % at {at}"),
            TemplateProblem::StyleUnclosed { at, marker } => {
                write!(f, "opens {marker} at {at} it never closes")
            }
            TemplateProblem::StyleCrossed { at, marker } => {
                write!(f, "closes {marker} at {at} across a style opened inside it")
            }
            TemplateProblem::Unknown { names } => {
                write!(f, "uses unknown variables: {}", names.join(", "))
            }
            TemplateProblem::UnknownEvent => write!(f, "is for no known event"),
        }
    }
}

// ! Positions count characters from 0, as the page shows them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "TemplateProblemType"))]
#[serde(tag = "kind", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TemplateProblem {
    TooLong { max: usize },
    Unclosed { at: usize },
    Lone { at: usize },
    StyleUnclosed { at: usize, marker: String },
    StyleCrossed { at: usize, marker: String },
    Unknown { names: Vec<String> },
    UnknownEvent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(repr(enum = name)))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TemplateProblemKind {
    TooLong,
    Unclosed,
    Lone,
    StyleUnclosed,
    StyleCrossed,
    Unknown,
    UnknownEvent,
}

impl TemplateProblem {
    pub const fn kind(&self) -> TemplateProblemKind {
        match self {
            Self::TooLong { .. } => TemplateProblemKind::TooLong,
            Self::Unclosed { .. } => TemplateProblemKind::Unclosed,
            Self::Lone { .. } => TemplateProblemKind::Lone,
            Self::StyleUnclosed { .. } => TemplateProblemKind::StyleUnclosed,
            Self::StyleCrossed { .. } => TemplateProblemKind::StyleCrossed,
            Self::Unknown { .. } => TemplateProblemKind::Unknown,
            Self::UnknownEvent => TemplateProblemKind::UnknownEvent,
        }
    }
}

// ! The styles a line may use, typed as on Discord; the page draws its preview with them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(
    feature = "ts",
    derive(ts_rs::TS),
    ts(
        repr(enum = name),
        rename = "NotificationStyle",
        rename_all = "SCREAMING_SNAKE_CASE"
    )
)]
pub enum Style {
    Bold,
    Italic,
    Underline,
    Strike,
    Code,
    CodeBlock,
    Spoiler,
}

impl Style {
    pub const fn marker(self) -> &'static str {
        match self {
            Self::Bold => "**",
            Self::Italic => "*",
            Self::Underline => "__",
            Self::Strike => "~~",
            Self::Code => "`",
            Self::CodeBlock => "```",
            Self::Spoiler => "||",
        }
    }

    // ! Inside code, every character shows as typed.
    pub const fn code(self) -> bool {
        matches!(self, Self::Code | Self::CodeBlock)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Piece<'a> {
    Text(String),
    Variable(&'a str),
    Open(Style),
    Close(Style),
    // ! `[label](address)`: the address as typed, its variables filled in when the line is written.
    LinkOpen(Vec<Piece<'a>>),
    LinkClose,
}

// ! A backslash keeps the marker character after it as text.
const ESCAPED: [char; 8] = ['\\', '*', '_', '~', '|', '`', '[', ']'];
const LINK_MARKER: &str = "[";

// ! An open `[`: where its `]` and its `)` are, and how many styles were open around it.
struct OpenLink {
    close: usize,
    end: usize,
    depth: usize,
    at: usize,
}

#[derive(Default)]
struct Pieces<'a> {
    pieces: Vec<Piece<'a>>,
    text: String,
    // ! The styles open, innermost last, with where each opened.
    open: Vec<(Style, usize)>,
    link: Option<OpenLink>,
}

impl<'a> Pieces<'a> {
    fn push(&mut self, piece: Piece<'a>) {
        if !self.text.is_empty() {
            self.pieces
                .push(Piece::Text(std::mem::take(&mut self.text)));
        }

        self.pieces.push(piece);
    }

    fn code(&self) -> bool {
        self.open.last().is_some_and(|(style, _)| style.code())
    }

    // ! A style opened outside a link is out of reach inside its label.
    fn innermost(&self, style: Style) -> bool {
        let floor = self.link.as_ref().map_or(0, |link| link.depth);

        self.open.len() > floor && self.open.last().is_some_and(|(open, _)| *open == style)
    }

    // ! Whether `style` is the innermost style open and `under` the one right beneath it, both
    // within reach.
    fn innermost_over(&self, style: Style, under: Style) -> bool {
        let floor = self.link.as_ref().map_or(0, |link| link.depth);

        self.open.len() > floor + 1
            && matches!(self.open[self.open.len() - 2..], [(below, _), (top, _)] if below == under && top == style)
    }

    // ! A marker closes its style when it is the innermost one open, opens it when it is not open.
    fn toggle(&mut self, style: Style, at: usize) -> Result<(), TemplateProblem> {
        if self.innermost(style) {
            self.open.pop();

            if style == Style::CodeBlock && self.text.ends_with('\n') {
                self.text.pop();
            }

            self.push(Piece::Close(style));
        } else if self.open.iter().any(|(open, _)| *open == style) {
            return Err(TemplateProblem::StyleCrossed {
                at,
                marker: style.marker().to_owned(),
            });
        } else {
            self.open.push((style, at));
            self.push(Piece::Open(style));
        }

        Ok(())
    }

    // ! Every style opened inside the label closes before its `]`.
    fn close_link(&mut self) -> Result<Option<usize>, TemplateProblem> {
        let Some(link) = self.link.take() else {
            return Ok(None);
        };

        if let Some((style, at)) = self.open.get(link.depth) {
            return Err(TemplateProblem::StyleUnclosed {
                at: *at,
                marker: style.marker().to_owned(),
            });
        }

        self.push(Piece::LinkClose);

        Ok(Some(link.end))
    }
}

// ! Where the `]` and the `)` of a link opened just before `from` are: a `[` with no `](…)` after
// it on the same line is text.
fn link_bounds(template: &str, from: usize) -> Option<(usize, usize)> {
    let mut chars = template[from..].char_indices().peekable();
    let close = loop {
        let (offset, ch) = chars.next()?;

        match ch {
            '\n' => return None,
            '\\' if chars.peek().is_some_and(|(_, next)| *next != '\n') => {
                chars.next();
            }
            ']' if chars.peek().is_some_and(|(_, next)| *next == '(') => break from + offset,
            _ => {}
        }
    };
    let address = close + 2;
    let end = address + template[address..].find([')', '\n'])?;

    (template[end..].starts_with(')') && end > address).then_some((close, end))
}

// ! In an address, a `%` that starts no `%name%` is the address's own, as in `%20`.
fn address(text: &str) -> Vec<Piece<'_>> {
    let is_name = |ch: char| ch.is_alphanumeric() || ch == '_';
    let mut pieces = Vec::new();
    let mut plain = String::new();
    let mut rest = text;

    while let Some(start) = rest.find('%') {
        plain.push_str(&rest[..start]);

        let after = &rest[start + 1..];

        if let Some(next) = after.strip_prefix('%') {
            plain.push('%');
            rest = next;
            continue;
        }

        let length = after.find(|ch: char| !is_name(ch)).unwrap_or(after.len());
        let name = &after[..length];
        let encoded = after
            .as_bytes()
            .get(..2)
            .is_some_and(|prefix| prefix.iter().all(u8::is_ascii_hexdigit));

        if encoded
            && !(after[length..].starts_with('%')
                && Topic::all()
                    .iter()
                    .any(|topic| topic.variables().contains(&name)))
        {
            plain.push('%');
            plain.push_str(&after[..2]);
            rest = &after[2..];
            continue;
        }

        if length > 0 && after[length..].starts_with('%') {
            if !plain.is_empty() {
                pieces.push(Piece::Text(std::mem::take(&mut plain)));
            }

            pieces.push(Piece::Variable(&after[..length]));
            rest = &after[length + 1..];
        } else {
            plain.push('%');
            rest = after;
        }
    }

    plain.push_str(rest);

    if !plain.is_empty() {
        pieces.push(Piece::Text(plain));
    }

    pieces
}

// ! `%name%` is a variable, `%%` a percent sign of its own. A name is letters, digits and `_`:
// a `%` before anything else stands alone. `**bold**`, `*italic*`, `__underline__`,
// `~~strike~~`, `` `code` ``, ```` ```code block``` ```` and `||spoiler||` nest but never cross;
// inside code, only a variable and the closing backticks are more than text. In a run of three
// `*`, the italic one is the innermost. A run of four right inside bold then italic closes both and
// opens italic again, as `***a****b*` (bold and italic, then italic). `[label](address)` is a link:
// its label takes styles and variables, its address variables. A line break is one, as typed.
pub fn parse(template: &str) -> Result<Vec<Piece<'_>>, TemplateProblem> {
    let is_name = |ch: char| ch.is_alphanumeric() || ch == '_';
    let mut line = Pieces::default();
    let mut chars = template.char_indices().enumerate().peekable();

    while let Some((at, (byte, ch))) = chars.next() {
        match ch {
            '%' => {
                if chars.next_if(|(_, (_, next))| *next == '%').is_some() {
                    line.text.push('%');
                    continue;
                }

                let start = byte + ch.len_utf8();
                let mut end = start;

                while let Some((_, (inner, next))) = chars.next_if(|(_, (_, next))| is_name(*next))
                {
                    end = inner + next.len_utf8();
                }

                if end == start {
                    return Err(TemplateProblem::Lone { at });
                }

                if chars.next_if(|(_, (_, next))| *next == '%').is_none() {
                    return Err(TemplateProblem::Unclosed { at });
                }

                line.push(Piece::Variable(&template[start..end]));
            }
            '\\' => match chars.next_if(|(_, (_, next))| ESCAPED.contains(next)) {
                Some((_, (_, escaped))) => line.text.push(escaped),
                None => line.text.push('\\'),
            },
            '`' if line.innermost(Style::Code) => line.toggle(Style::Code, at)?,
            '`' if template[byte + 1..].starts_with("``") => {
                chars.next();
                chars.next();
                line.toggle(Style::CodeBlock, at)?;

                if line.innermost(Style::CodeBlock) {
                    chars.next_if(|(_, (_, next))| *next == '\n');
                }
            }
            '`' if !line.code() => line.toggle(Style::Code, at)?,
            _ if line.code() => line.text.push(ch),
            '*' => {
                let mut run = 1;

                while chars.next_if(|(_, (_, next))| *next == '*').is_some() {
                    run += 1;
                }

                let mut offset = 0;

                while run > 0 {
                    let style = match run {
                        1 => Style::Italic,
                        3 if line.innermost(Style::Italic) => Style::Italic,
                        4 if line.innermost_over(Style::Italic, Style::Bold) => Style::Italic,
                        _ => Style::Bold,
                    };

                    line.toggle(style, at + offset)?;
                    offset += style.marker().len();
                    run -= style.marker().len();
                }
            }
            '_' | '~' | '|' if chars.next_if(|(_, (_, next))| *next == ch).is_some() => {
                let style = match ch {
                    '_' => Style::Underline,
                    '~' => Style::Strike,
                    _ => Style::Spoiler,
                };

                line.toggle(style, at)?;
            }
            '[' if line.link.is_none() => match link_bounds(template, byte + 1) {
                Some((close, end)) => {
                    line.link = Some(OpenLink {
                        close,
                        end,
                        depth: line.open.len(),
                        at,
                    });
                    line.push(Piece::LinkOpen(address(&template[close + 2..end])));
                }
                None => line.text.push('['),
            },
            ']' if line.link.as_ref().is_some_and(|link| link.close == byte) => {
                if let Some(end) = line.close_link()? {
                    while chars.next_if(|(_, (inner, _))| *inner <= end).is_some() {}
                }
            }
            _ => line.text.push(ch),
        }
    }

    if let Some((style, at)) = line.open.first() {
        return Err(TemplateProblem::StyleUnclosed {
            at: *at,
            marker: style.marker().to_owned(),
        });
    }

    if let Some(link) = &line.link {
        return Err(TemplateProblem::StyleUnclosed {
            at: link.at,
            marker: LINK_MARKER.to_owned(),
        });
    }

    if !line.text.is_empty() {
        line.pieces.push(Piece::Text(line.text));
    }

    Ok(line.pieces)
}

// ! Every unknown variable at once, in the order written, each named once.
pub fn check(template: &str, variables: &[&str]) -> Result<(), TemplateProblem> {
    if template.chars().count() > TEMPLATE_MAX_CHARS {
        return Err(TemplateProblem::TooLong {
            max: TEMPLATE_MAX_CHARS,
        });
    }

    let pieces = parse(template)?;
    let named = pieces.iter().flat_map(|piece| match piece {
        Piece::LinkOpen(address) => address.as_slice(),
        other => std::slice::from_ref(other),
    });
    let mut unknown: Vec<String> = Vec::new();

    for piece in named {
        if let Piece::Variable(name) = piece {
            if !variables.contains(name) && !unknown.iter().any(|known| known == name) {
                unknown.push((*name).to_owned());
            }
        }
    }

    if unknown.is_empty() {
        Ok(())
    } else {
        Err(TemplateProblem::Unknown { names: unknown })
    }
}

// ! A name a template may use: the same words in every app, as the page labels them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "NotificationVariable"))]
#[serde(rename_all = "snake_case")]
pub enum Variable {
    Account,
    Channel,
    Event,
    Message,
    Game,
    Points,
    Balance,
    Campaign,
    Reward,
    Minutes,
    Required,
    Progress,
    // ! The page of the reward's game or badge on the product site, or of the release.
    Link,
    CurrentVersion,
    NewVersion,
}

impl Variable {
    pub const ALL: [Self; 15] = [
        Self::Account,
        Self::Channel,
        Self::Event,
        Self::Message,
        Self::Game,
        Self::Points,
        Self::Balance,
        Self::Campaign,
        Self::Reward,
        Self::Minutes,
        Self::Required,
        Self::Progress,
        Self::Link,
        Self::CurrentVersion,
        Self::NewVersion,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Account => "account",
            Self::Channel => "channel",
            Self::Event => "event",
            Self::Message => "message",
            Self::Game => "game",
            Self::Points => "points",
            Self::Balance => "balance",
            Self::Campaign => "campaign",
            Self::Reward => "reward",
            Self::Minutes => "minutes",
            Self::Required => "required",
            Self::Progress => "progress",
            Self::Link => "link",
            Self::CurrentVersion => "current_version",
            Self::NewVersion => "new_version",
        }
    }
}

pub mod variables {
    use super::Variable;

    pub const ACCOUNT: &str = Variable::Account.name();
    pub const CHANNEL: &str = Variable::Channel.name();
    pub const EVENT: &str = Variable::Event.name();
    pub const MESSAGE: &str = Variable::Message.name();
    pub const GAME: &str = Variable::Game.name();
    pub const POINTS: &str = Variable::Points.name();
    pub const BALANCE: &str = Variable::Balance.name();
    pub const CAMPAIGN: &str = Variable::Campaign.name();
    pub const REWARD: &str = Variable::Reward.name();
    pub const MINUTES: &str = Variable::Minutes.name();
    pub const REQUIRED: &str = Variable::Required.name();
    pub const PROGRESS: &str = Variable::Progress.name();
    pub const LINK: &str = Variable::Link.name();
    pub const CURRENT_VERSION: &str = Variable::CurrentVersion.name();
    pub const NEW_VERSION: &str = Variable::NewVersion.name();
}

// ! What an event is about decides the variables its line may use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Topic {
    Points,
    Drops,
    Update,
    Other,
}

impl Topic {
    pub fn variables(self) -> &'static [&'static str] {
        use variables::*;

        match self {
            Self::Points => &[ACCOUNT, CHANNEL, GAME, EVENT, MESSAGE, POINTS, BALANCE],
            Self::Drops => &[
                ACCOUNT, CHANNEL, GAME, EVENT, MESSAGE, CAMPAIGN, REWARD, MINUTES, REQUIRED,
                PROGRESS, LINK,
            ],
            Self::Update => &[EVENT, MESSAGE, CURRENT_VERSION, NEW_VERSION, LINK],
            Self::Other => &[ACCOUNT, CHANNEL, GAME, EVENT, MESSAGE],
        }
    }

    fn all() -> [Self; 4] {
        [Self::Points, Self::Drops, Self::Update, Self::Other]
    }
}

// ! What opens and closes around a part of a line: a style, or a link to its address.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mark {
    Style(Style),
    Link(String),
}

impl Mark {
    pub fn code(&self) -> bool {
        matches!(self, Self::Style(style) if style.code())
    }
}

// ! Someone the user's own line calls on Discord, written as Discord reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mention {
    Role(String),
    User(String),
    Everyone,
    Here,
}

const EVERYONE: &str = "@everyone";
const HERE: &str = "@here";
// ! Discord's ids: 17 digits at least since the first ones, 19 at most in a signed 64-bit number. One
// that no such number holds makes it refuse the whole message.
const MENTION_ID_DIGITS: std::ops::RangeInclusive<usize> = 17..=19;

impl std::fmt::Display for Mention {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Role(id) => write!(f, "<@&{id}>"),
            Self::User(id) => write!(f, "<@{id}>"),
            Self::Everyone => f.write_str(EVERYONE),
            Self::Here => f.write_str(HERE),
        }
    }
}

impl Mention {
    // ! The mention `text` opens with, and its length: `<@&id>`, `<@id>`, `@everyone` or `@here`,
    // the last two as whole words (`before`: the character `text` follows).
    fn leading(text: &str, before: Option<char>) -> Option<(Self, usize)> {
        for (word, mention) in [(EVERYONE, Self::Everyone), (HERE, Self::Here)] {
            if let Some(after) = text.strip_prefix(word) {
                return (!before.is_some_and(in_word) && !after.starts_with(in_word))
                    .then_some((mention, word.len()));
            }
        }

        let inner = text.strip_prefix("<@")?;
        let (inner, role) = match inner.strip_prefix('&') {
            Some(inner) => (inner, true),
            None => (inner.strip_prefix('!').unwrap_or(inner), false),
        };
        let (id, after) = inner.split_once('>')?;

        if !MENTION_ID_DIGITS.contains(&id.len())
            || id.starts_with('0')
            || !id.bytes().all(|byte| byte.is_ascii_digit())
            || id.parse::<i64>().is_err()
        {
            return None;
        }

        let mention = if role {
            Self::Role(id.to_owned())
        } else {
            Self::User(id.to_owned())
        };

        Some((mention, text.len() - after.len()))
    }
}

// ! Chinese, Japanese or Thai put no space around a mention: only the letters an address or a
// longer word is made of count.
fn in_word(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || ch == '_'
}

// ! What the user typed, its mentions apart from its text: an address (`me@here.fr`) or an escaped
// `\@here` holds none, and the escape's own backslash is not written.
fn typed(text: &str, segments: &mut Vec<Segment>) {
    let mut from = 0;
    let mut at = 0;
    let mut before = None;

    while let Some(ch) = text[at..].chars().next() {
        let escaped = ch == '\\';
        let start = at + usize::from(escaped);
        let mention = (escaped || (matches!(ch, '<' | '@') && before != Some('\\')))
            .then(|| Mention::leading(&text[start..], before))
            .flatten();

        if let Some((mention, length)) = mention {
            if from < at {
                segments.push(Segment::Text(text[from..at].to_owned()));
            }

            at = start + length;

            if escaped {
                from = start;
            } else {
                segments.push(Segment::Mention(mention));
                from = at;
            }

            before = None;
        } else {
            at += ch.len_utf8();
            before = Some(ch);
        }
    }

    if from < text.len() {
        segments.push(Segment::Text(text[from..].to_owned()));
    }
}

// ! A line as the targets write it: the channel is a link on each. Only what the user typed gives a
// `Mention`: a variable's value (a name, a title, a chat message) is text whatever it holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Segment {
    Text(String),
    Mention(Mention),
    Channel,
    Open(Mark),
    Close(Mark),
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Line(pub Vec<Segment>);

// ! What may stand between a mention and the sentence it calls for: « <@&id>: a Drop is ready ».
const MENTION_SEPARATORS: [char; 6] = [',', ':', ';', '-', '\u{2013}', '\u{2014}'];

// ! Where an event's sentence names its channel, for the line to link it there.
pub const CHANNEL_MARK: &str = "\u{E010}";

impl Line {
    // ! « 🎁 <account> claimed a bonus chest worth 50 points on <channel>. »: the event's sentence,
    // its channel (written `CHANNEL_MARK`) the link each target draws.
    pub fn sentence(icon: &str, text: &str) -> Self {
        let lead = if icon.is_empty() {
            String::new()
        } else {
            format!("{icon} ")
        };
        let mut parts = text.splitn(2, CHANNEL_MARK);
        let mut segments = vec![Segment::Text(format!(
            "{lead}{}",
            parts.next().unwrap_or_default()
        ))];

        if let Some(after) = parts.next() {
            segments.push(Segment::Channel);
            segments.push(Segment::Text(after.replace(CHANNEL_MARK, "")));
        }

        Self(segments)
    }

    // ! Whether the line shows any text once written: its channel shows only when the event has one.
    pub fn shows_text(&self, channel: bool) -> bool {
        self.0.iter().any(|segment| match segment {
            Segment::Text(text) => text.chars().any(|ch| !ch.is_whitespace()),
            Segment::Mention(_) => true,
            Segment::Channel => channel,
            Segment::Open(_) | Segment::Close(_) => false,
        })
    }

    pub(crate) fn mentions(&self) -> impl Iterator<Item = &Mention> {
        self.0.iter().filter_map(|segment| match segment {
            Segment::Mention(mention) => Some(mention),
            _ => None,
        })
    }

    // ! The line once its mentions stand above it, as Discord shows them: those that open or end it
    // go, with what set them apart, and one inside a sentence stays there.
    pub(crate) fn below_its_mentions(&self) -> Cow<'_, Self> {
        let edge = |segment: &Segment| match segment {
            Segment::Mention(_) => true,
            Segment::Text(text) => text.trim().is_empty(),
            _ => false,
        };
        let called = |segments: &[Segment]| {
            segments
                .iter()
                .any(|segment| matches!(segment, Segment::Mention(_)))
        };
        let segments = &self.0;
        let start = segments
            .iter()
            .position(|segment| !edge(segment))
            .unwrap_or(segments.len());
        let start = if called(&segments[..start]) { start } else { 0 };
        let end = segments
            .iter()
            .rposition(|segment| !edge(segment))
            .map_or(segments.len(), |last| last + 1)
            .max(start);
        let end = if called(&segments[end..]) {
            end
        } else {
            segments.len()
        };

        if start == 0 && end == segments.len() {
            return Cow::Borrowed(self);
        }

        let mut kept = segments[start..end].to_vec();

        if let Some(Segment::Text(text)) = kept.first_mut().filter(|_| start > 0) {
            *text = text
                .trim_start_matches(|ch: char| {
                    ch.is_whitespace() || MENTION_SEPARATORS.contains(&ch)
                })
                .to_owned();
        }

        if let Some(Segment::Text(text)) = kept.last_mut().filter(|_| end < segments.len()) {
            text.truncate(text.trim_end().len());
        }

        Cow::Owned(Self(kept))
    }

    // ! A variable the event lacks reads as nothing; a link whose address is not a web one once
    // filled in is its label alone. `%channel%` shows as the channel each target links; inside an
    // address it is what `value` answers for it, the channel's login.
    pub fn template(template: &str, value: impl Fn(&str) -> Option<String>) -> Option<Self> {
        let mut links: Vec<Option<String>> = Vec::new();
        let mut segments = Vec::new();
        let mut code = false;

        for piece in parse(template).ok()? {
            if let Piece::Open(style) | Piece::Close(style) = &piece {
                if style.code() {
                    code = matches!(piece, Piece::Open(_));
                }
            }

            match piece {
                Piece::Text(text) if code => segments.push(Segment::Text(text)),
                Piece::Text(text) => typed(&text, &mut segments),
                Piece::Variable(variables::CHANNEL) => segments.push(Segment::Channel),
                Piece::Variable(name) => {
                    segments.push(Segment::Text(value(name).unwrap_or_default()));
                }
                Piece::Open(style) => segments.push(Segment::Open(Mark::Style(style))),
                Piece::Close(style) => segments.push(Segment::Close(Mark::Style(style))),
                Piece::LinkOpen(address) => {
                    let url = link_address(&address, &value);

                    if let Some(url) = &url {
                        segments.push(Segment::Open(Mark::Link(url.clone())));
                    }

                    links.push(url);
                }
                Piece::LinkClose => {
                    if let Some(Some(url)) = links.pop() {
                        segments.push(Segment::Close(Mark::Link(url)));
                    }
                }
            }
        }

        Some(Self(segments))
    }
}

// ! What a value keeps as typed inside an address: the characters RFC 3986 leaves unreserved.
const ADDRESS_VALUE: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~');

// ! `%link%` is an address of its own; any other value is written into the address as text,
// percent-encoded as both a path and a query read it.
fn link_address(pieces: &[Piece<'_>], value: &impl Fn(&str) -> Option<String>) -> Option<String> {
    let mut address = String::new();

    for piece in pieces {
        match piece {
            Piece::Text(text) => address.push_str(text),
            Piece::Variable(variables::LINK) => address.push_str(&value(variables::LINK)?),
            Piece::Variable(name) => address.extend(utf8_percent_encode(
                &value(name).unwrap_or_default(),
                ADDRESS_VALUE,
            )),
            _ => {}
        }
    }

    url::Url::parse(address.trim())
        .ok()
        .filter(|url| matches!(url.scheme(), "http" | "https"))
        .map(String::from)
}

// ! A page of a product site (`/drops/rocket-league`) in a language, as the sites write their
// addresses (`/fr`, `/pt-br`): a language they lack reads as its nearest one.
pub fn site_link(site: &str, language: &str, page: &str) -> String {
    let segment = match language {
        "es-ES" => Cow::Borrowed("es"),
        "nb" => Cow::Borrowed("no"),
        "pt-PT" => Cow::Borrowed("pt-br"),
        other => Cow::Owned(other.to_ascii_lowercase()),
    };

    format!("{site}/{segment}{page}")
}

// ! The milestones of a drop's progress worth a message, in percent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(repr(enum = name)))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MilestoneStep {
    Every5,
    #[default]
    Every25,
    Custom,
}

impl MilestoneStep {
    fn every(self) -> Option<u8> {
        match self {
            Self::Every5 => Some(5),
            Self::Every25 => Some(25),
            Self::Custom => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "DropMilestonesType"))]
#[serde(default)]
pub struct DropMilestones {
    pub step: MilestoneStep,
    // ! Read with `MilestoneStep::Custom` only, kept for the next switch back.
    pub custom: Vec<u8>,
}

impl Default for DropMilestones {
    fn default() -> Self {
        Self {
            step: MilestoneStep::default(),
            custom: vec![50, 90, 100],
        }
    }
}

impl DropMilestones {
    pub fn valid(&self) -> bool {
        self.custom.len() <= MILESTONES_MAX
            && self
                .custom
                .iter()
                .all(|milestone| (1..=PERCENT_MAX).contains(milestone))
            && (self.step != MilestoneStep::Custom || !self.custom.is_empty())
    }

    // ! Whether a milestone lies past `before` and up to `after`: an event carries the progress it
    // moved from, and one answer per update, however many milestones it passed, as the message
    // carries the latest progress.
    pub fn crossed(&self, before: u8, after: u8) -> bool {
        if after <= before {
            return false;
        }

        match self.step.every() {
            Some(every) => after / every > before / every,
            None => self
                .custom
                .iter()
                .any(|milestone| before < *milestone && *milestone <= after),
        }
    }
}

pub fn percent(current: u32, required: u32) -> u8 {
    if required == 0 {
        return PERCENT_MAX;
    }

    let percent = u64::from(current) * u64::from(PERCENT_MAX) / u64::from(required);

    u8::try_from(percent.min(u64::from(PERCENT_MAX))).unwrap_or(PERCENT_MAX)
}
