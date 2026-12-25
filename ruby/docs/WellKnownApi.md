# LumoAuthApiClient::WellKnownApi

All URIs are relative to *https://app.lumoauth.dev*

| Method | HTTP request | Description |
| ------ | ------------ | ----------- |
| [**get_authorization_server_metadata**](WellKnownApi.md#get_authorization_server_metadata) | **GET** /orgs/{orgId}/api/v1/.well-known/oauth-authorization-server | OAuth 2.0 authorization server metadata (RFC 8414) |
| [**get_jwks**](WellKnownApi.md#get_jwks) | **GET** /orgs/{orgId}/api/v1/.well-known/jwks.json | JSON Web Key Set (RFC 7517) |
| [**get_openid_configuration**](WellKnownApi.md#get_openid_configuration) | **GET** /orgs/{orgId}/api/v1/.well-known/openid-configuration | OpenID Provider configuration (OIDC Discovery 1.0) |
| [**get_ssf_configuration**](WellKnownApi.md#get_ssf_configuration) | **GET** /orgs/{orgId}/api/v1/.well-known/ssf-configuration | SSF transmitter configuration metadata |
| [**oauth_cli_client_metadata**](WellKnownApi.md#oauth_cli_client_metadata) | **GET** /orgs/{orgId}/api/v1/.well-known/lumoauth-cli.json | Client ID Metadata Document of the LumoAuth CLI |


## get_authorization_server_metadata

> <AuthorizationServerMetadata> get_authorization_server_metadata(org_id)

OAuth 2.0 authorization server metadata (RFC 8414)

Public, CORS-enabled and cacheable (Cache-Control: public, max-age=3600). Endpoint URLs are rewritten to the organization's custom domain when one is active. RFC 8414 clients read it from /.well-known/oauth-authorization-server/orgs/{orgId}/api/v1 (the issuer's path-inserted location) and, on a verified custom domain, from /.well-known/oauth-authorization-server.

### Examples

```ruby
require 'time'
require 'lumoauth_api_client'

api_instance = LumoAuthApiClient::WellKnownApi.new
org_id = 'org_id_example' # String | 

begin
  # OAuth 2.0 authorization server metadata (RFC 8414)
  result = api_instance.get_authorization_server_metadata(org_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling WellKnownApi->get_authorization_server_metadata: #{e}"
end
```

#### Using the get_authorization_server_metadata_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AuthorizationServerMetadata>, Integer, Hash)> get_authorization_server_metadata_with_http_info(org_id)

```ruby
begin
  # OAuth 2.0 authorization server metadata (RFC 8414)
  data, status_code, headers = api_instance.get_authorization_server_metadata_with_http_info(org_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AuthorizationServerMetadata>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling WellKnownApi->get_authorization_server_metadata_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |

### Return type

[**AuthorizationServerMetadata**](AuthorizationServerMetadata.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## get_jwks

> <JsonWebKeySet> get_jwks(org_id)

JSON Web Key Set (RFC 7517)

Public signing keys of the organization (its own signing keys plus any platform keys kept for backward compatibility). Public, CORS-enabled and cacheable (Cache-Control: public, max-age=3600).

### Examples

```ruby
require 'time'
require 'lumoauth_api_client'

api_instance = LumoAuthApiClient::WellKnownApi.new
org_id = 'org_id_example' # String | 

begin
  # JSON Web Key Set (RFC 7517)
  result = api_instance.get_jwks(org_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling WellKnownApi->get_jwks: #{e}"
end
```

#### Using the get_jwks_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<JsonWebKeySet>, Integer, Hash)> get_jwks_with_http_info(org_id)

```ruby
begin
  # JSON Web Key Set (RFC 7517)
  data, status_code, headers = api_instance.get_jwks_with_http_info(org_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <JsonWebKeySet>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling WellKnownApi->get_jwks_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |

### Return type

[**JsonWebKeySet**](JsonWebKeySet.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## get_openid_configuration

> <OpenIdConfiguration> get_openid_configuration(org_id)

OpenID Provider configuration (OIDC Discovery 1.0)

Public, CORS-enabled and cacheable (Cache-Control: public, max-age=3600). Endpoint URLs are rewritten to the organization's custom domain when one is active. The same document is served at the RFC 8414 location /.well-known/openid-configuration/orgs/{orgId}/api/v1 and, on a verified custom domain (whose issuer is the bare domain), at /.well-known/openid-configuration.

### Examples

```ruby
require 'time'
require 'lumoauth_api_client'

api_instance = LumoAuthApiClient::WellKnownApi.new
org_id = 'org_id_example' # String | 

begin
  # OpenID Provider configuration (OIDC Discovery 1.0)
  result = api_instance.get_openid_configuration(org_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling WellKnownApi->get_openid_configuration: #{e}"
end
```

#### Using the get_openid_configuration_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<OpenIdConfiguration>, Integer, Hash)> get_openid_configuration_with_http_info(org_id)

```ruby
begin
  # OpenID Provider configuration (OIDC Discovery 1.0)
  data, status_code, headers = api_instance.get_openid_configuration_with_http_info(org_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <OpenIdConfiguration>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling WellKnownApi->get_openid_configuration_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |

### Return type

[**OpenIdConfiguration**](OpenIdConfiguration.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## get_ssf_configuration

> <GetSsfConfigurationResponse> get_ssf_configuration(org_id)

SSF transmitter configuration metadata

### Examples

```ruby
require 'time'
require 'lumoauth_api_client'

api_instance = LumoAuthApiClient::WellKnownApi.new
org_id = 'org_id_example' # String | 

begin
  # SSF transmitter configuration metadata
  result = api_instance.get_ssf_configuration(org_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling WellKnownApi->get_ssf_configuration: #{e}"
end
```

#### Using the get_ssf_configuration_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<GetSsfConfigurationResponse>, Integer, Hash)> get_ssf_configuration_with_http_info(org_id)

```ruby
begin
  # SSF transmitter configuration metadata
  data, status_code, headers = api_instance.get_ssf_configuration_with_http_info(org_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <GetSsfConfigurationResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling WellKnownApi->get_ssf_configuration_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |

### Return type

[**GetSsfConfigurationResponse**](GetSsfConfigurationResponse.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## oauth_cli_client_metadata

> <OauthCliClientMetadataResponse> oauth_cli_client_metadata(org_id)

Client ID Metadata Document of the LumoAuth CLI

Public and cacheable. The document that the LumoAuth command line tool names as its `client_id` when it signs a developer in with the authorization code flow on a loopback address (`lumo mcp doctor --interactive`). It identifies a public client with PKCE and grants nothing: the organization treats it like every other metadata-document client (its switch, domain list, loopback policy, scope rules, consent and per-client block apply). The authorization server metadata names this address as `lumoauth_cli_client_id`.

### Examples

```ruby
require 'time'
require 'lumoauth_api_client'

api_instance = LumoAuthApiClient::WellKnownApi.new
org_id = 'org_id_example' # String | 

begin
  # Client ID Metadata Document of the LumoAuth CLI
  result = api_instance.oauth_cli_client_metadata(org_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling WellKnownApi->oauth_cli_client_metadata: #{e}"
end
```

#### Using the oauth_cli_client_metadata_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<OauthCliClientMetadataResponse>, Integer, Hash)> oauth_cli_client_metadata_with_http_info(org_id)

```ruby
begin
  # Client ID Metadata Document of the LumoAuth CLI
  data, status_code, headers = api_instance.oauth_cli_client_metadata_with_http_info(org_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <OauthCliClientMetadataResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling WellKnownApi->oauth_cli_client_metadata_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |

### Return type

[**OauthCliClientMetadataResponse**](OauthCliClientMetadataResponse.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

