//! GIF89a 编码器：中位切分调色板量化 + 规范 LZW 压缩。
//! 纯手写实现，不依赖任何外部 crate。

use std::collections::HashMap;
use crate::capture::Frame;

// ============ 调色板量化（中位切分） ============

#[derive(Clone, Copy)]
struct Box {
    /// 指向排序后颜色列表的索引区间
    start: usize,
    end: usize,
}

/// 中位切分：把帧内出现的唯一颜色聚成最多 256 个调色板项
fn median_cut(pixels: &[(u8, u8, u8, u32)]) -> Vec<[u8; 3]> {
    // pixels: (r, g, b, count) 已按第一个通道预排序的“唯一颜色表”
    let mut colors: Vec<(u8, u8, u8, u32)> = pixels.to_vec();
    if colors.is_empty() { return vec![[0, 0, 0]]; }

    let mut boxes = vec![Box { start: 0, end: colors.len() }];

    while boxes.len() < 256 {
        // 选出可切分且像素权重最大的盒子
        let mut best: Option<(usize, u32)> = None;
        for (i, b) in boxes.iter().enumerate() {
            if b.end - b.start < 2 { continue; }
            let weight: u32 = colors[b.start..b.end].iter().map(|c| c.3).sum();
            if best.map_or(true, |(_, w)| weight > w) { best = Some((i, weight)); }
        }
        let Some((bi, _)) = best else { break };

        // 计算盒子内各通道的加权范围，选范围最大的通道切分
        let b = boxes[bi];
        let (mut rmin, mut rmax) = (255u32, 0u32);
        let (mut gmin, mut gmax) = (255u32, 0u32);
        let (mut bmin, mut bmax) = (255u32, 0u32);
        for &(r, g, bl, n) in &colors[b.start..b.end] {
            rmin = rmin.min(r as u32); rmax = rmax.max(r as u32);
            gmin = gmin.min(g as u32); gmax = gmax.max(g as u32);
            bmin = bmin.min(bl as u32); bmax = bmax.max(bl as u32);
        }
        let ranges = [(rmax - rmin, 0), (gmax - gmin, 1), (bmax - bmin, 2)];
        let axis = ranges.iter().max_by_key(|x| x.0).unwrap().1;

        // 沿选定通道排序切片
        colors[b.start..b.end].sort_by_key(|c| match axis { 0 => c.0, 1 => c.1, _ => c.2 });

        // 按累计像素权重找中位切分点
        let total: u32 = colors[b.start..b.end].iter().map(|c| c.3).sum();
        let mut acc = 0u32;
        let mut split = b.start + 1;
        for (i, c) in colors[b.start..b.end].iter().enumerate() {
            acc += c.3;
            if acc * 2 >= total { split = b.start + i + 1; break; }
        }
        if split >= b.end { split = b.end - 1; }
        if split <= b.start { split = b.start + 1; }

        boxes[bi] = Box { start: b.start, end: split };
        boxes.push(Box { start: split, end: b.end });
    }

    // 每个盒子的加权平均色作为调色板项
    let mut palette = Vec::with_capacity(boxes.len());
    for b in &boxes {
        let (mut r, mut g, mut bl, mut n) = (0u64, 0u64, 0u64, 0u64);
        for &(cr, cg, cb, cn) in &colors[b.start..b.end] {
            r += cr as u64 * cn as u64; g += cg as u64 * cn as u64;
            bl += cb as u64 * cn as u64; n += cn as u64;
        }
        if n == 0 { n = 1; }
        palette.push([(r / n) as u8, (g / n) as u8, (bl / n) as u8]);
    }
    palette
}

/// 把一帧 BGRA 图像量化为调色板 + 索引数组
pub fn quantize(frame: &Frame) -> (Vec<[u8; 3]>, Vec<u8>) {
    // 1) 颜色直方图
    let mut map: HashMap<(u8, u8, u8), u32> = HashMap::new();
    for px in frame.pixels.chunks_exact(4) {
        *map.entry((px[2], px[1], px[0])).or_insert(0) += 1; // 存 RGB
    }

    // 2) 唯一颜色列表（按 R 预排序，供中位切分稳定工作）
    let mut unique: Vec<(u8, u8, u8, u32)> = map.into_iter().map(|((r, g, b), n)| (r, g, b, n)).collect();
    unique.sort_by_key(|c| c.0);

    let palette = median_cut(&unique);

    // 3) 每个唯一颜色找最近调色板项（建立缓存表）
    let mut nearest: HashMap<(u8, u8, u8), u8> = HashMap::new();
    let mut indices = Vec::with_capacity((frame.width * frame.height) as usize);
    for px in frame.pixels.chunks_exact(4) {
        let key = (px[2], px[1], px[0]);
        let idx = *nearest.entry(key).or_insert_with(|| {
            let (r, g, b) = (px[2] as i32, px[1] as i32, px[0] as i32); // BGRA -> RGB
            let mut best = 0u8; let mut best_d = i32::MAX;
            for (i, p) in palette.iter().enumerate() {
                let dr = r - p[0] as i32; let dg = g - p[1] as i32; let db = b - p[2] as i32;
                let d = dr * dr + dg * dg + db * db;
                if d < best_d { best_d = d; best = i as u8; }
            }
            best
        });
        indices.push(idx);
    }
    (palette, indices)
}

// ============ LZW 压缩（GIF 变体） ============

struct LzwWriter {
    out: Vec<u8>,
    buf: u64,
    cnt: u32,
    code_size: u32,
}

impl LzwWriter {
    fn new() -> Self { Self { out: Vec::new(), buf: 0, cnt: 0, code_size: 9 } }

    fn emit(&mut self, code: u32) {
        self.buf |= (code as u64) << self.cnt;
        self.cnt += self.code_size;
        while self.cnt >= 8 {
            self.out.push((self.buf & 0xFF) as u8);
            self.buf >>= 8;
            self.cnt -= 8;
        }
    }

    fn finish(mut self) -> Vec<u8> {
        if self.cnt > 0 {
            self.out.push((self.buf & 0xFF) as u8);
        }
        self.out
    }
}

const CLEAR: u32 = 256;
const EOI: u32 = 257;

/// 对索引流做 LZW 压缩（min code size = 8）
fn lzw_encode(indices: &[u8]) -> Vec<u8> {
    let mut w = LzwWriter::new();
    w.emit(CLEAR);

    let mut dict: HashMap<(u32, u8), u32> = HashMap::with_capacity(4096);
    let mut next: u32 = 258;

    if let Some(&first) = indices.first() {
        let mut cur = first as u32;
        for &k in &indices[1..] {
            if let Some(&c) = dict.get(&(cur, k)) {
                cur = c;
            } else {
                w.emit(cur);
                if next < 4096 {
                    dict.insert((cur, k), next);
                    next += 1;
                    // GIF 标准（与 giflib 解码器一致）：插入的条目值超出当前位宽可表达范围后
                    // 才升位，即 next（下一个空闲码值）> 1<<bits 时，后续代码用更宽位输出
                    if next > (1 << w.code_size) && w.code_size < 12 {
                        w.code_size += 1;
                    }
                } else {
                    // 字典满：发出 CLEAR 并重置
                    w.emit(CLEAR);
                    dict.clear();
                    next = 258;
                    w.code_size = 9;
                }
                cur = k as u32;
            }
        }
        w.emit(cur);
    }
    w.emit(EOI);
    w.finish()
}

// ============ GIF89a 组装 ============

fn put_u16(v: &mut Vec<u8>, x: u16) { v.extend_from_slice(&x.to_le_bytes()); }

/// 把调色板尺寸补齐为 2 的幂（GIF 色表要求）
fn padded_palette(palette: &[[u8; 3]]) -> (Vec<[u8; 3]>, usize) {
    let mut bits: usize = 1;
    while (1usize << bits) < palette.len() { bits += 1; }
    let mut p: Vec<[u8; 3]> = palette.to_vec();
    p.resize(1 << bits, [0, 0, 0]);
    (p, bits)
}

/// 编码整段动画：每帧使用独立局部调色板（质量最优）
pub struct GifBuilder {
    width: u16,
    height: u16,
    out: Vec<u8>,
}

impl GifBuilder {
    pub fn new(width: u32, height: u32) -> Self {
        let mut out = Vec::new();
        out.extend_from_slice(b"GIF89a");
        put_u16(&mut out, width as u16);
        put_u16(&mut out, height as u16);
        // 无全局色表；颜色分辨率 8 位
        out.push(0x70);
        out.push(0); // 背景色索引
        out.push(0); // 像素宽高比
        Self { width: width as u16, height: height as u16, out }
    }

    /// delay_cs：本帧显示时长（百分之一秒）
    pub fn add_frame(&mut self, frame: &Frame, delay_cs: u16) -> Result<(), String> {
        if frame.width as u16 != self.width || frame.height as u16 != self.height {
            return Err(format!("帧尺寸不匹配: {}x{} != {}x{}", frame.width, frame.height, self.width, self.height));
        }
        let (palette, indices) = quantize(frame);
        let (palette, bits) = padded_palette(&palette);

        // 图形控制扩展：disposal=1（保留），无透明
        self.out.extend_from_slice(&[0x21, 0xF9, 0x04, 0x04]);
        put_u16(&mut self.out, delay_cs);
        self.out.extend_from_slice(&[0x00, 0x00]);

        // 图像描述符 + 局部色表
        self.out.push(0x2C);
        put_u16(&mut self.out, 0);
        put_u16(&mut self.out, 0);
        put_u16(&mut self.out, self.width);
        put_u16(&mut self.out, self.height);
        self.out.push(0x80 | ((bits as u8) - 1)); // 局部色表标志 + 尺寸
        for p in &palette { self.out.extend_from_slice(p); }

        // LZW 数据（min code size = 8）
        self.out.push(8);
        let data = lzw_encode(&indices);
        for chunk in data.chunks(255) {
            self.out.push(chunk.len() as u8);
            self.out.extend_from_slice(chunk);
        }
        self.out.push(0); // 数据块终止
        Ok(())
    }

    pub fn finish(mut self) -> Vec<u8> {
        self.out.push(0x3B); // trailer
        self.out
    }
}