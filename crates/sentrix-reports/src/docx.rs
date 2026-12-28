use crate::{Block, Style, text::escaped};
use anyhow::Result;
use std::io::{Cursor, Write};
use zip::{ZipWriter, write::SimpleFileOptions};

const TYPES: &str = r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
<Default Extension="xml" ContentType="application/xml"/>
<Default Extension="png" ContentType="image/png"/>
<Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>
<Override PartName="/word/footer1.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.footer+xml"/>
<Override PartName="/word/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml"/>
</Types>"#;
const ROOT: &str = r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/>
</Relationships>"#;
const RELS: &str = r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
<Relationship Id="footer" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/footer" Target="footer1.xml"/>
<Relationship Id="styles" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/>
<Relationship Id="logo" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/image" Target="media/logo.png"/>
</Relationships>"#;
const FOOTER: &str = r#"<w:ftr xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
<w:p><w:pPr><w:jc w:val="right"/></w:pPr><w:r><w:rPr><w:color w:val="08714C"/></w:rPr><w:t xml:space="preserve">SENTRIX     /     </w:t></w:r>
<w:fldSimple w:instr="PAGE"/><w:r><w:t xml:space="preserve">   /   </w:t></w:r><w:fldSimple w:instr="NUMPAGES"/></w:p></w:ftr>"#;
const STYLES: &str = r#"<w:styles xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
<w:style w:type="paragraph" w:default="1" w:styleId="Normal"><w:name w:val="Normal"/>
<w:pPr><w:spacing w:after="100" w:line="300" w:lineRule="auto"/></w:pPr>
<w:rPr><w:rFonts w:ascii="Arial" w:hAnsi="Arial" w:cs="Arial"/><w:color w:val="182535"/><w:sz w:val="21"/></w:rPr></w:style>
<w:style w:type="paragraph" w:styleId="Heading1"><w:name w:val="heading 1"/><w:basedOn w:val="Normal"/><w:next w:val="Normal"/>
<w:pPr><w:keepNext/><w:spacing w:before="260" w:after="100"/><w:outlineLvl w:val="0"/></w:pPr>
<w:rPr><w:rFonts w:ascii="Arial" w:hAnsi="Arial"/><w:b/><w:color w:val="08714C"/><w:sz w:val="29"/></w:rPr></w:style>
</w:styles>"#;

fn bar(n: u8, label: &str) -> String {
    let width = u32::from(n) * 57;
    let mut cells = format!(
        r#"<w:tc><w:tcPr><w:tcW w:w="3350" w:type="dxa"/></w:tcPr><w:p><w:r><w:t>{label}</w:t></w:r></w:p></w:tc>"#
    );
    let mut columns = String::from(r#"<w:gridCol w:w="3350"/>"#);
    for (w, color) in [(width, "08714C"), (5700 - width, "E5EFEA")] {
        if w == 0 {
            continue;
        }
        columns.push_str(&format!(r#"<w:gridCol w:w="{w}"/>"#));
        cells.push_str(&format!(r#"<w:tc><w:tcPr><w:tcW w:w="{w}" w:type="dxa"/><w:shd w:val="clear" w:fill="{color}"/></w:tcPr><w:p/></w:tc>"#));
    }
    format!(
        r#"<w:tbl><w:tblPr><w:tblW w:w="9050" w:type="dxa"/><w:tblLayout w:type="fixed"/></w:tblPr><w:tblGrid>{columns}</w:tblGrid><w:tr>{cells}</w:tr></w:tbl>"#
    )
}

pub(super) fn render(blocks: &[Block]) -> Result<Vec<u8>> {
    let mut xml = String::from(
        r#"<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><w:body>
<w:p><w:pPr><w:keepNext/></w:pPr><w:r><w:drawing>
<wp:inline xmlns:wp="http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:pic="http://schemas.openxmlformats.org/drawingml/2006/picture">
<wp:extent cx="203200" cy="203200"/><wp:docPr id="1" name="SENTRIX"/>
<a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/picture">
<pic:pic><pic:nvPicPr><pic:cNvPr id="0" name="logo.png"/><pic:cNvPicPr/></pic:nvPicPr>
<pic:blipFill><a:blip r:embed="logo"/><a:stretch><a:fillRect/></a:stretch></pic:blipFill>
<pic:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="203200" cy="203200"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></pic:spPr>
</pic:pic></a:graphicData></a:graphic></wp:inline></w:drawing></w:r>
<w:r><w:rPr><w:b/><w:color w:val="08714C"/><w:spacing w:val="70"/></w:rPr><w:t xml:space="preserve">  SENTRIX</w:t></w:r></w:p>"#,
    );
    for Block(style, text) in blocks {
        let text = escaped(text);
        let (paragraph, run) = match style {
            Style::Title => ("<w:keepNext/>", r#"<w:b/><w:sz w:val="44"/>"#),
            Style::Heading => (r#"<w:pStyle w:val="Heading1"/>"#, ""),
            Style::Label => ("<w:keepNext/>", "<w:b/>"),
            Style::Metadata => ("", r#"<w:color w:val="425E67"/><w:sz w:val="18"/>"#),
            Style::Body => ("", ""),
            Style::Bar(n) => {
                xml.push_str(&bar(*n, &text));
                continue;
            }
        };
        xml.push_str(&format!(r#"<w:p><w:pPr>{paragraph}</w:pPr><w:r><w:rPr>{run}</w:rPr><w:t xml:space="preserve">{text}</w:t></w:r></w:p>"#));
    }
    xml.push_str(r#"<w:sectPr><w:footerReference w:type="default" r:id="footer"/><w:pgSz w:w="11906" w:h="16838" w:orient="portrait"/><w:pgMar w:top="1160" w:right="1300" w:bottom="1200" w:left="1300" w:header="620" w:footer="620" w:gutter="0"/></w:sectPr></w:body></w:document>"#);
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, data) in [
        ("[Content_Types].xml", TYPES),
        ("_rels/.rels", ROOT),
        ("word/_rels/document.xml.rels", RELS),
        ("word/document.xml", xml.as_str()),
        ("word/styles.xml", STYLES),
        ("word/footer1.xml", FOOTER),
    ] {
        zip.start_file(name, SimpleFileOptions::default())?;
        zip.write_all(data.as_bytes())?;
    }
    zip.start_file("word/media/logo.png", SimpleFileOptions::default())?;
    zip.write_all(include_bytes!("../../../assets/logo.png"))?;
    Ok(zip.finish()?.into_inner())
}
