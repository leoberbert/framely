//! Pure image helpers: pixel buffers, cropping, freehand masks, scroll stitching, encoders.
//! Nothing here touches the operating system, so everything is unit-tested.

use std::io::Cursor;

#[derive(Clone, Debug, Default)]
pub struct Shot {
    pub w: u32,
    pub h: u32,
    /// RGBA, row-major, straight alpha.
    pub rgba: Vec<u8>,
}

impl Shot {
    pub fn new(w: u32, h: u32) -> Self {
        Self {
            w,
            h,
            rgba: vec![0; (w * h * 4) as usize],
        }
    }
    pub fn filled(w: u32, h: u32, c: [u8; 4]) -> Self {
        let mut s = Self::new(w, h);
        for p in s.rgba.chunks_exact_mut(4) {
            p.copy_from_slice(&c);
        }
        s
    }
    pub fn is_empty(&self) -> bool {
        self.w == 0 || self.h == 0
    }
    #[inline]
    pub fn px(&self, x: u32, y: u32) -> [u8; 4] {
        let i = ((y * self.w + x) * 4) as usize;
        [
            self.rgba[i],
            self.rgba[i + 1],
            self.rgba[i + 2],
            self.rgba[i + 3],
        ]
    }
    #[inline]
    pub fn set(&mut self, x: u32, y: u32, c: [u8; 4]) {
        let i = ((y * self.w + x) * 4) as usize;
        self.rgba[i..i + 4].copy_from_slice(&c);
    }
    pub fn row(&self, y: u32) -> &[u8] {
        let s = (y * self.w * 4) as usize;
        &self.rgba[s..s + (self.w * 4) as usize]
    }

    /// Crop to the rectangle (clamped to the image). `None` when empty.
    pub fn crop(&self, x: i32, y: i32, w: i32, h: i32) -> Option<Shot> {
        let x0 = x.max(0) as u32;
        let y0 = y.max(0) as u32;
        let x1 = ((x + w).max(0) as u32).min(self.w);
        let y1 = ((y + h).max(0) as u32).min(self.h);
        if x1 <= x0 || y1 <= y0 {
            return None;
        }
        let mut out = Shot::new(x1 - x0, y1 - y0);
        for yy in y0..y1 {
            let s = ((yy * self.w + x0) * 4) as usize;
            let e = ((yy * self.w + x1) * 4) as usize;
            let d = (((yy - y0) * out.w) * 4) as usize;
            out.rgba[d..d + (e - s)].copy_from_slice(&self.rgba[s..e]);
        }
        Some(out)
    }

    pub fn rotate90(&self, clockwise: bool) -> Shot {
        let mut o = Shot::new(self.h, self.w);
        for y in 0..self.h {
            for x in 0..self.w {
                let (nx, ny) = if clockwise {
                    (self.h - 1 - y, x)
                } else {
                    (y, self.w - 1 - x)
                };
                o.set(nx, ny, self.px(x, y));
            }
        }
        o
    }
    pub fn flip(&self, horizontal: bool) -> Shot {
        let mut o = Shot::new(self.w, self.h);
        for y in 0..self.h {
            for x in 0..self.w {
                let (nx, ny) = if horizontal {
                    (self.w - 1 - x, y)
                } else {
                    (x, self.h - 1 - y)
                };
                o.set(nx, ny, self.px(x, y));
            }
        }
        o
    }
    #[cfg(test)]
    pub fn resize(&self, nw: u32, nh: u32) -> Shot {
        let nw = nw.max(1);
        let nh = nh.max(1);
        let img = image::RgbaImage::from_raw(self.w, self.h, self.rgba.clone()).unwrap();
        let r = image::imageops::resize(&img, nw, nh, image::imageops::FilterType::Triangle);
        Shot {
            w: nw,
            h: nh,
            rgba: r.into_raw(),
        }
    }
    /// Pixelate a region in place (mosaic block size in pixels).
    pub fn pixelate(&mut self, x: i32, y: i32, w: i32, h: i32, block: u32) {
        let block = block.max(2);
        let x0 = x.max(0) as u32;
        let y0 = y.max(0) as u32;
        let x1 = ((x + w).max(0) as u32).min(self.w);
        let y1 = ((y + h).max(0) as u32).min(self.h);
        let mut by = y0;
        while by < y1 {
            let mut bx = x0;
            while bx < x1 {
                let ex = (bx + block).min(x1);
                let ey = (by + block).min(y1);
                let (mut r, mut g, mut b, mut n) = (0u32, 0u32, 0u32, 0u32);
                for yy in by..ey {
                    for xx in bx..ex {
                        let p = self.px(xx, yy);
                        r += p[0] as u32;
                        g += p[1] as u32;
                        b += p[2] as u32;
                        n += 1;
                    }
                }
                let c = [(r / n) as u8, (g / n) as u8, (b / n) as u8, 255];
                for yy in by..ey {
                    for xx in bx..ex {
                        self.set(xx, yy, c);
                    }
                }
                bx += block;
            }
            by += block;
        }
    }
    /// Composite over a background colour (for JPEG/BMP, which have no transparency).
    pub fn flatten(&self, bg: [u8; 3]) -> Shot {
        let mut o = self.clone();
        for p in o.rgba.chunks_exact_mut(4) {
            let a = p[3] as u32;
            for i in 0..3 {
                p[i] = ((p[i] as u32 * a + bg[i] as u32 * (255 - a)) / 255) as u8;
            }
            p[3] = 255;
        }
        o
    }
    pub fn has_alpha(&self) -> bool {
        self.rgba.chunks_exact(4).any(|p| p[3] != 255)
    }
    /// Expand canvas by margins filled with a colour; old content moves by (left, top).
    pub fn expand(&self, left: u32, top: u32, right: u32, bottom: u32, c: [u8; 4]) -> Shot {
        let mut o = Shot::filled(self.w + left + right, self.h + top + bottom, c);
        for y in 0..self.h {
            let s = (y * self.w * 4) as usize;
            let d = (((y + top) * o.w + left) * 4) as usize;
            o.rgba[d..d + (self.w * 4) as usize]
                .copy_from_slice(&self.rgba[s..s + (self.w * 4) as usize]);
        }
        o
    }
    /// Draw a drop shadow + border around the picture (edge effect). Returns a larger image.
    pub fn with_border(&self, thickness: u32, color: [u8; 4]) -> Shot {
        self.expand(thickness, thickness, thickness, thickness, color)
    }
}

/// Even-odd polygon fill; returns the bounding-box crop with alpha 0 outside the polygon.
pub fn mask_polygon(src: &Shot, poly: &[(f32, f32)]) -> Option<Shot> {
    if poly.len() < 3 {
        return None;
    }
    let minx = poly
        .iter()
        .map(|p| p.0)
        .fold(f32::MAX, f32::min)
        .floor()
        .max(0.0) as i32;
    let miny = poly
        .iter()
        .map(|p| p.1)
        .fold(f32::MAX, f32::min)
        .floor()
        .max(0.0) as i32;
    let maxx = poly
        .iter()
        .map(|p| p.0)
        .fold(f32::MIN, f32::max)
        .ceil()
        .min(src.w as f32) as i32;
    let maxy = poly
        .iter()
        .map(|p| p.1)
        .fold(f32::MIN, f32::max)
        .ceil()
        .min(src.h as f32) as i32;
    let mut out = src.crop(minx, miny, maxx - minx, maxy - miny)?;
    for y in 0..out.h {
        let yy = (miny + y as i32) as f32 + 0.5;
        let mut xs: Vec<f32> = Vec::new();
        for i in 0..poly.len() {
            let (ax, ay) = poly[i];
            let (bx, by) = poly[(i + 1) % poly.len()];
            if (ay <= yy && by > yy) || (by <= yy && ay > yy) {
                xs.push(ax + (yy - ay) / (by - ay) * (bx - ax));
            }
        }
        xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
        for x in 0..out.w {
            let xx = (minx + x as i32) as f32 + 0.5;
            let inside = xs
                .chunks(2)
                .any(|c| c.len() == 2 && xx >= c[0] && xx < c[1]);
            if !inside {
                let mut p = out.px(x, y);
                p[3] = 0;
                out.set(x, y, p);
            }
        }
    }
    Some(out)
}

/// Differences up to this much per channel are rendering noise.
const TOLERANCE: u8 = 6;

fn differs(p: &[u8], q: &[u8]) -> bool {
    p.iter().zip(q).any(|(x, y)| x.abs_diff(*y) > TOLERANCE)
}

/// Frames are compared in cells one row high and this wide, so whatever does not scroll with the
/// page (title bar, sidebar, fixed header, scrollbar, animation) only spoils its own cells.
const CELL: usize = 32;
/// Cells looked at while searching for the shift.
const SAMPLES: usize = 4000;

fn cell(s: &Shot, c: usize, y: u32) -> &[u8] {
    let row = s.row(y);
    &row[c * CELL * 4..((c + 1) * CELL * 4).min(row.len())]
}

fn same_cell(p: &[u8], q: &[u8]) -> bool {
    p == q
        || !p
            .chunks_exact(4)
            .zip(q.chunks_exact(4))
            .any(|(p, q)| differs(p, q))
}

/// Flat cells match anywhere and prove nothing.
fn has_detail(c: &[u8]) -> bool {
    c.chunks_exact(4).any(|p| differs(p, &c[..4]))
}

/// The part of the view that scrolls: rows, and which columns of cells.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Region {
    rows: std::ops::Range<u32>,
    cols: Vec<bool>,
}

#[derive(Debug, PartialEq, Eq)]
enum Motion {
    Still,
    /// Content moved up by this many rows inside the region.
    Up(u32, Region),
    Lost,
}

/// True when nothing scrolled between two frames; a small animation or a caret may have changed.
pub fn settled(a: &Shot, b: &Shot) -> bool {
    motion(a, b, None) == Motion::Still
}

/// How the content moved between two frames of a view that may be only partly scrollable. Once
/// the scrolling `region` is known, text standing still in it tells the end of the page from a
/// large animation.
fn motion(a: &Shot, b: &Shot, region: Option<&Region>) -> Motion {
    if (a.w, a.h) != (b.w, b.h) {
        return Motion::Lost;
    }
    let cells = (a.w as usize).div_ceil(CELL);
    let (mut changed, mut end) = (0, 0);
    let mut detailed = Vec::new();
    for y in 0..a.h {
        if a.row(y) == b.row(y) {
            continue;
        }
        for c in 0..cells {
            let now = cell(b, c, y);
            if !same_cell(cell(a, c, y), now) {
                changed += 1;
                end = y + 1;
                if has_detail(now) {
                    detailed.push((c, y));
                }
            }
        }
    }
    if changed == 0 {
        return Motion::Still;
    }
    let step = detailed.len().div_ceil(SAMPLES).max(1);
    let samples: Vec<_> = detailed.iter().step_by(step).collect();
    // Each column of cells votes. A wrong shift matches lines that look alike but misses where
    // they differ, hence the heavy weight of a miss; the limit keeps a column that never moves
    // with the content, such as a scrollbar, from outvoting the others.
    let mut best = (0.05, 0);
    let mut votes = vec![(0i64, 0i64); cells];
    for d in 1..end {
        votes.fill((0, 0));
        for (c, y) in samples.iter().take_while(|(_, y)| y + d < end) {
            let v = &mut votes[*c];
            v.0 += 1;
            v.1 += i64::from(same_cell(cell(b, *c, *y), cell(a, *c, y + d)));
        }
        let (mut seen, mut hits, mut score) = (0, 0, 0.0);
        for (n, h) in &votes {
            seen += n;
            hits += h;
            score += ((h - 4 * (n - h)) as f32).max(*n as f32 / -4.0);
        }
        if hits < 8 || hits * 10 < samples.len() as i64 {
            continue;
        }
        // between equals, trust the shift that more of the picture confirms
        let support = seen as f32 / samples.len() as f32;
        let score = score / seen as f32 * (0.9 + 0.1 * support);
        if score > best.0 {
            best = (score, d);
        }
    }
    let shift = best.1;
    // Detailed cells of the region that stayed where they were (and do not fit the shift too).
    let (mut kept, mut seen) = (0, 0);
    if let Some(r) = region {
        for y in r.rows.clone() {
            for c in (0..cells).filter(|c| r.cols[*c]) {
                let now = cell(b, c, y);
                if !has_detail(now) {
                    continue;
                }
                seen += 1;
                let fits = shift > 0 && y + shift < a.h && same_cell(now, cell(a, c, y + shift));
                kept += usize::from(!fits && same_cell(now, cell(a, c, y)));
            }
        }
    }
    if shift > 0 {
        let hits = |c: usize| {
            samples
                .iter()
                .filter(|(sc, y)| {
                    *sc == c && y + shift < end && same_cell(cell(b, c, *y), cell(a, c, y + shift))
                })
                .count()
        };
        let moved = |y: &u32| {
            (0..cells).any(|c| {
                let old = cell(a, c, *y);
                has_detail(old)
                    && !same_cell(old, cell(b, c, *y))
                    && same_cell(old, cell(b, c, y - shift))
            })
        };
        let first = (shift..end).find(&moved);
        let last = (shift..end).rev().find(&moved);
        if let (Some(first), Some(last)) = (first, last) {
            let hits: Vec<usize> = (0..cells).map(hits).collect();
            if kept <= hits.iter().sum::<usize>() * step {
                return Motion::Up(
                    shift,
                    Region {
                        rows: first - shift..last + 1,
                        cols: hits.iter().map(|n| *n > 0).collect(),
                    },
                );
            }
        }
    }
    // Nothing scrolled, but a clock, a caret or a fading scrollbar may have changed.
    if changed * 16 < cells * a.h as usize || (kept > 0 && kept * 10 >= seen) {
        Motion::Still
    } else {
        Motion::Lost
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Push {
    /// The frame extended the picture by this many rows.
    Added(u32),
    /// The content did not move: the end of the scrollable area was reached.
    Same,
    /// The frame moved but the overlap with the previous one could not be found.
    NoOverlap,
}

/// Stitches successive frames of a vertically scrolled view into one tall picture. What stays
/// put appears once: the top of the first frame above the content, the bottom of the last frame
/// (status bar, fixed footer) below it.
pub struct Stitcher {
    out: Shot,
    last: Shot,
    /// The part that scrolls, as first seen moving; what is below its rows is fixed.
    region: Option<Region>,
}

impl Stitcher {
    pub fn new(first: Shot) -> Self {
        Self {
            out: first.clone(),
            last: first,
            region: None,
        }
    }

    pub fn height(&self) -> u32 {
        self.out.h
    }

    pub fn push(&mut self, frame: Shot) -> Push {
        let (shift, now) = match motion(&self.last, &frame, self.region.as_ref()) {
            Motion::Still => return Push::Same,
            Motion::Lost => return Push::NoOverlap,
            Motion::Up(shift, now) => (shift, now),
        };
        let top = now.rows.start;
        let bottom = self.region.as_ref().unwrap_or(&now).rows.end;
        if shift >= bottom {
            return Push::NoOverlap;
        }
        if self.region.is_none() {
            self.region = Some(now);
            self.out.h = bottom;
            self.out
                .rgba
                .truncate(bottom as usize * self.out.w as usize * 4);
        }
        let row = frame.w as usize * 4;
        let start = self.out.rgba.len();
        self.out
            .rgba
            .extend_from_slice(&frame.rgba[(bottom - shift) as usize * row..bottom as usize * row]);
        self.out.h += shift;
        blank_fixed_columns(&self.last, &frame, top..bottom, &mut self.out.rgba[start..]);
        self.last = frame;
        Push::Added(shift)
    }

    pub fn finish(mut self) -> Shot {
        if let Some(region) = &self.region {
            let bottom = region.rows.end;
            let rest = bottom as usize * self.last.w as usize * 4;
            self.out.rgba.extend_from_slice(&self.last.rgba[rest..]);
            self.out.h += self.last.h - bottom;
        }
        self.out
    }
}

/// A sidebar that does not scroll is complete in the first frame; in the rows added below it only
/// its background continues, instead of a repeated slice of it. `moving` are the scrolling rows.
fn blank_fixed_columns(a: &Shot, b: &Shot, moving: std::ops::Range<u32>, added: &mut [u8]) {
    let row = a.w as usize * 4;
    let rows = added.len() / row;
    let (top, bottom) = (moving.start as usize, moving.end as usize);
    for x in (0..row).step_by(4) {
        let px = |s: &[u8], y: usize| -> [u8; 4] {
            let i = y * row + x;
            [s[i], s[i + 1], s[i + 2], s[i + 3]]
        };
        let first = px(added, 0);
        // Evenly spaced content (bullets, checkboxes) also looks still, but fits the shift.
        let scrolls = |y: usize| !differs(&px(&a.rgba, y + rows), &px(&b.rgba, y));
        if (1..rows).all(|y| px(added, y) == first)
            || (top..bottom).any(|y| differs(&px(&a.rgba, y), &px(&b.rgba, y)))
            || (top..bottom.saturating_sub(rows)).all(scrolls)
        {
            continue;
        }
        let mut seen = std::collections::HashMap::new();
        for y in 0..rows {
            *seen.entry(px(added, y)).or_insert(0u32) += 1;
        }
        let back = seen
            .into_iter()
            .max_by_key(|(color, n)| (*n, *color))
            .map_or(first, |(color, _)| color);
        for line in added.chunks_exact_mut(row) {
            line[x..x + 4].copy_from_slice(&back);
        }
    }
}

// ---------- encoders ----------

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Format {
    Png,
    Jpeg,
    Bmp,
    Gif,
    Tiff,
    Pdf,
}

impl Format {
    #[cfg(test)]
    pub const ALL: [Format; 6] = [
        Format::Png,
        Format::Jpeg,
        Format::Bmp,
        Format::Gif,
        Format::Tiff,
        Format::Pdf,
    ];
    pub fn ext(self) -> &'static str {
        match self {
            Format::Png => "png",
            Format::Jpeg => "jpg",
            Format::Bmp => "bmp",
            Format::Gif => "gif",
            Format::Tiff => "tif",
            Format::Pdf => "pdf",
        }
    }
    pub fn from_ext(e: &str) -> Option<Format> {
        match e.to_ascii_lowercase().as_str() {
            "png" => Some(Format::Png),
            "jpg" | "jpeg" => Some(Format::Jpeg),
            "bmp" => Some(Format::Bmp),
            "gif" => Some(Format::Gif),
            "tif" | "tiff" => Some(Format::Tiff),
            "pdf" => Some(Format::Pdf),
            _ => None,
        }
    }
}

pub fn encode_jpeg(s: &Shot, quality: u8) -> Result<Vec<u8>, String> {
    let f = s.flatten([255, 255, 255]);
    let mut rgb = Vec::with_capacity((f.w * f.h * 3) as usize);
    for p in f.rgba.chunks_exact(4) {
        rgb.extend_from_slice(&p[..3]);
    }
    let mut out = Vec::new();
    let mut enc =
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, quality.clamp(1, 100));
    enc.encode(&rgb, f.w, f.h, image::ExtendedColorType::Rgb8)
        .map_err(|e| e.to_string())?;
    Ok(out)
}

pub fn encode(s: &Shot, fmt: Format, jpeg_quality: u8) -> Result<Vec<u8>, String> {
    if s.is_empty() {
        return Err("Imagem vazia".into());
    }
    match fmt {
        Format::Jpeg => encode_jpeg(s, jpeg_quality),
        Format::Pdf => make_pdf(s, jpeg_quality),
        _ => {
            let flat;
            let src = if fmt == Format::Bmp {
                flat = s.flatten([255, 255, 255]);
                &flat
            } else {
                s
            };
            let img = image::RgbaImage::from_raw(src.w, src.h, src.rgba.clone())
                .ok_or("Buffer inválido")?;
            let f = match fmt {
                Format::Png => image::ImageFormat::Png,
                Format::Bmp => image::ImageFormat::Bmp,
                Format::Gif => image::ImageFormat::Gif,
                Format::Tiff => image::ImageFormat::Tiff,
                _ => unreachable!(),
            };
            let mut cur = Cursor::new(Vec::new());
            img.write_to(&mut cur, f).map_err(|e| e.to_string())?;
            Ok(cur.into_inner())
        }
    }
}

pub fn decode(bytes: &[u8]) -> Result<Shot, String> {
    let img = image::load_from_memory(bytes)
        .map_err(|e| e.to_string())?
        .to_rgba8();
    Ok(Shot {
        w: img.width(),
        h: img.height(),
        rgba: img.into_raw(),
    })
}

/// One-page PDF with the picture embedded as a JPEG (DCT) stream. Page = image size at 96 dpi.
pub fn make_pdf(s: &Shot, quality: u8) -> Result<Vec<u8>, String> {
    let jpg = encode_jpeg(s, quality)?;
    let pw = s.w as f32 * 72.0 / 96.0;
    let ph = s.h as f32 * 72.0 / 96.0;
    let mut out: Vec<u8> = Vec::new();
    let mut offs: Vec<usize> = Vec::new();
    out.extend_from_slice(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");
    fn obj(out: &mut Vec<u8>, offs: &mut Vec<usize>, body: &[u8]) {
        offs.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n", offs.len()).as_bytes());
        out.extend_from_slice(body);
        out.extend_from_slice(b"\nendobj\n");
    }
    obj(&mut out, &mut offs, b"<< /Type /Catalog /Pages 2 0 R >>");
    obj(
        &mut out,
        &mut offs,
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
    );
    obj(
        &mut out,
        &mut offs,
        format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {pw:.2} {ph:.2}] /Resources << /XObject << /Im0 4 0 R >> >> /Contents 5 0 R >>"
        )
        .as_bytes(),
    );
    let mut img = format!(
        "<< /Type /XObject /Subtype /Image /Width {} /Height {} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length {} >>\nstream\n",
        s.w,
        s.h,
        jpg.len()
    )
    .into_bytes();
    img.extend_from_slice(&jpg);
    img.extend_from_slice(b"\nendstream");
    obj(&mut out, &mut offs, &img);
    let content = format!("q {pw:.2} 0 0 {ph:.2} 0 0 cm /Im0 Do Q");
    obj(
        &mut out,
        &mut offs,
        format!(
            "<< /Length {} >>\nstream\n{}\nendstream",
            content.len(),
            content
        )
        .as_bytes(),
    );
    let xref = out.len();
    out.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", offs.len() + 1).as_bytes());
    for o in &offs {
        out.extend_from_slice(format!("{:010} 00000 n \n", o).as_bytes());
    }
    out.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{}\n%%EOF\n",
            offs.len() + 1,
            xref
        )
        .as_bytes(),
    );
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gradient(w: u32, h: u32, off: u32) -> Shot {
        let mut s = Shot::new(w, h);
        for y in 0..h {
            for x in 0..w {
                let v = (y + off) * 7 + x * 3;
                s.set(
                    x,
                    y,
                    [
                        (v % 251) as u8,
                        ((v * 5) % 241) as u8,
                        ((v * 11) % 239) as u8,
                        255,
                    ],
                );
            }
        }
        s
    }

    #[test]
    fn crop_clamps() {
        let s = gradient(10, 10, 0);
        let c = s.crop(-5, -5, 8, 8).unwrap();
        assert_eq!((c.w, c.h), (3, 3));
        assert!(s.crop(20, 20, 5, 5).is_none());
    }

    #[test]
    fn rotate_roundtrip() {
        let s = gradient(7, 5, 0);
        assert_eq!(s.rotate90(true).rotate90(false).rgba, s.rgba);
        assert_eq!(s.flip(true).flip(true).rgba, s.rgba);
    }

    #[test]
    fn stitch_finds_shift() {
        let a = gradient(40, 60, 0);
        let b = gradient(40, 60, 25);
        let mut st = Stitcher::new(a);
        assert_eq!(st.push(b), Push::Added(25));
        assert_eq!(st.finish().rgba, gradient(40, 85, 0).rgba);
    }

    #[test]
    fn stitch_stops_at_end() {
        let a = gradient(40, 60, 0);
        let mut st = Stitcher::new(a.clone());
        assert_eq!(st.push(a), Push::Same);
    }

    /// A page of near-identical text lines (only a small "number" block differs per line).
    fn text_page(lines: u32) -> Shot {
        let line_h = 12;
        let mut s = Shot::filled(200, lines * line_h, [30, 30, 30, 255]);
        for l in 0..lines {
            for r in 0..8 {
                for x in 40..170 {
                    if (x / 3 + r) % 2 == 0 {
                        s.set(x, l * line_h + 2 + r, [220, 220, 220, 255]);
                    }
                }
                for x in 10..30 {
                    let on = ((l * 7 + x * 13 + r * 5) ^ l) % 3 == 0;
                    if on {
                        s.set(x, l * line_h + 2 + r, [255, 200, 0, 255]);
                    }
                }
            }
        }
        s
    }

    #[test]
    fn stitch_rebuilds_repetitive_page_despite_caret_noise() {
        let page = text_page(40);
        let view_h = 120;
        let step = 36; // three lines
        let mut st = Stitcher::new(page.crop(0, 0, 200, view_h as i32).unwrap());
        let mut y = step;
        while y + view_h <= page.h {
            let mut f = page.crop(0, y as i32, 200, view_h as i32).unwrap();
            f.set(10, 30, [255, 255, 255, 255]); // blinking caret, scrolled away afterwards
            f.set(10, 31, [255, 255, 255, 255]);
            assert_eq!(st.push(f), Push::Added(step));
            y += step;
        }
        assert_eq!(
            st.finish().rgba,
            page.crop(0, 0, 200, (y - step + view_h) as i32)
                .unwrap()
                .rgba
        );
    }

    #[test]
    fn stitch_survives_overlay_scrollbar_inside_the_region() {
        let page = text_page(40);
        let view = |y: u32, bar: Option<u32>| {
            let mut f = page.crop(0, y as i32, 200, 120).unwrap();
            if let Some(top) = bar {
                for by in top..top + 40 {
                    for x in 100..108 {
                        f.set(x, by, [90, 120, 200, 255]);
                    }
                }
            }
            f
        };
        let mut st = Stitcher::new(view(0, None));
        assert_eq!(st.push(view(36, Some(10))), Push::Added(36));
        assert_eq!(st.push(view(72, Some(22))), Push::Added(36));
        // the bar fading out is not movement
        assert_eq!(st.push(view(72, None)), Push::Same);
    }

    /// A browser-like window: fixed title and status rows, a fixed sidebar with text, a floating
    /// button and an animated icon around a scrolling page.
    #[test]
    fn stitch_keeps_fixed_window_parts_once() {
        let page = text_page(80);
        let ink = [250, 90, 90, 255];
        let frame = |y: u32, tick: u32| {
            let mut f = Shot::filled(300, 260, [50, 50, 60, 255]);
            for x in (4..90).step_by(3) {
                for line in (45..230).step_by(15) {
                    f.set(x, line, ink); // sidebar
                }
                f.set(x, 10, ink); // title
                f.set(x, 250, ink); // status bar
            }
            for py in 0..200 {
                for px in 0..200 {
                    f.set(100 + px, 40 + py, page.px(px, y + py));
                }
            }
            for i in 0..100 {
                f.set(270 + i % 10, 200 + i / 10, ink); // floating button
                f.set(280 + i % 10, 5 + i / 10, [tick as u8 * 60, 0, 0, 255]);
            }
            f
        };
        let mut st = Stitcher::new(frame(0, 0));
        assert_eq!(st.push(frame(0, 1)), Push::Same, "only the icon moved");
        for i in 1..=5 {
            assert_eq!(st.push(frame(i * 96, i % 4)), Push::Added(96));
        }
        let out = st.finish();
        assert_eq!(out.h, 260 + 5 * 96);
        let count = |x: u32| (0..out.h).filter(|y| out.px(x, *y) == ink).count();
        assert_eq!(count(4), 15, "title, sidebar and status bar appear once");
        for y in 0..200 + 5 * 96 {
            assert_eq!(out.px(120, 40 + y), page.px(20, y), "page row {y}");
        }
    }

    /// A wide video or banner at the end of the page must neither hide the last step nor keep
    /// the capture going at the end of the page.
    #[test]
    fn stitch_reaches_the_end_beside_a_large_animation() {
        let mut page = text_page(60);
        let cut = page.h - 50;
        let frame = |page: &mut Shot, y: u32, tick: u32| {
            for py in cut..page.h {
                for px in 0..160 {
                    let v = (px * 7 + py * 13 + tick * 91) ^ (px * py + tick * 57);
                    page.set(px, py, [v as u8, (v * 3) as u8, (v * 5) as u8, 255]);
                }
            }
            page.crop(0, y as i32, 200, 160).unwrap()
        };
        let mut st = Stitcher::new(frame(&mut page, 0, 0));
        let mut y = 0;
        while y < page.h - 160 {
            let d = (page.h - 160 - y).min(72);
            y += d;
            assert_eq!(st.push(frame(&mut page, y, y)), Push::Added(d), "at {y}");
        }
        assert_eq!(st.push(frame(&mut page, y, 5000)), Push::Same);
        assert_eq!(st.finish().h, page.h);
    }

    #[test]
    fn polygon_mask_triangle() {
        let s = Shot::filled(20, 20, [10, 20, 30, 255]);
        let m = mask_polygon(&s, &[(2.0, 2.0), (18.0, 2.0), (2.0, 18.0)]).unwrap();
        assert_eq!(m.px(1, 1)[3], 255);
        assert_eq!(m.px(m.w - 1, m.h - 1)[3], 0);
    }

    #[test]
    fn encoders_roundtrip() {
        let s = gradient(33, 21, 3);
        for f in Format::ALL {
            let b = encode(&s, f, 90).unwrap();
            assert!(!b.is_empty(), "{f:?}");
            if f != Format::Pdf {
                let d = decode(&b).unwrap();
                assert_eq!((d.w, d.h), (33, 21), "{f:?}");
            } else {
                assert!(b.starts_with(b"%PDF-1.4"));
                assert!(b.ends_with(b"%%EOF\n"));
            }
        }
        let png = decode(&encode(&s, Format::Png, 90).unwrap()).unwrap();
        assert_eq!(png.rgba, s.rgba);
    }

    #[test]
    fn pixelate_blocks_equal() {
        let mut s = gradient(16, 16, 0);
        s.pixelate(0, 0, 16, 16, 8);
        assert_eq!(s.px(0, 0), s.px(7, 7));
        assert_ne!(s.px(0, 0), s.px(8, 8));
    }

    #[test]
    fn expand_and_resize() {
        let s = gradient(10, 10, 0);
        let e = s.expand(2, 3, 4, 5, [1, 2, 3, 255]);
        assert_eq!((e.w, e.h), (16, 18));
        assert_eq!(e.px(2, 3), s.px(0, 0));
        assert_eq!(s.resize(5, 5).w, 5);
    }
}
