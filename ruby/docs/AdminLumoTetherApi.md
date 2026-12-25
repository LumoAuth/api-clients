# LumoAuthApiClient::AdminLumoTetherApi

All URIs are relative to *https://app.lumoauth.dev*

| Method | HTTP request | Description |
| ------ | ------------ | ----------- |
| [**admin_tether_devices_approve**](AdminLumoTetherApi.md#admin_tether_devices_approve) | **POST** /orgs/{orgId}/api/v1/admin/tether/devices/{deviceId}/approve | Approve a Lumo Tether device |
| [**admin_tether_devices_get**](AdminLumoTetherApi.md#admin_tether_devices_get) | **GET** /orgs/{orgId}/api/v1/admin/tether/devices/{deviceId} | Get a Lumo Tether device |
| [**admin_tether_devices_inventory**](AdminLumoTetherApi.md#admin_tether_devices_inventory) | **GET** /orgs/{orgId}/api/v1/admin/tether/devices/{deviceId}/inventory | List the inventory files of a Lumo Tether device |
| [**admin_tether_devices_inventory_changes**](AdminLumoTetherApi.md#admin_tether_devices_inventory_changes) | **GET** /orgs/{orgId}/api/v1/admin/tether/devices/{deviceId}/inventory/changes | List the inventory changes of a Lumo Tether device |
| [**admin_tether_devices_list**](AdminLumoTetherApi.md#admin_tether_devices_list) | **GET** /orgs/{orgId}/api/v1/admin/tether/devices | List Lumo Tether devices |
| [**admin_tether_devices_revoke**](AdminLumoTetherApi.md#admin_tether_devices_revoke) | **POST** /orgs/{orgId}/api/v1/admin/tether/devices/{deviceId}/revoke | Revoke a Lumo Tether device |
| [**admin_tether_events_list**](AdminLumoTetherApi.md#admin_tether_events_list) | **GET** /orgs/{orgId}/api/v1/admin/tether/events | List coding agent events |
| [**admin_tether_events_list_content**](AdminLumoTetherApi.md#admin_tether_events_list_content) | **GET** /orgs/{orgId}/api/v1/admin/tether/events-with-content | List coding agent events with their content |
| [**admin_tether_policy_get**](AdminLumoTetherApi.md#admin_tether_policy_get) | **GET** /orgs/{orgId}/api/v1/admin/tether/policy | Get the Lumo Tether collection policy |
| [**admin_tether_policy_update**](AdminLumoTetherApi.md#admin_tether_policy_update) | **PUT** /orgs/{orgId}/api/v1/admin/tether/policy | Update the Lumo Tether collection policy |
| [**admin_tether_rules_get**](AdminLumoTetherApi.md#admin_tether_rules_get) | **GET** /orgs/{orgId}/api/v1/admin/tether/rules | Get the Lumo Tether rules |
| [**admin_tether_rules_replace**](AdminLumoTetherApi.md#admin_tether_rules_replace) | **PUT** /orgs/{orgId}/api/v1/admin/tether/rules | Replace the Lumo Tether rules |
| [**admin_tether_sessions_events**](AdminLumoTetherApi.md#admin_tether_sessions_events) | **GET** /orgs/{orgId}/api/v1/admin/tether/sessions/{id}/events | List the events of a session |
| [**admin_tether_sessions_events_content**](AdminLumoTetherApi.md#admin_tether_sessions_events_content) | **GET** /orgs/{orgId}/api/v1/admin/tether/sessions/{id}/events-with-content | List the events of a session with their content |
| [**admin_tether_sessions_get**](AdminLumoTetherApi.md#admin_tether_sessions_get) | **GET** /orgs/{orgId}/api/v1/admin/tether/sessions/{id} | Get a coding agent session |
| [**admin_tether_sessions_list**](AdminLumoTetherApi.md#admin_tether_sessions_list) | **GET** /orgs/{orgId}/api/v1/admin/tether/sessions | List coding agent sessions |
| [**admin_tether_settings_get**](AdminLumoTetherApi.md#admin_tether_settings_get) | **GET** /orgs/{orgId}/api/v1/admin/tether/settings | Get the Lumo Tether settings |
| [**admin_tether_settings_update**](AdminLumoTetherApi.md#admin_tether_settings_update) | **PATCH** /orgs/{orgId}/api/v1/admin/tether/settings | Update the Lumo Tether settings |
| [**admin_tether_tokens_create**](AdminLumoTetherApi.md#admin_tether_tokens_create) | **POST** /orgs/{orgId}/api/v1/admin/tether/enrollment-tokens | Create a Lumo Tether enrollment token |
| [**admin_tether_tokens_delete**](AdminLumoTetherApi.md#admin_tether_tokens_delete) | **DELETE** /orgs/{orgId}/api/v1/admin/tether/enrollment-tokens/{id} | Delete a Lumo Tether enrollment token |
| [**admin_tether_tokens_list**](AdminLumoTetherApi.md#admin_tether_tokens_list) | **GET** /orgs/{orgId}/api/v1/admin/tether/enrollment-tokens | List Lumo Tether enrollment tokens |
| [**admin_tether_tokens_revoke**](AdminLumoTetherApi.md#admin_tether_tokens_revoke) | **POST** /orgs/{orgId}/api/v1/admin/tether/enrollment-tokens/{id}/revoke | Revoke a Lumo Tether enrollment token |


## admin_tether_devices_approve

> <AdminPoppyUpdateResponse> admin_tether_devices_approve(org_id, device_id)

Approve a Lumo Tether device

Accepts a device that waits for approval. It sends its records at its next sync.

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

api_instance = LumoAuthApiClient::AdminLumoTetherApi.new
org_id = 'org_id_example' # String | 
device_id = 'device_id_example' # String | 

begin
  # Approve a Lumo Tether device
  result = api_instance.admin_tether_devices_approve(org_id, device_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminLumoTetherApi->admin_tether_devices_approve: #{e}"
end
```

#### Using the admin_tether_devices_approve_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminPoppyUpdateResponse>, Integer, Hash)> admin_tether_devices_approve_with_http_info(org_id, device_id)

```ruby
begin
  # Approve a Lumo Tether device
  data, status_code, headers = api_instance.admin_tether_devices_approve_with_http_info(org_id, device_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminPoppyUpdateResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminLumoTetherApi->admin_tether_devices_approve_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **device_id** | **String** |  |  |

### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_tether_devices_get

> <AdminPoppyUpdateResponse> admin_tether_devices_get(org_id, device_id)

Get a Lumo Tether device

One computer: its state, the people on it, and the coding tools that are used there.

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

api_instance = LumoAuthApiClient::AdminLumoTetherApi.new
org_id = 'org_id_example' # String | 
device_id = 'device_id_example' # String | 

begin
  # Get a Lumo Tether device
  result = api_instance.admin_tether_devices_get(org_id, device_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminLumoTetherApi->admin_tether_devices_get: #{e}"
end
```

#### Using the admin_tether_devices_get_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminPoppyUpdateResponse>, Integer, Hash)> admin_tether_devices_get_with_http_info(org_id, device_id)

```ruby
begin
  # Get a Lumo Tether device
  data, status_code, headers = api_instance.admin_tether_devices_get_with_http_info(org_id, device_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminPoppyUpdateResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminLumoTetherApi->admin_tether_devices_get_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **device_id** | **String** |  |  |

### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_tether_devices_inventory

> <AdminTetherDevicesListResponse> admin_tether_devices_inventory(org_id, device_id, opts)

List the inventory files of a Lumo Tether device

The instruction, rules, settings, hook, permission and MCP files that the device reported, system-level files first, then by OS account and path. The inventory holds paths, hashes and facts. It never holds the content of a file or the value of a secret: `secret_vars` are the names of the variables, headers or options that hold one. A path is `sha256:<hex>` when the collection policy hashes paths. Files that the device has not reported within the organization's retention period are not returned.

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

api_instance = LumoAuthApiClient::AdminLumoTetherApi.new
org_id = 'org_id_example' # String | 
device_id = 'device_id_example' # String | 
opts = {
  page: 56, # Integer | 
  limit: 56 # Integer | 
}

begin
  # List the inventory files of a Lumo Tether device
  result = api_instance.admin_tether_devices_inventory(org_id, device_id, opts)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminLumoTetherApi->admin_tether_devices_inventory: #{e}"
end
```

#### Using the admin_tether_devices_inventory_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminTetherDevicesListResponse>, Integer, Hash)> admin_tether_devices_inventory_with_http_info(org_id, device_id, opts)

```ruby
begin
  # List the inventory files of a Lumo Tether device
  data, status_code, headers = api_instance.admin_tether_devices_inventory_with_http_info(org_id, device_id, opts)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminTetherDevicesListResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminLumoTetherApi->admin_tether_devices_inventory_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **device_id** | **String** |  |  |
| **page** | **Integer** |  | [optional][default to 1] |
| **limit** | **Integer** |  | [optional][default to 25] |

### Return type

[**AdminTetherDevicesListResponse**](AdminTetherDevicesListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_tether_devices_inventory_changes

> <AdminTetherDevicesListResponse> admin_tether_devices_inventory_changes(org_id, device_id, opts)

List the inventory changes of a Lumo Tether device

What differed between two reports of the device, newest first: a new file, a changed file, a removed file, each with its findings (a new hook, a switch to acting without asking, a changed API address, a new or changed MCP server). The first report of a device and OS account is the starting point and lists no change. `alerting` says that a finding of the change raises an alert. Changes older than the organization's retention period are not returned.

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

api_instance = LumoAuthApiClient::AdminLumoTetherApi.new
org_id = 'org_id_example' # String | 
device_id = 'device_id_example' # String | 
opts = {
  page: 56, # Integer | 
  limit: 56 # Integer | 
}

begin
  # List the inventory changes of a Lumo Tether device
  result = api_instance.admin_tether_devices_inventory_changes(org_id, device_id, opts)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminLumoTetherApi->admin_tether_devices_inventory_changes: #{e}"
end
```

#### Using the admin_tether_devices_inventory_changes_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminTetherDevicesListResponse>, Integer, Hash)> admin_tether_devices_inventory_changes_with_http_info(org_id, device_id, opts)

```ruby
begin
  # List the inventory changes of a Lumo Tether device
  data, status_code, headers = api_instance.admin_tether_devices_inventory_changes_with_http_info(org_id, device_id, opts)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminTetherDevicesListResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminLumoTetherApi->admin_tether_devices_inventory_changes_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **device_id** | **String** |  |  |
| **page** | **Integer** |  | [optional][default to 1] |
| **limit** | **Integer** |  | [optional][default to 25] |

### Return type

[**AdminTetherDevicesListResponse**](AdminTetherDevicesListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_tether_devices_list

> <AdminTetherDevicesListResponse> admin_tether_devices_list(org_id, opts)

List Lumo Tether devices

The computers that are enrolled in Lumo Tether, newest enrollment first.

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

api_instance = LumoAuthApiClient::AdminLumoTetherApi.new
org_id = 'org_id_example' # String | 
opts = {
  status: 'all', # String | 
  search: 'search_example', # String | Part of a host name, device ID, serial number, or of the name, email address or OS account of a person on the device.
  page: 56, # Integer | 
  limit: 56 # Integer | 
}

begin
  # List Lumo Tether devices
  result = api_instance.admin_tether_devices_list(org_id, opts)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminLumoTetherApi->admin_tether_devices_list: #{e}"
end
```

#### Using the admin_tether_devices_list_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminTetherDevicesListResponse>, Integer, Hash)> admin_tether_devices_list_with_http_info(org_id, opts)

```ruby
begin
  # List Lumo Tether devices
  data, status_code, headers = api_instance.admin_tether_devices_list_with_http_info(org_id, opts)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminTetherDevicesListResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminLumoTetherApi->admin_tether_devices_list_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **status** | **String** |  | [optional][default to &#39;all&#39;] |
| **search** | **String** | Part of a host name, device ID, serial number, or of the name, email address or OS account of a person on the device. | [optional] |
| **page** | **Integer** |  | [optional][default to 1] |
| **limit** | **Integer** |  | [optional][default to 25] |

### Return type

[**AdminTetherDevicesListResponse**](AdminTetherDevicesListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_tether_devices_revoke

> <AdminPoppyUpdateResponse> admin_tether_devices_revoke(org_id, device_id)

Revoke a Lumo Tether device

Refuses every later request of the device. Another device can then enroll in its place. Its records stay. A device that is already revoked stays as it is.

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

api_instance = LumoAuthApiClient::AdminLumoTetherApi.new
org_id = 'org_id_example' # String | 
device_id = 'device_id_example' # String | 

begin
  # Revoke a Lumo Tether device
  result = api_instance.admin_tether_devices_revoke(org_id, device_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminLumoTetherApi->admin_tether_devices_revoke: #{e}"
end
```

#### Using the admin_tether_devices_revoke_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminPoppyUpdateResponse>, Integer, Hash)> admin_tether_devices_revoke_with_http_info(org_id, device_id)

```ruby
begin
  # Revoke a Lumo Tether device
  data, status_code, headers = api_instance.admin_tether_devices_revoke_with_http_info(org_id, device_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminPoppyUpdateResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminLumoTetherApi->admin_tether_devices_revoke_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **device_id** | **String** |  |  |

### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_tether_events_list

> <AdminTetherSessionsEventsResponse> admin_tether_events_list(org_id, opts)

List coding agent events

Prompts, commands, file changes and tool calls of every device, newest first, without content. Without `from`, the last 30 days. Times are UTC. Records older than the organization's retention period are never returned.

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

api_instance = LumoAuthApiClient::AdminLumoTetherApi.new
org_id = 'org_id_example' # String | 
opts = {
  person: 'person_example', # String | 
  computer: 'computer_example', # String | 
  repo: 'repo_example', # String | 
  tool: 'claude-code', # String | 
  kind: 'session.start', # String | 
  category: 'sessions', # String | 
  risk: 'read', # String | 
  outcome: 'succeeded', # String | `blocked`: a rule stopped the action. `would_block` and `would_ask`: a rule matched and only recorded the action. `asked`: a rule put the action to a person or to the developer (the event carries `approval`).
  from: Date.parse('2013-10-20'), # Date | 
  to: Date.parse('2013-10-20'), # Date | 
  cursor: 'cursor_example', # String | `next_cursor` of the previous answer.
  limit: 56 # Integer | 
}

begin
  # List coding agent events
  result = api_instance.admin_tether_events_list(org_id, opts)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminLumoTetherApi->admin_tether_events_list: #{e}"
end
```

#### Using the admin_tether_events_list_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminTetherSessionsEventsResponse>, Integer, Hash)> admin_tether_events_list_with_http_info(org_id, opts)

```ruby
begin
  # List coding agent events
  data, status_code, headers = api_instance.admin_tether_events_list_with_http_info(org_id, opts)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminTetherSessionsEventsResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminLumoTetherApi->admin_tether_events_list_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **person** | **String** |  | [optional] |
| **computer** | **String** |  | [optional] |
| **repo** | **String** |  | [optional] |
| **tool** | **String** |  | [optional] |
| **kind** | **String** |  | [optional] |
| **category** | **String** |  | [optional] |
| **risk** | **String** |  | [optional] |
| **outcome** | **String** | &#x60;blocked&#x60;: a rule stopped the action. &#x60;would_block&#x60; and &#x60;would_ask&#x60;: a rule matched and only recorded the action. &#x60;asked&#x60;: a rule put the action to a person or to the developer (the event carries &#x60;approval&#x60;). | [optional] |
| **from** | **Date** |  | [optional] |
| **to** | **Date** |  | [optional] |
| **cursor** | **String** | &#x60;next_cursor&#x60; of the previous answer. | [optional] |
| **limit** | **Integer** |  | [optional][default to 25] |

### Return type

[**AdminTetherSessionsEventsResponse**](AdminTetherSessionsEventsResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_tether_events_list_content

> <AdminTetherSessionsEventsResponse> admin_tether_events_list_content(org_id, opts)

List coding agent events with their content

Like the list of events, with the recorded prompts, commands, inputs and outputs, and with the same filters. Needs the permission `tether.view-content` and the scope `admin:tether-content:read`. Each request is written to the audit log.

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

api_instance = LumoAuthApiClient::AdminLumoTetherApi.new
org_id = 'org_id_example' # String | 
opts = {
  person: 'person_example', # String | 
  computer: 'computer_example', # String | 
  repo: 'repo_example', # String | 
  tool: 'claude-code', # String | 
  kind: 'session.start', # String | 
  category: 'sessions', # String | 
  risk: 'read', # String | 
  outcome: 'succeeded', # String | As on the list of events.
  from: Date.parse('2013-10-20'), # Date | 
  to: Date.parse('2013-10-20'), # Date | 
  cursor: 'cursor_example', # String | 
  limit: 56 # Integer | 
}

begin
  # List coding agent events with their content
  result = api_instance.admin_tether_events_list_content(org_id, opts)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminLumoTetherApi->admin_tether_events_list_content: #{e}"
end
```

#### Using the admin_tether_events_list_content_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminTetherSessionsEventsResponse>, Integer, Hash)> admin_tether_events_list_content_with_http_info(org_id, opts)

```ruby
begin
  # List coding agent events with their content
  data, status_code, headers = api_instance.admin_tether_events_list_content_with_http_info(org_id, opts)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminTetherSessionsEventsResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminLumoTetherApi->admin_tether_events_list_content_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **person** | **String** |  | [optional] |
| **computer** | **String** |  | [optional] |
| **repo** | **String** |  | [optional] |
| **tool** | **String** |  | [optional] |
| **kind** | **String** |  | [optional] |
| **category** | **String** |  | [optional] |
| **risk** | **String** |  | [optional] |
| **outcome** | **String** | As on the list of events. | [optional] |
| **from** | **Date** |  | [optional] |
| **to** | **Date** |  | [optional] |
| **cursor** | **String** |  | [optional] |
| **limit** | **Integer** |  | [optional][default to 25] |

### Return type

[**AdminTetherSessionsEventsResponse**](AdminTetherSessionsEventsResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_tether_policy_get

> <AdminPoppyUpdateResponse> admin_tether_policy_get(org_id)

Get the Lumo Tether collection policy

What Lumo Tether records on developers' computers. The rules have their own endpoint; both share one version number.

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

api_instance = LumoAuthApiClient::AdminLumoTetherApi.new
org_id = 'org_id_example' # String | 

begin
  # Get the Lumo Tether collection policy
  result = api_instance.admin_tether_policy_get(org_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminLumoTetherApi->admin_tether_policy_get: #{e}"
end
```

#### Using the admin_tether_policy_get_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminPoppyUpdateResponse>, Integer, Hash)> admin_tether_policy_get_with_http_info(org_id)

```ruby
begin
  # Get the Lumo Tether collection policy
  data, status_code, headers = api_instance.admin_tether_policy_get_with_http_info(org_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminPoppyUpdateResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminLumoTetherApi->admin_tether_policy_get_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |

### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_tether_policy_update

> <AdminPoppyUpdateResponse> admin_tether_policy_update(org_id, admin_tether_policy_update_request)

Update the Lumo Tether collection policy

Send the settings that change; a setting that is not sent keeps its value. Devices apply the new version at their next sync. Tell your developers before you record what they type: in some countries the law or a works council requires it.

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

api_instance = LumoAuthApiClient::AdminLumoTetherApi.new
org_id = 'org_id_example' # String | 
admin_tether_policy_update_request = LumoAuthApiClient::AdminTetherPolicyUpdateRequest.new # AdminTetherPolicyUpdateRequest | 

begin
  # Update the Lumo Tether collection policy
  result = api_instance.admin_tether_policy_update(org_id, admin_tether_policy_update_request)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminLumoTetherApi->admin_tether_policy_update: #{e}"
end
```

#### Using the admin_tether_policy_update_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminPoppyUpdateResponse>, Integer, Hash)> admin_tether_policy_update_with_http_info(org_id, admin_tether_policy_update_request)

```ruby
begin
  # Update the Lumo Tether collection policy
  data, status_code, headers = api_instance.admin_tether_policy_update_with_http_info(org_id, admin_tether_policy_update_request)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminPoppyUpdateResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminLumoTetherApi->admin_tether_policy_update_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **admin_tether_policy_update_request** | [**AdminTetherPolicyUpdateRequest**](AdminTetherPolicyUpdateRequest.md) |  |  |

### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## admin_tether_rules_get

> <AdminPoppyUpdateResponse> admin_tether_rules_get(org_id)

Get the Lumo Tether rules

The rules that devices apply before a coding agent runs a tool, in order: the first enabled rule that matches decides.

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

api_instance = LumoAuthApiClient::AdminLumoTetherApi.new
org_id = 'org_id_example' # String | 

begin
  # Get the Lumo Tether rules
  result = api_instance.admin_tether_rules_get(org_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminLumoTetherApi->admin_tether_rules_get: #{e}"
end
```

#### Using the admin_tether_rules_get_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminPoppyUpdateResponse>, Integer, Hash)> admin_tether_rules_get_with_http_info(org_id)

```ruby
begin
  # Get the Lumo Tether rules
  data, status_code, headers = api_instance.admin_tether_rules_get_with_http_info(org_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminPoppyUpdateResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminLumoTetherApi->admin_tether_rules_get_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |

### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_tether_rules_replace

> <AdminPoppyUpdateResponse> admin_tether_rules_replace(org_id, admin_tether_rules_replace_request)

Replace the Lumo Tether rules

Replaces the whole list of rules. A rule that is not in `list` is deleted. Keep the `id` of a rule to keep its history; a rule without one gets a new ID. A rule that keeps its `id` and its `effect` also keeps `severity`, `mode`, `monitor_until` and `approver` when they are not sent. The settings of the rule set (`fail`, `message`, `mode`, `monitor_until`, `ask_seconds`) keep their stored value when they are not sent. Devices apply the new version at their next sync. Whether a Deny rule blocks an action also depends on the plan and the device seats: see `mode` in the settings.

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

api_instance = LumoAuthApiClient::AdminLumoTetherApi.new
org_id = 'org_id_example' # String | 
admin_tether_rules_replace_request = LumoAuthApiClient::AdminTetherRulesReplaceRequest.new({list: [LumoAuthApiClient::AdminTetherRulesReplaceRequestListItem.new({name: 'name_example', effect: 'allow', match: { key: ['inner_example']}})]}) # AdminTetherRulesReplaceRequest | 

begin
  # Replace the Lumo Tether rules
  result = api_instance.admin_tether_rules_replace(org_id, admin_tether_rules_replace_request)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminLumoTetherApi->admin_tether_rules_replace: #{e}"
end
```

#### Using the admin_tether_rules_replace_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminPoppyUpdateResponse>, Integer, Hash)> admin_tether_rules_replace_with_http_info(org_id, admin_tether_rules_replace_request)

```ruby
begin
  # Replace the Lumo Tether rules
  data, status_code, headers = api_instance.admin_tether_rules_replace_with_http_info(org_id, admin_tether_rules_replace_request)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminPoppyUpdateResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminLumoTetherApi->admin_tether_rules_replace_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **admin_tether_rules_replace_request** | [**AdminTetherRulesReplaceRequest**](AdminTetherRulesReplaceRequest.md) |  |  |

### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## admin_tether_sessions_events

> <AdminTetherSessionsEventsResponse> admin_tether_sessions_events(org_id, id, opts)

List the events of a session

What happened in a session, oldest first, 100 events at a time, without content. `has_content` says that content was recorded.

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

api_instance = LumoAuthApiClient::AdminLumoTetherApi.new
org_id = 'org_id_example' # String | 
id = 'id_example' # String | 
opts = {
  cursor: 'cursor_example' # String | `next_cursor` of the previous answer.
}

begin
  # List the events of a session
  result = api_instance.admin_tether_sessions_events(org_id, id, opts)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminLumoTetherApi->admin_tether_sessions_events: #{e}"
end
```

#### Using the admin_tether_sessions_events_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminTetherSessionsEventsResponse>, Integer, Hash)> admin_tether_sessions_events_with_http_info(org_id, id, opts)

```ruby
begin
  # List the events of a session
  data, status_code, headers = api_instance.admin_tether_sessions_events_with_http_info(org_id, id, opts)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminTetherSessionsEventsResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminLumoTetherApi->admin_tether_sessions_events_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **id** | **String** |  |  |
| **cursor** | **String** | &#x60;next_cursor&#x60; of the previous answer. | [optional] |

### Return type

[**AdminTetherSessionsEventsResponse**](AdminTetherSessionsEventsResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_tether_sessions_events_content

> <AdminTetherSessionsEventsResponse> admin_tether_sessions_events_content(org_id, id, opts)

List the events of a session with their content

Like the events of a session, with the recorded prompts, commands, inputs and outputs. Needs the permission `tether.view-content` and the scope `admin:tether-content:read`. Each request is written to the audit log.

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

api_instance = LumoAuthApiClient::AdminLumoTetherApi.new
org_id = 'org_id_example' # String | 
id = 'id_example' # String | 
opts = {
  cursor: 'cursor_example' # String | `next_cursor` of the previous answer.
}

begin
  # List the events of a session with their content
  result = api_instance.admin_tether_sessions_events_content(org_id, id, opts)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminLumoTetherApi->admin_tether_sessions_events_content: #{e}"
end
```

#### Using the admin_tether_sessions_events_content_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminTetherSessionsEventsResponse>, Integer, Hash)> admin_tether_sessions_events_content_with_http_info(org_id, id, opts)

```ruby
begin
  # List the events of a session with their content
  data, status_code, headers = api_instance.admin_tether_sessions_events_content_with_http_info(org_id, id, opts)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminTetherSessionsEventsResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminLumoTetherApi->admin_tether_sessions_events_content_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **id** | **String** |  |  |
| **cursor** | **String** | &#x60;next_cursor&#x60; of the previous answer. | [optional] |

### Return type

[**AdminTetherSessionsEventsResponse**](AdminTetherSessionsEventsResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_tether_sessions_get

> <AdminPoppyUpdateResponse> admin_tether_sessions_get(org_id, id)

Get a coding agent session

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

api_instance = LumoAuthApiClient::AdminLumoTetherApi.new
org_id = 'org_id_example' # String | 
id = 'id_example' # String | 

begin
  # Get a coding agent session
  result = api_instance.admin_tether_sessions_get(org_id, id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminLumoTetherApi->admin_tether_sessions_get: #{e}"
end
```

#### Using the admin_tether_sessions_get_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminPoppyUpdateResponse>, Integer, Hash)> admin_tether_sessions_get_with_http_info(org_id, id)

```ruby
begin
  # Get a coding agent session
  data, status_code, headers = api_instance.admin_tether_sessions_get_with_http_info(org_id, id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminPoppyUpdateResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminLumoTetherApi->admin_tether_sessions_get_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **id** | **String** |  |  |

### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_tether_sessions_list

> <AdminTetherDevicesListResponse> admin_tether_sessions_list(org_id, opts)

List coding agent sessions

The sessions of coding agents, latest activity first. Times are UTC. Records older than the organization's retention period are never returned.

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

api_instance = LumoAuthApiClient::AdminLumoTetherApi.new
org_id = 'org_id_example' # String | 
opts = {
  person: 'person_example', # String | Part of a name, an email address or an OS account.
  computer: 'computer_example', # String | Part of a host name, or a device ID.
  repo: 'github.com/acme/app', # String | 
  tool: 'claude-code', # String | 
  from: Date.parse('2013-10-20'), # Date | First day.
  to: Date.parse('2013-10-20'), # Date | Last day, included.
  page: 56, # Integer | 
  limit: 56 # Integer | 
}

begin
  # List coding agent sessions
  result = api_instance.admin_tether_sessions_list(org_id, opts)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminLumoTetherApi->admin_tether_sessions_list: #{e}"
end
```

#### Using the admin_tether_sessions_list_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminTetherDevicesListResponse>, Integer, Hash)> admin_tether_sessions_list_with_http_info(org_id, opts)

```ruby
begin
  # List coding agent sessions
  data, status_code, headers = api_instance.admin_tether_sessions_list_with_http_info(org_id, opts)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminTetherDevicesListResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminLumoTetherApi->admin_tether_sessions_list_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **person** | **String** | Part of a name, an email address or an OS account. | [optional] |
| **computer** | **String** | Part of a host name, or a device ID. | [optional] |
| **repo** | **String** |  | [optional] |
| **tool** | **String** |  | [optional] |
| **from** | **Date** | First day. | [optional] |
| **to** | **Date** | Last day, included. | [optional] |
| **page** | **Integer** |  | [optional][default to 1] |
| **limit** | **Integer** |  | [optional][default to 25] |

### Return type

[**AdminTetherDevicesListResponse**](AdminTetherDevicesListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_tether_settings_get

> <AdminTetherSettingsGetResponse> admin_tether_settings_get(org_id)

Get the Lumo Tether settings

Whether a new device waits for approval, how long records are kept, whether rules deny or only record now, and how many devices may enroll. The mode and the device numbers follow the plan and the device seats; they are read-only here.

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

api_instance = LumoAuthApiClient::AdminLumoTetherApi.new
org_id = 'org_id_example' # String | 

begin
  # Get the Lumo Tether settings
  result = api_instance.admin_tether_settings_get(org_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminLumoTetherApi->admin_tether_settings_get: #{e}"
end
```

#### Using the admin_tether_settings_get_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminTetherSettingsGetResponse>, Integer, Hash)> admin_tether_settings_get_with_http_info(org_id)

```ruby
begin
  # Get the Lumo Tether settings
  data, status_code, headers = api_instance.admin_tether_settings_get_with_http_info(org_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminTetherSettingsGetResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminLumoTetherApi->admin_tether_settings_get_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |

### Return type

[**AdminTetherSettingsGetResponse**](AdminTetherSettingsGetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_tether_settings_update

> <AdminPoppyUpdateResponse> admin_tether_settings_update(org_id, admin_tether_settings_update_request)

Update the Lumo Tether settings

A setting that is not sent keeps its value. A shorter retention period deletes older records the next night; they cannot be restored. Switching approval off does not approve the devices that already wait.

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

api_instance = LumoAuthApiClient::AdminLumoTetherApi.new
org_id = 'org_id_example' # String | 
admin_tether_settings_update_request = LumoAuthApiClient::AdminTetherSettingsUpdateRequest.new # AdminTetherSettingsUpdateRequest | 

begin
  # Update the Lumo Tether settings
  result = api_instance.admin_tether_settings_update(org_id, admin_tether_settings_update_request)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminLumoTetherApi->admin_tether_settings_update: #{e}"
end
```

#### Using the admin_tether_settings_update_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminPoppyUpdateResponse>, Integer, Hash)> admin_tether_settings_update_with_http_info(org_id, admin_tether_settings_update_request)

```ruby
begin
  # Update the Lumo Tether settings
  data, status_code, headers = api_instance.admin_tether_settings_update_with_http_info(org_id, admin_tether_settings_update_request)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminPoppyUpdateResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminLumoTetherApi->admin_tether_settings_update_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **admin_tether_settings_update_request** | [**AdminTetherSettingsUpdateRequest**](AdminTetherSettingsUpdateRequest.md) |  |  |

### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## admin_tether_tokens_create

> <AdminPoppyUpdateResponse> admin_tether_tokens_create(org_id, admin_tether_tokens_create_request)

Create a Lumo Tether enrollment token

A computer enrolls with the token without anyone signing in. The answer holds the token; it cannot be read again.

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

api_instance = LumoAuthApiClient::AdminLumoTetherApi.new
org_id = 'org_id_example' # String | 
admin_tether_tokens_create_request = LumoAuthApiClient::AdminTetherTokensCreateRequest.new({name: 'Jamf'}) # AdminTetherTokensCreateRequest | 

begin
  # Create a Lumo Tether enrollment token
  result = api_instance.admin_tether_tokens_create(org_id, admin_tether_tokens_create_request)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminLumoTetherApi->admin_tether_tokens_create: #{e}"
end
```

#### Using the admin_tether_tokens_create_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminPoppyUpdateResponse>, Integer, Hash)> admin_tether_tokens_create_with_http_info(org_id, admin_tether_tokens_create_request)

```ruby
begin
  # Create a Lumo Tether enrollment token
  data, status_code, headers = api_instance.admin_tether_tokens_create_with_http_info(org_id, admin_tether_tokens_create_request)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminPoppyUpdateResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminLumoTetherApi->admin_tether_tokens_create_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **admin_tether_tokens_create_request** | [**AdminTetherTokensCreateRequest**](AdminTetherTokensCreateRequest.md) |  |  |

### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## admin_tether_tokens_delete

> <MessageResponse> admin_tether_tokens_delete(org_id, id)

Delete a Lumo Tether enrollment token

Removes a token that was revoked or has expired from the list. A token that can still enroll computers is refused: revoke it first. Computers that the token enrolled stay enrolled.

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

api_instance = LumoAuthApiClient::AdminLumoTetherApi.new
org_id = 'org_id_example' # String | 
id = 'id_example' # String | 

begin
  # Delete a Lumo Tether enrollment token
  result = api_instance.admin_tether_tokens_delete(org_id, id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminLumoTetherApi->admin_tether_tokens_delete: #{e}"
end
```

#### Using the admin_tether_tokens_delete_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<MessageResponse>, Integer, Hash)> admin_tether_tokens_delete_with_http_info(org_id, id)

```ruby
begin
  # Delete a Lumo Tether enrollment token
  data, status_code, headers = api_instance.admin_tether_tokens_delete_with_http_info(org_id, id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <MessageResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminLumoTetherApi->admin_tether_tokens_delete_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **id** | **String** |  |  |

### Return type

[**MessageResponse**](MessageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_tether_tokens_list

> <AdminTetherDevicesListResponse> admin_tether_tokens_list(org_id, opts)

List Lumo Tether enrollment tokens

The enrollment tokens, newest first. The token itself is never returned here, only its first characters.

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

api_instance = LumoAuthApiClient::AdminLumoTetherApi.new
org_id = 'org_id_example' # String | 
opts = {
  page: 56, # Integer | 
  limit: 56 # Integer | 
}

begin
  # List Lumo Tether enrollment tokens
  result = api_instance.admin_tether_tokens_list(org_id, opts)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminLumoTetherApi->admin_tether_tokens_list: #{e}"
end
```

#### Using the admin_tether_tokens_list_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminTetherDevicesListResponse>, Integer, Hash)> admin_tether_tokens_list_with_http_info(org_id, opts)

```ruby
begin
  # List Lumo Tether enrollment tokens
  data, status_code, headers = api_instance.admin_tether_tokens_list_with_http_info(org_id, opts)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminTetherDevicesListResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminLumoTetherApi->admin_tether_tokens_list_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **page** | **Integer** |  | [optional][default to 1] |
| **limit** | **Integer** |  | [optional][default to 25] |

### Return type

[**AdminTetherDevicesListResponse**](AdminTetherDevicesListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_tether_tokens_revoke

> <AdminPoppyUpdateResponse> admin_tether_tokens_revoke(org_id, id)

Revoke a Lumo Tether enrollment token

No more computers can enroll with the token. Computers that it enrolled stay enrolled.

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

api_instance = LumoAuthApiClient::AdminLumoTetherApi.new
org_id = 'org_id_example' # String | 
id = 'id_example' # String | 

begin
  # Revoke a Lumo Tether enrollment token
  result = api_instance.admin_tether_tokens_revoke(org_id, id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminLumoTetherApi->admin_tether_tokens_revoke: #{e}"
end
```

#### Using the admin_tether_tokens_revoke_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminPoppyUpdateResponse>, Integer, Hash)> admin_tether_tokens_revoke_with_http_info(org_id, id)

```ruby
begin
  # Revoke a Lumo Tether enrollment token
  data, status_code, headers = api_instance.admin_tether_tokens_revoke_with_http_info(org_id, id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminPoppyUpdateResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminLumoTetherApi->admin_tether_tokens_revoke_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **id** | **String** |  |  |

### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

