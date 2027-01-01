//! PDF inspector.
//!
//! Every object of the newest version of the file is read once and recognised by
//! its keys, so also what no page uses any more is found. The pages are then
//! looked at for text. Scripts, actions, links and attached files are only
//! counted and named; nothing is run, opened or followed, and the strings of a
//! page are not read for anything else than whether there are any.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::ops::ControlFlow;
use std::rc::Rc;

use crate::inspect::{Collector, Outcome, Tally, item};
use crate::pdf_file::{Dict, Lexer, Object, PdfError, PdfFile, Token, text};
use crate::report::{CheckId, Format, Item};
use crate::rules::{self, Rule};
use crate::text::looks_like_file_path;
use crate::xml::{self, XmlEvent};

const LABEL: &str = "PDF document";

/// The annotations that people write or draw.
const COMMENTS: &[&str] = &[
    "Text",
    "FreeText",
    "Line",
    "Square",
    "Circle",
    "Polygon",
    "PolyLine",
    "Highlight",
    "Underline",
    "Squiggly",
    "StrikeOut",
    "Stamp",
    "Caret",
    "Ink",
    "FileAttachment",
    "Redact",
];
const MEDIA: &[&str] = &["RichMedia", "3D", "Screen", "Movie", "Sound"];
/// The keys of the document information that the format names.
const INFO: &[&str] = &[
    "Title",
    "Author",
    "Subject",
    "Keywords",
    "Creator",
    "Producer",
    "CreationDate",
    "ModDate",
    "Trapped",
];
/// Deepest nesting of pictures that are made of other pictures.
const MAX_FORMS: usize = 16;

pub(crate) fn inspect(data: &[u8], c: &mut Collector) -> Outcome {
    let mut file = match PdfFile::open(data, &c.limits) {
        Ok(f) => f,
        Err(e) => {
            return Outcome::Failed {
                label: LABEL.into(),
                reason: format!("Inspection stopped: {e}."),
            };
        }
    };
    if file.is_encrypted() {
        return Outcome::Encrypted {
            label: LABEL.into(),
            reason: "The PDF is encrypted, so nothing was inspected. This is also so if it opens without a password but, for example, printing it is restricted.".into(),
        };
    }
    let catalog = match file.catalog() {
        Ok(d) => d,
        Err(e) => {
            return Outcome::Failed {
                label: LABEL.into(),
                reason: format!("Inspection stopped: {e}."),
            };
        }
    };
    if file.repaired {
        c.note(
            CheckId::Archive,
            "The PDF is damaged: its objects were not where its tables say, and they were searched for.".into(),
        );
    }

    let mut found = Found::default();
    let result = found.everything(&mut file, c, &catalog);
    found.report(c);
    match file.versions {
        Some(n) => c.counted(&rules::PDF_VERSIONS, n.saturating_sub(1), vec![], vec![]),
        None => c.note(
            CheckId::TrackedChanges,
            "Earlier versions could not be looked for, because the PDF is damaged.".into(),
        ),
    }
    if let Err(e) = result {
        for check in CheckId::ALL {
            c.note(check, format!("The inspection was not finished: {e}."));
        }
    }
    Outcome::Inspected {
        format: Format::Pdf,
        label: LABEL.into(),
    }
}

/// Instances of one rule.
#[derive(Default)]
struct Hits {
    count: u64,
    items: Vec<Item>,
    places: BTreeSet<String>,
}

impl Hits {
    fn add(&mut self, c: &Collector, place: &str, item: Option<Item>) {
        self.count += 1;
        // One more than is shown, so that the list is marked as cut.
        if self.items.len() <= c.limits.max_items_per_finding {
            self.items.extend(item);
        }
        if self.places.len() <= c.limits.max_items_per_finding {
            self.places.insert(place.to_owned());
        }
    }

    fn report(self, c: &mut Collector, rule: &Rule) {
        c.counted(
            rule,
            self.count,
            self.items,
            self.places.into_iter().collect(),
        );
    }
}

#[derive(Default)]
struct Found {
    comment_authors: Tally,
    comments: Hits,
    signatures: Hits,
    other_metadata: Hits,
    application_data: Hits,
    links: Hits,
    paths: Hits,
    external: Hits,
    attachments: Hits,
    media: Hits,
    scripts: Hits,
    automatic: Hits,
    fields: Hits,
    hidden: Hits,
    thumbnails: Hits,
    unreadable: u64,
}

/// What kind of text a page shows.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Shown {
    visible: bool,
    invisible: bool,
}

impl Found {
    fn everything(
        &mut self,
        file: &mut PdfFile<'_>,
        c: &mut Collector,
        catalog: &Dict,
    ) -> Result<(), PdfError> {
        information(file, c)?;
        let main_metadata = match catalog.get("Metadata") {
            Some(Object::Ref(n)) => Some(*n),
            _ => None,
        };
        for number in file.numbers() {
            match file.load(number) {
                Ok(object) => {
                    let place = format!("{number} 0 obj");
                    if Some(number) == main_metadata {
                        self.skip_unless_final(xmp(file, c, &object))?;
                    } else {
                        let visited = self.visit(file, c, &object, &place);
                        self.skip_unless_final(visited)?;
                    }
                }
                Err(e) => self.skip_unless_final(Err(e))?,
            }
        }
        if self.unreadable > 0 {
            let note = format!(
                "The PDF is damaged: {} of its objects could not be read.",
                self.unreadable
            );
            for check in CheckId::ALL {
                c.note(check, note.clone());
            }
        }
        if let Object::Dict(action) = file.get(catalog, "OpenAction")?
            && action.get("S").and_then(Object::name) != Some("GoTo")
        {
            self.automatic.add(c, "OpenAction", None);
        }
        self.form(file, c, catalog)?;
        layers(file, c, catalog)?;
        pages(file, c, catalog)
    }

    /// Counts an object that cannot be read, and goes on unless nothing can be.
    fn skip_unless_final(&mut self, result: Result<(), PdfError>) -> Result<(), PdfError> {
        match result {
            Err(e) if e.is_final() => Err(e),
            Err(_) => {
                self.unreadable += 1;
                Ok(())
            }
            Ok(()) => Ok(()),
        }
    }

    fn visit(
        &mut self,
        file: &mut PdfFile<'_>,
        c: &Collector,
        object: &Object,
        place: &str,
    ) -> Result<(), PdfError> {
        if let Object::Array(items) = object {
            for o in items {
                self.visit(file, c, o, place)?;
            }
        }
        let Some(dict) = object.dict() else {
            return Ok(());
        };
        self.dictionary(file, c, dict, place)?;
        if let Object::Stream(..) = object {
            if dict.get("Type").and_then(Object::name) == Some("Metadata") {
                self.other_metadata.add(c, place, None);
            }
            // The data of a stream can be in another file.
            if dict.contains_key("F") {
                self.file(file, c, dict, "External data", place)?;
            }
        }
        for value in dict.values() {
            self.visit(file, c, value, place)?;
        }
        Ok(())
    }

    fn dictionary(
        &mut self,
        file: &mut PdfFile<'_>,
        c: &Collector,
        dict: &Dict,
        place: &str,
    ) -> Result<(), PdfError> {
        let name = |key: &str| dict.get(key).and_then(Object::name);

        match name("S") {
            Some("URI") => {
                let target = string(file, dict, "URI")?;
                let link = item("Hyperlink", target);
                if looks_like_file_path(&link.value) {
                    self.paths.add(c, place, Some(link.clone()));
                }
                self.links.add(c, place, Some(link));
            }
            Some("JavaScript") => self.scripts.add(c, place, None),
            Some("Launch") => self.file(file, c, dict, "Action that opens a file", place)?,
            Some("GoToR") => self.file(file, c, dict, "Link to another file", place)?,
            Some("SubmitForm") => {
                self.file(file, c, dict, "Address where the form is sent", place)?;
            }
            Some("ImportData") => self.file(file, c, dict, "File of form data", place)?,
            _ => {}
        }
        if let Object::Dict(actions) = file.get(dict, "AA")? {
            for _ in actions.keys() {
                self.automatic.add(c, place, None);
            }
        }

        if let Object::Dict(files) = file.get(dict, "EF")? {
            let size = match files.values().next().map(|f| file.resolve(f)).transpose()? {
                Some(Object::Stream(d, _)) => match file.get(&d, "Params")? {
                    Object::Dict(p) => p.get("Size").and_then(Object::int),
                    _ => None,
                },
                _ => None,
            };
            let size = size.and_then(|n| u64::try_from(n).ok());
            let size = size.map_or("attached file".to_owned(), crate::ooxml::size_text);
            let name = named(file_name(file, &Object::Dict(dict.clone()))?);
            self.attachments.add(c, place, Some(item(name, size)));
        }

        if let (Some(kind), true) = (name("Subtype"), dict.contains_key("Rect")) {
            if COMMENTS.contains(&kind) {
                self.comment_authors.add(&string(file, dict, "T")?);
                self.comments.add(c, place, None);
            }
            if MEDIA.contains(&kind) {
                self.media.add(c, place, None);
            }
            // Hidden, or not shown on a screen.
            if kind != "Popup" && flags(dict, "F") & 0b10_0010 != 0 {
                self.hidden.add(c, place, None);
            }
        }

        if matches!(name("Type"), Some("Sig" | "DocTimeStamp")) || dict.contains_key("ByteRange") {
            let mut about = Vec::new();
            for key in ["Reason", "Location", "ContactInfo", "M"] {
                about.push(string(file, dict, key)?);
            }
            about.retain(|s| !s.is_empty());
            let signer = named(string(file, dict, "Name")?);
            let about = if about.is_empty() {
                "signature".to_owned()
            } else {
                about.join(", ")
            };
            self.signatures.add(c, place, Some(item(signer, about)));
        } else if name("FT").is_some_and(|t| t != "Sig")
            || dict.contains_key("T")
                && (name("Subtype") == Some("Widget") || dict.contains_key("V"))
        {
            self.field(file, c, dict, place)?;
        }

        if let Object::Dict(data) = file.get(dict, "PieceInfo")? {
            for application in data.keys() {
                self.application_data
                    .add(c, place, Some(item(application, "application data")));
            }
        }
        if name("Type") == Some("Page") && dict.contains_key("Thumb") {
            self.thumbnails.add(c, place, None);
        }
        Ok(())
    }

    /// A reference to another file, by the key `F`.
    fn file(
        &mut self,
        file: &mut PdfFile<'_>,
        c: &Collector,
        dict: &Dict,
        label: &str,
        place: &str,
    ) -> Result<(), PdfError> {
        let target = file.get(dict, "F")?;
        let mut target = file_name(file, &target)?;
        if target.is_empty()
            && let Object::Dict(windows) = file.get(dict, "Win")?
        {
            target = string(file, &windows, "F")?;
        }
        let link = item(label, named(target));
        if looks_like_file_path(&link.value) {
            self.paths.add(c, place, Some(link.clone()));
        }
        self.external.add(c, place, Some(link));
        Ok(())
    }

    /// A field of a form that has been filled in.
    fn field(
        &mut self,
        file: &mut PdfFile<'_>,
        c: &Collector,
        dict: &Dict,
        place: &str,
    ) -> Result<(), PdfError> {
        const PASSWORD: i64 = 1 << 13;
        let value = match file.get(dict, "V")? {
            Object::Str(s) => text(&s),
            Object::Name(n) if n != "Off" => n,
            Object::Array(items) => {
                let texts = items.iter().map(|o| match o {
                    Object::Str(s) => text(s),
                    _ => String::new(),
                });
                texts.collect::<Vec<_>>().join(", ")
            }
            Object::Stream(..) => "long text".to_owned(),
            _ => String::new(),
        };
        if value.trim().is_empty() {
            return Ok(());
        }
        let value = if flags(dict, "Ff") & PASSWORD != 0 {
            "password, not shown here".to_owned()
        } else {
            value
        };
        let name = named(string(file, dict, "T")?);
        self.fields.add(c, place, Some(item(name, value)));
        Ok(())
    }

    /// The only thing about a form that the objects do not tell.
    fn form(
        &self,
        file: &mut PdfFile<'_>,
        c: &mut Collector,
        catalog: &Dict,
    ) -> Result<(), PdfError> {
        if let Object::Dict(form) = file.get(catalog, "AcroForm")?
            && form.contains_key("XFA")
        {
            c.note(
                CheckId::HiddenContent,
                "The PDF has an XFA form, which is not supported. What is filled in it is not read."
                    .into(),
            );
        }
        Ok(())
    }

    fn report(self, c: &mut Collector) {
        let mut comments = self.comments;
        comments.items = self.comment_authors.items("comment", "comments");
        for (rule, hits) in [
            (&rules::PDF_SIGNATURES, self.signatures),
            (&rules::PDF_OTHER_METADATA, self.other_metadata),
            (&rules::PDF_APPLICATION_DATA, self.application_data),
            (&rules::PDF_COMMENTS, comments),
            (&rules::PDF_HYPERLINKS, self.links),
            (&rules::PDF_EXTERNAL, self.external),
            (&rules::PDF_FILE_PATHS, self.paths),
            (&rules::PDF_ATTACHMENTS, self.attachments),
            (&rules::PDF_MEDIA, self.media),
            (&rules::PDF_JAVASCRIPT, self.scripts),
            (&rules::PDF_AUTOMATIC_ACTIONS, self.automatic),
            (&rules::PDF_FORM_FIELDS, self.fields),
            (&rules::PDF_HIDDEN_ANNOTATIONS, self.hidden),
            (&rules::PDF_THUMBNAILS, self.thumbnails),
        ] {
            hits.report(c, rule);
        }
    }
}

fn flags(dict: &Dict, key: &str) -> i64 {
    dict.get(key).and_then(Object::int).unwrap_or(0)
}

/// The text of a key, or an empty one.
fn string(file: &mut PdfFile<'_>, dict: &Dict, key: &str) -> Result<String, PdfError> {
    Ok(match file.get(dict, key)? {
        Object::Str(s) => text(&s),
        Object::Name(n) => n,
        _ => String::new(),
    })
}

fn named(name: String) -> String {
    if name.trim().is_empty() {
        "(no name)".into()
    } else {
        name
    }
}

/// The name in a file specification, which is a string or a dictionary.
fn file_name(file: &mut PdfFile<'_>, object: &Object) -> Result<String, PdfError> {
    Ok(match object {
        Object::Str(s) => text(s),
        Object::Dict(d) => {
            for key in ["UF", "F", "Unix", "Mac", "DOS"] {
                let name = string(file, d, key)?;
                if !name.is_empty() {
                    return Ok(name);
                }
            }
            String::new()
        }
        _ => String::new(),
    })
}

/// The document information: who, when, and with what.
fn information(file: &mut PdfFile<'_>, c: &mut Collector) -> Result<(), PdfError> {
    const PLACE: &str = "Info";
    let trailer = file.trailer.clone();
    let info = match file.get(&trailer, "Info") {
        Ok(Object::Dict(d)) => d,
        Ok(_) => return Ok(()),
        Err(e) if e.is_final() => return Err(e),
        // It is one of the objects, and there it is told that it cannot be read.
        Err(_) => return Ok(()),
    };
    c.value(&rules::PDF_AUTHOR, &string(file, &info, "Author")?, PLACE);
    for (rule, keys) in [
        (
            &rules::PDF_DATES,
            &[("CreationDate", "Created"), ("ModDate", "Modified")][..],
        ),
        (
            &rules::PDF_DESCRIPTIVE,
            &[
                ("Title", "Title"),
                ("Subject", "Subject"),
                ("Keywords", "Keywords"),
            ],
        ),
        (
            &rules::PDF_APPLICATION,
            &[("Creator", "Application"), ("Producer", "PDF producer")],
        ),
    ] {
        let mut items = Vec::new();
        for (key, label) in keys {
            items.push(item(*label, string(file, &info, key)?));
        }
        c.listed(rule, items, vec![PLACE.into()]);
    }
    let mut custom = Vec::new();
    for key in info.keys().filter(|k| !INFO.contains(&k.as_str())) {
        custom.push(item(key, string(file, &info, key)?));
    }
    c.listed(&rules::PDF_CUSTOM, custom, vec![PLACE.into()]);
    Ok(())
}

const RDF: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#";
const DC: &str = "http://purl.org/dc/elements/1.1/";
const MM: &str = "http://ns.adobe.com/xap/1.0/mm/";
const XML: &str = "http://www.w3.org/XML/1998/namespace";

#[derive(Default)]
struct Xmp {
    creators: Vec<String>,
    properties: Vec<Item>,
    /// When, what and with what of each time that the document was saved.
    history: Vec<[String; 3]>,
}

impl Xmp {
    fn add(&mut self, ns: &str, name: &str, value: &str, in_history: bool, max: usize) {
        let value = value.trim();
        if value.is_empty() || ns.is_empty() || ns == RDF || ns == XML {
            return;
        }
        if in_history {
            let field = ["when", "action", "softwareAgent"]
                .iter()
                .position(|f| *f == name);
            if let (Some(event), Some(i)) = (self.history.last_mut(), field) {
                value.clone_into(&mut event[i]);
            }
        } else if ns == DC && name == "creator" {
            self.creators.push(value.to_owned());
        } else if self.properties.len() <= max {
            self.properties.push(item(name, value));
        }
    }
}

/// The XMP metadata of the whole document.
fn xmp(file: &mut PdfFile<'_>, c: &mut Collector, object: &Object) -> Result<(), PdfError> {
    const PLACE: &str = "XMP";
    let Object::Stream(dict, start) = object else {
        return Ok(());
    };
    let bytes = file.decode(dict, *start)?;
    let mut found = Xmp::default();
    let max = c.limits.max_items_per_finding;
    let result = xml::walk(&bytes, &c.limits, |stack, event| {
        let Some(inside) = stack.iter().position(|e| e.is(RDF, "Description")) else {
            return ControlFlow::Continue(());
        };
        let in_history = stack.iter().any(|e| e.is(MM, "History"));
        match event {
            XmlEvent::Start(e) => {
                if in_history && e.is(RDF, "li") {
                    found.history.push(Default::default());
                }
                for a in &e.attrs {
                    found.add(&a.ns, &a.local, &a.value, in_history, max);
                }
            }
            XmlEvent::Text(t) => {
                // The property is the closest element that is not a list of RDF.
                let property = stack[inside..].iter().rev().find(|e| e.name.ns != RDF);
                if let Some(e) = property {
                    found.add(&e.name.ns, &e.name.local, t, in_history, max);
                }
            }
            XmlEvent::End(_) => {}
        }
        ControlFlow::Continue(())
    });
    let Xmp {
        creators,
        properties,
        history,
    } = found;
    if let Err(e) = result {
        for check in [CheckId::People, CheckId::Properties] {
            c.note(check, format!("{PLACE}: {e}"));
        }
    }
    c.value(&rules::PDF_XMP_CREATOR, &creators.join(", "), PLACE);
    c.listed(&rules::PDF_XMP_PROPERTIES, properties, vec![PLACE.into()]);
    let count = history.len() as u64;
    let history = history.into_iter().take(max + 1).map(|[when, what, tool]| {
        let what: Vec<String> = [what, tool].into_iter().filter(|s| !s.is_empty()).collect();
        item(when, what.join(", "))
    });
    let history = history.collect();
    c.counted(&rules::PDF_XMP_HISTORY, count, history, vec![PLACE.into()]);
    Ok(())
}

/// Layers that are not shown when the document is opened.
fn layers(file: &mut PdfFile<'_>, c: &mut Collector, catalog: &Dict) -> Result<(), PdfError> {
    let Object::Dict(layers) = file.get(catalog, "OCProperties")? else {
        return Ok(());
    };
    let Object::Dict(shown) = file.get(&layers, "D")? else {
        return Ok(());
    };
    let mut references = |dict: &Dict, key: &str| -> Result<BTreeSet<u32>, PdfError> {
        let Object::Array(items) = file.get(dict, key)? else {
            return Ok(BTreeSet::new());
        };
        let numbers = items.iter().filter_map(|o| match o {
            Object::Ref(n) => Some(*n),
            _ => None,
        });
        Ok(numbers.collect())
    };
    let mut hidden = references(&shown, "OFF")?;
    if shown.get("BaseState").and_then(Object::name) == Some("OFF") {
        let on = references(&shown, "ON")?;
        hidden.extend(references(&layers, "OCGs")?.difference(&on));
    }
    let count = hidden.len() as u64;
    let mut names = Vec::new();
    for number in hidden.into_iter().take(c.limits.max_items_per_finding + 1) {
        if let Object::Dict(layer) = file.load(number)? {
            names.push(item(named(string(file, &layer, "Name")?), "hidden"));
        }
    }
    c.counted(&rules::PDF_HIDDEN_LAYERS, count, names, vec![]);
    Ok(())
}

/// Tells the pages that have no text, such as scanned ones, and those that have
/// text that is not seen.
fn pages(file: &mut PdfFile<'_>, c: &mut Collector, catalog: &Dict) -> Result<(), PdfError> {
    let mut waiting: Vec<(Object, Rc<Dict>)> = vec![(
        catalog.get("Pages").cloned().unwrap_or(Object::Null),
        Rc::default(),
    )];
    let mut seen = HashSet::new();
    let mut forms = HashMap::new();
    let (mut number, mut unknown) = (0usize, 0u64);
    let (mut without, mut invisible) = (Vec::new(), Vec::new());
    while let Some((object, resources)) = waiting.pop() {
        if let Object::Ref(n) = object
            && !seen.insert(n)
        {
            continue;
        }
        let page = match file.resolve(&object) {
            Ok(Object::Dict(d)) => d,
            Err(e) if e.is_final() => return Err(e),
            _ => {
                unknown += 1;
                continue;
            }
        };
        let resources = match file.get(&page, "Resources") {
            Ok(Object::Dict(d)) => Rc::new(d),
            Err(e) if e.is_final() => return Err(e),
            _ => resources,
        };
        match file.get(&page, "Kids") {
            Ok(Object::Array(kids)) => {
                let kids = kids.into_iter().rev().map(|k| (k, resources.clone()));
                waiting.extend(kids);
                continue;
            }
            Err(e) if e.is_final() => return Err(e),
            _ => {}
        }
        if number == c.limits.max_pdf_pages {
            c.note(
                CheckId::HiddenContent,
                format!("Text was looked for only on the first {number} pages."),
            );
            break;
        }
        number += 1;
        match page_text(file, &page, &resources, &mut forms) {
            Ok(shown) => {
                if shown.invisible {
                    invisible.push(number);
                } else if !shown.visible {
                    without.push(number);
                }
            }
            Err(e) if e.is_final() => return Err(e),
            Err(_) => unknown += 1,
        }
    }
    if unknown > 0 || number == 0 {
        c.note(
            CheckId::HiddenContent,
            "Some pages could not be read, so it is not known if they have text.".into(),
        );
    }
    for (rule, pages) in [
        (&rules::PDF_PAGES_WITHOUT_TEXT, without),
        (&rules::PDF_INVISIBLE_TEXT, invisible),
    ] {
        let count = pages.len() as u64;
        c.counted(rule, count, vec![item("Pages", ranges(&pages))], vec![]);
    }
    Ok(())
}

/// "1-3, 7"
fn ranges(pages: &[usize]) -> String {
    let mut out: Vec<(usize, usize)> = Vec::new();
    for &page in pages {
        match out.last_mut() {
            Some((_, last)) if *last + 1 == page => *last = page,
            _ => out.push((page, page)),
        }
    }
    let out = out.into_iter().map(|(first, last)| {
        if first == last {
            first.to_string()
        } else {
            format!("{first}-{last}")
        }
    });
    out.collect::<Vec<_>>().join(", ")
}

fn page_text(
    file: &mut PdfFile<'_>,
    page: &Dict,
    resources: &Rc<Dict>,
    forms: &mut HashMap<u32, Shown>,
) -> Result<Shown, PdfError> {
    let parts = match page.get("Contents").map(|o| file.resolve(o)).transpose()? {
        Some(Object::Array(parts)) => parts,
        Some(stream @ Object::Stream(..)) => vec![stream],
        _ => vec![],
    };
    let mut content = Vec::new();
    for part in parts {
        if let Object::Stream(dict, start) = file.resolve(&part)? {
            content.extend(file.decode(&dict, start)?);
            content.push(b'\n');
        }
    }
    content_text(file, &content, resources, forms, 0)
}

/// Looks for the operators that show text, also in the pictures that are made of
/// the same operators.
fn content_text(
    file: &mut PdfFile<'_>,
    content: &[u8],
    resources: &Rc<Dict>,
    forms: &mut HashMap<u32, Shown>,
    depth: usize,
) -> Result<Shown, PdfError> {
    if depth > MAX_FORMS {
        return Err(PdfError::Damaged);
    }
    file.check_time()?;
    const INVISIBLE: i64 = 3;
    let mut shown = Shown::default();
    let mut used = BTreeSet::new();
    let mut lexer = Lexer::new(content, 0);
    let (mut mode, mut saved) = (0, Vec::new());
    let (mut number, mut name, mut has_text) = (None, None, false);
    while let Some(token) = lexer.token()? {
        match token {
            Token::Int(n) => number = Some(n),
            Token::Name(n) => name = Some(n),
            Token::Str(s) => has_text |= !s.is_empty(),
            Token::Word(operator) => {
                match operator {
                    b"Tr" => mode = number.unwrap_or(mode),
                    b"q" => saved.push(mode),
                    b"Q" => mode = saved.pop().unwrap_or(mode),
                    b"Tj" | b"TJ" | b"'" | b"\"" if has_text => {
                        shown.visible |= mode != INVISIBLE;
                        shown.invisible |= mode == INVISIBLE;
                    }
                    b"Do" => used.extend(name.take()),
                    b"ID" => lexer.skip_inline_image()?,
                    _ => {}
                }
                (number, name, has_text) = (None, None, false);
            }
            _ => {}
        }
    }
    if used.is_empty() {
        return Ok(shown);
    }
    let Object::Dict(objects) = file.get(resources, "XObject")? else {
        return Ok(shown);
    };
    for name in used {
        let Some(&Object::Ref(number)) = objects.get(&name) else {
            continue;
        };
        let inner = match forms.get(&number) {
            Some(known) => *known,
            None => {
                // One that uses itself adds nothing.
                forms.insert(number, Shown::default());
                let inner = match file.load(number)? {
                    Object::Stream(dict, start)
                        if dict.get("Subtype").and_then(Object::name) == Some("Form") =>
                    {
                        let own = match file.get(&dict, "Resources")? {
                            Object::Dict(d) => Rc::new(d),
                            _ => resources.clone(),
                        };
                        let content = file.decode(&dict, start)?;
                        content_text(file, &content, &own, forms, depth + 1)?
                    }
                    _ => Shown::default(),
                };
                forms.insert(number, inner);
                inner
            }
        };
        shown.visible |= inner.visible;
        shown.invisible |= inner.invisible;
    }
    Ok(shown)
}
