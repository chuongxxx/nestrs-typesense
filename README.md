# NestRS Typesense

Use the Typesense organization’s [community-maintained Rust SDK](https://github.com/typesense/typesense-rust) (registry version 0.4.0) through Nest dependency injection. The crate re-exports the SDK as `sdk`, including its generated `sdk::legacy` API, so operations do not depend on this wrapper implementing them individually. Relevant protocol authority: [Typesense OpenAPI](https://github.com/typesense/typesense-api-spec) and [official JavaScript SDK](https://github.com/typesense/typesense-js). The Rust SDK is not a first-party supported client, and different server releases may support different endpoints.

Build an upstream `Client` with `Client::builder().nodes(...).api_key(...).build()?`. Import `TypesenseModule::register(client)`, then inject `Arc<Client>`. Use `register_async(AsyncModuleOptions<Client>)` to resolve settings through Nest. The SDK owns network options, multi-node routing and its retry policy.

Run the live regression only against a disposable loopback server with API key `nestrs-loopback-fixture`. It creates, indexes and deletes a dedicated fixture collection.

The pinned generated SDK (`typesense_codegen 0.30.0`, OpenAPI 30.0) exposes
79 operations in 14 API modules: analytics, collections, conversations,
curation sets, debug, documents, health, keys, natural-language models,
operations, presets, stemming, stopwords, and synonyms; collection aliases are
through the collection API. These operations are re-exported, not separately
ported or all independently tested. The live regression covers only the
template's core collection/search/import path; search relevance, distributed
failover, retry behavior, and other server versions are unverified.
