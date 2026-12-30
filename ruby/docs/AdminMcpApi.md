# LumoAuthApiClient::AdminMcpApi

All URIs are relative to *https://app.lumoauth.dev*

| Method | HTTP request | Description |
| ------ | ------------ | ----------- |
| [**admin_mcp_local_servers_ready**](AdminMcpApi.md#admin_mcp_local_servers_ready) | **POST** /orgs/{orgId}/api/v1/admin/mcp/local-servers | Register an MCP server on localhost, or get a new key for it |
| [**admin_mcp_servers_create**](AdminMcpApi.md#admin_mcp_servers_create) | **POST** /orgs/{orgId}/api/v1/admin/mcp/servers | Register an MCP server |
| [**admin_mcp_servers_delete**](AdminMcpApi.md#admin_mcp_servers_delete) | **DELETE** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId} | Delete an MCP server |
| [**admin_mcp_servers_get**](AdminMcpApi.md#admin_mcp_servers_get) | **GET** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId} | Get an MCP server |
| [**admin_mcp_servers_grants_list**](AdminMcpApi.md#admin_mcp_servers_grants_list) | **GET** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/grants | List the agents allowed to call tools of an MCP server |
| [**admin_mcp_servers_grants_remove**](AdminMcpApi.md#admin_mcp_servers_grants_remove) | **DELETE** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/grants/{agentId} | Remove every grant of an agent on an MCP server |
| [**admin_mcp_servers_grants_set**](AdminMcpApi.md#admin_mcp_servers_grants_set) | **PUT** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/grants/{agentId} | Set the tools of an MCP server that an agent may call |
| [**admin_mcp_servers_list**](AdminMcpApi.md#admin_mcp_servers_list) | **GET** /orgs/{orgId}/api/v1/admin/mcp/servers | List MCP servers |
| [**admin_mcp_servers_server_key_create**](AdminMcpApi.md#admin_mcp_servers_server_key_create) | **POST** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/server-key | Create or replace the server key of an MCP server |
| [**admin_mcp_servers_server_key_revoke**](AdminMcpApi.md#admin_mcp_servers_server_key_revoke) | **DELETE** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/server-key | Remove every server key of an MCP server |
| [**admin_mcp_servers_tools_approve**](AdminMcpApi.md#admin_mcp_servers_tools_approve) | **POST** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/tools/approve | Approve tool definitions of an MCP server |
| [**admin_mcp_servers_tools_kind**](AdminMcpApi.md#admin_mcp_servers_tools_kind) | **POST** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/tools/kind | Set the kind of a tool of an MCP server |
| [**admin_mcp_servers_tools_list**](AdminMcpApi.md#admin_mcp_servers_tools_list) | **GET** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/tools | List the tools of an MCP server (tool inventory) |
| [**admin_mcp_servers_user_grants_list**](AdminMcpApi.md#admin_mcp_servers_user_grants_list) | **GET** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/grants/users | List the people allowed to call tools of an MCP server |
| [**admin_mcp_servers_user_grants_remove**](AdminMcpApi.md#admin_mcp_servers_user_grants_remove) | **DELETE** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/grants/users/{userId} | Remove every grant of a user on an MCP server |
| [**admin_mcp_servers_user_grants_set**](AdminMcpApi.md#admin_mcp_servers_user_grants_set) | **PUT** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/grants/users/{userId} | Set the tools of an MCP server that a user may call |
| [**patch_admin_mcp_servers_update**](AdminMcpApi.md#patch_admin_mcp_servers_update) | **PATCH** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId} | Update an MCP server |
| [**put_admin_mcp_servers_update**](AdminMcpApi.md#put_admin_mcp_servers_update) | **PUT** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId} | Update an MCP server (same as PATCH: only the fields that are sent change) |


## admin_mcp_local_servers_ready

> <AdminMcpLocalServersReadyResponse> admin_mcp_local_servers_ready(org_id, admin_mcp_local_servers_ready_request)

Register an MCP server on localhost, or get a new key for it

Registers an MCP server whose Resource URI is a loopback address in local development mode, and returns its server key once. When the address is registered already and the server is in local development mode, the call changes no setting and returns a new key; the earlier key stays valid for 24 hours. `npx lumoauth dev` uses this call. A public address is registered with POST /admin/mcp/servers.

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

api_instance = LumoAuthApiClient::AdminMcpApi.new
org_id = 'org_id_example' # String | 
admin_mcp_local_servers_ready_request = LumoAuthApiClient::AdminMcpLocalServersReadyRequest.new({resource_uri: 'http://localhost:8080/mcp'}) # AdminMcpLocalServersReadyRequest | 

begin
  # Register an MCP server on localhost, or get a new key for it
  result = api_instance.admin_mcp_local_servers_ready(org_id, admin_mcp_local_servers_ready_request)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminMcpApi->admin_mcp_local_servers_ready: #{e}"
end
```

#### Using the admin_mcp_local_servers_ready_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminMcpLocalServersReadyResponse>, Integer, Hash)> admin_mcp_local_servers_ready_with_http_info(org_id, admin_mcp_local_servers_ready_request)

```ruby
begin
  # Register an MCP server on localhost, or get a new key for it
  data, status_code, headers = api_instance.admin_mcp_local_servers_ready_with_http_info(org_id, admin_mcp_local_servers_ready_request)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminMcpLocalServersReadyResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminMcpApi->admin_mcp_local_servers_ready_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **admin_mcp_local_servers_ready_request** | [**AdminMcpLocalServersReadyRequest**](AdminMcpLocalServersReadyRequest.md) |  |  |

### Return type

[**AdminMcpLocalServersReadyResponse**](AdminMcpLocalServersReadyResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## admin_mcp_servers_create

> <AdminMcpServersCreateResponse> admin_mcp_servers_create(org_id, mcp_server_write)

Register an MCP server

The `resource_uri` is stored and returned in canonical form: lower-case scheme and host, no default port, no trailing slash, no dot segments. Token requests match it in any equivalent spelling.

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

api_instance = LumoAuthApiClient::AdminMcpApi.new
org_id = 'org_id_example' # String | 
mcp_server_write = LumoAuthApiClient::McpServerWrite.new # McpServerWrite | 

begin
  # Register an MCP server
  result = api_instance.admin_mcp_servers_create(org_id, mcp_server_write)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminMcpApi->admin_mcp_servers_create: #{e}"
end
```

#### Using the admin_mcp_servers_create_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminMcpServersCreateResponse>, Integer, Hash)> admin_mcp_servers_create_with_http_info(org_id, mcp_server_write)

```ruby
begin
  # Register an MCP server
  data, status_code, headers = api_instance.admin_mcp_servers_create_with_http_info(org_id, mcp_server_write)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminMcpServersCreateResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminMcpApi->admin_mcp_servers_create_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **mcp_server_write** | [**McpServerWrite**](McpServerWrite.md) |  |  |

### Return type

[**AdminMcpServersCreateResponse**](AdminMcpServersCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## admin_mcp_servers_delete

> <MessageResponse> admin_mcp_servers_delete(org_id, server_id)

Delete an MCP server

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

api_instance = LumoAuthApiClient::AdminMcpApi.new
org_id = 'org_id_example' # String | 
server_id = 'server_id_example' # String | 

begin
  # Delete an MCP server
  result = api_instance.admin_mcp_servers_delete(org_id, server_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminMcpApi->admin_mcp_servers_delete: #{e}"
end
```

#### Using the admin_mcp_servers_delete_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<MessageResponse>, Integer, Hash)> admin_mcp_servers_delete_with_http_info(org_id, server_id)

```ruby
begin
  # Delete an MCP server
  data, status_code, headers = api_instance.admin_mcp_servers_delete_with_http_info(org_id, server_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <MessageResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminMcpApi->admin_mcp_servers_delete_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **server_id** | **String** |  |  |

### Return type

[**MessageResponse**](MessageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_mcp_servers_get

> <AdminMcpServersGetResponse> admin_mcp_servers_get(org_id, server_id)

Get an MCP server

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

api_instance = LumoAuthApiClient::AdminMcpApi.new
org_id = 'org_id_example' # String | 
server_id = 'server_id_example' # String | 

begin
  # Get an MCP server
  result = api_instance.admin_mcp_servers_get(org_id, server_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminMcpApi->admin_mcp_servers_get: #{e}"
end
```

#### Using the admin_mcp_servers_get_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminMcpServersGetResponse>, Integer, Hash)> admin_mcp_servers_get_with_http_info(org_id, server_id)

```ruby
begin
  # Get an MCP server
  data, status_code, headers = api_instance.admin_mcp_servers_get_with_http_info(org_id, server_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminMcpServersGetResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminMcpApi->admin_mcp_servers_get_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **server_id** | **String** |  |  |

### Return type

[**AdminMcpServersGetResponse**](AdminMcpServersGetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_mcp_servers_grants_list

> <AdminMcpServersGrantsListResponse> admin_mcp_servers_grants_list(org_id, server_id, opts)

List the agents allowed to call tools of an MCP server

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

api_instance = LumoAuthApiClient::AdminMcpApi.new
org_id = 'org_id_example' # String | 
server_id = 'server_id_example' # String | 
opts = {
  agent_id: 'agent_id_example' # String | Only the grants of this agent (agentId or numeric id).
}

begin
  # List the agents allowed to call tools of an MCP server
  result = api_instance.admin_mcp_servers_grants_list(org_id, server_id, opts)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminMcpApi->admin_mcp_servers_grants_list: #{e}"
end
```

#### Using the admin_mcp_servers_grants_list_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminMcpServersGrantsListResponse>, Integer, Hash)> admin_mcp_servers_grants_list_with_http_info(org_id, server_id, opts)

```ruby
begin
  # List the agents allowed to call tools of an MCP server
  data, status_code, headers = api_instance.admin_mcp_servers_grants_list_with_http_info(org_id, server_id, opts)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminMcpServersGrantsListResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminMcpApi->admin_mcp_servers_grants_list_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **server_id** | **String** |  |  |
| **agent_id** | **String** | Only the grants of this agent (agentId or numeric id). | [optional] |

### Return type

[**AdminMcpServersGrantsListResponse**](AdminMcpServersGrantsListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_mcp_servers_grants_remove

> <AdminMcpServersGrantsRemoveResponse> admin_mcp_servers_grants_remove(org_id, server_id, agent_id)

Remove every grant of an agent on an MCP server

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

api_instance = LumoAuthApiClient::AdminMcpApi.new
org_id = 'org_id_example' # String | 
server_id = 'server_id_example' # String | 
agent_id = 'agent_id_example' # String | 

begin
  # Remove every grant of an agent on an MCP server
  result = api_instance.admin_mcp_servers_grants_remove(org_id, server_id, agent_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminMcpApi->admin_mcp_servers_grants_remove: #{e}"
end
```

#### Using the admin_mcp_servers_grants_remove_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminMcpServersGrantsRemoveResponse>, Integer, Hash)> admin_mcp_servers_grants_remove_with_http_info(org_id, server_id, agent_id)

```ruby
begin
  # Remove every grant of an agent on an MCP server
  data, status_code, headers = api_instance.admin_mcp_servers_grants_remove_with_http_info(org_id, server_id, agent_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminMcpServersGrantsRemoveResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminMcpApi->admin_mcp_servers_grants_remove_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **server_id** | **String** |  |  |
| **agent_id** | **String** |  |  |

### Return type

[**AdminMcpServersGrantsRemoveResponse**](AdminMcpServersGrantsRemoveResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_mcp_servers_grants_set

> <AdminMcpServersGrantsSetResponse> admin_mcp_servers_grants_set(org_id, server_id, agent_id, admin_mcp_servers_grants_set_request)

Set the tools of an MCP server that an agent may call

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

api_instance = LumoAuthApiClient::AdminMcpApi.new
org_id = 'org_id_example' # String | 
server_id = 'server_id_example' # String | 
agent_id = 'agent_id_example' # String | 
admin_mcp_servers_grants_set_request = LumoAuthApiClient::AdminMcpServersGrantsSetRequest.new # AdminMcpServersGrantsSetRequest | 

begin
  # Set the tools of an MCP server that an agent may call
  result = api_instance.admin_mcp_servers_grants_set(org_id, server_id, agent_id, admin_mcp_servers_grants_set_request)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminMcpApi->admin_mcp_servers_grants_set: #{e}"
end
```

#### Using the admin_mcp_servers_grants_set_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminMcpServersGrantsSetResponse>, Integer, Hash)> admin_mcp_servers_grants_set_with_http_info(org_id, server_id, agent_id, admin_mcp_servers_grants_set_request)

```ruby
begin
  # Set the tools of an MCP server that an agent may call
  data, status_code, headers = api_instance.admin_mcp_servers_grants_set_with_http_info(org_id, server_id, agent_id, admin_mcp_servers_grants_set_request)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminMcpServersGrantsSetResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminMcpApi->admin_mcp_servers_grants_set_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **server_id** | **String** |  |  |
| **agent_id** | **String** |  |  |
| **admin_mcp_servers_grants_set_request** | [**AdminMcpServersGrantsSetRequest**](AdminMcpServersGrantsSetRequest.md) |  |  |

### Return type

[**AdminMcpServersGrantsSetResponse**](AdminMcpServersGrantsSetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## admin_mcp_servers_list

> <AdminMcpServersListResponse> admin_mcp_servers_list(org_id, opts)

List MCP servers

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

api_instance = LumoAuthApiClient::AdminMcpApi.new
org_id = 'org_id_example' # String | 
opts = {
  page: 56, # Integer | Page number.
  limit: 56, # Integer | MCP servers per page (1 to 100).
  search: 'search_example' # String | MCP servers whose name, server ID or resource URI contains this text (case-sensitive).
}

begin
  # List MCP servers
  result = api_instance.admin_mcp_servers_list(org_id, opts)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminMcpApi->admin_mcp_servers_list: #{e}"
end
```

#### Using the admin_mcp_servers_list_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminMcpServersListResponse>, Integer, Hash)> admin_mcp_servers_list_with_http_info(org_id, opts)

```ruby
begin
  # List MCP servers
  data, status_code, headers = api_instance.admin_mcp_servers_list_with_http_info(org_id, opts)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminMcpServersListResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminMcpApi->admin_mcp_servers_list_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **page** | **Integer** | Page number. | [optional][default to 1] |
| **limit** | **Integer** | MCP servers per page (1 to 100). | [optional][default to 25] |
| **search** | **String** | MCP servers whose name, server ID or resource URI contains this text (case-sensitive). | [optional] |

### Return type

[**AdminMcpServersListResponse**](AdminMcpServersListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_mcp_servers_server_key_create

> <AdminMcpServersServerKeyCreateResponse> admin_mcp_servers_server_key_create(org_id, server_id, opts)

Create or replace the server key of an MCP server

The server key is the credential with which the MCP server asks LumoAuth as itself: for the stop check before a tool runs, for per-tool decisions and to report its tools. Without a body LumoAuth creates an Ed25519 key pair, returns the private half once (`server_key`, for the environment value LUMOAUTH_MCP_SERVER_KEY) and stores only the public half. With `public_key` it registers a key pair that you created yourself. A key that this call replaces stays valid for 24 hours, so you can deploy the new one without a gap.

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

api_instance = LumoAuthApiClient::AdminMcpApi.new
org_id = 'org_id_example' # String | 
server_id = 'server_id_example' # String | 
opts = {
  admin_mcp_servers_server_key_create_request: LumoAuthApiClient::AdminMcpServersServerKeyCreateRequest.new # AdminMcpServersServerKeyCreateRequest | 
}

begin
  # Create or replace the server key of an MCP server
  result = api_instance.admin_mcp_servers_server_key_create(org_id, server_id, opts)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminMcpApi->admin_mcp_servers_server_key_create: #{e}"
end
```

#### Using the admin_mcp_servers_server_key_create_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminMcpServersServerKeyCreateResponse>, Integer, Hash)> admin_mcp_servers_server_key_create_with_http_info(org_id, server_id, opts)

```ruby
begin
  # Create or replace the server key of an MCP server
  data, status_code, headers = api_instance.admin_mcp_servers_server_key_create_with_http_info(org_id, server_id, opts)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminMcpServersServerKeyCreateResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminMcpApi->admin_mcp_servers_server_key_create_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **server_id** | **String** |  |  |
| **admin_mcp_servers_server_key_create_request** | [**AdminMcpServersServerKeyCreateRequest**](AdminMcpServersServerKeyCreateRequest.md) |  | [optional] |

### Return type

[**AdminMcpServersServerKeyCreateResponse**](AdminMcpServersServerKeyCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## admin_mcp_servers_server_key_revoke

> <MessageResponse> admin_mcp_servers_server_key_revoke(org_id, server_id)

Remove every server key of an MCP server

After this the MCP server can no longer ask LumoAuth as itself. A server that still runs with the removed key then refuses tool calls until a new key is deployed.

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

api_instance = LumoAuthApiClient::AdminMcpApi.new
org_id = 'org_id_example' # String | 
server_id = 'server_id_example' # String | 

begin
  # Remove every server key of an MCP server
  result = api_instance.admin_mcp_servers_server_key_revoke(org_id, server_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminMcpApi->admin_mcp_servers_server_key_revoke: #{e}"
end
```

#### Using the admin_mcp_servers_server_key_revoke_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<MessageResponse>, Integer, Hash)> admin_mcp_servers_server_key_revoke_with_http_info(org_id, server_id)

```ruby
begin
  # Remove every server key of an MCP server
  data, status_code, headers = api_instance.admin_mcp_servers_server_key_revoke_with_http_info(org_id, server_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <MessageResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminMcpApi->admin_mcp_servers_server_key_revoke_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **server_id** | **String** |  |  |

### Return type

[**MessageResponse**](MessageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_mcp_servers_tools_approve

> <AdminMcpServersToolsApproveResponse> admin_mcp_servers_tools_approve(org_id, server_id, admin_mcp_servers_tools_approve_request)

Approve tool definitions of an MCP server

Makes a waiting definition the approved one (the pin). Name each tool with the hash that you reviewed (`waiting_hash` from the tool list): if the server reported another definition in the meantime the call answers 409 and approves nothing. To approve everything that waits, send `\"all\": true` with `waiting_version` from the tool list that you reviewed: if anything was added to, changed in or taken out of the waiting list since then, the call answers 409 and approves nothing. A 409 carries `waiting_version` and `waiting` (name and hash of each waiting definition) as they are now.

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

api_instance = LumoAuthApiClient::AdminMcpApi.new
org_id = 'org_id_example' # String | 
server_id = 'server_id_example' # String | 
admin_mcp_servers_tools_approve_request = LumoAuthApiClient::AdminMcpServersToolsApproveRequest.new # AdminMcpServersToolsApproveRequest | 

begin
  # Approve tool definitions of an MCP server
  result = api_instance.admin_mcp_servers_tools_approve(org_id, server_id, admin_mcp_servers_tools_approve_request)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminMcpApi->admin_mcp_servers_tools_approve: #{e}"
end
```

#### Using the admin_mcp_servers_tools_approve_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminMcpServersToolsApproveResponse>, Integer, Hash)> admin_mcp_servers_tools_approve_with_http_info(org_id, server_id, admin_mcp_servers_tools_approve_request)

```ruby
begin
  # Approve tool definitions of an MCP server
  data, status_code, headers = api_instance.admin_mcp_servers_tools_approve_with_http_info(org_id, server_id, admin_mcp_servers_tools_approve_request)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminMcpServersToolsApproveResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminMcpApi->admin_mcp_servers_tools_approve_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **server_id** | **String** |  |  |
| **admin_mcp_servers_tools_approve_request** | [**AdminMcpServersToolsApproveRequest**](AdminMcpServersToolsApproveRequest.md) |  |  |

### Return type

[**AdminMcpServersToolsApproveResponse**](AdminMcpServersToolsApproveResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## admin_mcp_servers_tools_kind

> <MessageResponse> admin_mcp_servers_tools_kind(org_id, server_id, admin_mcp_servers_tools_kind_request)

Set the kind of a tool of an MCP server

The kind (`read`, `write`, `execute`, `external`, `destructive` or `admin`) decides which rule of the per-tool grants applies to the tool. By default it is the kind that the name and the annotations of the tool suggested when its definition was approved. `kind: null` returns to that default. The list of tools shows the kind that they suggest now as `suggested_kind`.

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

api_instance = LumoAuthApiClient::AdminMcpApi.new
org_id = 'org_id_example' # String | 
server_id = 'server_id_example' # String | 
admin_mcp_servers_tools_kind_request = LumoAuthApiClient::AdminMcpServersToolsKindRequest.new({name: 'name_example'}) # AdminMcpServersToolsKindRequest | 

begin
  # Set the kind of a tool of an MCP server
  result = api_instance.admin_mcp_servers_tools_kind(org_id, server_id, admin_mcp_servers_tools_kind_request)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminMcpApi->admin_mcp_servers_tools_kind: #{e}"
end
```

#### Using the admin_mcp_servers_tools_kind_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<MessageResponse>, Integer, Hash)> admin_mcp_servers_tools_kind_with_http_info(org_id, server_id, admin_mcp_servers_tools_kind_request)

```ruby
begin
  # Set the kind of a tool of an MCP server
  data, status_code, headers = api_instance.admin_mcp_servers_tools_kind_with_http_info(org_id, server_id, admin_mcp_servers_tools_kind_request)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <MessageResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminMcpApi->admin_mcp_servers_tools_kind_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **server_id** | **String** |  |  |
| **admin_mcp_servers_tools_kind_request** | [**AdminMcpServersToolsKindRequest**](AdminMcpServersToolsKindRequest.md) |  |  |

### Return type

[**MessageResponse**](MessageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## admin_mcp_servers_tools_list

> <AdminMcpServersToolsListResponse> admin_mcp_servers_tools_list(org_id, server_id, opts)

List the tools of an MCP server (tool inventory)

The tools that the MCP server reported, each with its state: `approved`, `new` (never approved) or `changed` (a definition that differs from the approved one waits). A tool whose name cannot be granted (`grantable: false`) stays `new`, has no `waiting_hash` and cannot be approved. `include=definitions` adds the approved and the waiting definition of each tool.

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

api_instance = LumoAuthApiClient::AdminMcpApi.new
org_id = 'org_id_example' # String | 
server_id = 'server_id_example' # String | 
opts = {
  include: 'definitions', # String | 
  state: 'approved' # String | Only tools in this state. `waiting` = new or changed.
}

begin
  # List the tools of an MCP server (tool inventory)
  result = api_instance.admin_mcp_servers_tools_list(org_id, server_id, opts)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminMcpApi->admin_mcp_servers_tools_list: #{e}"
end
```

#### Using the admin_mcp_servers_tools_list_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminMcpServersToolsListResponse>, Integer, Hash)> admin_mcp_servers_tools_list_with_http_info(org_id, server_id, opts)

```ruby
begin
  # List the tools of an MCP server (tool inventory)
  data, status_code, headers = api_instance.admin_mcp_servers_tools_list_with_http_info(org_id, server_id, opts)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminMcpServersToolsListResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminMcpApi->admin_mcp_servers_tools_list_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **server_id** | **String** |  |  |
| **include** | **String** |  | [optional] |
| **state** | **String** | Only tools in this state. &#x60;waiting&#x60; &#x3D; new or changed. | [optional] |

### Return type

[**AdminMcpServersToolsListResponse**](AdminMcpServersToolsListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_mcp_servers_user_grants_list

> <AdminMcpServersUserGrantsListResponse> admin_mcp_servers_user_grants_list(org_id, server_id)

List the people allowed to call tools of an MCP server

One entry per user with a grant of their own. People who are allowed through a group relation are not listed.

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

api_instance = LumoAuthApiClient::AdminMcpApi.new
org_id = 'org_id_example' # String | 
server_id = 'server_id_example' # String | 

begin
  # List the people allowed to call tools of an MCP server
  result = api_instance.admin_mcp_servers_user_grants_list(org_id, server_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminMcpApi->admin_mcp_servers_user_grants_list: #{e}"
end
```

#### Using the admin_mcp_servers_user_grants_list_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminMcpServersUserGrantsListResponse>, Integer, Hash)> admin_mcp_servers_user_grants_list_with_http_info(org_id, server_id)

```ruby
begin
  # List the people allowed to call tools of an MCP server
  data, status_code, headers = api_instance.admin_mcp_servers_user_grants_list_with_http_info(org_id, server_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminMcpServersUserGrantsListResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminMcpApi->admin_mcp_servers_user_grants_list_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **server_id** | **String** |  |  |

### Return type

[**AdminMcpServersUserGrantsListResponse**](AdminMcpServersUserGrantsListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_mcp_servers_user_grants_remove

> <AdminMcpServersUserGrantsRemoveResponse> admin_mcp_servers_user_grants_remove(org_id, server_id, user_id)

Remove every grant of a user on an MCP server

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

api_instance = LumoAuthApiClient::AdminMcpApi.new
org_id = 'org_id_example' # String | 
server_id = 'server_id_example' # String | 
user_id = 'user_id_example' # String | 

begin
  # Remove every grant of a user on an MCP server
  result = api_instance.admin_mcp_servers_user_grants_remove(org_id, server_id, user_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminMcpApi->admin_mcp_servers_user_grants_remove: #{e}"
end
```

#### Using the admin_mcp_servers_user_grants_remove_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminMcpServersUserGrantsRemoveResponse>, Integer, Hash)> admin_mcp_servers_user_grants_remove_with_http_info(org_id, server_id, user_id)

```ruby
begin
  # Remove every grant of a user on an MCP server
  data, status_code, headers = api_instance.admin_mcp_servers_user_grants_remove_with_http_info(org_id, server_id, user_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminMcpServersUserGrantsRemoveResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminMcpApi->admin_mcp_servers_user_grants_remove_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **server_id** | **String** |  |  |
| **user_id** | **String** |  |  |

### Return type

[**AdminMcpServersUserGrantsRemoveResponse**](AdminMcpServersUserGrantsRemoveResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_mcp_servers_user_grants_set

> <AdminMcpServersUserGrantsSetResponse> admin_mcp_servers_user_grants_set(org_id, server_id, user_id, admin_mcp_servers_grants_set_request)

Set the tools of an MCP server that a user may call

Needs `agents.edit` and `zanzibar.create`; taking a grant away with it also needs `zanzibar.delete`.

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

api_instance = LumoAuthApiClient::AdminMcpApi.new
org_id = 'org_id_example' # String | 
server_id = 'server_id_example' # String | 
user_id = 'user_id_example' # String | 
admin_mcp_servers_grants_set_request = LumoAuthApiClient::AdminMcpServersGrantsSetRequest.new # AdminMcpServersGrantsSetRequest | 

begin
  # Set the tools of an MCP server that a user may call
  result = api_instance.admin_mcp_servers_user_grants_set(org_id, server_id, user_id, admin_mcp_servers_grants_set_request)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminMcpApi->admin_mcp_servers_user_grants_set: #{e}"
end
```

#### Using the admin_mcp_servers_user_grants_set_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminMcpServersUserGrantsSetResponse>, Integer, Hash)> admin_mcp_servers_user_grants_set_with_http_info(org_id, server_id, user_id, admin_mcp_servers_grants_set_request)

```ruby
begin
  # Set the tools of an MCP server that a user may call
  data, status_code, headers = api_instance.admin_mcp_servers_user_grants_set_with_http_info(org_id, server_id, user_id, admin_mcp_servers_grants_set_request)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminMcpServersUserGrantsSetResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminMcpApi->admin_mcp_servers_user_grants_set_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **server_id** | **String** |  |  |
| **user_id** | **String** |  |  |
| **admin_mcp_servers_grants_set_request** | [**AdminMcpServersGrantsSetRequest**](AdminMcpServersGrantsSetRequest.md) |  |  |

### Return type

[**AdminMcpServersUserGrantsSetResponse**](AdminMcpServersUserGrantsSetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## patch_admin_mcp_servers_update

> <AdminMcpServersCreateResponse> patch_admin_mcp_servers_update(org_id, server_id, mcp_server_write)

Update an MCP server

Only the fields that are sent change; each is judged as on create. `resource_uri` cannot be changed (400): register a new server for another address. Changes apply to the next token request.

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

api_instance = LumoAuthApiClient::AdminMcpApi.new
org_id = 'org_id_example' # String | 
server_id = 'server_id_example' # String | 
mcp_server_write = LumoAuthApiClient::McpServerWrite.new # McpServerWrite | 

begin
  # Update an MCP server
  result = api_instance.patch_admin_mcp_servers_update(org_id, server_id, mcp_server_write)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminMcpApi->patch_admin_mcp_servers_update: #{e}"
end
```

#### Using the patch_admin_mcp_servers_update_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminMcpServersCreateResponse>, Integer, Hash)> patch_admin_mcp_servers_update_with_http_info(org_id, server_id, mcp_server_write)

```ruby
begin
  # Update an MCP server
  data, status_code, headers = api_instance.patch_admin_mcp_servers_update_with_http_info(org_id, server_id, mcp_server_write)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminMcpServersCreateResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminMcpApi->patch_admin_mcp_servers_update_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **server_id** | **String** |  |  |
| **mcp_server_write** | [**McpServerWrite**](McpServerWrite.md) |  |  |

### Return type

[**AdminMcpServersCreateResponse**](AdminMcpServersCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## put_admin_mcp_servers_update

> <AdminMcpServersCreateResponse> put_admin_mcp_servers_update(org_id, server_id, mcp_server_write)

Update an MCP server (same as PATCH: only the fields that are sent change)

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

api_instance = LumoAuthApiClient::AdminMcpApi.new
org_id = 'org_id_example' # String | 
server_id = 'server_id_example' # String | 
mcp_server_write = LumoAuthApiClient::McpServerWrite.new # McpServerWrite | 

begin
  # Update an MCP server (same as PATCH: only the fields that are sent change)
  result = api_instance.put_admin_mcp_servers_update(org_id, server_id, mcp_server_write)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminMcpApi->put_admin_mcp_servers_update: #{e}"
end
```

#### Using the put_admin_mcp_servers_update_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminMcpServersCreateResponse>, Integer, Hash)> put_admin_mcp_servers_update_with_http_info(org_id, server_id, mcp_server_write)

```ruby
begin
  # Update an MCP server (same as PATCH: only the fields that are sent change)
  data, status_code, headers = api_instance.put_admin_mcp_servers_update_with_http_info(org_id, server_id, mcp_server_write)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminMcpServersCreateResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminMcpApi->put_admin_mcp_servers_update_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **server_id** | **String** |  |  |
| **mcp_server_write** | [**McpServerWrite**](McpServerWrite.md) |  |  |

### Return type

[**AdminMcpServersCreateResponse**](AdminMcpServersCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

