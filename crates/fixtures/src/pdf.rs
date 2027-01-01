//! Synthetic PDF files, written object by object.

use std::io::Write;

use crate::TINY_PNG;

/// The objects of a PDF file that can be changed before it is written. Object 1
/// is the catalog and object 2, if there is one, the document information.
#[derive(Debug, Clone, Default)]
pub struct Pdf {
    objects: Vec<(u32, Vec<u8>)>,
    /// Objects of a later version, which is added to the end of the file.
    update: Vec<(u32, Vec<u8>)>,
}

impl Pdf {
    pub fn new() -> Self {
        Pdf::default()
    }

    /// Adds an object, or replaces the one with the same number.
    pub fn with(mut self, number: u32, body: impl AsRef<[u8]>) -> Self {
        put(&mut self.objects, number, body.as_ref().to_vec());
        self
    }

    /// Adds a stream with its length. `dict` is what the dictionary has besides it.
    pub fn stream(self, number: u32, dict: &str, data: impl AsRef<[u8]>) -> Self {
        self.with(number, stream(dict, data.as_ref()))
    }

    /// Changes an object in a later version of the file.
    pub fn later(mut self, number: u32, body: impl AsRef<[u8]>) -> Self {
        put(&mut self.update, number, body.as_ref().to_vec());
        self
    }

    /// Replaces a text in every object. Panics if there is none, so that a test
    /// does not pass because the text has changed.
    pub fn replace(mut self, from: &str, to: &str) -> Self {
        let mut found = false;
        for (_, body) in self.objects.iter_mut().chain(&mut self.update) {
            let mut at = 0;
            while let Some(i) = body[at..]
                .windows(from.len())
                .position(|w| w == from.as_bytes())
            {
                body.splice(at + i..at + i + from.len(), to.bytes());
                at += i + to.len();
                found = true;
            }
        }
        assert!(found, "no object contains {from:?}");
        self
    }

    fn trailer(&self) -> String {
        let size = self.objects.iter().chain(&self.update).map(|o| o.0).max();
        let info = self.objects.iter().any(|o| o.0 == 2);
        format!(
            "/Size {} /Root 1 0 R{}",
            size.unwrap_or(0) + 1,
            if info { " /Info 2 0 R" } else { "" }
        )
    }

    /// Writes the file with plain tables and without compression.
    pub fn write(&self) -> Vec<u8> {
        let mut out = b"%PDF-1.7\n%\xE2\xE3\xCF\xD3\n".to_vec();
        let mut previous = String::new();
        for objects in [&self.objects, &self.update] {
            if objects.is_empty() {
                continue;
            }
            let mut table = String::new();
            for (number, body) in objects {
                table.push_str(&format!("{number} 1\n{:010} 00000 n \n", out.len()));
                out.extend(format!("{number} 0 obj\n").bytes());
                out.extend(body);
                out.extend(b"\nendobj\n");
            }
            let start = out.len();
            out.extend(
                format!(
                    "xref\n0 1\n0000000000 65535 f \n{table}trailer\n<< {}{previous} >>\nstartxref\n{start}\n%%EOF\n",
                    self.trailer()
                )
                .bytes(),
            );
            previous = format!(" /Prev {start}");
        }
        out
    }

    /// Writes the same objects as most new programs do: in compressed object
    /// streams, with a compressed cross-reference stream.
    pub fn write_compressed(&self) -> Vec<u8> {
        let last = self.objects.iter().map(|o| o.0).max().unwrap_or(0);
        let (members, tables) = (last + 1, last + 2);
        let mut out = b"%PDF-1.7\n".to_vec();
        let mut rows = vec![[0u8; 6]; tables as usize + 1];
        let mut at = |out: &[u8], number: u32| {
            let offset = (out.len() as u32).to_be_bytes();
            rows[number as usize] = [1, offset[0], offset[1], offset[2], offset[3], 0];
        };
        let (mut index, mut bodies, mut inside) = (String::new(), Vec::new(), Vec::new());
        for (number, body) in &self.objects {
            if body.windows(6).any(|w| w == b"stream") {
                at(&out, *number);
                out.extend(format!("{number} 0 obj\n").bytes());
                out.extend(body);
                out.extend(b"\nendobj\n");
            } else {
                index.push_str(&format!("{number} {} ", bodies.len()));
                bodies.extend(body);
                bodies.push(b' ');
                inside.push(*number);
            }
        }
        at(&out, members);
        let dict = format!(
            "/Type /ObjStm /N {} /First {} /Filter /FlateDecode",
            inside.len(),
            index.len()
        );
        let data = deflate(&[index.as_bytes(), &bodies].concat());
        out.extend(format!("{members} 0 obj\n").bytes());
        out.extend(stream(&dict, &data));
        out.extend(b"\nendobj\n");
        let start = out.len();
        at(&out, tables);
        for (i, number) in inside.iter().enumerate() {
            let stream = members.to_be_bytes();
            rows[*number as usize] = [2, stream[0], stream[1], stream[2], stream[3], i as u8];
        }
        // Every row as its difference from the one above it.
        let mut data = Vec::new();
        let mut above = [0u8; 6];
        for row in rows {
            data.push(2);
            data.extend(row.iter().zip(above).map(|(b, a)| b.wrapping_sub(a)));
            above = row;
        }
        let dict = format!(
            "/Type /XRef /Size {} /Root 1 0 R /Info 2 0 R /W [1 4 1] /Filter /FlateDecode /DecodeParms << /Predictor 12 /Columns 6 >>",
            tables + 1
        );
        out.extend(format!("{tables} 0 obj\n").bytes());
        out.extend(stream(&dict, &deflate(&data)));
        out.extend(format!("\nendobj\nstartxref\n{start}\n%%EOF\n").bytes());
        out
    }
}

fn put(objects: &mut Vec<(u32, Vec<u8>)>, number: u32, body: Vec<u8>) {
    match objects.iter_mut().find(|(n, _)| *n == number) {
        Some(object) => object.1 = body,
        None => objects.push((number, body)),
    }
}

/// The body of a stream with its length.
pub fn stream(dict: &str, data: &[u8]) -> Vec<u8> {
    let mut out = format!("<< {dict} /Length {} >>\nstream\n", data.len()).into_bytes();
    out.extend(data);
    out.extend(b"\nendstream");
    out
}

/// The data as `/FlateDecode` has it.
pub fn deflate(data: &[u8]) -> Vec<u8> {
    let mut out = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    out.write_all(data).expect("write to memory");
    out.finish().expect("write to memory")
}

/// One page with a text and no metadata.
pub fn minimal_pdf() -> Pdf {
    Pdf::new()
        .with(1, "<< /Type /Catalog /Pages 3 0 R >>")
        .with(3, "<< /Type /Pages /Kids [4 0 R] /Count 1 >>")
        .with(
            4,
            "<< /Type /Page /Parent 3 0 R /MediaBox [0 0 300 200] /Contents 5 0 R /Resources << /Font << /F1 6 0 R >> >> >>",
        )
        .stream(5, "", "BT /F1 14 Tf 20 150 Td (A page with text.) Tj ET")
        .with(
            6,
            "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>",
        )
}

/// A PDF with metadata, a comment, a link, an attached file, a filled form, a
/// hidden layer, a page that is only a picture and one with invisible text. The
/// date in its information has been changed in a later version.
pub fn demo_pdf() -> Pdf {
    let xmp = r#"<?xpacket begin="" id="W5M0MpCehiHzreSzNTczkc9d"?>
<x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
<rdf:Description rdf:about="" xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:xmp="http://ns.adobe.com/xap/1.0/" xmlns:xmpMM="http://ns.adobe.com/xap/1.0/mm/" xmlns:stEvt="http://ns.adobe.com/xap/1.0/sType/ResourceEvent#" xmp:CreatorTool="ExampleWriter 1.0">
<dc:creator><rdf:Seq><rdf:li>Ada Lovelace</rdf:li></rdf:Seq></dc:creator>
<dc:title><rdf:Alt><rdf:li xml:lang="x-default">Report (demo)</rdf:li></rdf:Alt></dc:title>
<xmpMM:DocumentID>uuid:00000000-0000-4000-8000-000000000042</xmpMM:DocumentID>
<xmpMM:History><rdf:Seq>
<rdf:li stEvt:action="created" stEvt:when="2026-04-01T09:00:00Z" stEvt:softwareAgent="ExampleWriter 1.0"/>
<rdf:li rdf:parseType="Resource"><stEvt:action>converted</stEvt:action><stEvt:when>2026-04-02T10:30:00Z</stEvt:when></rdf:li>
</rdf:Seq></xmpMM:History>
</rdf:Description></rdf:RDF></x:xmpmeta>
<?xpacket end="w"?>"#;
    let page = |contents: u32, more: &str| {
        format!(
            "<< /Type /Page /Parent 3 0 R /MediaBox [0 0 300 200] /Contents {contents} 0 R {more} >>"
        )
    };
    minimal_pdf()
        .with(
            1,
            "<< /Type /Catalog /Pages 3 0 R /Metadata 7 0 R /Names << /EmbeddedFiles << /Names [(budget.csv) 14 0 R] >> >> /AcroForm << /Fields [16 0 R] >> /OCProperties << /OCGs [17 0 R 18 0 R] /D << /OFF [18 0 R] >> >> >>",
        )
        .with(
            2,
            "<< /Title (Report \\(demo\\)) /Author (Ada Lovelace) /Subject (Synthetic demo document) /Keywords (demo, synthetic) /Creator (ExampleWriter 1.0) /Producer (ExamplePDF 2.3) /CreationDate (D:20260401090000Z) /ModDate (D:20260402103000Z) /Company (Example Engines Ltd) >>",
        )
        .with(3, "<< /Type /Pages /Kids [4 0 R 8 0 R 9 0 R] /Count 3 >>")
        .with(
            4,
            page(
                5,
                "/Resources << /Font << /F1 6 0 R >> /Properties << /L1 17 0 R /L2 18 0 R >> >> /Annots [12 0 R 13 0 R 16 0 R]",
            ),
        )
        .stream(
            5,
            "",
            "/OC /L1 BDC BT /F1 14 Tf 20 150 Td (A page with text.) Tj ET EMC\n/OC /L2 BDC BT /F1 14 Tf 20 120 Td (A note of the draft.) Tj ET EMC",
        )
        .stream(7, "/Type /Metadata /Subtype /XML", xmp)
        .with(8, page(10, "/Resources << /XObject << /Im1 19 0 R >> >>"))
        .with(
            9,
            page(
                11,
                "/Resources << /Font << /F1 6 0 R >> /XObject << /Im1 19 0 R >> >>",
            ),
        )
        .stream(10, "", "q 260 0 0 160 20 20 cm /Im1 Do Q")
        .stream(
            11,
            "",
            "q 260 0 0 160 20 20 cm /Im1 Do Q BT 3 Tr /F1 14 Tf 20 150 Td (Recognised text) Tj ET",
        )
        .with(
            12,
            "<< /Type /Annot /Subtype /Text /Rect [250 160 270 180] /T (Charles Babbage) /Contents (Is this number right?) /M (D:20260402100000Z) >>",
        )
        .with(
            13,
            "<< /Type /Annot /Subtype /Link /Rect [20 140 150 170] /Border [0 0 0] /A << /S /URI /URI (https://example.org/report) >> >>",
        )
        .with(
            14,
            "<< /Type /Filespec /F (budget.csv) /UF (budget.csv) /EF << /F 15 0 R >> >>",
        )
        .stream(
            15,
            "/Type /EmbeddedFile /Subtype /text#2Fcsv /Params << /Size 18 >>",
            "item,sum\npaper,12\n",
        )
        .with(
            16,
            "<< /Type /Annot /Subtype /Widget /FT /Tx /T (reviewer) /V (Mary Somerville) /DA (/F1 10 Tf 0 g) /Rect [20 20 150 40] /P 4 0 R >>",
        )
        .with(17, "<< /Type /OCG /Name (Text) >>")
        .with(18, "<< /Type /OCG /Name (Draft notes) >>")
        .stream(
            19,
            "/Type /XObject /Subtype /Image /Width 2 /Height 2 /BitsPerComponent 8 /ColorSpace /DeviceGray",
            [0x40, 0xC0, 0xC0, 0x40],
        )
        .later(
            2,
            "<< /Title (Report \\(demo\\)) /Author (Ada Lovelace) /Subject (Synthetic demo document) /Keywords (demo, synthetic) /Creator (ExampleWriter 1.0) /Producer (ExamplePDF 2.3) /CreationDate (D:20260401090000Z) /ModDate (D:20260403081500Z) /Company (Example Engines Ltd) >>",
        )
}

/// The picture that the other demo documents have, as a stream of a page preview.
pub(crate) fn preview() -> Vec<u8> {
    stream("/Width 1 /Height 1", TINY_PNG)
}
