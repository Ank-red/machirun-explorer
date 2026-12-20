//! 汎用公文書 PDF 生成用の RGB キャンバスおよびフォントラスタライズ・折り返し描画キャッシュ。

use fontdue::Font;
use std::collections::HashMap;

/// RGB24 ピクセル配列を保持するオフライン描画キャンバス
pub(super) struct RgbCanvas {
    pub(super) width: i32,
    pub(super) height: i32,
    pub(super) data: Vec<u8>,
}

impl RgbCanvas {
    pub(super) fn new(width: u32, height: u32) -> Self {
        let len = (width as usize) * (height as usize) * 3;
        Self {
            width: width as i32,
            height: height as i32,
            data: vec![255u8; len],
        }
    }

    pub(super) fn blend_pixel(&mut self, x: i32, y: i32, color: [u8; 3], alpha: u8) {
        if alpha == 0 || x < 0 || y < 0 || x >= self.width || y >= self.height {
            return;
        }
        let idx = ((y as usize) * (self.width as usize) + (x as usize)) * 3;
        if alpha == 255 {
            self.data[idx] = color[0];
            self.data[idx + 1] = color[1];
            self.data[idx + 2] = color[2];
            return;
        }
        let a = u16::from(alpha);
        let inv = 255 - a;
        self.data[idx] = ((u16::from(color[0]) * a + u16::from(self.data[idx]) * inv) / 255) as u8;
        self.data[idx + 1] =
            ((u16::from(color[1]) * a + u16::from(self.data[idx + 1]) * inv) / 255) as u8;
        self.data[idx + 2] =
            ((u16::from(color[2]) * a + u16::from(self.data[idx + 2]) * inv) / 255) as u8;
    }

    pub(super) fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: [u8; 3]) {
        if w <= 0 || h <= 0 {
            return;
        }
        let x0 = x.max(0);
        let y0 = y.max(0);
        let x1 = (x + w).min(self.width);
        let y1 = (y + h).min(self.height);
        for py in y0..y1 {
            for px in x0..x1 {
                let idx = ((py as usize) * (self.width as usize) + (px as usize)) * 3;
                self.data[idx] = color[0];
                self.data[idx + 1] = color[1];
                self.data[idx + 2] = color[2];
            }
        }
    }

    pub(super) fn stroke_rect(
        &mut self,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        thickness: i32,
        color: [u8; 3],
    ) {
        self.fill_rect(x, y, w, thickness, color);
        self.fill_rect(x, y + h - thickness, w, thickness, color);
        self.fill_rect(x, y, thickness, h, color);
        self.fill_rect(x + w - thickness, y, thickness, h, color);
    }

    pub(super) fn draw_circle_outline(
        &mut self,
        cx: i32,
        cy: i32,
        radius: i32,
        thickness: i32,
        color: [u8; 3],
    ) {
        let outer = radius + thickness;
        let inner = (radius - thickness).max(0);
        let outer_sq = outer * outer;
        let inner_sq = inner * inner;
        for dy in -outer..=outer {
            for dx in -outer..=outer {
                let d2 = dx * dx + dy * dy;
                if d2 <= outer_sq && d2 >= inner_sq {
                    self.blend_pixel(cx + dx, cy + dy, color, 235);
                }
            }
        }
    }

    pub(super) fn blit_rgb_image(&mut self, x: i32, y: i32, img_w: i32, img_h: i32, rgb: &[u8]) {
        for iy in 0..img_h {
            let py = y + iy;
            if py < 0 || py >= self.height {
                continue;
            }
            for ix in 0..img_w {
                let px = x + ix;
                if px < 0 || px >= self.width {
                    continue;
                }
                let src = ((iy as usize) * (img_w as usize) + (ix as usize)) * 3;
                let dst = ((py as usize) * (self.width as usize) + (px as usize)) * 3;
                self.data[dst] = rgb[src];
                self.data[dst + 1] = rgb[src + 1];
                self.data[dst + 2] = rgb[src + 2];
            }
        }
    }
}

/// 文字単位でラスタライズ結果をメモ化するフォント描画キャッシュ
pub(super) struct GlyphCache<'a> {
    font: &'a Font,
    cache: HashMap<(char, u32), (fontdue::Metrics, Vec<u8>)>,
}

impl<'a> GlyphCache<'a> {
    pub(super) fn new(font: &'a Font) -> Self {
        Self {
            font,
            cache: HashMap::new(),
        }
    }

    fn get(&mut self, ch: char, px_key: u32) -> &(fontdue::Metrics, Vec<u8>) {
        self.cache
            .entry((ch, px_key))
            .or_insert_with(|| self.font.rasterize(ch, px_key as f32))
    }

    pub(super) fn measure_text(&mut self, text: &str, size_px: f32) -> f32 {
        let key = size_px.round().max(1.0) as u32;
        text.chars()
            .map(|ch| self.get(ch, key).0.advance_width)
            .sum()
    }

    /// 指定幅に収まらない長文を末尾「…」付きで安全にトリムする
    pub(super) fn truncate_to_width(
        &mut self,
        text: &str,
        size_px: f32,
        max_width_px: i32,
    ) -> String {
        let limit = max_width_px.max(40) as f32;
        if self.measure_text(text, size_px) <= limit {
            return text.to_string();
        }
        let ellipsis = "…";
        let ellipsis_w = self.measure_text(ellipsis, size_px);
        let target_w = (limit - ellipsis_w).max(0.0);
        let key = size_px.round().max(1.0) as u32;
        let mut acc = String::new();
        let mut used = 0.0f32;
        for ch in text.chars() {
            let adv = self.get(ch, key).0.advance_width;
            if used + adv > target_w {
                break;
            }
            acc.push(ch);
            used += adv;
        }
        acc.push_str(ellipsis);
        acc
    }

    pub(super) fn draw_text(
        &mut self,
        canvas: &mut RgbCanvas,
        text: &str,
        x: i32,
        top_y: i32,
        size_px: f32,
        color: [u8; 3],
    ) {
        let key = size_px.round().max(1.0) as u32;
        let baseline_y = top_y as f32 + size_px * 0.84;
        let mut cursor_x = x as f32;

        for ch in text.chars() {
            let (metrics, bitmap) = self.get(ch, key);
            if !ch.is_whitespace() && metrics.width > 0 && metrics.height > 0 {
                let gx0 = (cursor_x + metrics.xmin as f32).round() as i32;
                let gy0 = (baseline_y - metrics.height as f32 - metrics.ymin as f32).round() as i32;
                for row in 0..metrics.height {
                    for col in 0..metrics.width {
                        let alpha = bitmap[row * metrics.width + col];
                        if alpha > 0 {
                            canvas.blend_pixel(gx0 + col as i32, gy0 + row as i32, color, alpha);
                        }
                    }
                }
            }
            cursor_x += metrics.advance_width;
        }
    }

    pub(super) fn wrap_text(&mut self, text: &str, size_px: f32, max_width_px: i32) -> Vec<String> {
        let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
        let limit = (max_width_px.max(40)) as f32;
        let mut lines = Vec::new();

        for raw_line in normalized.split('\n') {
            if raw_line.is_empty() {
                lines.push(String::new());
                continue;
            }
            let mut current = String::new();
            let mut current_w = 0.0f32;
            let key = size_px.round().max(1.0) as u32;

            for ch in raw_line.chars() {
                let adv = self.get(ch, key).0.advance_width;
                if !current.is_empty() && current_w + adv > limit {
                    lines.push(current);
                    current = String::new();
                    current_w = 0.0;
                }
                current.push(ch);
                current_w += adv;
            }
            if !current.is_empty() {
                lines.push(current);
            }
        }

        if lines.is_empty() {
            lines.push(String::new());
        }
        lines
    }
}
