use laravel::config::Env;
use laravel::http::client;
use laravel::testing::prelude::*;
use laravel_rust_demio::{Demio, DemioConfig, DemioError, Registration};
use serde_json::{Value, json};

fn demio() -> Demio {
    Demio::new(DemioConfig {
        api_key: "key".into(),
        api_secret: "secret".into(),
        ..DemioConfig::default()
    })
}

fn app() -> Application {
    Application::configure()
        .replace_env(Env::default())
        .create()
}

#[tokio::test]
async fn calls_the_api() {
    app()
        .scope(async || {
            let http = client::fake()
                .with(
                    "my.demio.com/api/v1/events*",
                    json!({ "0": { "id": 1 }, "1": { "id": 2 } }),
                )
                .with("*", json!({ "join_link": "https://my.demio.com/join/x" }));
            let demio = demio();
            let events = demio.events(Some("upcoming")).await?;
            assert_eq!(events.len(), 2);
            demio
                .register(&Registration {
                    event_id: "42".into(),
                    name: "Ann".into(),
                    email: "ann@acme.com".into(),
                    date_id: Some("7".into()),
                    ..Registration::default()
                })
                .await?;

            let sent = http.sent();
            assert_eq!(
                sent[0].url(),
                "https://my.demio.com/api/v1/events?type=upcoming"
            );
            assert_eq!(sent[0].header("api-key"), Some("key"));
            assert_eq!(sent[0].header("api-secret"), Some("secret"));
            assert_eq!(
                sent[1].json::<Value>().unwrap(),
                json!({ "id": "42", "name": "Ann", "email": "ann@acme.com", "date_id": "7" })
            );
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn errors() {
    app()
        .scope(async || {
            let _http = client::fake()
                .with("*/ping", client::response().status(401))
                .with(
                    "*",
                    client::response()
                        .status(404)
                        .json(json!({ "message": "Event not found" })),
                );
            let demio = demio();
            assert!(matches!(
                demio.ping().await,
                Err(DemioError::Authentication)
            ));
            match demio.event("nope").await {
                Err(DemioError::Api {
                    status, message, ..
                }) => {
                    assert_eq!((status, message.as_str()), (404, "Event not found"));
                }
                other => panic!("{other:?}"),
            }
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}
