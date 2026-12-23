// ! What changed from one snapshot sent to a dashboard to the next: with ten accounts the whole
// one weighs megabytes, and most pushes change a few numbers. The interface puts the snapshot back
// together in `lib/state/snapshot-patch.ts`.
//
// A patch is `{"v": value}` for a value put whole, `{"o": {key: patch}, "d": [keys]}` for an
// object's changed and new keys and the ones it lost, `{"i": {index: patch}}` for an array of the
// same length.

mod index;

use std::fmt::Write;

use serde::Serialize;

use index::{Indexed, Parts, Place};

// ! `number` grows by one with each snapshot: a page applies a patch only to the one it is `from`,
// and asks for the whole snapshot otherwise.
pub struct NumberedSnapshot {
    number: u64,
    content: Indexed,
}

impl NumberedSnapshot {
    pub fn new(number: u64, snapshot: &impl Serialize) -> serde_json::Result<Self> {
        Ok(Self {
            number,
            content: Indexed::new(snapshot)?,
        })
    }

    pub fn number(&self) -> u64 {
        self.number
    }

    pub fn text(&self) -> &str {
        &self.content.text
    }

    // ! The changes since `previous`, as JSON; `None` when the whole snapshot is the better message.
    pub fn patch_from(&self, previous: &Self) -> Option<String> {
        let mut patch = String::new();
        let limit = self.text().len() / 2;
        let changes = Changes {
            before: &previous.content,
            after: &self.content,
        };

        if !changes.write(&mut patch, &previous.content.root, &self.content.root) {
            patch.push_str("{\"o\":{}}");
        }

        (patch.len() < limit).then_some(patch)
    }
}

struct Changes<'a> {
    before: &'a Indexed,
    after: &'a Indexed,
}

impl Changes<'_> {
    // ! False, nothing written, when both are the same.
    fn write(&self, out: &mut String, old: &Place, new: &Place) -> bool {
        let (known, value) = (self.before.slice(&old.span), self.after.slice(&new.span));

        if known == value {
            return false;
        }

        match (&old.parts, &new.parts) {
            (Parts::Object(before), Parts::Object(after)) => {
                self.write_object(out, before, after);
            }
            (Parts::Items(before), Parts::Items(after)) if before.len() == after.len() => {
                out.push_str("{\"i\":{");

                let start = out.len();

                for (at, (old, new)) in before.iter().zip(after).enumerate() {
                    self.write_entry(out, start, old, new, |out| {
                        let _ = write!(out, "{at}");
                    });
                }

                out.push_str("}}");
            }
            _ => put(out, value),
        }

        true
    }

    // ! Both were written by the same code: their keys come in the same order, but for the ones
    // left out of one of them.
    fn write_object(
        &self,
        out: &mut String,
        before: &[(std::ops::Range<u32>, Place)],
        after: &[(std::ops::Range<u32>, Place)],
    ) {
        let mut lost = vec![true; before.len()];
        let mut next = 0;

        out.push_str("{\"o\":{");

        let start = out.len();

        for (key, new) in after {
            let name = self.after.slice(key);
            let is_key = |at: &usize| self.before.slice(&before[*at].0) == name;
            let found = (next..before.len())
                .find(is_key)
                .or_else(|| (0..next).find(is_key));

            match found {
                Some(at) => {
                    lost[at] = false;
                    next = at + 1;
                    self.write_entry(out, start, &before[at].1, new, |out| out.push_str(name));
                }
                None => {
                    separate(out, start);
                    let _ = write!(out, "\"{name}\":");
                    put(out, self.after.slice(&new.span));
                }
            }
        }

        out.push('}');

        if lost.contains(&true) {
            out.push_str(",\"d\":[");

            let start = out.len();

            for ((key, _), _) in before.iter().zip(&lost).filter(|(_, lost)| **lost) {
                separate(out, start);
                let _ = write!(out, "\"{}\"", self.before.slice(key));
            }

            out.push(']');
        }

        out.push('}');
    }

    fn write_entry(
        &self,
        out: &mut String,
        start: usize,
        old: &Place,
        new: &Place,
        name: impl FnOnce(&mut String),
    ) {
        let kept = out.len();

        separate(out, start);
        out.push('"');
        name(out);
        out.push_str("\":");

        if !self.write(out, old, new) {
            out.truncate(kept);
        }
    }
}

fn separate(out: &mut String, start: usize) {
    if out.len() > start {
        out.push(',');
    }
}

fn put(out: &mut String, value: &str) {
    out.push_str("{\"v\":");
    out.push_str(value);
    out.push('}');
}
