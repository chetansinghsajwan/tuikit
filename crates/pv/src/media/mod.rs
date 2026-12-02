//! Images, audio and video. An image is drawn with half blocks (`▀`: the upper pixel is the
//! foreground, the lower one the background), which any truecolor terminal shows, in a multiplexer
//! too. Audio and video show what the file says about itself (tags, duration, codecs), not the content.

use crate::Error;
use crate::Options;
use image::GenericImageView;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use std::path::Path;
use std::time::Duration;

/// The kind of media a file is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Image,
    Audio,
    Video,
}

/// What kind of media the file is by its extension.
pub(crate) fn kind(path: &Path) -> Option<Kind> {
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();
    match ext.as_str() {
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" => Some(Kind::Image),
        "mp3" | "flac" | "ogg" | "oga" | "opus" | "wav" | "m4a" | "aac" | "aiff" | "aif"
        | "ape" | "wv" => Some(Kind::Audio),
        "mp4" | "m4v" | "mov" | "mkv" | "webm" | "avi" | "wmv" | "flv" | "mpg" | "mpeg" => {
            Some(Kind::Video)
        }
        _ => None,
    }
}

/// Preview of the media file `path` of the given `kind`.
pub(crate) fn render(
    path: &Path,
    kind: Kind,
    cx: &ui::Context,
    opts: &Options,
) -> Result<Vec<Line<'static>>, Error> {
    match kind {
        Kind::Image => image(path, cx, opts),
        Kind::Audio => audio(path, cx),
        Kind::Video => video(path, cx),
    }
}

/// A byte count as text, with the unit that fits (`1.5 MiB`).
fn size_text(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["B", "KiB", "MiB", "GiB"];
    let (mut v, mut u) = (bytes as f64, 0);
    while v >= 1024.0 && u < 3 {
        v /= 1024.0;
        u += 1;
    }
    if u == 0 { format!("{bytes} B") } else { format!("{v:.1} {}", UNITS[u]) }
}

/// `1:02:03` or `4:05`.
pub(crate) fn duration_text(d: Duration) -> String {
    let s = d.as_secs();
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
    } else {
        format!("{}:{:02}", s / 60, s % 60)
    }
}

/// `label  value` rows, the labels aligned.
fn facts(cx: &ui::Context, rows: &[(&str, String)]) -> Vec<Line<'static>> {
    let theme = cx.theme;
    let c = &theme.colors;
    let w = rows.iter().map(|(l, _)| l.len()).max().unwrap_or(0);
    rows.iter()
        .map(|(l, v)| {
            Line::from(vec![
                Span::styled(format!("{l:<w$}  "), Style::new().fg(c.muted.into())),
                Span::styled(v.clone(), Style::new().fg(c.fg.into())),
            ])
        })
        .collect()
}

/// The error for a media file that could not be read, naming what it was.
fn unreadable(what: &str, e: impl std::fmt::Display) -> Error {
    Error::Unsupported(format!("{what}: {e}"))
}

/// An image: its size, then the picture drawn with half blocks to fit the room.
fn image(path: &Path, cx: &ui::Context, opts: &Options) -> Result<Vec<Line<'static>>, Error> {
    let img = image::ImageReader::open(path)?
        .with_guessed_format()?
        .decode()
        .map_err(|e| unreadable("image", e))?;
    let (w, h) = img.dimensions();
    let bytes = std::fs::metadata(path)?.len();
    let mut out = facts(cx, &[("image", format!("{w}×{h}  {}", size_text(bytes)))]);
    out.push(Line::default());
    let cols = u32::from(opts.width.unwrap_or(80)).saturating_sub(1).max(1);
    let rows =
        opts.height.map(|h| u32::from(h).saturating_sub(out.len() as u32)).unwrap_or(30).max(1);
    out.extend(picture(&img, cx, cols, rows));
    Ok(out)
}

/// The image file as half-block rows, at most `cols` wide and `rows` tall.
pub(crate) fn image_rows(
    path: &Path,
    cx: &ui::Context,
    cols: u16,
    rows: u16,
) -> Result<Vec<Line<'static>>, Error> {
    let img = image::ImageReader::open(path)?
        .with_guessed_format()?
        .decode()
        .map_err(|e| unreadable("image", e))?;
    Ok(picture(&img, cx, u32::from(cols).max(1), u32::from(rows).max(1)))
}

/// A cell is one pixel wide and two tall.
fn picture(
    img: &image::DynamicImage,
    cx: &ui::Context,
    cols: u32,
    rows: u32,
) -> Vec<Line<'static>> {
    let theme = cx.theme;
    let c = &theme.colors;
    let mut out = Vec::new();
    let small = img.resize(cols, rows * 2, image::imageops::FilterType::Triangle).to_rgba8();
    let bg: Color = c.bg.into();
    let (br, bgc, bb) = match bg {
        Color::Rgb(r, g, b) => (u32::from(r), u32::from(g), u32::from(b)),
        _ => (0, 0, 0),
    };
    // Transparent pixels take the background color.
    let at = |x: u32, y: u32| -> Color {
        if y >= small.height() {
            return bg;
        }
        let p = small.get_pixel(x, y).0;
        let a = u32::from(p[3]);
        let mix = |v: u8, b: u32| ((u32::from(v) * a + b * (255 - a)) / 255) as u8;
        Color::Rgb(mix(p[0], br), mix(p[1], bgc), mix(p[2], bb))
    };
    for y in (0..small.height()).step_by(2) {
        let spans: Vec<Span<'static>> = (0..small.width())
            .map(|x| Span::styled("▀", Style::new().fg(at(x, y)).bg(at(x, y + 1))))
            .collect();
        out.push(Line::from(spans));
    }
    out
}

/// An audio file: its tags, length, bitrate, format and size, as `facts`.
fn audio(path: &Path, cx: &ui::Context) -> Result<Vec<Line<'static>>, Error> {
    use lofty::prelude::*;
    let bytes = std::fs::metadata(path)?.len();
    let file = lofty::read_from_path(path).map_err(|e| unreadable("audio", e))?;

    let mut rows: Vec<(&str, String)> = Vec::new();
    if let Some(t) = file.primary_tag().or_else(|| file.first_tag()) {
        let mut add = |label: &'static str, v: Option<String>| {
            if let Some(v) = v.filter(|v| !v.is_empty()) {
                rows.push((label, v));
            }
        };
        add("title", t.title().map(|s| s.into_owned()));
        add("artist", t.artist().map(|s| s.into_owned()));
        add("album", t.album().map(|s| s.into_owned()));
        add(
            "year",
            t.get_string(&lofty::tag::ItemKey::RecordingDate)
                .or_else(|| t.get_string(&lofty::tag::ItemKey::Year))
                .map(|s| s.chars().take(4).collect()),
        );
        add("track", t.track().map(|n| n.to_string()));
        add("genre", t.genre().map(|s| s.into_owned()));
    }

    let p = file.properties();
    rows.push(("length", duration_text(p.duration())));
    if let Some(b) = p.audio_bitrate() {
        rows.push(("bitrate", format!("{b} kbps")));
    }
    if let Some(r) = p.sample_rate() {
        rows.push(("sample rate", format!("{r} Hz")));
    }
    if let Some(n) = p.channels() {
        rows.push(("channels", n.to_string()));
    }
    rows.push(("format", format!("{:?}", file.file_type())));
    rows.push(("size", size_text(bytes)));

    Ok(facts(cx, &rows))
}

/// A video file: what its container says (length, audio codec, format) and its size, as `facts`.
fn video(path: &Path, cx: &ui::Context) -> Result<Vec<Line<'static>>, Error> {
    let theme = cx.theme;
    let bytes = std::fs::metadata(path)?.len();
    let mut rows: Vec<(&str, String)> = Vec::new();
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    if matches!(ext.as_str(), "mp4" | "m4v" | "mov") {
        let file = std::fs::File::open(path)?;
        let mp4 = mp4::Mp4Reader::read_header(std::io::BufReader::new(file), bytes)
            .map_err(|e| unreadable("video", e))?;
        rows.push(("length", duration_text(mp4.duration())));
        let mut ids: Vec<_> = mp4.tracks().keys().copied().collect();
        ids.sort_unstable();
        for id in ids {
            let t = &mp4.tracks()[&id];
            match t.track_type() {
                Ok(mp4::TrackType::Video) => {
                    let codec =
                        t.media_type().map(|m| m.to_string()).unwrap_or_else(|_| "?".into());
                    rows.push((
                        "video",
                        format!("{codec}  {}×{}  {:.0} fps", t.width(), t.height(), t.frame_rate()),
                    ));
                }
                Ok(mp4::TrackType::Audio) => {
                    let codec =
                        t.media_type().map(|m| m.to_string()).unwrap_or_else(|_| "?".into());
                    rows.push(("audio", format!("{codec}  {} kbps", t.bitrate() / 1000)));
                }
                _ => {}
            }
        }
    } else {
        rows.push(("format", ext.to_uppercase()));
    }
    rows.push(("size", size_text(bytes)));
    let mut out = facts(cx, &rows);
    if !matches!(ext.as_str(), "mp4" | "m4v" | "mov") {
        out.push(Line::default());
        out.push(Line::from(Span::styled(
            "details are only read from mp4, m4v and mov files",
            Style::new().fg(theme.colors.muted.into()).add_modifier(Modifier::ITALIC),
        )));
    }
    Ok(out)
}

#[cfg(test)]
mod tests;
