use crate::db::songs_repo::{
    normalize_section_type, save_songs_batch, SaveSongInput, SongDetail, SongSectionInput,
};
use crate::error::{AppError, AppResult};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportSongsResult {
    pub imported_count: usize,
    pub songs: Vec<SongDetail>,
}

#[derive(Debug, Deserialize)]
struct JsonSongSection {
    #[serde(rename = "type", alias = "sectionType", default)]
    section_type: String,
    #[serde(default)]
    label: String,
    #[serde(default)]
    slides: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct JsonSong {
    title: String,
    #[serde(default)]
    author: Option<String>,
    #[serde(default)]
    copyright: Option<String>,
    #[serde(default)]
    default_theme_id: Option<String>,
    #[serde(default)]
    sections: Vec<JsonSongSection>,
}

fn normalize_text(raw: &str) -> String {
    raw.trim_start_matches('\u{feff}')
        .replace("\r\n", "\n")
        .replace('\r', "\n")
}

fn infer_section_type_from_label(label: &str) -> String {
    let lower = label.trim().to_ascii_lowercase();
    if lower.contains("pre-chorus")
        || lower.contains("pre chorus")
        || lower.contains("pre_chorus")
        || lower.contains("prechorus")
    {
        "pre_chorus".to_string()
    } else if lower.contains("chorus") || lower.contains("reff") || lower.contains("korus") {
        "chorus".to_string()
    } else if lower.contains("verse") || lower.contains("bait") {
        "verse".to_string()
    } else if lower.contains("bridge") || lower.contains("jembatan") {
        "bridge".to_string()
    } else if lower.contains("ending")
        || lower.contains("outro")
        || lower.contains("coda")
        || lower.contains("tag")
    {
        "ending".to_string()
    } else {
        "other".to_string()
    }
}

/// Parses structured song JSON matching `data-model.md` Section 4.1
/// (supports either a JSON array of songs or a single song JSON object).
pub fn parse_songs_json(content: &str) -> AppResult<Vec<SaveSongInput>> {
    let cleaned = normalize_text(content);
    let trimmed = cleaned.trim();
    if trimmed.is_empty() {
        return Err(AppError::Import("Song JSON content is empty".into()));
    }

    let raw_songs: Vec<JsonSong> = if trimmed.starts_with('[') {
        serde_json::from_str(trimmed)
            .map_err(|e| AppError::Import(format!("Invalid songs JSON array: {}", e)))?
    } else {
        let single: JsonSong = serde_json::from_str(trimmed)
            .map_err(|e| AppError::Import(format!("Invalid song JSON object: {}", e)))?;
        vec![single]
    };

    let mut out = Vec::with_capacity(raw_songs.len());
    for song in raw_songs {
        let title = song.title.trim().to_string();
        if title.is_empty() {
            return Err(AppError::Import(
                "Song JSON entry is missing a title".into(),
            ));
        }

        let sections: Vec<SongSectionInput> = song
            .sections
            .into_iter()
            .enumerate()
            .filter_map(|(idx, sec)| {
                let slides: Vec<String> = sec
                    .slides
                    .into_iter()
                    .map(|s| normalize_text(&s).trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect();
                if slides.is_empty() {
                    return None;
                }
                let label = if sec.label.trim().is_empty() {
                    format!("Section {}", idx + 1)
                } else {
                    sec.label.trim().to_string()
                };
                let section_type = if sec.section_type.trim().is_empty() {
                    infer_section_type_from_label(&label)
                } else {
                    normalize_section_type(&sec.section_type)
                };
                Some(SongSectionInput {
                    id: None,
                    section_type,
                    label,
                    sort_order: Some(idx as i64),
                    slides,
                })
            })
            .collect();

        if sections.is_empty() {
            return Err(AppError::Import(format!(
                "Song '{}' contains no non-empty slides",
                title
            )));
        }

        out.push(SaveSongInput {
            id: None,
            title,
            author: song.author,
            copyright: song.copyright,
            default_theme_id: song.default_theme_id,
            sections,
        });
    }

    if out.is_empty() {
        return Err(AppError::Import("No songs found in JSON content".into()));
    }
    Ok(out)
}

fn is_song_divider(line: &str) -> bool {
    let t = line.trim();
    (t.len() >= 3 && t.chars().all(|c| c == '-')) || (t.len() >= 3 && t.chars().all(|c| c == '='))
}

fn parse_section_header(line: &str) -> Option<String> {
    let t = line.trim();
    if t.starts_with('[') && t.ends_with(']') && t.len() >= 3 {
        let inner = t[1..t.len() - 1].trim();
        if !inner.is_empty() {
            return Some(inner.to_string());
        }
    }
    None
}

fn parse_single_txt_block(block: &str) -> AppResult<Option<SaveSongInput>> {
    let lines: Vec<&str> = block.lines().collect();
    let first_non_empty = match lines.iter().position(|l| !l.trim().is_empty()) {
        Some(pos) => pos,
        None => return Ok(None),
    };

    let mut title = String::new();
    let mut author: Option<String> = None;
    let mut copyright: Option<String> = None;
    let mut cursor = first_non_empty;

    // Parse header lines before first `[Section]` or blank line after title
    while cursor < lines.len() {
        let line = lines[cursor].trim();
        if line.is_empty() {
            cursor += 1;
            if !title.is_empty() {
                break;
            }
            continue;
        }
        if parse_section_header(line).is_some() {
            break;
        }

        if let Some(rest) = line
            .strip_prefix("Title:")
            .or_else(|| line.strip_prefix("title:"))
            .or_else(|| line.strip_prefix("Judul:"))
        {
            title = rest.trim().to_string();
            cursor += 1;
            continue;
        }
        if let Some(rest) = line
            .strip_prefix("Author:")
            .or_else(|| line.strip_prefix("author:"))
            .or_else(|| line.strip_prefix("Penulis:"))
        {
            let val = rest.trim();
            if !val.is_empty() {
                author = Some(val.to_string());
            }
            cursor += 1;
            continue;
        }
        if let Some(rest) = line
            .strip_prefix("Copyright:")
            .or_else(|| line.strip_prefix("copyright:"))
        {
            let val = rest.trim();
            if !val.is_empty() {
                copyright = Some(val.to_string());
            }
            cursor += 1;
            continue;
        }

        if title.is_empty() {
            title = line.to_string();
            cursor += 1;
        } else {
            break;
        }
    }

    if title.is_empty() {
        return Err(AppError::Import("Song TXT block is missing a title".into()));
    }

    let mut sections: Vec<SongSectionInput> = Vec::new();
    let mut current_label: Option<String> = None;
    let mut current_slides: Vec<String> = Vec::new();
    let mut slide_lines: Vec<String> = Vec::new();
    let mut has_explicit_headers = false;

    let flush_slide = |slide_lines: &mut Vec<String>, current_slides: &mut Vec<String>| {
        if !slide_lines.is_empty() {
            let text = slide_lines.join("\n").trim().to_string();
            if !text.is_empty() {
                current_slides.push(text);
            }
            slide_lines.clear();
        }
    };

    let flush_section = |current_label: &mut Option<String>,
                         current_slides: &mut Vec<String>,
                         sections: &mut Vec<SongSectionInput>| {
        if !current_slides.is_empty() {
            let idx = sections.len();
            let label = current_label
                .take()
                .unwrap_or_else(|| format!("Verse {}", idx + 1));
            let section_type = infer_section_type_from_label(&label);
            sections.push(SongSectionInput {
                id: None,
                section_type,
                label,
                sort_order: Some(idx as i64),
                slides: std::mem::take(current_slides),
            });
        } else {
            current_label.take();
        }
    };

    for &raw_line in &lines[cursor..] {
        let trimmed_end = raw_line.trim_end();
        let trimmed = trimmed_end.trim();

        if trimmed.is_empty() {
            flush_slide(&mut slide_lines, &mut current_slides);
            if !has_explicit_headers && !current_slides.is_empty() {
                flush_section(&mut current_label, &mut current_slides, &mut sections);
            }
            continue;
        }

        if let Some(header_label) = parse_section_header(trimmed) {
            has_explicit_headers = true;
            flush_slide(&mut slide_lines, &mut current_slides);
            flush_section(&mut current_label, &mut current_slides, &mut sections);
            current_label = Some(header_label);
            continue;
        }

        slide_lines.push(trimmed_end.to_string());
    }

    flush_slide(&mut slide_lines, &mut current_slides);
    flush_section(&mut current_label, &mut current_slides, &mut sections);

    if sections.is_empty() {
        return Err(AppError::Import(format!(
            "Song '{}' has no lyric slides",
            title
        )));
    }

    Ok(Some(SaveSongInput {
        id: None,
        title,
        author,
        copyright,
        default_theme_id: None,
        sections,
    }))
}

/// Deterministic parser for `.txt` song format (`data-model.md` Section 4.2).
/// Supports single songs or multi-song files separated by `---` / `===`, CRLF/BOM safe,
/// `[Verse 1]`/`[Pre-Chorus]`/`[Chorus]`/`[Bridge]`/`[Ending]` headers, and blank-line slide splits.
pub fn parse_songs_txt(content: &str) -> AppResult<Vec<SaveSongInput>> {
    let cleaned = normalize_text(content);
    let mut blocks: Vec<String> = Vec::new();
    let mut current_block: Vec<&str> = Vec::new();

    for line in cleaned.lines() {
        if is_song_divider(line) {
            if !current_block.is_empty() {
                blocks.push(current_block.join("\n"));
                current_block.clear();
            }
        } else {
            current_block.push(line);
        }
    }
    if !current_block.is_empty() {
        blocks.push(current_block.join("\n"));
    }

    let mut songs = Vec::new();
    for block in blocks {
        if let Some(song) = parse_single_txt_block(&block)? {
            songs.push(song);
        }
    }

    if songs.is_empty() {
        return Err(AppError::Import(
            "No valid songs found in TXT content".into(),
        ));
    }

    Ok(songs)
}

pub async fn import_songs_content(
    pool: &SqlitePool,
    content: &str,
    format: &str,
) -> AppResult<ImportSongsResult> {
    let parsed = match format.trim().to_ascii_lowercase().as_str() {
        "json" => parse_songs_json(content)?,
        "txt" | "text" => parse_songs_txt(content)?,
        other => {
            return Err(AppError::Import(format!(
                "Unsupported song import format '{}'. Allowed: txt, json",
                other
            )))
        }
    };

    let songs = save_songs_batch(pool, parsed).await?;
    Ok(ImportSongsResult {
        imported_count: songs.len(),
        songs,
    })
}

pub async fn import_songs_file(
    pool: &SqlitePool,
    file_path: &Path,
) -> AppResult<ImportSongsResult> {
    let ext = file_path
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    let format = match ext.as_str() {
        "json" => "json",
        "txt" => "txt",
        _ => {
            return Err(AppError::Import(format!(
                "Unsupported song file extension '.{}'. Expected .txt or .json",
                ext
            )))
        }
    };

    let content = tokio::fs::read_to_string(file_path).await.map_err(|e| {
        AppError::Import(format!(
            "Failed to read song file '{}': {}",
            file_path.display(),
            e
        ))
    })?;

    import_songs_content(pool, &content, format).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_txt_with_bom_crlf_and_multi_slide_sections() {
        let raw = "\u{feff}Besar Setia-Mu\r\nAuthor: Thomas Chisholm\r\n\r\n[Verse 1]\r\nBesar setia-Mu, ya Tuhan Bapaku\r\nTiada bayang perubahan pada-Mu\r\n\r\nKasih sayang-Mu tak pernah berubah\r\nDulu sekarang dan selamanya\r\n\r\n[Chorus]\r\nBesar setia-Mu, besar setia-Mu\r\nSetiap pagi kulihat rahmat-Mu\r\n";
        let songs = parse_songs_txt(raw).expect("parse txt");
        assert_eq!(songs.len(), 1);
        assert_eq!(songs[0].title, "Besar Setia-Mu");
        assert_eq!(songs[0].author.as_deref(), Some("Thomas Chisholm"));
        assert_eq!(songs[0].sections.len(), 2);
        assert_eq!(songs[0].sections[0].section_type, "verse");
        assert_eq!(songs[0].sections[0].slides.len(), 2);
        assert_eq!(songs[0].sections[1].section_type, "chorus");
        assert_eq!(songs[0].sections[1].slides.len(), 1);
    }

    #[test]
    fn parses_multi_song_txt_and_json() {
        let multi =
            "Lagu Satu\n\n[Verse 1]\nBaris satu\n---\nLagu Dua\n\n[Pre-Chorus]\nBaris dua\n";
        let songs = parse_songs_txt(multi).expect("multi txt");
        assert_eq!(songs.len(), 2);
        assert_eq!(songs[1].sections[0].section_type, "pre_chorus");

        let json = r#"[{"title":"Sujud di Altar-Nya","sections":[{"type":"chorus","label":"Chorus","slides":["Sujud di altar-Nya"]}]}]"#;
        let parsed = parse_songs_json(json).expect("json");
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].title, "Sujud di Altar-Nya");
    }
}
