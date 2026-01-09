//! Benchmarks for message parsing

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use dronecan_analyzer::parser::MessageParser;
use dronecan_analyzer::protocol::CanFrame;
use std::time::Duration;

fn benchmark_single_frame_parsing(c: &mut Criterion) {
    c.bench_function("parse_single_frame", |b| {
        let mut parser = MessageParser::new(Duration::from_secs(1));
        let frame = CanFrame::new(0x10E54500, vec![0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x80]);
        
        b.iter(|| {
            let parsed = black_box(frame.clone()).parse().unwrap();
            let _ = parser.process_frame(parsed);
        });
    });
}

fn benchmark_frame_parsing_only(c: &mut Criterion) {
    c.bench_function("parse_can_frame", |b| {
        let frame = CanFrame::new(0x10E54500, vec![0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x80]);
        
        b.iter(|| {
            let _ = black_box(frame.clone()).parse();
        });
    });
}

criterion_group!(benches, benchmark_single_frame_parsing, benchmark_frame_parsing_only);
criterion_main!(benches);
