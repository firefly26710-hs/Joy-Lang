use std::env;
use std::fs::File;
use std::hint::black_box;
use std::io::Read;
use criterion::{criterion_group, criterion_main, Criterion, Throughput};
use inkwell::context::Context;
use comp::lexer::center::lex::Lexer;
use comp::llvm::codegen::Codegen;
use comp::parser::center::par::Parser;

fn bench_joyc(c : &mut Criterion){
    let source = std::fs::read_to_string("Test.joy")
        .expect("找不到 Test.joy 檔案");

    let mut input = String::with_capacity(source.len() + 4);
    input.push_str(&source);

    let mut group = c.benchmark_group("joyc_frontend");
    group.throughput(Throughput::Bytes(source.len() as u64));
    input.push_str("\n\0\0\0");



    group.bench_function("lex_and_parse", |b| {
        b.iter(|| {
            let src = black_box(input.clone());

            let mut lexer = Lexer::init(src, "main.joy".to_string());
            lexer.tokenize();
            let mut parser = Parser::init(lexer);
            let tree = parser.build_tree();
            black_box(tree)
        })
    });

    group.finish();

}
criterion_group!(benches, bench_joyc);
criterion_main!(benches);