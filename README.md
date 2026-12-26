# LumoAuth API clients — generated

This tree holds the **generated** LumoAuth API clients: nine languages,
produced from the server's OpenAPI 3 spec by the codegen pipeline that lives
in the server repository (`server/sdk-codegen/`). The spec
they were generated from is committed here as [`openapi.json`](./openapi.json)
(about 400 operations, including the AAuth agent, MCP authorization,
JIT permission, and AuthZEN `/api/v1/authz` surfaces).

**Do not edit anything under a language directory by hand** — the pipeline
regenerates with `rm -rf` and your change is gone. Fixes belong in the
server's OpenAPI annotations or in `server/sdk-codegen/configs/*.json`.

## Generated vs hand-maintained: which do I use?

LumoAuth ships two kinds of client, on purpose:

| | Hand-maintained SDKs | Generated clients (this repo) |
|---|---|---|
| **What** | Ergonomic, framework-native SDKs written by humans | Raw HTTP clients + typed models, machine-generated from the spec |
| **Where** | [`sdk-js/`](../sdk-js/) → the 8-package npm workspace: `@lumoauth/shared`, `@lumoauth/client`, `@lumoauth/backend`, `@lumoauth/express`, `@lumoauth/agent`, `@lumoauth/react`, `@lumoauth/nextjs`, `create-lumo-agent` · [`sdk-python/`](../sdk-python/) → `lumoauth` (PyPI, extras `[aauth]`/`[fastapi]`) · [`sdk-go/`](../sdk-go/) → `github.com/lumoauth/lumo-auth-go` · [`sdk-java/`](../sdk-java/) → `io.lumoauth:lumo-auth-java`, `io.lumoauth:lumo-auth-spring-boot-starter` · [`sdk-csharp/`](../sdk-csharp/) → `LumoAuth`, `LumoAuth.AspNetCore` · [`sdk-php/`](../sdk-php/) → `lumoauth/lumoauth`, `lumoauth/symfony-bundle`, `lumoauth/laravel` | `api-clients/<language>/` — `@lumoauth/api-client`, `lumoauth-api-client`, `io.lumoauth:lumoauth-api-client`, … |
| **Coverage** | The curated 20%: login flows, session/JWT verification, middleware, AAuth agent identity | The full 100% of the REST API, including every admin endpoint |
| **Ergonomics** | High — middleware for Express, FastAPI, Spring Boot, ASP.NET Core, Symfony and Laravel, sensible defaults | Low — one method per operation, you wire auth headers yourself |
| **When to use** | Building an app in JavaScript, Python, Go, Java, C# or PHP | Any other language; or full raw API coverage (admin automation, SCIM tooling, backoffice scripts) in any language |

**Rule of thumb:** if a hand-maintained SDK exists for your language, start
there; drop to the generated client when you need an endpoint it doesn't
wrap. In JavaScript and Python you don't even need a separate install for
that: the server-side SDKs expose the generated client as a built-in escape hatch —
`lumo.api.*` on `@lumoauth/backend` (which depends on `@lumoauth/api-client`)
and `client.api` on the Python `lumoauth` package (lazy-imports
`lumoauth-api-client`). Browser packages never ship the generated client.
Ruby, Rust and Swift have no hand-maintained SDK: the generated client is
all there is for them.

## Redirects, path parameters and errors

No client follows a redirect, because a redirect could send your credentials and the request body to another host.
An answer with a 3xx status is an API error.

This also holds for an HTTP client that you supply, with these exceptions:

- **C#**: turn off `AllowAutoRedirect` in the handler of an `HttpClient` that you supply.
- **Rust**: build your own `reqwest::Client` with `redirect(reqwest::redirect::Policy::none())`.
- **Swift**: on systems older than iOS 15, macOS 12, tvOS 15 and watchOS 8, refuse redirects in the delegate of
  your own `URLSession`.
- **TypeScript in a browser**: the browser follows redirects of `XMLHttpRequest` itself. Set
  `baseOptions: { adapter: 'fetch' }`, and do not use an API key in a browser.
- **Ruby**: do not add a middleware that follows redirects to the Faraday connection.

A path parameter must not be `.` or `..`. Each client refuses such a value before it sends the request.

The text of an error does not hold the URL path, the credentials or the request body, so you can log it. It can hold
the answer of the server. In TypeScript, Go and Swift, objects inside the error or beside it still hold data of the
request. Do not log those objects.

The README of each client has the details.

## The packages

| Language | Directory | Package | Version | Registry |
|---|---|---|---|---|
| TypeScript | `typescript/` | `@lumoauth/api-client` | 2.0.0 | npmjs.com |
| Python | `python/` | `lumoauth-api-client` | 2.0.0 | pypi.org |
| Go | `go/` | `github.com/lumoauth/api-clients/go/v2` | 2.0.0 | module proxy (git tag) |
| Java | `java/` | `io.lumoauth:lumoauth-api-client` | 2.0.0 | Maven Central |
| C# | `csharp/` | `LumoAuth.ApiClient` | 2.0.0 | nuget.org |
| Ruby | `ruby/` | `lumoauth_api_client` | 2.0.0 | rubygems.org (not published yet) |
| Rust | `rust/` | `lumoauth-api-client` | 2.0.0 | crates.io (not published yet) |
| Swift | `swift/` | `LumoAuthAPIClient` | 2.0.0 | SwiftPM (git tag) (not published yet) |
| PHP | `php/` | `lumoauth/api-client` | 2.0.0 | packagist.org (via the `LumoAuth/api-client-php` split mirror) |

All versions move in lockstep and are set in
`server/sdk-codegen/VERSION` (one file for all nine; the generator configs
carry no version). That file is right when this table is not. The SDK version is independent of the server version.

## Regenerating

```bash
cd server
sdk-codegen/generate.sh            # all languages
sdk-codegen/generate.sh java ruby  # a subset
```

The script resolves the spec in this order: `LUMO_SPEC_FILE` → a fresh
`php bin/console nelmio:apidoc:dump` → the running server's
`/api/doc.json` → `server/openapi.json` (the **canonical** committed spec,
guarded by the server repo's `openapi-freshness.yml`) → the copy committed here
(**derived**, unguarded, last resort). A fresh dump or fetch rewrites both
committed copies, so they only drift when codegen has not been run. The copy
committed here is the public form: internal `x-symfony-*` extensions are
stripped (`server/sdk-codegen/public-spec.php`).

Set `REQUIRE_FRESH_SPEC=1` to make either fallback a hard error instead of a
warning — do this for every release.

In CI, `server/.github/workflows/sdk-codegen.yml` regenerates on every
spec-affecting push to `main`, dry-run-publishes every ecosystem, and opens
a PR here.

## Publishing

CI proves every artifact packs cleanly (`npm publish --dry-run`,
`twine check`, `gem build`, `mvn package`, `dotnet pack`,
`cargo publish --dry-run`, `go build`, `swift build`, `composer validate` +
`composer install`). Real releases need
registry credentials, configured as GitHub secrets. **The full release
procedure — order of operations, version bumps, tagging, and the smoke test
for each ecosystem — is in [`playbooks/sdk-release.md`](../playbooks/sdk-release.md);
the table below is only the credential inventory.**

| Ecosystem | Secret(s) | One-time human setup |
|---|---|---|
| npm | `NPM_TOKEN` | npm org `@lumoauth` exists (used by the hand-written `@lumoauth/*` packages); create an automation token |
| PyPI | `PYPI_API_TOKEN` | Reserve `lumoauth-api-client` on pypi.org; project-scoped token (or trusted publishing) |
| RubyGems | `RUBYGEMS_API_KEY` | rubygems.org account; push-scoped API key |
| Maven Central | `OSSRH_USERNAME`, `OSSRH_PASSWORD`, `MAVEN_GPG_PRIVATE_KEY`, `MAVEN_GPG_PASSPHRASE` | Verify the `io.lumoauth` namespace with Sonatype Central (DNS TXT record on lumoauth.io or GitHub-org proof); generate a GPG signing key |
| NuGet | `NUGET_API_KEY` | nuget.org account; reserve the `LumoAuth.*` prefix; push-scoped key |
| crates.io | `CARGO_REGISTRY_TOKEN` | crates.io account; publish token |
| Go | — | None. Tag `go/v<version>` on this repo; the module proxy picks it up |
| Swift | — | None. Tag `<version>`; consumers point SwiftPM at this repo URL |
| Packagist (PHP) | `API_CLIENT_PHP_MIRROR_TOKEN` | Composer needs `composer.json` at the **root** of a git repo, so `php/` is pushed with `git subtree split` to the read-only mirror `LumoAuth/api-client-php` and tagged there; packagist.org points at the mirror and auto-updates from its GitHub hook. No registry token. See `playbooks/sdk-publish-packagist.md` |

Release flow: merge the regeneration PR → tag `v<version>` (plus `go/v<version>`)
→ the release workflow publishes each package with the secrets above and
pushes the `php/` subtree to the Packagist mirror.
Nothing else is hand-cranked.
