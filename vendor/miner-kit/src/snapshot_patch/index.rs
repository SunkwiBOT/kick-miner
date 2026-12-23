// ! A value written as JSON with the place of each of its parts, noted while writing: two of them
// are then compared as bytes, never read back.

use std::fmt::Display;
use std::ops::Range;

use serde::ser::{self, Serialize};
use serde_json::{Error, Result};

// ! A smaller part is noted as a whole: taking it apart would cost more than it saves.
const PART_MIN_BYTES: usize = 128;

// ! Parts are noted down to one channel of one account (`accounts`, an account, its `streamers`, a
// channel): what stands inside goes whole, written at full speed.
const DEPTH_MAX: usize = 4;

type Span = Range<u32>;

pub(super) enum Parts {
    None,
    // ! Each key, its quotes left out and its escapes kept, and its value.
    Object(Vec<(Span, Place)>),
    Items(Vec<Place>),
}

pub(super) struct Place {
    pub span: Span,
    pub parts: Parts,
}

pub(super) struct Indexed {
    pub text: String,
    pub root: Place,
}

impl Indexed {
    pub fn new(value: &impl Serialize) -> Result<Self> {
        let mut writer = Writer {
            text: Vec::new(),
            depth: 0,
        };
        let root = value.serialize(&mut writer)?;
        let text = String::from_utf8(writer.text).map_err(ser::Error::custom)?;

        Ok(Self { text, root })
    }

    pub fn slice(&self, span: &Span) -> &str {
        &self.text[span.start as usize..span.end as usize]
    }
}

struct Writer {
    text: Vec<u8>,
    // ! How many objects and arrays are open.
    depth: usize,
}

impl Writer {
    fn at(&self) -> Result<u32> {
        u32::try_from(self.text.len()).map_err(ser::Error::custom)
    }

    fn whole(&mut self, value: &(impl Serialize + ?Sized)) -> Result<Place> {
        let start = self.at()?;

        serde_json::to_writer(&mut self.text, value)?;

        Ok(Place {
            span: start..self.at()?,
            parts: Parts::None,
        })
    }

    fn part(&mut self, value: &(impl Serialize + ?Sized)) -> Result<Place> {
        if self.depth < DEPTH_MAX {
            value.serialize(self)
        } else {
            self.whole(value)
        }
    }

    fn open(&mut self, bracket: u8) -> Result<u32> {
        let start = self.at()?;

        self.depth += 1;

        self.text.push(bracket);

        Ok(start)
    }

    fn close(&mut self, bracket: u8, start: u32, parts: Parts) -> Result<Place> {
        self.depth -= 1;
        self.text.push(bracket);

        let span = start..self.at()?;
        let parts = if span.len() < PART_MIN_BYTES {
            Parts::None
        } else {
            parts
        };

        Ok(Place { span, parts })
    }

    // ! A key is always text in JSON, a number's quotes added as `serde_json` does.
    fn key(&mut self, key: &(impl Serialize + ?Sized), first: bool) -> Result<Span> {
        if !first {
            self.text.push(b',');
        }

        let start = self.text.len();

        serde_json::to_writer(&mut self.text, key)?;

        if self.text[start] != b'"' {
            self.text.insert(start, b'"');
            self.text.push(b'"');
        }

        let span = u32::try_from(start + 1).map_err(ser::Error::custom)?..self.at()? - 1;

        self.text.push(b':');

        Ok(span)
    }
}

macro_rules! whole {
    ($($name:ident: $kind:ty),* $(,)?) => {
        $(fn $name(self, value: $kind) -> Result<Place> {
            self.whole(&value)
        })*
    };
}

impl<'a> ser::Serializer for &'a mut Writer {
    type Ok = Place;
    type Error = Error;
    type SerializeSeq = Items<'a>;
    type SerializeTuple = Items<'a>;
    type SerializeTupleStruct = Items<'a>;
    type SerializeTupleVariant = Items<'a>;
    type SerializeMap = Object<'a>;
    type SerializeStruct = Object<'a>;
    type SerializeStructVariant = Object<'a>;

    whole! {
        serialize_bool: bool,
        serialize_i8: i8,
        serialize_i16: i16,
        serialize_i32: i32,
        serialize_i64: i64,
        serialize_u8: u8,
        serialize_u16: u16,
        serialize_u32: u32,
        serialize_u64: u64,
        serialize_f32: f32,
        serialize_f64: f64,
        serialize_char: char,
        serialize_str: &str,
        serialize_bytes: &[u8],
    }

    fn serialize_none(self) -> Result<Place> {
        self.whole(&())
    }

    fn serialize_some<T: Serialize + ?Sized>(self, value: &T) -> Result<Place> {
        value.serialize(self)
    }

    fn serialize_unit(self) -> Result<Place> {
        self.whole(&())
    }

    fn serialize_unit_struct(self, _: &'static str) -> Result<Place> {
        self.whole(&())
    }

    fn serialize_unit_variant(self, _: &'static str, _: u32, name: &'static str) -> Result<Place> {
        self.whole(name)
    }

    fn serialize_newtype_struct<T: Serialize + ?Sized>(
        self,
        _: &'static str,
        value: &T,
    ) -> Result<Place> {
        value.serialize(self)
    }

    fn serialize_newtype_variant<T: Serialize + ?Sized>(
        self,
        _: &'static str,
        _: u32,
        name: &'static str,
        value: &T,
    ) -> Result<Place> {
        let mut object = Object::new(self, None, 1)?;

        object.add(name, value)?;
        object.finish()
    }

    fn serialize_seq(self, len: Option<usize>) -> Result<Items<'a>> {
        Items::new(self, None, len.unwrap_or(0))
    }

    fn serialize_tuple(self, len: usize) -> Result<Items<'a>> {
        Items::new(self, None, len)
    }

    fn serialize_tuple_struct(self, _: &'static str, len: usize) -> Result<Items<'a>> {
        Items::new(self, None, len)
    }

    fn serialize_tuple_variant(
        self,
        _: &'static str,
        _: u32,
        name: &'static str,
        len: usize,
    ) -> Result<Items<'a>> {
        Items::new(self, Some(name), len)
    }

    fn serialize_map(self, len: Option<usize>) -> Result<Object<'a>> {
        Object::new(self, None, len.unwrap_or(0))
    }

    fn serialize_struct(self, _: &'static str, len: usize) -> Result<Object<'a>> {
        Object::new(self, None, len)
    }

    fn serialize_struct_variant(
        self,
        _: &'static str,
        _: u32,
        name: &'static str,
        len: usize,
    ) -> Result<Object<'a>> {
        Object::new(self, Some(name), len)
    }

    fn collect_str<T: Display + ?Sized>(self, value: &T) -> Result<Place> {
        self.whole(&format_args!("{value}"))
    }
}

// ! An enum's variant with a content stands in an object of its own, `{"name": …}`.
struct Variant {
    start: u32,
    key: Span,
}

impl Variant {
    fn open(writer: &mut Writer, name: Option<&'static str>) -> Result<Option<Self>> {
        let Some(name) = name else {
            return Ok(None);
        };
        let start = writer.open(b'{')?;
        let key = writer.key(name, true)?;

        Ok(Some(Self { start, key }))
    }

    fn close(variant: Option<Self>, writer: &mut Writer, content: Place) -> Result<Place> {
        match variant {
            Some(Self { start, key }) => {
                writer.close(b'}', start, Parts::Object(vec![(key, content)]))
            }
            None => Ok(content),
        }
    }
}

pub(super) struct Items<'a> {
    writer: &'a mut Writer,
    variant: Option<Variant>,
    start: u32,
    places: Vec<Place>,
}

impl<'a> Items<'a> {
    fn new(writer: &'a mut Writer, variant: Option<&'static str>, len: usize) -> Result<Self> {
        let variant = Variant::open(writer, variant)?;
        let start = writer.open(b'[')?;

        Ok(Self {
            writer,
            variant,
            start,
            places: Vec::with_capacity(len),
        })
    }

    fn add(&mut self, value: &(impl Serialize + ?Sized)) -> Result<()> {
        if !self.places.is_empty() {
            self.writer.text.push(b',');
        }

        self.places.push(self.writer.part(value)?);

        Ok(())
    }

    fn finish(self) -> Result<Place> {
        let content = self
            .writer
            .close(b']', self.start, Parts::Items(self.places))?;

        Variant::close(self.variant, self.writer, content)
    }
}

pub(super) struct Object<'a> {
    writer: &'a mut Writer,
    variant: Option<Variant>,
    start: u32,
    places: Vec<(Span, Place)>,
    key: Option<Span>,
}

impl<'a> Object<'a> {
    fn new(writer: &'a mut Writer, variant: Option<&'static str>, len: usize) -> Result<Self> {
        let variant = Variant::open(writer, variant)?;
        let start = writer.open(b'{')?;

        Ok(Self {
            writer,
            variant,
            start,
            places: Vec::with_capacity(len),
            key: None,
        })
    }

    fn add(&mut self, key: &'static str, value: &(impl Serialize + ?Sized)) -> Result<()> {
        let key = self.writer.key(key, self.places.is_empty())?;

        self.places.push((key, self.writer.part(value)?));

        Ok(())
    }

    fn finish(self) -> Result<Place> {
        let content = self
            .writer
            .close(b'}', self.start, Parts::Object(self.places))?;

        Variant::close(self.variant, self.writer, content)
    }
}

macro_rules! items {
    ($($kind:ident $add:ident),* $(,)?) => {
        $(impl ser::$kind for Items<'_> {
            type Ok = Place;
            type Error = Error;

            fn $add<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<()> {
                self.add(value)
            }

            fn end(self) -> Result<Place> {
                self.finish()
            }
        })*
    };
}

items! {
    SerializeSeq serialize_element,
    SerializeTuple serialize_element,
    SerializeTupleStruct serialize_field,
    SerializeTupleVariant serialize_field,
}

macro_rules! object {
    ($($kind:ident),* $(,)?) => {
        $(impl ser::$kind for Object<'_> {
            type Ok = Place;
            type Error = Error;

            fn serialize_field<T: Serialize + ?Sized>(
                &mut self,
                key: &'static str,
                value: &T,
            ) -> Result<()> {
                self.add(key, value)
            }

            fn end(self) -> Result<Place> {
                self.finish()
            }
        })*
    };
}

object! { SerializeStruct, SerializeStructVariant }

impl ser::SerializeMap for Object<'_> {
    type Ok = Place;
    type Error = Error;

    fn serialize_key<T: Serialize + ?Sized>(&mut self, key: &T) -> Result<()> {
        self.key = Some(self.writer.key(key, self.places.is_empty())?);

        Ok(())
    }

    fn serialize_value<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<()> {
        let key = self
            .key
            .take()
            .ok_or_else(|| ser::Error::custom("a value without its key"))?;

        self.places.push((key, self.writer.part(value)?));

        Ok(())
    }

    fn end(self) -> Result<Place> {
        self.finish()
    }
}
