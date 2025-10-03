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

    /// Export segments as SRT subtitle format
    pub fn export_srt(segments: &[TranscriptionSegment]) -> Result<String> {
        let mut result = String::new();

        for (idx, segment) in segments.iter().enumerate() {
            let start = segment.start_time.unwrap_or(0.0);
            let end = segment.end_time.unwrap_or(start + 3.0);

            result.push_str(&format!("{}\n", idx + 1));
            result.push_str(&format!(
                "{} --> {}\n",
                Self::format_timestamp(start),
                Self::format_timestamp(end)
            ));
            result.push_str(&format!("{}\n", segment.original_text));
            result.push_str(&format!("{}\n\n", segment.translated_text));
        }

        Ok(result)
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

    fn format_timestamp(seconds: f64) -> String {
        let hours = (seconds / 3600.0).floor() as u32;
        let minutes = ((seconds % 3600.0) / 60.0).floor() as u32;
        let secs = (seconds % 60.0).floor() as u32;
        let millis = ((seconds % 1.0) * 1000.0).floor() as u32;

        format!("{:02}:{:02}:{:02},{:03}", hours, minutes, secs, millis)
    }
}
