//! Reads the objects of a PDF file: cross-reference tables and streams, object
//! streams and the filters that they need. Nothing else of the format is known
//! here; `pdf.rs` decides what the objects mean.
//!
//! Objects are read one at a time, when they are asked for, and everything that a
//! file can make large is counted: objects, values, decompressed bytes and time.
//! What cannot be read is an error and never an empty result, so that the
//! inspector can tell it.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::Read;
use std::rc::Rc;
use std::time::{Duration, Instant};

use crate::limits::Limits;

/// Deepest nesting of arrays and dictionaries.
const MAX_DEPTH: usize = 64;
/// Most values in one object.
const MAX_VALUES: u32 = 2_000_000;
/// Decoded object streams that are kept for the next object.
const CACHE_BYTES: usize = 32 * 1024 * 1024;

pub(crate) type Dict = BTreeMap<String, Object>;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Object {
    Null,
    Bool(bool),
    Int(i64),
    Real,
    Name(String),
    Str(Vec<u8>),
    Array(Vec<Object>),
    Dict(Dict),
    /// The dictionary and where the data starts in the file.
    Stream(Dict, usize),
    Ref(u32),
}

impl Object {
    /// The dictionary, also that of a stream.
    pub fn dict(&self) -> Option<&Dict> {
        match self {
            Object::Dict(d) | Object::Stream(d, _) => Some(d),
            _ => None,
        }
    }

    pub fn name(&self) -> Option<&str> {
        match self {
            Object::Name(n) => Some(n),
            _ => None,
        }
    }

    pub fn int(&self) -> Option<i64> {
        match self {
            Object::Int(n) => Some(*n),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum PdfError {
    Damaged,
    TooManyObjects(usize),
    TooManyBytes(u64),
    TooLargeStream(u64),
    Time(u64),
    Filter,
}

impl PdfError {
    /// True when there is no use in reading other objects.
    pub fn is_final(&self) -> bool {
        matches!(self, PdfError::TooManyBytes(_) | PdfError::Time(_))
    }
}

impl std::fmt::Display for PdfError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PdfError::Damaged => write!(f, "the PDF is damaged"),
            PdfError::TooManyObjects(max) => {
                write!(f, "the PDF has more objects than the limit of {max}")
            }
            PdfError::TooManyBytes(max) => write!(
                f,
                "the streams of the PDF are more than the limit of {max} bytes uncompressed"
            ),
            PdfError::TooLargeStream(max) => write!(
                f,
                "a stream is more than the limit of {max} bytes uncompressed"
            ),
            PdfError::Time(max) => {
                write!(
                    f,
                    "the inspection took more than the limit of {max} seconds"
                )
            }
            PdfError::Filter => write!(f, "a stream is compressed in a way that is not supported"),
        }
    }
}

type Result<T> = std::result::Result<T, PdfError>;

// --- Syntax --------------------------------------------------------------------------------

#[derive(Debug, PartialEq)]
pub(crate) enum Token<'a> {
    Int(i64),
    Real,
    Name(String),
    Str(Vec<u8>),
    ArrayStart,
    ArrayEnd,
    DictStart,
    DictEnd,
    /// `obj`, `stream`, `R`, `true` or an operator of a page.
    Word(&'a [u8]),
}

pub(crate) struct Lexer<'a> {
    data: &'a [u8],
    pub pos: usize,
}

fn is_space(b: u8) -> bool {
    matches!(b, 0 | 9 | 10 | 12 | 13 | 32)
}

fn is_regular(b: u8) -> bool {
    !is_space(b)
        && !matches!(
            b,
            b'(' | b')' | b'<' | b'>' | b'[' | b']' | b'{' | b'}' | b'/' | b'%'
        )
}

fn hex(b: u8) -> Option<u8> {
    (b as char).to_digit(16).map(|d| d as u8)
}

impl<'a> Lexer<'a> {
    pub fn new(data: &'a [u8], pos: usize) -> Self {
        Lexer {
            data,
            pos: pos.min(data.len()),
        }
    }

    fn peek(&self) -> Option<u8> {
        self.data.get(self.pos).copied()
    }

    fn skip_space(&mut self) {
        while let Some(b) = self.peek() {
            if b == b'%' {
                while self.peek().is_some_and(|b| b != b'\n' && b != b'\r') {
                    self.pos += 1;
                }
            } else if is_space(b) {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    fn regular(&mut self) -> &'a [u8] {
        let start = self.pos;
        while self.peek().is_some_and(is_regular) {
            self.pos += 1;
        }
        &self.data[start..self.pos]
    }

    /// The next token. `Ok(None)` at the end.
    pub fn token(&mut self) -> Result<Option<Token<'a>>> {
        self.skip_space();
        let Some(b) = self.peek() else {
            return Ok(None);
        };
        let pair = self.data.get(self.pos + 1).copied();
        let token = match b {
            b'[' => self.one(Token::ArrayStart),
            b']' => self.one(Token::ArrayEnd),
            b'<' if pair == Some(b'<') => {
                self.pos += 1;
                self.one(Token::DictStart)
            }
            b'>' if pair == Some(b'>') => {
                self.pos += 1;
                self.one(Token::DictEnd)
            }
            b'<' => Token::Str(self.hex_string()?),
            b'(' => Token::Str(self.string()?),
            b'/' => {
                self.pos += 1;
                Token::Name(name(self.regular()))
            }
            b'{' | b'}' => {
                self.pos += 1;
                Token::Word(&self.data[self.pos - 1..self.pos])
            }
            b'>' | b')' => return Err(PdfError::Damaged),
            _ => number_or_word(self.regular()),
        };
        Ok(Some(token))
    }

    fn one(&mut self, token: Token<'a>) -> Token<'a> {
        self.pos += 1;
        token
    }

    fn hex_string(&mut self) -> Result<Vec<u8>> {
        self.pos += 1;
        let mut out = Vec::new();
        let mut high = None;
        loop {
            let b = self.peek().ok_or(PdfError::Damaged)?;
            self.pos += 1;
            if b == b'>' {
                out.extend(high.map(|h| h << 4));
                return Ok(out);
            }
            if is_space(b) {
                continue;
            }
            let digit = hex(b).ok_or(PdfError::Damaged)?;
            match high.take() {
                Some(h) => out.push(h << 4 | digit),
                None => high = Some(digit),
            }
        }
    }

    fn string(&mut self) -> Result<Vec<u8>> {
        self.pos += 1;
        let mut out = Vec::new();
        let mut depth = 1usize;
        loop {
            let b = self.peek().ok_or(PdfError::Damaged)?;
            self.pos += 1;
            match b {
                b'(' => depth += 1,
                b')' => {
                    depth -= 1;
                    if depth == 0 {
                        return Ok(out);
                    }
                }
                b'\\' => {
                    let e = self.peek().ok_or(PdfError::Damaged)?;
                    self.pos += 1;
                    match e {
                        b'n' => out.push(b'\n'),
                        b'r' => out.push(b'\r'),
                        b't' => out.push(b'\t'),
                        b'b' => out.push(8),
                        b'f' => out.push(12),
                        b'\r' => {
                            if self.peek() == Some(b'\n') {
                                self.pos += 1;
                            }
                        }
                        b'\n' => {}
                        b'0'..=b'7' => {
                            let mut code = u32::from(e - b'0');
                            for _ in 0..2 {
                                match self.peek() {
                                    Some(d @ b'0'..=b'7') => {
                                        code = code * 8 + u32::from(d - b'0');
                                        self.pos += 1;
                                    }
                                    _ => break,
                                }
                            }
                            out.push(code as u8);
                        }
                        other => out.push(other),
                    }
                    continue;
                }
                _ => {}
            }
            out.push(b);
        }
    }

    /// Reads one object. An indirect object is read from after its `obj`.
    fn object(&mut self) -> Result<Object> {
        let mut left = MAX_VALUES;
        let token = self.token()?.ok_or(PdfError::Damaged)?;
        self.value(token, 0, &mut left)
    }

    fn value(&mut self, token: Token<'_>, depth: usize, left: &mut u32) -> Result<Object> {
        *left = left.checked_sub(1).ok_or(PdfError::Damaged)?;
        if depth > MAX_DEPTH {
            return Err(PdfError::Damaged);
        }
        Ok(match token {
            Token::Int(n) => self.reference(n).unwrap_or(Object::Int(n)),
            Token::Real => Object::Real,
            Token::Name(n) => Object::Name(n),
            Token::Str(s) => Object::Str(s),
            Token::ArrayStart => {
                let mut items = Vec::new();
                loop {
                    match self.token()?.ok_or(PdfError::Damaged)? {
                        Token::ArrayEnd => break Object::Array(items),
                        t => items.push(self.value(t, depth + 1, left)?),
                    }
                }
            }
            Token::DictStart => {
                let mut dict = Dict::new();
                loop {
                    match self.token()?.ok_or(PdfError::Damaged)? {
                        Token::DictEnd => break Object::Dict(dict),
                        Token::Name(key) => {
                            let t = self.token()?.ok_or(PdfError::Damaged)?;
                            if t == Token::DictEnd {
                                break Object::Dict(dict);
                            }
                            let value = self.value(t, depth + 1, left)?;
                            dict.insert(key, value);
                        }
                        _ => return Err(PdfError::Damaged),
                    }
                }
            }
            Token::Word(b"true") => Object::Bool(true),
            Token::Word(b"false") => Object::Bool(false),
            Token::Word(b"null") => Object::Null,
            _ => return Err(PdfError::Damaged),
        })
    }

    /// `12 0 R`, when the number 12 has been read.
    fn reference(&mut self, number: i64) -> Option<Object> {
        let number = u32::try_from(number).ok()?;
        let start = self.pos;
        let is_reference = matches!(self.token(), Ok(Some(Token::Int(_))))
            && matches!(self.token(), Ok(Some(Token::Word(b"R"))));
        if !is_reference {
            self.pos = start;
        }
        is_reference.then_some(Object::Ref(number))
    }

    /// `12 0 obj`. Returns the number. Reads only numbers and spaces, because this
    /// is also tried at every number of a damaged file.
    fn object_start(&mut self) -> Option<u32> {
        let number = self.digits()?;
        self.digits()?;
        self.data[self.pos..].starts_with(b"obj").then(|| {
            self.pos += 3;
            number
        })
    }

    /// After the two first bytes of an inline image: skips its data, which is not text.
    pub fn skip_inline_image(&mut self) -> Result<()> {
        let mut from = self.pos;
        loop {
            let at = find(self.data, b"EI", from).ok_or(PdfError::Damaged)?;
            let before = at == 0 || is_space(self.data[at - 1]);
            if before && self.data.get(at + 2).is_none_or(|&b| !is_regular(b)) {
                self.pos = at + 2;
                return Ok(());
            }
            from = at + 1;
        }
    }

    fn digits(&mut self) -> Option<u32> {
        while self.peek().is_some_and(is_space) {
            self.pos += 1;
        }
        let start = self.pos;
        while self.peek().is_some_and(|b| b.is_ascii_digit()) {
            self.pos += 1;
        }
        let number = std::str::from_utf8(&self.data[start..self.pos]).ok()?;
        while self.peek().is_some_and(is_space) {
            self.pos += 1;
        }
        number.parse().ok()
    }

    /// An object of the file, which can be a stream.
    fn indirect(&mut self) -> Result<Object> {
        let object = self.object()?;
        let end = self.pos;
        if let Object::Dict(dict) = object {
            self.skip_space();
            if self.data[self.pos..].starts_with(b"stream") {
                self.pos += 6;
                match (self.peek(), self.data.get(self.pos + 1)) {
                    (Some(b'\r'), Some(b'\n')) => self.pos += 2,
                    (Some(b'\r' | b'\n'), _) => self.pos += 1,
                    _ => {}
                }
                return Ok(Object::Stream(dict, self.pos));
            }
            self.pos = end;
            return Ok(Object::Dict(dict));
        }
        Ok(object)
    }
}

/// A name without its slash, with `#20` and the like decoded.
fn name(raw: &[u8]) -> String {
    let mut out = Vec::with_capacity(raw.len());
    let mut i = 0;
    while i < raw.len() {
        let code = (raw[i] == b'#')
            .then(|| Some((hex(*raw.get(i + 1)?)?, hex(*raw.get(i + 2)?)?)))
            .flatten();
        match code {
            Some((h, l)) => {
                out.push(h << 4 | l);
                i += 3;
            }
            None => {
                out.push(raw[i]);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn number_or_word(raw: &[u8]) -> Token<'_> {
    let digits = raw.strip_prefix(b"-").or(raw.strip_prefix(b"+"));
    let digits = digits.unwrap_or(raw);
    if !digits.iter().any(u8::is_ascii_digit)
        || !digits
            .iter()
            .all(|b| b.is_ascii_digit() || matches!(b, b'.' | b'-'))
    {
        return if digits == b"." || raw == b"-" {
            Token::Real
        } else {
            Token::Word(raw)
        };
    }
    std::str::from_utf8(raw)
        .ok()
        .and_then(|s| s.parse().ok())
        .map_or(Token::Real, Token::Int)
}

fn find(data: &[u8], what: &[u8], from: usize) -> Option<usize> {
    let first = *what.first()?;
    let mut pos = from;
    loop {
        pos += data.get(pos..)?.iter().position(|&b| b == first)?;
        if data[pos..].starts_with(what) {
            return Some(pos);
        }
        pos += 1;
    }
}

/// Where a stream ends if its length is wrong. Its own end can be damaged too, and
/// then the object ends.
fn search_end(data: &[u8], start: usize) -> Option<usize> {
    let mut from = start;
    loop {
        let at = find(data, b"end", from)?;
        let after = &data[at + 3..];
        if after.starts_with(b"stream") || after.starts_with(b"obj") {
            return Some(at);
        }
        from = at + 3;
    }
}

/// Where a stream of this length ends, if `endstream` comes after it.
fn stream_end(data: &[u8], start: usize, length: i64) -> Option<usize> {
    let end = start.checked_add(usize::try_from(length).ok()?)?;
    let after = data.get(end..)?;
    let spaces = after.iter().take_while(|&&b| is_space(b)).count();
    after[spaces..].starts_with(b"endstream").then_some(end)
}

// --- The file ------------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Entry {
    Free,
    /// Where the object is in the file.
    At(usize),
    /// The object stream that has it.
    In(u32),
}

/// A decoded object stream.
struct Members {
    data: Vec<u8>,
    offsets: HashMap<u32, usize>,
}

pub(crate) struct PdfFile<'a> {
    data: &'a [u8],
    limits: Limits,
    deadline: Option<Instant>,
    entries: BTreeMap<u32, Entry>,
    pub trailer: Dict,
    /// How many times the file has been saved, as far as its cross-reference
    /// tables tell. `None` if they could not be read.
    pub versions: Option<u64>,
    /// True if objects had to be searched for.
    pub repaired: bool,
    decompressed: u64,
    cache: HashMap<u32, Rc<Members>>,
    cached_bytes: usize,
    /// Object streams that are being decoded, which must not need themselves.
    open: HashSet<u32>,
}

impl<'a> PdfFile<'a> {
    pub fn open(data: &'a [u8], limits: &Limits) -> Result<Self> {
        let mut file = PdfFile {
            data,
            limits: *limits,
            deadline: Instant::now().checked_add(Duration::from_secs(limits.max_pdf_seconds)),
            entries: BTreeMap::new(),
            trailer: Dict::new(),
            versions: None,
            repaired: false,
            decompressed: 0,
            cache: HashMap::new(),
            cached_bytes: 0,
            open: HashSet::new(),
        };
        match file.read_tables() {
            Ok(()) => file.check_offsets()?,
            Err(e @ (PdfError::Time(_) | PdfError::TooManyObjects(_))) => return Err(e),
            Err(_) => file.rebuild()?,
        }
        // An encrypted file is not read, so it does not matter what is in it.
        if !file.is_encrypted() && !file.has_pages() && !file.repaired {
            file.rebuild()?;
        }
        Ok(file)
    }

    pub fn is_encrypted(&self) -> bool {
        self.trailer
            .get("Encrypt")
            .is_some_and(|e| *e != Object::Null)
    }

    fn has_pages(&mut self) -> bool {
        self.catalog()
            .is_ok_and(|c| matches!(self.get(&c, "Pages"), Ok(Object::Dict(_))))
    }

    /// The root of the document.
    pub fn catalog(&mut self) -> Result<Dict> {
        let trailer = std::mem::take(&mut self.trailer);
        let root = self.get(&trailer, "Root");
        self.trailer = trailer;
        match root? {
            Object::Dict(d) => Ok(d),
            _ => Err(PdfError::Damaged),
        }
    }

    pub fn check_time(&self) -> Result<()> {
        if self.deadline.is_some_and(|d| Instant::now() >= d) {
            return Err(PdfError::Time(self.limits.max_pdf_seconds));
        }
        Ok(())
    }

    /// The numbers of all objects, with those of one object stream together.
    pub fn numbers(&self) -> Vec<u32> {
        let mut numbers: Vec<(Entry, u32)> = self
            .entries
            .iter()
            .filter(|(_, e)| **e != Entry::Free)
            .map(|(n, e)| (*e, *n))
            .collect();
        numbers.sort_unstable();
        numbers.into_iter().map(|(_, n)| n).collect()
    }

    /// Reads an object. One that the file does not have is null, as the format says.
    pub fn load(&mut self, number: u32) -> Result<Object> {
        self.check_time()?;
        match self.entries.get(&number) {
            None | Some(Entry::Free) => Ok(Object::Null),
            Some(&Entry::At(offset)) => {
                let mut lexer = Lexer::new(self.data, offset);
                if lexer.object_start() != Some(number) {
                    return Err(PdfError::Damaged);
                }
                lexer.indirect()
            }
            Some(&Entry::In(stream)) => {
                let members = self.members(stream)?;
                let offset = *members.offsets.get(&number).ok_or(PdfError::Damaged)?;
                Lexer::new(&members.data, offset).object()
            }
        }
    }

    /// Follows a reference to the object that it leads to.
    pub fn resolve(&mut self, object: &Object) -> Result<Object> {
        let mut object = object.clone();
        for _ in 0..8 {
            match object {
                Object::Ref(number) => object = self.load(number)?,
                other => return Ok(other),
            }
        }
        Err(PdfError::Damaged)
    }

    /// The value of a key, or null.
    pub fn get(&mut self, dict: &Dict, key: &str) -> Result<Object> {
        match dict.get(key) {
            Some(value) => self.resolve(value),
            None => Ok(Object::Null),
        }
    }

    /// The decoded data of a stream.
    pub fn decode(&mut self, dict: &Dict, start: usize) -> Result<Vec<u8>> {
        let raw = self.raw(dict, start)?;
        let list = |object: Object| match object {
            Object::Array(items) => items,
            Object::Null => vec![],
            one => vec![one],
        };
        let filters = list(self.get(dict, "Filter")?);
        let parameters = list(self.get(dict, "DecodeParms")?);
        let mut data = std::borrow::Cow::Borrowed(raw);
        for (i, filter) in filters.iter().enumerate() {
            let filter = self.resolve(filter)?;
            let filter = filter.name().ok_or(PdfError::Damaged)?;
            data = self.unfilter(filter, &data)?.into();
            if let Some(Object::Dict(p)) = parameters.get(i).map(|p| self.resolve(p)).transpose()? {
                data = self.unpredict(&p, data.into_owned())?.into();
            }
        }
        if filters.is_empty() {
            self.check_size(data.len())?;
        }
        Ok(data.into_owned())
    }

    /// The data of a stream as it is in the file. A wrong length is usual, so what
    /// comes after the data is checked.
    fn raw(&mut self, dict: &Dict, start: usize) -> Result<&'a [u8]> {
        self.check_time()?;
        let length = match dict.get("Length") {
            Some(Object::Int(n)) => Some(*n),
            // A number of its own, which is never in an object stream that has this length.
            Some(Object::Ref(n)) if matches!(self.entries.get(n), Some(Entry::At(_))) => {
                self.load(*n).ok().and_then(|o| o.int())
            }
            _ => None,
        };
        let data = self.data;
        if let Some(end) = length.and_then(|n| stream_end(data, start, n)) {
            return Ok(&data[start..end]);
        }
        let mut end = search_end(data, start).ok_or(PdfError::Damaged)?;
        if end > start && data[end - 1] == b'\n' {
            end -= 1;
        }
        if end > start && data[end - 1] == b'\r' {
            end -= 1;
        }
        Ok(&data[start..end])
    }

    /// Counts decoded bytes against both limits.
    fn check_size(&mut self, bytes: usize) -> Result<()> {
        self.decompressed += bytes as u64;
        let Limits {
            max_pdf_total_bytes: total,
            max_pdf_stream_bytes: one,
            ..
        } = self.limits;
        if self.decompressed > total {
            return Err(PdfError::TooManyBytes(total));
        }
        if bytes as u64 > one {
            return Err(PdfError::TooLargeStream(one));
        }
        Ok(())
    }

    fn unfilter(&mut self, filter: &str, data: &[u8]) -> Result<Vec<u8>> {
        let max = self.limits.max_pdf_stream_bytes;
        let out = match filter {
            "FlateDecode" | "Fl" => {
                // The checksum at the end is often wrong or missing, so the data is read
                // without its two first bytes, which tell that there is a checksum.
                let body = match data {
                    [a, b, rest @ ..]
                        if a & 15 == 8 && (u16::from(*a) << 8 | u16::from(*b)) % 31 == 0 =>
                    {
                        rest
                    }
                    _ => data,
                };
                let mut out = Vec::new();
                flate2::read::DeflateDecoder::new(body)
                    .take(max + 1)
                    .read_to_end(&mut out)
                    .map_err(|_| PdfError::Damaged)?;
                out
            }
            "ASCIIHexDecode" | "AHx" => {
                let digits: Vec<u8> = data
                    .iter()
                    .take_while(|&&b| b != b'>')
                    .filter(|&&b| !is_space(b))
                    .map(|&b| hex(b).ok_or(PdfError::Damaged))
                    .collect::<Result<_>>()?;
                digits
                    .chunks(2)
                    .map(|d| d[0] << 4 | d.get(1).unwrap_or(&0))
                    .collect()
            }
            "ASCII85Decode" | "A85" => ascii85(data, max)?,
            _ => return Err(PdfError::Filter),
        };
        self.check_size(out.len())?;
        Ok(out)
    }

    /// Undoes a PNG predictor, which cross-reference streams use.
    fn unpredict(&mut self, parameters: &Dict, data: Vec<u8>) -> Result<Vec<u8>> {
        let mut number = |key: &str, default: i64| -> Result<i64> {
            Ok(self.get(parameters, key)?.int().unwrap_or(default))
        };
        let predictor = number("Predictor", 1)?;
        if predictor <= 1 {
            return Ok(data);
        }
        if predictor < 10 {
            return Err(PdfError::Filter);
        }
        let (colors, bits) = (number("Colors", 1)?, number("BitsPerComponent", 8)?);
        let columns = number("Columns", 1)?;
        if !(1..=32).contains(&colors)
            || !(1..=16).contains(&bits)
            || !(1..=1 << 24).contains(&columns)
        {
            return Err(PdfError::Damaged);
        }
        let pixel = ((colors * bits + 7) / 8) as usize;
        let row = ((colors * bits * columns + 7) / 8) as usize;
        let mut out: Vec<u8> = Vec::with_capacity(data.len());
        for line in data.chunks(row + 1) {
            let (kind, line) = (line[0], &line[1..]);
            let start = out.len();
            for (i, &b) in line.iter().enumerate() {
                let left = if i >= pixel {
                    out[start + i - pixel]
                } else {
                    0
                };
                let above = |back: usize| {
                    (start + i)
                        .checked_sub(row + back)
                        .filter(|_| i >= back)
                        .map_or(0, |at| out[at])
                };
                let (up, corner) = (above(0), above(pixel));
                let guess = match kind {
                    0 => 0,
                    1 => left,
                    2 => up,
                    3 => ((u16::from(left) + u16::from(up)) / 2) as u8,
                    4 => {
                        let p = i16::from(left) + i16::from(up) - i16::from(corner);
                        let far = |b: u8| (p - i16::from(b)).abs();
                        if far(left) <= far(up) && far(left) <= far(corner) {
                            left
                        } else if far(up) <= far(corner) {
                            up
                        } else {
                            corner
                        }
                    }
                    _ => return Err(PdfError::Damaged),
                };
                out.push(b.wrapping_add(guess));
            }
        }
        Ok(out)
    }

    fn members(&mut self, stream: u32) -> Result<Rc<Members>> {
        if let Some(found) = self.cache.get(&stream) {
            return Ok(found.clone());
        }
        // An object stream is never in another one.
        let Some(&Entry::At(offset)) = self.entries.get(&stream) else {
            return Err(PdfError::Damaged);
        };
        let mut lexer = Lexer::new(self.data, offset);
        if lexer.object_start() != Some(stream) {
            return Err(PdfError::Damaged);
        }
        let Object::Stream(dict, start) = lexer.indirect()? else {
            return Err(PdfError::Damaged);
        };
        if !self.open.insert(stream) {
            return Err(PdfError::Damaged);
        }
        let data = self.decode(&dict, start);
        self.open.remove(&stream);
        let data = data?;
        let number = |key: &str| {
            let n = dict.get(key).and_then(Object::int);
            n.and_then(|n| usize::try_from(n).ok())
                .ok_or(PdfError::Damaged)
        };
        let (count, first) = (number("N")?, number("First")?);
        self.check_count(count)?;
        let mut offsets = HashMap::new();
        let mut lexer = Lexer::new(&data, 0);
        for _ in 0..count {
            let (Some(Token::Int(n)), Some(Token::Int(at))) = (lexer.token()?, lexer.token()?)
            else {
                return Err(PdfError::Damaged);
            };
            if let (Ok(n), Ok(at)) = (u32::try_from(n), usize::try_from(at)) {
                offsets.insert(n, first.saturating_add(at));
            }
        }
        if self.cached_bytes + data.len() > CACHE_BYTES {
            self.cache.clear();
            self.cached_bytes = 0;
        }
        self.cached_bytes += data.len();
        let members = Rc::new(Members { data, offsets });
        self.cache.insert(stream, members.clone());
        Ok(members)
    }

    // --- Cross-reference data ------------------------------------------------------------

    fn read_tables(&mut self) -> Result<()> {
        let tail = self.data.len().saturating_sub(2048);
        let start = self.data[tail..]
            .windows(9)
            .rposition(|w| w == b"startxref")
            .ok_or(PdfError::Damaged)?;
        let mut lexer = Lexer::new(self.data, tail + start + 9);
        let Some(Token::Int(offset)) = lexer.token()? else {
            return Err(PdfError::Damaged);
        };
        // A newer version that was cut short must not look like the older one.
        if find(self.data, b"obj", lexer.pos).is_some() {
            return Err(PdfError::Damaged);
        }
        let mut seen = HashSet::new();
        let mut next = Some(offset);
        while let Some(offset) = next {
            self.check_time()?;
            let offset = usize::try_from(offset).map_err(|_| PdfError::Damaged)?;
            if !seen.insert(offset) {
                return Err(PdfError::Damaged);
            }
            let (entries, trailer) = self.read_table(offset)?;
            // A table can have a stream beside it, with objects that the table says are free.
            if let Some(Object::Int(stream)) = trailer.get("XRefStm") {
                let stream = usize::try_from(*stream).map_err(|_| PdfError::Damaged)?;
                let (entries, _) = self.read_table(stream)?;
                self.add(entries)?;
            }
            self.add(entries)?;
            next = trailer.get("Prev").and_then(Object::int);
            if self.trailer.is_empty() {
                self.trailer = trailer;
            }
        }
        // A file that is made for fast viewing in the web has two tables from the start.
        let mut lexer = Lexer::new(self.data, 0);
        lexer.skip_space();
        let linearized = lexer.object_start().is_some()
            && lexer
                .object()
                .is_ok_and(|o| o.dict().is_some_and(|d| d.contains_key("Linearized")));
        let sections = seen.len() as u64;
        self.versions = Some(if linearized && sections > 1 {
            sections - 1
        } else {
            sections
        });
        Ok(())
    }

    /// The newest table is read first, so an entry that is there already stays.
    fn add(&mut self, entries: Vec<(u32, Entry)>) -> Result<()> {
        for (number, entry) in entries {
            self.entries.entry(number).or_insert(entry);
        }
        self.check_count(self.entries.len())
    }

    fn check_count(&self, objects: usize) -> Result<()> {
        let max = self.limits.max_pdf_objects;
        if objects > max {
            return Err(PdfError::TooManyObjects(max));
        }
        Ok(())
    }

    /// Reads one table or stream: its entries and its trailer.
    fn read_table(&mut self, offset: usize) -> Result<(Vec<(u32, Entry)>, Dict)> {
        let mut entries = Vec::new();
        let mut lexer = Lexer::new(self.data, offset);
        if lexer.token()? != Some(Token::Word(b"xref")) {
            return self.read_xref_stream(offset);
        }
        loop {
            let first = match lexer.token()? {
                Some(Token::Int(n)) => n,
                Some(Token::Word(b"trailer")) => break,
                _ => return Err(PdfError::Damaged),
            };
            let Some(Token::Int(count)) = lexer.token()? else {
                return Err(PdfError::Damaged);
            };
            for i in 0..count {
                let (Some(Token::Int(at)), Some(Token::Int(_)), Some(Token::Word(kind))) =
                    (lexer.token()?, lexer.token()?, lexer.token()?)
                else {
                    return Err(PdfError::Damaged);
                };
                let number = first.checked_add(i).and_then(|n| u32::try_from(n).ok());
                let (Some(number), Ok(at)) = (number, usize::try_from(at)) else {
                    return Err(PdfError::Damaged);
                };
                let entry = match kind {
                    b"n" if at > 0 => Entry::At(at),
                    b"n" | b"f" => Entry::Free,
                    _ => return Err(PdfError::Damaged),
                };
                entries.push((number, entry));
                self.check_count(entries.len())?;
            }
        }
        match lexer.object()? {
            Object::Dict(trailer) => Ok((entries, trailer)),
            _ => Err(PdfError::Damaged),
        }
    }

    fn read_xref_stream(&mut self, offset: usize) -> Result<(Vec<(u32, Entry)>, Dict)> {
        let mut lexer = Lexer::new(self.data, offset);
        lexer.object_start().ok_or(PdfError::Damaged)?;
        let Object::Stream(dict, start) = lexer.indirect()? else {
            return Err(PdfError::Damaged);
        };
        if dict.get("Type").and_then(Object::name) != Some("XRef") {
            return Err(PdfError::Damaged);
        }
        let numbers = |key: &str| -> Option<Vec<usize>> {
            let Object::Array(items) = dict.get(key)? else {
                return None;
            };
            let numbers = items.iter().map(|o| usize::try_from(o.int()?).ok());
            numbers.collect()
        };
        let widths = numbers("W").filter(|w| w.len() >= 3 && w.iter().all(|&n| n <= 8));
        let widths = widths.ok_or(PdfError::Damaged)?;
        let row: usize = widths.iter().sum();
        if row == 0 {
            return Err(PdfError::Damaged);
        }
        let size = dict.get("Size").and_then(Object::int).unwrap_or(0);
        let index = numbers("Index").unwrap_or_else(|| vec![0, usize::try_from(size).unwrap_or(0)]);
        let data = self.decode(&dict, start)?;
        let mut entries = Vec::new();
        let mut rows = data.chunks_exact(row);
        for &[first, count] in index.as_chunks::<2>().0 {
            for i in 0..count {
                let Some(mut row) = rows.next() else {
                    return Ok((entries, dict));
                };
                let mut field = |i: usize, default: u64| {
                    let (now, rest) = row.split_at(widths[i]);
                    row = rest;
                    match now {
                        [] => default,
                        _ => now.iter().fold(0u64, |n, &b| n << 8 | u64::from(b)),
                    }
                };
                let (kind, value) = (field(0, 1), field(1, 0));
                let number = first.checked_add(i).and_then(|n| u32::try_from(n).ok());
                let number = number.ok_or(PdfError::Damaged)?;
                let entry = match (kind, usize::try_from(value), u32::try_from(value)) {
                    (1, Ok(at), _) if at > 0 => Entry::At(at),
                    (2, _, Ok(stream)) => Entry::In(stream),
                    _ => Entry::Free,
                };
                entries.push((number, entry));
                self.check_count(entries.len())?;
            }
        }
        Ok((entries, dict))
    }

    /// Searches for the objects that are not where the tables say.
    fn check_offsets(&mut self) -> Result<()> {
        let wrong: Vec<u32> = self
            .entries
            .iter()
            .filter(|(n, e)| match e {
                Entry::At(at) => Lexer::new(self.data, *at).object_start() != Some(**n),
                _ => false,
            })
            .map(|(n, _)| *n)
            .collect();
        if wrong.is_empty() {
            return Ok(());
        }
        self.repaired = true;
        let found = self.search()?.0;
        for number in wrong {
            // An object that is not in the file at all is the same as a free one.
            let entry = found.get(&number).map_or(Entry::Free, |&at| Entry::At(at));
            self.entries.insert(number, entry);
        }
        self.check_time()
    }

    /// Finds the objects and the trailers from the whole file. The last object
    /// with a number is the newest.
    fn search(&self) -> Result<(BTreeMap<u32, usize>, Vec<usize>)> {
        let mut objects = BTreeMap::new();
        let mut trailers = Vec::new();
        let mut pos = 0;
        let mut line_start = true;
        while pos < self.data.len() {
            let b = self.data[pos];
            if line_start && b.is_ascii_digit() {
                let mut lexer = Lexer::new(self.data, pos);
                if let Some(number) = lexer.object_start() {
                    self.check_time()?;
                    objects.insert(number, pos);
                    self.check_count(objects.len())?;
                    pos = lexer.pos;
                    // What is in a stream is not an object of the file.
                    if let Ok(Object::Stream(dict, start)) = lexer.indirect() {
                        let length = dict.get("Length").and_then(Object::int);
                        pos = length
                            .and_then(|n| stream_end(self.data, start, n))
                            .or_else(|| search_end(self.data, start))
                            .unwrap_or(pos);
                    }
                    continue;
                }
            } else if line_start && self.data[pos..].starts_with(b"trailer") {
                trailers.push(pos + 7);
            }
            line_start = !is_regular(b);
            pos += 1;
        }
        Ok((objects, trailers))
    }

    /// Makes the table again from the objects that are found in the file.
    fn rebuild(&mut self) -> Result<()> {
        self.repaired = true;
        self.versions = None;
        self.cache.clear();
        self.cached_bytes = 0;
        let (objects, trailers) = self.search()?;
        self.entries = objects.iter().map(|(n, at)| (*n, Entry::At(*at))).collect();
        let mut trailer = Dict::new();
        for at in trailers {
            if let Ok(Object::Dict(newer)) = Lexer::new(self.data, at).object() {
                trailer.extend(newer);
            }
        }
        let mut catalog = None;
        let mut streams = Vec::new();
        for (&number, &at) in &objects {
            self.check_time()?;
            let mut lexer = Lexer::new(self.data, at);
            lexer.object_start();
            let Ok(object) = lexer.indirect() else {
                continue;
            };
            let Some(dict) = object.dict() else {
                continue;
            };
            match dict.get("Type").and_then(Object::name) {
                Some("XRef") => trailer.extend(dict.clone()),
                Some("ObjStm") => streams.push((at, number)),
                Some("Catalog") => catalog = Some(number),
                _ => {}
            }
        }
        // The last stream has the newest objects.
        streams.sort_unstable();
        let mut inside = BTreeMap::new();
        for (_, stream) in streams {
            match self.members(stream) {
                Ok(members) => inside.extend(members.offsets.keys().map(|n| (*n, stream))),
                Err(e) if e.is_final() => return Err(e),
                // Its objects are missing, and the inspection tells that the file is damaged.
                Err(_) => {}
            }
        }
        self.add(inside.into_iter().map(|(n, s)| (n, Entry::In(s))).collect())?;
        self.trailer = trailer;
        if self.is_encrypted() || self.has_pages() {
            return Ok(());
        }
        if catalog.is_none() {
            for number in self.numbers() {
                if let Ok(Object::Dict(d)) = self.load(number)
                    && d.get("Type").and_then(Object::name) == Some("Catalog")
                {
                    catalog = Some(number);
                }
            }
        }
        let catalog = catalog.ok_or(PdfError::Damaged)?;
        self.trailer.insert("Root".into(), Object::Ref(catalog));
        Ok(())
    }
}

/// Stops right after `max` bytes.
fn ascii85(data: &[u8], max: u64) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    let mut group = Vec::with_capacity(5);
    let push = |out: &mut Vec<u8>, group: &[u8]| -> Result<()> {
        let value = (0..5).try_fold(0u32, |v, i| {
            let digit = group.get(i).copied().unwrap_or(84);
            v.checked_mul(85)?.checked_add(u32::from(digit))
        });
        let bytes = value.ok_or(PdfError::Damaged)?.to_be_bytes();
        out.extend(&bytes[..group.len() - 1]);
        Ok(())
    };
    for &b in data.strip_prefix(b"<~").unwrap_or(data) {
        match b {
            _ if out.len() as u64 > max => return Ok(out),
            b'~' => break,
            b'z' if group.is_empty() => push(&mut out, &[0; 5])?,
            b'!'..=b'u' => {
                group.push(b - b'!');
                if group.len() == 5 {
                    push(&mut out, &group)?;
                    group.clear();
                }
            }
            _ if is_space(b) => {}
            _ => return Err(PdfError::Damaged),
        }
    }
    match group.len() {
        0 => {}
        1 => return Err(PdfError::Damaged),
        _ => push(&mut out, &group)?,
    }
    Ok(out)
}

/// The text of a string: UTF-16 or UTF-8 with its mark, or the encoding of PDF.
pub(crate) fn text(bytes: &[u8]) -> String {
    let wide = |bytes: &[u8], read: fn([u8; 2]) -> u16| {
        let units: Vec<u16> = bytes.as_chunks::<2>().0.iter().map(|&c| read(c)).collect();
        String::from_utf16_lossy(&units)
    };
    match bytes {
        [0xFE, 0xFF, rest @ ..] => wide(rest, u16::from_be_bytes),
        [0xFF, 0xFE, rest @ ..] => wide(rest, u16::from_le_bytes),
        [0xEF, 0xBB, 0xBF, rest @ ..] => String::from_utf8_lossy(rest).into_owned(),
        _ => bytes.iter().map(|&b| pdf_char(b)).collect(),
    }
}

/// PDFDocEncoding: Latin-1, except for these.
fn pdf_char(b: u8) -> char {
    const LOW: [char; 8] = ['˘', 'ˇ', 'ˆ', '˙', '˝', '˛', '˚', '˜'];
    const HIGH: [char; 33] = [
        '•', '†', '‡', '…', '—', '–', 'ƒ', '⁄', '‹', '›', '−', '‰', '„', '“', '”', '‘', '’', '‚',
        '™', 'ﬁ', 'ﬂ', 'Ł', 'Œ', 'Š', 'Ÿ', 'Ž', 'ı', 'ł', 'œ', 'š', 'ž', '\u{FFFD}', '€',
    ];
    match b {
        0x18..=0x1F => LOW[usize::from(b - 0x18)],
        0x80..=0xA0 => HIGH[usize::from(b - 0x80)],
        _ => char::from(b),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn object(source: &str) -> Result<Object> {
        Lexer::new(source.as_bytes(), 0).object()
    }

    #[test]
    fn objects_are_read() {
        let dict = object("<</A#20B(a\\(b\\)\\101\\n(c))/C[1 -2 .5 true null 7 0 R/N]/D<4 1 7>>>");
        let Ok(Object::Dict(dict)) = dict else {
            panic!("{dict:?}");
        };
        assert_eq!(dict["A B"], Object::Str(b"a(b)A\n(c)".to_vec()));
        assert_eq!(dict["D"], Object::Str(b"Ap".to_vec()));
        let Object::Array(items) = &dict["C"] else {
            panic!("{dict:?}");
        };
        assert_eq!(items[..2], [Object::Int(1), Object::Int(-2)]);
        assert_eq!(items[5..], [Object::Ref(7), Object::Name("N".into())]);
    }

    #[test]
    fn broken_objects_are_errors() {
        let deep = "[".repeat(100_000);
        for source in ["", "<</A", "(a", "<4x>", "[1 2", ">>", "<<1 2>>", &deep] {
            assert_eq!(object(source), Err(PdfError::Damaged), "{source:.20}");
        }
    }

    #[test]
    fn strings_have_their_encodings() {
        assert_eq!(text(b"\xFE\xFF\0A\x20\x14"), "A\u{2014}");
        assert_eq!(text(b"\xEF\xBB\xBF\xC3\xA4"), "\u{e4}");
        assert_eq!(text(b"\xE4\x84\xA0"), "\u{e4}\u{2014}\u{20ac}");
    }

    #[test]
    fn ascii85_is_decoded() {
        assert_eq!(
            ascii85(b"87cUR D]i,\"Ebo7~>", 99),
            Ok(b"Hello World".to_vec())
        );
        assert_eq!(ascii85(b"z!!", 99), Ok(vec![0; 5]));
        assert_eq!(ascii85(b"uuuuu", 99), Err(PdfError::Damaged));
        assert!(ascii85(&[b'z'; 1000], 10).is_ok_and(|out| out.len() < 20));
    }
}
