use super::{Block, Style};
use anyhow::{Result, anyhow, ensure};
use lopdf::{Document, Object, ObjectId, Stream, dictionary};
use skrifa::{
    FontRef, GlyphId, MetadataProvider,
    charmap::Charmap,
    instance::{LocationRef, Size},
    metrics::{GlyphMetrics, Metrics},
};
use std::{collections::BTreeMap, fmt::Write};

const REGULAR: &[u8] = include_bytes!("../../../assets/fonts/BeVietnamPro-Regular.ttf");
const BOLD: &[u8] = include_bytes!("../../../assets/fonts/BeVietnamPro-Bold.ttf");
const INK: &str = "0.08 0.14 0.19";
const GREEN: &str = "0.02 0.42 0.29";
const MUTED: &str = "0.25 0.36 0.40";

struct Font {
    cmap: Charmap<'static>,
    metrics: Metrics,
    glyphs: GlyphMetrics<'static>,
    data: &'static [u8],
    name: &'static str,
    // Identity-H maps character codes directly to glyph IDs. ToUnicode restores
    // the original Vietnamese text for searching, copying and extraction.
    used: BTreeMap<u16, char>,
}

impl Font {
    fn new(data: &'static [u8], name: &'static str) -> Result<Self> {
        let face = FontRef::new(data).map_err(|_| anyhow!("Invalid embedded font"))?;
        let size = Size::new(1000.0);
        let location = LocationRef::default();
        Ok(Self {
            cmap: face.charmap(),
            metrics: face.metrics(size, location),
            glyphs: face.glyph_metrics(size, location),
            data,
            name,
            used: BTreeMap::new(),
        })
    }
    fn glyph(&self, c: char) -> GlyphId {
        self.cmap
            .map(c)
            .or_else(|| self.cmap.map('?'))
            .unwrap_or(GlyphId::new(0))
    }
    fn width(&self, g: GlyphId) -> f32 {
        self.glyphs.advance_width(g).unwrap_or(500.0) / 1000.0
    }
    fn encode(&mut self, text: &str) -> Result<String> {
        let mut hex = String::with_capacity(4 * text.len());
        for c in text.chars() {
            let glyph = u16::try_from(self.glyph(c).to_u32())?;
            self.used
                .entry(glyph)
                .or_insert(if self.cmap.map(c).is_some() { c } else { '?' });
            write!(&mut hex, "{glyph:04X}")?;
        }
        Ok(hex)
    }
    fn embed(&self, doc: &mut Document) -> Result<ObjectId> {
        let bytes = doc.add_object(Stream::new(
            dictionary! {"Length1"=>self.data.len() as i64},
            self.data.to_vec(),
        ));
        let scale = |v: f32| v.round() as i64;
        let bbox = self
            .metrics
            .bounds
            .ok_or_else(|| anyhow!("Embedded font has no bounding box"))?;
        let descriptor=doc.add_object(dictionary!{
            "Type"=>"FontDescriptor","FontName"=>self.name,"Flags"=>32,"ItalicAngle"=>0,"StemV"=>90,
            "FontBBox"=>vec![scale(bbox.x_min).into(),scale(bbox.y_min).into(),scale(bbox.x_max).into(),scale(bbox.y_max).into()],
            "Ascent"=>scale(self.metrics.ascent),"Descent"=>scale(self.metrics.descent),
            "CapHeight"=>scale(self.metrics.cap_height.unwrap_or(self.metrics.ascent)),
            "FontFile2"=>bytes
        });
        let mut widths: Vec<Object> = Vec::new();
        let mut cmap = String::from(
            "/CIDInit /ProcSet findresource begin\n12 dict begin\nbegincmap\n/CIDSystemInfo << /Registry (Adobe) /Ordering (UCS) /Supplement 0 >> def\n/CMapName /Sentrix-UCS def\n/CMapType 2 def\n1 begincodespacerange\n<0000> <FFFF>\nendcodespacerange\n",
        );
        for chunk in self.used.iter().collect::<Vec<_>>().chunks(100) {
            writeln!(&mut cmap, "{} beginbfchar", chunk.len())?;
            for &(g, c) in chunk {
                widths.push(i64::from(*g).into());
                widths.push(
                    vec![Object::Integer(
                        (self.width(GlyphId::new(u32::from(*g))) * 1000.0).round() as i64,
                    )]
                    .into(),
                );
                write!(&mut cmap, "<{g:04X}> <")?;
                for unit in c.encode_utf16(&mut [0u16; 2]) {
                    write!(&mut cmap, "{unit:04X}")?;
                }
                cmap.push_str(">\n");
            }
            cmap.push_str("endbfchar\n");
        }
        cmap.push_str("endcmap\nCMapName currentdict /CMap defineresource pop\nend\nend\n");
        let map = doc.add_object(Stream::new(dictionary! {}, cmap.into_bytes()));
        let cid=doc.add_object(dictionary!{
            "Type"=>"Font","Subtype"=>"CIDFontType2","BaseFont"=>self.name,
            "CIDSystemInfo"=>dictionary!{"Registry"=>Object::string_literal("Adobe"),"Ordering"=>Object::string_literal("Identity"),"Supplement"=>0},
            "FontDescriptor"=>descriptor,"CIDToGIDMap"=>"Identity","W"=>widths
        });
        Ok(doc.add_object(dictionary! {
            "Type"=>"Font","Subtype"=>"Type0","BaseFont"=>self.name,"Encoding"=>"Identity-H",
            "DescendantFonts"=>vec![cid.into()],"ToUnicode"=>map
        }))
    }
}

struct Line {
    y: f32,
    style: Style,
    text: String,
    size: f32,
}

fn layout(blocks: &[Block], fonts: &[Font; 2]) -> Result<Vec<Vec<Line>>> {
    let mut pages = Vec::new();
    let mut page = Vec::new();
    let mut y = 756.0;
    for Block(style, text) in blocks {
        let (size, gap, keep) = match style {
            Style::Title => (23.0, 0.0, 52.0),
            Style::Heading => (14.0, 11.0, 54.0),
            Style::Label => (10.5, 5.0, 37.0),
            Style::Metadata => (8.5, 2.0, 14.0),
            Style::Body => (10.0, 3.0, 15.0),
            Style::Bar(_) => (9.0, 1.0, 14.0),
        };
        let font = &fonts[font_index(*style)];
        if y - gap - keep < 55.0 {
            pages.push(std::mem::take(&mut page));
            y = 756.0;
        }
        y -= gap;
        let mut current = String::new();
        let mut width = 0.0;
        let space = font.width(font.glyph(' ')) * size;
        let mut flush = |current: &mut String| -> Result<()> {
            if y < 60.0 {
                pages.push(std::mem::take(&mut page));
                y = 756.0;
            }
            ensure!(
                pages.len() < 2000,
                "Report exceeds 2,000 PDF pages. Export a smaller selection"
            );
            page.push(Line {
                y,
                style: *style,
                text: std::mem::take(current),
                size,
            });
            y -= size * 1.48;
            Ok(())
        };
        for word in text.split_whitespace() {
            let word_width = word
                .chars()
                .map(|c| font.width(font.glyph(c)) * size)
                .sum::<f32>();
            if !current.is_empty() && width + space + word_width > 491.0 {
                flush(&mut current)?;
                width = 0.0;
            }
            if !current.is_empty() {
                current.push(' ');
                width += space;
            }
            for c in word.chars() {
                let advance = font.width(font.glyph(c)) * size;
                if width + advance > 491.0 {
                    flush(&mut current)?;
                    width = 0.0;
                }
                current.push(c);
                width += advance;
            }
        }
        if !current.is_empty() {
            flush(&mut current)?;
        }
    }
    if !page.is_empty() {
        pages.push(page);
    }
    Ok(pages)
}

fn font_index(style: Style) -> usize {
    usize::from(matches!(
        style,
        Style::Title | Style::Heading | Style::Label
    ))
}

pub(super) fn render(blocks: &[Block]) -> Result<Vec<u8>> {
    let mut doc = Document::with_version("1.7");
    let mut fonts = [
        Font::new(REGULAR, "BeVietnamPro-Regular")?,
        Font::new(BOLD, "BeVietnamPro-Bold")?,
    ];
    let pages = layout(blocks, &fonts)?;
    let root = doc.new_object_id();
    let mut kids = Vec::new();
    for (i, lines) in pages.iter().enumerate() {
        // The two paths of the bundled SENTRIX logo in the SVG's 64-unit grid.
        let mut content = format!(
            "{GREEN} rg 52 782 491 1 re f\n\
            q 0.25 0 0 -0.25 51 809 cm 0.005 0.70 0.42 rg\n\
            32 2 m 58 13 l 58 31 l 48 25 l 48 19 l 32 12 l 15 20 l 15 25 l 45 40 l 37 47 l 5 31 l 5 13 l h f\n\
            5 36 m 15 41 l 32 51 l 48 41 l 48 37 l 19 23 l 28 18 l 58 33 l 58 45 l 32 63 l 5 46 l h f Q\n"
        );
        let brand = fonts[1].encode("SENTRIX")?;
        let number = fonts[0].encode(&format!("{} / {}", i + 1, pages.len()))?;
        writeln!(content, "BT /F1 11 Tf 72 797 Td <{brand}> Tj ET")?;
        writeln!(content, "{MUTED} rg BT /F0 9 Tf 481 34 Td <{number}> Tj ET")?;
        for l in lines {
            let index = font_index(l.style);
            let code = fonts[index].encode(&l.text)?;
            let color = match l.style {
                Style::Heading => GREEN,
                Style::Metadata => MUTED,
                Style::Bar(percent) => {
                    writeln!(content, "0.89 0.93 0.91 rg 205 {} 338 6 re f", l.y)?;
                    writeln!(
                        content,
                        "{GREEN} rg 205 {} {} 6 re f",
                        l.y,
                        f32::from(percent) * 3.38
                    )?;
                    INK
                }
                _ => INK,
            };
            writeln!(
                content,
                "{color} rg BT /F{index} {} Tf 52 {} Td <{code}> Tj ET",
                l.size, l.y
            )?;
        }
        let stream = doc.add_object(Stream::new(dictionary! {}, content.into_bytes()));
        let page = doc.add_object(dictionary! {"Type"=>"Page","Parent"=>root,"Contents"=>stream});
        kids.push(page.into());
    }
    let regular = fonts[0].embed(&mut doc)?;
    let bold = fonts[1].embed(&mut doc)?;
    doc.objects.insert(
        root,
        dictionary! {
            "Type"=>"Pages","Count"=>kids.len() as i64,"Kids"=>kids,
            "Resources"=>dictionary!{"Font"=>dictionary!{"F0"=>regular,"F1"=>bold}},
            "MediaBox"=>vec![0.into(),0.into(),595.into(),842.into()]
        }
        .into(),
    );
    let catalog = doc.add_object(dictionary! {"Type"=>"Catalog","Pages"=>root});
    doc.trailer.set("Root", catalog);
    doc.compress();
    let mut bytes = Vec::new();
    doc.save_to(&mut bytes)?;
    Ok(bytes)
}
