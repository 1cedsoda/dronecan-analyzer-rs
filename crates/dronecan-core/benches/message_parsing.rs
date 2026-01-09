//! Benchmark for message parsing performance

use criterion::{black_box, criterion_group, criterion_main, Criterion, Throughput};
use dronecan_core::{CanFrame, FrameId};

fn bench_frame_creation(c: &mut Criterion) {
    let mut group = c.benchmark_group("frame_creation");
    
    group.bench_function("create_simple_frame", |b| {
        b.iter(|| {
            let id = FrameId::new(black_box(0x107D552A)).unwrap();
            let data = vec![0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x80];
            CanFrame::new(black_box(id), black_box(data))
        });
    });
    
    group.finish();
}

fn bench_frame_parsing(c: &mut Criterion) {
    let mut group = c.benchmark_group("frame_parsing");
    group.throughput(Throughput::Elements(1));
    
    group.bench_function("parse_frame_id", |b| {
        let id = FrameId::new(0x107D552A).unwrap();
        b.iter(|| {
            black_box(id.priority());
            black_box(id.source_node_id());
            black_box(id.message_type_id());
        });
    });
    
    group.finish();
}

fn bench_crc_calculation(c: &mut Criterion) {
    let mut group = c.benchmark_group("crc");
    
    let data = vec![0u8; 64];
    group.throughput(Throughput::Bytes(data.len() as u64));
    
    group.bench_function("crc16_64bytes", |b| {
        b.iter(|| {
            dronecan_core::transfer::crc16(black_box(&data))
        });
    });
    
    group.finish();
}

criterion_group!(benches, bench_frame_creation, bench_frame_parsing, bench_crc_calculation);
criterion_main!(benches);
