use nest_core::{NestFactory, NestFactoryOptions, injector::instance_wrapper::InjectionToken};
use nestrs_typesense::{Client, Typesense, TypesenseModule, prelude::*};
use serde::{Deserialize, Serialize};

#[derive(Debug, Typesense, Serialize, Deserialize)]
#[typesense(collection_name = "nestrs_fixture")]
struct Fixture {
    label: String,
}

#[tokio::test]
#[ignore = "requires a dedicated disposable Typesense instance on loopback"]
async fn creates_collection_using_nest_injected_registry_client() {
    let endpoint = std::env::var("TYPESENSE_FIXTURE_URL").unwrap();
    assert!(
        endpoint
            .strip_prefix("http://127.0.0.1:")
            .and_then(|port| port.parse::<u16>().ok())
            .is_some()
    );
    let client = Client::builder()
        .nodes(vec![endpoint.as_str()])
        .api_key("nestrs-loopback-fixture")
        .build()
        .unwrap();
    let app = NestFactory::createApplicationContext(
        &TypesenseModule::register(client),
        NestFactoryOptions::default(),
    )
    .await
    .unwrap();
    let client = app
        .get(&InjectionToken::of::<Client>(), None)
        .unwrap()
        .one()
        .unwrap()
        .downcast::<Client>()
        .unwrap();
    client
        .collections()
        .create(Fixture::collection_schema())
        .await
        .unwrap();
    let collection = client.collection::<Fixture>();
    let documents = collection.documents();
    assert_eq!(
        documents
            .upsert(
                &Fixture {
                    label: "Tiếng Việt".into()
                },
                None
            )
            .await
            .unwrap()
            .label,
        "Tiếng Việt"
    );
    assert_eq!(collection.retrieve().await.unwrap().num_documents, 1);
    let results = documents
        .search(nestrs_typesense::models::SearchParameters {
            q: Some("*".into()),
            query_by: Some("label".into()),
            filter_by: Some("label:=`Tiếng Việt`".into()),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(results.found, Some(1));
    let results = documents
        .import_jsonl(
            "{\"id\":\"imported\",\"label\":\"test\"}\n{\"id\":\"invalid\"}\n",
            nestrs_typesense::models::ImportDocumentsParameters {
                return_id: Some(true),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    let lines: Vec<serde_json::Value> = results
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0]["success"], true);
    assert_eq!(lines[1]["success"], false);
    assert!(lines[1]["error"].is_string());
    collection.delete().await.unwrap();
    app.close(None).await.unwrap();
}
