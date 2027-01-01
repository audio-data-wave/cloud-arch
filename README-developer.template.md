<!-- Template for <service>/README-developer.md. Replace <service> and delete the comments. -->

# <service>: developer guide

Run all commands from the `<service>/` folder.

## Run the unit tests

```sh
cargo test
```

Run a single test, or all tests whose name contains the given text:

```sh
cargo test <test_name>
```

<!-- Keep the section below only if the service exposes a REST API. -->

## OpenAPI documentation

Requires `python3` 3.13 or newer. The `scripts` symbolic link must point to `../scripts`.

Check that `docs/openapi.json` and `docs/openapi.md` match the REST API. `cargo test` also runs this test:

```sh
cargo test test_openapi_docs_match_api
```

Regenerate both files after every change to the REST API, then commit them. Never edit them by hand:

```sh
cargo test generate_openapi_docs -- --ignored
```

`generate_openapi_docs` is marked `#[ignore]`, so a plain `cargo test` never overwrites the files.
