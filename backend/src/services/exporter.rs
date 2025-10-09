use crate::models::TranscriptionSegment;
use anyhow::Result;
use docx_rs::*;
use std::io::Cursor;

pub struct ExportService;

impl ExportService {
    /// Export segments as plain text with bilingual subtitle format
    pub fn export_txt(segments: &[TranscriptionSegment]) -> String {
        let mut result = String::new();

        for segment in segments {
            result.push_str(segment.original_text.trim());
            result.push('\n');
            result.push_str(segment.translated_text.trim());
            result.push_str("\n\n");
        }

        result
    }


    /// Export segments as DOCX document with bilingual subtitle format
    pub fn export_docx(segments: &[TranscriptionSegment]) -> Result<Vec<u8>> {
        let mut doc = Docx::new();

        for segment in segments {
            // English original
            doc = doc.add_paragraph(
                Paragraph::new().add_run(Run::new().add_text(segment.original_text.trim())),
            );

            // Chinese translation
            doc = doc.add_paragraph(
                Paragraph::new().add_run(Run::new().add_text(segment.translated_text.trim())),
            );

            // Add spacing between paragraphs
            doc = doc.add_paragraph(Paragraph::new());
        }

        let mut buf = Cursor::new(Vec::new());
        doc.build().pack(&mut buf)?;
        Ok(buf.into_inner())
    }
}
