// Compile the installed components without exporting benchmark hooks to registry users.
#![allow(dead_code, unused_imports)]
use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;

#[path = "../src/components/button.rs"]
mod button;
#[path = "../src/components/code_block.rs"]
mod code_block;
#[path = "../src/components/copy_button.rs"]
mod copy_button;
#[path = "../src/components/floating.rs"]
mod floating;
#[path = "../src/components/tooltip.rs"]
mod tooltip;
mod markdown {
    pub fn render(source: &str) {
        std::hint::black_box(render_with_options(source, true));
    }
    include!("../src/components/markdown.rs");
}

fn render(c: &mut Criterion) {
    let code = include_str!("../src/live/sse.rs");
    c.bench_function("highlight Rust", |b| {
        b.iter(|| code_block::highlight("rust", black_box(code)))
    });
    let source = "## Results\n\n- **one**\n- two\n\n[More](https://example.com)\n\n".repeat(32);
    c.bench_function("stream Markdown in 64-byte chunks", |b| {
        b.iter(|| {
            for end in (64..source.len()).step_by(64) {
                markdown::render(black_box(&source[..end]));
            }
            markdown::render(black_box(&source));
        })
    });
}

criterion_group!(benches, render);
criterion_main!(benches);
