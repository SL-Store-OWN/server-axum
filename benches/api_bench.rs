//! Performance benchmarks

use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId};
use sl_store_own::security::{
    path_traversal::validate_path,
    input_validation::{
        sanitize_html, sanitize_sql, validate_email, validate_url,
        validate_pagination, validate_price_cents, validate_quantity,
        validate_uuid, generate_csp_nonce,
    },
};
use std::path::Path;

fn bench_path_traversal(c: &mut Criterion) {
    let base_dir = std::path::Path::new("/safe/base");

    c.bench_function("path_traversal_valid", |b| {
        b.iter(|| {
            validate_path(std::path::Path::new("/safe/base"), "subdir/file.txt")
        })
    });

    c.bench_function("path_traversal_invalid", |b| {
        b.iter(|| {
            validate_path(std::path::Path::new("/safe/base"), "../etc/passwd")
        })
    });
}

fn bench_html_sanitization(c: &mut Criterion) {
    let html_short = "<p>Hello world</p>";
    let html_long = "<div>".repeat(100) + "Content" + &"</div>".repeat(100);

    c.bench_function("html_sanitize_short", |b| {
        b.iter(|| sl_store_own::security::input_validation::sanitize_html("<p>Hello world</p>"))
    });

    c.bench_function("html_sanitize_long", |b| {
        b.iter(|| sl_store_own::security::input_validation::sanitize_html(&"<div>".repeat(100) + "Content" + &"</div>".repeat(100)))
    });
}

fn bench_sql_sanitization(c: &mut Criterion) {
    c.bench_function("sql_sanitize", |b| {
        b.iter(|| sl_store_own::security::input_validation::sanitize_sql("O'Reilly; DROP TABLE users;"))
    });
}

fn bench_email_validation(c: &mut Criterion) {
    c.bench_function("validate_email_valid", |b| {
        b.iter(|| sl_store_own::security::input_validation::validate_email("user@example.com"))
    });

    c.bench_function("validate_email_invalid", |b| {
        b.iter(|| sl_store_own::security::input_validation::validate_email("invalid-email"))
    });
}

fn bench_url_validation(c: &mut Criterion) {
    c.bench_function("validate_url_valid", |b| {
        b.iter(|| sl_store_own::security::input_validation::validate_url("https://example.com/path?query=value"))
    });
}

fn bench_pagination_validation(c: &mut Criterion) {
    c.bench_function("pagination_with_cursor", |b| {
        b.iter(|| sl_store_own::security::input_validation::validate_pagination(Some(20), Some("550e8400-e29b-41d4-a716-446655440000")))
    });

    c.bench_function("pagination_without_cursor", |b| {
        b.iter(|| sl_store_own::security::input_validation::validate_pagination(Some(10), None))
    });
}

fn bench_price_validation(c: &mut Criterion) {
    c.bench_function("validate_price", |b| {
        b.iter(|| sl_store_own::security::input_validation::validate_price_cents(1999))
    });
}

fn bench_quantity_validation(c: &mut Criterion) {
    c.bench_function("validate_quantity", |b| {
        b.iter(|| sl_store_own::security::input_validation::validate_quantity(5))
    });
}

fn bench_uuid_validation(c: &mut Criterion) {
    c.bench_function("validate_uuid_valid", |b| {
        b.iter(|| sl_store_own::security::input_validation::validate_uuid("550e8400-e29b-41d4-a716-446655440000"))
    });
}

fn bench_csp_nonce(c: &mut Criterion) {
    c.bench_function("generate_csp_nonce", |b| {
        b.iter(|| sl_store_own::security::input_validation::generate_csp_nonce())
    });
}

fn bench_html_sanitization_scaling(c: &mut Criterion) {
    let mut group = c.benchmark_group("html_sanitization_scaling");

    for size in [100, 1000, 10000, 100000].iter() {
        let html = "<div>".repeat(*size / 5) + "Content" + &"</div>".repeat(*size / 5);

        group.bench_with_input(BenchmarkId::from_parameter(size), &html, |b, html| {
            b.iter(|| sl_store_own::security::input_validation::sanitize_html(html))
        });
    }

    group.finish();
}

fn bench_password_hashing(c: &mut Criterion) {
    c.bench_function("hash_password", |b| {
        b.iter(|| {
            sl_store_own::auth::password::hash_password("SecurePass123!", 65536, 3, 4)
        })
    });

    c.bench_function("verify_password", |b| {
        let hash = sl_store_own::auth::password::hash_password("SecurePass123!", 65536, 3, 4).unwrap();
        b.iter(|| sl_store_own::auth::password::verify_password("SecurePass123!", &hash))
    });
}

fn bench_jwt_operations(c: &mut Criterion) {
    // Would require JWT keys setup
    // Skipped for now
}

criterion_group!(
    benches,
    bench_path_traversal,
    bench_html_sanitization,
    bench_sql_sanitization,
    bench_email_validation,
    bench_url_validation,
    bench_pagination_validation,
    bench_price_validation,
    bench_quantity_validation,
    bench_uuid_validation,
    bench_csp_nonce,
    bench_html_sanitization_scaling,
    bench_password_hashing,
);
criterion_main!(benches);