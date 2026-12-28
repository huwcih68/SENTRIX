//! Extract only text. Never follow hyperlinks, open embedded files, execute actions,
//! unpack a ZIP to disk, or resolve external XML entities.
use crate::{MAX_TEXT, MIB, checkpoint};
use anyhow::{Result, anyhow, bail, ensure};
use lopdf::{Document, LoadOptions};
use quick_xml::{Reader, events::Event};
use std::{
    borrow::Cow,
    io::{Cursor, Read},
    sync::atomic::AtomicBool,
};

pub(super) fn extract<'a>(
    ext: &str,
    data: &'a [u8],
    cancelled: &AtomicBool,
) -> Result<(Cow<'a, str>, String)> {
    if ext == "pdf" || data.starts_with(b"%PDF-") {
        return pdf(data, cancelled).map(|(s, info)| (Cow::Owned(s), info));
    }
    if ext == "docx" {
        return Ok((
            Cow::Owned(docx(data, cancelled)?),
            "DOCX · word/document.xml".into(),
        ));
    }
    if data.starts_with(&[0xff, 0xfe]) || data.starts_with(&[0xfe, 0xff]) {
        ensure!(data.len().is_multiple_of(2), "UTF-16 không hợp lệ");
        let decode = if data[0] == 0xff {
            u16::from_le_bytes
        } else {
            u16::from_be_bytes
        };
        let input = data[2..].as_chunks::<2>().0.iter().copied().map(decode);
        let mut text = String::new();
        for (i, ch) in char::decode_utf16(input).enumerate() {
            if i % 8192 == 0 {
                checkpoint(cancelled)?;
            }
            text.push(ch.map_err(|_| anyhow!("UTF-16 không hợp lệ"))?);
            ensure!(text.len() <= MAX_TEXT, "Văn bản vượt quá 16 MiB");
        }
        return Ok((Cow::Owned(text), "UTF-16".into()));
    }
    let text = std::str::from_utf8(data)
        .map_err(|_| anyhow!("Cần tệp văn bản UTF-8, UTF-16 có BOM, PDF hoặc DOCX"))?;
    Ok((Cow::Borrowed(text), "UTF-8".into()))
}

fn pdf(data: &[u8], cancelled: &AtomicBool) -> Result<(String, String)> {
    const LIMIT: usize = 8 * MIB;
    ensure!(
        data.len() <= MAX_TEXT && data.starts_with(b"%PDF-"),
        "PDF không hợp lệ hoặc vượt quá 16 MiB"
    );
    let doc = Document::load_mem_with_options(data, LoadOptions::with_max_decompressed_size(LIMIT))
        .map_err(|_| anyhow!("Không mở được PDF, có thể bị mã hóa hoặc hỏng"))?;
    checkpoint(cancelled)?;
    ensure!(
        !doc.is_encrypted() && doc.objects.len() <= 80_000,
        "PDF bị mã hóa hoặc có quá nhiều đối tượng"
    );
    let count = doc.page_iter().take(501).count();
    ensure!((1..=500).contains(&count), "PDF phải có từ 1 đến 500 trang");
    let mut text = String::new();
    let mut pages = 0;
    for page in 1..=count as u32 {
        checkpoint(cancelled)?;
        let content = doc
            .extract_text_with_limit(&[page], LIMIT)
            .map_err(|_| anyhow!("Không trích xuất được văn bản PDF trang {page}"))?;
        if !content.trim().is_empty() {
            ensure!(
                text.len() + content.len() + 32 <= MAX_TEXT,
                "Văn bản PDF vượt quá 16 MiB"
            );
            pages += 1;
            text.push_str(&format!("[Trang {page}]\n"));
            text.push_str(&content);
            text.push('\n');
        }
    }
    ensure!(
        pages > 0,
        "PDF không có lớp văn bản đọc được, chưa hỗ trợ OCR"
    );
    Ok((text, format!("PDF · {pages}/{count} trang có văn bản")))
}

fn docx(data: &[u8], cancelled: &AtomicBool) -> Result<String> {
    ensure!(data.len() <= MAX_TEXT, "DOCX vượt quá 16 MiB");
    let mut archive =
        zip::ZipArchive::new(Cursor::new(data)).map_err(|_| anyhow!("DOCX không hợp lệ"))?;
    ensure!(
        archive.len() <= 4096 && !archive.has_duplicate_names(),
        "Quá nhiều mục hoặc tên mục DOCX bị trùng"
    );
    ensure!(
        !archive
            .has_overlapping_entries()
            .map_err(|_| anyhow!("Lỗi thư mục DOCX"))?,
        "Mục DOCX chồng lấn"
    );
    let mut doc = archive
        .by_name("word/document.xml")
        .map_err(|_| anyhow!("Thiếu word/document.xml"))?;
    ensure!(doc.size() <= MAX_TEXT as u64, "XML vượt quá 16 MiB");
    let mut xml = Vec::new();
    let mut buf = [0u8; 16 * 1024];
    loop {
        checkpoint(cancelled)?;
        let len = doc
            .read(&mut buf)
            .map_err(|_| anyhow!("Không giải nén được phần văn bản DOCX"))?;
        if len == 0 {
            break;
        }
        ensure!(xml.len() + len <= MAX_TEXT, "XML vượt quá 16 MiB");
        xml.extend_from_slice(&buf[..len]);
    }
    let mut reader =
        Reader::from_str(std::str::from_utf8(&xml).map_err(|_| anyhow!("XML phải là UTF-8"))?);
    let mut depth = 0usize;
    let mut in_text = false;
    let mut text = String::new();
    loop {
        checkpoint(cancelled)?;
        match reader
            .read_event()
            .map_err(|_| anyhow!("XML không hợp lệ"))?
        {
            Event::Eof => break,
            Event::DocType(_) => bail!("Không chấp nhận DTD trong DOCX"),
            Event::Start(tag) => {
                depth += 1;
                ensure!(depth <= 128, "XML lồng quá sâu");
                if tag.local_name().as_ref() == "t" {
                    in_text = true;
                }
            }
            Event::End(tag) => {
                depth = depth
                    .checked_sub(1)
                    .ok_or_else(|| anyhow!("XML không hợp lệ"))?;
                match tag.local_name().as_ref() {
                    "t" => in_text = false,
                    "p" => text.push('\n'),
                    _ => {}
                }
            }
            Event::Empty(tag) => match tag.local_name().as_ref() {
                "tab" => text.push('\t'),
                "br" | "cr" => text.push('\n'),
                _ => {}
            },
            Event::Text(value) if in_text => text.push_str(value.as_ref()),
            Event::CData(value) if in_text => text.push_str(value.as_ref()),
            Event::GeneralRef(value) if in_text => {
                text.push(match value.as_ref() {
                    "amp" => '&',
                    "lt" => '<',
                    "gt" => '>',
                    "quot" => '"',
                    "apos" => '\'',
                    _ => value
                        .resolve_char_ref()
                        .ok()
                        .flatten()
                        .ok_or_else(|| anyhow!("Thực thể XML không hợp lệ"))?,
                });
            }
            _ => {}
        }
    }
    ensure!(depth == 0, "XML chưa đóng thẻ");
    Ok(text)
}
