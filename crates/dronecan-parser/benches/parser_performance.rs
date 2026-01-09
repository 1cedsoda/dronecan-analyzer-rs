use criterion::{black_box, criterion_group, criterion_main, Criterion, Throughput};
use dronecan_core::{CanFrame, FrameId};
use dronecan_parser::MessageParser;

fn bench_parser_creation(c: &mut Criterion) {
    c.bench_function("parser_creation", |b| {
        b.iter(|| MessageParser::new())
    });
}

fn bench_single_frame_parsing(c: &mut Criterion) {
    let mut group = c.benchmark_group("single_frame_parsing");
    group.throughput(Throughput::Elements(1));
    
    let frame_id = FrameId::message(16, 341, 42).unwrap();
    let data = vec![1, 2, 3, 4, 5, 6, 7, 0xE0];
    let frame = CanFrame::new(frame_id, data, 1000).unwrap();
    
    group.bench_function("parse_frame", |b| {
        let mut parser = MessageParser::new();
        b.iter(|| {
            let _ = parser.parse_frame(black_box(frame.clone()));
        })
    });
    
    group.finish();
}

fn bench_multi_frame_parsing(c: &mut Criterion) {
    let mut group = c.benchmark_group("multi_frame_parsing");
    group.throughput(Throughput::Elements(100));
    
    // Generate 100 frames
    let frames: Vec<CanFrame> = (0..100)
        .map(|i| {
            let frame_id = FrameId::message(16, 341, 42).unwrap();
            let data = vec![i as u8, 2, 3, 4, 5, 6, 7, 0xE0];
            CanFrame::new(frame_id, data, 1000 + i * 100).unwrap()
        })
        .collect();
    
    group.bench_function("parse_100_frames", |b| {
        b.iter(|| {
            let mut parser = MessageParser::new();
            for frame in &frames {
                let _ = parser.parse_frame(black_box(frame.clone()));
            }
        })
    });
    
    group.finish();
}

criterion_group!(
    benches,
    bench_parser_creation,
    bench_single_frame_parsing,
    bench_multi_frame_parsing
);
criterion_main!(benches);
