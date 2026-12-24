// Compile: rustc --edition=2021 -O frame_scan.rs
// Run: ./frame_scan   (PowerShell: .\frame_scan.exe)
use std::{hint::black_box, time::Instant};

fn count_dark(frame: &[u8]) -> usize {
    frame.iter().filter(|&&pixel| pixel < 32).count()
}

fn main() {
    let frames: Vec<_> = [(1920, 1080), (3840, 2160)].into_iter()
        .map(|(w,h)| {
            // Repeating 0..255 values. Exactly 1/8 of pixels fall below 32.
            let pixels: Vec<u8> = (0..w*h).map(|i| (i%256) as u8).collect();
            (w,h,pixels)
        }).collect();
    const BATCH: usize = 20;
    let mut samples = [Vec::new(), Vec::new()];
    for round in 0..36 {
        for step in 0..2 {
            let i = (round + step) % 2;
            let (w,h,pixels) = &frames[i];
            let start = Instant::now();
            let mut total = 0;
            for _ in 0..BATCH {
                total += black_box(count_dark(black_box(pixels.as_slice())));
            }
            let ms = start.elapsed().as_secs_f64() * 1000.0 / BATCH as f64;
            assert_eq!(total, BATCH * w * h / 8);
            if round >= 5 {
                samples[i].push(ms);
                println!("batch {}: {}x{} {:.6} ms/scan", round-4,w,h,ms);
            }
        }
    }
    for (i,(w,h,_)) in frames.iter().enumerate() {
        samples[i].sort_by(f64::total_cmp);
        println!("{}x{}: median {:.6} ms/scan, {} dark pixels",w,h,samples[i][15],w*h/8);
    }
}
