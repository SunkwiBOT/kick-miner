// ! How a text too long for its target is cut: the characters that fit, then « … ».

use std::borrow::Cow;

use super::format::{Line, Mark, Mention, Segment, Style};

pub(crate) const ELLIPSIS: char = '…';

// ! A text written within `max` UTF-16 units, as Discord and Telegram count them, each item
// weighing what its target writes for it (an escape, an entity). Too long, it keeps the items that
// fit before « … »: never half a character, a surrogate pair or an escape. Says whether it cut.
pub(crate) fn clip<T>(
    items: impl Iterator<Item = T> + Clone,
    max: usize,
    units: impl Fn(&T) -> usize,
    write: impl Fn(&mut String, &T),
) -> (String, bool) {
    let cut = items.clone().map(|item| units(&item)).sum::<usize>() > max;
    let room = if cut {
        max.saturating_sub(ELLIPSIS.len_utf16())
    } else {
        max
    };
    let mut text = String::new();
    let mut used = 0;

    for item in items {
        let size = units(&item);

        if used + size > room {
            break;
        }

        write(&mut text, &item);
        used += size;
    }

    if cut && max >= ELLIPSIS.len_utf16() {
        text.push(ELLIPSIS);
    }

    (text, cut)
}

// ! How a target writes a notification line: its text (as typed inside code, inline or a block,
// where nothing else shows), its channel (plain inside code, never a link inside a link), and what
// opens and closes each style and link.
pub(crate) trait LineTarget {
    // ! What a written piece costs against the target's limit: its UTF-16 units, unless the
    // target counts something else.
    fn units(&self, written: &str) -> usize {
        units(written)
    }
    fn text(&self, part: &str, code: Option<Style>, room: usize) -> (String, bool);
    fn channel(&self, code: bool, link: bool) -> String;
    fn mention(&self, mention: &Mention) -> String;
    fn open<'a>(&self, mark: &'a Mark) -> Cow<'a, str>;
    fn close<'a>(&self, mark: &'a Mark) -> Cow<'a, str>;
}

// ! A notification line within `max` units. Its text is cut with « … » where the room ends, its
// channel (a link, never cut through) gives way to « … »; the room keeps what closes every style
// and link open, so a cut never leaves a marker or a tag unclosed. A style or a link is only
// written once something shows inside it, and code stands outside every other one: they close
// before it and open again after it, as Telegram allows nothing around code. The spaces at either
// end of a text stand outside the styles and links around it (code shows them as typed): Discord
// reads no italic that opens or closes on a space. A cut falling right between two pieces, with
// no room left for « … », is written again one unit shorter to show it.
pub(crate) fn clip_line(line: &Line, max: usize, target: &impl LineTarget) -> String {
    let (whole, _) = write_line(line, usize::MAX, target, false);

    if target.units(&whole) <= max {
        return whole;
    }

    match write_line(line, max, target, false) {
        (_, true) if max >= ELLIPSIS.len_utf16() => {
            write_line(line, max - ELLIPSIS.len_utf16(), target, true).0
        }
        (cut, _) => cut,
    }
}

// ! The line written within `max`, and whether it stopped short with no « … » shown. `reserved`:
// one « … » more than `max` is free, written where the line stops if nothing cut before wrote one.
fn write_line(line: &Line, max: usize, target: &impl LineTarget, reserved: bool) -> (String, bool) {
    let both = |mark: &Mark| target.units(&target.open(mark)) + target.units(&target.close(mark));
    let mut written = String::new();
    let mut used = 0;
    let mut open: Vec<&Mark> = Vec::new();
    let mut pending: Vec<&Mark> = Vec::new();
    let mut outside_code: Vec<&Mark> = Vec::new();
    let mut held = String::new();
    let mut bare = false;

    for segment in &line.0 {
        match segment {
            Segment::Open(mark) => pending.push(mark),
            Segment::Close(mark) => {
                if pending.last() == Some(&mark) {
                    pending.pop();
                } else {
                    let close = target.close(mark);

                    used += target.units(&close);
                    written.push_str(&close);
                    open.pop();
                }

                if mark.code() {
                    pending.splice(0..0, outside_code.drain(..));
                }
            }
            Segment::Text(_) | Segment::Mention(_) | Segment::Channel => {
                let code_style = pending.iter().chain(&open).find_map(|mark| match mark {
                    Mark::Style(style) if style.code() => Some(*style),
                    _ => None,
                });
                let code = code_style.is_some();
                let (lead, part, trail) = match segment {
                    Segment::Text(part) if !code => {
                        let inner = part.trim_start();
                        let core = inner.trim_end();

                        (
                            &part[..part.len() - inner.len()],
                            core,
                            &inner[core.len()..],
                        )
                    }
                    Segment::Text(part) => ("", part.as_str(), ""),
                    _ => ("", "", ""),
                };
                let linked = pending
                    .iter()
                    .chain(&open)
                    .any(|mark| matches!(mark, Mark::Link(_)));
                let closing: usize = open
                    .iter()
                    .map(|mark| target.units(&target.close(mark)))
                    .sum();
                let plain = max.saturating_sub(used + closing);
                let room = plain.saturating_sub(pending.iter().map(|mark| both(mark)).sum());

                if room < ELLIPSIS.len_utf16() && !pending.is_empty() {
                    if reserved || plain >= ELLIPSIS.len_utf16() {
                        written.push(ELLIPSIS);
                    } else {
                        bare = true;
                    }

                    held.clear();

                    break;
                }

                if part.is_empty() && matches!(segment, Segment::Text(_)) {
                    used += target.units(lead);
                    held.push_str(lead);

                    continue;
                }

                let (piece, cut) = match segment {
                    Segment::Text(_) => target.text(
                        part,
                        code_style,
                        room.saturating_sub(target.units(lead) + target.units(trail)),
                    ),
                    whole => {
                        let whole = match whole {
                            Segment::Mention(mention) => target.mention(mention),
                            _ => target.channel(code, linked),
                        };

                        if target.units(&whole) <= room {
                            (whole, false)
                        } else if room >= ELLIPSIS.len_utf16() {
                            (ELLIPSIS.to_string(), true)
                        } else {
                            (String::new(), true)
                        }
                    }
                };

                if !piece.is_empty() {
                    if pending.iter().any(|mark| mark.code()) {
                        for mark in open.drain(..).rev() {
                            let close = target.close(mark);

                            used += target.units(&close);
                            written.push_str(&close);
                            outside_code.insert(0, mark);
                        }

                        let code_at = pending.iter().position(|mark| mark.code());

                        outside_code.extend(pending.drain(..code_at.unwrap_or_default()));
                    }

                    used += target.units(lead);
                    written.push_str(&held);
                    written.push_str(lead);
                    held.clear();

                    for mark in pending.drain(..) {
                        let opening = target.open(mark);

                        used += target.units(&opening);
                        written.push_str(&opening);
                        open.push(mark);
                    }

                    used += target.units(&piece);
                    written.push_str(&piece);

                    if !cut {
                        used += target.units(trail);
                        held.push_str(trail);
                    }
                }

                if cut {
                    if piece.is_empty() && reserved {
                        written.push(ELLIPSIS);
                    } else if piece.is_empty() {
                        bare = true;
                    }

                    held.clear();

                    break;
                }
            }
        }
    }

    for mark in open.iter().rev() {
        written.push_str(&target.close(mark));
    }

    written.push_str(&held);

    (written, bare)
}

pub(crate) fn units(text: &str) -> usize {
    text.encode_utf16().count()
}

pub(crate) fn clip_text(text: &str, max: usize) -> String {
    clip(
        text.chars(),
        max,
        |ch| ch.len_utf16(),
        |clipped, ch| clipped.push(*ch),
    )
    .0
}
