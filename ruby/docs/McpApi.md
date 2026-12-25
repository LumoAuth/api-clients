# LumoAuthApiClient::McpApi

All URIs are relative to *https://app.lumoauth.dev*

| Method | HTTP request | Description |
| ------ | ------------ | ----------- |
| [**get_protected_resource_metadata**](McpApi.md#get_protected_resource_metadata) | **GET** /orgs/{orgId}/api/v1/.well-known/oauth-protected-resource/mcp/{serverId} | MCP server protected resource metadata (RFC 9728) |
| [**get_protected_resource_metadata_root**](McpApi.md#get_protected_resource_metadata_root) | **GET** /orgs/{orgId}/api/v1/.well-known/oauth-protected-resource | Organization-level protected resource metadata (RFC 9728) |
| [**get_server**](McpApi.md#get_server) | **GET** /orgs/{orgId}/api/v1/mcp/servers/{serverId} | REST API: Get a specific MCP server. |
| [**get_server_challenge**](McpApi.md#get_server_challenge) | **GET** /orgs/{orgId}/api/v1/mcp/{serverId}/challenge | Simulated MCP server authorization challenge |
| [**list_servers**](McpApi.md#list_servers) | **GET** /orgs/{orgId}/api/v1/mcp/servers | REST API: List MCP servers for a tenant. |
| [**mcp_server_runtime_config**](McpApi.md#mcp_server_runtime_config) | **GET** /orgs/{orgId}/api/v1/mcp/servers/{serverId}/runtime/config | Runtime configuration of an MCP server (server key) |
| [**mcp_server_runtime_events**](McpApi.md#mcp_server_runtime_events) | **POST** /orgs/{orgId}/api/v1/mcp/servers/{serverId}/runtime/events | Report refused requests and the outcomes of tool calls (server key) |
| [**mcp_server_runtime_token_status**](McpApi.md#mcp_server_runtime_token_status) | **POST** /orgs/{orgId}/api/v1/mcp/servers/{serverId}/runtime/token-status | Whether an access token may still be used at an MCP server (server key) |
| [**mcp_server_runtime_tools**](McpApi.md#mcp_server_runtime_tools) | **POST** /orgs/{orgId}/api/v1/mcp/servers/{serverId}/runtime/tools | Report the tools that an MCP server serves (server key) |
| [**mcp_server_tool_authorize**](McpApi.md#mcp_server_tool_authorize) | **POST** /orgs/{orgId}/api/v1/mcp/servers/{serverId}/tools/authorize | Per-tool authorization for an MCP server (server credential) |
| [**post_server_challenge**](McpApi.md#post_server_challenge) | **POST** /orgs/{orgId}/api/v1/mcp/{serverId}/challenge | Simulated MCP server authorization challenge (POST) |


## get_protected_resource_metadata

> <ProtectedResourceMetadata> get_protected_resource_metadata(org_id, server_id)

MCP server protected resource metadata (RFC 9728)

Public discovery document for one MCP server, served both under the organization prefix and at the root-level well-known suffix form (MCP 2026-07-28). Cacheable for one minute (Cache-Control: public, max-age=60).

### Examples

```ruby
require 'time'
require 'lumoauth_api_client'

api_instance = LumoAuthApiClient::McpApi.new
org_id = 'org_id_example' # String | 
server_id = 'server_id_example' # String | 

begin
  # MCP server protected resource metadata (RFC 9728)
  result = api_instance.get_protected_resource_metadata(org_id, server_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling McpApi->get_protected_resource_metadata: #{e}"
end
```

#### Using the get_protected_resource_metadata_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<ProtectedResourceMetadata>, Integer, Hash)> get_protected_resource_metadata_with_http_info(org_id, server_id)

```ruby
begin
  # MCP server protected resource metadata (RFC 9728)
  data, status_code, headers = api_instance.get_protected_resource_metadata_with_http_info(org_id, server_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <ProtectedResourceMetadata>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling McpApi->get_protected_resource_metadata_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **server_id** | **String** |  |  |

### Return type

[**ProtectedResourceMetadata**](ProtectedResourceMetadata.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## get_protected_resource_metadata_root

> <GetProtectedResourceMetadataRoot200Response> get_protected_resource_metadata_root(org_id)

Organization-level protected resource metadata (RFC 9728)

Root fallback: with exactly one protected MCP server its metadata document is returned directly; with several, a list of resources pointing at their per-server metadata URLs. Public and cacheable (one server: max-age=60; a list: max-age=3600).

### Examples

```ruby
require 'time'
require 'lumoauth_api_client'

api_instance = LumoAuthApiClient::McpApi.new
org_id = 'org_id_example' # String | 

begin
  # Organization-level protected resource metadata (RFC 9728)
  result = api_instance.get_protected_resource_metadata_root(org_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling McpApi->get_protected_resource_metadata_root: #{e}"
end
```

#### Using the get_protected_resource_metadata_root_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<GetProtectedResourceMetadataRoot200Response>, Integer, Hash)> get_protected_resource_metadata_root_with_http_info(org_id)

```ruby
begin
  # Organization-level protected resource metadata (RFC 9728)
  data, status_code, headers = api_instance.get_protected_resource_metadata_root_with_http_info(org_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <GetProtectedResourceMetadataRoot200Response>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling McpApi->get_protected_resource_metadata_root_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |

### Return type

[**GetProtectedResourceMetadataRoot200Response**](GetProtectedResourceMetadataRoot200Response.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## get_server

> <GetServerResponse> get_server(org_id, server_id)

REST API: Get a specific MCP server.

Management endpoint — requires tenant admin authentication.

### Examples

```ruby
require 'time'
require 'lumoauth_api_client'
# setup authorization
LumoAuthApiClient.configure do |config|
  # Configure API key authorization: ApiKeyAuth
  config.api_key['X-API-Key'] = 'YOUR API KEY'
  # Uncomment the following line to set a prefix for the API key, e.g. 'Bearer' (defaults to nil)
  # config.api_key_prefix['X-API-Key'] = 'Bearer'

  # Configure Bearer authorization (JWT): BearerAuth
  config.access_token = 'YOUR_BEARER_TOKEN'
end

api_instance = LumoAuthApiClient::McpApi.new
org_id = 'org_id_example' # String | 
server_id = 'server_id_example' # String | 

begin
  # REST API: Get a specific MCP server.
  result = api_instance.get_server(org_id, server_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling McpApi->get_server: #{e}"
end
```

#### Using the get_server_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<GetServerResponse>, Integer, Hash)> get_server_with_http_info(org_id, server_id)

```ruby
begin
  # REST API: Get a specific MCP server.
  data, status_code, headers = api_instance.get_server_with_http_info(org_id, server_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <GetServerResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling McpApi->get_server_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **server_id** | **String** |  |  |

### Return type

[**GetServerResponse**](GetServerResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## get_server_challenge

> <GetServerChallengeResponse> get_server_challenge(org_id, server_id)

Simulated MCP server authorization challenge

Test endpoint that behaves like the MCP server's protected endpoint: validates the presented Bearer / DPoP access token (audience, scopes, DPoP binding) or answers the MCP-spec 401 challenge pointing at the protected resource metadata.

### Examples

```ruby
require 'time'
require 'lumoauth_api_client'
# setup authorization
LumoAuthApiClient.configure do |config|
  # Configure Bearer authorization (JWT): BearerAuth
  config.access_token = 'YOUR_BEARER_TOKEN'
end

api_instance = LumoAuthApiClient::McpApi.new
org_id = 'org_id_example' # String | 
server_id = 'server_id_example' # String | 

begin
  # Simulated MCP server authorization challenge
  result = api_instance.get_server_challenge(org_id, server_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling McpApi->get_server_challenge: #{e}"
end
```

#### Using the get_server_challenge_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<GetServerChallengeResponse>, Integer, Hash)> get_server_challenge_with_http_info(org_id, server_id)

```ruby
begin
  # Simulated MCP server authorization challenge
  data, status_code, headers = api_instance.get_server_challenge_with_http_info(org_id, server_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <GetServerChallengeResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling McpApi->get_server_challenge_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **server_id** | **String** |  |  |

### Return type

[**GetServerChallengeResponse**](GetServerChallengeResponse.md)

### Authorization

[BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## list_servers

> <ListServersResponse> list_servers(org_id)

REST API: List MCP servers for a tenant.

Management endpoint — requires tenant admin authentication.

### Examples

```ruby
require 'time'
require 'lumoauth_api_client'
# setup authorization
LumoAuthApiClient.configure do |config|
  # Configure API key authorization: ApiKeyAuth
  config.api_key['X-API-Key'] = 'YOUR API KEY'
  # Uncomment the following line to set a prefix for the API key, e.g. 'Bearer' (defaults to nil)
  # config.api_key_prefix['X-API-Key'] = 'Bearer'

  # Configure Bearer authorization (JWT): BearerAuth
  config.access_token = 'YOUR_BEARER_TOKEN'
end

api_instance = LumoAuthApiClient::McpApi.new
org_id = 'org_id_example' # String | 

begin
  # REST API: List MCP servers for a tenant.
  result = api_instance.list_servers(org_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling McpApi->list_servers: #{e}"
end
```

#### Using the list_servers_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<ListServersResponse>, Integer, Hash)> list_servers_with_http_info(org_id)

```ruby
begin
  # REST API: List MCP servers for a tenant.
  data, status_code, headers = api_instance.list_servers_with_http_info(org_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <ListServersResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling McpApi->list_servers_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |

### Return type

[**ListServersResponse**](ListServersResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## mcp_server_runtime_config

> <McpServerRuntimeConfigResponse> mcp_server_runtime_config(org_id, server_id)

Runtime configuration of an MCP server (server key)

Called by the MCP server with an assertion signed by its server key. Returns the registration as it is now (status, Require DPoP, scopes), how long a stop check may be reused, the rules for per-tool grants and the approved tool definitions. The LumoAuth MCP packages read it at start-up and every 60 seconds, so a changed setting applies without a restart.

### Examples

```ruby
require 'time'
require 'lumoauth_api_client'
# setup authorization
LumoAuthApiClient.configure do |config|
  # Configure API key authorization: ApiKeyAuth
  config.api_key['X-API-Key'] = 'YOUR API KEY'
  # Uncomment the following line to set a prefix for the API key, e.g. 'Bearer' (defaults to nil)
  # config.api_key_prefix['X-API-Key'] = 'Bearer'

  # Configure Bearer authorization (JWT): BearerAuth
  config.access_token = 'YOUR_BEARER_TOKEN'
end

api_instance = LumoAuthApiClient::McpApi.new
org_id = 'org_id_example' # String | 
server_id = 'server_id_example' # String | 

begin
  # Runtime configuration of an MCP server (server key)
  result = api_instance.mcp_server_runtime_config(org_id, server_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling McpApi->mcp_server_runtime_config: #{e}"
end
```

#### Using the mcp_server_runtime_config_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<McpServerRuntimeConfigResponse>, Integer, Hash)> mcp_server_runtime_config_with_http_info(org_id, server_id)

```ruby
begin
  # Runtime configuration of an MCP server (server key)
  data, status_code, headers = api_instance.mcp_server_runtime_config_with_http_info(org_id, server_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <McpServerRuntimeConfigResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling McpApi->mcp_server_runtime_config_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **server_id** | **String** |  |  |

### Return type

[**McpServerRuntimeConfigResponse**](McpServerRuntimeConfigResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## mcp_server_runtime_events

> <McpServerRuntimeEventsResponse> mcp_server_runtime_events(org_id, server_id, mcp_server_runtime_events_request)

Report refused requests and the outcomes of tool calls (server key)

Called by the MCP server with an assertion signed by its server key; the assertion is accepted once. Two kinds of event. `request_refused` is a count of requests that the server refused by itself (no token, an invalid token, a tool that is not approved), so that the refusal appears in the audit log. `tool_outcome` says what happened to a tool call that LumoAuth allowed: it names the `action_id` from the response header `Lumo-Action-Id` of the decision and is stored as an action record with `reported.by = mcp_server`. An outcome is accepted only for a decision that allowed a call of this tool at this server. No caller data, arguments, results or error messages are accepted. At most 100 events per call, of which at most 20 `request_refused`.

### Examples

```ruby
require 'time'
require 'lumoauth_api_client'
# setup authorization
LumoAuthApiClient.configure do |config|
  # Configure API key authorization: ApiKeyAuth
  config.api_key['X-API-Key'] = 'YOUR API KEY'
  # Uncomment the following line to set a prefix for the API key, e.g. 'Bearer' (defaults to nil)
  # config.api_key_prefix['X-API-Key'] = 'Bearer'

  # Configure Bearer authorization (JWT): BearerAuth
  config.access_token = 'YOUR_BEARER_TOKEN'
end

api_instance = LumoAuthApiClient::McpApi.new
org_id = 'org_id_example' # String | 
server_id = 'server_id_example' # String | 
mcp_server_runtime_events_request = LumoAuthApiClient::McpServerRuntimeEventsRequest.new({events: [LumoAuthApiClient::McpServerRuntimeEventsRequestEventsItem.new({type: 'request_refused'})]}) # McpServerRuntimeEventsRequest | 

begin
  # Report refused requests and the outcomes of tool calls (server key)
  result = api_instance.mcp_server_runtime_events(org_id, server_id, mcp_server_runtime_events_request)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling McpApi->mcp_server_runtime_events: #{e}"
end
```

#### Using the mcp_server_runtime_events_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<McpServerRuntimeEventsResponse>, Integer, Hash)> mcp_server_runtime_events_with_http_info(org_id, server_id, mcp_server_runtime_events_request)

```ruby
begin
  # Report refused requests and the outcomes of tool calls (server key)
  data, status_code, headers = api_instance.mcp_server_runtime_events_with_http_info(org_id, server_id, mcp_server_runtime_events_request)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <McpServerRuntimeEventsResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling McpApi->mcp_server_runtime_events_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **server_id** | **String** |  |  |
| **mcp_server_runtime_events_request** | [**McpServerRuntimeEventsRequest**](McpServerRuntimeEventsRequest.md) |  |  |

### Return type

[**McpServerRuntimeEventsResponse**](McpServerRuntimeEventsResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## mcp_server_runtime_token_status

> <McpServerRuntimeTokenStatusResponse> mcp_server_runtime_token_status(org_id, server_id, mcp_server_runtime_token_status_request)

Whether an access token may still be used at an MCP server (server key)

The stop check. Called by the MCP server with an assertion signed by its server key, for an access token that a caller presented to it. LumoAuth answers whether the token is still valid for this server and whether the account, the agent and the application that it names are still active. The MCP packages ask before a state-changing tool runs and reuse a positive answer for at most 5 seconds (60 seconds for read-only calls).

### Examples

```ruby
require 'time'
require 'lumoauth_api_client'
# setup authorization
LumoAuthApiClient.configure do |config|
  # Configure API key authorization: ApiKeyAuth
  config.api_key['X-API-Key'] = 'YOUR API KEY'
  # Uncomment the following line to set a prefix for the API key, e.g. 'Bearer' (defaults to nil)
  # config.api_key_prefix['X-API-Key'] = 'Bearer'

  # Configure Bearer authorization (JWT): BearerAuth
  config.access_token = 'YOUR_BEARER_TOKEN'
end

api_instance = LumoAuthApiClient::McpApi.new
org_id = 'org_id_example' # String | 
server_id = 'server_id_example' # String | 
mcp_server_runtime_token_status_request = LumoAuthApiClient::McpServerRuntimeTokenStatusRequest.new({token: 'token_example'}) # McpServerRuntimeTokenStatusRequest | 

begin
  # Whether an access token may still be used at an MCP server (server key)
  result = api_instance.mcp_server_runtime_token_status(org_id, server_id, mcp_server_runtime_token_status_request)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling McpApi->mcp_server_runtime_token_status: #{e}"
end
```

#### Using the mcp_server_runtime_token_status_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<McpServerRuntimeTokenStatusResponse>, Integer, Hash)> mcp_server_runtime_token_status_with_http_info(org_id, server_id, mcp_server_runtime_token_status_request)

```ruby
begin
  # Whether an access token may still be used at an MCP server (server key)
  data, status_code, headers = api_instance.mcp_server_runtime_token_status_with_http_info(org_id, server_id, mcp_server_runtime_token_status_request)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <McpServerRuntimeTokenStatusResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling McpApi->mcp_server_runtime_token_status_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **server_id** | **String** |  |  |
| **mcp_server_runtime_token_status_request** | [**McpServerRuntimeTokenStatusRequest**](McpServerRuntimeTokenStatusRequest.md) |  |  |

### Return type

[**McpServerRuntimeTokenStatusResponse**](McpServerRuntimeTokenStatusResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## mcp_server_runtime_tools

> <McpServerRuntimeToolsResponse> mcp_server_runtime_tools(org_id, server_id, mcp_server_runtime_tools_request)

Report the tools that an MCP server serves (server key)

Called by the MCP server with an assertion signed by its server key. LumoAuth stores each definition, computes its hash and compares it with the approved one. The first complete report of a server pins what it lists. After that a new tool or a changed definition waits for an administrator; this call cannot approve anything. At most 500 tools, 64 KiB per definition, 2 MiB per request and 20 reports a minute per server.

### Examples

```ruby
require 'time'
require 'lumoauth_api_client'
# setup authorization
LumoAuthApiClient.configure do |config|
  # Configure API key authorization: ApiKeyAuth
  config.api_key['X-API-Key'] = 'YOUR API KEY'
  # Uncomment the following line to set a prefix for the API key, e.g. 'Bearer' (defaults to nil)
  # config.api_key_prefix['X-API-Key'] = 'Bearer'

  # Configure Bearer authorization (JWT): BearerAuth
  config.access_token = 'YOUR_BEARER_TOKEN'
end

api_instance = LumoAuthApiClient::McpApi.new
org_id = 'org_id_example' # String | 
server_id = 'server_id_example' # String | 
mcp_server_runtime_tools_request = LumoAuthApiClient::McpServerRuntimeToolsRequest.new({tools: [LumoAuthApiClient::McpServerRuntimeToolsRequestToolsItem.new({definition: 3.56})]}) # McpServerRuntimeToolsRequest | 

begin
  # Report the tools that an MCP server serves (server key)
  result = api_instance.mcp_server_runtime_tools(org_id, server_id, mcp_server_runtime_tools_request)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling McpApi->mcp_server_runtime_tools: #{e}"
end
```

#### Using the mcp_server_runtime_tools_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<McpServerRuntimeToolsResponse>, Integer, Hash)> mcp_server_runtime_tools_with_http_info(org_id, server_id, mcp_server_runtime_tools_request)

```ruby
begin
  # Report the tools that an MCP server serves (server key)
  data, status_code, headers = api_instance.mcp_server_runtime_tools_with_http_info(org_id, server_id, mcp_server_runtime_tools_request)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <McpServerRuntimeToolsResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling McpApi->mcp_server_runtime_tools_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **server_id** | **String** |  |  |
| **mcp_server_runtime_tools_request** | [**McpServerRuntimeToolsRequest**](McpServerRuntimeToolsRequest.md) |  |  |

### Return type

[**McpServerRuntimeToolsResponse**](McpServerRuntimeToolsResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## mcp_server_tool_authorize

> <McpServerToolAuthorizeResponse> mcp_server_tool_authorize(org_id, server_id, mcp_server_tool_authorize_request)

Per-tool authorization for an MCP server (server credential)

Called by the MCP server as itself: with an assertion signed by its server key, or with its own client-credentials access token (scope mcp:authorize; the client must be listed in the server's tool_authorizer_client_ids). The body names the caller that the server already verified. The server never forwards the caller's token. With `tool` the call decides one tool, writes an audit entry and counts the call against the limit rules for the action `mcp:<server id>:<tool>` when an agent makes it; the response header `Lumo-Action-Id` names the decision. An assertion of the server key is accepted once on this form. With `tools` (at most 200 names) it decides several for a tool list, counts nothing and writes at most one audit entry in ten minutes about the tools that were left out.

### Examples

```ruby
require 'time'
require 'lumoauth_api_client'
# setup authorization
LumoAuthApiClient.configure do |config|
  # Configure API key authorization: ApiKeyAuth
  config.api_key['X-API-Key'] = 'YOUR API KEY'
  # Uncomment the following line to set a prefix for the API key, e.g. 'Bearer' (defaults to nil)
  # config.api_key_prefix['X-API-Key'] = 'Bearer'

  # Configure Bearer authorization (JWT): BearerAuth
  config.access_token = 'YOUR_BEARER_TOKEN'
end

api_instance = LumoAuthApiClient::McpApi.new
org_id = 'org_id_example' # String | 
server_id = 'server_id_example' # String | 
mcp_server_tool_authorize_request = LumoAuthApiClient::McpServerToolAuthorizeRequest.new({subject: LumoAuthApiClient::McpServerToolAuthorizeRequestSubject.new({type: 'user', id: 'id_example'})}) # McpServerToolAuthorizeRequest | 

begin
  # Per-tool authorization for an MCP server (server credential)
  result = api_instance.mcp_server_tool_authorize(org_id, server_id, mcp_server_tool_authorize_request)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling McpApi->mcp_server_tool_authorize: #{e}"
end
```

#### Using the mcp_server_tool_authorize_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<McpServerToolAuthorizeResponse>, Integer, Hash)> mcp_server_tool_authorize_with_http_info(org_id, server_id, mcp_server_tool_authorize_request)

```ruby
begin
  # Per-tool authorization for an MCP server (server credential)
  data, status_code, headers = api_instance.mcp_server_tool_authorize_with_http_info(org_id, server_id, mcp_server_tool_authorize_request)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <McpServerToolAuthorizeResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling McpApi->mcp_server_tool_authorize_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **server_id** | **String** |  |  |
| **mcp_server_tool_authorize_request** | [**McpServerToolAuthorizeRequest**](McpServerToolAuthorizeRequest.md) |  |  |

### Return type

[**McpServerToolAuthorizeResponse**](McpServerToolAuthorizeResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## post_server_challenge

> <GetServerChallengeResponse> post_server_challenge(org_id, server_id)

Simulated MCP server authorization challenge (POST)

Identical to GET; the HTTP method is only recorded in the audit trail.

### Examples

```ruby
require 'time'
require 'lumoauth_api_client'
# setup authorization
LumoAuthApiClient.configure do |config|
  # Configure Bearer authorization (JWT): BearerAuth
  config.access_token = 'YOUR_BEARER_TOKEN'
end

api_instance = LumoAuthApiClient::McpApi.new
org_id = 'org_id_example' # String | 
server_id = 'server_id_example' # String | 

begin
  # Simulated MCP server authorization challenge (POST)
  result = api_instance.post_server_challenge(org_id, server_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling McpApi->post_server_challenge: #{e}"
end
```

#### Using the post_server_challenge_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<GetServerChallengeResponse>, Integer, Hash)> post_server_challenge_with_http_info(org_id, server_id)

```ruby
begin
  # Simulated MCP server authorization challenge (POST)
  data, status_code, headers = api_instance.post_server_challenge_with_http_info(org_id, server_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <GetServerChallengeResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling McpApi->post_server_challenge_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **server_id** | **String** |  |  |

### Return type

[**GetServerChallengeResponse**](GetServerChallengeResponse.md)

### Authorization

[BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

