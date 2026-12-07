![Laravel Rust Demio](banners/laravel-rust-demio.png)

# Laravel Rust Demio

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-demio?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-demio/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-demio/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-demio/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-demio?style=flat-square)](LICENSE.md)

[Demio](https://www.demio.com/) API v1 client for [Laravel for Rust](https://laravel.com/rust): webinar events and dates, registrations and participants.

Rust port of [jeffersongoncalves/laravel-demio](https://github.com/jeffersongoncalves/laravel-demio). The PHP package logs and returns `null` (or `[]`) on failure and throws only on 401; here every failure is an `Err`, with `DemioError::Authentication` for 401.

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.

## Installation

```toml
[dependencies]
laravel-rust-demio = { git = "https://github.com/jeffersongoncalves/laravel-rust-demio" }
```

```rust
providers.add(laravel_rust_demio::DemioServiceProvider);
```

| Env | Default | |
|---|---|---|
| `DEMIO_API_KEY` | empty | Sent as `Api-Key` |
| `DEMIO_API_SECRET` | empty | Sent as `Api-Secret` |
| `DEMIO_BASE_URL` | `https://my.demio.com/api/v1` | |
| `DEMIO_TIMEOUT` | `8` | Seconds |

## Usage

```rust
use laravel::container::Inject;
use laravel_rust_demio::{Demio, Registration};

async fn signup(demio: Inject<Demio>) -> laravel::Result<()> {
    let upcoming = demio.events(Some("upcoming")).await?;
    let joined = demio
        .register(&Registration {
            event_id: "123456".into(),
            name: "Ann".into(),
            email: "ann@acme.com".into(),
            ..Registration::default()
        })
        .await?;
    let join_link = joined["join_link"].as_str();
    Ok(())
}
```

Calls: `ping()`, `events(type)`, `event(id)`, `event_date(event, date)`, `register(&Registration)`, `participants(date)`. `events` and `participants` return a `Vec<Value>`; the rest the API's JSON. `get`/`post` reach any other endpoint.

## Errors

`Result<_, DemioError>`: `Authentication` (401), `Api { status, message, body }`, `Http(..)`.

## Testing

```bash
cargo test
```

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
